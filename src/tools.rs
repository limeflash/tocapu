use crate::{
    json::Value,
    lang::Lang,
    lsp::{Client, Error},
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
pub(crate) fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    let p = path.canonicalize()?;
    #[cfg(windows)]
    {
        let text = p.to_string_lossy();
        if let Some(s) = text.strip_prefix(r"\\?\UNC\") {
            return Ok(PathBuf::from(format!(r"\\{s}")));
        }
        if let Some(s) = text.strip_prefix(r"\\?\") {
            return Ok(PathBuf::from(s));
        }
    }
    Ok(p)
}
fn contains(root: &Path, file: &Path) -> bool {
    #[cfg(windows)]
    {
        let r = root.to_string_lossy().to_lowercase();
        let f = file.to_string_lossy().to_lowercase();
        f == r
            || f.strip_prefix(&r)
                .is_some_and(|s| s.starts_with(['\\', '/']))
    }
    #[cfg(not(windows))]
    file.starts_with(root)
}
fn relative(root: &Path, file: &Path) -> String {
    #[cfg(windows)]
    {
        let r = root.to_string_lossy();
        let f = file.to_string_lossy();
        f.get(r.len()..)
            .unwrap_or("")
            .trim_start_matches(['\\', '/'])
            .replace('\\', "/")
    }
    #[cfg(not(windows))]
    file.strip_prefix(root)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}
fn inside_root(root: &Path, file: &Path) -> Option<String> {
    #[cfg(windows)]
    {
        let normalize = |p: &Path| {
            let s = p.to_string_lossy().replace('/', "\\");
            s.strip_prefix(r"\\?\").unwrap_or(&s).to_owned()
        };
        let root = normalize(root);
        let file = normalize(file);
        let r: Vec<_> = root.split('\\').filter(|s| !s.is_empty()).collect();
        let f: Vec<_> = file.split('\\').filter(|s| !s.is_empty()).collect();
        if r.len() > f.len() || !r.iter().zip(&f).all(|(a, b)| a.eq_ignore_ascii_case(b)) {
            return None;
        }
        if f.contains(&"..") {
            return None;
        }
        Some(
            f.iter()
                .skip(r.len())
                .copied()
                .collect::<Vec<_>>()
                .join("/"),
        )
    }
    #[cfg(not(windows))]
    {
        if file
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return None;
        }
        Some(
            file.strip_prefix(root)
                .ok()?
                .to_string_lossy()
                .replace('\\', "/"),
        )
    }
}
pub fn session_root(project: Option<PathBuf>) -> Result<PathBuf, String> {
    let path = project
        .or_else(|| std::env::var_os("CLAUDE_PROJECT_DIR").map(PathBuf::from))
        .or_else(|| std::env::current_dir().ok())
        .ok_or("Please specify --project")?;
    let root = canonical(&path)
        .map_err(|_| "Please specify --project: project directory does not exist".to_string())?;
    #[allow(deprecated)]
    let home = std::env::home_dir().and_then(|p| canonical(&p).ok());
    if !root.is_dir()
        || root.parent().is_none()
        || home.is_some_and(|h| contains(&h, &root) && contains(&root, &h))
    {
        return Err("Please specify --project: choose a project directory".into());
    }
    Ok(root)
}
pub fn checked_path(root: &Path, raw: &str) -> Result<PathBuf, String> {
    let file = checked_entry(root, raw)?;
    if !file.is_file() {
        return Err(format!(
            "{raw} is outside the project root {}; nothing was read",
            root.display()
        ));
    }
    Ok(file)
}
fn checked_entry(root: &Path, raw: &str) -> Result<PathBuf, String> {
    let normalized = raw.replace(['\\', '/'], std::path::MAIN_SEPARATOR_STR);
    let path = Path::new(&normalized);
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    let file = canonical(&joined).map_err(|_| {
        format!(
            "{raw} is outside the project root {}; nothing was read",
            root.display()
        )
    })?;
    if !contains(root, &file) || !(file.is_file() || file.is_dir()) {
        return Err(format!(
            "{raw} is outside the project root {}; nothing was read",
            root.display()
        ));
    }
    Ok(file)
}
pub fn server_root(file: &Path, session: &Path, language: Lang) -> (PathBuf, bool) {
    let mut dir = if file.is_dir() {
        file
    } else {
        file.parent().unwrap_or(session)
    };
    let mut nearest = None;
    let mut workspace = None;
    let git_above = dir
        .ancestors()
        .take_while(|p| p.starts_with(session))
        .find(|p| p.join(".git").exists())
        .map(Path::to_path_buf);
    let stop = git_above.as_deref().unwrap_or(session);
    loop {
        let markers = language.markers();
        if markers.iter().any(|m| dir.join(m).is_file()) {
            if nearest.is_none() {
                nearest = Some(dir.to_path_buf());
            }
            let outer = match language {
                Lang::Rust => std::fs::read_to_string(dir.join("Cargo.toml"))
                    .is_ok_and(|s| s.lines().any(|l| l.trim().starts_with("[workspace"))),
                Lang::Go => dir.join("go.work").is_file(),
                Lang::Kotlin => {
                    dir.join("settings.gradle").is_file()
                        || dir.join("settings.gradle.kts").is_file()
                }
                _ => true,
            };
            if outer {
                workspace = Some(dir.to_path_buf());
            }
        }
        if dir == stop {
            break;
        }
        match dir.parent() {
            Some(p) => dir = p,
            None => break,
        }
    }
    let found = workspace.or(nearest);
    let missing = found.is_none();
    (found.unwrap_or_else(|| dir.to_path_buf()), missing)
}

