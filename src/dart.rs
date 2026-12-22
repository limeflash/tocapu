//! Dart: what the analysis server would run of a project, the plugins its options name.
//!
//! The server (3.14, measured) has no switch to do without plugins: a `plugins:` section
//! (top level, the new system) or an `analyzer: plugins:` one (legacy, deprecated) in the
//! nearest `analysis_options.yaml`, directly or through `include:`, makes it start each
//! plugin's isolate when a file of that folder is opened, after `dart pub upgrade` fetched
//! the plugin from pub.dev or git when the entry is not a path. So tocapu reads the options
//! files the server applies to the files under the project root, with a parser for the
//! subset of YAML these files use: the nearest one from the root upward, up to the top of
//! the file system (the server looks there, measured), and every one below the root.
//! `lang::locate` refuses the project unless `dart.use_project_plugins = true` (DESIGN §6.4).
//! A `plugins` key the parser cannot place counts as a declaration: better a refusal than
//! a plugin.

use crate::json::Value;
use crate::tools::SKIP_DIRS;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const OPTIONS: &str = "analysis_options.yaml";
/// Includes followed from one file to the next.
const INCLUDE_DEPTH: usize = 10;
/// Folders looked into below the root, and how deep.
const MAX_FOLDERS: usize = 20_000;
const MAX_DEPTH: usize = 16;

/// A plugin declaration: the file that makes it, and what it names.
#[derive(Debug, PartialEq, Eq)]
pub struct Declaration {
    pub file: PathBuf,
    pub what: String,
}

/// The first plugin the options files that apply to the files under `root` name, if any:
/// the nearest one from the root upward (the server looks up to the top of the file
/// system, measured), then every one below the root. A file in a folder without one takes
/// the nearest above it, which is in the list already.
pub fn declared(root: &Path) -> Option<Declaration> {
    let top = root.ancestors().last().unwrap_or(root).to_path_buf();
    let mut files = Vec::new();
    files.extend(root.ancestors().find_map(|dir| {
        dir.join(OPTIONS)
            .symlink_metadata()
            .ok()
            .map(|_| dir.join(OPTIONS))
    }));
    files.extend(below(root));
    let mut seen = BTreeSet::new();
    files
        .iter()
        .find_map(|file| declares(file, &top, &mut seen, 0))
}

/// Every options file below `root`. Folders of dependencies and output, hidden ones
/// (`.dart_tool`, `.symlinks`) and links are not followed.
fn below(root: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: usize, left: &mut usize, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            if *left == 0 {
                return;
            }
            *left -= 1;
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if !kind.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.')
                || SKIP_DIRS.contains(&name.as_str())
                || name == "Pods"
                || name == "DerivedData"
            {
                continue;
            }
            if path.join(OPTIONS).symlink_metadata().is_ok() {
                out.push(path.join(OPTIONS));
            }
            if depth < MAX_DEPTH {
                walk(&path, depth + 1, left, out);
            }
        }
    }
    let mut out = Vec::new();
    let mut left = MAX_FOLDERS;
    walk(root, 1, &mut left, &mut out);
    out.sort();
    out
}

/// What `file` names, following its `include:` lines. `top` is what `project_text` reads
/// below: the top of the file system, since the server looks that far up.
fn declares(
    file: &Path,
    top: &Path,
    seen: &mut BTreeSet<PathBuf>,
    depth: usize,
) -> Option<Declaration> {
    let real = crate::tools::canonical(file).unwrap_or_else(|_| file.to_path_buf());
    if depth > INCLUDE_DEPTH {
        return Some(Declaration {
            file: real,
            what: "plugins, or none: more includes than tocapu follows".to_owned(),
        });
    }
    if !seen.insert(real.clone()) {
        return None;
    }
    let text = match crate::tools::project_text(top, file) {
        Ok(text) => text,
        // The server reads it all the same, link or size notwithstanding.
        Err(why) => {
            return Some(Declaration {
                file: real.clone(),
                what: format!("plugins, or none: {why}"),
            });
        }
    };
    let doc = parse(&text);
    if let Some(what) = plugins_named(&doc) {
        return Some(Declaration {
            file: real.clone(),
            what,
        });
    }
    if mentions_plugins(&text) {
        return Some(Declaration {
            file: real.clone(),
            what: "plugins in a form tocapu cannot read".to_owned(),
        });
    }
    includes(&doc).into_iter().find_map(|uri| {
        let target = resolve_include(file, &uri)?;
        target.symlink_metadata().ok()?;
        declares(&target, top, seen, depth + 1)
    })
}

