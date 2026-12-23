use crate::{
    json::{self, Value},
    lang,
};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::Hasher;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

pub fn s(v: &str) -> Value {
    Value::Str(v.into())
}
pub fn obj(v: Vec<(&str, Value)>) -> Value {
    Value::Obj(v.into_iter().map(|(k, v)| (k.into(), v)).collect())
}
fn array(v: Vec<Value>) -> Value {
    Value::Arr(v)
}
fn number(v: u64) -> Value {
    Value::Num(v as f64)
}
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn uri(path: &Path) -> String {
    let path = path.to_string_lossy().replace('\\', "/");
    let mut out = if path.starts_with('/') {
        "file://".to_string()
    } else {
        "file:///".to_string()
    };
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/ :".contains(&b) && b != b' ' {
            out.push(char::from(b));
        } else {
            use std::fmt::Write as _;
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

#[derive(Debug, Clone)]
pub enum Error {
    Timeout,
    Stopped,
    Rpc(i64, String),
    Loading(String),
    Other(String),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Timeout => write!(f, "language server timed out"),
            Self::Stopped => write!(
                f,
                "the language server stopped; it is being restarted; call again"
            ),
            Self::Rpc(c, m) => write!(f, "language server error {c}: {m}"),
            Self::Loading(m) | Self::Other(m) => f.write_str(m),
        }
    }
}

#[derive(Default)]
pub struct State {
    pub quiescent: bool,
    pub health: String,
    pub message: String,
    pub progress: String,
    pub progress_tokens: BTreeSet<String>,
    pub index_ended: Option<Instant>,
    /// What the server registered last (`registered_folders`), and their files at that time.
    folders: Vec<PathBuf>,
    folder_files: Stamps,
    /// Set when the server was told files changed; cleared when an index run ends.
    pub index_expected: Option<Instant>,
    pub requests: BTreeSet<String>,
    pub diagnostics: HashMap<PathBuf, Vec<Value>>,
    pub diagnostic_pushes: HashMap<PathBuf, u64>,
    /// Document version the last push named (gopls names it).
    pub diagnostic_versions: HashMap<PathBuf, u64>,
    /// Files clangd is still building; its first push after a header change is stale.
    pub busy_files: std::collections::HashSet<PathBuf>,
    pub flycheck: Flycheck,
    flycheck_tokens: BTreeSet<String>,
    /// kotlin-lsp's `intellij/workspaceImportState`: `None` until one arrives; then
    /// `Some(None)` once every folder imported, `Some(Some(why))` when one did not.
    pub kotlin_import: Option<Option<String>>,
    pub kotlin_importing: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Flycheck {
    #[default]
    NotRun,
    Running,
    Finished,
}

fn flycheck_transition(state: Flycheck, params: &Value, tokens: &mut BTreeSet<String>) -> Flycheck {
    let Some(token) = params.str_at("token") else {
        return state;
    };
    let Some(value) = params.get("value") else {
        return state;
    };
    let title = value.str_at("title").unwrap_or("");
    let relevant = token.contains("flycheck")
        || title.starts_with("cargo check")
        || title.starts_with("cargo clippy")
        || tokens.contains(token);
    if !relevant {
        return state;
    }
    match value.str_at("kind") {
        Some("begin") => {
            tokens.insert(token.to_owned());
            Flycheck::Running
        }
        Some("end") => {
            tokens.remove(token);
            if tokens.is_empty() {
                Flycheck::Finished
            } else {
                Flycheck::Running
            }
        }
        _ => state,
    }
}
/// `None` while kotlin-lsp is still importing; once its phase is `FINISHED`, the
/// folders that did not import (`BLOCKED: noBuildSystemFound`, `FAILED: Gradle sync
/// failed`), or `Some(None)` when all did. Shapes probed from kotlin-lsp 271.3588.
fn kotlin_import_state(params: &Value) -> Option<Option<String>> {
    if params.str_at("phase") != Some("FINISHED") {
        return None;
    }
    let problems: Vec<String> = params
        .get("folders")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|f| f.str_at("status") != Some("SUCCESS"))
        .map(|f| {
            let status = f.str_at("status").unwrap_or("UNKNOWN");
            match f.str_at("message").filter(|m| !m.is_empty()) {
                Some(message) => format!("{status}: {message}"),
                None => status.to_owned(),
            }
        })
        .collect();
    Some((!problems.is_empty()).then(|| problems.join("; ")))
}

/// Some kotlin-lsp builds never send `intellij/workspaceImportState`; a failed Gradle
/// import shows only as an error `window/showMessage` ("Found 1 JDK's, but none of them
/// is compatible with Gradle…", probed from "Kotlin LSP by JetBrains" 0.1).
fn kotlin_import_error(params: &Value) -> Option<String> {
    if params.get("type") != Some(&Value::Num(1.0)) {
        return None;
    }
    let message = params.str_at("message")?;
    let lower = message.to_lowercase();
    ["gradle", "maven", "jdk", "import"]
        .iter()
        .any(|w| lower.contains(w))
        .then(|| {
            format!(
                "FAILED: {}",
                message.split_whitespace().collect::<Vec<_>>().join(" ")
            )
        })
}

fn loading_message(language: lang::Lang, state: &State, elapsed: Duration) -> String {
    let detail = if !state.message.is_empty() {
        &state.message
    } else if !state.progress.is_empty() {
        &state.progress
    } else {
        "no status yet"
    };
    format!(
        "{} is still loading ({detail}, {} s so far); call again",
        language.display(),
        elapsed.as_secs()
    )
}

pub fn decode_file_uri(uri: &str) -> Option<PathBuf> {
    let encoded = uri.strip_prefix("file://")?;
    if !encoded.starts_with('/') {
        return None;
    }
    let mut bytes = Vec::new();
    let mut it = encoded.bytes();
    while let Some(b) = it.next() {
        if b == b'%' {
            let hi = (it.next()? as char).to_digit(16)?;
            let lo = (it.next()? as char).to_digit(16)?;
            bytes.push((hi * 16 + lo) as u8);
        } else {
            bytes.push(b);
        }
    }
    let path = String::from_utf8(bytes).ok()?;
    #[cfg(windows)]
    {
        let b = path.as_bytes();
        if b.first() == Some(&b'/')
            && b.get(1).is_some_and(u8::is_ascii_alphabetic)
            && b.get(2) == Some(&b':')
        {
            let mut p = path.get(1..)?.replace('/', "\\");
            p.replace_range(..1, &p.get(..1)?.to_ascii_uppercase());
            return Some(PathBuf::from(p));
        }
    }
    Some(PathBuf::from(path))
}
type Pending = HashMap<u64, mpsc::Sender<Value>>;
type Relay = Arc<dyn Fn(&str, &Value) -> Option<Value> + Send + Sync>;
pub struct Client {
    language: lang::Lang,
    /// What a Swift project must not have (DESIGN §6.4).
    swift: Option<crate::confine::Swift>,
    child: Mutex<Child>,
    #[cfg(windows)]
    job: Mutex<Option<Job>>,
    out: Outbox,
    pending: Arc<Mutex<Pending>>,
    pub state: Arc<Mutex<State>>,
    dead: Arc<AtomicBool>,
    next: AtomicU64,
    docs: Mutex<HashMap<PathBuf, (u64, String, u64)>>,
    doc_clock: AtomicU64,
    pub encoding: Mutex<String>,
    pub spawned: Instant,
    pub initialized: Mutex<Duration>,
    index_required: bool,
    /// The project root and what its files looked like at the last call (see `watches`).
    watched: Mutex<(PathBuf, Stamps)>,
    /// The files that rust-analyzer was told of and may not have read yet, each with its text then
    /// (cargo can write `Cargo.lock` again at any time), and when the last of them was told or read.
    unread: Mutex<(Instant, HashMap<PathBuf, ServerText>)>,
    relay: Arc<Mutex<Option<Relay>>>,
}

/// A hash of the text as rust-analyzer has it. `None`: there is no such file.
type ServerText = Option<u64>;
fn server_text(path: &Path) -> ServerText {
    // It takes a file that is not UTF-8 as empty.
    let text = String::from_utf8(std::fs::read(path).ok()?).unwrap_or_default();
    Some(text_hash(&text))
}
/// Without the byte order mark and the carriage returns, of which the server takes out some.
fn text_hash(text: &str) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    for part in text.trim_start_matches('\u{feff}').split('\r') {
        hasher.write(part.as_bytes());
    }
    hasher.finish()
}

/// Modification time and length of each watched file.
type Stamps = HashMap<PathBuf, (std::time::SystemTime, u64)>;

