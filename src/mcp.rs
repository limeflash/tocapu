use crate::{
    daemon,
    json::{self, Value},
};
use std::{
    io::{self, BufRead, Write},
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
};

const INSTRUCTIONS: &str = "Symbol-level reading and editing through language servers (Rust, TypeScript/JavaScript, Go, Python). Paths are relative to the project root. Read a symbol with find_symbol and body before replace_symbol. An error that says a server is still loading means: call again.";
struct Param {
    name: &'static str,
    kind: &'static str,
    required: bool,
    description: &'static str,
}
struct Tool {
    name: &'static str,
    description: &'static str,
    read: bool,
    params: &'static [Param],
}
macro_rules! p {
    ($n:literal,$t:literal,$r:literal,$d:literal) => {
        Param {
            name: $n,
            kind: $t,
            required: $r,
            description: $d,
        }
    };
}
const TOOLS: &[Tool] = &[
    Tool {
        name: "symbols",
        description: "Outline of one source file: its symbols as a tree, with kinds and line ranges. Cheaper than reading the file.",
        read: true,
        params: &[
            p!(
                "path",
                "string",
                true,
                "File, relative to the project root."
            ),
            p!("depth", "integer", false, "Levels of nesting (default 2)."),
        ],
    },
    Tool {
        name: "find_symbol",
        description: "Find symbols by name path: `parse`, `Parser/parse` (matches any symbol whose path ends so), or `/Parser/parse` (from the file's top level). With `body`, returns each match's source: exactly the text replace_symbol replaces.",
        read: true,
        params: &[
            p!("name", "string", true, "Name path."),
            p!(
                "path",
                "string",
                false,
                "File or directory to search. Default: the whole project, through the language server's index."
            ),
            p!(
                "kind",
                "string",
                false,
                "Only this kind: function, method, class, struct, enum, interface, constant, variable, field, module."
            ),
            p!(
                "substring",
                "boolean",
                false,
                "Match the last name as a substring."
            ),
            p!("body", "boolean", false, "Include source text."),
            p!("max", "integer", false, "Most matches (default 20)."),
        ],
    },
    Tool {
        name: "references",
        description: "Every reference to a symbol in the project, grouped by file: line, enclosing symbol, and the line's text.",
        read: true,
        params: &[
            p!("name", "string", true, "Name path of the symbol."),
            p!("path", "string", true, "File that declares it."),
            p!(
                "line",
                "integer",
                false,
                "A line inside it, if `name` is ambiguous."
            ),
            p!("max", "integer", false, "Most references (default 100)."),
        ],
    },
    Tool {
        name: "replace_symbol",
        description: "Replace a symbol's whole declaration (doc comment, signature, body) with `text`. A symbol this session has not read with find_symbol `body`, or that changed since, is returned instead of replaced. Returns the file's new diagnostics.",
        read: false,
        params: &[
            p!("name", "string", true, "Name path of the symbol."),
            p!("path", "string", true, "File that declares it."),
            p!("text", "string", true, "The complete new declaration."),
            p!(
                "line",
                "integer",
                false,
                "A line inside it, if `name` is ambiguous."
            ),
        ],
    },
    Tool {
        name: "insert",
        description: "Insert `text` as whole lines before or after a symbol's declaration. Returns the file's new diagnostics.",
        read: false,
        params: &[
            p!("name", "string", true, "Name path of the symbol."),
            p!("path", "string", true, "File that declares it."),
            p!("where", "string", true, ""),
            p!("text", "string", true, "Code to insert."),
            p!(
                "line",
                "integer",
                false,
                "A line inside it, if `name` is ambiguous."
            ),
        ],
    },
    Tool {
        name: "rename",
        description: "Rename a symbol everywhere in the project, through the language server. All or nothing: refused if a file it would change is outside the project or cannot be written. Returns the files changed and their new diagnostics.",
        read: false,
        params: &[
            p!("name", "string", true, "Name path of the symbol."),
            p!("path", "string", true, "File that declares it."),
            p!("new_name", "string", true, ""),
            p!(
                "line",
                "integer",
                false,
                "A line inside it, if `name` is ambiguous."
            ),
        ],
    },
    Tool {
        name: "diagnostics",
        description: "Errors and warnings the language server reports for a file as it is on disk now.",
        read: true,
        params: &[
            p!(
                "path",
                "string",
                true,
                "File, relative to the project root."
            ),
            p!("errors_only", "boolean", false, "Leave out warnings."),
        ],
    },
];
fn s(x: &str) -> Value {
    Value::Str(x.into())
}
fn obj(items: Vec<(&str, Value)>) -> Value {
    Value::Obj(items.into_iter().map(|(k, v)| (k.into(), v)).collect())
}
fn list() -> Value {
    obj(vec![(
        "tools",
        Value::Arr(
            TOOLS
                .iter()
                .map(|t| {
                    let properties = Value::Obj(
                        t.params
                            .iter()
                            .map(|p| {
                                let mut fields = vec![("type", s(p.kind))];
                                if p.name == "where" {
                                    fields
                                        .push(("enum", Value::Arr(vec![s("before"), s("after")])));
                                } else if !p.description.is_empty() {
                                    fields.push(("description", s(p.description)));
                                }
                                (p.name.into(), obj(fields))
                            })
                            .collect(),
                    );
                    obj(vec![
                        ("name", s(t.name)),
                        ("description", s(t.description)),
                        (
                            "inputSchema",
                            obj(vec![
                                ("type", s("object")),
                                ("properties", properties),
                                (
                                    "required",
                                    Value::Arr(
                                        t.params
                                            .iter()
                                            .filter(|p| p.required)
                                            .map(|p| s(p.name))
                                            .collect(),
                                    ),
                                ),
                            ]),
                        ),
                        (
                            "annotations",
                            obj(vec![("readOnlyHint", Value::Bool(t.read))]),
                        ),
                    ])
                })
                .collect(),
        ),
    )])
}
fn error(id: Value, code: i32, message: &str) -> String {
    json::to_string(&obj(vec![
        ("jsonrpc", s("2.0")),
        ("id", id),
        (
            "error",
            obj(vec![
                ("code", Value::Num(code as f64)),
                ("message", s(message)),
            ]),
        ),
    ]))
}
#[cfg(test)]
fn handle(line: &str) -> Option<String> {
    handle_with(line, None)
}
fn handle_with(line: &str, tools: Option<&crate::tools::Tools>) -> Option<String> {
    let v = match json::parse(line) {
        Ok(v) => v,
        Err(_) => return Some(error(Value::Null, -32700, "Parse error")),
    };
    let method = v.str_at("method").unwrap_or("");
    let id = v.get("id")?.clone();
    let params = v.get("params");
    let result = match method {
        "initialize" => obj(vec![
            (
                "protocolVersion",
                s(params
                    .and_then(|p| p.str_at("protocolVersion"))
                    .unwrap_or("2025-06-18")),
            ),
            ("capabilities", obj(vec![("tools", obj(vec![]))])),
            (
                "serverInfo",
                obj(vec![
                    ("name", s("tocapu")),
                    ("version", s(env!("CARGO_PKG_VERSION"))),
                ]),
            ),
            ("instructions", s(INSTRUCTIONS)),
        ]),
        "ping" => obj(vec![]),
        "tools/list" => list(),
        "tools/call" => {
            let name = params.and_then(|p| p.str_at("name")).unwrap_or("");
            let result = if name == "diagnostics" && tools.is_some() {
                tools
                    .map(|t| t.diagnostics(params.and_then(|p| p.get("arguments"))))
                    .unwrap_or_else(|| Err(String::new()))
            } else if name == "references" && tools.is_some() {
                tools
                    .map(|t| t.references(params.and_then(|p| p.get("arguments"))))
                    .unwrap_or_else(|| Err(String::new()))
            } else if name == "find_symbol" && tools.is_some() {
                tools
                    .map(|t| t.find_symbol(params.and_then(|p| p.get("arguments"))))
                    .unwrap_or_else(|| Err(String::new()))
            } else if name == "symbols" && tools.is_some() {
                tools
                    .map(|t| t.symbols(params.and_then(|p| p.get("arguments"))))
                    .unwrap_or_else(|| Err(String::new()))
            } else if name == "replace_symbol" && tools.is_some() {
                tools
                    .map(|t| t.replace_symbol(params.and_then(|p| p.get("arguments"))))
                    .unwrap_or_else(|| Err(String::new()))
            } else if name == "rename" && tools.is_some() {
                tools
                    .map(|t| t.rename(params.and_then(|p| p.get("arguments"))))
                    .unwrap_or_else(|| Err(String::new()))
            } else if name == "insert" && tools.is_some() {
                tools
                    .map(|t| t.insert(params.and_then(|p| p.get("arguments"))))
                    .unwrap_or_else(|| Err(String::new()))
            } else if TOOLS.iter().any(|t| t.name == name) {
                Err(format!(
                    "tocapu {name}: not implemented in this build (step 1 of the plan: the front only)."
                ))
            } else {
                Err(format!("unknown tool {name}"))
            };
            let is_error = result.is_err();
            let text = result.unwrap_or_else(|e| e);
            obj(vec![
                (
                    "content",
                    Value::Arr(vec![obj(vec![("type", s("text")), ("text", s(&text))])]),
                ),
                ("isError", Value::Bool(is_error)),
            ])
        }
        "notifications/initialized" | "notifications/cancelled" => return None,
        _ => return Some(error(id, -32601, "Method not found")),
    };
    Some(json::to_string(&obj(vec![
        ("jsonrpc", s("2.0")),
        ("id", id),
        ("result", result),
    ])))
}
fn log_request(home: &std::path::Path, line: &str) -> Option<String> {
    let v = match json::parse(line) {
        Ok(v) => v,
        Err(_) => {
            daemon::log(home, "front.log", "method=<malformed>");
            return None;
        }
    };
    let method = v.str_at("method").unwrap_or("");
    let mut info = format!("method={method}");
    if method == "initialize" {
        let p = v.get("params");
        let version = p
            .and_then(|x| x.get("protocolVersion"))
            .map(json::to_string)
            .unwrap_or_else(|| "null".into());
        let client = p
            .and_then(|x| x.get("clientInfo"))
            .map(json::to_string)
            .unwrap_or_else(|| "null".into());
        let caps = match p.and_then(|x| x.get("capabilities")) {
            Some(Value::Obj(fields)) => fields
                .iter()
                .map(|(k, _)| k.as_str())
                .collect::<Vec<_>>()
                .join(","),
            _ => String::new(),
        };
        info.push_str(&format!(
            " protocolVersion={version} clientInfo={client} capabilities={caps}"
        ));
    }
    if method == "tools/call" {
        info.push_str(&format!(
            " tool={}",
            v.get("params").and_then(|p| p.str_at("name")).unwrap_or("")
        ));
    }
    daemon::log(home, "front.log", &info);
    Some(method.into())
}
pub fn run(home: PathBuf, no_daemon: bool, project: Option<PathBuf>) -> Result<(), String> {
    let tools = no_daemon.then(|| Arc::new(crate::tools::Tools::new(project, home.clone())));
    let mut names: Vec<_> = std::env::vars_os()
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect();
    names.sort();
    #[allow(deprecated)]
    let home_dir = std::env::home_dir();
    let mut startup = format!(
        "front started pid={} args={:?} cwd={:?} home_dir={:?}\nenvironment names: {}",
        std::process::id(),
        std::env::args_os().collect::<Vec<_>>(),
        std::env::current_dir().ok(),
        home_dir,
        names.join(" ")
    );
    for key in [
        "CLAUDE_PROJECT_DIR",
        "PWD",
        "HOME",
        "USERPROFILE",
        "CODEX_HOME",
        "OPENCODE",
        "VIBE_HOME",
        "TERM_PROGRAM",
    ] {
        if let Some(v) = std::env::var_os(key) {
            startup.push_str(&format!("\n{key}={v:?}"));
        }
    }
    let path = std::env::var_os("PATH");
    startup.push_str(&format!(
        "\nPATH set={} entries={}",
        path.is_some(),
        path.as_ref()
            .map(|p| std::env::split_paths(p).count())
            .unwrap_or(0)
    ));
    daemon::log(&home, "front.log", &startup);
    let output = Arc::new(Mutex::new(io::stdout()));
    let mut threads = Vec::new();
    for line in io::stdin().lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => {
                let mut out = output.lock().unwrap_or_else(|e| e.into_inner());
                writeln!(out, "{}", error(Value::Null, -32700, "Parse error")).ok();
                out.flush().ok();
                continue;
            }
        };
        let method = log_request(&home, &line);
        if !no_daemon && method.as_deref() == Some("initialize") {
            let h = home.clone();
            thread::spawn(move || daemon::ensure(&h));
        }
        let write = |line: String,
                     output: Arc<Mutex<io::Stdout>>,
                     tools: Option<Arc<crate::tools::Tools>>| {
            if let Some(reply) = handle_with(&line, tools.as_deref()) {
                let mut out = output.lock().unwrap_or_else(|e| e.into_inner());
                let _ = writeln!(out, "{reply}");
                let _ = out.flush();
            }
        };
        if method.as_deref() == Some("tools/call") {
            let out = output.clone();
            let t = tools.clone();
            threads.push(thread::spawn(move || write(line, out, t)));
        } else {
            write(line, output.clone(), tools.clone());
        }
    }
    for t in threads {
        let _ = t.join();
    }
    if let Some(tools) = tools {
        tools.stop();
    }
    daemon::log(&home, "front.log", "stdin closed");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schema() {
        let v = list();
        let n = json::to_string(&v).len();
        assert!(n <= 4500, "tools/list length: {n}");
        println!("tools/list length: {n}");
        let tools = v.get("tools").unwrap().as_array().unwrap();
        assert_eq!(tools.len(), 7);
        for t in tools {
            let schema = t.get("inputSchema").unwrap();
            for required in schema.get("required").unwrap().as_array().unwrap() {
                assert!(
                    schema
                        .get("properties")
                        .unwrap()
                        .get(required.as_str().unwrap())
                        .is_some()
                );
            }
        }
        assert_eq!(
            INSTRUCTIONS,
            "Symbol-level reading and editing through language servers (Rust, TypeScript/JavaScript, Go, Python). Paths are relative to the project root. Read a symbol with find_symbol and body before replace_symbol. An error that says a server is still loading means: call again."
        );
    }
    #[test]
    fn conversation() {
        let lines = [
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"x"}}"#,
            r#"{"id":2,"method":"tools/list"}"#,
            r#"{"id":3,"method":"ping"}"#,
            r#"{"id":4,"method":"server/discover"}"#,
            "{",
            r#"{"id":5,"method":"tools/call","params":{"name":"symbols"}}"#,
        ];
        let answers: Vec<_> = lines
            .iter()
            .map(|s| json::parse(&handle(s).unwrap()).unwrap())
            .collect();
        assert_eq!(
            answers[0].get("result").unwrap().str_at("protocolVersion"),
            Some("x")
        );
        assert_eq!(
            answers[1]
                .get("result")
                .unwrap()
                .get("tools")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            7
        );
        assert_eq!(answers[2].get("result"), Some(&obj(vec![])));
        assert_eq!(
            answers[3].get("error").unwrap().get("code"),
            Some(&Value::Num(-32601.0))
        );
        assert_eq!(
            answers[4].get("error").unwrap().get("code"),
            Some(&Value::Num(-32700.0))
        );
        assert_eq!(
            answers[5].get("result").unwrap().get("isError"),
            Some(&Value::Bool(true))
        );
    }
    #[test]
    fn edits_without_tools_stay_unimplemented() {
        for name in ["replace_symbol", "insert", "rename"] {
            let line = format!(
                r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{name}"}}}}"#
            );
            let answer = handle(&line).unwrap();
            assert!(answer.contains("not implemented"), "{name}: {answer}");
            assert!(answer.contains("\"isError\":true"), "{name}");
        }
    }
}
