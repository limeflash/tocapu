use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Rust,
    Go,
    TypeScript,
    Vue,
    Python,
    Cpp,
    Kotlin,
    Swift,
}

impl Lang {
    pub const ALL: [Self; 8] = [
        Self::Rust,
        Self::Go,
        Self::TypeScript,
        Self::Vue,
        Self::Python,
        Self::Cpp,
        Self::Kotlin,
        Self::Swift,
    ];
    pub fn from_path(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "rs" => Some(Self::Rust),
            "go" => Some(Self::Go),
            "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => Some(Self::TypeScript),
            "vue" => Some(Self::Vue),
            "py" | "pyi" => Some(Self::Python),
            "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => Some(Self::Cpp),
            "kt" | "kts" => Some(Self::Kotlin),
            "swift" => Some(Self::Swift),
            _ => None,
        }
    }
    pub fn language_id(self, path: &Path) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Go => "go",
            Self::Python => "python",
            Self::Cpp => {
                if path.extension().is_some_and(|e| e == "c") {
                    "c"
                } else {
                    "cpp"
                }
            }
            Self::Kotlin => "kotlin",
            Self::Swift => "swift",
            Self::Vue => "vue",
            Self::TypeScript => match path.extension().and_then(|e| e.to_str()) {
                Some("vue") => "vue",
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
            Self::Vue => "vue",
            Self::Python => "python",
            Self::Cpp => "cpp",
            Self::Kotlin => "kotlin",
            Self::Swift => "swift",
        }
    }
    pub fn display(self) -> &'static str {
        match self {
            Self::Rust => "rust-analyzer",
            Self::Go => "gopls",
            Self::TypeScript => "typescript-language-server",
            Self::Vue => "vue-language-server",
            Self::Python => "basedpyright",
            Self::Cpp => "clangd",
            Self::Kotlin => "kotlin-lsp",
            Self::Swift => "sourcekit-lsp",
        }
    }
    pub fn markers(self) -> &'static [&'static str] {
        match self {
            Self::Rust => &["Cargo.toml"],
            Self::Go => &["go.work", "go.mod"],
            Self::TypeScript | Self::Vue => &["tsconfig.json", "jsconfig.json", "package.json"],
            Self::Python => &[
                "pyproject.toml",
                "pyrightconfig.json",
                "setup.py",
                "setup.cfg",
                "requirements.txt",
            ],
            Self::Cpp => &[
                "compile_commands.json",
                "compile_flags.txt",
                ".clangd",
                "CMakeLists.txt",
                "meson.build",
                "Makefile",
            ],
            Self::Kotlin => &[
                "settings.gradle.kts",
                "settings.gradle",
                "build.gradle.kts",
                "build.gradle",
                "pom.xml",
            ],
            Self::Swift => &["Package.swift"],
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
fn node_root(node: &Path, windows: bool) -> Option<PathBuf> {
    let dir = node.parent()?;
    Some(if windows {
        dir.join("node_modules")
    } else {
        dir.join("../lib/node_modules")
    })
}
fn global_roots() -> Vec<PathBuf> {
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
    if let Some(root) = on_path(&exe("node"))
        .and_then(|p| std::fs::canonicalize(p).ok())
        .and_then(|p| node_root(&p, cfg!(windows)))
    {
        roots.push(root);
    }
    roots
}
pub fn vue_package(home: &Path) -> Option<PathBuf> {
    let configured = std::fs::read_to_string(home.join("config"))
        .ok()
        .and_then(|s| config_value(&s, "vue_server"));
    configured
        .or_else(|| {
            global_roots()
                .into_iter()
                .map(|p| p.join("@vue/language-server"))
                .find(|p| p.join("bin/vue-language-server.js").is_file())
        })
        .filter(|p| p.join("bin/vue-language-server.js").is_file())
}
#[cfg(target_os = "macos")]
fn xcrun_find(name: &str) -> Option<PathBuf> {
    let output = Command::new("xcrun").args(["--find", name]).output().ok()?;
    let path = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    (output.status.success() && path.is_file()).then_some(path)
}
#[cfg(not(target_os = "macos"))]
fn xcrun_find(_name: &str) -> Option<PathBuf> {
    None
}
pub fn locate(language: Lang, root: &Path, home: &Path) -> Result<ServerCommand, String> {
    let (key, hint) = match language {
        Lang::Rust => ("rust_analyzer", "rustup component add rust-analyzer"),
        Lang::Go => ("gopls", "go install golang.org/x/tools/gopls@latest"),
        Lang::TypeScript => (
            "typescript_server",
            "npm install -g typescript-language-server typescript@6",
        ),
        Lang::Vue => ("vue_server", "npm install -g @vue/language-server"),
        Lang::Python => ("python_server", "uv tool install basedpyright"),
        Lang::Cpp => (
            "clangd",
            "install LLVM (winget install LLVM.LLVM, brew install llvm)",
        ),
        Lang::Kotlin => (
            "kotlin_server",
            "brew install JetBrains/utils/kotlin-lsp, or download it from github.com/Kotlin/kotlin-lsp",
        ),
        Lang::Swift => (
            "sourcekit_lsp",
            "install the Swift toolchain (swift.org/install)",
        ),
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
        Lang::Cpp | Lang::Swift | Lang::Kotlin => {
            let name = match language {
                Lang::Cpp => exe("clangd"),
                Lang::Swift => exe("sourcekit-lsp"),
                _ => {
                    args.push("--stdio".into());
                    if cfg!(windows) {
                        "kotlin-lsp.cmd".into()
                    } else {
                        "kotlin-lsp".into()
                    }
                }
            };
            configured
                .filter(|p| p.is_file())
                .or_else(|| on_path(&name))
                .or_else(|| {
                    (language != Lang::Kotlin)
                        .then(|| xcrun_find(&name))
                        .flatten()
                })
                .ok_or_else(missing)?
        }
        Lang::Vue => {
            let ts = locate(Lang::TypeScript, root, home)?;
            tsserver = ts.tsserver;
            if tsserver.is_none() {
                return Err("TypeScript's tsserver was not found (TypeScript 7 ships none). Install it with: npm install -g typescript-language-server typescript@6".into());
            }
            let package = vue_package(home).ok_or_else(missing)?;
            args.push(
                package
                    .join("bin/vue-language-server.js")
                    .to_string_lossy()
                    .into_owned(),
            );
            args.push("--stdio".into());
            on_path(&exe("node")).ok_or_else(missing)?
        }
        Lang::TypeScript => {
            let package = configured
                .or_else(|| {
                    global_roots()
                        .into_iter()
                        .map(|p| p.join("typescript-language-server"))
                        .find(|p| p.join("package.json").is_file())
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
            ("vue", Lang::Vue, "vue"),
            ("tsx", Lang::TypeScript, "typescriptreact"),
            ("jsx", Lang::TypeScript, "javascriptreact"),
            ("js", Lang::TypeScript, "javascript"),
            ("mjs", Lang::TypeScript, "javascript"),
            ("cjs", Lang::TypeScript, "javascript"),
            ("mts", Lang::TypeScript, "typescript"),
            ("cts", Lang::TypeScript, "typescript"),
            ("py", Lang::Python, "python"),
            ("pyi", Lang::Python, "python"),
            ("c", Lang::Cpp, "c"),
            ("h", Lang::Cpp, "cpp"),
            ("cc", Lang::Cpp, "cpp"),
            ("cpp", Lang::Cpp, "cpp"),
            ("cxx", Lang::Cpp, "cpp"),
            ("hpp", Lang::Cpp, "cpp"),
            ("hh", Lang::Cpp, "cpp"),
            ("hxx", Lang::Cpp, "cpp"),
            ("kt", Lang::Kotlin, "kotlin"),
            ("kts", Lang::Kotlin, "kotlin"),
            ("swift", Lang::Swift, "swift"),
        ] {
            let path = PathBuf::from(format!("file.{ext}"));
            assert_eq!(Lang::from_path(&path), Some(lang));
            assert_eq!(lang.language_id(&path), id);
        }
        assert_eq!(Lang::from_path(Path::new("a.txt")), None);
        assert_eq!(Lang::TypeScript.language_id(Path::new("a.vue")), "vue");
    }
    #[test]
    fn node_global_root() {
        assert_eq!(
            node_root(Path::new("/opt/node/bin/node"), false),
            Some(PathBuf::from("/opt/node/bin/../lib/node_modules"))
        );
        assert_eq!(
            node_root(Path::new("/node/node.exe"), true),
            Some(PathBuf::from("/node/node_modules"))
        );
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