/// `plugins` at the top level (the new system) or under `analyzer` (legacy), and what it
/// names.
fn plugins_named(doc: &Node) -> Option<String> {
    let new = doc.get("plugins");
    let legacy = doc.get("analyzer").and_then(|a| a.get("plugins"));
    [
        (new, "the new plugin system"),
        (legacy, "the legacy plugin system"),
    ]
    .into_iter()
    .find_map(|(node, system)| node.and_then(|node| described(node, system)))
}

/// The plugins a `plugins:` node names: the keys of its mapping (the new system), the
/// items of its sequence (legacy), or the entries of a flow collection on the line.
fn described(node: &Node, system: &str) -> Option<String> {
    let names: Vec<String> = node
        .children
        .iter()
        .filter_map(|child| child.key.clone().or_else(|| child.value.clone()))
        .filter(|name| !name.trim().is_empty())
        .collect();
    (!names.is_empty()).then(|| {
        format!(
            "the plugin{} {} of {system}",
            if names.len() > 1 { "s" } else { "" },
            names
                .iter()
                .map(|n| format!("`{}`", n.trim()))
                .collect::<Vec<_>>()
                .join(", ")
        )
    })
}

/// The entries of a flow collection: `{a: x, b: {path: p}}` into keys with values, `[a, b]`
/// into items.
fn flow_children(value: &str) -> Vec<Node> {
    let mapping = value.trim().starts_with('{');
    let inner = value.trim();
    let inner = inner[1..inner.len().saturating_sub(1)].to_owned();
    split_top(&inner)
        .into_iter()
        .filter(|part| !part.trim().is_empty())
        .map(|part| {
            let (key, rest) = split_key(&part);
            let mut node = Node {
                key: if mapping { key } else { None },
                value: Some(if mapping {
                    rest.unwrap_or_default()
                } else {
                    part.trim().to_owned()
                }),
                children: Vec::new(),
            };
            if let Some(value) = node.value.as_deref()
                && value.trim_start().starts_with(['{', '['])
            {
                node.children = flow_children(value);
            }
            node
        })
        .collect()
}

/// Parts of a flow collection, split at the commas that are not inside braces, brackets
/// or quotes.
fn split_top(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for c in text.chars() {
        match quote {
            Some(q) => {
                current.push(c);
                if c == q {
                    quote = None;
                }
            }
            None => match c {
                '\'' | '"' => {
                    quote = Some(c);
                    current.push(c);
                }
                '{' | '[' => {
                    depth += 1;
                    current.push(c);
                }
                '}' | ']' => {
                    depth = depth.saturating_sub(1);
                    current.push(c);
                }
                ',' if depth == 0 => parts.push(std::mem::take(&mut current)),
                _ => current.push(c),
            },
        }
    }
    if !current.trim().is_empty() {
        parts.push(current);
    }
    parts
}

/// The targets of the top-level `include:` lines, as written.
fn includes(doc: &Node) -> Vec<String> {
    let Some(node) = doc.get("include") else {
        return Vec::new();
    };
    node.value
        .iter()
        .chain(node.children.iter().filter_map(|c| c.value.as_ref()))
        .map(|v| unquote(v))
        .filter(|v| !v.is_empty())
        .collect()
}

