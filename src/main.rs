mod daemon;
#[allow(dead_code)] // §3.4 helpers are tested now and wired by a later step.
mod edit;
#[allow(dead_code)]
mod json;
mod lang;
mod lsp;
mod mcp;
mod tools;

use std::path::PathBuf;

fn main() {
    let mut args = std::env::args_os().skip(1);
    let Some(command) = args.next() else { usage() };
    let mut home = None;
    let mut started = None;
    let mut life = 900;
    let mut detach = false;
    let mut no_daemon = false;
    let mut project = None;
    let mut probe_file = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--no-daemon") if !no_daemon => no_daemon = true,
            Some("--project") if project.is_none() => {
                project = Some(PathBuf::from(args.next().unwrap_or_else(|| usage())))
            }
            Some(value)
                if command == "probe" && !value.starts_with('-') && probe_file.is_none() =>
            {
                probe_file = Some(value.to_string())
            }
            Some("--home") if home.is_none() => {
                home = Some(PathBuf::from(args.next().unwrap_or_else(|| usage())))
            }
            Some("--started-by") if started.is_none() => {
                started = Some(
                    args.next()
                        .unwrap_or_else(|| usage())
                        .into_string()
                        .unwrap_or_else(|_| usage()),
                )
            }
            Some("--life") if life == 900 => {
                life = args
                    .next()
                    .and_then(|s| s.to_str().and_then(|s| s.parse().ok()))
                    .unwrap_or_else(|| usage())
            }
            Some("--detach") if !detach => detach = true,
            _ => usage(),
        }
    }
    #[allow(deprecated)]
    let home = home
        .or_else(|| std::env::var_os("TOCAPU_HOME").map(PathBuf::from))
        .or_else(|| std::env::home_dir().map(|p| p.join(".tocapu")))
        .unwrap_or_else(|| {
            eprintln!("home directory unavailable");
            std::process::exit(1)
        });
    let result = match command.to_str() {
        Some("mcp") if started.is_none() && life == 900 && !detach => {
            mcp::run(home, no_daemon, project)
        }
        Some("probe") if !no_daemon && started.is_none() && life == 900 && !detach => {
            tools::probe(&probe_file.unwrap_or_else(|| usage()), project, home)
        }
        Some("daemon") if detach && started.is_none() && life == 900 => daemon::detach(&home),
        Some("daemon")
            if !detach
                && started
                    .as_deref()
                    .is_none_or(|s| ["wmi", "intermediate", "detach", "direct"].contains(&s)) =>
        {
            daemon::run(&home, started.as_deref().unwrap_or("direct"), life)
        }
        Some("daemon-spawn") if started.is_none() && life == 900 && !detach => {
            daemon::intermediate(&home)
        }
        Some("status") if started.is_none() && life == 900 && !detach => daemon::status(&home),
        Some("stop") if started.is_none() && life == 900 && !detach => daemon::stop(&home),
        _ => usage(),
    };
    if let Err(e) = result {
        if !e.is_empty() {
            eprintln!("{e}");
        }
        std::process::exit(1);
    }
}
fn usage() -> ! {
    eprintln!(
        "Usage: tocapu mcp [--home DIR]\n       tocapu daemon [--home DIR] [--started-by METHOD] [--life SECONDS]\n       tocapu status [--home DIR]\n       tocapu stop [--home DIR]\n       tocapu daemon-spawn --home DIR"
    );
    std::process::exit(2)
}
