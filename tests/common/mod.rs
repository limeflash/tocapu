//! An agent's side of tocapu, for the tests that run the real program.
#![allow(dead_code)]
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

pub fn tocapu(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_tocapu"))
        .args(args)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}
/// The daemon outlives the program that started it: it is stopped here, also when the test fails.
pub struct Cleanup(pub PathBuf, pub PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        tocapu(&["stop", "--home", &self.1.display().to_string()]);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub struct Front {
    child: Child,
    input: ChildStdin,
    pub lines: mpsc::Receiver<String>,
}
impl Front {
    pub fn start(project: &Path, home: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_tocapu"))
            .args(["mcp", "--home"])
            .arg(home)
            .arg("--project")
            .arg(project)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let mut front = Self {
            child,
            input,
            lines,
        };
        front.send(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","clientInfo":{"name":"test"},"capabilities":{}}}"#);
        front.lines.recv_timeout(Duration::from_secs(20)).unwrap();
        front
    }
    pub fn send(&mut self, line: &str) {
        writeln!(self.input, "{line}").unwrap();
    }
    pub fn call(&mut self, tool: &str, arguments: &str) {
        self.send(&format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"{tool}","arguments":{arguments}}}}}"#
        ));
    }
    pub fn answer(&self) -> String {
        self.lines.recv_timeout(Duration::from_secs(100)).unwrap()
    }
}
impl Drop for Front {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
