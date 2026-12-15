use crate::{
    json::{self, Value},
    mcp::{self, Client},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
pub enum Tool {
    Serena,
    Tocapu,
}
#[derive(Clone, Debug)]
pub struct Symbol {
    pub path: String,
    pub name: String,
    pub kind: String,
}
pub fn call(
    client: &mut Client,
    tool: Tool,
    operation: &str,
    file: &str,
    name: &str,
    body: &str,
    depth: usize,
) -> Result<String, String> {
    call_line(client, tool, operation, file, name, body, depth, None)
}

#[allow(clippy::too_many_arguments)]
pub fn call_line(
    client: &mut Client,
    tool: Tool,
    operation: &str,
    file: &str,
    name: &str,
    body: &str,
    depth: usize,
    line: Option<usize>,
) -> Result<String, String> {
    let (method, mut args) = match tool {
        Tool::Tocapu => match operation {
            "symbols" => (
                "symbols",
                // Serena counts levels below the top (0 = top level only); tocapu counts levels (1).
                vec![
                    ("path", mcp::s(file)),
                    ("depth", Value::Num((depth + 1) as f64)),
                ],
            ),
            "find_c5" => (
                "find_symbol",
                vec![("name", mcp::s(name)), ("path", mcp::s(file))],
            ),
            "references_c5" => (
                "references",
                vec![
                    ("name", mcp::s(name)),
                    ("path", mcp::s(file)),
                    ("max", Value::Num(100000.0)),
                ],
            ),
            "find" => (
                "find_symbol",
                vec![
                    ("name", mcp::s(name)),
                    ("path", mcp::s(file)),
                    ("body", Value::Bool(true)),
                ],
            ),
            "references" => (
                "references",
                vec![("name", mcp::s(name)), ("path", mcp::s(file))],
            ),
            "replace" => (
                "replace_symbol",
                vec![
                    ("name", mcp::s(name)),
                    ("path", mcp::s(file)),
                    ("text", mcp::s(body)),
                ],
            ),
            "insert" | "insert_before" | "insert_after" => (
                "insert",
                vec![
                    ("name", mcp::s(name)),
                    ("path", mcp::s(file)),
                    (
                        "where",
                        mcp::s(if operation == "insert_before" {
                            "before"
                        } else {
                            "after"
                        }),
                    ),
                    ("text", mcp::s(body)),
                ],
            ),
            "rename" => (
                "rename",
                vec![
                    ("name", mcp::s(name)),
                    ("path", mcp::s(file)),
                    ("new_name", mcp::s(body)),
                ],
            ),
            "diagnostics" => ("diagnostics", vec![("path", mcp::s(file))]),
            _ => return Err(format!("unknown operation {operation}")),
        },
        Tool::Serena => match operation {
            "find_c5" => (
                "find_symbol",
                vec![
                    ("relative_path", mcp::s(file)),
                    ("name_path_pattern", mcp::s(name)),
                    ("include_body", Value::Bool(true)),
                ],
            ),
            "references_c5" => (
                "find_referencing_symbols",
                vec![("relative_path", mcp::s(file)), ("name_path", mcp::s(name))],
            ),
            "symbols" => (
                "get_symbols_overview",
                vec![
                    ("relative_path", mcp::s(file)),
                    ("depth", Value::Num(depth as f64)),
                ],
            ),
            "find" => (
                "find_symbol",
                vec![
                    ("relative_path", mcp::s(file)),
                    ("name_path_pattern", mcp::s(name)),
                    ("include_body", Value::Bool(true)),
                ],
            ),
            "references" => (
                "find_referencing_symbols",
                vec![("relative_path", mcp::s(file)), ("name_path", mcp::s(name))],
            ),
            "replace" => (
                "replace_symbol_body",
                vec![
                    ("relative_path", mcp::s(file)),
                    ("name_path", mcp::s(name)),
                    ("body", mcp::s(body)),
                ],
            ),
            "insert" | "insert_before" | "insert_after" => (
                if operation == "insert_before" {
                    "insert_before_symbol"
                } else {
                    "insert_after_symbol"
                },
                vec![
                    ("relative_path", mcp::s(file)),
                    ("name_path", mcp::s(name)),
                    ("body", mcp::s(body)),
                ],
            ),
            "rename" => (
                "rename_symbol",
                vec![
                    ("relative_path", mcp::s(file)),
                    ("name_path", mcp::s(name)),
                    ("new_name", mcp::s(body)),
                ],
            ),
            "diagnostics" => (
                "get_diagnostics_for_file",
                vec![("relative_path", mcp::s(file))],
            ),
            _ => return Err(format!("unknown operation {operation}")),
        },
    };
    if let (Tool::Tocapu, Some(line)) = (tool, line) {
        args.push(("line", Value::Num(line as f64)));
    }
    client.call(method, mcp::obj(args))
}

pub fn overview(text: &str) -> Result<Vec<Symbol>, String> {
    let value = json::parse(text).map_err(|e| e.to_string())?;
    fn visit(value: &Value, parent: &str, out: &mut Vec<Symbol>) -> Result<(), String> {
        let Value::Obj(groups) = value else {
            return Err("overview group is not an object".into());
        };
        let mut items = Vec::new();
        for (kind, list) in groups {
            let Value::Arr(list) = list else {
                return Err("overview kind is not an array".into());
            };
            for item in list {
                match item {
                    Value::Str(name) => items.push((kind, name, None)),
                    Value::Obj(one) if one.len() == 1 => {
                        items.push((kind, &one[0].0, Some(&one[0].1)))
                    }
                    _ => return Err("invalid overview item".into()),
                }
            }
        }
        let mut counts = BTreeMap::new();
        for (_, name, _) in &items {
            *counts.entry(name.as_str()).or_insert(0usize) += 1;
        }
        let mut seen = BTreeMap::new();
        for (kind, name, child) in items {
            let index = seen.entry(name.as_str()).or_insert(0usize);
            let part = if counts[name.as_str()] > 1 {
                format!("{name}[{index}]")
            } else {
                name.clone()
            };
            *index += 1;
            let path = if parent.is_empty() {
                part
            } else {
                format!("{parent}/{part}")
            };
            out.push(Symbol {
                path: path.clone(),
                name: name.clone(),
                kind: kind.clone(),
            });
            if let Some(child) = child {
                visit(child, &path, out)?;
            }
        }
        Ok(())
    }
    let mut result = Vec::new();
    visit(&value, "", &mut result)?;
    Ok(result)
}

pub fn matches(text: &str) -> Result<Vec<Value>, String> {
    let value = json::parse(text).map_err(|e| e.to_string())?;
    value
        .as_array()
        .map(|a| a.to_vec())
        .ok_or_else(|| "find answer is not an array".into())
}

pub fn references(text: &str) -> Result<BTreeSet<(String, usize)>, String> {
    let value = json::parse(text).map_err(|e| e.to_string())?;
    let Value::Obj(files) = value else {
        return Err("references answer is not an object".into());
    };
    fn visit(v: &Value, file: &str, out: &mut BTreeSet<(String, usize)>) {
        match v {
            Value::Obj(fields) => {
                for (k, v) in fields {
                    if k == "content_around_reference" {
                        if let Some(s) = v.as_str() {
                            for line in s.lines() {
                                let line = line.trim_start();
                                if let Some(rest) = line.strip_prefix('>') {
                                    let rest = rest.trim_start();
                                    if let Some((n, _)) = rest.split_once(':')
                                        && let Ok(n) = n.trim().parse::<usize>()
                                    {
                                        // Serena prints 0-based line numbers here.
                                        out.insert((file.to_owned(), n + 1));
                                    }
                                }
                            }
                        }
                    } else {
                        visit(v, file, out);
                    }
                }
            }
            Value::Arr(a) => {
                for v in a {
                    visit(v, file, out);
                }
            }
            _ => (),
        }
    }
    let mut out = BTreeSet::new();
    for (file, v) in files {
        visit(&v, &file.replace('\\', "/"), &mut out);
    }
    Ok(out)
}

// Tocapu outlines are indented by two spaces per ancestor.
pub fn tocapu_overview(text: &str) -> Result<Vec<Symbol>, String> {
    let mut out = Vec::new();
    let mut parents: Vec<String> = Vec::new();
    for line in text.lines().skip(1) {
        if line.starts_with('…') {
            break; // the outline was cut at the ceiling
        }
        let indent = line.len() - line.trim_start_matches(' ').len();
        if indent % 2 != 0 || indent / 2 > parents.len() {
            return Err("invalid outline indentation".into());
        }
        let line = line.trim();
        let line = line.split_once(" (+").map_or(line, |(head, _)| head);
        let (head, numbers) = line.rsplit_once(' ').ok_or("invalid outline line")?;
        if !numbers
            .split('-')
            .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err("invalid outline range".into());
        }
        let (kind, name) = head.split_once(' ').ok_or("invalid outline symbol")?;
        let name = if kind == "impl" {
            format!("impl {name}")
        } else {
            name.to_owned()
        };
        parents.truncate(indent / 2);
        let path = parents
            .iter()
            .chain(std::iter::once(&name))
            .cloned()
            .collect::<Vec<_>>()
            .join("/");
        let kind = match kind {
            "function" => "Function",
            "method" => "Method",
            "struct" => "Struct",
            "enum" => "Enum",
            "class" => "Class",
            "interface" => "Interface",
            "constant" => "Constant",
            "variable" => "Variable",
            _ => kind,
        }
        .to_owned();
        out.push(Symbol {
            path,
            name: name.clone(),
            kind,
        });
        parents.push(name);
    }
    Ok(out)
}
pub fn tocapu_find(text: &str) -> Result<usize, String> {
    let mut lines = text.lines();
    let header = lines.next().ok_or("missing find header")?;
    if header != "1 match" {
        return Err(format!("ambiguous/not found: {header}"));
    }
    let line = lines.next().ok_or("missing match")?;
    let (_, rest) = line.rsplit_once(':').ok_or("invalid match")?;
    rest.split_whitespace()
        .next()
        .ok_or("missing name line")?
        .parse()
        .map_err(|_| "invalid name line".into())
}
pub fn tocapu_references(text: &str) -> Result<BTreeSet<(String, usize)>, String> {
    let mut lines = text.lines();
    let header = lines.next().ok_or("missing references header")?;
    if !header.contains(" references to ") && !header.contains(" reference to ") {
        return Err("invalid references header".into());
    }
    let mut file: Option<String> = None;
    let mut out = BTreeSet::new();
    for line in lines {
        if line.starts_with('(') || line.starts_with('?') || line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("  ") {
            if let Some(number) = rest
                .split_whitespace()
                .next()
                .and_then(|s| s.parse::<usize>().ok())
            {
                out.insert((file.clone().ok_or("reference without file")?, number));
            }
        } else if !line.starts_with(' ') {
            file = Some(line.replace('\\', "/"));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tocapu_outline_nested_impl() {
        let v = tocapu_overview("src/x.rs ? rust ? 20 lines\nimpl fmt::Display for Error 1-20 (+1 inside)\n  method format_error 3-8\n    variable nested_name 4\n").unwrap();
        assert_eq!(v[0].name, "impl fmt::Display for Error");
        assert_eq!(
            v[2].path,
            "impl fmt::Display for Error/format_error/nested_name"
        );
        assert_eq!(v[1].kind, "Method");
    }
    #[test]
    fn tocapu_find_name_line() {
        assert_eq!(
            tocapu_find("1 match\nsrc/time.rs:82 function system_offset 81-104").unwrap(),
            82
        );
        assert!(tocapu_find("0 matches").is_err());
    }
    #[test]
    fn tocapu_reference_text() {
        let text = "2 references to x in 1 files\nsrc/a.rs\n  88  serve  x\n  132  f  x\n(2 more in files outside the project: C:/x/lib.rs)\n? 3 more references in 2 files not shown; raise max";
        assert_eq!(
            tocapu_references(text).unwrap(),
            BTreeSet::from([("src/a.rs".into(), 88), ("src/a.rs".into(), 132)])
        );
        assert!(tocapu_references("0 references to x").unwrap().is_empty());
    }
    #[test]
    fn duplicates_across_kinds() {
        let v = overview(
            r#"{"Object":[{"impl Value":{"Method":["get"]}},"impl Value"],"Function":["x"]}"#,
        )
        .expect("overview");
        assert_eq!(
            v.iter().map(|s| s.path.as_str()).collect::<Vec<_>>(),
            ["impl Value[0]", "impl Value[0]/get", "impl Value[1]", "x"]
        );
    }
    #[test]
    fn reference_lines() {
        let r = references(r#"{"src\\x.rs":{"Function":[{"content_around_reference":"  2: hi\n  > 3: x\n >4: y"}]}}"#).expect("references");
        assert_eq!(
            r,
            BTreeSet::from([("src/x.rs".into(), 4), ("src/x.rs".into(), 5)])
        );
    }
}