fn starting_message(language: Lang, elapsed: Duration) -> String {
    format!(
        "{} is starting ({} s); call again",
        language.display(),
        elapsed.as_secs()
    )
}
type ServerKey = (PathBuf, Lang);
/// What the log says of a server that is given up.
fn lost_event(client: &Client) -> &'static str {
    if client.stuck() {
        "stuck (does not read its input)"
    } else {
        "crashed"
    }
}
fn semantic(language: Lang) -> Lang {
    if language == Lang::Vue {
        Lang::TypeScript
    } else {
        language
    }
}
fn clangd_notice(language: Lang, root: &Path) -> Option<&'static str> {
    (language == Lang::Cpp
        && ![
            "compile_commands.json",
            "build/compile_commands.json",
            "compile_flags.txt",
        ]
        .iter()
        .any(|p| root.join(p).is_file()))
    .then_some("clangd: no compile_commands.json; only open files are searched")
}
struct ServerEntry {
    client: Option<Arc<Client>>,
    starting: Option<Arc<Starting>>,
    last_call: Instant,
    failures: Vec<Instant>,
}
struct Starting {
    at: Instant,
    error: Mutex<Option<Error>>,
}
#[derive(Debug, PartialEq, Eq)]
enum Recovery {
    Start,
    Wait(u64),
    Broken,
}
fn recovery(failures: &[Instant], now: Instant) -> Recovery {
    let Some(&last) = failures.last() else {
        return Recovery::Start;
    };
    let broken = failures
        .windows(3)
        .any(|window| window[2].saturating_duration_since(window[0]) <= Duration::from_secs(300));
    let elapsed = now.saturating_duration_since(last);
    if broken {
        return if elapsed >= Duration::from_secs(600) {
            Recovery::Start
        } else {
            Recovery::Broken
        };
    }
    let delay = [1, 5, 25][failures.len().saturating_sub(1).min(2)];
    let remaining = Duration::from_secs(delay).saturating_sub(elapsed);
    if remaining.is_zero() {
        Recovery::Start
    } else {
        Recovery::Wait(remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0))
    }
}
/// The edits that run now, each by the path it may write: its file, or the project for a rename.
/// Two edits wait for each other only if one path contains the other, so that a server that does
/// not answer holds up its own file and no other project.
#[derive(Default)]
struct WriteLocks {
    /// Who holds a lock or waits for one, in the order of arrival, and the last number given out.
    /// The first of those that exclude each other holds it, so that new edits of single files cannot
    /// keep a rename of the project waiting.
    queue: Mutex<(Vec<(u64, PathBuf)>, u64)>,
    freed: std::sync::Condvar,
}
struct WriteGuard<'a> {
    locks: &'a WriteLocks,
    number: u64,
}
impl WriteLocks {
    fn acquire(&self, path: &Path, deadline: Instant) -> Result<WriteGuard<'_>, String> {
        let mut queue = lock(&self.queue);
        queue.1 += 1;
        let number = queue.1;
        queue.0.push((number, path.to_path_buf()));
        // From here on dropping it takes the place in the queue back.
        let guard = WriteGuard {
            locks: self,
            number,
        };
        while queue
            .0
            .iter()
            .take_while(|(other, _)| *other != number)
            .any(|(_, other)| contains(other, path) || contains(path, other))
        {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                drop(queue);
                return Err(format!(
                    "another edit in {} is still running; nothing was changed; call again",
                    path.display()
                ));
            }
            queue = self
                .freed
                .wait_timeout(queue, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        Ok(guard)
    }
}
impl Drop for WriteGuard<'_> {
    fn drop(&mut self) {
        lock(&self.locks.queue)
            .0
            .retain(|(number, _)| *number != self.number);
        self.locks.freed.notify_all();
    }
}
pub struct Shared {
    home: PathBuf,
    servers: Mutex<HashMap<ServerKey, ServerEntry>>,
    writes: WriteLocks,
    managed: bool,
    stopping: AtomicBool,
    starts: Mutex<Vec<std::thread::JoinHandle<()>>>,
}
impl Shared {
    pub fn new(home: PathBuf) -> Self {
        Self::make(home, false)
    }
    pub fn daemon(home: PathBuf) -> Self {
        Self::make(home, true)
    }
    fn make(home: PathBuf, managed: bool) -> Self {
        Self {
            home,
            servers: Mutex::new(HashMap::new()),
            writes: WriteLocks::default(),
            managed,
            stopping: AtomicBool::new(false),
            starts: Mutex::new(Vec::new()),
        }
    }
    fn event(&self, event: &str, key: &ServerKey) {
        if self.managed {
            crate::daemon::log(
                &self.home,
                "daemon.log",
                &format!("{event} {} {}", key.1.display(), key.0.display()),
            );
        }
    }
    pub fn stop(&self) {
        let mut map = lock(&self.servers);
        self.stopping.store(true, Ordering::SeqCst);
        let entries: Vec<_> = map.drain().map(|(_, entry)| entry).collect();
        drop(map);
        for entry in entries {
            if let Some(client) = entry.client {
                client.stop();
            }
        }
        for start in lock(&self.starts).drain(..) {
            let _ = start.join();
        }
    }
    pub fn restart(&self) {
        self.stop();
        self.stopping.store(false, Ordering::SeqCst);
        crate::daemon::log(&self.home, "daemon.log", "restart");
    }
    pub fn housekeep(&self, idle: Duration, all: bool) {
        let mut map = lock(&self.servers);
        let now = Instant::now();
        let mut stopped = Vec::new();
        for (key, e) in map.iter_mut() {
            if let Some(c) = &e.client {
                if !c.alive() {
                    let event = lost_event(c);
                    e.client.take();
                    e.failures.push(now);
                    self.event(event, key);
                    if matches!(recovery(&e.failures, now), Recovery::Broken) {
                        self.event("broken", key);
                    }
                } else if Arc::strong_count(c) == 1
                    && (all || now.duration_since(e.last_call) >= idle)
                {
                    stopped.push(e.client.take().unwrap());
                    self.event("stopped idle", key);
                }
            }
        }
        map.retain(|_, e| {
            !(e.starting.is_some() && (all || now.duration_since(e.last_call) >= idle))
        });
        drop(map);
        for client in stopped {
            client.stop();
        }
    }
    pub fn has_servers(&self) -> bool {
        lock(&self.servers)
            .values()
            .any(|e| e.client.is_some() || e.starting.is_some())
    }
    pub fn status_text(&self) -> String {
        lock(&self.servers)
            .iter()
            .map(|((root, lang), e)| {
                format!(
                    "{} {} {} last-call={}s failures={}",
                    lang.display(),
                    root.display(),
                    e.client
                        .as_ref()
                        .map_or("stopped".to_string(), |c| c.status_text()),
                    e.last_call.elapsed().as_secs(),
                    e.failures.len()
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
pub struct Tools {
    root: Result<PathBuf, String>,
    seen: Mutex<SeenSet>,
    shared: Arc<Shared>,
}
impl Tools {
    pub fn new(project: Option<PathBuf>, home: PathBuf) -> Self {
        Self::for_session(session_root(project), Arc::new(Shared::new(home)))
    }
    pub fn for_session(root: Result<PathBuf, String>, shared: Arc<Shared>) -> Self {
        Self {
            root,
            seen: Mutex::new(SeenSet::default()),
            shared,
        }
    }
    fn client(&self, root: &Path, language: Lang, deadline: Instant) -> Result<Arc<Client>, Error> {
        let key = (root.to_path_buf(), language);
        let mut waiting: Option<Arc<Starting>> = None;
        loop {
            let now = Instant::now();
            if let Some(start) = &waiting
                && let Some(error) = lock(&start.error).clone()
            {
                return Err(error);
            }
            if self.shared.stopping.load(Ordering::SeqCst) {
                return Err(Error::Stopped);
            }
            let mut map = loop {
                match self.shared.servers.try_lock() {
                    Ok(map) => break map,
                    Err(std::sync::TryLockError::Poisoned(e)) => break e.into_inner(),
                    Err(std::sync::TryLockError::WouldBlock) => {
                        let now = Instant::now();
                        if now >= deadline {
                            return Err(Error::Other(
                                "too many language servers are busy; call again".into(),
                            ));
                        }
                        std::thread::sleep(
                            Duration::from_millis(20).min(deadline.saturating_duration_since(now)),
                        );
                    }
                }
            };
            if let Some(start) = &waiting
                && let Some(error) = lock(&start.error).clone()
            {
                return Err(error);
            }
            if let Some(e) = map.get_mut(&key) {
                if let Some(start) = &e.starting {
                    let start = start.clone();
                    waiting = Some(start.clone());
                    drop(map);
                    if now >= deadline {
                        return Err(Error::Other(starting_message(language, start.at.elapsed())));
                    }
                    std::thread::sleep(
                        Duration::from_millis(20).min(deadline.saturating_duration_since(now)),
                    );
                    continue;
                }
                if let Some(c) = &e.client {
                    if c.alive() {
                        e.last_call = now;
                        return Ok(c.clone());
                    }
                    let event = lost_event(c);
                    e.client.take();
                    e.failures.push(now);
                    self.shared.event(event, &key);
                    if matches!(recovery(&e.failures, now), Recovery::Broken) {
                        self.shared.event("broken", &key);
                    }
                }
                if self.shared.managed {
                    match recovery(&e.failures, now) {
                        Recovery::Wait(n) => {
                            return Err(Error::Other(format!(
                                "language server restarting; wait {n} seconds; call again"
                            )));
                        }
                        Recovery::Broken => {
                            let mut hash = 0xcbf29ce484222325u64;
                            for b in root.to_string_lossy().bytes() {
                                hash = (hash ^ u64::from(b)).wrapping_mul(0x100000001b3);
                            }
                            let log = std::fs::read_to_string(
                                self.shared
                                    .home
                                    .join("logs")
                                    .join(format!("{}-{hash:016x}.log", language.name())),
                            )
                            .unwrap_or_default();
                            let lines: Vec<_> = log.lines().rev().take(10).collect();
                            return Err(Error::Other(format!(
                                "language server is broken; run `tocapu doctor`\n{}",
                                lines.into_iter().rev().collect::<Vec<_>>().join("\n")
                            )));
                        }
                        Recovery::Start => (),
                    }
                }
            }
            if self.shared.managed
                && map
                    .values()
                    .filter(|e| e.client.is_some() || e.starting.is_some())
                    .count()
                    >= 6
            {
                let victim = map
                    .iter()
                    .filter(|(_, e)| e.client.as_ref().is_some_and(|c| Arc::strong_count(c) == 1))
                    .min_by_key(|(_, e)| e.last_call)
                    .map(|(k, _)| k.clone());
                if let Some(victim) = victim {
                    let c = map.get_mut(&victim).unwrap().client.take().unwrap();
                    self.shared.event("evicted", &victim);
                    drop(map);
                    c.stop();
                    continue;
                }
                drop(map);
                if now >= deadline {
                    return Err(Error::Other(
                        "too many language servers are busy; call again".into(),
                    ));
                }
                std::thread::sleep(
                    Duration::from_millis(20).min(deadline.saturating_duration_since(now)),
                );
                continue;
            }
            let start = Arc::new(Starting {
                at: Instant::now(),
                error: Mutex::new(None),
            });
            let e = map.entry(key.clone()).or_insert_with(|| ServerEntry {
                client: None,
                starting: None,
                last_call: start.at,
                failures: Vec::new(),
            });
            e.starting = Some(start.clone());
            e.last_call = start.at;
            waiting = Some(start.clone());
            let shared = self.shared.clone();
            let thread_key = key.clone();
            let session = self.root.clone().unwrap_or_else(|_| root.to_path_buf());
            let handle = std::thread::spawn(move || {
                let limit = if language == Lang::Kotlin { 180 } else { 60 };
                let result = crate::lang::locate(language, &thread_key.0, &session, &shared.home)
                    .map_err(Error::Other)
                    .and_then(|command| {
                        Client::start(
                            &thread_key.0,
                            &shared.home,
                            language,
                            Instant::now() + Duration::from_secs(limit),
                            command,
                            &shared.stopping,
                        )
                    });
                if language == Lang::Vue
                    && let Ok(client) = &result
                {
                    let weak = Arc::downgrade(&shared);
                    let root = thread_key.0.clone();
                    client.set_relay(Arc::new(move |command, args| {
                        let shared = weak.upgrade()?;
                        let tools = Tools::for_session(Ok(root.clone()), shared);
                        let deadline = Instant::now() + Duration::from_secs(30);
                        let client = tools.client(&root, Lang::TypeScript, deadline).ok()?;
                        client
                            .request(
                                "workspace/executeCommand",
                                crate::lsp::obj(vec![
                                    ("command", crate::lsp::s("typescript.tsserverRequest")),
                                    (
                                        "arguments",
                                        Value::Arr(vec![crate::lsp::s(command), args.clone()]),
                                    ),
                                ]),
                                deadline.saturating_duration_since(Instant::now()),
                            )
                            .ok()?
                            .get("body")
                            .cloned()
                    }));
                }
                let mut map = lock(&shared.servers);
                let Some(entry) = map
                    .get_mut(&thread_key)
                    .filter(|e| e.starting.as_ref().is_some_and(|s| Arc::ptr_eq(s, &start)))
                else {
                    drop(map);
                    if let Ok(client) = result {
                        client.stop();
                    }
                    return;
                };
                entry.starting = None;
                match result {
                    Ok(client) => {
                        entry.client = Some(client);
                        entry.last_call = Instant::now();
                        shared.event("server started", &thread_key);
                    }
                    Err(error) => {
                        if shared.managed && matches!(error, Error::Stopped) {
                            entry.failures.push(Instant::now());
                            shared.event("crashed", &thread_key);
                            if matches!(recovery(&entry.failures, Instant::now()), Recovery::Broken)
                            {
                                shared.event("broken", &thread_key);
                            }
                        }
                        *lock(&start.error) = Some(error);
                    }
                }
            });
            let mut starts = lock(&self.shared.starts);
            starts.retain(|thread| !thread.is_finished());
            starts.push(handle);
            drop(starts);
            drop(map);
        }
    }
    fn open_symbols(
        &self,
        server: &Path,
        language: Lang,
        file: &Path,
        text: &str,
        deadline: Instant,
    ) -> Result<Arc<Client>, String> {
        if language == Lang::Vue {
            let ts = self
                .client(server, semantic(language), deadline)
                .map_err(|e| e.to_string())?;
            ts.sync_open().map_err(|e| e.to_string())?;
            ts.open(file, text).map_err(|e| e.to_string())?;
        }
        let client = self
            .client(server, language, deadline)
            .map_err(|e| e.to_string())?;
        client.open(file, text).map_err(|e| e.to_string())?;
        Ok(client)
    }
    pub fn call(&self, name: &str, args: Option<&Value>) -> Result<String, String> {
        match name {
            "symbols" => self.symbols(args),
            "find_symbol" => self.find_symbol(args),
            "references" => self.references(args),
            "diagnostics" => self.diagnostics(args),
            "replace_symbol" => self.replace_symbol(args),
            "insert" => self.insert(args),
            "rename" => self.rename(args),
            _ => Err(format!("unknown tool {name}")),
        }
    }
    pub fn symbols(&self, args: Option<&Value>) -> Result<String, String> {
        let started = Instant::now();
        let deadline = started + Duration::from_secs(45);
        let raw = args
            .and_then(|v| v.str_at("path"))
            .ok_or("path must be a string")?;
        let depth = match args.and_then(|v| v.get("depth")) {
            None => 2,
            Some(Value::Num(n)) if n.is_finite() && *n >= 1.0 && n.fract() == 0.0 => {
                (*n as usize).min(128)
            }
            _ => return Err("depth must be an integer of at least 1".into()),
        };
        let root = self.root.as_ref().map_err(Clone::clone)?;
        let file = checked_path(root, raw)?;
        let language = file_language(&file)?;
        let bytes = std::fs::read(&file).map_err(|e| e.to_string())?;
        let text = String::from_utf8(bytes).map_err(|_| format!("{raw} is not UTF-8"))?;
        let (server, missing) = server_root(&file, root, language);
        let client = self.open_symbols(&server, language, &file, &text, deadline)?;
        let result = client.symbols(&file, deadline).map_err(|e| match e {
            Error::Timeout => format!(
                "{} is still starting ({}, {} s so far); call again",
                language.display(),
                client.status_text(),
                started.elapsed().as_secs()
            ),
            _ => e.to_string(),
        })?;
        Ok(format_symbols(
            &relative(root, &file),
            text.lines().count(),
            missing,
            &normalize_symbols(result, language),
            depth,
            language,
        ))
    }
    pub fn find_symbol(&self, args: Option<&Value>) -> Result<String, String> {
        let started = Instant::now();
        let deadline = started + Duration::from_secs(45);
        let name = args
            .and_then(|v| v.str_at("name"))
            .ok_or("name must be a string")?;
        let raw = match args.and_then(|v| v.get("path")) {
            None => None,
            Some(Value::Str(s)) => Some(s.as_str()),
            _ => return Err("path must be a string".into()),
        };
        let substring = bool_arg(args, "substring")?;
        let body = bool_arg(args, "body")?;
        let max = positive_arg(args, "max", 20)?;
        let filter = match args.and_then(|v| v.get("kind")) {
            None => None,
            Some(Value::Str(k)) if FILTER_KINDS.contains(&k.as_str()) => Some(k.as_str()),
            _ => return Err(format!("kind must be one of: {}", FILTER_KINDS.join(", "))),
        };
        let root = self.root.as_ref().map_err(Clone::clone)?;
        let file = match raw {
            Some(raw) => checked_entry(root, raw)?,
            None => root.clone(),
        };
        if file.is_dir() {
            let mut trees = BTreeMap::new();
            let mut notices = Vec::new();
            let mut limited = false;
            for language in Lang::ALL {
                if scan_sources(&file, language).is_empty() {
                    continue;
                }
                let (server, missing) = server_root(&file, root, language);
                if let Some(notice) = clangd_notice(language, &server) {
                    notices.push(notice.to_owned());
                }
                if missing {
                    // Otherwise the search answers "0 matches" as if these files held nothing.
                    notices.push(format!(
                        "{} files have no project file above them ({}), so they were not searched by name; give path to read one file's symbols",
                        files_word(language),
                        language.markers().join(", ")
                    ));
                    continue;
                }
                let client = match self.client(&server, language, deadline) {
                    Ok(c) => c,
                    Err(Error::Other(message))
                        if message.contains(" was not found. Install it with:") =>
                    {
                        notices.push(format!(
                            "{} was not found: {} files were not searched",
                            language.display(),
                            files_word(language)
                        ));
                        continue;
                    }
                    // Refused until the user allows it (DESIGN §6.4): the other languages answer.
                    Err(Error::Other(message))
                        if message.contains("or projects you trust, write") =>
                    {
                        notices.push(format!(
                            "{} files were not searched: {message}",
                            files_word(language)
                        ));
                        continue;
                    }
                    Err(e) => return Err(e.to_string()),
                };
                client.wait_loaded(deadline)?;
                // Without a project model the workspace search answers nothing; a file's own
                // symbols still come from its outline, so the agent is pointed at `path`.
                if let Some(problem) = client.model_problem() {
                    notices.push(format!(
                        "{problem}. Its files were not searched by name; give path to read one file's symbols"
                    ));
                    continue;
                }
                client.sync_open().map_err(|e| e.to_string())?;
                if language == Lang::TypeScript
                    && !client.has_open_documents()
                    && let Some(source) = scan_sources(&server, language).first()
                    && let Ok(text) = std::fs::read_to_string(source)
                {
                    client.open(source, &text).map_err(|e| e.to_string())?;
                }
                let query = name
                    .trim_start_matches('/')
                    .rsplit('/')
                    .next()
                    .unwrap_or("");
                let workspace = if language == Lang::Vue {
                    Value::Null
                } else {
                    client
                        .request(
                            "workspace/symbol",
                            crate::lsp::obj(vec![("query", crate::lsp::s(query))]),
                            deadline.saturating_duration_since(Instant::now()),
                        )
                        .map_err(|e| e.to_string())?
                };
                limited |= language
                    .limit()
                    .is_some_and(|n| workspace.as_array().is_some_and(|a| a.len() >= n));
                let encoding = lock(&client.encoding).clone();
                let paths = if language == Lang::Vue {
                    let query = query.to_lowercase();
                    let mut paths: Vec<_> = scan_sources(&file, language)
                        .into_iter()
                        .filter(|p| {
                            std::fs::read_to_string(p)
                                .is_ok_and(|s| s.to_lowercase().contains(&query))
                        })
                        .collect();
                    // ponytail: directory search examines at most 64 matching Vue files.
                    if paths.len() > 64 {
                        limited = true;
                        paths.truncate(64);
                    }
                    paths
                } else {
                    workspace_files(root, &file, &workspace, language)
                        .into_values()
                        .collect()
                };
                for path in paths {
                    if Instant::now() >= deadline {
                        return Err(Error::Timeout.to_string());
                    }
                    let mut loading = None;
                    let entry = canonical(&path)
                        .ok()
                        .filter(|p| contains(root, p) && contains(&file, p))
                        .and_then(|actual| {
                            let text = std::fs::read_to_string(&actual).ok()?;
                            self.open_symbols(&server, language, &actual, &text, deadline)
                                .ok()?;
                            let tree = client
                                .symbols(&actual, deadline)
                                .map_err(|e| {
                                    if let Error::Loading(message) = e {
                                        loading = Some(message);
                                    }
                                })
                                .ok()?;
                            tree.as_array()?;
                            Some((normalize_symbols(tree, language), text, encoding.clone()))
                        });
                    if let Some(message) = loading {
                        return Err(message);
                    }
                    trees.insert(path, entry);
                }
            }
            let (mut output, bodies) =
                format_directory_trees(root, &trees, name, substring, filter, max, body, limited);
            self.remember_bodies(&bodies);
            for notice in notices {
                output.push('\n');
                output.push_str(&notice);
            }
            return Ok(output);
        }
        let language = file_language(&file)?;
        let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
        let (server, _) = server_root(&file, root, language);
        let client = self.open_symbols(&server, language, &file, &text, deadline)?;
        let tree = normalize_symbols(
            client.symbols(&file, deadline).map_err(|e| e.to_string())?,
            language,
        );
        let encoding = lock(&client.encoding).clone();
        let mut found = Vec::new();
        find_in_tree(
            tree.as_array().unwrap_or(&[]),
            &mut Vec::new(),
            name,
            substring,
            filter,
            &mut found,
            language,
            &encoding,
        );
        let (output, bodies) = render_found(&relative(root, &file), &text, &found, max, body);
        self.remember_file(&file, &bodies);
        Ok(output)
    }
    pub fn diagnostics(&self, args: Option<&Value>) -> Result<String, String> {
        let deadline = Instant::now() + Duration::from_secs(45);
        let raw = args
            .and_then(|v| v.str_at("path"))
            .ok_or("path must be a string")?;
        let errors_only = bool_arg(args, "errors_only")?;
        let root = self.root.as_ref().map_err(Clone::clone)?;
        let file = checked_path(root, raw)?;
        let language = file_language(&file)?;
        let (server, _) = server_root(&file, root, language);
        let client = self
            .client(&server, semantic(language), deadline)
            .map_err(|e| e.to_string())?;
        client.wait_loaded(deadline)?;
        let before_sync = push_count(&client, &file);
        let changed = client.sync_open().map_err(|e| e.to_string())?;
        let sent_sync = changed.iter().any(|p| p == &file);
        let before_open = push_count(&client, &file);
        let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
        let sent_open = client.open(&file, &text).map_err(|e| e.to_string())?;
        // sync_open can be published before the counter is read, so that send uses the earlier value.
        let before = if sent_sync { before_sync } else { before_open };
        let text_sent = sent_sync || sent_open;
        let result = if language == Lang::Vue {
            Err(Error::Rpc(-32601, "not supported".into()))
        } else {
            pull_diagnostic(&client, &file, deadline)
        };
        if language == Lang::Vue {
            let items = tsserver_diagnostics(&client, &file, deadline).ok_or_else(|| {
                diagnostics_not_ready("typescript-language-server + @vue/typescript-plugin")
            })?;
            return Ok(format_diagnostics(
                &relative(root, &file),
                &text,
                &lock(&client.encoding),
                &items,
                &[],
                errors_only,
                "typescript-language-server + @vue/typescript-plugin",
            ));
        }
        if language == Lang::Rust {
            let report = result.map_err(|e| format!("diagnostics not ready: {e}; call again"))?;
            let items = if report.str_at("kind") == Some("full") {
                report.get("items").and_then(Value::as_array)
            } else {
                None
            }
            .ok_or("diagnostics not ready: invalid full report; call again")?;
            let state = lock(&client.state);
            let pushed = state
                .diagnostics
                .get(&file)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let label = diagnostic_label(language, state.flycheck);
            return Ok(format_diagnostics(
                &relative(root, &file),
                &text,
                &lock(&client.encoding),
                items,
                pushed,
                errors_only,
                &label,
            ));
        }
        let (pulled, pushed) =
            pushed_or_pulled(text_sent, before, &result, &client, &file, deadline)
                .map_err(|()| diagnostics_not_ready(language.display()))?;
        let encoding = lock(&client.encoding).clone();
        Ok(format_diagnostics(
            &relative(root, &file),
            &text,
            &encoding,
            &pulled,
            &pushed,
            errors_only,
            language.display(),
        ))
    }
    pub fn references(&self, args: Option<&Value>) -> Result<String, String> {
        let deadline = Instant::now() + Duration::from_secs(45);
        let name = args
            .and_then(|v| v.str_at("name"))
            .ok_or("name must be a string")?;
        let raw = args
            .and_then(|v| v.str_at("path"))
            .ok_or("path must be a string")?;
        let line = if args.and_then(|v| v.get("line")).is_some() {
            Some(positive_arg(args, "line", 1)? as u64)
        } else {
            None
        };
        let max = positive_arg(args, "max", 100)?;
        let root = self.root.as_ref().map_err(Clone::clone)?;
        let file = checked_path(root, raw)?;
        let language = file_language(&file)?;
        let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
        let (server, _) = server_root(&file, root, language);
        let client = self.open_symbols(&server, language, &file, &text, deadline)?;
        let tree = normalize_symbols(
            client.symbols(&file, deadline).map_err(|e| e.to_string())?,
            language,
        );
        let encoding = lock(&client.encoding).clone();
        let mut found = Vec::new();
        find_in_tree(
            tree.as_array().unwrap_or(&[]),
            &mut Vec::new(),
            name,
            false,
            None,
            &mut found,
            language,
            &encoding,
        );
        let selected = select_candidate(&found, name, raw, line)?;
        let client = self
            .client(&server, semantic(language), deadline)
            .map_err(|e| e.to_string())?;
        client.wait_loaded(deadline)?;
        if let Some(problem) = client.model_problem() {
            return Err(problem);
        }
        client.sync_open().map_err(|e| e.to_string())?;
        let current = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
        client.open(&file, &current).map_err(|e| e.to_string())?;
        let result = client
            .references(&file, selected.position.clone(), deadline)
            .map_err(|e| e.to_string())?;
        let mut inside: BTreeMap<String, BTreeSet<u64>> = BTreeMap::new();
        let mut outside = BTreeSet::new();
        let mut first_outside = None;
        for location in result.as_array().unwrap_or(&[]) {
            let Some(uri) = location.str_at("uri") else {
                continue;
            };
            let Some(path) = crate::lsp::decode_file_uri(uri) else {
                let key = (
                    uri.to_string(),
                    number(
                        location
                            .get("range")
                            .and_then(|r| r.get("start"))
                            .and_then(|s| s.get("line")),
                    ),
                );
                if outside.insert(key) && first_outside.is_none() {
                    first_outside = Some(uri.to_string());
                }
                continue;
            };
            let line = number(
                location
                    .get("range")
                    .and_then(|r| r.get("start"))
                    .and_then(|s| s.get("line")),
            )
            .saturating_add(1);
            if let Some(rel) = inside_root(root, &path) {
                inside.entry(rel).or_default().insert(line);
            } else {
                let p = path.to_string_lossy().replace('\\', "/");
                if outside.insert((p.clone(), line)) && first_outside.is_none() {
                    first_outside = Some(p);
                }
            }
        }
        let mut refs = Vec::new();
        for (path, lines) in inside {
            let absolute = root.join(&path);
            let text = std::fs::read_to_string(&absolute).unwrap_or_default();
            let tree = if Lang::from_path(&absolute) == Some(language) {
                let (ref_root, _) = server_root(&absolute, root, language);
                self.open_symbols(&ref_root, language, &absolute, &text, deadline)
                    .ok()
                    .and_then(|c| c.symbols_now(&absolute, deadline).ok())
                    .map(|t| normalize_symbols(t, language))
                    .unwrap_or(Value::Null)
            } else {
                Value::Null
            };
            let source: Vec<_> = text.lines().collect();
            for line in lines {
                refs.push(Reference {
                    path: path.clone(),
                    line,
                    enclosing: enclosing_symbol(&tree, line),
                    text: source
                        .get(line.saturating_sub(1) as usize)
                        .unwrap_or(&"")
                        .to_string(),
                });
            }
        }
        let mut output = format_references(
            &selected.path,
            &refs,
            outside.len(),
            first_outside.as_deref(),
            max,
        );
        if let Some(notice) = clangd_notice(language, &server) {
            output.push('\n');
            output.push_str(notice);
        }
        Ok(output)
    }
    pub fn rename(&self, args: Option<&Value>) -> Result<String, String> {
        let name = args
            .and_then(|v| v.str_at("name"))
            .ok_or("name must be a string")?;
        let raw = args
            .and_then(|v| v.str_at("path"))
            .ok_or("path must be a string")?;
        let new_name = args
            .and_then(|v| v.str_at("new_name"))
            .ok_or("new_name must be a string")?;
        if new_name.is_empty() || new_name.chars().any(char::is_whitespace) {
            return Err("new_name must be non-empty and contain no whitespace".into());
        }
        let line = if args.and_then(|v| v.get("line")).is_some() {
            Some(positive_arg(args, "line", 1)? as u64)
        } else {
            None
        };
        let deadline = Instant::now() + Duration::from_secs(60);
        let root = self.root.as_ref().map_err(Clone::clone)?;
        let _guard = self.shared.writes.acquire(root, deadline)?;
        let file = checked_path(root, raw)?;
        let language = file_language(&file)?;
        let (_, text) = crate::edit::read_source(&file)?;
        let (server, _) = server_root(&file, root, language);
        let symbol_client = self.open_symbols(&server, language, &file, &text, deadline)?;
        let tree = normalize_symbols(
            symbol_client
                .symbols(&file, deadline)
                .map_err(|e| e.to_string())?,
            language,
        );
        let encoding = lock(&symbol_client.encoding).clone();
        let mut found = Vec::new();
        find_in_tree(
            tree.as_array().unwrap_or(&[]),
            &mut Vec::new(),
            name,
            false,
            None,
            &mut found,
            language,
            &encoding,
        );
        let selected = select_candidate(&found, name, raw, line)?;
        let client = self
            .client(&server, semantic(language), deadline)
            .map_err(|e| e.to_string())?;
        client.wait_loaded(deadline)?;
        if let Some(problem) = client.model_problem() {
            return Err(format!("not renamed: {problem}"));
        }
        client.sync_open().map_err(|e| e.to_string())?;
        let (_, text) = crate::edit::read_source(&file)?;
        client.open(&file, &text).map_err(|e| e.to_string())?;
        let selection = selected
            .span
            .as_ref()
            .ok_or("not renamed: no selection range")?
            .selection;
        let (start, end) = crate::edit::range_bytes(&text, selection, &encoding)?;
        let old_name = rename_target(&text[start..end], language);
        if old_name.is_empty() {
            return Err("not renamed: empty selection".into());
        }
        let params = crate::lsp::obj(vec![
            (
                "textDocument",
                crate::lsp::obj(vec![("uri", crate::lsp::s(&crate::lsp::uri(&file)))]),
            ),
            ("position", selected.position.clone()),
        ]);
        match if language == Lang::Kotlin {
            Ok(Value::Bool(true))
        } else {
            client.rename_request("textDocument/prepareRename", params.clone(), deadline)
        } {
            Ok(Value::Null) => {
                return Err("not renamed: the language server refuses to rename this".into());
            }
            Err(Error::Rpc(-32601, _)) | Ok(_) => {}
            Err(Error::Rpc(_, message)) => return Err(format!("not renamed: {message}")),
            Err(e) => return Err(format!("not renamed: {e}")),
        }
        let mut rename_params = match params {
            Value::Obj(v) => v,
            _ => unreachable!(),
        };
        rename_params.push(("newName".into(), crate::lsp::s(new_name)));
        let rename_params = Value::Obj(rename_params);
        let mut retry = false;
        let files = loop {
            let result = client
                .rename_request("textDocument/rename", rename_params.clone(), deadline)
                .map_err(|e| format!("not renamed: {e}"))?;
            let files = rename_files(root, &client, &result, &encoding)?;
            let mismatch = files.iter().find_map(|f| {
                f.edits.iter().find_map(|e| {
                    let (a, b) = crate::edit::range_bytes(&f.text, e.range, &encoding).ok()?;
                    let actual = &f.text[a..b];
                    // kotlin-lsp sends the smallest difference ("ing" → ""), not the whole name.
                    let word = |c: char| c.is_alphanumeric() || c == '_';
                    let left = f.text[..a].trim_end_matches(word).len();
                    let right = b + f.text[b..].len() - f.text[b..].trim_start_matches(word).len();
                    if actual == old_name
                        || (actual.contains(old_name)
                            && actual.replace(old_name, new_name) == e.new_text)
                        || (&f.text[left..right] == old_name
                            && format!("{}{}{}", &f.text[left..a], e.new_text, &f.text[b..right])
                                == new_name)
                    {
                        None
                    } else {
                        Some((f, e))
                    }
                })
            });
            if let Some((f, e)) = mismatch {
                if retry {
                    return Err(format!(
                        "not renamed: the language server's edit does not match {}:{}; nothing was changed",
                        f.rel,
                        e.range.start.line + 1
                    ));
                }
                for f in &files {
                    client
                        .open(&f.file, &f.text)
                        .map_err(|e| format!("not renamed: {e}"))?;
                }
                retry = true;
            } else {
                break files;
            }
        };
        let mut before = Vec::new();
        for f in files.iter().take(20) {
            let pushes = push_count(&client, &f.file);
            let sent = client
                .open(&f.file, &f.text)
                .map_err(|e| format!("not renamed: {e}"))?;
            before.push(current_diagnostics(
                &client, &f.file, language, sent, pushes, deadline,
            ));
        }
        if Instant::now() >= deadline {
            return Err("not renamed: deadline exceeded; nothing was changed".into());
        }
        let mut written = Vec::new();
        for f in &files {
            if let Err(e) = crate::edit::write_atomic(&f.file, f.bom, &f.new_text, &f.fingerprint) {
                let mut restored = Vec::new();
                let mut failed = Vec::new();
                for previous in written.iter().rev() {
                    let previous: &&RenameFile = previous;
                    let result = crate::edit::fingerprint(&previous.file).and_then(|fp| {
                        crate::edit::write_atomic(&previous.file, previous.bom, &previous.text, &fp)
                            .map_err(|e| format!("{e:?}"))
                    });
                    if result.is_ok() {
                        restored.push(previous.rel.clone());
                    } else {
                        failed.push(previous.rel.clone());
                    }
                }
                let suffix = if failed.is_empty() {
                    String::new()
                } else {
                    format!("; could not restore: {}", failed.join(", "))
                };
                return Err(format!(
                    "not renamed: {}: {e:?}; restored: {}{suffix}",
                    f.rel,
                    restored.join(", ")
                ));
            }
            written.push(f);
        }
        // Every file gets its new text before any is checked: one file's errors depend on the others.
        // clangd builds a source file against the headers it holds as open text: headers go first.
        let header = |f: &RenameFile| {
            let ext = f.file.extension().and_then(|e| e.to_str()).unwrap_or("");
            matches!(ext, "h" | "hpp" | "hh" | "hxx")
        };
        let mut order: Vec<usize> = (0..files.len()).collect();
        order.sort_by_key(|i| !header(&files[*i]));
        let mut sends = vec![(0, false); files.len()];
        for i in order {
            let f = &files[i];
            let pushes = push_count(&client, &f.file);
            let sent = client.open(&f.file, &f.new_text).unwrap_or(false);
            if Lang::from_path(&f.file) == Some(Lang::Vue) {
                let (vue_root, _) = server_root(&f.file, root, Lang::Vue);
                if let Ok(vue) = self.client(&vue_root, Lang::Vue, deadline) {
                    let _ = vue.open(&f.file, &f.new_text);
                }
            }
            client.saved(&f.file);
            sends[i] = (pushes, sent);
        }
        let mut after = Vec::new();
        for (f, (pushes, sent)) in files.iter().zip(sends).take(20) {
            after.push(current_diagnostics(
                &client, &f.file, language, sent, pushes, deadline,
            ));
        }
        let count: usize = files.iter().map(|f| f.edits.len()).sum();
        let mut listing = files
            .iter()
            .take(8)
            .map(|f| format!("{} {}", f.rel, f.edits.len()))
            .collect::<Vec<_>>()
            .join(" · ");
        if files.len() > 8 {
            listing.push_str(&format!(" · … {} more", files.len() - 8));
        }
        let diagnostics = rename_diagnostics(language, &files, &before, &after);
        Ok(format!(
            "renamed {} → {}: {} edits in {} files\n  {}\n{}{}",
            selected.path,
            new_name,
            count,
            files.len(),
            listing,
            diagnostics,
            clangd_notice(language, &server).map_or(String::new(), |n| format!("\n{n}"))
        ))
    }
    pub fn replace_symbol(&self, args: Option<&Value>) -> Result<String, String> {
        self.edit(args, false)
    }
    pub fn insert(&self, args: Option<&Value>) -> Result<String, String> {
        self.edit(args, true)
    }
    fn edit(&self, args: Option<&Value>, inserting: bool) -> Result<String, String> {
        let input = parse_write(args, inserting)?;
        let deadline = Instant::now() + Duration::from_secs(45);
        let root = self.root.as_ref().map_err(Clone::clone)?;
        let file = checked_path(root, &input.raw)?;
        let (pending, written) = {
            let _guard = self.shared.writes.acquire(&file, deadline)?;
            let pending = self.write_under_lock(&input, deadline)?;
            // Still under the lock: sent later, this text could replace that of a newer edit.
            let written = self.send_written(&pending);
            (pending, written)
        };
        let (first, last, symbol, after) = self.refine(&pending, written);
        if !inserting && !symbol.is_empty() {
            lock(&self.seen).note(&pending.file, &symbol);
        }
        Ok(format!(
            "{}\n{}",
            finish_line(&pending, first, last),
            format_edit_diagnostics(
                pending.language,
                pending.before.as_deref(),
                after.as_deref(),
                Some((first, last)),
            )
        ))
    }
    fn write_under_lock(&self, input: &WriteInput, deadline: Instant) -> Result<Pending, String> {
        let mut retry = false;
        loop {
            let attempt = self.prepare(input, deadline)?;
            match crate::edit::write_atomic(
                &attempt.pending.file,
                attempt.bom,
                &attempt.pending.composed.file,
                &attempt.fingerprint,
            ) {
                Ok(()) => return Ok(attempt.pending),
                Err(crate::edit::WriteError::Changed) if !retry => retry = true,
                Err(crate::edit::WriteError::Changed) => {
                    return Err(format!(
                        "{} is being changed by something else; nothing was changed",
                        input.raw
                    ));
                }
                Err(crate::edit::WriteError::Failed(message)) => return Err(message),
            }
        }
    }
    fn prepare(&self, input: &WriteInput, deadline: Instant) -> Result<Attempt, String> {
        let root = self.root.as_ref().map_err(Clone::clone)?;
        let file = checked_path(root, &input.raw)?;
        let (bom, text) = crate::edit::read_source(&file)?;
        let fingerprint = crate::edit::fingerprint(&file)?;
        let language = file_language(&file)?;
        let (server, _) = server_root(&file, root, language);
        let client = self
            .client(&server, semantic(language), deadline)
            .map_err(|e| e.to_string())?;
        client.wait_loaded(deadline)?;
        let before_sync = push_count(&client, &file);
        let changed = client.sync_open().map_err(|e| e.to_string())?;
        let sent_sync = changed.iter().any(|p| p == &file);
        let before_open = push_count(&client, &file);
        let sent_open = client.open(&file, &text).map_err(|e| e.to_string())?;
        let before = current_diagnostics(
            &client,
            &file,
            language,
            sent_sync || sent_open,
            if sent_sync { before_sync } else { before_open },
            deadline,
        );
        let symbol_client = self.open_symbols(&server, language, &file, &text, deadline)?;
        let raw_tree = symbol_client
            .symbols(&file, deadline)
            .map_err(|e| e.to_string())?;
        ensure_hierarchical(&raw_tree, &input.raw)?;
        let tree = normalize_symbols(raw_tree, language);
        let encoding = lock(&symbol_client.encoding).clone();
        let mut found = Vec::new();
        find_in_tree(
            tree.as_array().unwrap_or(&[]),
            &mut Vec::new(),
            &input.name,
            false,
            None,
            &mut found,
            language,
            &encoding,
        );
        let selected = select_candidate(&found, &input.name, &input.raw, input.line)?;
        let span = selected.span.as_ref().ok_or_else(|| {
            format!(
                "this language server gives no editable ranges for {}",
                input.raw
            )
        })?;
        let (first, last) = crate::edit::symbol_text(
            &text,
            language,
            &encoding,
            span.range,
            span.selection,
            &selected.own_name,
        )?;
        let symbol = crate::edit::line_span(&text, first, last).ok_or_else(|| {
            format!(
                "the language server and the file disagree about {}; nothing was changed",
                selected.own_name
            )
        })?;
        if input.place.is_none() {
            require_seen(
                &mut lock(&self.seen),
                &file,
                &selected.path,
                &input.raw,
                first as u64 + 1,
                last as u64 + 1,
                symbol,
            )?;
        }
        let composed = crate::edit::compose_edit(
            &text,
            first,
            last,
            &input.text,
            input.place,
            &selected.path,
            &input.raw,
        );
        if composed.count == 0 {
            return Err("text must not be empty".into());
        }
        let expected_anchor = match input.place {
            None => first,
            Some(place) => {
                crate::edit::anchor_line_after_insert(&text, first, last, place, composed.count)
            }
        };
        Ok(Attempt {
            pending: Pending {
                client,
                file,
                raw: input.raw.clone(),
                language,
                encoding,
                name: input.name.clone(),
                name_path: selected.path.clone(),
                old_first: first,
                old_last: last,
                expected_anchor,
                composed,
                place: input.place,
                deadline,
                before,
            },
            fingerprint,
            bom,
        })
    }
    /// Gives the servers the text that was just written.
    fn send_written(&self, pending: &Pending) -> Written {
        let source = crate::edit::read_source(&pending.file)
            .map(|(_, text)| text)
            .unwrap_or_else(|_| pending.composed.file.clone());
        let pushes_before = push_count(&pending.client, &pending.file);
        let sent = pending
            .client
            .open(&pending.file, &pending.composed.file)
            .ok();
        let mut symbol_client = None;
        if sent.is_some() {
            pending.client.saved(&pending.file);
            symbol_client = self.root.as_ref().ok().and_then(|root| {
                let (server, _) = server_root(&pending.file, root, pending.language);
                self.open_symbols(
                    &server,
                    pending.language,
                    &pending.file,
                    &pending.composed.file,
                    pending.deadline,
                )
                .ok()
            });
        }
        Written {
            source,
            pushes_before,
            sent,
            symbol_client,
        }
    }
    fn refine(
        &self,
        pending: &Pending,
        written: Written,
    ) -> (usize, usize, String, Option<Vec<Value>>) {
        let Written {
            source,
            pushes_before,
            sent,
            symbol_client,
        } = written;
        let fallback = (
            pending.composed.new_first,
            pending.composed.new_last,
            span_of(
                &source,
                pending.composed.new_first,
                pending.composed.new_last,
            ),
        );
        let Some(sent) = sent else {
            return (fallback.0, fallback.1, fallback.2, None);
        };
        let after = pending.before.as_ref().and_then(|_| {
            current_diagnostics(
                &pending.client,
                &pending.file,
                pending.language,
                sent,
                pushes_before,
                pending.deadline,
            )
        });
        let Some(symbol_client) = symbol_client else {
            return (fallback.0, fallback.1, fallback.2, after);
        };
        let Ok(raw_tree) = symbol_client.symbols_now(&pending.file, pending.deadline) else {
            return (fallback.0, fallback.1, fallback.2, after);
        };
        if ensure_hierarchical(&raw_tree, &pending.raw).is_err() {
            return (fallback.0, fallback.1, fallback.2, after);
        }
        let tree = normalize_symbols(raw_tree, pending.language);
        let symbols = tree.as_array().unwrap_or(&[]);
        if pending.place.is_none() {
            let Some((first, last)) = narrowest_at(
                symbols,
                &source,
                pending.language,
                &pending.encoding,
                pending.expected_anchor,
            ) else {
                return (fallback.0, fallback.1, fallback.2, after);
            };
            return (first, last, span_of(&source, first, last), after);
        }
        let Some(place) = pending.place else {
            return (fallback.0, fallback.1, fallback.2, after);
        };
        let Some((first, last)) = locate_anchor(
            symbols,
            &pending.name,
            &pending.name_path,
            &source,
            pending.language,
            &pending.encoding,
            pending.expected_anchor,
        ) else {
            return (fallback.0, fallback.1, fallback.2, after);
        };
        let Some((start, end)) =
            crate::edit::inserted_lines_beside(&source, first, last, place, pending.composed.count)
        else {
            return (fallback.0, fallback.1, fallback.2, after);
        };
        (start, end, span_of(&source, start, end), after)
    }
    fn remember_file(&self, path: &Path, bodies: &[String]) {
        let pairs: Vec<_> = bodies
            .iter()
            .map(|body| (path.to_path_buf(), body.clone()))
            .collect();
        self.remember_bodies(&pairs);
    }
    fn remember_bodies(&self, bodies: &[(PathBuf, String)]) {
        if bodies.is_empty() {
            return;
        }
        let mut seen = lock(&self.seen);
        for (path, body) in bodies {
            let Ok(path) = canonical(path) else {
                continue;
            };
            seen.note(&path, body);
        }
    }
    pub fn stop(&self) {
        self.shared.stop();
    }
}

const SEEN_LIMIT: usize = 4096;

#[derive(Default)]
struct SeenSet {
    hashes: HashSet<u64>,
}
impl SeenSet {
    fn note(&mut self, path: &Path, symbol: &str) {
        self.add(seen_hash(path, symbol));
    }
    fn add(&mut self, hash: u64) {
        if self.hashes.len() >= SEEN_LIMIT && !self.hashes.contains(&hash) {
            // ponytail: at 4096 the set is cleared instead of dropping one entry
            self.hashes.clear();
        }
        self.hashes.insert(hash);
    }
    fn contains_symbol(&self, path: &Path, symbol: &str) -> bool {
        self.hashes.contains(&seen_hash(path, symbol))
    }
}

fn seen_hash(path: &Path, symbol: &str) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    path.to_string_lossy().hash(&mut hasher);
    symbol.hash(&mut hasher);
    hasher.finish()
}

fn unseen_message(name_path: &str, path: &str, first: u64, last: u64, symbol: &str) -> String {
    let mut out = format!(
        "not replaced: this session has not read {name_path} as it is now. Its current text, {path} {first}-{last}:\n<<<\n"
    );
    for row in crate::edit::line_contents(symbol) {
        out.push_str(&row);
        out.push('\n');
    }
    out.push_str(">>>\nCall replace_symbol again to replace it.");
    out
}

fn require_seen(
    set: &mut SeenSet,
    path: &Path,
    name_path: &str,
    file: &str,
    first: u64,
    last: u64,
    symbol: &str,
) -> Result<(), String> {
    if set.contains_symbol(path, symbol) {
        return Ok(());
    }
    set.note(path, symbol);
    Err(unseen_message(name_path, file, first, last, symbol))
}

#[derive(Debug)]
struct WriteInput {
    name: String,
    raw: String,
    text: String,
    line: Option<u64>,
    place: Option<crate::edit::Place>,
}

fn parse_write(args: Option<&Value>, inserting: bool) -> Result<WriteInput, String> {
    let name = args
        .and_then(|v| v.str_at("name"))
        .ok_or("name must be a string")?;
    let raw = args
        .and_then(|v| v.str_at("path"))
        .ok_or("path must be a string")?;
    let text = args
        .and_then(|v| v.str_at("text"))
        .ok_or("text must be a string")?;
    if text.chars().all(char::is_whitespace) {
        return Err("text must not be empty".into());
    }
    let line = if args.and_then(|v| v.get("line")).is_some() {
        Some(positive_arg(args, "line", 1)? as u64)
    } else {
        None
    };
    let place = if inserting {
        Some(match args.and_then(|v| v.str_at("where")) {
            Some("before") => crate::edit::Place::Before,
            Some("after") => crate::edit::Place::After,
            _ => return Err("where must be \"before\" or \"after\"".into()),
        })
    } else {
        None
    };
    Ok(WriteInput {
        name: name.to_string(),
        raw: raw.to_string(),
        text: text.to_string(),
        line,
        place,
    })
}

struct Pending {
    client: Arc<Client>,
    file: PathBuf,
    raw: String,
    language: Lang,
    encoding: String,
    name: String,
    name_path: String,
    old_first: usize,
    old_last: usize,
    expected_anchor: usize,
    composed: crate::edit::Composed,
    place: Option<crate::edit::Place>,
    deadline: Instant,
    before: Option<Vec<Value>>,
}

/// What the servers were told of an edit, and what they had said before.
struct Written {
    source: String,
    pushes_before: u64,
    /// Whether the text was new to the server; `None` if it is gone.
    sent: Option<bool>,
    symbol_client: Option<Arc<Client>>,
}

struct Attempt {
    pending: Pending,
    fingerprint: crate::edit::Fingerprint,
    bom: bool,
}

fn finish_line(pending: &Pending, first: usize, last: usize) -> String {
    if first == pending.composed.new_first && last == pending.composed.new_last {
        return pending.composed.line.clone();
    }
    match pending.place {
        None => crate::edit::replace_message(
            &pending.name_path,
            &pending.raw,
            pending.old_first,
            pending.old_last,
            first,
            last,
            pending.composed.as_given,
        ),
        Some(place) => crate::edit::insert_message(
            &pending.name_path,
            &pending.raw,
            pending.composed.count,
            place,
            first,
            last,
        ),
    }
}

fn ensure_hierarchical(tree: &Value, path: &str) -> Result<(), String> {
    match tree {
        Value::Null => Ok(()),
        Value::Arr(items)
            if items
                .iter()
                .all(|item| item.get("selectionRange").is_some()) =>
        {
            Ok(())
        }
        _ => Err(format!(
            "this language server gives no editable ranges for {path}"
        )),
    }
}

fn span_of(text: &str, first: usize, last: usize) -> String {
    crate::edit::line_span(text, first, last)
        .unwrap_or("")
        .to_string()
}

fn each_symbol<'a>(symbols: &'a [Value], visit: &mut dyn FnMut(&'a Value)) {
    fn walk<'a>(symbols: &'a [Value], visit: &mut dyn FnMut(&'a Value)) {
        for symbol in symbols {
            visit(symbol);
            if let Some(children) = symbol.get("children").and_then(Value::as_array) {
                walk(children, visit);
            }
        }
    }
    walk(symbols, visit);
}

fn symbol_bounds(
    symbol: &Value,
    text: &str,
    language: Lang,
    encoding: &str,
) -> Option<(usize, usize)> {
    let name = symbol.str_at("name")?;
    let range = symbol.get("range").and_then(lsp_range)?;
    let selection = symbol.get("selectionRange").and_then(lsp_range)?;
    crate::edit::symbol_text(text, language, encoding, range, selection, name).ok()
}

fn narrowest_at(
    symbols: &[Value],
    text: &str,
    language: Lang,
    encoding: &str,
    anchor: usize,
) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    each_symbol(symbols, &mut |symbol| {
        let Some((first, last)) = symbol_bounds(symbol, text, language, encoding) else {
            return;
        };
        if first != anchor {
            return;
        }
        let narrower = best.is_none_or(|(_, old_last)| {
            last.saturating_sub(first) < old_last.saturating_sub(anchor)
        });
        if narrower {
            best = Some((first, last));
        }
    });
    best
}

fn locate_anchor(
    symbols: &[Value],
    name: &str,
    name_path: &str,
    text: &str,
    language: Lang,
    encoding: &str,
    expected_first: usize,
) -> Option<(usize, usize)> {
    let mut found = Vec::new();
    find_in_tree(
        symbols,
        &mut Vec::new(),
        name,
        false,
        None,
        &mut found,
        language,
        encoding,
    );
    let exact = found.iter().any(|item| item.path == name_path);
    let mut best: Option<(usize, usize)> = None;
    for item in &found {
        if exact && item.path != name_path {
            continue;
        }
        let Some(span) = &item.span else {
            continue;
        };
        let Ok((first, last)) = crate::edit::symbol_text(
            text,
            language,
            encoding,
            span.range,
            span.selection,
            &item.own_name,
        ) else {
            continue;
        };
        if first != expected_first {
            continue;
        }
        let narrower = best.is_none_or(|(_, old_last)| {
            last.saturating_sub(first) < old_last.saturating_sub(expected_first)
        });
        if narrower {
            best = Some((first, last));
        }
    }
    best
}

const FILTER_KINDS: [&str; 10] = [
    "function",
    "method",
    "class",
    "struct",
    "enum",
    "interface",
    "constant",
    "variable",
    "field",
    "module",
];
fn file_language(file: &Path) -> Result<Lang, String> {
    Lang::from_path(file).ok_or_else(|| {
        format!(
            "no language server is configured for .{} files",
            file.extension().and_then(|e| e.to_str()).unwrap_or("")
        )
    })
}
fn scan_sources(dir: &Path, language: Lang) -> Vec<PathBuf> {
    fn visit(dir: &Path, language: Lang, depth: usize, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_file() && Lang::from_path(&path) == Some(language) {
                out.push(path);
            } else if kind.is_dir()
                && depth < 3
                && ![
                    ".git",
                    "node_modules",
                    "target",
                    "vendor",
                    ".venv",
                    "venv",
                    "__pycache__",
                    "dist",
                    "build",
                ]
                .contains(&entry.file_name().to_string_lossy().as_ref())
            {
                visit(&path, language, depth + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    visit(dir, language, 1, &mut out);
    out.sort();
    out
}
fn normalize_symbols(mut tree: Value, language: Lang) -> Value {
    fn visit(items: &mut Vec<Value>, language: Lang, top: bool) {
        if matches!(language, Lang::TypeScript | Lang::Vue) {
            items.sort_by_key(|v| {
                let start = v.get("range").and_then(|r| r.get("start"));
                (
                    number(start.and_then(|s| s.get("line"))),
                    number(start.and_then(|s| s.get("character"))),
                )
            });
        }
        for item in items {
            let parent_kind = number(item.get("kind"));
            let parent_name = item.str_at("name").unwrap_or("").to_owned();
            if let Value::Obj(fields) = item {
                if top
                    && language == Lang::Go
                    && let Some((_, Value::Str(name))) =
                        fields.iter_mut().find(|(k, _)| k == "name")
                    && let Some((receiver, method)) =
                        name.strip_prefix('(').and_then(|n| n.split_once(")."))
                {
                    let receiver = receiver
                        .trim_start_matches('*')
                        .split('[')
                        .next()
                        .unwrap_or("");
                    if !receiver.is_empty() && !method.is_empty() {
                        *name = format!("{receiver}/{method}");
                    }
                }
                // clangd names a method defined outside its class `Class::method`.
                if language == Lang::Cpp
                    && let Some((_, Value::Str(name))) =
                        fields.iter_mut().find(|(k, _)| k == "name")
                    && name.contains("::")
                {
                    *name = name.replace("::", "/");
                }
                if let Some((_, Value::Arr(children))) =
                    fields.iter_mut().find(|(k, _)| k == "children")
                {
                    if language == Lang::Kotlin {
                        children.retain(|c| {
                            number(c.get("kind")) != 9
                                || c.str_at("name") != Some(parent_name.as_str())
                        });
                    }
                    if language == Lang::Python && matches!(parent_kind, 6 | 9 | 12) {
                        children.retain(|c| number(c.get("kind")) != 13);
                    }
                    visit(children, language, false);
                }
            }
        }
    }
    if let Value::Arr(items) = &mut tree {
        visit(items, language, true);
    }
    tree
}
#[allow(clippy::too_many_arguments)]
fn format_directory_trees(
    root: &Path,
    trees: &BTreeMap<PathBuf, Option<(Value, String, String)>>,
    name: &str,
    substring: bool,
    filter: Option<&str>,
    max: usize,
    body: bool,
    limited: bool,
) -> (String, Vec<(PathBuf, String)>) {
    let mut matches = Vec::new();
    let mut skipped = 0;
    for (path, entry) in trees {
        let Some((tree, text, encoding)) = entry else {
            skipped += 1;
            continue;
        };
        let mut found = Vec::new();
        find_in_tree(
            tree.as_array().unwrap_or(&[]),
            &mut Vec::new(),
            name,
            substring,
            filter,
            &mut found,
            Lang::from_path(path).unwrap_or(Lang::Rust),
            encoding,
        );
        for item in found {
            matches.push((path.clone(), relative(root, path), text, item));
        }
    }
    matches.sort_by(|a, b| a.1.cmp(&b.1));
    let mut lines = vec![format!(
        "{} {}",
        matches.len(),
        if matches.len() == 1 {
            "match"
        } else {
            "matches"
        }
    )];
    let mut seen = Vec::new();
    for (absolute, path, text, item) in matches.iter().take(max) {
        let (formatted, bodies) = render_found(path, text, std::slice::from_ref(item), 1, body);
        lines.extend(formatted.lines().skip(1).map(str::to_owned));
        for body_text in bodies {
            seen.push((absolute.clone(), body_text));
        }
    }
    if matches.len() > max {
        lines.push(format!(
            "… {} more matches not shown; narrow with path or kind",
            matches.len() - max
        ));
    }
    if skipped > 0 {
        lines.push(format!("{skipped} files could not be read from the server"));
    }
    if limited {
        lines.push("the server's limit was reached; narrow with path".into());
    }
    (lines.join("\n"), seen)
}
fn workspace_files(
    root: &Path,
    directory: &Path,
    workspace: &Value,
    language: Lang,
) -> BTreeMap<String, PathBuf> {
    let mut files = BTreeMap::new();
    for symbol in workspace.as_array().unwrap_or(&[]) {
        let Some(path) = symbol
            .get("location")
            .and_then(|l| l.str_at("uri"))
            .and_then(crate::lsp::decode_file_uri)
        else {
            continue;
        };
        if Lang::from_path(&path) != Some(language) || inside_root(directory, &path).is_none() {
            continue;
        }
        if let Some(rel) = inside_root(root, &path) {
            files.insert(rel, path);
        }
    }
    files
}
#[allow(clippy::too_many_arguments)]
#[cfg(test)]
fn format_directory(
    root: &Path,
    directory: &Path,
    workspace: &Value,
    trees: &BTreeMap<PathBuf, Option<(Value, String, String)>>,
    name: &str,
    substring: bool,
    filter: Option<&str>,
    max: usize,
    body: bool,
) -> String {
    let mut matches = Vec::new();
    let mut skipped = 0;
    for (rel, path) in workspace_files(root, directory, workspace, Lang::Rust) {
        let Some(Some((tree, text, encoding))) = trees.get(&path) else {
            skipped += 1;
            continue;
        };
        let mut found = Vec::new();
        find_in_tree(
            tree.as_array().unwrap_or(&[]),
            &mut Vec::new(),
            name,
            substring,
            filter,
            &mut found,
            Lang::Rust,
            encoding,
        );
        for item in found {
            matches.push((rel.clone(), text, item));
        }
    }
    let mut lines = vec![format!(
        "{} {}",
        matches.len(),
        if matches.len() == 1 {
            "match"
        } else {
            "matches"
        }
    )];
    for (path, text, item) in matches.iter().take(max) {
        let formatted = format_found(path, text, std::slice::from_ref(item), 1, body);
        lines.extend(formatted.lines().skip(1).map(str::to_owned));
    }
    if matches.len() > max {
        lines.push(format!(
            "… {} more matches not shown; narrow with path or kind",
            matches.len() - max
        ));
    }
    if skipped > 0 {
        lines.push(format!("{skipped} files could not be read from the server"));
    }
    if workspace.as_array().is_some_and(|a| a.len() == 128) {
        lines.push("the server's limit was reached; narrow with path".into());
    }
    lines.join("\n")
}

fn character_column(line: &str, position: u64, encoding: &str) -> usize {
    let mut units = 0u64;
    let mut count = 0usize;
    for c in line.chars() {
        let width = if encoding == "utf-8" {
            c.len_utf8()
        } else {
            c.len_utf16()
        } as u64;
        if units.saturating_add(width) > position {
            break;
        }
        units += width;
        count += 1;
    }
    count + 1
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PullAttempt {
    Full,
    MethodNotFound,
    Failed,
    Timeout,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DiagChoice {
    UsePull,
    WaitForPush,
    UseStored,
    NotReady,
}
fn choose_diagnostics(
    pull: PullAttempt,
    text_sent: bool,
    counter_before: u64,
    counter_after: u64,
    wait_expired: bool,
) -> DiagChoice {
    if pull == PullAttempt::Full {
        return DiagChoice::UsePull;
    }
    if !text_sent {
        return DiagChoice::UseStored;
    }
    if counter_after > counter_before {
        return DiagChoice::UseStored;
    }
    if wait_expired {
        DiagChoice::NotReady
    } else {
        DiagChoice::WaitForPush
    }
}
fn classify_pull(result: &Result<Value, Error>) -> PullAttempt {
    match result {
        Ok(report)
            if report.str_at("kind") == Some("full")
                && report.get("items").and_then(Value::as_array).is_some() =>
        {
            PullAttempt::Full
        }
        Err(Error::Rpc(-32601, _)) => PullAttempt::MethodNotFound,
        Err(Error::Timeout) => PullAttempt::Timeout,
        _ => PullAttempt::Failed,
    }
}
fn push_count(client: &Client, file: &Path) -> u64 {
    lock(&client.state)
        .diagnostic_pushes
        .get(file)
        .copied()
        .unwrap_or(0)
}
fn push_snapshot(client: &Client, file: &Path) -> (u64, Vec<Value>) {
    let state = lock(&client.state);
    (
        state.diagnostic_pushes.get(file).copied().unwrap_or(0),
        state.diagnostics.get(file).cloned().unwrap_or_default(),
    )
}
fn current_diagnostics(
    client: &Client,
    file: &Path,
    language: Lang,
    text_sent: bool,
    pushes_before: u64,
    deadline: Instant,
) -> Option<Vec<Value>> {
    let (limit, quiet) = match language {
        Lang::Rust => (Duration::from_secs(4), Duration::ZERO),
        Lang::Python => (Duration::from_secs(3), Duration::from_millis(300)),
        Lang::Go => (Duration::from_secs(2), Duration::from_millis(300)),
        // clangd rebuilds the headers of a file before its final push: seconds on a big project.
        Lang::Cpp => (Duration::from_secs(20), Duration::from_millis(500)),
        Lang::Kotlin | Lang::Swift => (Duration::from_secs(5), Duration::ZERO),
        _ => (Duration::from_secs(3), Duration::from_secs(1)),
    };
    let end = (Instant::now() + limit).min(deadline);
    if matches!(
        language,
        Lang::Rust | Lang::Python | Lang::Kotlin | Lang::Swift
    ) {
        let result = pull_diagnostic(client, file, end);
        match classify_pull(&result) {
            PullAttempt::Full => {
                return result.ok()?.get("items")?.as_array().map(<[Value]>::to_vec);
            }
            PullAttempt::MethodNotFound if language == Lang::Python => {}
            _ => return None,
        }
    }
    if matches!(language, Lang::TypeScript | Lang::Vue)
        && let Some(items) = tsserver_diagnostics(client, file, end)
    {
        return Some(items);
    }
    if matches!(language, Lang::Go | Lang::Cpp) {
        // gopls names the version each push is for; pushes for older versions arrive late.
        let sent = client.version(file)?;
        // clangd pushes once from the old headers, goes idle, and pushes again 70 ms later
        // (measured): its answer counts once it has stood for half a second.
        let hold = if language == Lang::Cpp {
            quiet
        } else {
            Duration::ZERO
        };
        let mut stable: Option<(u64, Instant)> = None;
        loop {
            let state = lock(&client.state);
            let pushes = state.diagnostic_pushes.get(file).copied().unwrap_or(0);
            if state
                .diagnostic_versions
                .get(file)
                .is_some_and(|v| *v >= sent)
                && !state.busy_files.contains(file)
            {
                match stable {
                    Some((n, since)) if n == pushes && since.elapsed() >= hold => {
                        return Some(state.diagnostics.get(file).cloned().unwrap_or_default());
                    }
                    Some((n, _)) if n == pushes => {}
                    _ => stable = Some((pushes, Instant::now())),
                }
                if hold.is_zero() {
                    return Some(state.diagnostics.get(file).cloned().unwrap_or_default());
                }
            } else {
                stable = None;
            }
            drop(state);
            if Instant::now() >= end {
                return None;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    if !text_sent {
        return Some(push_snapshot(client, file).1);
    }
    let mut last = pushes_before;
    let mut changed_at = None;
    loop {
        let (count, stored) = push_snapshot(client, file);
        let now = Instant::now();
        if count > last {
            last = count;
            changed_at = Some(now);
        }
        if changed_at.is_some_and(|t| now.duration_since(t) >= quiet) {
            return Some(stored);
        }
        if now >= end {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50).min(end.saturating_duration_since(now)));
    }
}
/// typescript-language-server has no pull diagnostics and its pushes carry no version and no end
/// mark, so the answer is asked from tsserver itself through the server's `typescript.tsserverRequest`.
fn tsserver_diagnostics(client: &Client, file: &Path, end: Instant) -> Option<Vec<Value>> {
    let path = file.to_string_lossy().replace('\\', "/");
    let mut out = Vec::new();
    for command in ["syntacticDiagnosticsSync", "semanticDiagnosticsSync"] {
        let answer = client
            .request(
                "workspace/executeCommand",
                crate::lsp::obj(vec![
                    ("command", crate::lsp::s("typescript.tsserverRequest")),
                    (
                        "arguments",
                        Value::Arr(vec![
                            crate::lsp::s(command),
                            crate::lsp::obj(vec![("file", crate::lsp::s(&path))]),
                        ]),
                    ),
                ]),
                end.saturating_duration_since(Instant::now()),
            )
            .ok()?;
        out.extend(tsserver_items(&answer)?);
    }
    Some(out)
}
/// tsserver diagnostics (`text`, `category`, 1-based `start.line`) in the LSP shape the rest reads.
fn tsserver_items(answer: &Value) -> Option<Vec<Value>> {
    let body = answer.get("body").unwrap_or(answer).as_array()?;
    Some(
        body.iter()
            .map(|d| {
                let severity = match d.str_at("category") {
                    Some("error") => 1.0,
                    Some("warning") => 2.0,
                    _ => 4.0,
                };
                let line = number(d.get("start").and_then(|s| s.get("line"))).saturating_sub(1);
                crate::lsp::obj(vec![
                    ("severity", Value::Num(severity)),
                    ("code", d.get("code").cloned().unwrap_or(Value::Null)),
                    ("message", crate::lsp::s(d.str_at("text").unwrap_or(""))),
                    (
                        "range",
                        crate::lsp::obj(vec![(
                            "start",
                            crate::lsp::obj(vec![("line", Value::Num(line as f64))]),
                        )]),
                    ),
                ])
            })
            .collect(),
    )
}
fn diagnostic_key(item: &Value) -> (String, String) {
    let code = match item.get("code") {
        Some(Value::Str(s)) => s.clone(),
        Some(Value::Num(n)) => n.to_string(),
        _ => String::new(),
    };
    (code, item.str_at("message").unwrap_or("").to_owned())
}
/// Of several errors with one text, those inside the edited lines are taken as the new ones.
fn new_errors<'a>(
    before: &[Value],
    after: &'a [Value],
    edited: Option<(usize, usize)>,
) -> Vec<&'a Value> {
    let line = |v: &Value| {
        number(
            v.get("range")
                .and_then(|r| r.get("start"))
                .and_then(|s| s.get("line")),
        ) as usize
    };
    let inside = |v: &Value| edited.is_some_and(|(a, b)| (a..=b).contains(&line(v)));
    let mut counts = HashMap::new();
    for item in before.iter().filter(|v| number(v.get("severity")) == 1) {
        *counts.entry(diagnostic_key(item)).or_insert(0usize) += 1;
    }
    let mut result = Vec::new();
    let mut errors: Vec<_> = after
        .iter()
        .filter(|v| number(v.get("severity")) == 1)
        .collect();
    errors.sort_by_key(|v| inside(v));
    for item in errors {
        let count = counts.entry(diagnostic_key(item)).or_insert(0);
        if *count > 0 {
            *count -= 1;
        } else {
            result.push(item);
        }
    }
    result.sort_by_key(|v| line(v));
    result
}
fn format_edit_diagnostics(
    language: Lang,
    before: Option<&[Value]>,
    after: Option<&[Value]>,
    edited: Option<(usize, usize)>,
) -> String {
    let Some(before) = before else {
        return "diagnostics skipped: the state before the edit was not available in time".into();
    };
    let Some(after) = after else {
        return format!(
            "diagnostics not ready ({}); call diagnostics",
            language.display()
        );
    };
    let label = if language == Lang::Vue {
        "typescript-language-server + @vue/typescript-plugin"
    } else if language == Lang::Rust {
        "rust-analyzer; cargo check not waited for"
    } else {
        language.display()
    };
    let errors = new_errors(before, after, edited);
    let warnings = after
        .iter()
        .filter(|v| number(v.get("severity")) == 2)
        .count();
    let suffix = if warnings > 0 {
        format!("; {warnings} warnings in the file")
    } else {
        String::new()
    };
    if errors.is_empty() {
        return format!("no new errors ({label}){suffix}");
    }
    let mut output = format!(
        "{} new error{} ({label}){suffix}:",
        errors.len(),
        if errors.len() == 1 { "" } else { "s" }
    );
    for item in errors.iter().take(10) {
        let line = number(
            item.get("range")
                .and_then(|r| r.get("start"))
                .and_then(|s| s.get("line")),
        ) + 1;
        let message = item
            .str_at("message")
            .unwrap_or("")
            .lines()
            .next()
            .unwrap_or("");
        output.push_str(&format!("\n  {line}: {message}"));
    }
    if errors.len() > 10 {
        output.push_str(&format!("\n  … {} more", errors.len() - 10));
    }
    output
}
fn diagnostics_not_ready(server: &str) -> String {
    format!("diagnostics not ready: {server} has not reported on this file yet; call again")
}
fn pull_diagnostic(client: &Client, file: &Path, deadline: Instant) -> Result<Value, Error> {
    let pull_deadline = (Instant::now() + Duration::from_secs(4)).min(deadline);
    let mut result = Err(Error::Timeout);
    for attempt in 0..=3 {
        let remaining = pull_deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        result = client.request(
            "textDocument/diagnostic",
            crate::lsp::obj(vec![(
                "textDocument",
                crate::lsp::obj(vec![("uri", crate::lsp::s(&crate::lsp::uri(file)))]),
            )]),
            remaining,
        );
        if matches!(result, Err(Error::Rpc(-32801 | -32802, _))) && attempt < 3 {
            let pause = Duration::from_millis(200);
            if pull_deadline.saturating_duration_since(Instant::now()) < pause {
                result = Err(Error::Timeout);
                break;
            }
            std::thread::sleep(pause);
        } else {
            break;
        }
    }
    result
}
fn pushed_or_pulled(
    text_sent: bool,
    before: u64,
    result: &Result<Value, Error>,
    client: &Client,
    file: &Path,
    deadline: Instant,
) -> Result<(Vec<Value>, Vec<Value>), ()> {
    let (count, stored) = push_snapshot(client, file);
    match choose_diagnostics(classify_pull(result), text_sent, before, count, false) {
        DiagChoice::UsePull => {
            let pulled = result
                .as_ref()
                .ok()
                .and_then(|report| report.get("items"))
                .and_then(Value::as_array)
                .map(<[Value]>::to_vec)
                .unwrap_or_default();
            Ok((pulled, stored))
        }
        DiagChoice::UseStored => Ok((Vec::new(), stored)),
        DiagChoice::WaitForPush => Ok((
            Vec::new(),
            wait_for_diagnostic_push(client, file, before, deadline)?,
        )),
        DiagChoice::NotReady => Err(()),
    }
}
fn wait_for_diagnostic_push(
    client: &Client,
    file: &Path,
    before: u64,
    deadline: Instant,
) -> Result<Vec<Value>, ()> {
    let limit = (Instant::now() + Duration::from_secs(8)).min(deadline);
    loop {
        let (count, stored) = push_snapshot(client, file);
        let expired = Instant::now() >= limit;
        match choose_diagnostics(PullAttempt::Failed, true, before, count, expired) {
            DiagChoice::UseStored => return Ok(stored),
            DiagChoice::NotReady => return Err(()),
            DiagChoice::UsePull | DiagChoice::WaitForPush => {
                let left = limit.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return Err(());
                }
                std::thread::sleep(Duration::from_millis(50).min(left));
            }
        }
    }
}
fn diagnostic_label(language: Lang, flycheck: crate::lsp::Flycheck) -> String {
    match language {
        Lang::Rust => {
            let status = match flycheck {
                crate::lsp::Flycheck::Finished => "finished",
                crate::lsp::Flycheck::Running => "still running",
                crate::lsp::Flycheck::NotRun => "not run",
            };
            format!("rust-analyzer; cargo check {status}")
        }
        other => other.display().to_string(),
    }
}
#[allow(clippy::too_many_arguments)]
fn format_diagnostics(
    path: &str,
    text: &str,
    encoding: &str,
    pulled: &[Value],
    pushed: &[Value],
    errors_only: bool,
    server: &str,
) -> String {
    let mut seen = BTreeSet::new();
    let mut entries = Vec::new();
    for item in pulled.iter().chain(pushed) {
        let severity = number(item.get("severity"));
        if severity != 1 && (severity != 2 || errors_only) {
            continue;
        }
        let Some(message) = item.str_at("message") else {
            continue;
        };
        let Some(start) = item.get("range").and_then(|r| r.get("start")) else {
            continue;
        };
        let line = number(start.get("line"));
        let character = number(start.get("character"));
        if !seen.insert((line, character, severity, message.to_owned())) {
            continue;
        }
        let code = match item.get("code") {
            Some(Value::Str(s)) => Some(s.clone()),
            Some(Value::Num(n)) => Some(n.to_string()),
            _ => None,
        };
        entries.push((line, character, severity, message, code));
    }
    entries.sort_by_key(|e| (e.0, e.1));
    let errors = entries.iter().filter(|e| e.2 == 1).count();
    let warnings = entries.len() - errors;
    let count =
        |n, singular: &str, plural: &str| format!("{n} {}", if n == 1 { singular } else { plural });
    let counts = if errors_only {
        if errors == 0 {
            "no errors".into()
        } else {
            count(errors, "error", "errors")
        }
    } else if entries.is_empty() {
        "no errors or warnings".into()
    } else {
        format!(
            "{}, {}",
            count(errors, "error", "errors"),
            count(warnings, "warning", "warnings")
        )
    };
    let mut output = vec![format!("{path}: {counts} ({server})")];
    let lines: Vec<_> = text.lines().collect();
    for (line, character, severity, message, code) in entries.iter().take(200) {
        let source = usize::try_from(*line)
            .ok()
            .and_then(|n| lines.get(n))
            .copied()
            .unwrap_or("");
        let column = character_column(source, *character, encoding);
        let message: String = message
            .lines()
            .next()
            .unwrap_or("")
            .chars()
            .take(300)
            .collect();
        let code = code
            .as_ref()
            .map_or_else(String::new, |c| format!(" [{c}]"));
        output.push(format!(
            "  {} {}:{column} {message}{code}",
            if *severity == 1 { 'E' } else { 'W' },
            line.saturating_add(1)
        ));
    }
    if entries.len() > 200 {
        output.push(format!("… {} more not shown", entries.len() - 200));
    }
    output.join("\n")
}
fn bool_arg(args: Option<&Value>, key: &str) -> Result<bool, String> {
    match args.and_then(|v| v.get(key)) {
        None => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(format!("{key} must be a boolean")),
    }
}
fn positive_arg(args: Option<&Value>, key: &str, default: usize) -> Result<usize, String> {
    match args.and_then(|v| v.get(key)) {
        None => Ok(default),
        Some(Value::Num(n))
            if n.is_finite() && *n >= 1.0 && n.fract() == 0.0 && *n < usize::MAX as f64 =>
        {
            Ok(*n as usize)
        }
        _ => Err(format!("{key} must be an integer of at least 1")),
    }
}
struct RenameFile {
    file: PathBuf,
    rel: String,
    bom: bool,
    text: String,
    new_text: String,
    fingerprint: crate::edit::Fingerprint,
    edits: Vec<crate::edit::TextEdit>,
}

fn rename_files(
    root: &Path,
    client: &Client,
    result: &Value,
    encoding: &str,
) -> Result<Vec<RenameFile>, String> {
    let mut entries: Vec<(&str, Option<u64>, &[Value])> = Vec::new();
    if let Some(changes) = result.get("documentChanges").and_then(Value::as_array) {
        for change in changes {
            if change.get("kind").is_some() {
                return Err("not renamed: resource operation; nothing was changed".into());
            }
            let doc = change
                .get("textDocument")
                .ok_or("not renamed: invalid document edit; nothing was changed")?;
            let uri = doc
                .str_at("uri")
                .ok_or("not renamed: missing URI; nothing was changed")?;
            let version = match doc.get("version") {
                Some(Value::Num(n)) if *n >= 0.0 && n.fract() == 0.0 => Some(*n as u64),
                Some(Value::Null) | None => None,
                _ => {
                    return Err(format!(
                        "not renamed: {uri}: invalid version; nothing was changed"
                    ));
                }
            };
            let edits = change
                .get("edits")
                .and_then(Value::as_array)
                .ok_or("not renamed: invalid edits; nothing was changed")?;
            entries.push((uri, version, edits));
        }
    } else if let Some(Value::Obj(changes)) = result.get("changes") {
        for (uri, edits) in changes {
            entries.push((
                uri,
                None,
                edits
                    .as_array()
                    .ok_or("not renamed: invalid edits; nothing was changed")?,
            ));
        }
    }
    if entries.is_empty() || entries.iter().all(|(_, _, edits)| edits.is_empty()) {
        return Err("not renamed: the language server returned no edits".into());
    }
    let mut grouped: BTreeMap<PathBuf, RenameFile> = BTreeMap::new();
    for (uri, version, edits) in entries {
        let path = crate::lsp::decode_file_uri(uri)
            .ok_or_else(|| format!("not renamed: {uri}: invalid file URI; nothing was changed"))?;
        let fail = |reason: &str| {
            format!(
                "not renamed: {}: {reason}; nothing was changed",
                path.display()
            )
        };
        // Only the part below the session root counts: the project itself may live under a `target`.
        let below = inside_root(root, &path).ok_or_else(|| fail("outside the project root"))?;
        if below.split(['/', '\\']).any(|c| {
            matches!(
                c,
                "node_modules" | "target" | "vendor" | ".venv" | "site-packages" | ".git"
            )
        }) {
            return Err(fail("dependency or build directory"));
        }
        let file = checked_path(root, &path.to_string_lossy())
            .map_err(|_| fail("outside the project root or inaccessible"))?;
        let rel = relative(root, &file);
        if let (Some(expected), Some(actual)) = (version, client.version(&file))
            && expected != actual
        {
            return Err(fail("document version differs"));
        }
        if !grouped.contains_key(&file) {
            if std::fs::metadata(&file)
                .map_err(|e| fail(&e.to_string()))?
                .permissions()
                .readonly()
            {
                return Err(fail("read-only file"));
            }
            let fingerprint = crate::edit::fingerprint(&file).map_err(|e| fail(&e))?;
            let (bom, text) = crate::edit::read_source(&file).map_err(|e| fail(&e))?;
            if crate::edit::fingerprint(&file).map_err(|e| fail(&e))? != fingerprint {
                return Err(fail("file changed while reading"));
            }
            grouped.insert(
                file.clone(),
                RenameFile {
                    file: file.clone(),
                    rel,
                    bom,
                    text,
                    new_text: String::new(),
                    fingerprint,
                    edits: Vec::new(),
                },
            );
        }
        let item = grouped.get_mut(&file).expect("inserted above");
        for edit in edits {
            let range = edit
                .get("range")
                .and_then(strict_rename_range)
                .ok_or_else(|| fail("invalid range"))?;
            let new_text = edit
                .str_at("newText")
                .ok_or_else(|| fail("invalid replacement"))?
                .to_owned();
            item.edits.push(crate::edit::TextEdit { range, new_text });
        }
    }
    let mut files = Vec::new();
    for (_, mut f) in grouped {
        if f.edits.is_empty() {
            continue;
        }
        f.new_text = crate::edit::apply_text_edits(&f.text, &f.edits, encoding)
            .map_err(|e| format!("not renamed: {}: {e}; nothing was changed", f.rel))?;
        files.push(f);
    }
    Ok(files)
}

fn strict_rename_range(value: &Value) -> Option<crate::edit::Range> {
    fn position(value: &Value) -> Option<crate::edit::Position> {
        fn integer(value: Option<&Value>) -> Option<u64> {
            match value {
                Some(Value::Num(n))
                    if n.is_finite() && *n >= 0.0 && n.fract() == 0.0 && *n < u64::MAX as f64 =>
                {
                    Some(*n as u64)
                }
                _ => None,
            }
        }
        Some(crate::edit::Position {
            line: integer(value.get("line"))?,
            character: integer(value.get("character"))?,
        })
    }
    Some(crate::edit::Range {
        start: position(value.get("start")?)?,
        end: position(value.get("end")?)?,
    })
}

fn rename_diagnostics(
    language: Lang,
    files: &[RenameFile],
    before: &[Option<Vec<Value>>],
    after: &[Option<Vec<Value>>],
) -> String {
    if files.len() > 20 || before.iter().any(Option::is_none) {
        return "diagnostics skipped: the state before the edit was not available in time".into();
    }
    if after.len() != files.len() || after.iter().any(Option::is_none) {
        return format!(
            "diagnostics not ready ({}); call diagnostics",
            language.display()
        );
    }
    let label = if language == Lang::Vue {
        "typescript-language-server + @vue/typescript-plugin"
    } else if language == Lang::Rust {
        "rust-analyzer; cargo check not waited for"
    } else {
        language.display()
    };
    let mut lines = Vec::new();
    for ((f, b), a) in files.iter().zip(before).zip(after) {
        for error in new_errors(
            b.as_deref().unwrap_or(&[]),
            a.as_deref().unwrap_or(&[]),
            None,
        ) {
            let line = number(
                error
                    .get("range")
                    .and_then(|r| r.get("start"))
                    .and_then(|s| s.get("line")),
            ) + 1;
            let message = error
                .str_at("message")
                .unwrap_or("")
                .lines()
                .next()
                .unwrap_or("");
            lines.push(format!("  {}:{line}: {message}", f.rel));
        }
    }
    if lines.is_empty() {
        format!("no new errors ({label})")
    } else {
        format!(
            "{} new errors ({label}):\n{}",
            lines.len(),
            lines
                .iter()
                .take(10)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        )
    }
}

#[derive(Debug)]
struct SymbolSpan {
    range: crate::edit::Range,
    selection: crate::edit::Range,
}
#[derive(Debug)]
struct Found {
    path: String,
    kind: &'static str,
    first: u64,
    last: u64,
    name_line: u64,
    position: Value,
    own_name: String,
    language: Lang,
    encoding: String,
    span: Option<SymbolSpan>,
}
fn lsp_position(value: &Value) -> Option<crate::edit::Position> {
    value.get("character")?;
    Some(crate::edit::Position {
        line: number(value.get("line")),
        character: number(value.get("character")),
    })
}
fn lsp_range(value: &Value) -> Option<crate::edit::Range> {
    Some(crate::edit::Range {
        start: lsp_position(value.get("start")?)?,
        end: lsp_position(value.get("end")?)?,
    })
}
fn select_candidate<'a>(
    found: &'a [Found],
    name: &str,
    path: &str,
    line: Option<u64>,
) -> Result<&'a Found, String> {
    if found.is_empty() {
        return Err(format!("no symbol matches {name} in {path}"));
    }
    if let Some(n) = line {
        if let Some(item) = found
            .iter()
            .filter(|f| f.first <= n && n <= f.last)
            .min_by_key(|f| f.last.saturating_sub(f.first))
        {
            return Ok(item);
        }
    } else if let [one] = found {
        return Ok(one);
    }
    let mut message = if let Some(n) = line {
        format!("no candidate for {name} contains line {n} in {path}; candidates:")
    } else {
        format!(
            "{} symbols match {name} in {path}; call again with line:",
            found.len()
        )
    };
    for item in found {
        message.push_str(&format!(
            "\n  {path}:{}  {}  {}",
            item.name_line, item.kind, item.path
        ));
    }
    Err(message)
}
#[cfg(test)]
mod references_tests {
    use super::*;
    #[test]
    fn rename_diagnostic_states() {
        assert_eq!(
            rename_diagnostics(Lang::Go, &[], &[], &[]),
            "no new errors (gopls)"
        );
        assert!(rename_diagnostics(Lang::Go, &[], &[None], &[]).starts_with("diagnostics skipped"));
    }
    #[test]
    fn rename_ranges_require_nonnegative_integers() {
        let valid = crate::json::parse(
            r#"{"start":{"line":0,"character":1},"end":{"line":0,"character":2}}"#,
        )
        .unwrap();
        let invalid = crate::json::parse(
            r#"{"start":{"line":-1,"character":1},"end":{"line":0,"character":2}}"#,
        )
        .unwrap();
        assert!(strict_rename_range(&valid).is_some());
        assert!(strict_rename_range(&invalid).is_none());
    }
    fn found(path: &str, first: u64, last: u64) -> Found {
        Found {
            path: path.into(),
            kind: "function",
            first,
            last,
            name_line: first,
            position: Value::Null,
            own_name: path.into(),
            language: Lang::Rust,
            encoding: "utf-16".into(),
            span: None,
        }
    }
    #[test]
    fn candidates() {
        assert!(
            select_candidate(&[], "f", "a.rs", None)
                .unwrap_err()
                .contains("no symbol matches")
        );
        let items = vec![found("f", 2, 8), found("f", 12, 20)];
        let err = match select_candidate(&items, "f", "a.rs", None) {
            Err(e) => e,
            Ok(_) => panic!("ambiguous"),
        };
        assert!(
            err.contains("2 symbols match f in a.rs; call again with line:\n  a.rs:2  function  f")
        );
        assert_eq!(
            select_candidate(&items, "f", "a.rs", Some(15)).map(|f| f.first),
            Ok(12)
        );
        assert!(
            select_candidate(&items, "f", "a.rs", Some(10))
                .err()
                .unwrap()
                .contains("no candidate for f contains line 10")
        );
        let nested = vec![found("outer", 1, 30), found("outer/f", 5, 10)];
        assert_eq!(
            select_candidate(&nested, "f", "a.rs", Some(6)).map(|f| f.first),
            Ok(5)
        );
    }
    #[test]
    fn roots() {
        #[cfg(windows)]
        {
            assert_eq!(
                inside_root(
                    Path::new(r"\\?\C:\Project"),
                    Path::new(r"c:\project\src\x.rs")
                ),
                Some("src/x.rs".into())
            );
            assert_eq!(
                inside_root(Path::new(r"C:\Project"), Path::new(r"C:\Project2\x.rs")),
                None
            );
        }
        #[cfg(not(windows))]
        {
            assert_eq!(
                inside_root(Path::new("/project"), Path::new("/project/src/x.rs")),
                Some("src/x.rs".into())
            );
            assert_eq!(
                inside_root(Path::new("/project"), Path::new("/project2/x.rs")),
                None
            );
        }
    }
    #[test]
    fn enclosing() {
        let tree = crate::json::parse(r#"[{"name":"impl Client","range":{"start":{"line":0},"end":{"line":30}},"children":[{"name":"request","range":{"start":{"line":4},"end":{"line":10}}}]}]"#).unwrap();
        assert_eq!(enclosing_symbol(&tree, 6), "impl Client/request");
        assert_eq!(enclosing_symbol(&tree, 50), "-");
    }
    #[test]
    fn formatting() {
        let refs = vec![
            Reference {
                path: "b.rs".into(),
                line: 5,
                enclosing: "-".into(),
                text: " b ".into(),
            },
            Reference {
                path: "a.rs".into(),
                line: 2,
                enclosing: "f".into(),
                text: " a ".into(),
            },
            Reference {
                path: "a.rs".into(),
                line: 1,
                enclosing: "f".into(),
                text: " z ".into(),
            },
        ];
        let out = format_references("f", &refs, 1, Some("C:/outside.rs"), 1);
        assert!(out.starts_with("4 references to f in 2 files\na.rs\n  1  f  z\n  2  f  a"));
        assert!(out.contains("… 1 more references in 1 files not shown; raise max"));
        assert!(out.contains("(1 more in files outside the project: C:/outside.rs)"));
        assert_eq!(
            format_references("f", &[], 0, None, 100),
            "0 references to f"
        );
        assert!(
            format_references("f", &refs[..1], 0, None, 100)
                .starts_with("1 reference to f in 1 file")
        );
        let many: Vec<_> = (0..1000)
            .map(|line| Reference {
                path: "a".into(),
                line,
                enclosing: "f".into(),
                text: "x".repeat(160),
            })
            .collect();
        let out = format_references("f", &many, 0, None, 2000);
        assert!(out.chars().count() <= 20_000 && out.contains("more lines not shown"));
    }
}
fn enclosing_symbol(tree: &Value, line: u64) -> String {
    fn visit(
        symbols: &[Value],
        line: u64,
        path: &mut Vec<String>,
        best: &mut Option<(u64, usize, String)>,
    ) {
        for symbol in symbols {
            let Some(name) = symbol.str_at("name") else {
                continue;
            };
            path.push(name.to_string());
            let range = symbol
                .get("range")
                .or_else(|| symbol.get("location").and_then(|v| v.get("range")));
            if let Some(range) = range {
                let first =
                    number(range.get("start").and_then(|s| s.get("line"))).saturating_add(1);
                let last = number(range.get("end").and_then(|s| s.get("line"))).saturating_add(1);
                let size = last.saturating_sub(first);
                if first <= line
                    && line <= last
                    && best.as_ref().is_none_or(|(old, depth, _)| {
                        size < *old || (size == *old && path.len() > *depth)
                    })
                {
                    *best = Some((size, path.len(), path.join("/")));
                }
            }
            visit(
                symbol
                    .get("children")
                    .and_then(Value::as_array)
                    .unwrap_or(&[]),
                line,
                path,
                best,
            );
            path.pop();
        }
    }
    let mut best = None;
    visit(
        tree.as_array().unwrap_or(&[]),
        line,
        &mut Vec::new(),
        &mut best,
    );
    best.map_or_else(|| "-".to_string(), |(_, _, path)| path)
}
struct Reference {
    path: String,
    line: u64,
    enclosing: String,
    text: String,
}
fn format_references(
    name: &str,
    refs: &[Reference],
    outside: usize,
    first: Option<&str>,
    max: usize,
) -> String {
    let mut files: BTreeMap<&str, Vec<&Reference>> = BTreeMap::new();
    for r in refs {
        files.entry(&r.path).or_default().push(r);
    }
    for entries in files.values_mut() {
        entries.sort_by_key(|r| r.line);
    }
    let total = refs.len() + outside;
    if total == 0 {
        return format!("0 references to {name}");
    }
    let mut lines = vec![format!(
        "{total} {} to {name} in {} {}",
        if total == 1 {
            "reference"
        } else {
            "references"
        },
        files.len(),
        if files.len() == 1 { "file" } else { "files" }
    )];
    let mut shown = 0;
    let mut shown_files = 0;
    for (path, entries) in &files {
        if shown_files > 0 && shown + entries.len() > max {
            break;
        }
        lines.push((*path).to_string());
        for r in entries {
            lines.push(format!(
                "  {}  {}  {}",
                r.line,
                r.enclosing,
                r.text.trim().chars().take(160).collect::<String>()
            ));
        }
        shown += entries.len();
        shown_files += 1;
    }
    if shown < refs.len() {
        lines.push(format!(
            "… {} more references in {} files not shown; raise max",
            refs.len() - shown,
            files.len() - shown_files
        ));
    }
    if outside > 0 {
        lines.push(format!(
            "({outside} more in files outside the project: {})",
            first.unwrap_or("unknown")
        ));
    }
    let total_lines = lines.len();
    let mut count = 0;
    let mut used = 0;
    for line in &lines {
        let size = line.chars().count() + usize::from(count > 0);
        if used + size > 20_000 {
            break;
        }
        used += size;
        count += 1;
    }
    if count < total_lines {
        loop {
            let footer = format!("… {} more lines not shown", total_lines - count);
            if used + usize::from(count > 0) + footer.chars().count() <= 20_000 {
                lines.truncate(count);
                lines.push(footer);
                break;
            }
            if count == 0 {
                return footer;
            }
            count -= 1;
            used -= lines.get(count).map_or(0, |s| s.chars().count()) + usize::from(count > 0);
        }
    }
    lines.join("\n")
}
#[allow(clippy::too_many_arguments)]
fn find_in_tree<'a>(
    symbols: &'a [Value],
    path: &mut Vec<&'a str>,
    pattern: &str,
    substring: bool,
    filter: Option<&str>,
    out: &mut Vec<Found>,
    language: Lang,
    encoding: &str,
) {
    for symbol in symbols {
        let Some(name) = symbol.str_at("name") else {
            continue;
        };
        let components: Vec<_> = name.split('/').collect();
        path.extend(components.iter().copied());
        let k = kind(number(symbol.get("kind")));
        let range = symbol
            .get("range")
            .or_else(|| symbol.get("location").and_then(|v| v.get("range")));
        if filter.is_none_or(|f| f == k) && matches_path(path, pattern, substring) {
            let first = number(
                range
                    .and_then(|v| v.get("start"))
                    .and_then(|v| v.get("line")),
            )
            .saturating_add(1);
            let last = number(range.and_then(|v| v.get("end")).and_then(|v| v.get("line")))
                .saturating_add(1);
            let name_line = symbol
                .get("selectionRange")
                .and_then(|v| v.get("start"))
                .and_then(|v| v.get("line"))
                .map_or(first, |v| number(Some(v)).saturating_add(1));
            let span = symbol
                .get("range")
                .and_then(lsp_range)
                .zip(symbol.get("selectionRange").and_then(lsp_range))
                .map(|(range, selection)| SymbolSpan { range, selection });
            out.push(Found {
                path: path.join("/"),
                kind: k,
                first,
                last,
                name_line,
                position: symbol
                    .get("selectionRange")
                    .and_then(|v| v.get("start"))
                    .cloned()
                    .unwrap_or(Value::Null),
                own_name: name.to_string(),
                language,
                encoding: encoding.to_string(),
                span,
            });
        }
        if let Some(children) = symbol.get("children").and_then(Value::as_array) {
            find_in_tree(
                children, path, pattern, substring, filter, out, language, encoding,
            );
        }
        for _ in components {
            path.pop();
        }
    }
}
#[cfg(test)]
fn format_found(path: &str, text: &str, found: &[Found], max: usize, body: bool) -> String {
    render_found(path, text, found, max, body).0
}

struct ShownBody {
    rows: Vec<String>,
    exact: String,
    failed: Option<String>,
}

fn render_found(
    path: &str,
    text: &str,
    found: &[Found],
    max: usize,
    body: bool,
) -> (String, Vec<String>) {
    let render = |with_body: bool| {
        let mut lines = vec![format!(
            "{} {}",
            found.len(),
            if found.len() == 1 { "match" } else { "matches" }
        )];
        let mut bodies = Vec::new();
        let mut spans = Vec::new();
        for item in found.iter().take(max) {
            let label = if item.kind == "impl" && item.path.starts_with("impl ") {
                item.path.clone()
            } else {
                format!("{} {}", item.kind, item.path)
            };
            let (shown_first, shown_last, shown) = if with_body {
                body_of(text, item)
            } else {
                (item.first, item.last, None)
            };
            let range = if shown_first == shown_last {
                shown_first.to_string()
            } else {
                format!("{shown_first}-{shown_last}")
            };
            lines.push(format!("{path}:{} {label} {range}", item.name_line));
            if let Some(shown) = shown {
                if let Some(message) = shown.failed {
                    lines.push(format!("  (no body: {message})"));
                } else {
                    let from = lines.len();
                    lines.push("<<<".into());
                    lines.extend(shown.rows);
                    lines.push(">>>".into());
                    if !shown.exact.is_empty() {
                        spans.push((from, lines.len() - 1));
                        bodies.push(shown.exact);
                    }
                }
            }
        }
        if found.len() > max {
            lines.push(format!(
                "… {} more matches not shown; narrow with path or kind",
                found.len() - max
            ));
        }
        (lines, bodies, spans)
    };
    let (mut lines, mut bodies, mut spans) = render(body);
    if body && lines.join("\n").chars().count() > 20_000 {
        (lines, bodies, spans) = render(false);
        lines.push(
            "bodies left out: the result is over 20,000 characters; narrow the search".into(),
        );
        bodies.clear();
        spans.clear();
    }
    let total = lines.len();
    while lines.join("\n").chars().count() > 19_950 && lines.len() > 1 {
        lines.pop();
    }
    let kept = bodies
        .into_iter()
        .zip(spans)
        .filter(|(_, (_, to))| *to < lines.len())
        .map(|(body, _)| body)
        .collect();
    if lines.len() < total {
        lines.push(format!("… {} more lines not shown", total - lines.len()));
    }
    (lines.join("\n"), kept)
}

fn body_of(text: &str, item: &Found) -> (u64, u64, Option<ShownBody>) {
    if let Some(span) = &item.span {
        match crate::edit::symbol_text(
            text,
            item.language,
            &item.encoding,
            span.range,
            span.selection,
            &item.own_name,
        ) {
            Ok((first, last)) => {
                let rows = crate::edit::line_contents(text);
                let taken = rows
                    .get(first..=last)
                    .map(|slice| slice.to_vec())
                    .unwrap_or_default();
                let exact = crate::edit::line_span(text, first, last)
                    .unwrap_or("")
                    .to_string();
                (
                    first as u64 + 1,
                    last as u64 + 1,
                    Some(ShownBody {
                        rows: taken,
                        exact,
                        failed: None,
                    }),
                )
            }
            Err(message) => (
                item.first,
                item.last,
                Some(ShownBody {
                    rows: Vec::new(),
                    exact: String::new(),
                    failed: Some(message),
                }),
            ),
        }
    } else {
        let start = item.first.saturating_sub(1);
        let taken: Vec<String> = text
            .lines()
            .skip(start as usize)
            .take(item.last.saturating_sub(item.first).saturating_add(1) as usize)
            .map(str::to_owned)
            .collect();
        let exact = usize::try_from(start)
            .ok()
            .zip(usize::try_from(item.last.saturating_sub(1)).ok())
            .and_then(|(s, e)| crate::edit::line_span(text, s, e))
            .unwrap_or("")
            .to_string();
        (
            item.first,
            item.last,
            Some(ShownBody {
                rows: taken,
                exact,
                failed: None,
            }),
        )
    }
}
fn kind(n: u64) -> &'static str {
    match n {
        1 => "file",
        2..=4 => "module",
        5 => "class",
        6 | 9 => "method",
        7 | 8 | 22 => "field",
        10 => "enum",
        11 => "interface",
        12 => "function",
        13 => "variable",
        14 => "constant",
        15 => "string",
        16 => "number",
        17 => "boolean",
        18 => "array",
        19 => "impl",
        20 => "key",
        21 => "null",
        23 => "struct",
        24 => "event",
        25 => "operator",
        26 => "typeparameter",
        _ => "unknown",
    }
}
fn number(v: Option<&Value>) -> u64 {
    match v {
        Some(Value::Num(n)) if *n >= 0.0 && n.is_finite() => *n as u64,
        _ => 0,
    }
}

// Generic parameters do not distinguish an impl container in a name path.
fn impl_target(name: &str) -> Option<String> {
    let rest = name.strip_prefix("impl")?;
    if !rest.starts_with([' ', '<']) {
        return None;
    }
    let mut depth = 0usize;
    let mut plain = String::new();
    for c in rest.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => plain.push(c),
            _ => (),
        }
    }
    let plain = plain.trim();
    Some(
        plain
            .rsplit_once(" for ")
            .map_or(plain, |(_, t)| t)
            .trim()
            .to_owned(),
    )
}

/// The language as a person names its files.
fn files_word(language: Lang) -> &'static str {
    match language {
        Lang::Rust => "Rust",
        Lang::Go => "Go",
        Lang::TypeScript => "TypeScript/JavaScript",
        Lang::Vue => "Vue",
        Lang::Python => "Python",
        Lang::Cpp => "C/C++",
        Lang::Kotlin => "Kotlin",
        Lang::Swift => "Swift",
    }
}

/// The text a rename's edits replace. sourcekit-lsp selects a Swift function's
/// whole signature, `retry(_ value: Int, after: Double)`, and edits only its base name.
fn rename_target(selection: &str, language: Lang) -> &str {
    if language == Lang::Swift && selection.contains('(') {
        let end = selection
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(selection.len());
        &selection[..end]
    } else {
        selection
    }
}

fn matches_path(path: &[&str], pattern: &str, substring: bool) -> bool {
    let anchored = pattern.starts_with('/');
    let parts: Vec<_> = pattern.trim_start_matches('/').split('/').collect();
    if parts.iter().any(|p| p.is_empty())
        || parts.len() > path.len()
        || (anchored && parts.len() != path.len())
    {
        return false;
    }
    let start = path.len() - parts.len();
    parts.iter().enumerate().all(|(i, part)| {
        let Some(name) = path.get(start + i) else {
            return false;
        };
        if i + 1 == parts.len() {
            if substring {
                name.contains(part)
            } else {
                // sourcekit-lsp names a Swift function with its argument labels,
                // `canRetry(attempt:)`; a bare `canRetry` names it too.
                name == part
                    || (!part.contains('(')
                        && name.split_once('(').is_some_and(|(base, _)| base == *part))
            }
        } else {
            name == part || impl_target(name).as_deref() == Some(*part)
        }
    })
}
fn collect_symbols(symbols: &[Value], level: usize, depth: usize, out: &mut Vec<String>) {
    for symbol in symbols {
        let name = symbol.str_at("name").unwrap_or("");
        let k = kind(number(symbol.get("kind")));
        let range = symbol
            .get("range")
            .or_else(|| symbol.get("location").and_then(|v| v.get("range")));
        let first = number(
            range
                .and_then(|r| r.get("start"))
                .and_then(|s| s.get("line")),
        )
        .saturating_add(1);
        let last =
            number(range.and_then(|r| r.get("end")).and_then(|s| s.get("line"))).saturating_add(1);
        let name = if k == "impl" && name.starts_with("impl ") {
            name.to_string()
        } else {
            format!("{k} {name}")
        };
        let children = symbol
            .get("children")
            .and_then(Value::as_array)
            .unwrap_or(&[]);
        let cut = if level >= depth && !children.is_empty() {
            format!(" (+{} inside)", children.len())
        } else {
            String::new()
        };
        let range = if first == last {
            first.to_string()
        } else {
            format!("{first}-{last}")
        };
        out.push(format!(
            "{}{name} {range}{cut}",
            "  ".repeat(level.saturating_sub(1))
        ));
        if level < depth {
            collect_symbols(children, level + 1, depth, out);
        }
    }
}
pub fn format_symbols(
    path: &str,
    lines: usize,
    missing: bool,
    symbols: &Value,
    depth: usize,
    language: Lang,
) -> String {
    let note = if missing {
        format!(
            " \u{b7} no {} found",
            language.markers().first().unwrap_or(&"")
        )
    } else {
        String::new()
    };
    let mut all = vec![format!(
        "{path} \u{b7} {} \u{b7} {lines} lines{note}",
        language.name()
    )];
    collect_symbols(symbols.as_array().unwrap_or(&[]), 1, depth, &mut all);
    let total = all.len();
    let mut count = total;
    let mut size = 0;
    for (i, line) in all.iter().enumerate() {
        size += line.chars().count() + usize::from(i > 0);
        if size > 20_000 {
            count = i;
            break;
        }
    }
    if count < total {
        while count > 0 {
            let used: usize = all
                .iter()
                .take(count)
                .map(|s| s.chars().count())
                .sum::<usize>()
                + count.saturating_sub(1);
            let footer = format!(
                "… {} more lines not shown; call again with a smaller depth",
                total - count
            );
            if used + 1 + footer.chars().count() <= 20_000 {
                all.truncate(count);
                all.push(footer);
                return all.join("\n");
            }
            count -= 1;
        }
        return format!("… {total} more lines not shown; call again with a smaller depth");
    }
    all.join("\n")
}
pub fn probe(file: &str, project: Option<PathBuf>, home: PathBuf) -> Result<(), String> {
    let root = session_root(project)?;
    let file = checked_path(&root, file)?;
    if file.extension().and_then(|x| x.to_str()) != Some("rs") {
        return Err("tocapu symbols: only Rust files in this build".into());
    }
    let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let (server, _) = server_root(&file, &root, Lang::Rust);
    let client = Client::start(
        &server,
        &home,
        Lang::Rust,
        Instant::now() + Duration::from_secs(45),
        crate::lang::locate(Lang::Rust, &server, &root, &home)?,
        &AtomicBool::new(false),
    )
    .map_err(|e| e.to_string())?;
    println!(
        "initialize_seconds = {:.3}",
        lock(&client.initialized).as_secs_f64()
    );
    println!("position_encoding = {}", lock(&client.encoding));
    let opened = Instant::now();
    client.open(&file, &text).map_err(|e| e.to_string())?;
    let result = client
        .symbols(&file, Instant::now() + Duration::from_secs(45))
        .map_err(|e| e.to_string())?;
    println!(
        "document_symbol_seconds = {:.3}",
        opened.elapsed().as_secs_f64()
    );
    println!(
        "top_level_symbols = {}",
        result.as_array().map_or(0, |a| a.len())
    );
    let end = client.spawned + Duration::from_secs(120);
    let mut seen = false;
    while Instant::now() < end {
        if lock(&client.state).quiescent {
            seen = true;
            break;
        }
        if !client.alive() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    if seen {
        println!(
            "quiescent_seconds = {:.3}",
            client.spawned.elapsed().as_secs_f64()
        );
    } else {
        println!("quiescent_seconds = not seen");
    }
    println!(
        "server_requests = {}",
        lock(&client.state)
            .requests
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "exit_code = {}",
        client
            .stop()
            .map_or_else(|| "unavailable".into(), |n| n.to_string())
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn startup_message_and_kotlin_constructor() {
        use super::*;
        assert_eq!(
            starting_message(Lang::Kotlin, Duration::from_secs(12)),
            "kotlin-lsp is starting (12 s); call again"
        );
        let tree = crate::json::parse(r#"[{"name":"Foo","kind":5,"children":[{"name":"Foo","kind":9},{"name":"arg","kind":13}]}]"#).unwrap();
        let normalized = normalize_symbols(tree, Lang::Kotlin);
        let children = normalized.as_array().unwrap()[0]
            .get("children")
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].str_at("name"), Some("arg"));
    }
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn parse(s: &str) -> Value {
        crate::json::parse(s).unwrap()
    }

    #[test]
    fn tsserver_answer_shape() {
        let answer = parse(
            r#"{"body":[{"start":{"line":7,"offset":3},"text":"bad","code":2322,"category":"error"},{"start":{"line":1,"offset":1},"text":"hint","code":6133,"category":"suggestion"}]}"#,
        );
        let items = tsserver_items(&answer).unwrap();
        assert_eq!(new_errors(&[], &items, None).len(), 1);
        assert!(
            format_edit_diagnostics(Lang::TypeScript, Some(&[]), Some(&items), None)
                .contains("  7: bad")
        );
        assert!(tsserver_items(&parse(r#"{"body":null}"#)).is_none());
    }

    #[test]
    fn edit_diagnostics_multiset_and_format() {
        let error = |line: usize| {
            parse(&format!(
                r#"{{"severity":1,"code":"E1","message":"broken\nmore","range":{{"start":{{"line":{line}}}}}}}"#
            ))
        };
        let warning = parse(r#"{"severity":2,"message":"warning"}"#);
        let before = vec![error(1), warning.clone()];
        let after = vec![error(4), error(5), warning];
        assert_eq!(new_errors(&before, &after, None).len(), 1);
        let picked = new_errors(&before, &after, Some((4, 4)));
        assert_eq!(picked[0].get("range"), error(4).get("range"));
        let none = format_edit_diagnostics(Lang::Go, Some(&before), Some(&before), None);
        assert!(none.contains("no new errors") && none.contains("1 warnings"));
        let one = format_edit_diagnostics(Lang::Go, Some(&before), Some(&after), None);
        assert!(one.contains("1 new error") && one.contains("  6: broken"));
        let many = vec![error(0); 12];
        let output = format_edit_diagnostics(Lang::Rust, Some(&[]), Some(&many), None);
        assert!(output.contains("12 new errors") && output.contains("  … 2 more"));
        assert!(
            format_edit_diagnostics(Lang::Go, None, None, None).contains("diagnostics skipped")
        );
        assert!(
            format_edit_diagnostics(Lang::Go, Some(&[]), None, None)
                .contains("diagnostics not ready")
        );
        assert_eq!(
            format_edit_diagnostics(Lang::Go, Some(&[]), Some(&[]), None),
            format!("no new errors ({})", Lang::Go.display())
        );
    }

    #[test]
    fn directory_merge_and_limits() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = root.join("src");
        let a = dir.join("a.rs");
        let b = dir.join("b.rs");
        let other = root.join("else.rs");
        let outside = root.parent().unwrap().join("outside.rs");
        let locations: Vec<_> = [&b, &a, &other, &outside, &dir.join("x.txt")]
            .iter()
            .map(|p| {
                crate::lsp::obj(vec![(
                    "location",
                    crate::lsp::obj(vec![("uri", crate::lsp::s(&crate::lsp::uri(p)))]),
                )])
            })
            .collect();
        let workspace = Value::Arr(locations.clone());
        let tree =
            parse(r#"[{"name":"foo","kind":12,"range":{"start":{"line":0},"end":{"line":0}}}]"#);
        let mut trees = BTreeMap::new();
        trees.insert(
            a.clone(),
            Some((tree.clone(), "fn foo() {}".into(), "utf-16".into())),
        );
        trees.insert(
            b.clone(),
            Some((tree, "fn foo() {}".into(), "utf-16".into())),
        );
        let output = format_directory(root, &dir, &workspace, &trees, "foo", false, None, 1, true);
        assert!(output.starts_with("2 matches\nsrc/a.rs:1 function foo 1\n<<<"));
        assert!(output.contains("… 1 more matches not shown"));
        trees.insert(b, None);
        let output = format_directory(
            root,
            &dir,
            &Value::Arr(vec![locations[0].clone(); 128]),
            &trees,
            "foo",
            false,
            None,
            20,
            false,
        );
        assert!(output.contains("1 files could not be read from the server"));
        assert!(output.ends_with("the server's limit was reached; narrow with path"));
    }

    #[test]
    fn diagnostic_rendering() {
        use crate::lsp::Flycheck;
        assert_eq!(character_column("aé𝄞z", 7, "utf-8"), 4);
        assert_eq!(character_column("aé𝄞z", 4, "utf-16"), 4);
        assert_eq!(character_column("aé𝄞z", 999, "utf-8"), 5);
        let error = parse(
            r#"{"range":{"start":{"line":1,"character":0}},"severity":1,"message":"bad\nmore","code":"E0308"}"#,
        );
        let warning = parse(
            r#"{"range":{"start":{"line":0,"character":7}},"severity":2,"message":"warning","code":42}"#,
        );
        let hint =
            parse(r#"{"range":{"start":{"line":0,"character":0}},"severity":3,"message":"hint"}"#);
        let output = format_diagnostics(
            "a.rs",
            "aé𝄞z\nx",
            "utf-8",
            &[error.clone(), warning.clone(), hint],
            std::slice::from_ref(&error),
            false,
            &diagnostic_label(Lang::Rust, Flycheck::Finished),
        );
        assert_eq!(
            output,
            "a.rs: 1 error, 1 warning (rust-analyzer; cargo check finished)\n  W 1:4 warning [42]\n  E 2:1 bad [E0308]"
        );
        let output = format_diagnostics(
            "a.rs",
            "",
            "utf-16",
            &[warning, error],
            &[],
            true,
            &diagnostic_label(Lang::Rust, Flycheck::Running),
        );
        assert!(output.starts_with("a.rs: 1 error (rust-analyzer; cargo check still running)"));
        assert_eq!(
            format_diagnostics(
                "a.rs",
                "",
                "utf-16",
                &[],
                &[],
                false,
                &diagnostic_label(Lang::Rust, Flycheck::NotRun),
            ),
            "a.rs: no errors or warnings (rust-analyzer; cargo check not run)"
        );
        assert!(
            format_diagnostics(
                "a.rs",
                "",
                "utf-16",
                &[],
                &[],
                true,
                &diagnostic_label(Lang::Rust, Flycheck::NotRun),
            )
            .contains("no errors (")
        );
        let many: Vec<_> = (0..201).map(|n| parse(&format!(r#"{{"range":{{"start":{{"line":{n},"character":0}}}},"severity":1,"message":"bad"}}"#))).collect();
        assert!(
            format_diagnostics(
                "a",
                "",
                "utf-8",
                &many,
                &[],
                false,
                &diagnostic_label(Lang::Rust, Flycheck::NotRun),
            )
            .ends_with("… 1 more not shown")
        );
    }

    #[test]
    fn diagnostic_source_decision() {
        assert_eq!(
            choose_diagnostics(PullAttempt::Full, true, 0, 0, true),
            DiagChoice::UsePull
        );
        assert_eq!(
            choose_diagnostics(PullAttempt::Full, false, 3, 9, false),
            DiagChoice::UsePull
        );
        assert_eq!(
            choose_diagnostics(PullAttempt::MethodNotFound, true, 1, 1, false),
            DiagChoice::WaitForPush
        );
        assert_eq!(
            choose_diagnostics(PullAttempt::MethodNotFound, true, 0, 0, true),
            DiagChoice::NotReady
        );
        assert_eq!(
            choose_diagnostics(PullAttempt::Failed, true, 1, 2, false),
            DiagChoice::UseStored
        );
        assert_eq!(
            choose_diagnostics(PullAttempt::Failed, true, 5, 4, false),
            DiagChoice::WaitForPush
        );
        assert_eq!(
            choose_diagnostics(PullAttempt::Timeout, true, 4, 4, true),
            DiagChoice::NotReady
        );
        assert_eq!(
            choose_diagnostics(PullAttempt::Timeout, true, 4, 4, false),
            DiagChoice::WaitForPush
        );
        assert_eq!(
            choose_diagnostics(PullAttempt::MethodNotFound, false, 0, 0, false),
            DiagChoice::UseStored
        );
        assert_eq!(
            choose_diagnostics(PullAttempt::Timeout, false, 2, 5, true),
            DiagChoice::UseStored
        );
        assert_eq!(
            choose_diagnostics(PullAttempt::Failed, false, 2, 2, true),
            DiagChoice::UseStored
        );
    }

    #[test]
    fn diagnostic_header_other_server() {
        let mut items = vec![parse(
            r#"{"range":{"start":{"line":0,"character":0}},"severity":1,"message":"e"}"#,
        )];
        for n in 1..=3 {
            items.push(parse(&format!(
                r#"{{"range":{{"start":{{"line":{n},"character":0}}}},"severity":2,"message":"w{n}"}}"#
            )));
        }
        let output = format_diagnostics(
            "pkg/core.py",
            "a\nb\nc\nd",
            "utf-16",
            &[],
            &items,
            false,
            "basedpyright",
        );
        assert!(output.starts_with("pkg/core.py: 1 error, 3 warnings (basedpyright)\n"));
        assert_eq!(
            format_diagnostics("pkg/core.py", "", "utf-16", &[], &[], false, "basedpyright",),
            "pkg/core.py: no errors or warnings (basedpyright)"
        );
    }

    #[test]
    fn diagnostic_numeric_code() {
        let item = parse(
            r#"{"range":{"start":{"line":0,"character":0}},"severity":1,"message":"type","code":2322}"#,
        );
        assert_eq!(
            format_diagnostics(
                "a.ts",
                "x",
                "utf-16",
                &[item],
                &[],
                false,
                "typescript-language-server",
            ),
            "a.ts: 1 error, 0 warnings (typescript-language-server)\n  E 1:1 type [2322]"
        );
    }

    #[test]
    fn swift_rename_targets_the_base_name() {
        assert_eq!(
            rename_target("retry(_ value: String?, nowEpoch: UInt64)", Lang::Swift),
            "retry"
        );
        assert_eq!(rename_target("reset()", Lang::Swift), "reset");
        assert_eq!(rename_target("count", Lang::Swift), "count");
        assert_eq!(rename_target("operator()", Lang::Cpp), "operator()");
    }

    #[test]
    fn name_path_patterns() {
        assert!(matches_path(
            &["outer", "impl<T> Trait for Foo<T>", "hi"],
            "Foo/hi",
            false
        ));
        assert!(matches_path(
            &["outer", "impl Foo", "hello"],
            "Foo/ell",
            true
        ));
        assert!(!matches_path(&["outer", "Foo", "hi"], "/Foo/hi", false));
        assert!(matches_path(&["Foo", "hi"], "/Foo/hi", false));
        assert!(!matches_path(&["impl Foo"], "Foo", false));
        assert!(matches_path(&["Foo"], "Foo", false));
        let swift = ["LoaderRules", "canRetry(attempt:)"];
        assert!(matches_path(&swift, "canRetry", false));
        assert!(matches_path(&swift, "LoaderRules/canRetry", false));
        assert!(matches_path(&swift, "canRetry(attempt:)", false));
        assert!(!matches_path(&swift, "canRetry(other:)", false));
        assert!(!matches_path(&swift, "can", false));
    }

    #[test]
    fn find_output_limits() {
        let tree = parse(
            r#"[{"name":"foo","kind":12,"range":{"start":{"line":0},"end":{"line":0}},"selectionRange":{"start":{"line":0}}}]"#,
        );
        let mut found = Vec::new();
        find_in_tree(
            tree.as_array().unwrap(),
            &mut Vec::new(),
            "foo",
            false,
            None,
            &mut found,
            Lang::Rust,
            "utf-16",
        );
        assert_eq!(
            format_found("a.rs", "fn foo() {}", &found, 20, true),
            "1 match\na.rs:1 function foo 1\n<<<\nfn foo() {}\n>>>"
        );
        let large = "x".repeat(20_001);
        assert!(format_found("a.rs", &large, &found, 20, true).contains("bodies left out:"));
    }

    #[test]
    fn find_symbol_body_uses_symbol_text() {
        let text = "/// doc\nfn foo() {}\n";
        let tree = parse(
            r#"[{"name":"foo","kind":12,"range":{"start":{"line":1,"character":0},"end":{"line":1,"character":11}},"selectionRange":{"start":{"line":1,"character":3},"end":{"line":1,"character":6}}}]"#,
        );
        let mut found = Vec::new();
        find_in_tree(
            tree.as_array().unwrap(),
            &mut Vec::new(),
            "foo",
            false,
            None,
            &mut found,
            Lang::Rust,
            "utf-8",
        );
        assert_eq!(
            format_found("a.rs", text, &found, 20, true),
            "1 match\na.rs:2 function foo 1-2\n<<<\n/// doc\nfn foo() {}\n>>>"
        );
        assert_eq!(
            format_found("a.rs", text, &found, 20, false),
            "1 match\na.rs:2 function foo 2"
        );
        let outside = parse(
            r#"[{"name":"foo","kind":12,"range":{"start":{"line":1,"character":0},"end":{"line":1,"character":11}},"selectionRange":{"start":{"line":0,"character":0},"end":{"line":0,"character":3}}}]"#,
        );
        found.clear();
        find_in_tree(
            outside.as_array().unwrap(),
            &mut Vec::new(),
            "foo",
            false,
            None,
            &mut found,
            Lang::Rust,
            "utf-8",
        );
        assert_eq!(
            format_found("a.rs", text, &found, 20, true),
            "1 match\na.rs:1 function foo 2\n  (no body: the language server and the file disagree about foo; nothing was changed)"
        );
    }

    #[test]
    fn symbol_nesting_depth_and_impl() {
        let symbols = parse(
            r#"[{"name":"outer","kind":2,"range":{"start":{"line":0},"end":{"line":10}},"children":[{"name":"impl Foo","kind":19,"range":{"start":{"line":2},"end":{"line":8}},"children":[{"name":"one","kind":12,"range":{"start":{"line":4},"end":{"line":4}}},{"name":"two","kind":12,"range":{"start":{"line":5},"end":{"line":5}}}]}]}]"#,
        );
        assert_eq!(
            format_symbols("a.rs", 11, false, &symbols, 3, Lang::Rust),
            "a.rs · rust · 11 lines\nmodule outer 1-11\n  impl Foo 3-9\n    function one 5\n    function two 6"
        );
        assert_eq!(
            format_symbols("a.rs", 11, false, &symbols, 2, Lang::Rust),
            "a.rs · rust · 11 lines\nmodule outer 1-11\n  impl Foo 3-9 (+2 inside)"
        );
    }

    #[test]
    fn flat_symbol_information() {
        let symbols = parse(
            r#"[{"name":"foo","kind":12,"location":{"uri":"file:///a.rs","range":{"start":{"line":1},"end":{"line":1}}}},{"name":"Bar","kind":23,"location":{"range":{"start":{"line":2},"end":{"line":4}}}}]"#,
        );
        assert_eq!(
            format_symbols("a.rs", 5, true, &symbols, 2, Lang::Rust),
            "a.rs · rust · 5 lines · no Cargo.toml found\nfunction foo 2\nstruct Bar 3-5"
        );
    }

    #[test]
    fn symbol_output_ceiling() {
        let symbol = parse(
            r#"{"name":"abcdefghijklmnopqrstuvwxyz","kind":12,"range":{"start":{"line":0},"end":{"line":0}}}"#,
        );
        let result = format_symbols(
            "a.rs",
            1,
            false,
            &Value::Arr(vec![symbol; 1000]),
            2,
            Lang::Rust,
        );
        assert!(result.chars().count() <= 20_000);
        let lines: Vec<_> = result.lines().collect();
        let omitted = 1001 - (lines.len() - 1);
        assert_eq!(
            lines.last().unwrap(),
            &format!("… {omitted} more lines not shown; call again with a smaller depth")
        );
        assert!(omitted > 0);
    }

    #[test]
    fn symbol_kind_table() {
        for (n, expected) in [
            (12, "function"),
            (6, "method"),
            (9, "method"),
            (5, "class"),
            (23, "struct"),
            (10, "enum"),
            (11, "interface"),
            (14, "constant"),
            (13, "variable"),
            (7, "field"),
            (8, "field"),
            (22, "field"),
            (2, "module"),
            (3, "module"),
            (4, "module"),
            (25, "operator"),
        ] {
            assert_eq!(kind(n), expected, "kind {n}");
        }
    }

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("target/test-tmp")
                .join(format!(
                    "{}-{}-{}",
                    std::process::id(),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
            std::fs::create_dir_all(&p).unwrap();
            Self(canonical(&p).unwrap())
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn language_roots_and_scan() {
        let t = Temp::new();
        let inner = t.0.join("inner");
        std::fs::create_dir_all(inner.join("src")).unwrap();
        let file = inner.join("src/a.go");
        std::fs::write(&file, "").unwrap();
        std::fs::write(inner.join("go.mod"), "").unwrap();
        assert_eq!(server_root(&file, &t.0, Lang::Go), (inner.clone(), false));
        std::fs::write(t.0.join("go.work"), "").unwrap();
        assert_eq!(server_root(&file, &t.0, Lang::Go), (t.0.clone(), false));
        for (language, marker) in [
            (Lang::TypeScript, "package.json"),
            (Lang::Python, "pyproject.toml"),
        ] {
            std::fs::write(inner.join(marker), "").unwrap();
            std::fs::write(t.0.join(marker), "").unwrap();
            assert_eq!(server_root(&file, &t.0, language), (t.0.clone(), false));
        }
        std::fs::create_dir_all(t.0.join("node_modules")).unwrap();
        std::fs::write(t.0.join("node_modules/a.py"), "").unwrap();
        assert!(scan_sources(&t.0, Lang::Python).is_empty());
        assert_eq!(scan_sources(&t.0, Lang::Go), vec![file]);
    }

    #[test]
    fn language_symbol_normalization() {
        let ts = parse(
            r#"[{"name":"z","range":{"start":{"line":4,"character":0}}},{"name":"a","range":{"start":{"line":1,"character":0}},"children":[{"name":"b","range":{"start":{"line":3}}},{"name":"a","range":{"start":{"line":2}}}]}]"#,
        );
        let ts = normalize_symbols(ts, Lang::TypeScript);
        assert_eq!(ts.as_array().unwrap()[0].str_at("name"), Some("a"));
        assert_eq!(
            ts.as_array().unwrap()[0]
                .get("children")
                .unwrap()
                .as_array()
                .unwrap()[0]
                .str_at("name"),
            Some("a")
        );
        let go = normalize_symbols(parse(r#"[{"name":"(*List[T]).Push","kind":6}]"#), Lang::Go);
        let mut found = Vec::new();
        for pattern in ["Push", "List/Push", "/List/Push"] {
            find_in_tree(
                go.as_array().unwrap(),
                &mut Vec::new(),
                pattern,
                false,
                None,
                &mut found,
                Lang::Go,
                "utf-16",
            );
        }
        assert_eq!(found.len(), 3);
        let py = normalize_symbols(
            parse(
                r#"[{"name":"f","kind":12,"children":[{"name":"x","kind":13},{"name":"inner","kind":12}]}]"#,
            ),
            Lang::Python,
        );
        assert_eq!(
            py.as_array().unwrap()[0]
                .get("children")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn server_root_workspace_and_crate() {
        let t = Temp::new();
        let krate = t.0.join("crate");
        std::fs::create_dir_all(krate.join("src")).unwrap();
        let file = krate.join("src/lib.rs");
        std::fs::write(krate.join("Cargo.toml"), "[package]\nname = 'x'\n").unwrap();
        assert_eq!(server_root(&file, &t.0, Lang::Rust), (krate.clone(), false));
        std::fs::write(t.0.join("Cargo.toml"), "[workspace]\n").unwrap();
        assert_eq!(server_root(&file, &t.0, Lang::Rust), (t.0.clone(), false));
    }

    #[test]
    fn server_root_missing_and_git_file_boundary() {
        let t = Temp::new();
        let worktree = t.0.join("worktree");
        std::fs::create_dir_all(worktree.join("src")).unwrap();
        let file = worktree.join("src/lib.rs");
        assert_eq!(server_root(&file, &t.0, Lang::Rust), (t.0.clone(), true));
        std::fs::write(t.0.join("Cargo.toml"), "[workspace]\n").unwrap();
        std::fs::write(worktree.join(".git"), "gitdir: elsewhere\n").unwrap();
        assert_eq!(server_root(&file, &t.0, Lang::Rust), (worktree, true));
    }

    #[test]
    fn edits_wait_only_for_edits_of_the_same_path() {
        let locks = WriteLocks::default();
        let soon = || Instant::now() + Duration::from_millis(50);
        let file = locks.acquire(Path::new("/p/a/one.rs"), soon()).unwrap();
        assert!(locks.acquire(Path::new("/p/a/two.rs"), soon()).is_ok());
        assert!(locks.acquire(Path::new("/p/b"), soon()).is_ok());
        for path in ["/p/a/one.rs", "/p/a", "/p"] {
            let error = locks.acquire(Path::new(path), soon()).err().unwrap();
            assert!(error.contains("nothing was changed; call again"), "{error}");
        }
        std::thread::scope(|s| {
            let project = s.spawn(|| {
                locks
                    .acquire(Path::new("/p"), Instant::now() + Duration::from_secs(10))
                    .is_ok()
            });
            std::thread::sleep(Duration::from_millis(20));
            drop(file);
            assert!(project.join().unwrap());
        });
        assert!(lock(&locks.queue).0.is_empty());
    }

    #[test]
    fn a_waiting_rename_goes_before_later_edits() {
        let locks = WriteLocks::default();
        let soon = || Instant::now() + Duration::from_millis(50);
        let first = locks.acquire(Path::new("/p/one.rs"), soon()).unwrap();
        std::thread::scope(|s| {
            let project = s.spawn(|| {
                locks
                    .acquire(Path::new("/p"), Instant::now() + Duration::from_secs(10))
                    .is_ok()
            });
            while lock(&locks.queue).0.len() < 2 {
                std::thread::sleep(Duration::from_millis(1));
            }
            // The file is free, but the rename came before.
            assert!(locks.acquire(Path::new("/p/two.rs"), soon()).is_err());
            assert!(locks.acquire(Path::new("/q/two.rs"), soon()).is_ok());
            drop(first);
            assert!(project.join().unwrap());
        });
        assert!(locks.acquire(Path::new("/p/two.rs"), soon()).is_ok());
        assert!(lock(&locks.queue).0.is_empty());
    }

    #[test]
    fn checked_path_inside_outside_and_directory() {
        let t = Temp::new();
        let root = t.0.join("root");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("inside.rs"), "").unwrap();
        let outside = t.0.join("outside.rs");
        std::fs::write(&outside, "").unwrap();
        assert_eq!(
            checked_path(&root, "inside.rs").unwrap(),
            canonical(&root.join("inside.rs")).unwrap()
        );
        for raw in ["../outside.rs", outside.to_str().unwrap(), "."] {
            assert!(
                checked_path(&root, raw)
                    .unwrap_err()
                    .contains("is outside the project root"),
                "{raw}"
            );
        }
    }

    #[test]
    fn seen_set_refuses_records_replacement_and_clears() {
        let path = Path::new("src/a.rs");
        let mut seen = SeenSet::default();
        let old = "fn a() {}";
        let err = require_seen(&mut seen, path, "a", "a.rs", 1, 1, old).unwrap_err();
        assert_eq!(
            err,
            "not replaced: this session has not read a as it is now. Its current text, a.rs 1-1:\n<<<\nfn a() {}\n>>>\nCall replace_symbol again to replace it."
        );
        assert!(seen.contains_symbol(path, old));
        assert!(require_seen(&mut seen, path, "a", "a.rs", 1, 1, old).is_ok());
        let new_text = "fn a() { 1 }";
        seen.note(path, new_text);
        assert!(seen.contains_symbol(path, new_text));
        assert!(require_seen(&mut seen, path, "a", "a.rs", 1, 1, new_text).is_ok());

        let mut full = SeenSet::default();
        for hash in 0..SEEN_LIMIT as u64 {
            full.add(hash);
        }
        assert_eq!(full.hashes.len(), SEEN_LIMIT);
        full.add(0);
        assert_eq!(full.hashes.len(), SEEN_LIMIT);
        full.add(SEEN_LIMIT as u64);
        assert_eq!(full.hashes.len(), 1);
        assert!(full.hashes.contains(&(SEEN_LIMIT as u64)));
        assert!(!full.hashes.contains(&0));
    }

    #[test]
    fn printed_body_is_remembered_only_when_whole() {
        let text = "/// doc\nfn foo() {}\n";
        let tree = parse(
            r#"[{"name":"foo","kind":12,"range":{"start":{"line":1,"character":0},"end":{"line":1,"character":11}},"selectionRange":{"start":{"line":1,"character":3},"end":{"line":1,"character":6}}}]"#,
        );
        let mut found = Vec::new();
        find_in_tree(
            tree.as_array().unwrap(),
            &mut Vec::new(),
            "foo",
            false,
            None,
            &mut found,
            Lang::Rust,
            "utf-8",
        );
        let (_, bodies) = render_found("a.rs", text, &found, 20, true);
        assert_eq!(bodies, vec!["/// doc\nfn foo() {}".to_string()]);
        let path = Path::new("a.rs");
        let mut seen = SeenSet::default();
        seen.note(path, &bodies[0]);
        assert!(require_seen(&mut seen, path, "foo", "a.rs", 1, 2, &bodies[0]).is_ok());

        let flat = parse(
            r#"[{"name":"foo","kind":12,"range":{"start":{"line":0},"end":{"line":0}},"selectionRange":{"start":{"line":0}}}]"#,
        );
        found.clear();
        find_in_tree(
            flat.as_array().unwrap(),
            &mut Vec::new(),
            "foo",
            false,
            None,
            &mut found,
            Lang::Rust,
            "utf-16",
        );
        let (_, bodies) = render_found("a.rs", &"x".repeat(20_001), &found, 20, true);
        assert!(bodies.is_empty());
        let (_, bodies) = render_found("a.rs", &"y".repeat(19_920), &found, 20, true);
        assert!(bodies.is_empty());
    }

    #[test]
    fn write_arguments() {
        let empty = parse(r#"{"name":"a","path":"a.rs","text":" \n\t"}"#);
        assert_eq!(
            parse_write(Some(&empty), false).unwrap_err(),
            "text must not be empty"
        );
        let missing = parse(r#"{"name":"a","path":"a.rs","text":"fn a() {}"}"#);
        assert_eq!(
            parse_write(Some(&missing), true).unwrap_err(),
            "where must be \"before\" or \"after\""
        );
        let ok = parse(r#"{"name":"a","path":"a.rs","text":"fn a() {}","where":"after","line":2}"#);
        let input = parse_write(Some(&ok), true).unwrap();
        assert_eq!(input.line, Some(2));
        assert_eq!(input.place, Some(crate::edit::Place::After));
    }
}

#[cfg(test)]
mod lifetime_tests {
    use super::*;
    #[test]
    fn recovery_decisions() {
        let now = Instant::now();
        assert_eq!(recovery(&[], now), Recovery::Start);
        assert_eq!(recovery(&[now], now), Recovery::Wait(1));
        assert_eq!(recovery(&[now, now], now), Recovery::Wait(5));
        assert_eq!(recovery(&[now, now, now], now), Recovery::Broken);
        assert_eq!(
            recovery(&[now, now, now], now + Duration::from_secs(600)),
            Recovery::Start
        );
        let later = now + Duration::from_secs(600);
        assert_eq!(recovery(&[now, now, now, later], later), Recovery::Broken);
        assert_eq!(
            recovery(
                &[
                    now,
                    now + Duration::from_secs(301),
                    now + Duration::from_secs(602)
                ],
                now + Duration::from_secs(602)
            ),
            Recovery::Wait(25)
        );
    }
}
