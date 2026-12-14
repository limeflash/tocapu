use crate::{Options, clean, git, mcp::Client, proc, restore, serena};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

pub(crate) type Lines = BTreeSet<(String, usize)>;
pub(crate) fn call(
    c: &mut Client,
    op: &str,
    file: &str,
    name: &str,
    body: &str,
    depth: usize,
) -> Result<String, String> {
    serena::call(c, c.tool, op, file, name, body, depth)
}
pub(crate) fn server(o: &Options, n: usize) -> Result<(Client, f64), String> {
    let start = Instant::now();
    let mut c = Client::spawn(
        &o.dir,
        &o.home,
        &o.logs
            .join(format!("{}-{}-{n}.stderr.log", o.command, o.repo.name)),
        o.tool,
        o.daemon,
    )?;
    c.initialize()?;
    Ok((c, start.elapsed().as_secs_f64()))
}
pub(crate) fn timed<T>(f: impl FnOnce() -> T) -> (T, f64) {
    let t = Instant::now();
    let r = f();
    (r, t.elapsed().as_secs_f64())
}
pub(crate) fn median(v: &[f64]) -> Option<f64> {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    if v.is_empty() {
        None
    } else if v.len() % 2 == 1 {
        Some(v[v.len() / 2])
    } else {
        Some((v[v.len() / 2 - 1] + v[v.len() / 2]) / 2.0)
    }
}
fn stats(name: &str, v: &[f64]) {
    if let Some(m) = median(v) {
        println!(
            "{name}: median {m:.3} s; worst {:.3} s",
            v.iter().copied().fold(0.0, f64::max)
        );
    }
}
pub(crate) fn short(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
fn snapshot(c: &Client, o: &Options, label: &str) {
    match proc::snapshot() {
        Ok(all) => {
            proc::report(label, &proc::tree(&all, c.pid()));
            if let Some(pid) = crate::daemon_cases::daemon_pid(o) {
                proc::report("Daemon", &proc::tree(&all, pid));
            }
        }
        Err(e) => println!("{label}: snapshot error: {e}"),
    }
}
pub(crate) fn finish(c: &mut Client) {
    println!("Left behind: {:?}", c.shutdown());
}
pub(crate) fn warm(c: &mut Client, o: &Options) {
    for op in ["symbols", "find", "references", "diagnostics"] {
        if let Err(e) = call(c, op, &o.file, &o.symbol, "", 0) {
            eprintln!("warmup {op}: {}", short(&e, 300));
        }
    }
}
pub(crate) fn stabilize(c: &mut Client, o: &Options) {
    let until = Instant::now() + Duration::from_secs(120);
    let mut previous: Option<String> = None;
    loop {
        let answer = call(c, "references", &o.file, &o.symbol, "", 0);
        if let Ok(ref s) = answer {
            if previous.as_ref() == Some(s) {
                return;
            }
            previous = Some(s.clone());
        } else if let Err(e) = answer {
            eprintln!("stabilisation: {}", short(&e, 300));
            previous = None;
        }
        if Instant::now() >= until {
            eprintln!("references did not stabilise in 120 s");
            return;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}
fn working(o: &Options) -> String {
    match git(&o.dir, &["status", "--short"]) {
        Ok(s) => format!("{} status lines", s.lines().count()),
        Err(e) => format!("status error: {e}"),
    }
}
pub(crate) fn diff(o: &Options) -> String {
    match std::process::Command::new("git")
        .args(["diff", "--quiet"])
        .current_dir(&o.dir)
        .status()
    {
        Ok(s) if s.success() => "clean".into(),
        Ok(s) if s.code() == Some(1) => "dirty".into(),
        Ok(s) => format!("error {s}"),
        Err(e) => format!("error {e}"),
    }
}
pub(crate) struct Restore<'a>(pub &'a Options);
impl Drop for Restore<'_> {
    fn drop(&mut self) {
        if let Err(e) = restore(self.0) {
            eprintln!("restore failed: {e}");
        }
    }
}

pub fn start(o: &Options) -> Result<(), String> {
    let (mut a, mut b, mut cold, mut hot) = (vec![], vec![], vec![], vec![]);
    let mut names_printed = false;
    for n in 1..=o.runs {
        eprintln!("start run {n}/{}", o.runs);
        clean(o)?;
        crate::daemon_cases::stop(o);
        let (mut c, m1) = server(o, n)?;
        a.push(m1);
        let (list, raw) = c.request("tools/list", crate::mcp::obj(vec![]))?;
        let tools = list
            .get("result")
            .and_then(|r| r.get("tools"))
            .ok_or("missing tools array")?;
        let array = tools.as_array().ok_or("tools is not an array")?;
        println!(
            "\n## Run {n}\n\nM1 {m1:.3} s; M5 {} tools, {} characters, {raw} raw bytes",
            array.len(),
            crate::json::to_string(tools).chars().count()
        );
        if !names_printed {
            println!(
                "\nTools: {}",
                array
                    .iter()
                    .filter_map(|v| v.str_at("name"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            names_printed = true;
        }
        // The first call comes at once: Serena starts the language server by
        // itself after `initialize`, so any pause here would hide the cold time.
        let (r, t) = timed(|| call(&mut c, "symbols", &o.file, "", "", 0));
        cold.push(t);
        println!(
            "\nM2a {t:.3} s: {}",
            r.as_ref().map(|_| "ok").unwrap_or_else(|e| e)
        );
        snapshot(&c, o, "Memory right after the first call");
        std::thread::sleep(Duration::from_secs(30));
        snapshot(&c, o, "M3 and M4, 30 s after the first call");
        finish(&mut c);
        let (mut c, t) = server(o, n + o.runs)?;
        b.push(t);
        let (r, t2) = timed(|| call(&mut c, "symbols", &o.file, "", "", 0));
        hot.push(t2);
        println!(
            "\nM1 second start {t:.3} s; M2b {t2:.3} s: {}",
            r.as_ref().map(|_| "ok").unwrap_or_else(|e| e)
        );
        finish(&mut c);
    }
    println!("\n## Summary\n");
    stats("M1 cold", &a);
    stats("M1 second", &b);
    stats("M2a", &cold);
    stats("M2b", &hot);
    Ok(())
}

pub fn sessions(o: &Options) -> Result<(), String> {
    clean(o)?;
    let mut clients = Vec::new();
    for n in 1..=o.count {
        eprintln!("session {n}/{}", o.count);
        let (mut c, _) = server(o, n)?;
        if n == 1 {
            snapshot(&c, o, "M3: idle session");
        }
        if let Err(e) = call(&mut c, "symbols", &o.file, "", "", 0) {
            println!("session {n} symbols error: {}", short(&e, 300));
        }
        clients.push(c);
        if n == 1 {
            std::thread::sleep(Duration::from_secs(30));
        }
    }
    std::thread::sleep(Duration::from_secs(30));
    let all = proc::snapshot()?;
    let mut names = BTreeMap::new();
    let mut total = 0;
    for (i, c) in clients.iter().enumerate() {
        let tree = proc::tree(&all, c.pid());
        total += tree.iter().map(|p| p.private).sum::<u64>();
        for p in &tree {
            *names.entry(p.name.clone()).or_insert(0usize) += 1;
        }
        proc::report(&format!("Session {}", i + 1), &tree);
    }
    let front_total = total;
    let mut daemon_total = 0;
    let mut servers_total = 0;
    if let Some(pid) = crate::daemon_cases::daemon_pid(o) {
        let tree = proc::tree(&all, pid);
        proc::report("Daemon tree", &tree);
        for p in &tree {
            if p.pid == pid {
                daemon_total += p.private;
            } else {
                servers_total += p.private;
            }
            *names.entry(p.name.clone()).or_insert(0usize) += 1;
        }
    }
    total += daemon_total + servers_total;
    println!(
        "\nPrivate bytes: fronts {front_total}; daemon {daemon_total}; language servers {servers_total}; all {total}; process counts: {names:?}"
    );
    for c in &mut clients {
        finish(c);
    }
    Ok(())
}

pub fn ops(o: &Options) -> Result<(), String> {
    restore(o)?;
    let _restore = Restore(o);
    let (mut c, _) = server(o, 1)?;
    warm(&mut c, o);
    stabilize(&mut c, o);
    let found = call(&mut c, "find", &o.file, &o.symbol, "", 0).and_then(|s| serena::matches(&s));
    let body = found
        .as_ref()
        .ok()
        .and_then(|v| {
            if v.len() == 1 {
                v[0].str_at("body")
            } else {
                None
            }
        })
        .unwrap_or("")
        .to_owned();
    for op in [
        "symbols",
        "find",
        "references",
        "diagnostics",
        "replace",
        "insert",
        "rename",
    ] {
        let runs = if op == "rename" {
            o.runs + o.runs % 2
        } else {
            o.runs
        };
        let mut times = vec![];
        let mut errors = 0;
        let mut chars = None;
        for i in 0..runs {
            let name = if op == "rename" && i % 2 == 1 {
                format!("{}_tb", o.symbol)
            } else {
                o.symbol.clone()
            };
            let argument = match op {
                "replace" => body.clone(),
                "insert" => "// tocapu-bench\n".into(),
                "rename" if i % 2 == 0 => format!("{}_tb", o.symbol),
                "rename" => o.symbol.clone(),
                _ => String::new(),
            };
            let (r, t) = timed(|| call(&mut c, op, &o.file, &name, &argument, 0));
            times.push(t);
            match r {
                Ok(s) => {
                    if i == 0 {
                        chars = Some(s.chars().count());
                    }
                }
                Err(e) => {
                    errors += 1;
                    println!("{op} run {} error: {}", i + 1, short(&e, 300));
                }
            }
        }
        print!(
            "\n{op}: {errors} errors, first answer characters {:?}; ",
            chars
        );
        stats("time", &times);
        if op == "replace" || op == "rename" {
            println!("{}; git diff {}", working(o), diff(o));
        }
        if op == "insert" {
            restore(o)?;
        }
    }
    finish(&mut c);
    Ok(())
}