/// Servers that keep the old text of a closed file until the client says it changed: gopls,
/// sourcekit-lsp and rust-analyzer (as it is set here); basedpyright sees a change but not a new file.
fn watches(language: lang::Lang) -> bool {
    matches!(
        language,
        lang::Lang::Swift | lang::Lang::Go | lang::Lang::Python | lang::Lang::Rust
    )
}
fn watched_file(language: lang::Lang, name: &str) -> bool {
    let ext = name.rsplit_once('.').map_or("", |(_, ext)| ext);
    match language {
        lang::Lang::Swift => ext == "swift",
        lang::Lang::Rust => {
            ext == "rs" || matches!(name, "Cargo.toml" | "Cargo.lock" | "rust-analyzer.toml")
        }
        lang::Lang::Go => ext == "go" || matches!(name, "go.mod" | "go.sum" | "go.work"),
        lang::Lang::Python => {
            matches!(ext, "py" | "pyi") || matches!(name, "pyproject.toml" | "pyrightconfig.json")
        }
        _ => false,
    }
}
// ponytail: walks the project on each call; keep a watcher thread if a project is large enough to notice.
fn stamps<'a>(roots: impl IntoIterator<Item = &'a PathBuf>, language: lang::Lang) -> Stamps {
    /// `linked`: a symbolic link led here. Links from there are not followed, or folders that link to
    /// each other would be walked without end.
    fn walk(
        dir: &Path,
        language: lang::Lang,
        root: bool,
        linked: bool,
        seen: &mut HashSet<PathBuf>,
        out: &mut Stamps,
    ) {
        // One root can be inside another.
        if !seen.insert(dir.to_path_buf()) {
            return;
        }
        let entries: Vec<_> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        let rust = language == lang::Lang::Rust;
        let holds = |name| rust && entries.iter().any(|e| e.file_name() == name);
        // Cargo marks its target folder, under any name, but not one that was there before.
        if !root && (holds("CACHEDIR.TAG") || holds("pyvenv.cfg")) {
            // It can be a root too, which comes later.
            seen.remove(dir);
            return;
        }
        let package = holds("Cargo.toml");
        for entry in &entries {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                let skipped = name.starts_with('.')
                    || matches!(&*name, "node_modules" | "__pycache__")
                    // In Rust it can be a module.
                    || name == "venv" && !rust
                    || language == lang::Lang::Go && name == "vendor"
                    || package && name == "target";
                if !skipped {
                    walk(&entry.path(), language, false, linked, seen, out);
                }
            } else if kind.is_symlink() && rust && !watched_file(language, &name) {
                // rust-analyzer follows them too. Not beside a manifest: Bazel and Nix put links to
                // their whole output there. The folders that cargo knows by name are the project's.
                let path = entry.path();
                let real = |path: &Path| std::fs::canonicalize(path).ok();
                if !linked
                    && (!package || matches!(&*name, "src" | "tests" | "benches" | "examples"))
                    && !name.starts_with('.')
                    && path.is_dir()
                    && let (Some(here), Some(target)) = (real(dir), real(&path))
                    && !here.starts_with(&target)
                {
                    walk(&path, language, false, true, seen, out);
                }
            } else if watched_file(language, &name)
                && let Ok(meta) = if rust {
                    std::fs::metadata(entry.path())
                } else {
                    entry.metadata()
                }
                // Not a pipe or a device, which has no end.
                && (!rust || meta.is_file())
                && let Ok(time) = meta.modified()
            {
                out.insert(entry.path(), (time, meta.len()));
            }
        }
    }
    let (mut seen, mut out) = (HashSet::new(), HashMap::new());
    for root in roots {
        walk(root, language, true, false, &mut seen, &mut out);
    }
    out
}
/// The folders whose Rust files the server asks to be told about: also path dependencies outside the
/// project and the output of build scripts.
fn registered_folders(params: &Value) -> Vec<PathBuf> {
    let list = |value: Option<&Value>| value.and_then(Value::as_array).unwrap_or(&[]).to_vec();
    list(params.get("registrations"))
        .iter()
        .filter_map(|registration| registration.get("registerOptions"))
        .flat_map(|options| list(options.get("watchers")))
        .filter_map(|watcher| {
            let folder = watcher.str_at("globPattern")?.strip_suffix("/**/*.rs")?;
            Some(PathBuf::from(folder))
        })
        .collect()
}
/// The `changes` of `workspace/didChangeWatchedFiles`: 1 is created, 2 changed, 3 deleted.
fn changed_files(before: &Stamps, now: &Stamps) -> Vec<Value> {
    now.iter()
        .filter_map(|(path, stamp)| match before.get(path) {
            Some(old) if old == stamp => None,
            None => Some((path, 1)),
            Some(_) => Some((path, 2)),
        })
        .chain(
            before
                .keys()
                .filter(|path| !now.contains_key(*path))
                .map(|path| (path, 3)),
        )
        .map(|(path, kind)| obj(vec![("uri", s(&uri(path))), ("type", number(kind))]))
        .collect()
}
/// Whether there can be a package that was not there before: a new file (its folder may have held only
/// files for another system), or one that was still empty.
fn new_go_package(before: &Stamps, now: &Stamps) -> bool {
    now.iter()
        .any(|(path, (_, len))| *len > 0 && before.get(path).is_none_or(|(_, len)| *len == 0))
}

fn relay_triples(params: &Value) -> Vec<(Value, String, Value)> {
    params
        .as_array()
        .unwrap_or(&[])
        .iter()
        .filter_map(|v| {
            let a = v.as_array()?;
            if a.len() != 3 {
                return None;
            }
            Some((a[0].clone(), a[1].as_str()?.to_owned(), a[2].clone()))
        })
        .collect()
}
fn relay_response(id: Value, body: Value) -> Value {
    array(vec![array(vec![id, body])])
}
fn vue_project(text: &str) -> bool {
    // ponytail: substring test can match a string outside dependencies.
    text.contains("\"vue\"")
}

/// A server that has taken nothing of a message for this long is stuck: it is replaced on the next call.
/// Twice the longest call, because a busy server with one thread reads nothing while it works.
const STUCK: Duration = Duration::from_secs(120);
/// How long rust-analyzer may say that it has not read a file that it was told of.
const UNREAD: Duration = Duration::from_secs(3);
/// Bytes that may wait for a server that does not read.
const QUEUE_LIMIT: usize = 64 * 1024 * 1024;

/// The messages on their way to one server. A thread of its own writes them, so that a server that
/// stops reading its input holds up no caller: a pipe takes only some kilobytes, and a write to a
/// full one has no deadline.
#[derive(Clone)]
struct Outbox {
    queue: mpsc::Sender<Vec<u8>>,
    /// When the piece being written now was begun.
    writing: Arc<Mutex<Option<Instant>>>,
    /// Bytes in the queue, with the message being written.
    waiting: Arc<AtomicUsize>,
    dead: Arc<AtomicBool>,
}
impl Outbox {
    fn new(
        mut stdin: impl Write + Send + 'static,
        pending: Arc<Mutex<Pending>>,
        dead: Arc<AtomicBool>,
    ) -> Self {
        let (queue, messages) = mpsc::channel::<Vec<u8>>();
        let writing = Arc::new(Mutex::new(None));
        let waiting = Arc::new(AtomicUsize::new(0));
        let (progress, left, failed) = (writing.clone(), waiting.clone(), dead.clone());
        std::thread::spawn(move || {
            for message in messages {
                // In pieces, so that a large message to a slow server is seen to move.
                for piece in message.chunks(16 * 1024) {
                    *lock(&progress) = Some(Instant::now());
                    if stdin.write_all(piece).is_err() {
                        failed.store(true, Ordering::SeqCst);
                        lock(&pending).clear();
                        *lock(&progress) = None;
                        return;
                    }
                }
                let _ = stdin.flush();
                *lock(&progress) = None;
                left.fetch_sub(message.len(), Ordering::SeqCst);
            }
        });
        Self {
            queue,
            writing,
            waiting,
            dead,
        }
    }
    /// Never waits. The order of the calls is the order in which the server gets the messages.
    fn send(&self, value: &Value) -> Result<(), Error> {
        if self.dead.load(Ordering::SeqCst) {
            return Err(Error::Stopped);
        }
        let body = json::to_string(value);
        let message = format!("Content-Length: {}\r\n\r\n{body}", body.len());
        // A message of any size may go to a server that has read all before it.
        let before = self.waiting.fetch_add(message.len(), Ordering::SeqCst);
        if before != 0 && before.saturating_add(message.len()) > QUEUE_LIMIT {
            self.waiting.fetch_sub(message.len(), Ordering::SeqCst);
            return Err(Error::Other(
                "the language server is not reading its input; call again".into(),
            ));
        }
        self.queue
            .send(message.into_bytes())
            .map_err(|_| Error::Stopped)
    }
    /// How long the server has taken nothing of what is being written.
    fn stalled(&self) -> Duration {
        lock(&self.writing).map_or(Duration::ZERO, |since| since.elapsed())
    }
}

