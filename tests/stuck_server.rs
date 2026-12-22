//! A language server that stops reading its input must not hold up edits in other projects.
//! The daemon is real; the language server is this same program (hence `harness = false`). It knows
//! its part by a file in the project it is started in: on Windows the daemon is started through WMI
//! and has nothing of this program's environment.
mod common;
use common::{Cleanup, Front, tocapu};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MARK: &str = "fake-language-server";
const INSERT: &str =
    r#"{"name":"total","path":"src/lib.rs","where":"before","text":"fn added() {}"}"#;

fn main() {
    if Path::new(MARK).is_file() {
        return fake_server();
    }
    let dir = std::env::temp_dir().join(format!("tocapu-stuck-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let home = dir.join("home");
    let cleanup = Cleanup(dir.clone(), home.clone());
    std::fs::create_dir_all(&home).unwrap();
    let server = std::env::current_exe().unwrap();
    std::fs::write(
        home.join("config"),
        format!("rust_analyzer = {}\n", server.display()),
    )
    .unwrap();
    // More than any pipe holds, so that the daemon's write to the stuck server cannot finish.
    let long = "// a line of a long file\n".repeat(40_000);
    let stuck = project(&dir, "stuck", &format!("{long}fn total() {{}}\n"));
    let silent = project(&dir, "silent", "fn total() {}\n");
    let works = project(&dir, "works", "fn total() {}\n");

    let mut first = Front::start(&stuck, &home);
    let mut second = Front::start(&works, &home);
    let mut third = Front::start(&silent, &home);
    third.call("insert", INSERT);
    first.call("insert", INSERT);
    // The first edit now holds its lock and waits for a server that reads nothing.
    let start = Instant::now();
    while !status(&home).contains("not reading its input") {
        assert!(
            start.elapsed() < Duration::from_secs(40),
            "the stuck server is not shown: {}",
            status(&home)
        );
        std::thread::sleep(Duration::from_millis(200));
    }
    second.call("insert", INSERT);
    let answer = second
        .lines
        .recv_timeout(Duration::from_secs(20))
        .expect("an edit in another project waited for the stuck server");
    assert!(answer.contains("inserted 1 lines"), "{answer}");
    let text = std::fs::read_to_string(works.join("src/lib.rs")).unwrap();
    assert_eq!(text, "fn added() {}\nfn total() {}\n");
    let answer = first
        .lines
        .recv_timeout(Duration::from_secs(60))
        .expect("the edit on the stuck server never ended");
    assert!(answer.contains("\"isError\":true"), "{answer}");

    let answer = third.answer();
    assert!(answer.contains("\"isError\":true"), "{answer}");
    // The silent server has a minute to start, of which some 15 s are left; `stop` does not wait for it.
    let start = Instant::now();
    let out = tocapu(&["stop", "--home", &home.display().to_string()]);
    assert!(out.contains("daemon stopped"), "{out}");
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
    // The servers are gone when `stop` returns: each held the lock of its project.
    for project in [&stuck, &silent, &works] {
        let mark = std::fs::File::open(project.join(MARK)).unwrap();
        assert!(mark.try_lock().is_ok(), "{} still runs", project.display());
    }
    drop((first, second, third, cleanup));
    println!("test a_stuck_server_holds_up_no_other_project ... ok");
}

fn project(dir: &Path, name: &str, text: &str) -> PathBuf {
    let root = dir.join(name);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"acme\"\n").unwrap();
    std::fs::write(root.join("src/lib.rs"), text).unwrap();
    std::fs::write(root.join(MARK), "").unwrap();
    root
}
fn status(home: &Path) -> String {
    tocapu(&["status", "--home", &home.display().to_string()])
}

/// Knows `initialize` and one function, `total`, on the last line of `src/lib.rs`. In the project
/// `stuck` it reads nothing after `initialize`; in `silent` it does not answer that.
fn fake_server() {
    let mark = std::fs::File::open(MARK).unwrap();
    mark.lock().unwrap();
    let mut input = BufReader::new(std::io::stdin());
    let root = std::env::current_dir().unwrap();
    while let Some(message) = read_message(&mut input) {
        let Some(id) = message.split("\"id\":").nth(1).map(|rest| {
            rest.chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
        }) else {
            continue;
        };
        if message.contains("\"method\":\"initialize\"") {
            if root.ends_with("silent") {
                std::thread::sleep(Duration::from_secs(300));
                return;
            }
            answer(&id, r#""result":{"capabilities":{}}"#);
            write_message(
                r#"{"jsonrpc":"2.0","method":"experimental/serverStatus","params":{"quiescent":true,"health":"ok"}}"#,
            );
            if root.ends_with("stuck") {
                std::thread::sleep(Duration::from_secs(300));
                return;
            }
        } else if message.contains("\"method\":\"textDocument/documentSymbol\"") {
            let text = std::fs::read_to_string(root.join("src/lib.rs")).unwrap();
            let line = text.lines().count() - 1;
            let range = |from: u32, to: u32| {
                format!(
                    r#"{{"start":{{"line":{line},"character":{from}}},"end":{{"line":{line},"character":{to}}}}}"#
                )
            };
            answer(
                &id,
                &format!(
                    r#""result":[{{"name":"total","kind":12,"range":{},"selectionRange":{},"children":[]}}]"#,
                    range(0, 13),
                    range(3, 8)
                ),
            );
        } else if message.contains("\"method\":\"shutdown\"") {
            answer(&id, r#""result":null"#);
        } else {
            answer(&id, r#""error":{"code":-32601,"message":"no such method"}"#);
        }
    }
}
fn answer(id: &str, body: &str) {
    write_message(&format!(r#"{{"jsonrpc":"2.0","id":{id},{body}}}"#));
}
fn write_message(body: &str) {
    let mut out = std::io::stdout().lock();
    write!(out, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
    out.flush().unwrap();
}
fn read_message(input: &mut impl BufRead) -> Option<String> {
    let mut length = 0;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line).ok()? == 0 {
            return None;
        }
        if line.trim().is_empty() {
            break;
        }
        if let Some(value) = line.strip_prefix("Content-Length:") {
            length = value.trim().parse().ok()?;
        }
    }
    let mut body = vec![0; length];
    input.read_exact(&mut body).ok()?;
    String::from_utf8(body).ok()
}