/// Where an `include:` of `file` points: a relative path, a `file:` URI, or
/// `package:<name>/<path>` through the package list of the nearest package
/// (`.dart_tool/package_config.json`). `None` when it cannot be found: the server cannot
/// read it either.
fn resolve_include(file: &Path, uri: &str) -> Option<PathBuf> {
    let dir = file.parent()?;
    if let Some(rest) = uri.strip_prefix("package:") {
        let (name, tail) = rest.split_once('/')?;
        let config = dir.ancestors().find_map(|d| {
            d.join(".dart_tool/package_config.json")
                .symlink_metadata()
                .ok()
                .map(|_| d.join(".dart_tool/package_config.json"))
        })?;
        // The package list is the pub's, not the project's: read as it is.
        let text = std::fs::read_to_string(&config).ok()?;
        let json = crate::json::parse(&text).ok()?;
        for package in json.get("packages")?.as_array()? {
            if package.get("name")?.as_str()? != name {
                continue;
            }
            let root_uri = package
                .get("rootUri")
                .and_then(Value::as_str)
                .or_else(|| package.get("rootPath").and_then(Value::as_str))?;
            let root = match root_uri.strip_prefix("file://") {
                Some(path) => file_uri_path(path),
                None if Path::new(root_uri).is_absolute() => PathBuf::from(root_uri),
                None => config.parent()?.parent()?.join(root_uri),
            };
            return Some(root.join(tail));
        }
        return None;
    }
    let path = match uri.strip_prefix("file://") {
        Some(path) => file_uri_path(path),
        None => PathBuf::from(uri),
    };
    Some(if path.is_absolute() {
        path
    } else {
        dir.join(path)
    })
}

/// The path of a `file:` URI: `file:///abs/path` on unix, `file:///C:/path` on Windows.
fn file_uri_path(path: &str) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(path.trim_start_matches('/'))
    } else {
        PathBuf::from(format!("/{}", path.trim_start_matches('/')))
    }
}

/// Whether `plugins:` is a key somewhere in the text: a form the parser did not place.
fn mentions_plugins(text: &str) -> bool {
    text.lines().any(|line| {
        let stripped = strip_comment(line);
        let content = stripped.trim_start_matches([' ', '\t']);
        let content = content.strip_prefix("- ").unwrap_or(content);
        matches!(split_key(content), (Some(key), _) if key == "plugins")
    })
}

/// A line of YAML: a key with its value, a sequence item, or text of a block scalar.
#[derive(Debug, Default, PartialEq, Eq)]
struct Node {
    key: Option<String>,
    value: Option<String>,
    children: Vec<Node>,
}
impl Node {
    fn get(&self, key: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.key.as_deref() == Some(key))
    }
}

/// The document as a tree of keys and items, for the lines options files use: `key: value`,
/// `key:` with a block below, `- item`, `- key: value`, and a flow collection on the line.
/// Anchors, aliases, explicit keys (`? `) and several documents are not understood;
/// `mentions_plugins` catches what they would hide.
fn parse(text: &str) -> Node {
    let lines: Vec<(usize, String)> = text
        .lines()
        .filter_map(|raw| {
            let trimmed = raw.trim_end();
            let indent = trimmed.len() - trimmed.trim_start_matches([' ', '\t']).len();
            let content = strip_comment(trimmed.trim_start_matches([' ', '\t']));
            (!(content.is_empty() || content == "---" || content == "..."))
                .then_some((indent, content))
        })
        .collect();
    let mut pos = 0;
    Node {
        key: None,
        value: None,
        children: block(&lines, &mut pos, 0),
    }
}

/// The entries of one block, each followed by its own block if it has one.
fn block(lines: &[(usize, String)], pos: &mut usize, indent: usize) -> Vec<Node> {
    let mut out = Vec::new();
    while *pos < lines.len() && lines[*pos].0 >= indent {
        let (ind, content) = &lines[*pos];
        *pos += 1;
        let (key, value) = split_key(content.strip_prefix("- ").unwrap_or(content));
        let mut node = Node {
            key: key.map(|k| unquote(&k)),
            value: value.map(|v| unquote(&v)),
            children: Vec::new(),
        };
        if node.value.is_none() && content.starts_with("- ") {
            node.value = Some(String::new());
        }
        if *pos < lines.len() && lines[*pos].0 > *ind {
            node.children = block(lines, pos, lines[*pos].0);
        } else if let Some(value) = node.value.as_deref()
            && value.trim_start().starts_with(['{', '['])
        {
            node.children = flow_children(value);
        }
        out.push(node);
    }
    out
}

