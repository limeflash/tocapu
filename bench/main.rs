mod correctness;
mod daemon_cases;
mod edits;
#[allow(dead_code)]
#[path = "../src/json.rs"]
mod json;
mod mcp;
mod proc;
mod serena;
mod tasks;

use std::path::{Path, PathBuf};
use std::process::Command;

struct Repo {
    name: &'static str,
    url: &'static str,
    commit: &'static str,
    lang: &'static str,
    root: &'static str,
    ext: &'static str,
    file: &'static str,
    symbol: &'static str,
}
const REPOS: [Repo; 11] = [
    Repo {
        name: "quipu",
        url: "local",
        commit: "02f564ae6b9817b2250d6748ff0f9a81c52018bf",
        lang: "rust",
        root: "src",
        ext: "rs",
        file: "src/json.rs",
        symbol: "text_of",
    },
    Repo {
        name: "ripgrep",
        url: "https://github.com/BurntSushi/ripgrep",
        commit: "3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f",
        lang: "rust",
        root: "crates",
        ext: "rs",
        file: "crates/searcher/src/lines.rs",
        symbol: "locate",
    },
    Repo {
        name: "zod",
        url: "https://github.com/colinhacks/zod",
        commit: "3202cedf255f9cb1df1b790ae481b8aa04009813",
        lang: "typescript",
        root: "packages/zod/src",
        ext: "ts",
        file: "packages/zod/src/v4/core/util.ts",
        symbol: "joinValues",
    },
    Repo {
        name: "cobra",
        url: "https://github.com/spf13/cobra",
        commit: "27be41434d8149d6d08273b751ec070ad9bf6479",
        lang: "go",
        root: ".",
        ext: "go",
        file: "args.go",
        symbol: "OnlyValidArgs",
    },
    Repo {
        name: "flask",
        url: "https://github.com/pallets/flask",
        commit: "49943b5a94413a530761350f04e896f76e8d620e",
        lang: "python",
        root: "src/flask",
        ext: "py",
        file: "src/flask/helpers.py",
        symbol: "get_flashed_messages",
    },
    Repo {
        name: "sds",
        url: "https://github.com/antirez/sds",
        commit: "5347739b1581fcba74fd5cab1fc21d2aef317d71",
        lang: "c",
        root: ".",
        ext: "c",
        file: "sds.c",
        symbol: "sdsnewlen",
    },
    Repo {
        name: "yaml-cpp",
        url: "https://github.com/jbeder/yaml-cpp",
        commit: "fce6a3c2ead8ac4146e7f6345f8e34b63f989311",
        lang: "cpp",
        root: "src",
        ext: "cpp",
        file: "util/parse.cpp",
        symbol: "parse",
    },
    Repo {
        name: "kotlinx-cli",
        url: "https://github.com/Kotlin/kotlinx-cli",
        commit: "32112b630b3f1e01c2b446173410be895d456e5e",
        lang: "kotlin",
        root: "core/commonMain/src",
        ext: "kt",
        file: "core/commonMain/src/ArgParser.kt",
        symbol: "printWarning",
    },
    Repo {
        name: "swift-argument-parser",
        url: "https://github.com/apple/swift-argument-parser",
        commit: "56a2bc5f22e05cce8d3dfddda6112bd7aca01141",
        lang: "swift",
        root: "Sources/ArgumentParser",
        ext: "swift",
        file: "Sources/ArgumentParser/Validators/UniqueNamesValidator.swift",
        symbol: "UniqueNamesValidator",
    },
    Repo {
        name: "zustand",
        url: "https://github.com/pmndrs/zustand",
        commit: "e76346b36c1e29e4de747996748fda3b22cda6d9",
        lang: "typescript",
        root: "tests",
        ext: "tsx",
        file: "tests/ssr.test.tsx",
        symbol: "Counter",
    },
    Repo {
        name: "vitesse-lite",
        url: "https://github.com/antfu-collective/vitesse-lite",
        commit: "0b352977755e1f7f6399698e308777760409ca71",
        lang: "vue",
        root: "src",
        ext: "vue",
        file: "src/pages/index.vue",
        symbol: "go",
    },
];
struct Options {
    command: String,
    tool: serena::Tool,
    daemon: bool,
    repo: &'static Repo,
    dir: PathBuf,
    home: PathBuf,
    logs: PathBuf,
    file: String,
    symbol: String,
    runs: usize,
    count: usize,
    depth: usize,
    max_files: Option<usize>,
    every: usize,
    cold: usize,
    out: Option<PathBuf>,
    build: Option<String>,
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}
fn restore(o: &Options) -> Result<(), String> {
    git(&o.dir, &["checkout", "-q", "--", "."])?;
    Ok(())
}
fn clean(o: &Options) -> Result<(), String> {
    restore(o)?;
    git(&o.dir, &["clean", "-fdxq"])?;
    Ok(())
}
fn date() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (seconds / 86400) as i64 + 719468;
    let era = days / 146097;
    let doe = days - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}
