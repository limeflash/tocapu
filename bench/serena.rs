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
    let (method, args) = match tool {
        Tool::Tocapu => match operation {
            "symbols" => (
                "symbols",
                // Serena counts levels below the top (0 = top level only); tocapu counts levels (1).
                vec![
                    ("path", mcp::s(file)),
                    ("depth", Value::Num((depth + 1) as f64)),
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
            "insert" => (
                "insert",
                vec![
                    ("name", mcp::s(name)),
                    ("path", mcp::s(file)),
                    ("where", mcp::s("after")),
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
            "insert" => (
                "insert_after_symbol",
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

#[cfg(test)]
mod tests {
    use super::*;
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