/// `key: value` into its two halves: the first colon outside quotes that ends the key.
fn split_key(content: &str) -> (Option<String>, Option<String>) {
    let mut quote: Option<char> = None;
    let mut depth = 0usize;
    for (i, c) in content.char_indices() {
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                }
            }
            None => match c {
                '\'' | '"' => quote = Some(c),
                '{' | '[' => depth += 1,
                '}' | ']' => depth = depth.saturating_sub(1),
                ':' if depth == 0 => {
                    let after = content[i + 1..].chars().next();
                    if after.is_none() || after == Some(' ') || after == Some('\t') {
                        let key = content[..i].trim();
                        let value = content[i + 1..].trim();
                        return (
                            (!key.is_empty()).then(|| key.to_owned()),
                            Some(unquote(value)),
                        );
                    }
                }
                _ => {}
            },
        }
    }
    (None, Some(unquote(content)))
}

/// A comment starts with `#` at the start of a line or after a space, outside quotes.
fn strip_comment(line: &str) -> String {
    let mut quote: Option<char> = None;
    let mut out = String::new();
    let mut previous = ' ';
    for c in line.chars() {
        match quote {
            Some(q) => {
                out.push(c);
                if c == q {
                    quote = None;
                }
            }
            None => {
                if c == '#' && (previous == ' ' || previous == '\t') {
                    break;
                }
                if c == '\'' || c == '"' {
                    quote = Some(c);
                }
                out.push(c);
            }
        }
        previous = c;
    }
    out.trim_end().to_owned()
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2 {
        let first = text.chars().next().unwrap();
        let last = text.chars().last().unwrap();
        if (first == '"' && last == '"') || (first == '\'' && last == '\'') {
            return text[1..text.len() - 1].to_owned();
        }
    }
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("target/test-tmp")
                .join(format!(
                    "{}-{}-{}",
                    std::process::id(),
                    SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
            std::fs::create_dir_all(&p).unwrap();
            Self(std::fs::canonicalize(&p).unwrap())
        }
        fn write(&self, path: &str, text: &str) -> PathBuf {
            let file = self.0.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, text).unwrap();
            file
        }
    }
    use std::time::SystemTime;

    fn named(text: &str) -> Option<String> {
        plugins_named(&parse(text))
    }

    #[test]
    fn plugin_sections_in_their_forms() {
        let new = "the plugin `custom_lint` of the new plugin system";
        for (text, what) in [
            (
                "plugins:\n  custom_lint:\n    path: ../custom_lint\n",
                Some(new),
            ),
            ("plugins:\n  custom_lint: ^1.0.0\n", Some(new)),
            (
                "plugins:\n  custom_lint:\n    git:\n      url: https://example.com/x.git\n",
                Some(new),
            ),
            ("plugins: {custom_lint: ^1.0.0}\n", Some(new)),
            ("\"plugins\":\n  \"custom_lint\": ^1.0.0\n", Some(new)),
            ("---\nplugins:\n  custom_lint: ^1\n", Some(new)),
            (
                "analyzer:\n  plugins:\n    - evil_plugin\n",
                Some("the plugin `evil_plugin` of the legacy plugin system"),
            ),
            (
                "analyzer:\n  plugins: [evil_plugin]\n",
                Some("the plugin `evil_plugin` of the legacy plugin system"),
            ),
            (
                "analyzer: {plugins: [evil_plugin]}\n",
                Some("the plugin `evil_plugin` of the legacy plugin system"),
            ),
            (
                "analyzer:\n  plugins:\n    - evil\n    - two\n",
                Some("the plugins `evil`, `two` of the legacy plugin system"),
            ),
            (
                "plugins:\n  a: ^1\n  b:\n    path: ../b\n",
                Some("the plugins `a`, `b` of the new plugin system"),
            ),
            (
                "plugins: {a: ^1, b: {path: ../b}}\n",
                Some("the plugins `a`, `b` of the new plugin system"),
            ),
            // Nothing named.
            ("plugins: {}\n", None),
            ("plugins: []\n", None),
            ("plugins:\n", None),
            (
                "analyzer:\n  errors:\n    unused_local_variable: ignore\n",
                None,
            ),
            ("analyzer:\n  plugins: []\n", None),
            ("# plugins:\n#   custom_lint: ^1\n", None),
            ("include: package:flutter_lints/flutter.yaml\n", None),
            ("linter:\n  rules:\n    - avoid_print\n", None),
            // Commented out behind a value, and in a quoted string: not a key.
            ("#analyzer:\n#  plugins:\n", None),
            ("x: 'plugins: not a key'\n", None),
        ] {
            assert_eq!(named(text), what.map(str::to_owned), "{text:?}");
        }
        // What the parser cannot place counts as a declaration.
        assert!(mentions_plugins("analyzer: &a\n  <<: *a\n  plugins: [x]\n"));
        assert!(mentions_plugins("  - plugins: x\n"));
        assert!(!mentions_plugins("# plugins: x\n"));
        assert!(!mentions_plugins("x: plugins\n"));
    }

    #[test]
    fn includes_are_followed() {
        let t = Temp::new();
        let root = t.0.join("proj");
        let shared = std::fs::canonicalize(
            t.write("shared/options.yaml", "plugins:\n  custom_lint: ^1.0.0\n"),
        )
        .unwrap();
        t.write(
            "proj/analysis_options.yaml",
            "include: ../shared/options.yaml\n",
        );
        assert_eq!(
            declared(&root),
            Some(Declaration {
                file: shared.clone(),
                what: "the plugin `custom_lint` of the new plugin system".to_owned()
            })
        );
        // Through a package list: relative rootUri, absolute file URI, and a package that
        // is not there (the server cannot read that either).
        t.write(
            "pkg/analysis_options.yaml",
            "include: package:lints/analysis_options.yaml\n",
        );
        let lints = t.write(
            "lints/analysis_options.yaml",
            "analyzer:\n  plugins:\n    - evil\n",
        );
        assert_eq!(declared(&t.0.join("pkg")), None);
        let config = t.0.join("pkg/.dart_tool/package_config.json");
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        std::fs::write(
            &config,
            "{\"configVersion\": 2, \"packages\": [{\"name\": \"lints\", \"rootUri\": \"../lints\"}]}",
        )
        .unwrap();
        assert_eq!(
            declared(&t.0.join("pkg")).map(|d| d.file),
            Some(lints.clone())
        );
        std::fs::write(
            &config,
            format!(
                "{{\"configVersion\": 2, \"packages\": [{{\"name\": \"lints\", \"rootUri\": \"file://{}\"}}]}}",
                t.0.join("lints").display()
            ),
        )
        .unwrap();
        assert_eq!(declared(&t.0.join("pkg")).map(|d| d.file), Some(lints));
        // A cycle, a missing target and a `file:` URI.
        t.write("c/a.yaml", "include: b.yaml\n");
        t.write("c/b.yaml", "include: a.yaml\n");
        assert_eq!(declared(&t.0.join("c")), None);
        t.write("d/options.yaml", "include: missing.yaml\n");
        assert_eq!(declared(&t.0.join("d")), None);
        let e = t.write("e/real.yaml", "plugins:\n  x: ^1\n");
        std::fs::create_dir_all(t.0.join("f")).unwrap();
        std::fs::write(
            t.0.join("f/analysis_options.yaml"),
            format!("include: file://{}\n", e.display()),
        )
        .unwrap();
        assert_eq!(declared(&t.0.join("f")).map(|d| d.file), Some(e));
    }

    #[test]
    fn the_nearest_above_and_every_one_below() {
        let t = Temp::new();
        let outer = std::fs::canonicalize(t.write(
            "outer/analysis_options.yaml",
            "plugins:\n  custom_lint: ^1.0.0\n",
        ))
        .unwrap();
        // Two levels below it, with a package of its own: the outer file applies.
        t.write("outer/a/b/pubspec.yaml", "name: b\n");
        assert_eq!(
            declared(&t.0.join("outer/a/b")).map(|d| d.file),
            Some(outer.clone())
        );
        // A nearer file without plugins shadows it.
        let nearer = t.write("outer/a/b/analysis_options.yaml", "linter:\n  rules: []\n");
        assert_eq!(declared(&t.0.join("outer/a/b")), None);
        // Nested below the root.
        let nested = t.write(
            "outer/a/b/packages/x/analysis_options.yaml",
            "plugins:\n  custom_lint: ^1.0.0\n",
        );
        assert_eq!(
            declared(&t.0.join("outer/a/b")).map(|d| d.file),
            Some(nested.clone())
        );
        std::fs::remove_file(&nested).unwrap();
        // Not in output, dependencies or hidden folders, nor through a link to a folder.
        for skip in [
            "outer/a/b/build/analysis_options.yaml",
            "outer/a/b/.dart_tool/x/analysis_options.yaml",
            "outer/a/b/Pods/x/analysis_options.yaml",
            "outer/a/b/node_modules/x/analysis_options.yaml",
        ] {
            t.write(skip, "plugins:\n  custom_lint: ^1.0.0\n");
        }
        assert_eq!(declared(&t.0.join("outer/a/b")), None, "{nearer:?}");
        #[cfg(unix)]
        {
            let other = t.write("other/analysis_options.yaml", "plugins:\n  x: ^1\n");
            std::os::unix::fs::symlink(t.0.join("other"), t.0.join("outer/a/b/link")).unwrap();
            assert_eq!(declared(&t.0.join("outer/a/b")), None);
            // A link to a file is read through, as the server does.
            std::os::unix::fs::symlink(&other, t.0.join("outer/a/b/packages").join(OPTIONS))
                .unwrap();
            std::fs::remove_file(&nearer).unwrap();
            // Without it the outer file applies again.
            assert_eq!(
                declared(&t.0.join("outer/a/b")).map(|d| d.file),
                Some(outer.clone())
            );
            std::fs::remove_file(&outer).unwrap();
            assert_eq!(
                declared(&t.0.join("outer/a/b")).map(|d| d.file),
                Some(other.clone())
            );
            std::os::unix::fs::symlink(&other, t.0.join("outer/a/b/analysis_options.yaml"))
                .unwrap();
            assert_eq!(
                declared(&t.0.join("outer/a/b")).map(|d| d.file),
                Some(other)
            );
        }
    }

    #[test]
    fn what_cannot_be_read_counts() {
        let t = Temp::new();
        let root = t.0.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let big = vec![b'#'; crate::tools::READ_LIMIT as usize + 1];
        std::fs::write(root.join(OPTIONS), &big).unwrap();
        let found = declared(&root).unwrap();
        assert!(found.what.contains("larger than 8 MB"), "{}", found.what);
        assert!(found.file == root.join(OPTIONS));
        std::fs::write(root.join(OPTIONS), b"plugins: \xff\xfe\n").unwrap();
        assert!(declared(&root).unwrap().what.contains("cannot be read"));
        #[cfg(unix)]
        {
            std::fs::remove_file(root.join(OPTIONS)).unwrap();
            std::os::unix::fs::symlink("/dev/zero", root.join(OPTIONS)).unwrap();
            let found = declared(&root).unwrap();
            assert!(found.what.contains("not a regular file"), "{}", found.what);
        }
    }
}
