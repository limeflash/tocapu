use crate::{
    Options, clean, restore, serena,
    tasks::{self, Lines, Restore, call, finish, median, server, short, stabilize, timed, warm},
};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

pub(crate) fn files(o: &Options) -> Result<Vec<String>, String> {
    fn walk(base: &Path, dir: &Path, ext: &str, out: &mut Vec<String>) -> Result<(), String> {
        for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if [
                "node_modules",
                "target",
                ".git",
                ".serena",
                "build",
                ".build",
                ".cache",
            ]
            .contains(&name.as_ref())
            {
                continue;
            }
            let path = entry.path();
            let ty = entry.file_type().map_err(|e| e.to_string())?;
            if ty.is_dir() {
                walk(base, &path, ext, out)?;
            } else if ty.is_file()
                && path.extension().is_some_and(|e| e == ext)
                && !(ext == "ts" && name.ends_with(".d.ts"))
            {
                out.push(
                    path.strip_prefix(base)
                        .map_err(|e| e.to_string())?
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(&o.dir, &o.dir.join(o.repo.root), o.repo.ext, &mut out)?;
    out.sort();
    Ok(out)
}
pub(crate) fn edit_candidate(lang: &str, path: &str) -> bool {
    if lang != "vue" {
        return true;
    }
    path.split_once('/').is_some_and(|(block, _)| {
        block == "script" || block == "script setup" || block.starts_with("script ")
    })
}
pub(crate) fn one(text: &str) -> Result<crate::json::Value, String> {
    let matches = serena::matches(text)?;
    if matches.len() != 1 {
        return Err(format!("ambiguous/not found: {} matches", matches.len()));
    }
    matches.into_iter().next().ok_or_else(|| "not found".into())
}
// "1 match", a header line, then the body between <<< and >>> lines.
fn tocapu_body(text: &str) -> Result<crate::json::Value, String> {
    let first = text.lines().next().unwrap_or("");
    if first != "1 match" {
        return Err(format!("ambiguous/not found: {first}"));
    }
    let start = text.find("\n<<<\n").ok_or("missing body")? + 5;
    let end = text.rfind("\n>>>").ok_or("missing body")?;
    let body = text.get(start..end).ok_or("missing body")?;
    Ok(crate::json::Value::Obj(vec![(
        "body".into(),
        crate::json::Value::Str(body.into()),
    )]))
}
pub(crate) fn write_out(o: &Options, rows: &[String]) -> Result<(), String> {
    if let Some(path) = &o.out {
        std::fs::write(path, rows.join("\n") + "\n")
            .map_err(|e| format!("output {}: {e}", path.display()))?;
    }
    Ok(())
}
fn line_diff(a: &[u8], b: &[u8]) -> (usize, String, String) {
    let a = String::from_utf8_lossy(a);
    let b = String::from_utf8_lossy(b);
    let aa: Vec<_> = a.split('\n').collect();
    let bb: Vec<_> = b.split('\n').collect();
    for i in 0..aa.len().max(bb.len()) {
        let x = aa.get(i).copied().unwrap_or("");
        let y = bb.get(i).copied().unwrap_or("");
        if x != y {
            return (i + 1, short(x, 160), short(y, 160));
        }
    }
    (aa.len(), "<end of file>".into(), "<end of file>".into())
}
fn tsv(s: &str) -> String {
    s.replace(['\t', '\r', '\n'], " ")
}
pub fn c1(o: &Options) -> Result<(), String> {
    let started = Instant::now();
    restore(o)?;
    let _restore = Restore(o);
    let (mut c, _) = server(o, 1)?;
    warm(&mut c, o);
    let mut files = files(o)?;
    if let Some(n) = o.max_files {
        files.truncate(n);
    }
    let (mut symbols, mut passed, mut failed, mut refused) =
        (0usize, 0usize, Vec::new(), Vec::new());
    let mut kinds: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    let mut times = Vec::new();
    for file in &files {
        eprintln!("C1 {file}");
        let original = std::fs::read(o.dir.join(file)).map_err(|e| format!("{file}: {e}"))?;
        let list = match call(&mut c, "symbols", file, "", "", o.depth)
            .and_then(|s| parse_overview(o.tool, &s))
        {
            Ok(v) => v,
            Err(e) => {
                refused.push(format!("{file}\t\toverview\t{}", tsv(&e)));
                continue;
            }
        };
        for sym in list {
            if !edit_candidate(o.repo.lang, &sym.path) {
                continue;
            }
            let index = symbols;
            symbols += 1;
            if index % o.every != 0 {
                continue;
            }
            let path = format!("/{}", sym.path);
            let result = call(&mut c, "find", file, &path, "", 0).and_then(|s| match o.tool {
                serena::Tool::Tocapu => tocapu_body(&s),
                _ => one(&s),
            });
            let found = match result {
                Ok(v) => v,
                Err(e) => {
                    kinds.entry(sym.kind.clone()).or_default().2 += 1;
                    refused.push(format!("{file}\t{path}\t{}\t{}", sym.kind, tsv(&e)));
                    continue;
                }
            };
            let Some(body) = found.str_at("body") else {
                kinds.entry(sym.kind.clone()).or_default().2 += 1;
                refused.push(format!("{file}\t{path}\t{}\tmissing body", sym.kind));
                continue;
            };
            let (answer, t) = timed(|| call(&mut c, "replace", file, &path, body, 0));
            times.push(t);
            if let Err(e) = answer {
                kinds.entry(sym.kind.clone()).or_default().2 += 1;
                refused.push(format!(
                    "{file}\t{path}\t{}\t{}",
                    sym.kind,
                    tsv(e.lines().next().unwrap_or("error"))
                ));
                continue;
            }
            let after = std::fs::read(o.dir.join(file)).map_err(|e| format!("{file}: {e}"))?;
            if after == original {
                passed += 1;
                kinds.entry(sym.kind).or_default().0 += 1;
            } else {
                let (line, before, after_line) = line_diff(&original, &after);
                let location = found
                    .get("body_location")
                    .map(crate::json::to_string)
                    .unwrap_or_default();
                failed.push(format!(
                    "{file}\t{path}\t{}\t{}\t{}\t{}\t{line}\t{}\t{}",
                    sym.kind,
                    location,
                    original.len(),
                    after.len(),
                    tsv(&before),
                    tsv(&after_line)
                ));
                kinds.entry(sym.kind).or_default().1 += 1;
                std::fs::write(o.dir.join(file), &original)
                    .map_err(|e| format!("restore {file}: {e}"))?;
            }
        }
    }
    println!(
        "Files: {}; symbols seen: {symbols}; passed: {passed}; failed: {}; refused: {}\n\nBy kind (passed, failed, refused): {kinds:?}",
        files.len(),
        failed.len(),
        refused.len()
    );
    println!("\n## Failures\n");
    for row in &failed {
        println!("- {}", row.replace('\t', " | "));
    }
    println!("\n## First 50 refusals\n");
    for row in refused.iter().take(50) {
        println!("- {}", row.replace('\t', " | "));
    }
    println!(
        "\nWall: {:.3} s; median replace: {} s; git diff: {}",
        started.elapsed().as_secs_f64(),
        median(&times)
            .map(|x| format!("{x:.3}"))
            .unwrap_or_else(|| "not measured".into()),
        tasks::diff(o)
    );
    let rows = failed
        .iter()
        .map(|x| format!("failed\t{x}"))
        .chain(refused.iter().map(|x| format!("refused\t{x}")))
        .collect::<Vec<_>>();
    write_out(o, &rows)?;
    finish(&mut c);
    Ok(())
}

// Comments are replaced by spaces so line and byte positions stay unchanged.
#[derive(Debug)]
struct Word {
    name: String,
    line: usize,
    quoted: bool,
    previous: String,
    next: [u8; 2],
}
fn scan(text: &str) -> Vec<Word> {
    let bytes = text.as_bytes();
    let mut clean = bytes.to_vec();
    let (mut i, mut block, mut line_comment) = (0, false, false);
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            line_comment = false;
            i += 1;
            continue;
        }
        if line_comment {
            clean[i] = b' ';
            i += 1;
            continue;
        }
        if block {
            if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
                clean[i] = b' ';
                clean[i + 1] = b' ';
                i += 2;
                block = false;
            } else {
                clean[i] = b' ';
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            clean[i] = b' ';
            clean[i + 1] = b' ';
            i += 2;
            block = true;
            continue;
        }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') && (i == 0 || bytes[i - 1] != b':') {
            clean[i] = b' ';
            clean[i + 1] = b' ';
            i += 2;
            line_comment = true;
            continue;
        }
        i += 1;
    }
    let (mut i, mut line, mut quotes) = (0, 1, [0usize; 3]);
    let mut result = Vec::new();
    while i < clean.len() {
        let c = clean[i];
        if c == b'\n' {
            line += 1;
            quotes = [0; 3];
            i += 1;
            continue;
        }
        if let Some(q) = b"\"'`".iter().position(|x| *x == c) {
            let mut end = i + 1;
            while clean
                .get(end)
                .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
            {
                end += 1;
            }
            let lifetime = c == b'\'' && end > i + 1 && clean.get(end) != Some(&b'\'');
            if !lifetime && (i == 0 || clean[i - 1] != b'\\') {
                quotes[q] += 1;
            }
            i += 1;
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            i += 1;
            while i < clean.len() && (clean[i].is_ascii_alphanumeric() || clean[i] == b'_') {
                i += 1;
            }
            let mut before = start;
            while before > 0 && clean[before - 1].is_ascii_whitespace() {
                before -= 1;
            }
            let end = before;
            if before > 0 && clean[before - 1] == b'|' {
                before -= 1;
            } else {
                while before > 0
                    && (clean[before - 1].is_ascii_alphanumeric() || clean[before - 1] == b'_')
                {
                    before -= 1;
                }
            }
            let mut after = i;
            while after < clean.len() && clean[after].is_ascii_whitespace() {
                after += 1;
            }
            result.push(Word {
                name: String::from_utf8_lossy(&clean[start..i]).into_owned(),
                line,
                quoted: quotes.iter().any(|q| q % 2 == 1),
                previous: String::from_utf8_lossy(&clean[before..end]).into_owned(),
                next: [
                    *clean.get(after).unwrap_or(&0),
                    *clean.get(after + 1).unwrap_or(&0),
                ],
            });
        } else {
            i += 1;
        }
    }
    result
}