fn parse() -> Result<Options, String> {
    let mut raw: Vec<_> = std::env::args().skip(1).collect();
    if raw.first().is_some_and(|s| s == "--tool") {
        if raw.len() < 3 {
            return Err("missing command or --tool value".into());
        }
        let command = raw.remove(2);
        raw.insert(0, command);
    }
    let mut args = raw.into_iter();
    let command = args.next().ok_or("missing command")?;
    if ![
        "start", "sessions", "ops", "c1", "c2", "c4", "c4b", "c3", "c5", "c6", "c7", "c8", "c9",
        "c10",
    ]
    .contains(&command.as_str())
    {
        return Err(format!("unknown command {command}"));
    }
    let mut opts = std::collections::BTreeMap::new();
    while let Some(k) = args.next() {
        if !k.starts_with("--") {
            return Err(format!("unexpected argument {k}"));
        }
        let v = args
            .next()
            .ok_or_else(|| format!("missing value for {k}"))?;
        if opts.insert(k.clone(), v).is_some() {
            return Err(format!("duplicate option {k}"));
        }
    }
    let allowed = [
        "--tool",
        "--mode",
        "--repo",
        "--file",
        "--symbol",
        "--runs",
        "--count",
        "--depth",
        "--max-files",
        "--every",
        "--cold",
        "--out",
        "--build",
    ];
    for k in opts.keys() {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("unknown option {k}"));
        }
    }
    let tool = match opts.get("--tool").map(String::as_str).unwrap_or("serena") {
        "serena" => serena::Tool::Serena,
        "tocapu" => serena::Tool::Tocapu,
        _ => return Err("invalid --tool".into()),
    };
    let daemon = match opts.get("--mode").map(String::as_str).unwrap_or("front") {
        "front" => false,
        "daemon" => true,
        _ => return Err("invalid --mode".into()),
    };
    if daemon && matches!(tool, serena::Tool::Serena) {
        return Err("daemon mode requires tocapu".into());
    }
    if ["c7", "c8"].contains(&command.as_str()) && !daemon {
        return Err("c7 and c8 require daemon mode".into());
    }
    if matches!(tool, serena::Tool::Serena) && command == "c4b" {
        return Err("not implemented for Serena".into());
    }
    let name = opts.get("--repo").ok_or("missing --repo")?;
    let repo = REPOS
        .iter()
        .find(|r| r.name == name)
        .ok_or_else(|| format!("unknown repo {name}"))?;
    let number = |key: &str, default: usize| -> Result<usize, String> {
        let n = opts
            .get(key)
            .map(|x| x.parse::<usize>().map_err(|_| format!("invalid {key}")))
            .transpose()?
            .unwrap_or(default);
        if n == 0 && key != "--depth" && key != "--cold" {
            Err(format!("{key} must be positive"))
        } else {
            Ok(n)
        }
    };
    let base = std::env::current_dir()
        .map_err(|e| e.to_string())?
        .join("target/bench");
    let dir = base
        .join("repos")
        .join(repo.name)
        .canonicalize()
        .map(plain)
        .map_err(|e| format!("repository: {e}"))?;
    let home_path = base.join(if daemon {
        "daemon-home"
    } else {
        match tool {
            serena::Tool::Serena => "serena-home",
            serena::Tool::Tocapu => "tocapu-home",
        }
    });
    if matches!(tool, serena::Tool::Tocapu) {
        std::fs::create_dir_all(&home_path).map_err(|e| e.to_string())?;
    }
    if daemon {
        let config = home_path.join("config");
        let source = base.join("tocapu-home/config");
        if !config.exists() && source.is_file() {
            std::fs::copy(source, config).map_err(|e| e.to_string())?;
        }
    }
    let home = home_path
        .canonicalize()
        .map(plain)
        .map_err(|e| format!("tool home: {e}"))?;
    let logs = base.join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
    let head = git(&dir, &["rev-parse", "HEAD"])?;
    if head != repo.commit {
        return Err(format!(
            "{} HEAD is {head}, expected {}",
            repo.name, repo.commit
        ));
    }
    Ok(Options {
        command: command.clone(),
        tool,
        daemon,
        repo,
        dir,
        home,
        logs,
        file: opts
            .get("--file")
            .cloned()
            .unwrap_or_else(|| repo.file.into())
            .replace('\\', "/"),
        symbol: opts
            .get("--symbol")
            .cloned()
            .unwrap_or_else(|| repo.symbol.into()),
        runs: number(
            "--runs",
            if command == "start" {
                3
            } else if command == "c7" {
                10
            } else if command == "c6" || command == "c8" {
                5
            } else {
                20
            },
        )?,
        count: number(
            "--count",
            if command == "sessions" {
                7
            } else if command == "c4" {
                30
            } else {
                50
            },
        )?,
        depth: number("--depth", 2)?,
        max_files: opts
            .get("--max-files")
            .map(|s| {
                s.parse::<usize>()
                    .map_err(|_| "invalid --max-files".to_string())
            })
            .transpose()?,
        every: number("--every", 1)?,
        cold: number("--cold", 3)?,
        out: opts.get("--out").map(PathBuf::from),
        build: opts.get("--build").cloned(),
    })
}
fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
fn run() -> Result<(), String> {
    let o = parse()?;
    println!(
        "# {} — {}\n\nCommit: `{}` · Tool: {} · Date: {} · OS: {} · Language: {} · Source: {}\n",
        o.command,
        o.repo.name,
        o.repo.commit,
        match o.tool {
            serena::Tool::Serena => "Serena",
            serena::Tool::Tocapu => "tocapu",
        },
        date(),
        std::env::consts::OS,
        o.repo.lang,
        o.repo.url
    );
    let _daemon = daemon_cases::DaemonGuard::new(&o);
    match o.command.as_str() {
        "start" => tasks::start(&o),
        "sessions" => tasks::sessions(&o),
        "ops" => tasks::ops(&o),
        "c1" => correctness::c1(&o),
        "c5" => correctness::c5(&o),
        "c7" | "c8" | "c9" => daemon_cases::run(&o),
        "c2" | "c4" | "c4b" | "c3" | "c6" | "c10" => edits::run(&o),
        _ => unreachable!(),
    }
}

/// `canonicalize` gives `\\\\?\\G:\\...` on Windows; node cannot resolve a script under such a path.
fn plain(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(rest) => PathBuf::from(rest),
        None => path,
    }
}
