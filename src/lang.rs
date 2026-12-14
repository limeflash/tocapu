use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Rust,
    Go,
    TypeScript,
    Python,
}

impl Lang {
    pub const ALL: [Self; 4] = [Self::Rust, Self::Go, Self::TypeScript, Self::Python];
    pub fn from_path(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "rs" => Some(Self::Rust),
            "go" => Some(Self::Go),
            "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => Some(Self::TypeScript),
            "py" | "pyi" => Some(Self::Python),
            _ => None,
        }
    }
    pub fn language_id(self, path: &Path) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Go => "go",
            Self::Python => "python",
            Self::TypeScript => match path.extension().and_then(|e| e.to_str()) {
                Some("tsx") => "typescriptreact",
                Some("jsx") => "javascriptreact",
                Some("js" | "mjs" | "cjs") => "javascript",
                _ => "typescript",
            },
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Go => "go",
            Self::TypeScript => "typescript",
            Self::Python => "python",
        }
    }
    pub fn display(self) -> &'static str {
        match self {
            Self::Rust => "rust-analyzer",
            Self::Go => "gopls",
            Self::TypeScript => "typescript-language-server",
            Self::Python => "basedpyright",
        }
    }
    pub fn markers(self) -> &'static [&'static str] {
        match self {
            Self::Rust => &["Cargo.toml"],
            Self::Go => &["go.work", "go.mod"],
            Self::TypeScript => &["tsconfig.json", "jsconfig.json", "package.json"],
            Self::Python => &[
                "pyproject.toml",
                "pyrightconfig.json",
                "setup.py",
                "setup.cfg",
                "requirements.txt",
            ],
        }
    }
    pub fn limit(self) -> Option<usize> {
        match self {
            Self::Rust => Some(128),
            Self::Go => Some(100),
            _ => None,
        }
    }
}

pub fn config_value(text: &str, key: &str) -> Option<PathBuf> {
    text.lines()
        .filter_map(|line| line.split('#').next()?.split_once('='))
        .find_map(|(k, v)| {
            let v = v.trim().trim_matches('"');
            (k.trim() == key && !v.is_empty()).then(|| PathBuf::from(v))
        })
}
pub fn package_bin(text: &str) -> Option<String> {
    let json = crate::json::parse(text).ok()?;
    let bin = json.get("bin")?;
    bin.as_str()
        .or_else(|| bin.str_at("typescript-language-server"))
        .map(str::to_owned)
}
pub struct ServerCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub tsserver: Option<PathBuf>,
}
fn on_path(exe: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|p| {
        std::env::split_paths(&p)
            .map(|d| d.join(exe))
            .find(|p| p.is_file())
    })
}
fn exe(name: &str) -> String {
    format!("{name}{}", if cfg!(windows) { ".exe" } else { "" })
}
pub fn locate(language: Lang, root: &Path, home: &Path) -> Result<ServerCommand, String> {
    let (key, hint) = match language {
        Lang::Rust => ("rust_analyzer", "rustup component add rust-analyzer"),
        Lang::Go => ("gopls", "go install golang.org/x/tools/gopls@latest"),
        Lang::TypeScript => (
            "typescript_server",
            "npm install -g typescript-language-server typescript",
        ),
        Lang::Python => ("python_server", "uv tool install basedpyright"),
    };
    let configured = std::fs::read_to_string(home.join("config"))
        .ok()
        .and_then(|s| config_value(&s, key));
    let missing = || {
        format!(
            "{} was not found. Install it with: {hint}",
            language.display()
        )
    };
    #[allow(deprecated)]
    let user_home = std::env::home_dir();
    let mut tsserver = None;
    let mut args = Vec::new();
    let program = match language {
        Lang::TypeScript => {
            let package = configured
                .or_else(|| {
                    let mut roots = Vec::new();
                    if cfg!(windows)
                        && let Some(app) = std::env::var_os("APPDATA")
                    {
                        roots.push(PathBuf::from(app).join("npm/node_modules"));
                    }
                    roots.extend([
                        PathBuf::from("/usr/local/lib/node_modules"),
                        PathBuf::from("/opt/homebrew/lib/node_modules"),
                    ]);
                    roots
                        .into_iter()
                        .find(|p| p.is_dir())
                        .map(|p| p.join("typescript-language-server"))
                })
                .ok_or_else(missing)?;
            let bin = std::fs::read_to_string(package.join("package.json"))
                .ok()
                .and_then(|s| package_bin(&s))
                .ok_or_else(missing)?;
            let script = package.join(bin);
            if !script.is_file()
                || script
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("cmd"))
            {
                return Err(missing());
            }
            let sibling = package.join("../typescript/lib/tsserver.js");
            if sibling.is_file() {
                tsserver = Some(sibling);
            }
            args.push(script.to_string_lossy().into_owned());
            args.push("--stdio".into());
            on_path(&exe("node")).ok_or_else(missing)?
        }
        Lang::Rust => configured
            .filter(|p| p.is_file())
            .or_else(|| rust_analyzer(root).ok())
            .ok_or_else(missing)?,
        Lang::Go => configured
            .filter(|p| p.is_file())
            .or_else(|| {
                let name = exe("gopls");
                std::env::var_os("GOBIN")
                    .map(PathBuf::from)
                    .into_iter()
                    .chain(std::env::var_os("GOPATH").map(|p| PathBuf::from(p).join("bin")))
                    .chain(user_home.as_ref().map(|p| p.join("go/bin")))
                    .map(|p| p.join(&name))
                    .find(|p| p.is_file())
                    .or_else(|| on_path(&name))
            })
            .ok_or_else(missing)?,
        Lang::Python => {
            args.push("--stdio".into());
            configured
                .filter(|p| p.is_file())
                .or_else(|| {
                    ["basedpyright-langserver", "pyright-langserver"]
                        .into_iter()
                        .find_map(|n| {
                            let name = exe(n);
                            user_home
                                .as_ref()
                                .map(|p| p.join(".local/bin").join(&name))
                                .filter(|p| p.is_file())
                                .or_else(|| on_path(&name))
                        })
                })
                .ok_or_else(missing)?
        }
    };
    Ok(ServerCommand {
        program,
        args,
        tsserver,
    })
}