fn binding(w: &Word) -> bool {
    [
        "let",
        "mut",
        "const",
        "static",
        "var",
        "fn",
        "function",
        "struct",
        "enum",
        "class",
        "interface",
        "type",
        "trait",
        "mod",
        "|",
    ]
    .contains(&w.previous.as_str())
        || (w.next[0] == b':' && w.next[1] != b':')
        || (w.next[0] == b'=' && w.next[1] != b'=' && w.next[1] != b'>')
}
fn valid_name(s: &serena::Symbol) -> bool {
    let name = s.name.as_bytes();
    let min = if ["Function", "Method"].contains(&s.kind.as_str()) {
        8
    } else {
        5
    };
    name.len() >= min
        && (name[0].is_ascii_alphabetic() || name[0] == b'_')
        && name.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_')
}
fn parse_overview(tool: serena::Tool, s: &str) -> Result<Vec<serena::Symbol>, String> {
    match tool {
        serena::Tool::Serena => serena::overview(s),
        serena::Tool::Tocapu => serena::tocapu_overview(s),
    }
}
fn parse_references(tool: serena::Tool, s: &str) -> Result<Lines, String> {
    match tool {
        serena::Tool::Serena => serena::references(s),
        serena::Tool::Tocapu => serena::tocapu_references(s),
    }
}

