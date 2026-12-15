use crate::{
    json::{self, Value},
    proc,
};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

pub struct Client {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
    next: u64,
    stopped: bool,
    pub tool: crate::serena::Tool,
}

impl Client {
    pub fn spawn(
        repo: &Path,
        home: &Path,
        log: &Path,
        tool: crate::serena::Tool,
        daemon: bool,
    ) -> Result<Self, String> {
        let stderr =
            std::fs::File::create(log).map_err(|e| format!("log {}: {e}", log.display()))?;
        let mut command = match tool {
            crate::serena::Tool::Serena => {
                #[allow(deprecated)]
                let exe = std::env::var_os("TOCAPU_BENCH_SERENA").unwrap_or_else(|| {
                    std::env::home_dir()
                        .unwrap_or_default()
                        .join(if cfg!(windows) {
                            ".local/bin/serena.exe"
                        } else {
                            ".local/bin/serena"
                        })
                        .into()
                });
                let mut c = Command::new(exe);
                c.args([
                    "start-mcp-server",
                    "--context",
                    "claude-code",
                    "--project-from-cwd",
                    "--enable-web-dashboard",
                    "False",
                ])
                .env("SERENA_HOME", home);
                c
            }
            crate::serena::Tool::Tocapu => {
                let exe = std::env::current_dir()
                    .map_err(|e| e.to_string())?
                    .join("target/release")
                    .join(if cfg!(windows) {
                        "tocapu.exe"
                    } else {
                        "tocapu"
                    });
                let mut c = Command::new(exe);
                c.arg("mcp");
                if daemon {
                    c.arg("--home").arg(home);
                } else {
                    c.arg("--no-daemon");
                }
                c.env("TOCAPU_HOME", home).env_remove("SERENA_HOME");
                c
            }
        };
        let mut child = command
            .current_dir(repo)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(stderr)
            .spawn()
            .map_err(|e| format!("starting tool: {e}"))?;
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            return Err("missing stdout".into());
        };
        let input = child.stdin.take();
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                match line {
                    Ok(line) => {
                        if tx.send(line).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Self {
            child,
            input,
            lines,
            next: 1,
            stopped: false,
            tool,
        })
    }
    pub fn pid(&self) -> u32 {
        self.child.id()
    }
    fn send(&mut self, value: &Value) -> Result<(), String> {
        let input = self.input.as_mut().ok_or("stdin closed")?;
        writeln!(input, "{}", json::to_string(value))
            .and_then(|_| input.flush())
            .map_err(|e| format!("writing request: {e}"))
    }
    pub fn request(&mut self, method: &str, params: Value) -> Result<(Value, usize), String> {
        let id = self.next;
        self.next += 1;
        self.send(&obj(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Num(id as f64)),
            ("method", s(method)),
            ("params", params),
        ]))?;
        let deadline = Instant::now() + Duration::from_secs(300);
        loop {
            let line = self
                .lines
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|e| format!("request {method}: {e}"))?;
            let Ok(value) = json::parse(&line) else {
                continue;
            };
            if value.num_at("id") == Some(id) {
                if let Some(err) = value.get("error") {
                    return Err(json::to_string(err));
                }
                return Ok((value, line.len()));
            }
            if value.get("method").is_some() && value.get("id").is_some() {
                let response = obj(vec![
                    ("jsonrpc", s("2.0")),
                    ("id", value.get("id").cloned().unwrap_or(Value::Null)),
                    (
                        "error",
                        obj(vec![
                            ("code", Value::Num(-32601.0)),
                            ("message", s("Method not found")),
                        ]),
                    ),
                ]);
                self.send(&response)?;
            }
        }
    }
    pub fn initialize(&mut self) -> Result<(), String> {
        self.request(
            "initialize",
            obj(vec![
                ("protocolVersion", s("2025-06-18")),
                ("capabilities", obj(vec![])),
                (
                    "clientInfo",
                    obj(vec![("name", s("tocapu-bench")), ("version", s("0.0.0"))]),
                ),
            ]),
        )?;
        self.send(&obj(vec![
            ("jsonrpc", s("2.0")),
            ("method", s("notifications/initialized")),
        ]))
    }
    pub fn call(&mut self, name: &str, args: Value) -> Result<String, String> {
        let (v, _) = self.request(
            "tools/call",
            obj(vec![("name", s(name)), ("arguments", args)]),
        )?;
        let result = v.get("result").ok_or("missing result")?;
        let text = result
            .get("content")
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .and_then(|v| v.str_at("text"))
            .ok_or("missing result.content[0].text")?
            .to_owned();
        if result.get("isError") == Some(&Value::Bool(true)) {
            Err(text)
        } else {
            Ok(text)
        }
    }
    pub fn shutdown(&mut self) -> Vec<u32> {
        if self.stopped {
            return vec![];
        }
        self.stopped = true;
        let before = proc::snapshot()
            .map(|a| proc::tree(&a, self.pid()))
            .unwrap_or_else(|e| {
                eprintln!("shutdown snapshot: {e}");
                vec![]
            });
        self.input.take();
        let until = Instant::now() + Duration::from_secs(10);
        while Instant::now() < until {
            match self.child.try_wait() {
                Ok(Some(_)) => break,
                Err(_) => break,
                _ => std::thread::sleep(Duration::from_millis(100)),
            }
        }
        let after = proc::snapshot().unwrap_or_else(|e| {
            eprintln!("shutdown snapshot: {e}");
            vec![]
        });
        let alive: Vec<_> = before
            .iter()
            .filter(|p| after.iter().any(|a| a.pid == p.pid))
            .map(|p| p.pid)
            .collect();
        proc::kill(self.pid());
        for pid in &alive {
            proc::kill(*pid);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        alive
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        self.shutdown();
    }
}
pub fn s(x: &str) -> Value {
    Value::Str(x.to_owned())
}
pub fn obj(items: Vec<(&str, Value)>) -> Value {
    Value::Obj(items.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}