fn read_message<R: BufRead>(reader: &mut R) -> io::Result<Option<Value>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        if line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((key, value)) = line.split_once(':')
            && key.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse::<usize>().ok();
        }
    }
    let n = length
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing Content-Length"))?;
    if n > 64 * 1024 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "message too large",
        ));
    }
    let mut buf = vec![0; n];
    reader.read_exact(&mut buf)?;
    let text = std::str::from_utf8(&buf)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid UTF-8"))?;
    json::parse(text)
        .map(Some)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
}
fn id_number(v: &Value) -> Option<u64> {
    if let Value::Num(n) = v
        && *n >= 0.0
        && n.fract() == 0.0
    {
        return Some(*n as u64);
    }
    None
}
fn folder(root: &Path) -> Value {
    obj(vec![
        ("uri", s(&uri(root))),
        (
            "name",
            s(&root
                .file_name()
                .unwrap_or(root.as_os_str())
                .to_string_lossy()),
        ),
    ])
}
/// `python` is the interpreter to give to basedpyright (see `python.rs`).
fn server_reply(
    method: &str,
    params: Option<&Value>,
    root: &Path,
    python: Option<&Path>,
) -> Result<Value, ()> {
    match method {
        "workspace/configuration" => Ok(array(
            params
                .and_then(|v| v.get("items"))
                .and_then(Value::as_array)
                .unwrap_or(&[])
                .iter()
                .map(|item| match (item.str_at("section"), python) {
                    (Some("gopls"), _) => obj(vec![("symbolScope", s("workspace"))]),
                    (Some("python"), Some(program)) => {
                        obj(vec![("pythonPath", s(&program.to_string_lossy()))])
                    }
                    _ => Value::Null,
                })
                .collect(),
        )),
        "workspace/applyEdit" => Ok(obj(vec![("applied", Value::Bool(false))])),
        "workspace/workspaceFolders" => Ok(array(vec![folder(root)])),
        "client/registerCapability"
        | "client/unregisterCapability"
        | "window/workDoneProgress/create"
        | "window/showMessageRequest" => Ok(Value::Null),
        _ if method.ends_with("/refresh") => Ok(Value::Null),
        _ => Err(()),
    }
}
fn reader(
    stdout: impl Read,
    out: Outbox,
    pending: Arc<Mutex<Pending>>,
    state: Arc<Mutex<State>>,
    dead: Arc<AtomicBool>,
    context: (PathBuf, lang::Lang, Option<PathBuf>),
    relay: Arc<Mutex<Option<Relay>>>,
) {
    let (root, language, python) = context;
    let mut reader = BufReader::new(stdout);
    while let Ok(Some(msg)) = read_message(&mut reader) {
        if let Some(method) = msg.str_at("method") {
            if let Some(id) = msg.get("id") {
                lock(&state).requests.insert(method.to_string());
                if language == lang::Lang::Rust && method == "client/registerCapability" {
                    let folders = registered_folders(msg.get("params").unwrap_or(&Value::Null));
                    // Before the answer: the server reads these files next.
                    let files = stamps(&folders, language);
                    if !folders.is_empty() {
                        let mut st = lock(&state);
                        st.folders = folders;
                        st.folder_files = files;
                    }
                }
                let answer = match server_reply(method, msg.get("params"), &root, python.as_deref())
                {
                    Ok(v) => obj(vec![
                        ("jsonrpc", s("2.0")),
                        ("id", id.clone()),
                        ("result", v),
                    ]),
                    Err(()) => obj(vec![
                        ("jsonrpc", s("2.0")),
                        ("id", id.clone()),
                        (
                            "error",
                            obj(vec![
                                ("code", Value::Num(-32601.0)),
                                ("message", s("Method not found")),
                            ]),
                        ),
                    ]),
                };
                let _ = out.send(&answer);
            } else if let Some(params) = msg.get("params") {
                if method == "tsserver/request" {
                    for (id, command, args) in relay_triples(params) {
                        let relay = lock(&relay).clone();
                        let out = out.clone();
                        std::thread::spawn(move || {
                            let body = relay
                                .and_then(|f| f(&command, &args))
                                .unwrap_or(Value::Null);
                            let _ = out.send(&obj(vec![
                                ("jsonrpc", s("2.0")),
                                ("method", s("tsserver/response")),
                                ("params", relay_response(id, body)),
                            ]));
                        });
                    }
                    continue;
                }
                let mut st = lock(&state);
                match method {
                    // basedpyright says "Found 83 source files" once its file list exists;
                    // before that workspace/symbol answers an empty list (probed 2026-12-14)
                    "window/logMessage"
                        if params
                            .str_at("message")
                            .is_some_and(|m| m.contains("ource file")) =>
                    {
                        st.quiescent = true;
                        // It says so again when it has taken in a new or a deleted file.
                        st.index_expected = None;
                    }
                    "window/showMessage" if language == lang::Lang::Kotlin => {
                        if let Some(problem) = kotlin_import_error(params) {
                            st.kotlin_import = Some(Some(problem));
                            st.kotlin_importing = false;
                        }
                    }
                    "intellij/workspaceImportState" => match kotlin_import_state(params) {
                        Some(problem) => {
                            st.kotlin_import = Some(problem);
                            st.kotlin_importing = false;
                        }
                        None => st.kotlin_importing = true,
                    },
                    "experimental/serverStatus" => {
                        st.quiescent = matches!(params.get("quiescent"), Some(Value::Bool(true)));
                        st.health = params.str_at("health").unwrap_or("").into();
                        st.message = params.str_at("message").unwrap_or("").into();
                    }
                    "$/progress" => {
                        let old = st.flycheck;
                        st.flycheck = flycheck_transition(old, params, &mut st.flycheck_tokens);
                        if let Some(v) = params.get("value") {
                            if let Some(token) = params.str_at("token") {
                                match v.str_at("kind") {
                                    Some("begin") => {
                                        st.progress_tokens.insert(token.to_owned());
                                    }
                                    Some("end") => {
                                        st.progress_tokens.remove(token);
                                        if token == "backgroundIndexProgress"
                                            || token.starts_with("indexing.")
                                            || token.starts_with("package-reloading.")
                                        {
                                            st.index_ended = Some(Instant::now());
                                            st.index_expected = None;
                                        }
                                    }
                                    _ => (),
                                }
                            }
                            let title = v.str_at("title").unwrap_or("");
                            let message = v.str_at("message").unwrap_or("");
                            if !title.is_empty() || !message.is_empty() {
                                st.progress = [title, message]
                                    .into_iter()
                                    .filter(|x| !x.is_empty())
                                    .collect::<Vec<_>>()
                                    .join(": ");
                            }
                        }
                    }
                    "textDocument/clangd.fileStatus" => {
                        if let Some(path) = params
                            .str_at("uri")
                            .and_then(decode_file_uri)
                            .and_then(|p| crate::tools::canonical(&p).ok())
                        {
                            if params.str_at("state") == Some("idle") {
                                st.busy_files.remove(&path);
                            } else {
                                st.busy_files.insert(path);
                            }
                        }
                    }
                    "textDocument/publishDiagnostics" => {
                        if let Some(path) = params
                            .str_at("uri")
                            .and_then(decode_file_uri)
                            .and_then(|p| crate::tools::canonical(&p).ok())
                        {
                            *st.diagnostic_pushes.entry(path.clone()).or_default() += 1;
                            if let Some(Value::Num(v)) = params.get("version") {
                                st.diagnostic_versions.insert(path.clone(), *v as u64);
                            }
                            if let Some(items) = params.get("diagnostics").and_then(Value::as_array)
                            {
                                st.diagnostics.insert(path, items.to_vec());
                            }
                        }
                    }
                    _ => (),
                }
            }
        } else if let Some(id) = msg.get("id").and_then(id_number)
            && let Some(tx) = lock(&pending).remove(&id)
        {
            let _ = tx.send(msg);
        }
    }
    dead.store(true, Ordering::SeqCst);
    lock(&pending).clear();
}
impl Client {
    pub fn start(
        root: &Path,
        home: &Path,
        language: lang::Lang,
        deadline: Instant,
        command: lang::ServerCommand,
        stopping: &AtomicBool,
    ) -> Result<Arc<Self>, Error> {
        let mut hash = 0xcbf29ce484222325u64;
        for b in root.to_string_lossy().bytes() {
            hash = (hash ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
        std::fs::create_dir_all(home.join("logs")).map_err(|e| Error::Other(e.to_string()))?;
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(
                home.join("logs")
                    .join(format!("{}-{hash:016x}.log", language.name())),
            )
            .map_err(|e| Error::Other(e.to_string()))?;
        if matches!(language, lang::Lang::TypeScript | lang::Lang::Vue) && !command.env.is_empty() {
            lang::write_node_guard(home).map_err(Error::Other)?;
        }
        let swift = (language == lang::Lang::Swift).then(|| crate::confine::Swift::new(root, home));
        if let Some(swift) = &swift {
            swift.check_root().map_err(Error::Other)?;
        }
        #[cfg(any(target_os = "macos", windows))]
        let command = if language == lang::Lang::Cpp {
            crate::confine::clangd(command, root, home).map_err(Error::Other)?
        } else {
            command
        };
        let mut cmd = Command::new(&command.program);
        cmd.args(&command.args);
        cmd.envs(command.env.iter().map(|(k, v)| (k, v)));
        let python = command
            .env
            .iter()
            .any(|(key, _)| *key == crate::python::ENV)
            .then(crate::daemon::program)
            .transpose()
            .map_err(|e| Error::Other(e.to_string()))?;
        cmd.current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::from(log));
        lang::no_window(&mut cmd);
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        // Before the server reads them: a change from here on is reported to it.
        let before = if watches(language) {
            stamps([&root.to_path_buf()], language)
        } else {
            HashMap::new()
        };
        let spawned = Instant::now();
        #[cfg(windows)]
        let (mut child, job) = if language == lang::Lang::Cpp
            && !crate::confine::clangd_is_free(home)
        {
            let (child, job) = spawn_alone(&mut cmd, home).map_err(|e| {
                    Error::Other(format!(
                        "clangd was not started: it could not be kept from starting programs of the project ({e}). For projects you trust, write `cpp.use_project_tools = true` in {}",
                        home.join("config").display()
                    ))
                })?;
            (child, Some(job))
        } else {
            let child = cmd.spawn().map_err(|e| Error::Other(e.to_string()))?;
            let job = Job::attach(&child, home, None);
            (child, job)
        };
        #[cfg(not(windows))]
        let mut child = cmd.spawn().map_err(|e| Error::Other(e.to_string()))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| Error::Other("server stdin unavailable".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| Error::Other("server stdout unavailable".into()))?;
        let pending = Arc::new(Mutex::new(HashMap::new()));
        let state = Arc::new(Mutex::new(State::default()));
        let dead = Arc::new(AtomicBool::new(false));
        let out = Outbox::new(stdin, pending.clone(), dead.clone());
        let relay = Arc::new(Mutex::new(None));
        {
            let (o, p, s, d, r) = (
                out.clone(),
                pending.clone(),
                state.clone(),
                dead.clone(),
                root.to_path_buf(),
            );
            let relay = relay.clone();
            std::thread::spawn(move || reader(stdout, o, p, s, d, (r, language, python), relay));
        }
        let c = Arc::new(Self {
            language,
            swift,
            child: Mutex::new(child),
            #[cfg(windows)]
            job: Mutex::new(job),
            out,
            pending,
            state,
            dead,
            next: AtomicU64::new(1),
            docs: Mutex::new(HashMap::new()),
            doc_clock: AtomicU64::new(0),
            encoding: Mutex::new("utf-16".into()),
            spawned,
            initialized: Mutex::new(Duration::ZERO),
            watched: Mutex::new((root.to_path_buf(), before)),
            unread: Mutex::new((Instant::now(), HashMap::new())),
            index_required: language == lang::Lang::Swift
                || language == lang::Lang::Cpp
                    && [
                        "compile_commands.json",
                        "build/compile_commands.json",
                        "compile_flags.txt",
                    ]
                    .iter()
                    .any(|p| root.join(p).is_file()),
            relay,
        });
        let bool_true = || Value::Bool(true);
        // The user can turn off what runs code of the project (DESIGN §6.4).
        let run_code = lang::config_flag(home, "rust.run_build_code") != Some(false);
        let enable = |on: bool| obj(vec![("enable", Value::Bool(on))]);
        let params = obj(vec![
            ("processId", number(u64::from(std::process::id()))),
            ("rootUri", s(&uri(root))),
            ("workspaceFolders", array(vec![folder(root)])),
            (
                "capabilities",
                obj(vec![
                    (
                        "general",
                        obj(vec![(
                            "positionEncodings",
                            array(vec![s("utf-8"), s("utf-16")]),
                        )]),
                    ),
                    (
                        "experimental",
                        obj(vec![("serverStatusNotification", bool_true())]),
                    ),
                    ("window", obj(vec![("workDoneProgress", bool_true())])),
                    (
                        "workspace",
                        obj(vec![
                            ("configuration", bool_true()),
                            (
                                "didChangeWatchedFiles",
                                obj(vec![("dynamicRegistration", bool_true())]),
                            ),
                            (
                                "workspaceEdit",
                                obj(vec![
                                    ("documentChanges", bool_true()),
                                    ("failureHandling", s("abort")),
                                ]),
                            ),
                        ]),
                    ),
                    (
                        "textDocument",
                        obj(vec![
                            (
                                "documentSymbol",
                                obj(vec![("hierarchicalDocumentSymbolSupport", bool_true())]),
                            ),
                            ("rename", obj(vec![("prepareSupport", bool_true())])),
                            (
                                "publishDiagnostics",
                                obj(vec![("versionSupport", bool_true())]),
                            ),
                            (
                                "diagnostic",
                                obj(vec![("dynamicRegistration", bool_true())]),
                            ),
                        ]),
                    ),
                ]),
            ),
            (
                "initializationOptions",
                match language {
                    lang::Lang::Rust => obj(vec![
                        ("files", obj(vec![("watcher", s("client"))])),
                        (
                            "workspace",
                            obj(vec![(
                                "symbol",
                                obj(vec![("search", obj(vec![("kind", s("all_symbols"))]))]),
                            )]),
                        ),
                        ("checkOnSave", Value::Bool(run_code)),
                        ("cargo", obj(vec![("buildScripts", enable(run_code))])),
                        ("procMacro", enable(run_code)),
                        ("cachePriming", enable(false)),
                    ]),
                    lang::Lang::Go => obj(vec![("symbolScope", s("workspace"))]),
                    lang::Lang::TypeScript => {
                        let mut ts = vec![("useSyntaxServer", s("never"))];
                        if let Some(path) = &command.tsserver {
                            ts.push(("path", s(&path.to_string_lossy())));
                        }
                        let mut options = vec![
                            ("tsserver", obj(ts)),
                            ("disableAutomaticTypingAcquisition", Value::Bool(true)),
                        ];
                        if std::fs::read_to_string(root.join("package.json"))
                            .is_ok_and(|s| vue_project(&s))
                            && let Some(package) = lang::vue_package(home)
                        {
                            options.push((
                                "plugins",
                                array(vec![obj(vec![
                                    ("name", s("@vue/typescript-plugin")),
                                    ("location", s(&package.to_string_lossy())),
                                    ("languages", array(vec![s("vue")])),
                                ])]),
                            ));
                        }
                        obj(options)
                    }
                    lang::Lang::Vue => obj(vec![(
                        "typescript",
                        obj(vec![(
                            "tsdk",
                            s(&command
                                .tsserver
                                .as_ref()
                                .and_then(|p| p.parent())
                                .unwrap_or(Path::new(""))
                                .to_string_lossy()),
                        )]),
                    )]),
                    lang::Lang::Cpp => obj(vec![("clangdFileStatus", bool_true())]),
                    lang::Lang::Python | lang::Lang::Kotlin | lang::Lang::Swift => Value::Null,
                },
            ),
        ]);
        let timeout = deadline.saturating_duration_since(Instant::now());
        // A server can take minutes to start; `tocapu stop` does not wait for that.
        let result = c.request_unless(stopping, "initialize", params, timeout)?;
        *lock(&c.initialized) = spawned.elapsed();
        if let Some(enc) = result
            .get("capabilities")
            .and_then(|v| v.str_at("positionEncoding"))
        {
            *lock(&c.encoding) = enc.into();
        }
        c.notify("initialized", obj(vec![]))?;
        Ok(c)
    }
    /// Why a reference search on this server would miss uses: kotlin-lsp has no
    /// project model when its build import failed or found no build system.
    pub fn model_problem(&self) -> Option<String> {
        let problem = lock(&self.state).kotlin_import.clone()??;
        Some(format!(
            "{} has no project model here ({problem}), so it would miss uses; references and rename are refused. Make the build import (a JDK the build accepts, its plugins reachable), or search the text",
            self.language.display()
        ))
    }
    pub fn alive(&self) -> bool {
        !self.dead.load(Ordering::SeqCst)
            && !self.stuck()
            && lock(&self.child).try_wait().is_ok_and(|s| s.is_none())
    }
    /// The process runs, but no longer reads what it is sent.
    pub fn stuck(&self) -> bool {
        self.out.stalled() >= STUCK
    }
    pub fn set_relay(&self, relay: Relay) {
        *lock(&self.relay) = Some(relay);
    }
    pub fn notify(&self, method: &str, params: Value) -> Result<(), Error> {
        self.out.send(&obj(vec![
            ("jsonrpc", s("2.0")),
            ("method", s(method)),
            ("params", params),
        ]))
    }
    pub fn request(&self, method: &str, params: Value, timeout: Duration) -> Result<Value, Error> {
        self.request_unless(&AtomicBool::new(false), method, params, timeout)
    }
    /// Gives up as soon as `stopping` is set.
    fn request_unless(
        &self,
        stopping: &AtomicBool,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, Error> {
        if !self.alive() {
            return Err(Error::Stopped);
        }
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel();
        lock(&self.pending).insert(id, tx);
        // Sent after the id is in `pending`: a server that dies meanwhile is seen here or empties the map.
        if let Err(e) = self.out.send(&obj(vec![
            ("jsonrpc", s("2.0")),
            ("id", number(id)),
            ("method", s(method)),
            ("params", params),
        ])) {
            lock(&self.pending).remove(&id);
            return Err(e);
        }
        let end = Instant::now() + timeout;
        let answer = loop {
            let left = end.saturating_duration_since(Instant::now());
            let answer = rx.recv_timeout(left.min(Duration::from_millis(100)));
            if answer != Err(mpsc::RecvTimeoutError::Timeout)
                || left.is_zero()
                || stopping.load(Ordering::SeqCst)
            {
                break answer;
            }
        };
        match answer {
            Ok(msg) => {
                if let Some(err) = msg.get("error") {
                    let code = match err.get("code") {
                        Some(Value::Num(n)) => *n as i64,
                        _ => 0,
                    };
                    Err(Error::Rpc(
                        code,
                        err.str_at("message").unwrap_or("unknown error").into(),
                    ))
                } else {
                    Ok(msg.get("result").cloned().unwrap_or(Value::Null))
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                lock(&self.pending).remove(&id);
                let _ = self.notify("$/cancelRequest", obj(vec![("id", number(id))]));
                Err(Error::Timeout)
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(Error::Stopped),
        }
    }
    pub fn rename_request(
        &self,
        method: &str,
        params: Value,
        deadline: Instant,
    ) -> Result<Value, Error> {
        for attempt in 0..=3 {
            let timeout = deadline.saturating_duration_since(Instant::now());
            if timeout.is_zero() {
                return Err(Error::Timeout);
            }
            let result = self.request(method, params.clone(), timeout);
            if matches!(result, Err(Error::Rpc(-32801 | -32802, _))) && attempt < 3 {
                let pause = Duration::from_millis(200);
                if deadline.saturating_duration_since(Instant::now()) < pause {
                    return Err(Error::Timeout);
                }
                std::thread::sleep(pause);
            } else {
                return result;
            }
        }
        Err(Error::Timeout)
    }
    pub fn open(&self, path: &Path, text: &str) -> Result<bool, Error> {
        if let Some(swift) = &self.swift {
            swift.check_file(path).map_err(Error::Other)?;
        }
        let mut docs = lock(&self.docs);
        let uri = s(&uri(path));
        let used = self.doc_clock.fetch_add(1, Ordering::Relaxed);
        if let Some((version, old, last_used)) = docs.get_mut(path) {
            *last_used = used;
            if old != text {
                *version += 1;
                self.notify(
                    "textDocument/didChange",
                    obj(vec![
                        (
                            "textDocument",
                            obj(vec![("uri", uri), ("version", number(*version))]),
                        ),
                        ("contentChanges", array(vec![obj(vec![("text", s(text))])])),
                    ]),
                )?;
                *old = text.into();
                return Ok(true);
            }
            return Ok(false);
        } else {
            if docs.len() >= 64
                && let Some(oldest) = docs.iter().min_by_key(|(_, v)| v.2).map(|(p, _)| p.clone())
            {
                self.notify(
                    "textDocument/didClose",
                    obj(vec![(
                        "textDocument",
                        obj(vec![("uri", s(&self::uri(&oldest)))]),
                    )]),
                )?;
                docs.remove(&oldest);
            }
            self.notify(
                "textDocument/didOpen",
                obj(vec![(
                    "textDocument",
                    obj(vec![
                        ("uri", uri),
                        ("languageId", s(self.language.language_id(path))),
                        ("version", number(1)),
                        ("text", s(text)),
                    ]),
                )]),
            )?;
            docs.insert(path.to_path_buf(), (1, text.into(), used));
        }
        Ok(true)
    }
    /// Version of the text last sent for this file.
    pub fn version(&self, path: &Path) -> Option<u64> {
        lock(&self.docs).get(path).map(|d| d.0)
    }
    /// Tells the server a file was written.
    pub fn saved(&self, path: &Path) {
        let doc = obj(vec![("uri", s(&uri(path)))]);
        let _ = self.notify("textDocument/didSave", obj(vec![("textDocument", doc)]));
    }
    pub fn has_open_documents(&self) -> bool {
        !lock(&self.docs).is_empty()
    }
    /// Tells a server that watches nothing itself which files other programs changed since the last call.
    fn outside_changes(&self) {
        if !watches(self.language) {
            return;
        }
        let mut watched = lock(&self.watched);
        let (folders, files) = {
            let mut st = lock(&self.state);
            (st.folders.clone(), std::mem::take(&mut st.folder_files))
        };
        for (path, stamp) in files {
            watched.1.entry(path).or_insert(stamp);
        }
        let now = stamps(std::iter::once(&watched.0).chain(&folders), self.language);
        let changes = changed_files(&watched.1, &now);
        if !changes.is_empty() {
            let unread = if self.language == lang::Lang::Rust {
                self.closed_files(&changes)
            } else {
                Vec::new()
            };
            let new_or_gone = now.len() != watched.1.len()
                || now.keys().any(|path| !watched.1.contains_key(path));
            // Before the message: its answer may come at once.
            if self.language == lang::Lang::Swift
                || self.language == lang::Lang::Python && new_or_gone
            {
                lock(&self.state).index_expected = Some(Instant::now());
            }
            let told = self.notify(
                "workspace/didChangeWatchedFiles",
                obj(vec![("changes", array(changes))]),
            );
            if told.is_err() {
                // The old stamps stay, so the next call reports the same changes.
                return;
            }
            if !unread.is_empty() {
                let texts: Vec<_> = unread
                    .into_iter()
                    .map(|path| (server_text(&path), path))
                    .collect();
                let mut unread = lock(&self.unread);
                unread.0 = Instant::now();
                unread
                    .1
                    .extend(texts.into_iter().map(|(text, path)| (path, text)));
            }
            if self.language == lang::Lang::Go {
                if new_go_package(&watched.1, &now) {
                    self.reload_folder(&watched.0);
                }
                self.apply_watched(&now);
            }
        }
        watched.1 = now;
    }
    /// The changed files that the server reads from the disk: not one that is open.
    fn closed_files(&self, changes: &[Value]) -> Vec<PathBuf> {
        let mut docs = lock(&self.docs);
        let mut closed = Vec::new();
        for path in changes
            .iter()
            .filter_map(|change| decode_file_uri(change.str_at("uri")?))
        {
            if docs.contains_key(&path) {
                if path.exists() {
                    continue;
                }
                let doc = obj(vec![("uri", s(&uri(&path)))]);
                let _ = self.notify("textDocument/didClose", obj(vec![("textDocument", doc)]));
                docs.remove(&path);
            }
            closed.push(path);
        }
        closed
    }
    /// Asks for the files that the server may not have read; `true`: none is left. Each is asked for,
    /// because one whose text is the same as before says nothing about the others.
    fn has_read_all(&self, deadline: Instant) -> bool {
        let files = lock(&self.unread).1.clone();
        let mut silent = false;
        for (path, text) in files {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.has_read(&path, text, left) {
                Some(true) => {
                    let mut unread = lock(&self.unread);
                    // Not if the server was told of it again meanwhile.
                    if unread.1.get(&path) == Some(&text) {
                        unread.1.remove(&path);
                        unread.0 = Instant::now();
                    }
                }
                Some(false) => {}
                None => silent = true,
            }
            if left.is_zero() {
                return false;
            }
        }
        let mut unread = lock(&self.unread);
        // A file that the server leaves out (`files.exclude`) is never read.
        if !silent && unread.0.elapsed() >= UNREAD {
            unread.1.clear();
        }
        unread.1.is_empty()
    }
    /// Whether the server has read this file since it was told of it. `None`: it gave no answer.
    fn has_read(&self, path: &Path, text: ServerText, timeout: Duration) -> Option<bool> {
        let answer = self.request(
            "rust-analyzer/viewFileText",
            obj(vec![("uri", s(&uri(path)))]),
            timeout,
        );
        let known = match answer {
            Ok(Value::Str(text)) => Some(text_hash(&text)),
            // A server that does not know this request.
            Err(Error::Rpc(-32601, _)) => return Some(true),
            Err(Error::Rpc(-32801, _)) => return Some(false),
            Err(Error::Rpc(..)) => None,
            Ok(_) => return Some(false),
            Err(_) => return None,
        };
        Some(known == text || known == server_text(path))
    }
    /// gopls 0.25 does not look for packages in a folder that it did not know. Taken out and put in
    /// again, the project is loaded anew inside gopls, and the next request waits for that (0.1 s; 1.4 s
    /// with 1,500 packages, measured).
    fn reload_folder(&self, root: &Path) {
        let folders = || array(vec![folder(root)]);
        let _ = self.notify(
            "workspace/didChangeWorkspaceFolders",
            obj(vec![(
                "event",
                obj(vec![("added", folders()), ("removed", folders())]),
            )]),
        );
    }
    /// gopls 0.25 puts such a message aside for a moment and would answer from the old text; any
    /// event of an editor makes it take the changes in first (`didModifyFiles` in its
    /// internal/server/text_synchronization.go).
    fn apply_watched(&self, files: &Stamps) {
        let docs = lock(&self.docs);
        if let Some(path) = docs.keys().next() {
            self.saved(path);
            return;
        }
        let source = files
            .keys()
            .filter(|path| path.extension().is_some_and(|ext| ext == "go"))
            // Not a link: it can lead out of the project or to a device that never ends.
            .filter(|path| std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file()))
            .find_map(|path| Some((path, std::fs::read_to_string(path).ok()?)));
        if let Some((path, text)) = source {
            let uri = s(&uri(path));
            let _ = self.notify(
                "textDocument/didOpen",
                obj(vec![(
                    "textDocument",
                    obj(vec![
                        ("uri", uri.clone()),
                        ("languageId", s(self.language.language_id(path))),
                        ("version", number(1)),
                        ("text", s(&text)),
                    ]),
                )]),
            );
            let _ = self.notify(
                "textDocument/didClose",
                obj(vec![("textDocument", obj(vec![("uri", uri)]))]),
            );
        }
    }
    pub fn wait_loaded(&self, deadline: Instant) -> Result<(), String> {
        self.outside_changes();
        let python = self.language == lang::Lang::Python;
        let kotlin = self.language == lang::Lang::Kotlin;
        if self.language != lang::Lang::Rust && !python && !kotlin && !self.index_required {
            return Ok(());
        }
        loop {
            let st = lock(&self.state);
            // kotlin-lsp answers references with an empty list until its build import and
            // the index after it end. A server that never sends the import state (older
            // builds import inside `initialize`) is taken as loaded 10 s after start once
            // no progress runs.
            if kotlin
                && st.progress_tokens.is_empty()
                && !st.kotlin_importing
                && (st.kotlin_import.is_some() || self.spawned.elapsed() >= Duration::from_secs(10))
            {
                return Ok(());
            }
            if self.index_required {
                let active = st.progress_tokens.iter().any(|token| match self.language {
                    lang::Lang::Cpp => token == "backgroundIndexProgress",
                    lang::Lang::Swift => {
                        token.starts_with("indexing.") || token.starts_with("package-reloading.")
                    }
                    _ => false,
                });
                // sourcekit-lsp began its index 5 s after start here, and answers with a partial
                // list until then. ponytail: fixed waits; an index that begins later is not seen.
                let first = if self.language == lang::Lang::Swift {
                    15
                } else {
                    3
                };
                let settled = match st.index_ended {
                    Some(t) => t.elapsed() >= Duration::from_secs(1),
                    None => self.spawned.elapsed() >= Duration::from_secs(first),
                };
                // After a change the index run must be seen to end; ponytail: 5 s if none starts.
                let pending = st
                    .index_expected
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(5));
                if !active && settled && !pending {
                    return Ok(());
                }
            }
            let listing = python
                && st
                    .index_expected
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(3));
            // ponytail: Python falls back to 5 s after start if the log line never comes
            if !self.index_required
                && !listing
                && (st.quiescent && st.health != "error"
                    || python && self.spawned.elapsed() > Duration::from_secs(5))
            {
                drop(st);
                if lock(&self.unread).1.is_empty() {
                    return Ok(());
                }
                // Then the status is looked at again: by now it says so if the project is reloaded.
                if !self.has_read_all(deadline) {
                    if !self.alive() {
                        return Err(Error::Stopped.to_string());
                    }
                    if deadline <= Instant::now() {
                        return Err(Error::Timeout.to_string());
                    }
                    let waited = lock(&self.unread).0.elapsed();
                    std::thread::sleep(
                        (waited / 4).clamp(Duration::from_millis(2), Duration::from_millis(50)),
                    );
                }
                continue;
            }
            if Instant::now() >= deadline {
                return Err(loading_message(self.language, &st, self.spawned.elapsed()));
            }
            drop(st);
            if !self.alive() {
                return Err(Error::Stopped.to_string());
            }
            std::thread::sleep(
                Duration::from_millis(50).min(deadline.saturating_duration_since(Instant::now())),
            );
        }
    }
    // ponytail: re-reads every open file (at most 64); compare size and mtime first if a profile shows it
    pub fn sync_open(&self) -> Result<Vec<PathBuf>, Error> {
        let mut docs = lock(&self.docs);
        let paths: Vec<_> = docs.keys().cloned().collect();
        let mut changed = Vec::new();
        for path in paths {
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    if let Some((version, old, _)) = docs.get_mut(&path)
                        && *old != text
                    {
                        let next = version.saturating_add(1);
                        self.notify(
                            "textDocument/didChange",
                            obj(vec![
                                (
                                    "textDocument",
                                    obj(vec![("uri", s(&uri(&path))), ("version", number(next))]),
                                ),
                                ("contentChanges", array(vec![obj(vec![("text", s(&text))])])),
                            ]),
                        )?;
                        *version = next;
                        *old = text;
                        changed.push(path);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    self.notify(
                        "textDocument/didClose",
                        obj(vec![("textDocument", obj(vec![("uri", s(&uri(&path)))]))]),
                    )?;
                    docs.remove(&path);
                }
                Err(e) => return Err(Error::Other(e.to_string())),
            }
        }
        Ok(changed)
    }
    pub fn references(
        &self,
        path: &Path,
        position: Value,
        deadline: Instant,
    ) -> Result<Value, Error> {
        for attempt in 0..=3 {
            let timeout = deadline.saturating_duration_since(Instant::now());
            if timeout.is_zero() {
                return Err(Error::Timeout);
            }
            let result = self.request(
                "textDocument/references",
                obj(vec![
                    ("textDocument", obj(vec![("uri", s(&uri(path)))])),
                    ("position", position.clone()),
                    (
                        "context",
                        obj(vec![("includeDeclaration", Value::Bool(false))]),
                    ),
                ]),
                timeout,
            );
            if matches!(result, Err(Error::Rpc(-32801, _))) && attempt < 3 {
                let pause = Duration::from_millis(200);
                if deadline.saturating_duration_since(Instant::now()) < pause {
                    return Err(Error::Timeout);
                }
                std::thread::sleep(pause);
            } else {
                return result;
            }
        }
        Err(Error::Timeout)
    }
    /// Until rust-analyzer has read the project's folders and watches them it answers `null` for
    /// every file (a file without symbols gets `[]`): that is asked for again until it is ready.
    pub fn symbols(&self, path: &Path, deadline: Instant) -> Result<Value, Error> {
        let ready = || self.language != lang::Lang::Rust || lock(&self.state).quiescent;
        let mut loading = false;
        loop {
            let ready_before = ready();
            let res = self.symbols_now(path, deadline);
            loading = match &res {
                Ok(Value::Null) => !(ready_before && ready()),
                Err(Error::Timeout) => loading,
                _ => false,
            };
            if !loading {
                return res;
            }
            let pause = Duration::from_millis(200);
            if deadline.saturating_duration_since(Instant::now()) < pause {
                let state = lock(&self.state);
                let elapsed = self.spawned.elapsed();
                return Err(Error::Loading(loading_message(
                    self.language,
                    &state,
                    elapsed,
                )));
            }
            std::thread::sleep(pause);
        }
    }
    /// For an outline that the answer can do without: `null` while the server loads.
    pub fn symbols_now(&self, path: &Path, deadline: Instant) -> Result<Value, Error> {
        for attempt in 0..=3 {
            let timeout = deadline.saturating_duration_since(Instant::now());
            if timeout.is_zero() {
                return Err(Error::Timeout);
            }
            let res = self.request(
                "textDocument/documentSymbol",
                obj(vec![("textDocument", obj(vec![("uri", s(&uri(path)))]))]),
                timeout,
            );
            if matches!(res, Err(Error::Rpc(-32801, _))) && attempt < 3 {
                let pause = Duration::from_millis(200);
                if deadline.saturating_duration_since(Instant::now()) < pause {
                    return Err(Error::Timeout);
                }
                std::thread::sleep(pause);
            } else {
                return res;
            }
        }
        Err(Error::Timeout)
    }
    pub fn status_text(&self) -> String {
        let stalled = self.out.stalled().as_secs();
        if stalled >= 5 {
            return format!("not reading its input for {stalled} s");
        }
        let st = lock(&self.state);
        if !st.message.is_empty() {
            st.message.clone()
        } else if !st.progress.is_empty() {
            st.progress.clone()
        } else if !st.health.is_empty() {
            st.health.clone()
        } else {
            "starting".into()
        }
    }
    pub fn stop(&self) -> Option<i32> {
        let _ = self.request("shutdown", Value::Null, Duration::from_secs(2));
        let _ = self.notify("exit", Value::Null);
        let start = Instant::now();
        let mut child = lock(&self.child);
        while start.elapsed() < Duration::from_secs(1) {
            if child.try_wait().ok().flatten().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        #[cfg(unix)]
        unsafe {
            kill(-(child.id() as i32), 9);
        }
        #[cfg(windows)]
        drop(lock(&self.job).take());
        let _ = child.kill();
        child.wait().ok().and_then(|s| s.code())
    }
}
#[cfg(unix)]
unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}
impl Drop for Client {
    fn drop(&mut self) {
        let child = self.child.get_mut().unwrap_or_else(|e| e.into_inner());
        #[cfg(unix)]
        unsafe {
            kill(-(child.id() as i32), 9);
        }
        #[cfg(windows)]
        drop(self.job.get_mut().unwrap_or_else(|e| e.into_inner()).take());
        let _ = child.kill();
        let _ = child.wait();
    }
}

