use crate::{
    Options, correctness,
    mcp::Client,
    restore, serena,
    tasks::{self, Restore},
};
use std::{process::Command, time::Instant};

#[derive(Debug)]
pub(crate) struct Found {
    pub(crate) name_line: usize,
    pub(crate) start: usize,
    end: usize,
    pub(crate) text: String,
}

pub(crate) fn found(s: &str) -> Result<Found, String> {
    let name_line = serena::tocapu_find(s)?;
    let header = s.lines().nth(1).ok_or("missing match")?;
    let range = header.split_whitespace().last().ok_or("missing range")?;
    let (a, b) = range.split_once('-').unwrap_or((range, range));
    let start: usize = a.parse().map_err(|_| "invalid start")?;
    let end: usize = b.parse().map_err(|_| "invalid end")?;
    if start == 0 || end < start {
        return Err("invalid range".into());
    }
    let begin = s.find("\n<<<\n").ok_or("missing body")? + 5;
    let finish = s.rfind("\n>>>").ok_or("missing body")?;
    let text = s.get(begin..finish).ok_or("invalid body")?.to_owned();
    Ok(Found {
        name_line,
        start,
        end,
        text,
    })
}
fn found_for(tool: serena::Tool, s: &str) -> Result<Found, String> {
    if matches!(tool, serena::Tool::Tocapu) {
        return found(s);
    }
    let v = correctness::one(s).map_err(|e| format!("{e}: {}", s.lines().next().unwrap_or("")))?;
    let loc = v.get("body_location").ok_or("missing body_location")?;
    let start = loc.num_at("start_line").ok_or("missing start_line")? as usize + 1;
    let end = loc.num_at("end_line").ok_or("missing end_line")? as usize + 1;
    let text = v.str_at("body").ok_or("missing body")?.to_owned();
    if end < start {
        return Err("invalid range".into());
    }
    Ok(Found {
        name_line: start,
        start,
        end,
        text,
    })
}
fn overview(tool: serena::Tool, s: &str) -> Result<Vec<serena::Symbol>, String> {
    match tool {
        serena::Tool::Tocapu => serena::tocapu_overview(s),
        serena::Tool::Serena => serena::overview(s),
    }
}
fn references(
    tool: serena::Tool,
    s: &str,
) -> Result<std::collections::BTreeSet<(String, usize)>, String> {
    match tool {
        serena::Tool::Tocapu => serena::tocapu_references(s),
        serena::Tool::Serena => serena::references(s),
    }
}
fn statement(lang: &str, second: bool) -> &'static str {
    match (lang, second) {
        ("rust", false) => "let _tocapu_probe = 0;",
        ("rust", true) => "let _tocapu_second = 0;",
        ("go", false) => "_ = 0",
        ("go", true) => "_ = 1",
        ("c" | "cpp", false) => "(void)0;",
        ("c" | "cpp", true) => "(void)1;",
        ("kotlin", false) => "Unit",
        ("kotlin", true) => "run { }",
        ("swift", false) => "_ = 0",
        ("swift", true) => "_ = 1",
        ("typescript" | "vue", false) => "void 0;",
        ("typescript" | "vue", true) => "void 1;",
        ("python", true) => "pass # tocapu second",
        _ => "pass",
    }
}
fn opener(lang: &str, text: &str) -> Option<usize> {
    let mut parens = 0isize;
    for (i, line) in text.lines().enumerate() {
        // The prefix the nonascii variant of c10 puts before a declaration.
        let line = line.replacen("/* ёж 🦔 */ ", "", 1);
        let t = line.trim();
        if lang == "python" {
            if t.ends_with(':') && !t.starts_with(['@', '#']) {
                return Some(i);
            }
        } else {
            if ["//", "/*", "*", "#"].iter().any(|p| t.starts_with(p)) {
                continue;
            }
            for c in line.chars() {
                if c == '(' {
                    parens += 1;
                } else if c == ')' {
                    parens -= 1;
                }
            }
            if matches!(lang, "c" | "cpp" | "kotlin" | "swift")
                && (t.ends_with(';') || (lang == "kotlin" && t.contains(" = ")))
            {
                return None;
            }
            // `): {` opens a return type literal, not the body.
            if t.ends_with('{') && !t.ends_with(": {") && parens == 0 {
                return Some(i);
            }
        }
    }
    None
}
pub(crate) fn add_statement(
    lang: &str,
    text: &str,
    second: bool,
) -> Option<(String, usize, String)> {
    let i = opener(lang, text)?;
    let mut lines: Vec<_> = text.split('\n').collect();
    let next = lines
        .iter()
        .skip(i + 1)
        .find(|l| !l.trim().is_empty())
        .copied()
        .unwrap_or("");
    let indent = if next.trim() == "}" || next.is_empty() {
        format!(
            "{}{}",
            &lines[i][..lines[i].len() - lines[i].trim_start().len()],
            match lang {
                "go" => "\t",
                "cpp" | "swift" | "vue" => "  ",
                _ => "    ",
            }
        )
    } else {
        next[..next.len() - next.trim_start().len()].to_owned()
    };
    let inserted = format!("{indent}{}", statement(lang, second));
    lines.insert(i + 1, &inserted);
    Some((lines.join("\n"), i, inserted))
}
fn lines(bytes: &[u8]) -> Vec<&[u8]> {
    bytes.split_inclusive(|b| *b == b'\n').collect()
}
pub(crate) fn exact_insertion(before: &[u8], after: &[u8]) -> Result<(usize, Vec<u8>), String> {
    let a = lines(before);
    let b = lines(after);
    let i = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if b.len() <= a.len() {
        return Err(format!("first differing line {}", i + 1));
    }
    let n = b.len() - a.len();
    if a[i..] != b[i + n..] {
        return Err(format!("first differing line {}", i + 1));
    }
    Ok((i, b[i..i + n].concat()))
}
fn ending(line: &[u8]) -> &[u8] {
    if line.ends_with(b"\r\n") {
        b"\r\n"
    } else if line.ends_with(b"\n") {
        b"\n"
    } else {
        b""
    }
}
pub(crate) fn check_replace(
    before: &[u8],
    after: &[u8],
    f: &Found,
    op: usize,
    inserted: &str,
) -> Result<(), String> {
    let (index, run) = exact_insertion(before, after)?;
    let old = lines(before);
    let expected_index = f.start + op;
    if index != expected_index {
        return Err(format!(
            "insertion line: expected {}, got {}",
            expected_index + 1,
            index + 1
        ));
    }
    let previous = old.get(index.wrapping_sub(1)).ok_or("missing opener")?;
    let opener_line = f.text.lines().nth(op).ok_or("missing opener")?;
    // Serena's symbol text starts at the name: no indent, and in TypeScript no `export const`.
    if !previous
        .strip_suffix(ending(previous))
        .unwrap_or(previous)
        .ends_with(opener_line.trim_start().as_bytes())
    {
        return Err("opener differs".into());
    }
    let mut want = inserted.as_bytes().to_vec();
    want.extend_from_slice(ending(previous));
    // In a file with both endings the tool writes the dominant one.
    let other = [
        inserted.as_bytes(),
        if ending(previous) == b"\n" {
            b"\r\n".as_slice()
        } else {
            b"\n"
        },
    ]
    .concat();
    let mixed = before.windows(2).any(|w| w == b"\r\n")
        && before.windows(2).any(|w| w[1] == b'\n' && w[0] != b'\r');
    if run != want && !(mixed && run == other) {
        return Err(format!("inserted bytes differ at line {}", index + 1));
    }
    Ok(())
}
pub(crate) fn call(
    c: &mut Client,
    op: &str,
    file: &str,
    name: &str,
    body: &str,
    line: Option<usize>,
) -> Result<String, String> {
    let answer = serena::call_line(c, c.tool, op, file, name, body, 9, line)?;
    if matches!(c.tool, serena::Tool::Serena) && answer.starts_with("Error") {
        Err(answer)
    } else {
        Ok(answer)
    }
}
fn declaration(lang: &str, n: usize) -> String {
    match lang {
        "rust" => format!("#[allow(dead_code)] const TOCAPU_PROBE_{n}: u8 = 0;"),
        "go" => format!("var tocapuProbe{n} = 0"),
        "typescript" => format!("export const tocapuProbe{n} = 0;"),
        "vue" => format!("const tocapuProbe{n} = 0;"),
        "c" | "cpp" => format!("static const int tocapu_probe_{n} = 0;"),
        "kotlin" => format!("private const val TOCAPU_PROBE_{n} = 0"),
        "swift" => format!("private let tocapuProbe{n} = 0"),
        _ => format!("TOCAPU_PROBE_{n} = 0"),
    }
}
fn build(o: &Options) -> Result<Option<(Option<i32>, usize, String)>, String> {
    let default = match o.repo.lang {
        "rust" => Some("cargo check --all-targets"),
        "go" => Some("go build ./..."),
        "python" => Some("python -m compileall -q src"),
        _ => None,
    };
    let Some(command) = o.build.as_deref().or(default) else {
        return Ok(None);
    };
    let mut args = command.split_whitespace();
    let exe = args.next().ok_or("empty --build")?;
    let output = Command::new(exe)
        .args(args)
        .current_dir(&o.dir)
        .output()
        .map_err(|e| format!("build: {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let errors = text
        .lines()
        .filter(|x| x.to_lowercase().contains("error"))
        .count();
    Ok(Some((output.status.code(), errors, text)))
}
fn report_build(a: Option<(Option<i32>, usize, String)>, b: Option<(Option<i32>, usize, String)>) {
    match (a, b) {
        (Some(a), Some(b)) => {
            println!(
                "build: baseline exit {:?}, errors {}; edited exit {:?}, errors {}",
                a.0, a.1, b.0, b.1
            );
            if (a.0, a.1) == (b.0, b.1) {
                println!("build: same");
            } else {
                println!(
                    "build: DIFFERENT\n{}",
                    b.2.lines().take(40).collect::<Vec<_>>().join("\n")
                );
            }
        }
        _ => println!("build: not run (no --build)"),
    }
}

#[derive(Default)]
struct Report {
    passed: usize,
    skipped: usize,
    failures: Vec<String>,
    refusals: Vec<String>,
    times: Vec<f64>,
}
impl Report {
    fn print(&self, o: &Options, start: Instant) -> Result<(), String> {
        println!(
            "Passed: {}; failed: {}; refused: {}; skipped: {}",
            self.passed,
            self.failures.len(),
            self.refusals.len(),
            self.skipped
        );
        println!("\n## Failures\n");
        for x in &self.failures {
            println!("- {}", x.replace('\t', " | "));
        }
        println!("\n## First 50 refusals\n");
        for x in self.refusals.iter().take(50) {
            println!("- {}", x.replace('\t', " | "));
        }
        println!(
            "\nWall: {:.3} s; median edit: {} s",
            start.elapsed().as_secs_f64(),
            tasks::median(&self.times)
                .map(|x| format!("{x:.3}"))
                .unwrap_or_else(|| "not measured".into())
        );
        let rows = self
            .failures
            .iter()
            .map(|x| format!("failed\t{x}"))
            .chain(self.refusals.iter().map(|x| format!("refused\t{x}")))
            .collect::<Vec<_>>();
        correctness::write_out(o, &rows)
    }
}
pub(crate) fn candidates(
    c: &mut Client,
    o: &Options,
    only_file: bool,
    top: bool,
) -> Result<Vec<(String, serena::Symbol)>, String> {
    let mut files = if only_file {
        vec![o.file.clone()]
    } else {
        correctness::files(o)?
    };
    if let Some(n) = o.max_files {
        files.truncate(n);
    }
    let mut out = Vec::new();
    for file in files {
        let list = match call(c, "symbols", &file, "", "", None).and_then(|s| overview(o.tool, &s))
        {
            Ok(list) => list,
            Err(e) if matches!(o.tool, serena::Tool::Serena) => {
                eprintln!("{file} symbols: {}", e.lines().next().unwrap_or("error"));
                continue;
            }
            Err(e) => return Err(e),
        };
        for sym in list {
            if !correctness::edit_candidate(o.repo.lang, &sym.path) {
                continue;
            }
            if if top {
                (if o.repo.lang == "vue" {
                    sym.path.matches('/').count() == 1
                } else {
                    !sym.path.contains('/')
                }) && sym.kind != "Variable"
            } else {
                ["Function", "Method"].contains(&sym.kind.as_str())
            } {
                out.push((file.clone(), sym));
            }
        }
    }
    Ok(out)
}
fn order(len: usize, count: usize) -> Vec<usize> {
    if len == 0 {
        return vec![];
    }
    let n = count.min(len);
    let mut out = Vec::with_capacity(len);
    for i in 0..n {
        out.push(if n == 1 {
            len - 1
        } else {
            i * (len - 1) / (n - 1)
        });
    }
    for i in 0..len {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}
fn replace_one(
    c: &mut Client,
    o: &Options,
    file: &str,
    name: &str,
    r: &mut Report,
) -> Result<bool, String> {
    let path = o.dir.join(file);
    let before = std::fs::read(&path).map_err(|e| e.to_string())?;
    let f = match call(c, "find", file, name, "", None).and_then(|s| found_for(o.tool, &s)) {
        Ok(f) => f,
        Err(e) => {
            r.skipped += 1;
            if matches!(o.tool, serena::Tool::Serena) {
                eprintln!("{file} {name}: {}", e.lines().next().unwrap_or("error"));
            }
            return Ok(false);
        }
    };
    let Some((text, op, inserted)) = add_statement(o.repo.lang, &f.text, false) else {
        r.skipped += 1;
        return Ok(false);
    };
    let (result, t) = tasks::timed(|| call(c, "replace", file, name, &text, Some(f.name_line)));
    r.times.push(t);
    match result {
        Err(e) if !e.starts_with("not replaced:") => {
            r.refusals.push(format!(
                "{file}\t{name}\t{}",
                e.lines().next().unwrap_or("error")
            ));
            std::fs::write(path, before).map_err(|e| e.to_string())?;
            return Ok(false);
        }
        Err(e) => {
            r.failures
                .push(format!("{file}\t{name}\t{}", e.replace('\n', " ")));
            std::fs::write(path, before).map_err(|e| e.to_string())?;
            return Ok(false);
        }
        Ok(answer) => {
            let after = std::fs::read(&path).map_err(|e| e.to_string())?;
            match check_replace(&before, &after, &f, op, &inserted) {
                Ok(()) => {
                    r.passed += 1;
                    return Ok(true);
                }
                Err(e) => r.failures.push(format!(
                    "{file}\t{name}\t{e}: {}",
                    answer.lines().next().unwrap_or("")
                )),
            }
        }
    }
    std::fs::write(path, before).map_err(|e| e.to_string())?;
    Ok(true)
}
fn comment_start(bytes: &[u8], name_line: usize) -> usize {
    let ls = lines(bytes);
    let mut i = name_line.saturating_sub(1).min(ls.len());
    while i > 0 {
        let s = String::from_utf8_lossy(ls[i - 1]);
        let t = s.trim();
        if t.is_empty() || !["//", "/*", "*", "#", "@"].iter().any(|p| t.starts_with(p)) {
            break;
        }
        i -= 1;
    }
    i
}
fn check_insert(
    before: &[u8],
    after: &[u8],
    f: &Found,
    decl: &str,
    is_before: bool,
) -> Result<bool, String> {
    let (i, run) = exact_insertion(before, after)?;
    let run = String::from_utf8_lossy(&run);
    let nonblank: Vec<_> = run.lines().filter(|x| !x.trim().is_empty()).collect();
    if nonblank.len() != 1 || nonblank[0].trim() != decl {
        return Err("inserted text differs".into());
    }
    let old = lines(before);
    let s = comment_start(before, f.name_line);
    let new = lines(after);
    let decl_index = i + run
        .lines()
        .position(|x| !x.trim().is_empty())
        .ok_or("missing declaration")?;
    if is_before {
        let next = new
            .iter()
            .skip(decl_index + 1)
            .find(|x| !String::from_utf8_lossy(x).trim().is_empty());
        if i > s || next != old.get(s) {
            return Err("declaration is not before comments".into());
        }
    } else {
        let previous = new[..decl_index]
            .iter()
            .rev()
            .find(|x| !String::from_utf8_lossy(x).trim().is_empty());
        if previous != old.get(f.end - 1) {
            return Err("declaration is not after symbol".into());
        }
    }
    Ok(s + 1 != f.start)
}
pub fn run(o: &Options) -> Result<(), String> {
    let started = Instant::now();
    restore(o)?;
    let _guard = Restore(o);
    let baseline = if ["c2", "c3", "c4"].contains(&o.command.as_str()) {
        build(o)?
    } else {
        None
    };
    let (mut c, _) = tasks::server(o, 1)?;
    tasks::warm(&mut c, o);
    let mut r = Report::default();
    match o.command.as_str() {
        "c2" => {
            let all = candidates(&mut c, o, false, false)?;
            let mut done = 0;
            for i in order(all.len(), o.count) {
                if done >= o.count {
                    break;
                }
                let (file, s) = &all[i];
                if replace_one(&mut c, o, file, &format!("/{}", s.path), &mut r)? {
                    done += 1;
                }
            }
        }
        "c4" => rename_roundtrips(&mut c, o, &mut r, baseline.as_ref())?,
        "c4b" => diagnostic_edits(&mut c, o, &mut r)?,
        "c3" => {
            let all = candidates(&mut c, o, false, true)?;
            let mut done = 0;
            let mut before_counts = [0; 3];
            let mut after_counts = [0; 3];
            let mut disagreement = 0;
            for i in order(all.len(), o.count) {
                if done >= o.count {
                    break;
                }
                let (file, s) = &all[i];
                let name = format!("/{}", s.path);
                let path = o.dir.join(file);
                let mut f = match call(&mut c, "find", file, &name, "", None)
                    .and_then(|s| found_for(o.tool, &s))
                {
                    Ok(f) => f,
                    Err(e) => {
                        r.skipped += 1;
                        if matches!(o.tool, serena::Tool::Serena) {
                            eprintln!("{file} {name}: {}", e.lines().next().unwrap_or("error"));
                        }
                        continue;
                    }
                };
                // A name inside a `var (`/`const (` group cannot take a declaration next to it.
                let indented = std::fs::read(&path).is_ok_and(|b| {
                    lines(&b)
                        .get(f.name_line - 1)
                        .is_some_and(|l| l.starts_with(b" ") || l.starts_with(b"\t"))
                });
                if indented {
                    r.skipped += 1;
                    continue;
                }
                done += 1;
                for (before, counts) in [(true, &mut before_counts), (false, &mut after_counts)] {
                    if !before {
                        f = match call(&mut c, "find", file, &name, "", None)
                            .and_then(|s| found_for(o.tool, &s))
                        {
                            Ok(f) => f,
                            Err(e) => {
                                counts[2] += 1;
                                r.refusals.push(format!("{file}\t{name}\tfind: {e}"));
                                continue;
                            }
                        };
                    }
                    let old = std::fs::read(&path).map_err(|e| e.to_string())?;
                    let decl = declaration(o.repo.lang, done * 2 + usize::from(!before));
                    let (result, t) = tasks::timed(|| {
                        call(
                            &mut c,
                            if before {
                                "insert_before"
                            } else {
                                "insert_after"
                            },
                            file,
                            &name,
                            &decl,
                            Some(f.name_line),
                        )
                    });
                    r.times.push(t);
                    match result {
                        Err(e) => {
                            counts[2] += 1;
                            r.refusals.push(format!("{file}\t{name}\t{e}"));
                        }
                        Ok(answer) => {
                            let new = std::fs::read(&path).map_err(|e| e.to_string())?;
                            match check_insert(&old, &new, &f, &decl, before) {
                                Ok(diff) => {
                                    counts[0] += 1;
                                    r.passed += 1;
                                    if before && diff {
                                        disagreement += 1;
                                    }
                                }
                                Err(e) => {
                                    counts[1] += 1;
                                    r.failures.push(format!(
                                        "{file}\t{name}\t{e}: {}",
                                        answer.lines().next().unwrap_or("")
                                    ));
                                    std::fs::write(&path, old).map_err(|e| e.to_string())?;
                                }
                            }
                        }
                    }
                }
            }
            println!(
                "Before passed/failed/refused: {before_counts:?}; after: {after_counts:?}; oracle start disagreements: {disagreement}"
            );
        }
        "c10" => fidelity(&mut c, o, &mut r)?,
        "c6" => stale(&mut c, o, &mut r)?,
        _ => unreachable!(),
    }
    if ["c2", "c3"].contains(&o.command.as_str()) {
        report_build(baseline, build(o)?);
    }
    r.print(o, started)?;
    tasks::finish(&mut c);
    Ok(())
}

fn identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
fn fresh_name(name: &str, lang: &str, n: usize) -> String {
    if matches!(lang, "go" | "typescript" | "kotlin" | "swift" | "vue") {
        format!("{name}Tocapu{n}")
    } else {
        format!("{name}_tocapu{n}")
    }
}
fn renamed_path(path: &str, fresh: &str) -> String {
    match path.rsplit_once('/') {
        Some((parent, _)) => format!("{parent}/{fresh}"),
        None => fresh.to_owned(),
    }
}
fn status(o: &Options) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(&o.dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("git status failed".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| {
            let path = line
                .get(3..)
                .unwrap_or("")
                .trim_matches('"')
                .replace('\\', "/");
            !path.starts_with(".serena/")
                && !(line.starts_with("?? ")
                    && path.split('/').any(|part| {
                        ["node_modules", "target", "build", ".build", ".cache"].contains(&part)
                    }))
        })
        .map(str::to_owned)
        .collect())
}
fn rename_roundtrips(
    c: &mut Client,
    o: &Options,
    r: &mut Report,
    baseline: Option<&(Option<i32>, usize, String)>,
) -> Result<(), String> {
    let mut all = Vec::new();
    for file in correctness::files(o)? {
        let symbols =
            match call(c, "symbols", &file, "", "", None).and_then(|s| overview(o.tool, &s)) {
                Ok(symbols) => symbols,
                Err(e) if matches!(o.tool, serena::Tool::Serena) => {
                    r.refusals.push(format!(
                        "{file}\t\tsymbols: {}",
                        e.lines().next().unwrap_or("error")
                    ));
                    continue;
                }
                Err(e) => return Err(e),
            };
        for symbol in symbols {
            if !correctness::edit_candidate(o.repo.lang, &symbol.path) {
                continue;
            }
            if [
                "Function",
                "Method",
                "Struct",
                "Class",
                "Interface",
                "Enum",
                "Field",
                "Property",
            ]
            .contains(&symbol.kind.as_str())
            {
                all.push((file.clone(), symbol));
            }
        }
    }
    let mut done = 0;
    let mut build_fail = 0;
    let mut round_fail = 0;
    let mut largest = (0usize, 0usize);
    for index in order(all.len(), o.count) {
        if done >= o.count {
            break;
        }
        let (file, symbol) = &all[index];
        let old = symbol.path.rsplit('/').next().unwrap_or("");
        if !identifier(old)
            || old.starts_with("__")
            || old.starts_with("test")
            || old.starts_with("Test")
            || symbol.path.contains(" for ")
            || [
                "main", "new", "init", "default", "fmt", "drop", "next", "String", "Error",
            ]
            .contains(&old)
        {
            r.skipped += 1;
            continue;
        }
        let path = format!("/{}", symbol.path);
        let f = match call(c, "find", file, &path, "", None).and_then(|s| found_for(o.tool, &s)) {
            Ok(f) => f,
            Err(e) => {
                r.skipped += 1;
                if matches!(o.tool, serena::Tool::Serena) {
                    eprintln!("{file} {path}: {}", e.lines().next().unwrap_or("error"));
                }
                continue;
            }
        };
        done += 1;
        let fresh = fresh_name(old, o.repo.lang, done);
        let (answer, elapsed) =
            tasks::timed(|| call(c, "rename", file, &path, &fresh, Some(f.name_line)));
        r.times.push(elapsed);
        let answer = match answer {
            Ok(a) => a,
            Err(e) if e.contains("timed out after") => {
                // Serena's executor stays stuck after a hung call: every later call would time out too.
                r.failures.push(format!("{file}\t{path}\thung: {e}"));
                restore(o)?;
                *c = tasks::server(o, 100 + done)?.0;
                continue;
            }
            Err(e) if matches!(o.tool, serena::Tool::Serena) || e.starts_with("not renamed") => {
                r.refusals.push(format!("{file}\t{path}\t{e}"));
                continue;
            }
            Err(e) => {
                r.failures.push(format!("{file}\t{path}\t{e}"));
                restore(o)?;
                continue;
            }
        };
        let words: Vec<_> = answer
            .lines()
            .next()
            .unwrap_or("")
            .split_whitespace()
            .collect();
        if let Some(i) = words.iter().position(|w| *w == "edits")
            && i > 0
            && i + 2 < words.len()
            && let (Ok(edits), Ok(files)) =
                (words[i - 1].parse::<usize>(), words[i + 2].parse::<usize>())
            && edits > largest.0
        {
            largest = (edits, files);
        }
        let built = build(o)?;
        let same = match (baseline, built.as_ref()) {
            (Some(a), Some(b)) => (a.0, a.1) == (b.0, b.1),
            (None, None) => true,
            _ => false,
        };
        let mut problems = Vec::new();
        if !same {
            build_fail += 1;
            problems.push(format!(
                "build differs: {}",
                built
                    .as_ref()
                    .map(|b| b.2.lines().take(10).collect::<Vec<_>>().join(" | "))
                    .unwrap_or_default()
            ));
        }
        let back = renamed_path(&path, &fresh);
        let (back_result, elapsed) = tasks::timed(|| call(c, "rename", file, &back, old, None));
        r.times.push(elapsed);
        let dirty = status(o)?;
        let round_ok = back_result.is_ok() && dirty.is_empty();
        if !round_ok {
            round_fail += 1;
            problems.push(format!(
                "round trip: {}",
                back_result
                    .err()
                    .unwrap_or_else(|| dirty.first().cloned().unwrap_or_default())
            ));
            restore(o)?;
        }
        if same && round_ok {
            r.passed += 1;
        } else {
            r.failures
                .push(format!("{file}\t{path}\t{}", problems.join("; ")));
        }
    }
    println!(
        "Build failures: {build_fail}; round trip failures: {round_fail}; largest rename: {} edits in {} files",
        largest.0, largest.1
    );
    Ok(())
}

fn diagnostic_edits(c: &mut Client, o: &Options, r: &mut Report) -> Result<(), String> {
    let path = o.dir.join(&o.file);
    let mut source = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let ending = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    if !source.ends_with('\n') {
        source.push_str(ending);
    }
    let old = match o.repo.lang {
        "rust" => "fn tocapu_old() -> u8 { \"x\" }",
        "go" => "func tocapuOld() int { return \"x\" }",
        "typescript" => "export const tocapuOld: number = \"x\";",
        "c" => "int tocapu_old(void) { return \"x\"; }",
        "cpp" => "int tocapu_old() { return nullptr; }",
        "kotlin" => "fun tocapuOld(): Int = \"x\"",
        "swift" => "func tocapuOld() -> Int { \"x\" }",
        "vue" => "const tocapuOld: number = \"x\";",
        _ => "tocapu_old: int = \"x\"",
    };
    source.push_str(old);
    source.push_str(ending);
    std::fs::write(&path, source).map_err(|e| e.to_string())?;
    let all = candidates(c, o, true, false)?;
    let mut phase_times = [Vec::new(), Vec::new(), Vec::new()];
    let mut counts = [[0usize; 4]; 3];
    let mut done = 0;
    for i in order(all.len(), 10) {
        if done == 10 {
            break;
        }
        let (file, sym) = &all[i];
        let name = format!("/{}", sym.path);
        let Ok(f) = call(c, "find", file, &name, "", None).and_then(|s| found_for(o.tool, &s))
        else {
            r.skipped += 1;
            continue;
        };
        let Some((good, op, inserted)) = add_statement(o.repo.lang, &f.text, false) else {
            r.skipped += 1;
            continue;
        };
        let bad_statement = match o.repo.lang {
            "rust" => "let _tocapu_bad: u8 = \"x\";",
            "go" => "var _ int = \"x\"",
            "typescript" => "const tocapuBad: number = \"x\"; void tocapuBad;",
            "c" => "int tocapu_bad = \"x\";",
            "cpp" => "int tocapu_bad = nullptr;",
            "kotlin" => "val tocapuBad: Int = \"x\"",
            "swift" => "let tocapuBad: Int = \"x\"",
            "vue" => "const tocapuBad: number = \"x\"; void tocapuBad;",
            _ => "tocapu_bad: int = \"x\"",
        };
        let bad = good.replacen(
            &inserted,
            &inserted.replacen(statement(o.repo.lang, false), bad_statement, 1),
            1,
        );
        done += 1;
        for (phase, body) in [good.as_str(), bad.as_str(), f.text.as_str()]
            .iter()
            .enumerate()
        {
            let (result, time) = tasks::timed(|| {
                call(
                    c,
                    "replace",
                    file,
                    &name,
                    body,
                    if phase == 0 { Some(f.name_line) } else { None },
                )
            });
            phase_times[phase].push(time);
            let answer = result.unwrap_or_else(|e| e);
            let passed = if phase == 1 {
                answer.contains("1 new error")
                    && answer
                        .lines()
                        .any(|line| line.starts_with(&format!("  {}: ", f.start + op + 1)))
            } else {
                answer.contains("no new errors")
            };
            let category = if answer.contains("diagnostics not ready") {
                2
            } else if answer.contains("diagnostics skipped") {
                3
            } else if passed {
                0
            } else {
                1
            };
            counts[phase][category] += 1;
            if category == 0 {
                r.passed += 1;
            } else if category == 1 {
                r.failures.push(format!(
                    "{}\t{}\t{}",
                    ["good", "bad", "back"][phase],
                    name,
                    answer
                        .lines()
                        .skip(1)
                        .collect::<Vec<_>>()
                        .join(" | ")
                        .replace('\t', " | ")
                ));
            } else {
                r.skipped += 1;
            }
        }
    }
    for phase in 0..3 {
        println!(
            "{} passed/failed/not ready/skipped: {:?}; median: {} s",
            ["good", "bad", "back"][phase],
            counts[phase],
            tasks::median(&phase_times[phase])
                .map(|v| format!("{v:.3}"))
                .unwrap_or_else(|| "not measured".into())
        );
    }
    match call(c, "diagnostics", &o.file, "", "", None) {
        Ok(answer) => println!("{}", answer.lines().take(5).collect::<Vec<_>>().join("\n")),
        Err(e) => println!("diagnostics: {e}"),
    }
    Ok(())
}

fn variant(bytes: &[u8], kind: &str, lang: &str, names: &[usize]) -> Vec<u8> {
    if kind == "bom" {
        return [b"\xef\xbb\xbf".as_slice(), bytes].concat();
    }
    if kind == "nofinal" {
        let mut end = bytes.len();
        while end > 0 && (bytes[end - 1] == b'\n' || bytes[end - 1] == b'\r') {
            end -= 1;
        }
        return bytes[..end].to_vec();
    }
    let mut out = Vec::new();
    for (i, line) in lines(bytes).iter().enumerate() {
        let end = ending(line);
        let content = &line[..line.len() - end.len()];
        if kind == "tabs" {
            let mut j = 0;
            if lang == "go" {
                while content.get(j) == Some(&b'\t') {
                    out.extend_from_slice(b"    ");
                    j += 1;
                }
            } else {
                let width = if matches!(lang, "cpp" | "swift" | "vue") {
                    2
                } else {
                    4
                };
                while content
                    .get(j..j + width)
                    .is_some_and(|spaces| spaces.iter().all(|b| *b == b' '))
                {
                    out.push(b'\t');
                    j += width;
                }
            }
            out.extend_from_slice(&content[j..]);
        } else if kind == "nonascii" && names.contains(&(i + 1)) {
            let j = content
                .iter()
                .take_while(|x| **x == b' ' || **x == b'\t')
                .count();
            out.extend_from_slice(&content[..j]);
            out.extend_from_slice("/* ёж 🦔 */ ".as_bytes());
            out.extend_from_slice(&content[j..]);
        } else {
            out.extend_from_slice(content);
        }
        if !end.is_empty() {
            if kind == "crlf" || (kind == "mixed" && (i + 1) % 3 == 0) {
                out.extend_from_slice(b"\r\n")
            } else if kind == "mixed" {
                out.push(b'\n')
            } else {
                out.extend_from_slice(end)
            }
        }
    }
    out
}
fn fidelity(c: &mut Client, o: &Options, r: &mut Report) -> Result<(), String> {
    let path = o.dir.join(&o.file);
    let checkout = std::fs::read(&path).map_err(|e| e.to_string())?;
    // Git may check files out with CRLF; every variant starts from LF.
    let original = String::from_utf8_lossy(&checkout)
        .replace("\r\n", "\n")
        .into_bytes();
    let all = candidates(c, o, true, false)?;
    let selected = order(all.len(), 10)
        .into_iter()
        .take(10)
        .collect::<Vec<_>>();
    let mut names = Vec::new();
    for &i in &selected {
        let (_, s) = &all[i];
        if let Ok(f) = call(c, "find", &o.file, &format!("/{}", s.path), "", None)
            .and_then(|s| found_for(o.tool, &s))
        {
            names.push(f.name_line);
        }
    }
    println!("\n| Variant | Passed | Failed | Refused | No body |\n|---|---:|---:|---:|---:|");
    for kind in ["lf", "crlf", "mixed", "bom", "nofinal", "tabs", "nonascii"] {
        if kind == "nonascii" && o.repo.lang == "python" {
            println!("| nonascii | not applicable | | |");
            continue;
        }
        std::fs::write(&path, variant(&original, kind, o.repo.lang, &names))
            .map_err(|e| e.to_string())?;
        let p = r.passed;
        let f = r.failures.len();
        let q = r.refusals.len();
        let k = r.skipped;
        for &i in &selected {
            let (_, s) = &all[i];
            let old = std::fs::read(&path).map_err(|e| e.to_string())?;
            let prev = r.passed;
            replace_one(c, o, &o.file, &format!("/{}", s.path), r)?;
            if r.passed > prev {
                let new = std::fs::read(&path).map_err(|e| e.to_string())?;
                let (_, inserted) = exact_insertion(&old, &new)?;
                let e = ending(&inserted);
                if kind == "mixed" {
                    println!(
                        "mixed insertion ending: {}",
                        if e == b"\r\n" { "CRLF" } else { "LF" }
                    );
                }
                if (kind == "crlf" && e != b"\r\n")
                    || (kind != "crlf" && kind != "mixed" && e != b"\n")
                    || (kind == "nofinal" && new.ends_with(b"\n"))
                {
                    r.passed -= 1;
                    r.failures
                        .push(format!("{}\t{}\t{kind}: wrong ending", o.file, s.path));
                    std::fs::write(&path, old).map_err(|e| e.to_string())?;
                }
            }
        }
        println!(
            "| {kind} | {} | {} | {} | {} |",
            r.passed - p,
            r.failures.len() - f,
            r.refusals.len() - q,
            r.skipped - k
        );
        std::fs::write(&path, &checkout).map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn stale(c: &mut Client, o: &Options, r: &mut Report) -> Result<(), String> {
    let mut counts = [[0usize; 2]; 5];
    let path = o.dir.join(&o.file);
    for round in 0..o.runs {
        let result = (|| -> Result<(), String> {
            restore(o)?;
            let outline = call(c, "symbols", &o.file, "", "", None)?;
            let outline_start = if matches!(o.tool, serena::Tool::Serena) {
                if !overview(o.tool, &outline)?
                    .iter()
                    .any(|s| s.path == o.symbol.trim_start_matches('/'))
                {
                    return Err("symbol not in outline".into());
                }
                found_for(o.tool, &call(c, "find", &o.file, &o.symbol, "", None)?)?.start
            } else {
                outline
                    .lines()
                    .skip(1)
                    .find_map(|l| {
                        let mut parts = l.split_whitespace();
                        let _ = parts.next()?;
                        let name = parts.next()?;
                        if name != o.symbol {
                            return None;
                        }
                        let range = parts.next()?;
                        range.split('-').next()?.parse::<usize>().ok()
                    })
                    .ok_or("symbol not in outline")?
            };
            let f = found_for(o.tool, &call(c, "find", &o.file, &o.symbol, "", None)?)?;
            let refs = references(
                o.tool,
                &call(c, "references", &o.file, &o.symbol, "", None)?,
            )?;
            let old = std::fs::read(&path).map_err(|e| e.to_string())?;
            let ls = lines(&old);
            let (edited, op, _) = add_statement(o.repo.lang, &f.text, false).ok_or("no opener")?;
            let (second, _, _) = add_statement(
                o.repo.lang,
                if matches!(o.tool, serena::Tool::Serena) {
                    &edited
                } else {
                    &f.text
                },
                true,
            )
            .ok_or("no opener")?;
            let e = ending(ls.get(f.start - 1).ok_or("range outside file")?);
            let e = if e.is_empty() { b"\n".as_slice() } else { e };
            let marker = if o.repo.lang == "python" {
                "# tocapu stale probe"
            } else {
                "// tocapu stale probe"
            };
            let mut outside = ls[..f.start - 1].concat();
            for _ in 0..3 {
                outside.extend_from_slice(marker.as_bytes());
                outside.extend_from_slice(e);
            }
            outside.extend_from_slice(e);
            outside.extend_from_slice(
                edited
                    .replace('\n', std::str::from_utf8(e).unwrap())
                    .as_bytes(),
            );
            outside.extend_from_slice(ending(ls[f.end - 1]));
            outside.extend_from_slice(&ls[f.end..].concat());
            std::fs::write(&path, &outside).map_err(|e| e.to_string())?;
            let mapped =
                |n: usize| n + usize::from(n >= f.start) * 4 + usize::from(n > f.start + op);
            let got = call(c, "symbols", &o.file, "", "", None)?;
            let expected = mapped(outline_start);
            let gotline = if matches!(o.tool, serena::Tool::Serena) {
                if overview(o.tool, &got)?
                    .iter()
                    .any(|s| s.path == o.symbol.trim_start_matches('/'))
                {
                    Some(found_for(o.tool, &call(c, "find", &o.file, &o.symbol, "", None)?)?.start)
                } else {
                    None
                }
            } else {
                got.lines().skip(1).find_map(|l| {
                    let mut p = l.split_whitespace();
                    p.next()?;
                    if p.next()? != o.symbol {
                        return None;
                    }
                    p.next()?.split('-').next()?.parse::<usize>().ok()
                })
            };
            let ok = gotline == Some(expected);
            counts[0][usize::from(!ok)] += 1;
            if !ok {
                r.failures.push(format!(
                    "{}\t{}\toutline round {} expected {expected}, got {gotline:?}",
                    o.file,
                    o.symbol,
                    round + 1
                ));
            }
            let want = refs
                .iter()
                .map(|(file, n)| (file.clone(), if file == &o.file { mapped(*n) } else { *n }))
                .collect();
            let got = references(
                o.tool,
                &call(c, "references", &o.file, &o.symbol, "", None)?,
            )?;
            let ok = got == want;
            counts[1][usize::from(!ok)] += 1;
            if !ok {
                r.failures.push(format!(
                    "{}\t{}\treferences expected {want:?}, got {got:?}",
                    o.file, o.symbol
                ));
            }
            let ls2 = lines(&outside);
            let mut expected_bytes = ls2[..f.start + 3].concat();
            expected_bytes.extend_from_slice(
                second
                    .replace('\n', std::str::from_utf8(e).unwrap())
                    .as_bytes(),
            );
            expected_bytes.extend_from_slice(ending(ls2[f.end + 4]));
            expected_bytes.extend_from_slice(&ls2[f.end + 5..].concat());
            let (answer, t) =
                tasks::timed(|| call(c, "replace", &o.file, &o.symbol, &second, None));
            r.times.push(t);
            let answer_line = match &answer {
                Ok(a) | Err(a) => a.lines().next().unwrap_or("").to_owned(),
            };
            let mut ok = true;
            match answer {
                Err(ref err) if err.starts_with("not replaced:") => {
                    ok = std::fs::read(&path).map_err(|e| e.to_string())? == outside
                        && err.contains(statement(o.repo.lang, false));
                    if ok {
                        let (a, t) =
                            tasks::timed(|| call(c, "replace", &o.file, &o.symbol, &second, None));
                        r.times.push(t);
                        ok = a.is_ok();
                    }
                }
                Err(_) => ok = false,
                Ok(_) => {}
            }
            let actual = std::fs::read(&path).map_err(|e| e.to_string())?;
            ok &= actual == expected_bytes;
            counts[2][usize::from(!ok)] += 1;
            if !ok {
                let n = lines(&expected_bytes)
                    .iter()
                    .zip(lines(&actual))
                    .position(|(a, b)| **a != *b)
                    .unwrap_or(lines(&expected_bytes).len())
                    + 1;
                r.failures.push(format!(
                    "{}\t{}\treplace expected bytes differ at line {n}: {answer_line}",
                    o.file, o.symbol
                ));
            }
            if let Some((other, _)) = refs.iter().find(|(file, _)| file != &o.file) {
                restore(o)?;
                let _ = call(c, "symbols", &o.file, "", "", None)?;
                let _ = call(c, "find", &o.file, &o.symbol, "", None)?;
                let base = references(
                    o.tool,
                    &call(c, "references", &o.file, &o.symbol, "", None)?,
                )?;
                let p = o.dir.join(other);
                let bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
                let mut changed = Vec::new();
                for _ in 0..3 {
                    changed.extend_from_slice(marker.as_bytes());
                    changed.push(b'\n');
                }
                changed.extend_from_slice(&bytes);
                std::fs::write(p, changed).map_err(|e| e.to_string())?;
                let want = base
                    .iter()
                    .map(|(f, n)| (f.clone(), n + if f == other { 3 } else { 0 }))
                    .collect();
                let got = references(
                    o.tool,
                    &call(c, "references", &o.file, &o.symbol, "", None)?,
                )?;
                let ok = got == want;
                counts[3][usize::from(!ok)] += 1;
                if !ok {
                    r.failures.push(format!(
                        "{other}\t{}\tclosed expected {want:?}, got {got:?}",
                        o.symbol
                    ));
                }
            }
            if let Some((other, _)) = refs.iter().find(|(file, _)| file != &o.file) {
                restore(o)?;
                let _ = call(c, "symbols", &o.file, "", "", None)?;
                let _ = call(c, "find", &o.file, &o.symbol, "", None)?;
                let _ = call(c, "references", &o.file, &o.symbol, "", None)?;
                let p = o.dir.join(other);
                let bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
                let mut changed = Vec::new();
                for _ in 0..3 {
                    changed.extend_from_slice(marker.as_bytes());
                    changed.push(b'\n');
                }
                changed.extend_from_slice(&bytes);
                std::fs::write(&p, &changed).map_err(|e| e.to_string())?;
                let old = o.symbol.rsplit('/').next().unwrap_or(&o.symbol);
                let fresh = fresh_name(old, o.repo.lang, round + 1);
                let first = call(c, "rename", &o.file, &o.symbol, &fresh, None);
                let second = if first.is_ok() {
                    call(
                        c,
                        "rename",
                        &o.file,
                        &renamed_path(&o.symbol, &fresh),
                        old,
                        None,
                    )
                } else {
                    Err("first rename failed".into())
                };
                let dirty = status(o)?;
                let ok = first.is_ok()
                    && second.is_ok()
                    && std::fs::read(&p).is_ok_and(|b| b == changed)
                    && dirty.iter().all(|line| {
                        line.get(3..)
                            .unwrap_or("")
                            .trim_matches('"')
                            .replace('\\', "/")
                            == *other
                    });
                counts[4][usize::from(!ok)] += 1;
                if !ok {
                    r.failures.push(format!(
                        "{other}\t{}\trename round trip: {first:?}; {second:?}; {dirty:?}",
                        o.symbol
                    ));
                }
            }
            Ok(())
        })();
        if let Err(e) = result {
            if matches!(o.tool, serena::Tool::Tocapu) {
                return Err(e);
            }
            counts[0][1] += 1;
            r.failures.push(format!(
                "{}\t{}\tround {}: {}",
                o.file,
                o.symbol,
                round + 1,
                e.lines().next().unwrap_or("error")
            ));
        }
    }
    for (i, name) in ["outline", "references", "replace", "closed", "rename"]
        .iter()
        .enumerate()
    {
        if i >= 3 && counts[i] == [0, 0] {
            println!("{name}: not run")
        } else {
            println!("{name}: passed {}, failed {}", counts[i][0], counts[i][1]);
        }
        r.passed += counts[i][0];
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn serena_found_body_and_range() {
        let f = found_for(
            serena::Tool::Serena,
            r#"[{"body":"fn f() {\n    1;\n}","body_location":{"start_line":4,"end_line":6}}]"#,
        )
        .unwrap();
        assert_eq!((f.name_line, f.start, f.end), (5, 5, 7));
        assert_eq!(f.text, "fn f() {\n    1;\n}");
        assert!(found_for(serena::Tool::Serena, "[]").is_err());
        assert!(found_for(serena::Tool::Serena, r#"[{"body":"x"}]"#).is_err());
    }
    #[test]
    fn rename_helpers() {
        assert!(identifier("Name_12"));
        assert!(!identifier("1name"));
        assert!(!identifier("na-me"));
        assert_eq!(fresh_name("Name", "rust", 2), "Name_tocapu2");
        assert_eq!(fresh_name("Name", "go", 2), "NameTocapu2");
        assert_eq!(renamed_path("/A/old", "new"), "/A/new");
        assert_eq!(renamed_path("old", "new"), "new");
    }
    #[test]
    fn parse_found() {
        let f = found("1 match\na.rs:3 function f 2-4\n<<<\nfn f() {\n}\n>>>").unwrap();
        assert_eq!((f.name_line, f.start, f.end), (3, 2, 4));
        assert!(found("2 matches").is_err());
    }
    #[test]
    fn opening_and_statement() {
        assert_eq!(opener("rust", "#[x]\nfn x(\n a: X,\n) {\n}"), Some(3));
        assert_eq!(opener("python", "@x\ndef f():\n    pass"), Some(1));
        assert!(opener("rust", "// {\nfn f();").is_none());
        let (s, i, v) = add_statement("go", "func f() {\n}", false).unwrap();
        assert_eq!(
            (s, i, v),
            ("func f() {\n\t_ = 0\n}".into(), 0, "\t_ = 0".into())
        );
    }
    #[test]
    fn new_language_edits() {
        for (lang, stmt, indent) in [
            ("c", "(void)0;", "    "),
            ("cpp", "(void)0;", "  "),
            ("kotlin", "Unit", "    "),
            ("swift", "_ = 0", "  "),
            ("vue", "void 0;", "  "),
        ] {
            let (_, _, inserted) = add_statement(lang, "f() {\n}", false).unwrap();
            assert_eq!(inserted, format!("{indent}{stmt}"));
        }
        assert!(add_statement("c", "int f(void);", false).is_none());
        assert!(add_statement("kotlin", "fun f() = run {\n}", false).is_none());
        assert!(add_statement("swift", "func f()", false).is_none());
        assert_eq!(declaration("vue", 3), "const tocapuProbe3 = 0;");
        assert_eq!(fresh_name("name", "swift", 1), "nameTocapu1");
        assert_eq!(variant(b"  x\n", "tabs", "cpp", &[]), b"\tx\n");
    }
    #[test]
    fn insertion_oracle() {
        assert_eq!(
            exact_insertion(b"a\r\nb\n", b"a\r\nx\r\nb\n").unwrap(),
            (1, b"x\r\n".to_vec())
        );
        assert!(exact_insertion(b"a\nb\n", b"a\nx\nc\n").is_err());
        assert!(exact_insertion(b"a\n", b"a\n").is_err());
    }
    #[test]
    fn replacement_oracle() {
        let f = Found {
            name_line: 1,
            start: 1,
            end: 2,
            text: "fn f() {\n}".into(),
        };
        assert!(
            check_replace(
                b"fn f() {\r\n}\r\n",
                b"fn f() {\r\n    x\r\n}\r\n",
                &f,
                0,
                "    x"
            )
            .is_ok()
        );
        assert!(check_replace(b"fn f() {\n}\n", b"fn f() {\nx\n}\n", &f, 0, " y").is_err());
    }
    #[test]
    fn declarations() {
        assert_eq!(declaration("python", 2), "TOCAPU_PROBE_2 = 0");
        assert!(declaration("rust", 1).contains("PROBE_1"));
        assert_eq!(statement("typescript", true), "void 1;");
        assert_eq!(ending(b"x\r\n"), b"\r\n");
    }
    #[test]
    fn variants_and_sampling() {
        let src = b"    one\n    two\n    three\n";
        assert_eq!(
            variant(src, "crlf", "rust", &[]),
            b"    one\r\n    two\r\n    three\r\n"
        );
        assert_eq!(
            variant(src, "mixed", "rust", &[]),
            b"    one\n    two\n    three\r\n"
        );
        assert_eq!(variant(b"x\r\n\n", "nofinal", "rust", &[]), b"x");
        assert_eq!(
            variant(src, "tabs", "rust", &[]),
            b"\tone\n\ttwo\n\tthree\n"
        );
        assert_eq!(variant(b"\tx\n", "tabs", "go", &[]), b"    x\n");
        assert!(variant(src, "bom", "rust", &[]).starts_with(b"\xef\xbb\xbf"));
        assert!(
            String::from_utf8(variant(src, "nonascii", "rust", &[2]))
                .unwrap()
                .contains("    /* ёж 🦔 */ two")
        );
        assert_eq!(&order(8, 3)[..3], &[0, 3, 7]);
        assert!(order(0, 3).is_empty());
    }
    #[test]
    fn declaration_placement() {
        let old = b"// doc\nfn f() {}\n";
        let f = Found {
            name_line: 2,
            start: 1,
            end: 2,
            text: String::new(),
        };
        assert_eq!(comment_start(old, 2), 0);
        assert_eq!(
            check_insert(
                old,
                b"const X = 0;\n\n// doc\nfn f() {}\n",
                &f,
                "const X = 0;",
                true
            ),
            Ok(false)
        );
        assert!(
            check_insert(
                old,
                b"// doc\nconst X = 0;\nfn f() {}\n",
                &f,
                "const X = 0;",
                true
            )
            .is_err()
        );
        assert!(
            check_insert(
                old,
                b"// doc\nfn f() {}\n\nconst X = 0;\n",
                &f,
                "const X = 0;",
                false
            )
            .is_ok()
        );
    }
}