fn describe(lines: &Lines, sources: &BTreeMap<String, String>) -> Vec<String> {
    lines
        .iter()
        .map(|(file, n)| {
            let line = sources
                .get(file)
                .and_then(|s| s.lines().nth(n.saturating_sub(1)))
                .unwrap_or("");
            format!("{file}:{n}: {}", short(line, 120))
        })
        .collect()
}
pub fn c5(o: &Options) -> Result<(), String> {
    restore(o)?;
    let _restore = Restore(o);
    let (mut c, _) = server(o, 1)?;
    warm(&mut c, o);
    stabilize(&mut c, o);
    let files = files(o)?;
    let mut all_symbols = BTreeMap::<String, usize>::new();
    let mut candidates = Vec::new();
    let mut sources = BTreeMap::new();
    let mut oracle = BTreeMap::<String, Lines>::new();
    let mut occurrences = BTreeMap::<String, Vec<(String, Word)>>::new();
    let mut removed = [0usize; 5];
    let mut refusals = Vec::new();
    for file in &files {
        eprintln!("C5 indexing {file}");
        let text = std::fs::read_to_string(o.dir.join(file)).map_err(|e| format!("{file}: {e}"))?;
        for word in scan(&text) {
            oracle
                .entry(word.name.clone())
                .or_default()
                .insert((file.clone(), word.line));
            occurrences
                .entry(word.name.clone())
                .or_default()
                .push((file.clone(), word));
        }
        sources.insert(file.clone(), text);
        match call(&mut c, "symbols", file, "", "", 9).and_then(|s| parse_overview(o.tool, &s)) {
            Ok(list) => {
                for s in list {
                    *all_symbols.entry(s.name.clone()).or_default() += 1;
                    if s.path.matches('/').count() <= 1
                        && [
                            "Function",
                            "Method",
                            "Struct",
                            "Enum",
                            "Class",
                            "Interface",
                            "Constant",
                            "Variable",
                        ]
                        .contains(&s.kind.as_str())
                    {
                        if valid_name(&s) {
                            candidates.push((file.clone(), s));
                        } else {
                            removed[1] += 1;
                        }
                    }
                }
            }
            Err(e) => refusals.push(format!(
                "{file}\t\toverview\t{}",
                tsv(e.lines().next().unwrap_or("error"))
            )),
        }
    }
    candidates.retain(|(_, s)| {
        if all_symbols.get(&s.name) != Some(&1) {
            removed[0] += 1;
            return false;
        }
        if !oracle.get(&s.name).is_some_and(|x| x.len() >= 2) {
            removed[4] += 1;
            return false;
        }
        if occurrences
            .get(&s.name)
            .is_some_and(|v| v.iter().any(|(_, w)| w.quoted))
        {
            removed[3] += 1;
            return false;
        }
        true
    });
    let mut eligible = Vec::new();
    for (file, sym) in candidates {
        let path = format!("/{}", sym.path);
        let found = match call(&mut c, "find_c5", &file, &path, "", 0) {
            Ok(v) => v,
            Err(e) => {
                refusals.push(format!(
                    "{file}\t{path}\tfind\t{}",
                    tsv(e.lines().next().unwrap_or("error"))
                ));
                continue;
            }
        };
        let Some(expected) = oracle.get(&sym.name) else {
            continue;
        };
        let declaration = match o.tool {
            serena::Tool::Tocapu => serena::tocapu_find(&found).ok(),
            serena::Tool::Serena => one(&found)
                .ok()
                .and_then(|v| v.get("body_location").and_then(|v| v.num_at("start_line")))
                .and_then(|start| {
                    expected
                        .iter()
                        .find(|(f, n)| f == &file && *n > start as usize)
                        .map(|(_, n)| *n)
                }),
        };
        let Some(declaration) = declaration else {
            refusals.push(format!("{file}\t{path}\tdeclaration line not found"));
            continue;
        };
        if occurrences.get(&sym.name).is_some_and(|v| {
            v.iter()
                .any(|(f, w)| (f != &file || w.line != declaration) && binding(w))
        }) {
            removed[2] += 1;
            continue;
        }
        eligible.push((file, sym, declaration));
    }
    let mut candidates = eligible;
    candidates.sort_by(|a, b| (&a.0, &a.1.name).cmp(&(&b.0, &b.1.name)));
    let n = o.count.min(candidates.len());
    let selected: Vec<_> = (0..n)
        .map(|i| {
            let at = if n == 1 {
                candidates.len() / 2
            } else {
                i * (candidates.len() - 1) / (n - 1)
            };
            candidates[at].clone()
        })
        .collect();
    let mut passed = 0;
    let mut failures = Vec::new();
    let mut times = Vec::new();
    let mut cold_candidates = Vec::new();
    for (file, sym, declaration) in selected {
        eprintln!("C5 {file} {}", sym.path);
        let path = format!("/{}", sym.path);
        let mut expected = oracle.get(&sym.name).cloned().unwrap_or_default();
        expected.remove(&(file.clone(), declaration));
        let (result, t) = timed(|| {
            call(&mut c, "references_c5", &file, &path, "", 0)
                .and_then(|s| parse_references(o.tool, &s))
        });
        times.push(t);
        let got = match result {
            // the oracle read only the files under the repo's root: lines elsewhere cannot be judged
            Ok(x) => x
                .into_iter()
                .filter(|(f, _)| sources.contains_key(f))
                .collect(),
            Err(e) => {
                refusals.push(format!(
                    "{file}\t{path}\treferences\t{}",
                    tsv(e.lines().next().unwrap_or("error"))
                ));
                continue;
            }
        };
        if got == expected {
            passed += 1;
        } else {
            let missing: Lines = expected.difference(&got).cloned().collect();
            let extra: Lines = got.difference(&expected).cloned().collect();
            failures.push(format!(
                "{file}\t{path}\tmissing: {}\textra: {}",
                tsv(&describe(&missing, &sources).join(" ; ")),
                tsv(&describe(&extra, &sources).join(" ; "))
            ));
        }
        if cold_candidates.len() < o.cold {
            cold_candidates.push((file, path, got, expected));
        }
    }
    finish(&mut c);
    println!(
        "\n## Cold references\n\n| Symbol | Seconds | Equals loaded | Equals oracle |\n|---|---:|---|---|"
    );
    for (i, (file, path, loaded, expected)) in cold_candidates.iter().enumerate() {
        clean(o)?;
        let (mut client, _) = server(o, i + 2)?;
        let (answer, t) = timed(|| {
            call(&mut client, "references_c5", file, path, "", 0)
                .and_then(|s| parse_references(o.tool, &s))
        });
        match answer {
            Ok(got) => println!(
                "| {file} {path} | {t:.3} | {} | {} |",
                got == *loaded,
                got == *expected
            ),
            Err(e) => {
                println!("| {file} {path} | {t:.3} | error | error |");
                refusals.push(format!(
                    "{file}\t{path}\tcold\t{}",
                    tsv(e.lines().next().unwrap_or("error"))
                ));
            }
        }
        finish(&mut client);
    }
    println!(
        "\nPassed: {passed}; failed: {}; refused: {}; eligible candidates: {}; median references: {} s",
        failures.len(),
        refusals.len(),
        candidates.len(),
        median(&times)
            .map(|x| format!("{x:.3}"))
            .unwrap_or_else(|| "not measured".into())
    );
    println!(
        "Removed: uniqueness {}; name length/shape {}; bindings {}; quotes {}; fewer than two lines {}",
        removed[0], removed[1], removed[2], removed[3], removed[4]
    );
    println!("\n## Failures\n");
    for row in &failures {
        println!("- {}", row.replace('\t', " | "));
    }
    println!("\n## Refusals\n");
    for row in &refusals {
        println!("- {}", row.replace('\t', " | "));
    }
    let rows = failures
        .iter()
        .map(|x| format!("failed\t{x}"))
        .chain(refusals.iter().map(|x| format!("refused\t{x}")))
        .collect::<Vec<_>>();
    write_out(o, &rows)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vue_edit_candidates() {
        assert!(edit_candidate("vue", "script setup/go"));
        assert!(edit_candidate("vue", "script/go/nested"));
        for path in [
            "script",
            "script setup",
            "template",
            "template/go",
            "style/go",
            "go",
        ] {
            assert!(!edit_candidate("vue", path), "{path}");
        }
        assert!(edit_candidate("typescript", "go"));
    }
    #[test]
    fn comments_words_and_quotes() {
        let s = scan("alpha // ignored\n beta /* hidden\n stuff */ alpha 'quoted' https://host\n");
        assert!(
            s.iter()
                .any(|w| w.name == "alpha" && w.line == 1 && !w.quoted)
        );
        assert!(
            s.iter()
                .any(|w| w.name == "beta" && w.line == 2 && !w.quoted)
        );
        assert!(
            s.iter()
                .any(|w| w.name == "alpha" && w.line == 3 && !w.quoted)
        );
        assert!(
            s.iter()
                .any(|w| w.name == "quoted" && w.line == 3 && w.quoted)
        );
        assert!(
            s.iter()
                .any(|w| w.name == "host" && w.line == 3 && !w.quoted)
        );
        assert!(!s.iter().any(|x| x.name == "ignored" || x.name == "hidden"));
    }
    #[test]
    fn full_depth_uniqueness() {
        let symbols = serena::tocapu_overview("x\nstruct Outer 1-5\n  field other 2\n    variable repeated_name 3\nfunction repeated_name 6-8").unwrap();
        assert_eq!(
            symbols.iter().filter(|s| s.name == "repeated_name").count(),
            2
        );
    }
    #[test]
    fn candidate_name_lengths() {
        let mut s = serena::Symbol {
            path: "abcdefg".into(),
            name: "abcdefg".into(),
            kind: "Function".into(),
        };
        assert!(!valid_name(&s));
        s.kind = "Struct".into();
        assert!(valid_name(&s));
    }
    #[test]
    fn declaration_and_binding_context() {
        for text in [
            "let target_name",
            "| target_name",
            "target_name : Type",
            "target_name = value",
        ] {
            let words = scan(text);
            assert!(
                binding(words.iter().find(|w| w.name == "target_name").unwrap()),
                "{text}"
            );
        }
        for text in [
            "target_name::item",
            "target_name == value",
            "target_name => value",
        ] {
            assert!(!binding(&scan(text)[0]), "{text}");
        }
    }
    #[test]
    fn quotes_and_rust_lifetimes() {
        let words = scan(
            "fn f<'a>(x: &'a Thing) { target_name(); let s = \"target_name\"; let c = 'x'; } ",
        );
        let occurrences: Vec<_> = words.iter().filter(|w| w.name == "target_name").collect();
        assert!(!occurrences[0].quoted);
        assert!(occurrences[1].quoted);
    }
    #[test]
    fn medians() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0]), Some(2.5));
    }
}