pub fn no_window(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    let _ = command;
}

pub fn rust_analyzer(root: &Path) -> Result<PathBuf, String> {
    let mut cmd = Command::new("rustup");
    cmd.args(["which", "rust-analyzer"])
        .current_dir(root)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    no_window(&mut cmd);
    if let Ok(mut child) = cmd.spawn() {
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    if status.success() {
                        use std::io::Read;
                        let mut output = String::new();
                        if let Some(mut stdout) = child.stdout.take() {
                            let _ = stdout.read_to_string(&mut output);
                        }
                        let path = PathBuf::from(output.trim());
                        if path.is_file() {
                            return Ok(path);
                        }
                    }
                    break;
                }
                Ok(None) if start.elapsed() < Duration::from_secs(5) => {
                    std::thread::sleep(Duration::from_millis(20))
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
            }
        }
    }
    let exe = if cfg!(windows) {
        "rust-analyzer.exe"
    } else {
        "rust-analyzer"
    };
    #[allow(deprecated)]
    if let Some(home) = std::env::home_dir() {
        let path = home.join(".cargo").join("bin").join(exe);
        if path.is_file() {
            return Ok(path);
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let path = dir.join(exe);
            if path.is_file() {
                return Ok(path);
            }
        }
    }
    Err("rust-analyzer was not found. Install it with: rustup component add rust-analyzer".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extensions_and_ids() {
        for (ext, lang, id) in [
            ("rs", Lang::Rust, "rust"),
            ("go", Lang::Go, "go"),
            ("ts", Lang::TypeScript, "typescript"),
            ("tsx", Lang::TypeScript, "typescriptreact"),
            ("jsx", Lang::TypeScript, "javascriptreact"),
            ("js", Lang::TypeScript, "javascript"),
            ("mjs", Lang::TypeScript, "javascript"),
            ("cjs", Lang::TypeScript, "javascript"),
            ("mts", Lang::TypeScript, "typescript"),
            ("cts", Lang::TypeScript, "typescript"),
            ("py", Lang::Python, "python"),
            ("pyi", Lang::Python, "python"),
        ] {
            let path = PathBuf::from(format!("file.{ext}"));
            assert_eq!(Lang::from_path(&path), Some(lang));
            assert_eq!(lang.language_id(&path), id);
        }
        assert_eq!(Lang::from_path(Path::new("a.txt")), None);
    }
    #[test]
    fn config_and_package_bins() {
        assert_eq!(
            config_value("# comment\ngopls = /some/path # comment\n", "gopls"),
            Some(PathBuf::from("/some/path"))
        );
        assert_eq!(config_value("other=x", "gopls"), None);
        assert_eq!(
            package_bin(r#"{"bin":"cli.js"}"#).as_deref(),
            Some("cli.js")
        );
        assert_eq!(
            package_bin(r#"{"bin":{"typescript-language-server":"lib/cli.js"}}"#).as_deref(),
            Some("lib/cli.js")
        );
    }
}