#[cfg(windows)]
pub struct Job(*mut std::ffi::c_void);
#[cfg(windows)]
unsafe impl Send for Job {}
#[cfg(windows)]
#[repr(C)]
struct BasicLimits {
    per_process: i64,
    per_job: i64,
    flags: u32,
    min_working: usize,
    max_working: usize,
    active: u32,
    affinity: usize,
    priority: u32,
    scheduling: u32,
}
#[cfg(windows)]
#[repr(C)]
struct IoCounters {
    read_ops: u64,
    write_ops: u64,
    other_ops: u64,
    read_bytes: u64,
    write_bytes: u64,
    other_bytes: u64,
}
#[cfg(windows)]
#[repr(C)]
struct ExtendedLimits {
    basic: BasicLimits,
    io: IoCounters,
    process_memory: usize,
    job_memory: usize,
    peak_process: usize,
    peak_job: usize,
}
#[cfg(windows)]
#[repr(C)]
struct ThreadEntry {
    size: u32,
    usage: u32,
    thread: u32,
    process: u32,
    base_priority: i32,
    delta_priority: i32,
    flags: u32,
}
#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(
        attributes: *mut std::ffi::c_void,
        name: *const u16,
    ) -> *mut std::ffi::c_void;
    fn SetInformationJobObject(
        job: *mut std::ffi::c_void,
        class: i32,
        info: *const std::ffi::c_void,
        length: u32,
    ) -> i32;
    fn AssignProcessToJobObject(job: *mut std::ffi::c_void, process: *mut std::ffi::c_void) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, process: u32) -> *mut std::ffi::c_void;
    fn Thread32First(snapshot: *mut std::ffi::c_void, entry: *mut ThreadEntry) -> i32;
    fn Thread32Next(snapshot: *mut std::ffi::c_void, entry: *mut ThreadEntry) -> i32;
    fn OpenThread(access: u32, inherit: i32, thread: u32) -> *mut std::ffi::c_void;
    fn ResumeThread(thread: *mut std::ffi::c_void) -> u32;
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
}
#[cfg(windows)]
impl Job {
    /// `most` is how many processes there can be in it at once: Windows refuses to start another.
    fn attach(child: &Child, home: &Path, most: Option<u32>) -> Option<Self> {
        use std::os::windows::io::AsRawHandle;
        unsafe {
            let handle = CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
            if handle.is_null() {
                crate::daemon::log(home, "daemon.log", "server job creation failed");
                return None;
            }
            let mut limits: ExtendedLimits = std::mem::zeroed();
            limits.basic.flags = 0x2000;
            if let Some(most) = most {
                limits.basic.flags |= 0x8;
                limits.basic.active = most;
            }
            if SetInformationJobObject(
                handle,
                9,
                (&limits as *const ExtendedLimits).cast(),
                std::mem::size_of::<ExtendedLimits>() as u32,
            ) == 0
                || AssignProcessToJobObject(handle, child.as_raw_handle()) == 0
            {
                CloseHandle(handle);
                crate::daemon::log(home, "daemon.log", "server job assignment failed");
                return None;
            }
            Some(Self(handle))
        }
    }
}
/// Starts a program that can start no other: it is created suspended, put into a job that holds one
/// process, and only then runs. Without a console, because Windows starts a program for that too. A
/// shim that starts the real program ends here.
#[cfg(windows)]
pub fn spawn_alone(command: &mut Command, home: &Path) -> io::Result<(Child, Job)> {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x8;
    const CREATE_SUSPENDED: u32 = 0x4;
    let mut child = command
        .creation_flags(DETACHED_PROCESS | CREATE_SUSPENDED)
        .spawn()?;
    let job = Job::attach(&child, home, Some(1))
        .ok_or_else(|| io::Error::other("no job object"))
        .and_then(|job| resume(child.id()).map(|()| job));
    match job {
        Ok(job) => Ok((child, job)),
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            Err(e)
        }
    }
}
/// The standard library gives no handle to the first thread of a child, so it is looked up.
#[cfg(windows)]
fn resume(process: u32) -> io::Result<()> {
    const THREADS: u32 = 0x4;
    const SUSPEND_RESUME: u32 = 0x2;
    let mut resumed = false;
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(THREADS, 0);
        if snapshot as isize == -1 {
            return Err(io::Error::last_os_error());
        }
        let mut entry: ThreadEntry = std::mem::zeroed();
        entry.size = std::mem::size_of::<ThreadEntry>() as u32;
        let mut more = Thread32First(snapshot, &mut entry);
        while more != 0 {
            if entry.process == process {
                let thread = OpenThread(SUSPEND_RESUME, 0, entry.thread);
                if !thread.is_null() {
                    resumed |= ResumeThread(thread) != u32::MAX;
                    CloseHandle(thread);
                }
            }
            entry.size = std::mem::size_of::<ThreadEntry>() as u32;
            more = Thread32Next(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }
    resumed
        .then_some(())
        .ok_or_else(|| io::Error::other("its first thread did not start"))
}
#[cfg(windows)]
impl Drop for Job {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kotlin_import_states() {
        let state = |text: &str| kotlin_import_state(&json::parse(text).unwrap());
        assert_eq!(state(r#"{"phase":"IMPORTING","folders":[]}"#), None);
        assert_eq!(
            state(
                r#"{"phase":"FINISHED","folders":[{"folderUri":"file:///a/","tool":"gradle","status":"SUCCESS"}]}"#
            ),
            Some(None)
        );
        assert_eq!(
            state(
                r#"{"phase":"FINISHED","folders":[{"folderUri":"file:///a/","tool":"gradle","status":"FAILED","message":"Gradle sync failed"}]}"#
            ),
            Some(Some("FAILED: Gradle sync failed".into()))
        );
        assert_eq!(
            state(
                r#"{"phase":"FINISHED","folders":[{"folderUri":"file:///a/","status":"BLOCKED","message":"noBuildSystemFound"}]}"#
            ),
            Some(Some("BLOCKED: noBuildSystemFound".into()))
        );
        let error = |text: &str| kotlin_import_error(&json::parse(text).unwrap());
        assert_eq!(
            error(
                r#"{"type":1,"message":"Found 1 JDK's, but none of them is compatible with Gradle: Gradle 7.6.2. \nPlease install a valid Java 19 distribution."}"#
            ),
            Some("FAILED: Found 1 JDK's, but none of them is compatible with Gradle: Gradle 7.6.2. Please install a valid Java 19 distribution.".into())
        );
        assert_eq!(
            error(r#"{"type":3,"message":"Gradle import started"}"#),
            None
        );
        assert_eq!(error(r#"{"type":1,"message":"Out of memory"}"#), None);
    }

    #[test]
    fn vue_relay_and_project() {
        let triples = relay_triples(
            &json::parse(r#"[[1,"_vue:projectInfo",{"file":"x"}],[2,"other",null]]"#).unwrap(),
        );
        assert_eq!(triples.len(), 2);
        assert_eq!(triples[0].1, "_vue:projectInfo");
        assert_eq!(
            relay_response(triples[0].0.clone(), Value::Null),
            json::parse("[[1,null]]").unwrap()
        );
        assert!(vue_project(r#"{"dependencies":{"vue":"3"}}"#));
        assert!(!vue_project(r#"{"dependencies":{"vue-router":"4"}}"#));
    }
    #[test]
    fn folders_that_rust_analyzer_registers() {
        let params = json::parse(
            r#"{"registrations":[{"id":"w","method":"workspace/didChangeWatchedFiles","registerOptions":{"watchers":[
                {"globPattern":"/Users/me/acme/**/*.rs"},{"globPattern":"/Users/me/acme/**/*.md"},
                {"globPattern":"C:\\work\\acme/**/*.rs"},{"globPattern":"/Users/me/acme/Cargo.toml"}]}},
                {"id":"d","method":"textDocument/didSave"}]}"#,
        )
        .unwrap();
        assert_eq!(
            registered_folders(&params),
            [
                PathBuf::from("/Users/me/acme"),
                PathBuf::from(r"C:\work\acme")
            ]
        );
    }
    #[test]
    fn configuration_reply() {
        let params = json::parse(
            r#"{"items":[{"section":"gopls"},{"section":"other"},{"section":"python"}]}"#,
        )
        .unwrap();
        let reply = |python| {
            let method = "workspace/configuration";
            server_reply(method, Some(&params), Path::new("."), python)
        };
        let gopls = || obj(vec![("symbolScope", s("workspace"))]);
        assert_eq!(
            reply(None),
            Ok(array(vec![gopls(), Value::Null, Value::Null]))
        );
        let python = obj(vec![("pythonPath", s("/bin/tocapu"))]);
        assert_eq!(
            reply(Some(Path::new("/bin/tocapu"))),
            Ok(array(vec![gopls(), Value::Null, python]))
        );
    }
    #[test]
    fn a_new_go_file_can_be_a_new_package() {
        let time = std::time::SystemTime::UNIX_EPOCH;
        let stamps = |files: &[(&str, u64)]| -> Stamps {
            files
                .iter()
                .map(|(name, len)| (PathBuf::from(name), (time, *len)))
                .collect()
        };
        let before = stamps(&[("a/a.go", 5), ("b/b.go", 0)]);
        for (now, new) in [
            (stamps(&[("a/a.go", 9), ("b/b.go", 0)]), false),
            (stamps(&[("a/a.go", 5)]), false),
            (stamps(&[("a/a.go", 5), ("b/b.go", 7)]), true),
            (stamps(&[("a/a.go", 5), ("c/c.go", 7)]), true),
        ] {
            assert_eq!(new_go_package(&before, &now), new, "{now:?}");
        }
    }
    #[test]
    fn flycheck_progress() {
        let mut tokens = BTreeSet::new();
        let parse = |s| json::parse(s).unwrap();
        let mut state = Flycheck::NotRun;
        state = flycheck_transition(
            state,
            &parse(r#"{"token":"other","value":{"kind":"begin","title":"index"}}"#),
            &mut tokens,
        );
        assert_eq!(state, Flycheck::NotRun);
        state = flycheck_transition(
            state,
            &parse(r#"{"token":"a","value":{"kind":"begin","title":"cargo check workspace"}}"#),
            &mut tokens,
        );
        assert_eq!(state, Flycheck::Running);
        state = flycheck_transition(
            state,
            &parse(r#"{"token":"a","value":{"kind":"end"}}"#),
            &mut tokens,
        );
        assert_eq!(state, Flycheck::Finished);
        state = flycheck_transition(
            state,
            &parse(r#"{"token":"flycheck-1","value":{"kind":"begin"}}"#),
            &mut tokens,
        );
        assert_eq!(state, Flycheck::Running);
    }
    #[test]
    fn files_changed_by_others_are_found() {
        let root = std::env::temp_dir().join(format!("tocapu-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for dir in ["sub", "vendor", ".git"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        let write = |name: &str, text: &str| std::fs::write(root.join(name), text).unwrap();
        for name in ["go.mod", "same.go", "sub/changed.go", "gone.go", "a.py"] {
            write(name, "1");
        }
        let go = lang::Lang::Go;
        let before = stamps([&root], go);
        assert_eq!(before.len(), 4);
        assert!(changed_files(&before, &stamps([&root], go)).is_empty());
        write("sub/changed.go", "longer");
        write("sub/new.go", "1");
        write("vendor/new.go", "1");
        write(".git/new.go", "1");
        write("b.py", "1");
        std::fs::remove_file(root.join("gone.go")).unwrap();
        let mut found: Vec<_> = changed_files(&before, &stamps([&root], go))
            .iter()
            .map(|change| {
                let uri = change.str_at("uri").unwrap();
                let name = uri.rsplit('/').next().unwrap().to_string();
                (name, change.get("type").and_then(id_number).unwrap())
            })
            .collect();
        found.sort();
        let expected = [("changed.go", 2), ("gone.go", 3), ("new.go", 1)];
        assert_eq!(found, expected.map(|(name, kind)| (name.to_string(), kind)));
        assert_eq!(stamps([&root], lang::Lang::Python).len(), 2);
        assert!(stamps([&root], lang::Lang::Rust).is_empty());
        // Of a target folder only what the server asks for, and `src/target` is no such folder.
        for dir in ["target/out", "src/target", "marked/debug"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
            write(&format!("{dir}/x.rs"), "1");
        }
        write("Cargo.toml", "1");
        write("marked/CACHEDIR.TAG", "1");
        let watched = |roots: &[PathBuf]| {
            let mut found: Vec<_> = stamps(roots, lang::Lang::Rust).into_keys().collect();
            found.sort();
            found
        };
        std::fs::create_dir_all(root.join("src/venv")).unwrap();
        write("src/venv/x.rs", "1");
        let (manifest, module) = (root.join("Cargo.toml"), root.join("src/target/x.rs"));
        let venv = root.join("src/venv/x.rs");
        assert_eq!(
            watched(std::slice::from_ref(&root)),
            [manifest.clone(), module.clone(), venv.clone()]
        );
        #[cfg(unix)]
        {
            // Two links that lead into each other, and one to a folder above.
            let link = |to: &str, from: &str| {
                std::os::unix::fs::symlink(root.join(to), root.join(from)).unwrap()
            };
            for dir in ["other/deep", "third", "linking/src"] {
                std::fs::create_dir_all(root.join(dir)).unwrap();
            }
            write("other/deep/x.rs", "1");
            write("linking/Cargo.toml", "1");
            link("other", "linking/src/other");
            link("third", "other/third");
            link("other", "third/other");
            link("", "other/up");
            link("third", "linking/bazel-out");
            link("other/deep", "linking/tests");
            link("", "linking/src/up");
            link("other", "linking/src/twice");
            let found = watched(&[root.join("linking")]);
            let names = [
                "Cargo.toml",
                "src/other/deep/x.rs",
                "src/twice/deep/x.rs",
                "tests/x.rs",
            ];
            assert_eq!(found, names.map(|name| root.join("linking").join(name)));
            for dir in ["other", "third", "linking"] {
                std::fs::remove_dir_all(root.join(dir)).unwrap();
            }
        }
        let out = root.join("target/out");
        assert_eq!(
            watched(&[root.clone(), out.clone(), root.join("src")]),
            [manifest.clone(), module, venv, out.join("x.rs")]
        );
        // A marker in a root itself hides nothing, also if the root is inside another one.
        let marked = root.join("marked");
        assert_eq!(
            watched(&[root.clone(), marked.clone()]).len(),
            watched(std::slice::from_ref(&root)).len() + 1
        );
        assert_eq!(watched(std::slice::from_ref(&marked)).len(), 1);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn text_as_the_server_has_it() {
        for same in ["a\nb", "a\r\nb", "a\r\r\nb", "\u{feff}a\nb"] {
            assert_eq!(text_hash(same), text_hash("a\nb"), "{same:?}");
        }
        assert_ne!(text_hash("a\nb"), text_hash("a\nc"));
    }
    #[test]
    fn loading_text() {
        let mut state = State::default();
        assert_eq!(
            loading_message(lang::Lang::Rust, &state, Duration::from_secs(8)),
            "rust-analyzer is still loading (no status yet, 8 s so far); call again"
        );
        state.progress = "indexing".into();
        assert!(loading_message(lang::Lang::Rust, &state, Duration::ZERO).contains("indexing"));
        state.message = "loading crates".into();
        assert!(
            loading_message(lang::Lang::Rust, &state, Duration::ZERO).contains("loading crates")
        );
    }
    #[test]
    fn decode_uris() {
        assert!(decode_file_uri("https://example.com/a").is_none());
        let p = decode_file_uri("file:///x/%C3%A9%20a.rs").unwrap();
        assert!(p.to_string_lossy().contains("é a.rs"));
        #[cfg(windows)]
        for uri in [
            "file:///c:/x/y.rs",
            "file:///C:/x/y.rs",
            "file:///c%3A/x/y.rs",
        ] {
            assert_eq!(decode_file_uri(uri), Some(PathBuf::from(r"C:\x\y.rs")));
        }
        #[cfg(not(windows))]
        assert_eq!(
            decode_file_uri("file:///x/y.rs"),
            Some(PathBuf::from("/x/y.rs"))
        );
    }
    #[test]
    fn uri_encoding() {
        assert!(uri(Path::new("/tmp/é space.rs")).ends_with("/tmp/%C3%A9%20space.rs"));
    }
    /// A server's input that takes nothing until the test lets it.
    struct Gate(mpsc::Receiver<()>, Arc<Mutex<Vec<u8>>>);
    impl Write for Gate {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.0.recv().map_err(|_| io::ErrorKind::BrokenPipe)?;
            lock(&self.1).extend_from_slice(data);
            Ok(data.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    fn until(what: &str, done: impl Fn() -> bool) {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(10), "{what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    #[cfg(windows)]
    #[test]
    fn a_program_started_alone_starts_no_other() {
        let dir = std::env::temp_dir().join(format!("tocapu-job-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for alone in [false, true] {
            let mut command = Command::new("cmd");
            command
                .args(["/d", "/q"])
                .current_dir(&dir)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            let (mut child, job) = if alone {
                let (child, job) = spawn_alone(&mut command, &dir).unwrap();
                (child, Some(job))
            } else {
                (command.spawn().unwrap(), None)
            };
            let line = format!(
                "echo x> itself-{alone}\r\ncmd /d /c \"echo x> other-{alone}\"\r\nexit\r\n"
            );
            let mut input = child.stdin.take().unwrap();
            input.write_all(line.as_bytes()).unwrap();
            drop(input);
            child.wait().unwrap();
            drop(job);
            assert!(dir.join(format!("itself-{alone}")).exists(), "{alone}");
            assert_eq!(dir.join(format!("other-{alone}")).exists(), !alone);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// What a job of a server with a hidden console holds, moment by moment.
    #[cfg(windows)]
    #[test]
    fn processes_beside_a_server() {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn QueryInformationJobObject(
                job: *mut std::ffi::c_void,
                class: i32,
                info: *mut std::ffi::c_void,
                length: u32,
                written: *mut u32,
            ) -> i32;
        }
        #[repr(C)]
        struct Ids {
            assigned: u32,
            listed: u32,
            ids: [usize; 16],
        }
        let clangd = Path::new(r"C:\Program Files\LLVM\bin\clangd.exe");
        for program in [clangd, Path::new("cmd")] {
            if program == clangd && !clangd.is_file() {
                continue;
            }
            for wait in [0, 5, 30, 200, 1000] {
                let mut command = Command::new(program);
                command
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                lang::no_window(&mut command);
                let mut child = command.spawn().unwrap();
                let job = Job::attach(&child, &std::env::temp_dir(), None).unwrap();
                std::thread::sleep(Duration::from_millis(wait));
                let mut ids: Ids = unsafe { std::mem::zeroed() };
                let size = std::mem::size_of::<Ids>() as u32;
                unsafe {
                    QueryInformationJobObject(
                        job.0,
                        3,
                        (&mut ids as *mut Ids).cast(),
                        size,
                        std::ptr::null_mut(),
                    )
                };
                let names: Vec<String> = ids.ids[..ids.listed as usize]
                    .iter()
                    .map(|id| {
                        let out = Command::new("tasklist")
                            .args(["/nh", "/fo", "csv", "/fi", &format!("PID eq {id}")])
                            .output()
                            .unwrap();
                        String::from_utf8_lossy(&out.stdout).trim().to_owned()
                    })
                    .collect();
                println!("{} after {wait} ms: {names:?}", program.display());
                drop(job);
                let _ = child.wait();
            }
        }
    }
    #[test]
    fn a_server_that_does_not_read_holds_up_no_sender() {
        let (open, gate) = mpsc::channel();
        let written = Arc::new(Mutex::new(Vec::new()));
        let pending: Arc<Mutex<Pending>> = Arc::default();
        let dead = Arc::new(AtomicBool::new(false));
        let out = Outbox::new(Gate(gate, written.clone()), pending.clone(), dead.clone());
        assert_eq!(out.stalled(), Duration::ZERO);
        let big = "x".repeat(1_000_000);
        let (tx, done) = mpsc::channel();
        let sender = out.clone();
        std::thread::spawn(move || {
            for text in [big.as_str(), "second", "third"] {
                sender.send(&s(text)).unwrap();
            }
            tx.send(()).unwrap();
        });
        done.recv_timeout(Duration::from_secs(10))
            .expect("send waited for the server");
        until("the stall is not seen", || !out.stalled().is_zero());
        assert!(matches!(
            out.send(&s(&"x".repeat(QUEUE_LIMIT))),
            Err(Error::Other(_))
        ));

        // Once it reads again, everything arrives, whole and in order.
        for _ in 0..200 {
            open.send(()).unwrap();
        }
        until("the messages did not arrive", || {
            lock(&written).ends_with(b"\"third\"") && out.stalled().is_zero()
        });
        until("the queue is not counted down", || {
            out.waiting.load(Ordering::SeqCst) == 0
        });
        let bytes = lock(&written).clone();
        let mut input = bytes.as_slice();
        for length in [1_000_000, 6, 5] {
            let Ok(Some(Value::Str(text))) = read_message(&mut input) else {
                panic!("a message is broken");
            };
            assert_eq!(text.len(), length);
        }

        // Its input closes: calls in flight end, later ones are refused.
        let (tx, answer) = mpsc::channel();
        lock(&pending).insert(1, tx);
        drop(open);
        for _ in 0..200 {
            let _ = out.send(&s("late"));
        }
        assert_eq!(
            answer.recv_timeout(Duration::from_secs(10)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        );
        assert!(dead.load(Ordering::SeqCst));
        until("a dead server is shown as stuck", || {
            out.stalled().is_zero()
        });
        assert!(matches!(out.send(&s("later")), Err(Error::Stopped)));
    }
    #[test]
    fn framing() {
        let data = b"Content-Length: 2\r\n\r\n{}Content-Length: 4\r\n\r\nnull";
        struct Chunks<'a>(&'a [u8]);
        impl std::io::Read for Chunks<'_> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                let n = buf.len().min(3).min(self.0.len());
                buf[..n].copy_from_slice(&self.0[..n]);
                self.0 = &self.0[n..];
                Ok(n)
            }
        }
        let mut r = BufReader::new(Chunks(data));
        assert!(matches!(read_message(&mut r), Ok(Some(Value::Obj(_)))));
        assert!(matches!(read_message(&mut r), Ok(Some(Value::Null))));
    }
}
