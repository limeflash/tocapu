use crate::{
    Options, clean, restore, serena,
    tasks::{self, Lines, Restore, call, finish, median, server, short, stabilize, timed, warm},
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;

fn files(o: &Options) -> Result<Vec<String>, String> {
    fn walk(base: &Path, dir: &Path, ext: &str, out: &mut Vec<String>) -> Result<(), String> {
        for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if ["node_modules", "target", ".git", ".serena"].contains(&name.as_ref()) {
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
fn one(text: &str) -> Result<crate::json::Value, String> {
    let matches = serena::matches(text)?;
    if matches.len() != 1 {
        return Err(format!("ambiguous/not found: {} matches", matches.len()));
    }
    matches.into_iter().next().ok_or_else(|| "not found".into())
}
fn write_out(o: &Options, rows: &[String]) -> Result<(), String> {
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
            .and_then(|s| serena::overview(&s))
        {
            Ok(v) => v,
            Err(e) => {
                refused.push(format!("{file}\t\toverview\t{}", tsv(&e)));
                continue;
            }
        };
        for sym in list {
            let index = symbols;
            symbols += 1;
            if index % o.every != 0 {
                continue;
            }
            let path = format!("/{}", sym.path);
            let result = call(&mut c, "find", file, &path, "", 0).and_then(|s| one(&s));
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
fn scan(text: &str) -> Vec<(String, usize, bool)> {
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
            quotes[q] += 1;
            i += 1;
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            i += 1;
            while i < clean.len() && (clean[i].is_ascii_alphanumeric() || clean[i] == b'_') {
                i += 1;
            }
            result.push((
                String::from_utf8_lossy(&clean[start..i]).into_owned(),
                line,
                quotes.iter().any(|q| q % 2 == 1),
            ));
        } else {
            i += 1;
        }
    }
    result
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
    let mut quoted = BTreeSet::new();
    let mut refusals = Vec::new();
    for file in &files {
        eprintln!("C5 indexing {file}");
        let text = std::fs::read_to_string(o.dir.join(file)).map_err(|e| format!("{file}: {e}"))?;
        for (word, line, in_quote) in scan(&text) {
            oracle
                .entry(word.clone())
                .or_default()
                .insert((file.clone(), line));
            if in_quote {
                quoted.insert(word);
            }
        }
        sources.insert(file.clone(), text);
        match call(&mut c, "symbols", file, "", "", 1).and_then(|s| serena::overview(&s)) {
            Ok(list) => {
                for s in list {
                    *all_symbols.entry(s.name.clone()).or_default() += 1;
                    let name = s.name.as_bytes();
                    if [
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
                        && name.len() >= 5
                        && (name[0].is_ascii_alphabetic() || name[0] == b'_')
                        && name.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_')
                    {
                        candidates.push((file.clone(), s));
                    }
                }
            }
            Err(e) => refusals.push(format!("{file}\t\toverview\t{}", tsv(&e))),
        }
    }
    candidates.retain(|(_, s)| {
        all_symbols.get(&s.name) == Some(&1)
            && oracle.get(&s.name).is_some_and(|x| x.len() >= 2)
            && !quoted.contains(&s.name)
    });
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
    for (file, sym) in selected {
        eprintln!("C5 {file} {}", sym.path);
        let path = format!("/{}", sym.path);
        let found = match call(&mut c, "find", &file, &path, "", 0).and_then(|s| one(&s)) {
            Ok(v) => v,
            Err(e) => {
                refusals.push(format!("{file}\t{path}\tfind\t{}", tsv(&e)));
                continue;
            }
        };
        let Some(start) = found
            .get("body_location")
            .and_then(|v| v.num_at("start_line"))
        else {
            refusals.push(format!("{file}\t{path}\tmissing location"));
            continue;
        };
        let Some(mut expected) = oracle.get(&sym.name).cloned() else {
            refusals.push(format!("{file}\t{path}\tmissing oracle"));
            continue;
        };
        let declaration = expected
            .iter()
            .filter(|(f, n)| f == &file && *n > start as usize)
            .map(|(_, n)| *n)
            .next();
        let Some(declaration) = declaration else {
            refusals.push(format!("{file}\t{path}\tdeclaration line not found"));
            continue;
        };
        expected.remove(&(file.clone(), declaration));
        let (result, t) = timed(|| {
            call(&mut c, "references", &file, &path, "", 0).and_then(|s| serena::references(&s))
        });
        times.push(t);
        let got = match result {
            Ok(x) => x,
            Err(e) => {
                refusals.push(format!("{file}\t{path}\treferences\t{}", tsv(&e)));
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
            call(&mut client, "references", file, path, "", 0).and_then(|s| serena::references(&s))
        });
        match answer {
            Ok(got) => println!(
                "| {file} {path} | {t:.3} | {} | {} |",
                got == *loaded,
                got == *expected
            ),
            Err(e) => {
                println!("| {file} {path} | {t:.3} | error | error |");
                refusals.push(format!("{file}\t{path}\tcold\t{}", tsv(&e)));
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
    fn comments_words_and_quotes() {
        let s = scan("alpha // ignored\n beta /* hidden\n stuff */ alpha 'quoted' https://host\n");
        assert!(s.contains(&("alpha".into(), 1, false)));
        assert!(s.contains(&("beta".into(), 2, false)));
        assert!(s.contains(&("alpha".into(), 3, false)));
        assert!(s.contains(&("quoted".into(), 3, true)));
        assert!(s.contains(&("host".into(), 3, false)));
        assert!(!s.iter().any(|x| x.0 == "ignored" || x.0 == "hidden"));
    }
    #[test]
    fn medians() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0]), Some(2.5));
    }
}
