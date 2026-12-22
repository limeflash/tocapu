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
/// A `true` or `false` in the user's config.
pub fn config_flag(home: &Path, key: &str) -> Option<bool> {
    let text = std::fs::read_to_string(home.join("config")).ok()?;
    match config_value(&text, key)?.to_str()? {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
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
/// An empty or relative entry of PATH means the current directory, which is a project here: a
/// program that lies in a repository must not be started because of its name.
fn on_path(exe: &str) -> Option<PathBuf> {
    in_dirs(&std::env::var_os("PATH")?, exe).next()
}
fn in_dirs(dirs: &std::ffi::OsStr, exe: &str) -> impl Iterator<Item = PathBuf> {
    std::env::split_paths(dirs)
        .filter(|d| d.is_absolute())
        .map(move |d| d.join(exe))
        .filter(|p| p.is_file())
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
    let output = Command::new(on_path("xcrun")?)
        .args(["--find", name])
        .output()
        .ok()?;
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
            // Without a path the server takes the project's own TypeScript, which is code from the
            // repository.
            let use_project = config_flag(home, "typescript.use_project") == Some(true);
            let own = use_project.then(|| root.join("node_modules"));
            tsserver = [package.join(".."), package.join("node_modules")]
                .into_iter()
                .chain(own)
                .map(|modules| modules.join("typescript/lib/tsserver.js"))
                .find(|p| p.is_file());
            if tsserver.is_none() && !use_project {
                return Err(format!(
                    "no tsserver.js beside {} (TypeScript 7 ships none). Install it with: npm install -g typescript@6; or, for projects you trust, write `typescript.use_project = true` in {} to run the TypeScript each project brings",
                    package.display(),
                    home.join("config").display()
                ));
            }
            args.push(script.to_string_lossy().into_owned());
            args.push("--stdio".into());
            on_path(&exe("node")).ok_or_else(missing)?
        }
        Lang::Rust => match configured.filter(|p| p.is_file()) {
            Some(program) => program,
            None => rust_analyzer(root)?,
        },
        Lang::Go => configured
            .filter(|p| p.is_file())
            .or_else(|| {
                let name = exe("gopls");
                std::env::var_os("GOBIN")
                    .map(PathBuf::from)
                    .into_iter()
                    .chain(std::env::var_os("GOPATH").map(|p| PathBuf::from(p).join("bin")))
                    .chain(user_home.as_ref().map(|p| p.join("go/bin")))
                    .filter(|p| p.is_absolute())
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

/// Whether a program belongs to the repository that `root` is in.
fn in_repository(program: &Path, root: &Path) -> bool {
    let Ok(root) = std::fs::canonicalize(root) else {
        return true;
    };
    let repository = root
        .ancestors()
        .find(|p| p.join(".git").exists())
        .unwrap_or(&root);
    std::fs::canonicalize(program).map_or(true, |p| p.starts_with(repository))
}
/// rustup puts itself in place of every tool; started in a project, it runs the tool of the toolchain
/// that the project names, wherever that is.
fn rustup_proxy(program: &Path, rustup: &Path) -> bool {
    let size = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok();
    size(program).is_some() && size(program) == size(rustup)
}
pub fn rust_analyzer(root: &Path) -> Result<PathBuf, String> {
    #[allow(deprecated)]
    let cargo_bin = std::env::home_dir().map(|home| home.join(".cargo").join("bin"));
    // An agent started from the desktop may have no ~/.cargo/bin in its PATH.
    let rustup = on_path(&exe("rustup")).or_else(|| {
        let path = cargo_bin.as_ref()?.join(exe("rustup"));
        path.is_file().then_some(path)
    });
    if let Some(rustup) = &rustup
        && let Some(path) = rustup_which(rustup, root)
    {
        // `path = …` in rust-toolchain.toml can name a folder of the repository.
        if in_repository(&path, root) {
            return Err(format!(
                "the project's rust-toolchain file names a rust-analyzer inside the project ({}); it is not started. For a project you trust, name a rust-analyzer in ~/.tocapu/config (rust_analyzer = …)",
                path.display()
            ));
        }
        return Ok(path);
    }
    let name = exe("rust-analyzer");
    cargo_bin
        .map(|dir| dir.join(&name))
        .filter(|p| p.is_file())
        .into_iter()
        .chain(in_dirs(
            &std::env::var_os("PATH").unwrap_or_default(),
            &name,
        ))
        .find(|p| !rustup.as_ref().is_some_and(|r| rustup_proxy(p, r)))
        .ok_or_else(|| {
            "rust-analyzer was not found. Install it with: rustup component add rust-analyzer"
                .into()
        })
}
/// The rust-analyzer of the toolchain that rustup chooses for this folder.
fn rustup_which(rustup: &Path, root: &Path) -> Option<PathBuf> {
    let mut cmd = Command::new(rustup);
    cmd.args(["which", "rust-analyzer"])
        .current_dir(root)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    no_window(&mut cmd);
    let mut child = cmd.spawn().ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                use std::io::Read;
                let mut output = String::new();
                child.stdout.take()?.read_to_string(&mut output).ok()?;
                let path = PathBuf::from(output.trim());
                return (status.success() && path.is_file()).then_some(path);
            }
            Ok(None) if start.elapsed() < Duration::from_secs(5) => {
                std::thread::sleep(Duration::from_millis(20))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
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
    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tocapu-lang-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
    #[test]
    fn programs_come_only_from_absolute_folders() {
        let dir = temp("path");
        std::fs::write(dir.join("gopls"), "").unwrap();
        // `Cargo.toml` lies in the current directory of the tests, as a planted program would.
        for entries in [
            vec![PathBuf::new()],
            vec![".".into()],
            vec!["src/..".into()],
        ] {
            let path = std::env::join_paths(entries).unwrap();
            assert!(Path::new("Cargo.toml").is_file());
            assert_eq!(in_dirs(&path, "Cargo.toml").next(), None, "{path:?}");
        }
        let path = std::env::join_paths([PathBuf::new(), dir.clone()]).unwrap();
        assert_eq!(in_dirs(&path, "gopls").next(), Some(dir.join("gopls")));
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_program_of_the_repository_is_known() {
        let dir = temp("repo");
        for sub in ["repo/.git", "repo/crates/one", "repo/tools", "other"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        for file in ["repo/tools/ra", "other/ra"] {
            std::fs::write(dir.join(file), "").unwrap();
        }
        let root = dir.join("repo/crates/one");
        assert!(in_repository(&dir.join("repo/tools/ra"), &root));
        assert!(!in_repository(&dir.join("other/ra"), &root));
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_rustup_proxy_is_known() {
        let dir = temp("proxy");
        for (name, text) in [
            ("rustup", "rustup"),
            ("proxy", "rustup"),
            ("real", "analyzer"),
        ] {
            std::fs::write(dir.join(name), text).unwrap();
        }
        let rustup = dir.join("rustup");
        assert!(rustup_proxy(&dir.join("proxy"), &rustup));
        assert!(!rustup_proxy(&dir.join("real"), &rustup));
        assert!(!rustup_proxy(&dir.join("none"), &dir.join("none")));
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn the_projects_typescript_needs_the_users_word() {
        let dir = temp("ts");
        let package = dir.join("global/typescript-language-server");
        std::fs::create_dir_all(&package).unwrap();
        std::fs::write(package.join("package.json"), r#"{"bin":"cli.js"}"#).unwrap();
        std::fs::write(package.join("cli.js"), "").unwrap();
        let config = format!("typescript_server = {}\n", package.display());
        let write = |extra: &str| {
            std::fs::write(dir.join("config"), format!("{config}{extra}")).unwrap();
            locate(Lang::TypeScript, &dir, &dir)
        };
        if on_path(&exe("node")).is_none() {
            return;
        }
        for extra in ["", "typescript.use_project = false\n"] {
            let error = write(extra).err().unwrap();
            assert!(error.contains("typescript.use_project = true"), "{error}");
        }
        assert!(
            write("typescript.use_project = true\n")
                .unwrap()
                .tsserver
                .is_none()
        );
        // The project's own copy, which Vue needs by its path.
        let own = dir.join("node_modules/typescript/lib");
        std::fs::create_dir_all(&own).unwrap();
        std::fs::write(own.join("tsserver.js"), "").unwrap();
        assert!(write("").is_err());
        let found = write("typescript.use_project = true\n").unwrap().tsserver;
        assert_eq!(found, Some(own.join("tsserver.js")));
        let lib = dir.join("global/typescript/lib");
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(lib.join("tsserver.js"), "").unwrap();
        assert!(write("").unwrap().tsserver.is_some());
        std::fs::remove_dir_all(dir).unwrap();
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
