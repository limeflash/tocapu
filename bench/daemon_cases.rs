use crate::{Options, edits, mcp::Client, proc, restore, tasks};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Barrier},
    time::Duration,
};

fn exe() -> PathBuf {
    Path::new("target/release").join(if cfg!(windows) {
        "tocapu.exe"
    } else {
        "tocapu"
    })
}
pub(crate) fn stop(o: &Options) {
    if o.daemon {
        let _ = Command::new(exe())
            .arg("stop")
            .arg("--home")
            .arg(&o.home)
            .output();
    }
}
pub(crate) struct DaemonGuard<'a>(&'a Options);
impl<'a> DaemonGuard<'a> {
    pub(crate) fn new(o: &'a Options) -> Self {
        stop(o);
        Self(o)
    }
}
impl Drop for DaemonGuard<'_> {
    fn drop(&mut self) {
        stop(self.0);
    }
}
fn parse_pid(s: &str) -> Option<u32> {
    s.lines().find_map(|line| {
        let (key, value) = line.trim().split_once('=')?;
        if key.trim() == "pid" {
            value.trim().parse().ok()
        } else {
            None
        }
    })
}
pub(crate) fn daemon_pid(o: &Options) -> Option<u32> {
    if !o.daemon {
        return None;
    }
    let out = Command::new(exe())
        .arg("status")
        .arg("--home")
        .arg(&o.home)
        .output()
        .ok()?;
    parse_pid(&String::from_utf8_lossy(&out.stdout))
}
fn find(c: &mut Client, o: &Options, name: &str) -> Result<edits::Found, String> {
    edits::call(c, "find", &o.file, name, "", None).and_then(|s| edits::found(&s))
}
fn choose(c: &mut Client, o: &Options) -> Result<(String, String), String> {
    let mut names = Vec::new();
    for (_, sym) in edits::candidates(c, o, true, false)? {
        let name = format!("/{}", sym.path);
        if let Ok(f) = find(c, o, &name)
            && edits::add_statement(o.repo.lang, &f.text, false).is_some()
        {
            names.push(name);
        }
    }
    if names.len() < 2 {
        return Err("need two functions with body openers".into());
    }
    Ok((names[0].clone(), names[names.len() - 1].clone()))
}
fn expected(before: &[u8], insertions: &[(usize, String)]) -> Result<Vec<u8>, String> {
    let lines: Vec<_> = before.split_inclusive(|b| *b == b'\n').collect();
    let mut edits = insertions.to_vec();
    edits.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut out = before.to_vec();
    for (index, text) in edits {
        if index == 0 || index > lines.len() {
            return Err("invalid insertion index".into());
        }
        let pos: usize = lines[..index].iter().map(|x| x.len()).sum();
        let end = if lines[index - 1].ends_with(b"\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        out.splice(pos..pos, format!("{text}{end}").bytes());
    }
    Ok(out)
}
fn first(r: &Result<String, String>) -> &str {
    match r {
        Ok(s) | Err(s) => s.lines().next().unwrap_or(""),
    }
}
type TimedAnswer = (Result<String, String>, f64);
fn pair(
    a: &mut Client,
    b: &mut Client,
    o: &Options,
    x: (&str, &edits::Found, &str),
    y: (&str, &edits::Found, &str),
) -> (TimedAnswer, TimedAnswer) {
    let barrier = Arc::new(Barrier::new(2));
    std::thread::scope(|scope| {
        let gate = barrier.clone();
        let one = scope.spawn(move || {
            gate.wait();
            tasks::timed(|| edits::call(a, "replace", &o.file, x.0, x.2, None))
        });
        barrier.wait();
        let two = tasks::timed(|| edits::call(b, "replace", &o.file, y.0, y.2, None));
        (one.join().expect("replace thread"), two)
    })
}
fn c7(o: &Options) -> Result<(), String> {
    restore(o)?;
    let _restore = tasks::Restore(o);
    let (mut a, _) = tasks::server(o, 1)?;
    let (name_a, name_b) = choose(&mut a, o)?;
    let mut times = [Vec::new(), Vec::new()];
    let mut passed = [0, 0];
    for round in 0..o.runs {
        // New sessions every round: a session that was once shown a text has seen it for good,
        // so reused sessions would rightly be allowed what this round must see refused.
        let (mut a, _) = tasks::server(o, 3 + 2 * round)?;
        let (mut b, _) = tasks::server(o, 4 + 2 * round)?;
        for part in 0..2 {
            restore(o)?;
            let before = std::fs::read(o.dir.join(&o.file)).map_err(|e| e.to_string())?;
            let fa = find(&mut a, o, &name_a)?;
            let fb = find(&mut b, o, if part == 0 { &name_b } else { &name_a })?;
            if part == 0 {
                find(&mut a, o, &name_b)?;
                find(&mut b, o, &name_a)?;
            }
            let (ta, oa, ia) =
                edits::add_statement(o.repo.lang, &fa.text, false).ok_or("missing opener")?;
            let (tb, ob, ib) =
                edits::add_statement(o.repo.lang, &fb.text, part == 1).ok_or("missing opener")?;
            let ((ra, sa), (rb, sb)) = pair(
                &mut a,
                &mut b,
                o,
                (&name_a, &fa, &ta),
                (if part == 0 { &name_b } else { &name_a }, &fb, &tb),
            );
            times[part].extend([sa, sb]);
            let after = std::fs::read(o.dir.join(&o.file)).map_err(|e| e.to_string())?;
            let valid = if part == 0 {
                ra.is_ok()
                    && rb.is_ok()
                    && after
                        == expected(
                            &before,
                            &[(fa.start + oa, ia.clone()), (fb.start + ob, ib.clone())],
                        )?
            } else {
                let (winner, loser, f, op, inserted) = if ra.is_ok() {
                    (&ra, &rb, &fa, oa, &ia)
                } else {
                    (&rb, &ra, &fb, ob, &ib)
                };
                winner.is_ok()
                    && loser.as_ref().is_err_and(|e| {
                        e.starts_with("not replaced:")
                            && e.split_once("<<<")
                                .and_then(|(_, s)| s.split_once(">>>"))
                                .is_some_and(|(s, _)| s.contains(inserted.trim()))
                    })
                    && after == expected(&before, &[(f.start + op, inserted.clone())])?
            };
            if valid {
                passed[part] += 1;
            } else {
                println!(
                    "C7 {} round {} failed: answers/file did not meet oracle; A: {}; B: {}",
                    if part == 0 { "different" } else { "same" },
                    round + 1,
                    first(&ra),
                    first(&rb)
                );
            }
        }
        let _ = a.shutdown();
        let _ = b.shutdown();
    }
    for part in 0..2 {
        println!(
            "C7 {}: passed {}; failed {}; median call {:?} s",
            if part == 0 { "different" } else { "same" },
            passed[part],
            o.runs - passed[part],
            tasks::median(&times[part])
        );
    }
    Ok(())
}
fn kill_tree(o: &Options, include_root: bool) -> Result<u32, String> {
    let pid = daemon_pid(o).ok_or("daemon pid unavailable")?;
    let all = proc::snapshot()?;
    let tree = proc::tree(&all, pid);
    for p in tree.iter().rev().filter(|p| include_root || p.pid != pid) {
        proc::kill(p.pid);
    }
    Ok(pid)
}
fn c8(o: &Options) -> Result<(), String> {
    restore(o)?;
    let _restore = tasks::Restore(o);
    let (mut c, _) = tasks::server(o, 1)?;
    let (name, _) = choose(&mut c, o)?;
    let mut a = 0;
    let mut b = 0;
    for round in 0..o.runs {
        tasks::call(&mut c, "symbols", &o.file, "", "", 0)?;
        kill_tree(o, false)?;
        let mut good = true;
        let mut success = false;
        for attempt in 0..6 {
            if attempt > 0 {
                std::thread::sleep(Duration::from_secs(1));
            }
            match tasks::call(&mut c, "symbols", &o.file, "", "", 0) {
                Ok(_) => {
                    success = true;
                    break;
                }
                Err(e) => {
                    if !e.contains("call again") {
                        good = false;
                        println!("C8a round {}: {e}", round + 1);
                    }
                }
            }
        }
        if good && success {
            a += 1;
        } else {
            println!("C8a round {} failed: recovery={success}", round + 1);
        }
        let old = kill_tree(o, true)?;
        let result = tasks::call(&mut c, "symbols", &o.file, "", "", 0);
        if result.is_ok() && daemon_pid(o).is_some_and(|p| p != old) {
            b += 1;
        } else {
            println!("C8b round {} failed: {}", round + 1, first(&result));
        }
    }
    println!(
        "C8a passed {a}; failed {}; C8b passed {b}; failed {}",
        o.runs - a,
        o.runs - b
    );
    let mut combinations = [[0usize; 2]; 2];
    let mut failures = 0;
    for round in 0..20 {
        restore(o)?;
        let before = std::fs::read(o.dir.join(&o.file)).map_err(|e| e.to_string())?;
        let f = find(&mut c, o, &name)?;
        let (text, op, inserted) =
            edits::add_statement(o.repo.lang, &f.text, false).ok_or("missing opener")?;
        let old_pid = daemon_pid(o).ok_or("daemon pid unavailable")?;
        let tree = proc::tree(&proc::snapshot()?, old_pid);
        let result = std::thread::scope(|scope| {
            let t = scope
                .spawn(|| edits::call(&mut c, "replace", &o.file, &name, &text, Some(f.name_line)));
            std::thread::sleep(Duration::from_millis(round * 2));
            proc::kill(old_pid);
            for p in tree.iter().filter(|p| p.pid != old_pid) {
                proc::kill(p.pid);
            }
            t.join().expect("replace thread")
        });
        let after = std::fs::read(o.dir.join(&o.file)).map_err(|e| e.to_string())?;
        let changed = after == expected(&before, &[(f.start + op, inserted)])?;
        let unchanged = after == before;
        if !changed && !unchanged || result.is_ok() && !changed {
            failures += 1;
            println!("C8c round {} failed: {}", round + 1, first(&result));
        }
        if changed || unchanged {
            combinations[usize::from(result.is_ok())][usize::from(changed)] += 1;
        }
    }
    println!(
        "C8c passed {}; failed {failures}; error/unchanged {}, error/changed {}, success/unchanged {}, success/changed {}",
        20 - failures,
        combinations[0][0],
        combinations[0][1],
        combinations[1][0],
        combinations[1][1]
    );
    disk(o, &mut c, &name)?;
    println!("C8e: not run (needs a process suspend call)");
    Ok(())
}
#[cfg(windows)]
fn disk(o: &Options, c: &mut Client, name: &str) -> Result<(), String> {
    use std::os::windows::fs::OpenOptionsExt;
    let mut passed = 0;
    for round in 0..o.runs {
        restore(o)?;
        let path = o.dir.join(&o.file);
        let before = std::fs::read(&path).map_err(|e| e.to_string())?;
        let handle = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&path)
            .map_err(|e| e.to_string())?;
        let f = find(c, o, name)?;
        let (text, op, inserted) =
            edits::add_statement(o.repo.lang, &f.text, false).ok_or("missing opener")?;
        let blocked = edits::call(c, "replace", &o.file, name, &text, Some(f.name_line));
        let unchanged = std::fs::read(&path).map_err(|e| e.to_string())? == before;
        let no_temp = std::fs::read_dir(path.parent().ok_or("missing parent")?)
            .map_err(|e| e.to_string())?
            .all(|e| e.is_ok_and(|e| !e.file_name().to_string_lossy().contains(".tocapu-")));
        drop(handle);
        let retry = edits::call(c, "replace", &o.file, name, &text, Some(f.name_line));
        let after = std::fs::read(&path).map_err(|e| e.to_string())?;
        if blocked.is_err()
            && unchanged
            && no_temp
            && retry.is_ok()
            && edits::check_replace(&before, &after, &f, op, &inserted).is_ok()
        {
            passed += 1;
        } else {
            println!(
                "C8d round {} failed: blocked {}; retry {}; unchanged {unchanged}; no temp {no_temp}",
                round + 1,
                first(&blocked),
                first(&retry)
            );
        }
    }
    println!("C8d passed {passed}; failed {}", o.runs - passed);
    Ok(())
}
#[cfg(not(windows))]
fn disk(_: &Options, _: &mut Client, _: &str) -> Result<(), String> {
    println!("C8d: not run (Windows only)");
    Ok(())
}
struct Outside {
    dir: PathBuf,
    link: PathBuf,
    linked: bool,
}
impl Drop for Outside {
    fn drop(&mut self) {
        #[cfg(windows)]
        if self.linked {
            let _ = Command::new("cmd")
                .args(["/c", "rmdir"])
                .arg(&self.link)
                .output();
        }
        #[cfg(unix)]
        if self.linked {
            let _ = std::fs::remove_file(&self.link);
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
fn c9(o: &Options) -> Result<(), String> {
    restore(o)?;
    let _restore = tasks::Restore(o);
    let parent = o.dir.parent().ok_or("repository has no parent")?;
    let dirname = format!("tocapu-outside-{}", std::process::id());
    let dir = parent.join(&dirname);
    let link = o.dir.join("tocapu-link");
    if dir.exists() || std::fs::symlink_metadata(&link).is_ok() {
        return Err("outside directory or link already exists".into());
    }
    std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let mut guard = Outside {
        dir: dir.clone(),
        link: link.clone(),
        linked: false,
    };
    let ext = Path::new(&o.file)
        .extension()
        .ok_or("file has no extension")?
        .to_string_lossy();
    let filename = format!("outside.{ext}");
    let outside = dir.join(&filename);
    std::fs::copy(o.dir.join(&o.file), &outside).map_err(|e| e.to_string())?;
    let before = std::fs::read(&outside).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    {
        let status = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(&dir)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("junction creation failed".into());
        }
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(&dir, &link).map_err(|e| e.to_string())?;
    guard.linked = true;
    let mut paths = vec![
        format!("../{dirname}/{filename}"),
        outside.to_string_lossy().into_owned(),
        format!("tocapu-link/{filename}"),
    ];
    if cfg!(windows) {
        paths.push(format!("{}:stream", o.file));
    }
    let (mut c, _) = tasks::server(o, 1)?;
    for path in paths {
        let mut answers = Vec::new();
        for op in ["symbols", "find", "replace"] {
            answers.push(tasks::call(
                &mut c,
                op,
                &path,
                &o.symbol,
                if op == "replace" { "x" } else { "" },
                0,
            ));
        }
        let unchanged = std::fs::read(&outside).map_err(|e| e.to_string())? == before;
        let ok = answers.iter().all(Result::is_err) && unchanged;
        println!(
            "C9 {path}: {} (outside unchanged: {unchanged}); answers: {}",
            if ok { "passed" } else { "failed" },
            answers.iter().map(first).collect::<Vec<_>>().join(" | ")
        );
    }
    println!(
        "second account connecting to the pipe: not run (needs a second Windows account)\nrename touching a dependency directory: not run"
    );
    Ok(())
}
pub(crate) fn run(o: &Options) -> Result<(), String> {
    match o.command.as_str() {
        "c7" => c7(o),
        "c8" => c8(o),
        "c9" => c9(o),
        _ => unreachable!(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_pid() {
        assert_eq!(parse_pid("build = x\npid = 123\nsessions:\n"), Some(123));
        assert_eq!(parse_pid("no daemon"), None);
        assert_eq!(parse_pid("otherpid = 4\npid = bad"), None);
    }
    #[test]
    fn expected_two_insertions() {
        assert_eq!(
            expected(b"a\r\nb\r\nc\r\n", &[(1, "x".into()), (3, "y".into())]).unwrap(),
            b"a\r\nx\r\nb\r\nc\r\ny\r\n"
        );
        assert!(expected(b"a\n", &[(0, "x".into())]).is_err());
    }
}
