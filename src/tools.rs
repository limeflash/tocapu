use crate::{
    json::Value,
    lsp::{Client, Error},
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
fn canonical(path: &Path) -> std::io::Result<PathBuf> {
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
    if !contains(root, &file) || !file.is_file() {
        return Err(format!(
            "{raw} is outside the project root {}; nothing was read",
            root.display()
        ));
    }
    Ok(file)
}
pub fn server_root(file: &Path, session: &Path) -> (PathBuf, bool) {
    let mut dir = file.parent().unwrap_or(session);
    let mut nearest = None;
    let mut workspace = None;
    let git_above = dir
        .ancestors()
        .take_while(|p| p.starts_with(session))
        .find(|p| p.join(".git").exists())
        .map(Path::to_path_buf);
    let stop = git_above.as_deref().unwrap_or(session);
    loop {
        let cargo = dir.join("Cargo.toml");
        if cargo.is_file() {
            if nearest.is_none() {
                nearest = Some(dir.to_path_buf());
            }
            if std::fs::read_to_string(&cargo)
                .is_ok_and(|s| s.lines().any(|l| l.trim().starts_with("[workspace")))
            {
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

pub struct Tools {
    root: Result<PathBuf, String>,
    home: PathBuf,
    servers: Mutex<HashMap<PathBuf, Arc<Client>>>,
}
impl Tools {
    pub fn new(project: Option<PathBuf>, home: PathBuf) -> Self {
        Self {
            root: session_root(project),
            home,
            servers: Mutex::new(HashMap::new()),
        }
    }
    fn client(&self, root: &Path, deadline: Instant) -> Result<Arc<Client>, Error> {
        let mut map = lock(&self.servers);
        if let Some(c) = map.get(root)
            && c.alive()
        {
            return Ok(c.clone());
        }
        map.remove(root);
        let c = Client::start(root, &self.home, deadline)?;
        map.insert(root.to_path_buf(), c.clone());
        Ok(c)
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
        if file.extension().and_then(|x| x.to_str()) != Some("rs") {
            return Err("tocapu symbols: only Rust files in this build".into());
        }
        let bytes = std::fs::read(&file).map_err(|e| e.to_string())?;
        let text = String::from_utf8(bytes).map_err(|_| format!("{raw} is not UTF-8"))?;
        let (server, missing) = server_root(&file, root);
        let client = self.client(&server, deadline).map_err(|e| match e {
            Error::Timeout => format!(
                "rust-analyzer is still starting (starting, {} s so far); call again",
                started.elapsed().as_secs()
            ),
            _ => e.to_string(),
        })?;
        client.open(&file, &text).map_err(|e| e.to_string())?;
        let result = client.symbols(&file, deadline).map_err(|e| match e {
            Error::Timeout => format!(
                "rust-analyzer is still starting ({}, {} s so far); call again",
                client.status_text(),
                started.elapsed().as_secs()
            ),
            _ => e.to_string(),
        })?;
        Ok(format_symbols(
            &relative(root, &file),
            text.lines().count(),
            missing,
            &result,
            depth,
        ))
    }
    pub fn stop(&self) {
        for client in lock(&self.servers).values() {
            client.stop();
        }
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
) -> String {
    let mut all = vec![format!(
        "{path} · rust · {lines} lines{}",
        if missing {
            " · no Cargo.toml found"
        } else {
            ""
        }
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
    let (server, _) = server_root(&file, &root);
    let client = Client::start(&server, &home, Instant::now() + Duration::from_secs(45))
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
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn parse(s: &str) -> Value {
        crate::json::parse(s).unwrap()
    }

    #[test]
    fn symbol_nesting_depth_and_impl() {
        let symbols = parse(
            r#"[{"name":"outer","kind":2,"range":{"start":{"line":0},"end":{"line":10}},"children":[{"name":"impl Foo","kind":19,"range":{"start":{"line":2},"end":{"line":8}},"children":[{"name":"one","kind":12,"range":{"start":{"line":4},"end":{"line":4}}},{"name":"two","kind":12,"range":{"start":{"line":5},"end":{"line":5}}}]}]}]"#,
        );
        assert_eq!(
            format_symbols("a.rs", 11, false, &symbols, 3),
            "a.rs · rust · 11 lines\nmodule outer 1-11\n  impl Foo 3-9\n    function one 5\n    function two 6"
        );
        assert_eq!(
            format_symbols("a.rs", 11, false, &symbols, 2),
            "a.rs · rust · 11 lines\nmodule outer 1-11\n  impl Foo 3-9 (+2 inside)"
        );
    }

    #[test]
    fn flat_symbol_information() {
        let symbols = parse(
            r#"[{"name":"foo","kind":12,"location":{"uri":"file:///a.rs","range":{"start":{"line":1},"end":{"line":1}}}},{"name":"Bar","kind":23,"location":{"range":{"start":{"line":2},"end":{"line":4}}}}]"#,
        );
        assert_eq!(
            format_symbols("a.rs", 5, true, &symbols, 2),
            "a.rs · rust · 5 lines · no Cargo.toml found\nfunction foo 2\nstruct Bar 3-5"
        );
    }

    #[test]
    fn symbol_output_ceiling() {
        let symbol = parse(
            r#"{"name":"abcdefghijklmnopqrstuvwxyz","kind":12,"range":{"start":{"line":0},"end":{"line":0}}}"#,
        );
        let result = format_symbols("a.rs", 1, false, &Value::Arr(vec![symbol; 1000]), 2);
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
    fn server_root_workspace_and_crate() {
        let t = Temp::new();
        let krate = t.0.join("crate");
        std::fs::create_dir_all(krate.join("src")).unwrap();
        let file = krate.join("src/lib.rs");
        std::fs::write(krate.join("Cargo.toml"), "[package]\nname = 'x'\n").unwrap();
        assert_eq!(server_root(&file, &t.0), (krate.clone(), false));
        std::fs::write(t.0.join("Cargo.toml"), "[workspace]\n").unwrap();
        assert_eq!(server_root(&file, &t.0), (t.0.clone(), false));
    }

    #[test]
    fn server_root_missing_and_git_file_boundary() {
        let t = Temp::new();
        let worktree = t.0.join("worktree");
        std::fs::create_dir_all(worktree.join("src")).unwrap();
        let file = worktree.join("src/lib.rs");
        assert_eq!(server_root(&file, &t.0), (t.0.clone(), true));
        std::fs::write(t.0.join("Cargo.toml"), "[workspace]\n").unwrap();
        std::fs::write(worktree.join(".git"), "gitdir: elsewhere\n").unwrap();
        assert_eq!(server_root(&file, &t.0), (worktree, true));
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
}
