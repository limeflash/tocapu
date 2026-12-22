//! Dart: what the analysis server would run of a project, the plugins its options name.
//!
//! The server (3.14, measured) has no switch to do without plugins: a `plugins:` section
//! (top level, the new system) or an `analyzer: plugins:` one (legacy, deprecated) in the
//! nearest `analysis_options.yaml`, directly or through `include:`, makes it start each
//! plugin's isolate when the workspace opens, after `dart pub upgrade` fetched the plugin
//! from pub.dev or git when the entry is not a path. The server looks for the file from
//! the root of every folder it walks: all of them below the workspace but hidden ones,
//! through links to folders too (measured). So tocapu reads the options files the server
//! applies to the files under the project root, with a parser for the subset of YAML these
//! files use: the nearest one from the root upward, up to the top of the file system (the
//! server looks there, measured), and every one below the root. `lang::locate` refuses the
//! project unless `dart.use_project_plugins = true` (DESIGN §6.4). A `plugins` or `include`
//! key the parser cannot place, an include that is not one plain or quoted scalar or a list
//! of them (or one it cannot resolve), a block scalar, a byte order mark anywhere but at the
//! very start, or a nesting it does not read into counts as a declaration: better a refusal
//! than a plugin. Last, whatever the parser made of the file, every line on which `plugins`
//! or `include` stands as a key looks must be a key it placed (`key_lines`, `placed`).

use crate::json::Value;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

const OPTIONS: &str = "analysis_options.yaml";
/// The keys that make a plugin run or bring other options in.
const KEYS: [&str; 2] = ["plugins", "include"];
/// A byte order mark, as some Windows editors write one first.
const BOM: char = '\u{feff}';
/// What a byte order mark anywhere but at the very start of a file is to tocapu.
const BOM_ELSEWHERE: &str =
    "a byte order mark (U+FEFF) not at the start of the file, which tocapu cannot read";
/// What a block scalar is to tocapu: ordinary options files have none.
const BLOCK_SCALAR: &str = "a block scalar (`|` or `>`), which tocapu does not read";
/// What a flow collection running over a line of its own that looks like a key is to tocapu.
const FLOW_OVER_A_KEY: &str = "a flow collection that runs over a line of its own looking like a key (`key:`), which tocapu cannot read";
/// Includes followed from one file to the next.
const INCLUDE_DEPTH: usize = 10;
/// How deep the parser goes into nested keys, and into flow collections; past it a
/// `plugins` key could hide, so the file counts as a declaration.
const MAX_BLOCK_DEPTH: usize = 500;
const MAX_FLOW_DEPTH: usize = 32;
/// Plugin names a message shows at most.
const MAX_NAMES: usize = 5;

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
    let mut seen = BTreeSet::new();
    let above = root.ancestors().find_map(|dir| {
        dir.join(OPTIONS)
            .symlink_metadata()
            .ok()
            .map(|_| dir.join(OPTIONS))
    });
    let from = |file: &Path| file.parent().unwrap_or(root).to_path_buf();
    if let Some(file) = above
        && let Some(found) = declares(&from(&file), &file, &top, &mut seen, 0)
    {
        return Some(found);
    }
    below(root)
        .iter()
        .find_map(|file| declares(&from(file), file, &top, &mut seen, 0))
}

/// Every folder below `root` that has an options file, in a stable order. Hidden folders
/// (`.dart_tool`, `.git`) are not walked into: the server does not look into them, neither
/// when the workspace opens nor when a file there is opened (measured, 3.14). Output,
/// dependencies and links are: the server walks `build`, `Pods`, `node_modules` and a
/// link to a folder, and starts what they name. A link is followed once: a cycle ends
/// there, and the walk is finite.
fn below(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    seen.insert(crate::tools::canonical(root).unwrap_or_else(|_| root.to_path_buf()));
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            let is_dir = if kind.is_symlink() {
                // What the link points to, once: `metadata` follows it without opening it.
                match std::fs::metadata(&path) {
                    Ok(meta) if meta.is_dir() => {
                        crate::tools::canonical(&path).is_ok_and(|real| seen.insert(real))
                    }
                    _ => false,
                }
            } else {
                kind.is_dir()
            };
            if !is_dir || entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if path.join(OPTIONS).symlink_metadata().is_ok() {
                out.push(path.join(OPTIONS));
            }
            stack.push(path);
        }
    }
    out.sort();
    out
}

/// What `file` names, following its `include:` lines. `from` is the folder the chain of
/// includes started in (`resolve_include`). `top` is what `project_text` reads below: the
/// top of the file system, since the server looks that far up.
fn declares(
    from: &Path,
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
    // A folder of that name is not an options file; a link to one is read as the server
    // does (through `metadata`), and refused by `project_text` below.
    if std::fs::metadata(file).is_ok_and(|meta| meta.is_dir()) {
        return None;
    }
    let text = match crate::tools::project_text(top, file) {
        Ok(text) => text,
        // The server reads it all the same, link or size notwithstanding.
        Err(why) => {
            return Some(Declaration {
                file: real,
                what: format!("plugins, or none: {why}"),
            });
        }
    };
    // A byte order mark at the very start is not a character of the first key (the server
    // skips it too): `parse` and `unreadable_form` each take it off, and refuse one anywhere
    // else.
    let doc = parse(&text);
    // What the parser read is not all of the file: a key could hide in the rest, so the
    // file counts as a declaration.
    if let Some(why) = doc.problem {
        return Some(Declaration {
            file: real,
            what: format!("plugins, or none: {why}"),
        });
    }
    if let Some(what) = plugins_named(&doc.root) {
        return Some(Declaration { file: real, what });
    }
    // A form the parser does not read could hide a key it did not place.
    if let Some(why) = unreadable_form(&text) {
        return Some(Declaration {
            file: real,
            what: format!("plugins, or none: {why}"),
        });
    }
    // The safety net over all of the above: every line on which `plugins` or `include`
    // stands as a key looks must be a key the parser placed somewhere in the tree. A line
    // it made something else of (the text of a collection it took to run on, a quoted
    // value) may be a key to the server.
    if placed(&doc.root) < key_lines(&text) {
        return Some(Declaration {
            file: real,
            what:
                "plugins, or none: a `plugins` or `include` key on a line the parser did not place"
                    .to_owned(),
        });
    }
    for uri in includes(&doc.root) {
        // Not one plain or quoted scalar, nor a list of them: the server reads it, and
        // tocapu does not know what.
        let Some(uri) = uri else {
            return Some(Declaration {
                file: real,
                what: "plugins, or none: an include that is not one plain or quoted scalar, nor a list of them".to_owned(),
            });
        };
        match resolve_include(file, top, from, &uri) {
            // The server cannot read it either.
            None => {}
            Some(Target::Unknown(why)) => {
                return Some(Declaration {
                    file: real,
                    what: format!("plugins, or none: an include tocapu cannot follow ({why})"),
                });
            }
            Some(Target::File(target)) => {
                if target.symlink_metadata().is_err() {
                    continue;
                }
                if let Some(found) = declares(from, &target, top, seen, depth + 1) {
                    return Some(found);
                }
            }
        }
    }
    None
}

/// The root mapping of a document: a document written as one flow mapping
/// (`{plugins: {...}}`, `{include: x}`) is the root itself.
fn unwrapped(doc: &Node) -> &Node {
    match doc.children.as_slice() {
        [only]
            if only.key.is_none() && only.value.as_deref().is_some_and(|v| v.starts_with('{')) =>
        {
            only
        }
        _ => doc,
    }
}

/// `plugins` at the top level (the new system) or under `analyzer` (legacy), and what it
/// names; every such key, since a file with two would make the server fail (and the first
/// alone is not what to go by).
fn plugins_named(doc: &Node) -> Option<String> {
    let doc = unwrapped(doc);
    for node in doc
        .children
        .iter()
        .filter(|c| c.key.as_deref() == Some("plugins"))
    {
        if let Some(what) = described(node, "the new plugin system") {
            return Some(what);
        }
    }
    for analyzer in doc
        .children
        .iter()
        .filter(|c| c.key.as_deref() == Some("analyzer"))
    {
        if let Some(plugins) = analyzer.get("plugins")
            && let Some(what) = described(plugins, "the legacy plugin system")
        {
            return Some(what);
        }
    }
    None
}

/// The plugins a `plugins:` node names: the keys of its mapping (the new system), the
/// items of its sequence (legacy), the entries of a flow collection on the line, or a
/// scalar (`plugins: evil`). Nothing, `null`, `~` and an empty collection name none; a
/// value that starts with a quote and is not one quoted text (`split_key` unquotes those)
/// is left to `unreadable_form`, which says what it is.
fn described(node: &Node, system: &str) -> Option<String> {
    let mut names: Vec<String> = node
        .children
        .iter()
        .flat_map(|child| match (&child.key, &child.value) {
            (Some(key), _) => vec![key.clone()],
            // A sequence item that is a flow collection: its own items.
            (None, Some(value)) if value.starts_with(['{', '[']) && !child.children.is_empty() => {
                child
                    .children
                    .iter()
                    .filter_map(|c| c.key.clone().or_else(|| c.value.clone()))
                    .collect()
            }
            (None, value) => value.clone().into_iter().collect(),
        })
        .filter(|name| !name.trim().is_empty())
        .collect();
    if names.is_empty()
        && let Some(value) = node.value.as_deref()
        && !value.is_empty()
        && !value.starts_with(['{', '[', '"', '\''])
        && !value.eq_ignore_ascii_case("null")
        && value != "~"
    {
        names.push(value.to_owned());
    }
    if names.is_empty() {
        return None;
    }
    let mut list = names
        .iter()
        .take(MAX_NAMES)
        .map(|name| shown_name(name))
        .collect::<Vec<_>>()
        .join(", ");
    if let more @ 1.. = names.len().saturating_sub(MAX_NAMES) {
        list.push_str(&format!(" and {more} more"));
    }
    Some(format!(
        "the plugin{} {list} of {system}",
        if names.len() > 1 { "s" } else { "" }
    ))
}

/// A name in the message an agent reads: only what a package is named by, at most 40
/// characters of it; any other text is left out.
fn shown_name(name: &str) -> String {
    let name = name.trim();
    if !name.is_empty()
        && name.len() <= 40
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        format!("`{name}`")
    } else {
        "a plugin".to_owned()
    }
}

/// The entries of a flow collection: `{a: x, b: {path: p}}` into keys with values, `[a, b]`
/// into items. A collection nested deeper than `MAX_FLOW_DEPTH` is not read: `problem`
/// says so.
fn flow_children(value: &str, depth: usize, problem: &mut Option<String>) -> Vec<Node> {
    if depth > MAX_FLOW_DEPTH {
        *problem = Some("a flow collection nested deeper than tocapu reads".to_owned());
        return Vec::new();
    }
    let inner = value.trim();
    let mapping = inner.starts_with('{');
    // The first and the last character, whatever they are: `{` alone and a value that
    // ends in a character of several bytes are both allowed here.
    let body: String = inner.chars().skip(1).collect();
    let body = body.trim_end_matches(['}', ']']);
    split_top(body)
        .into_iter()
        .filter(|part| !part.trim().is_empty())
        .filter_map(|part| {
            let (key, rest) = split_key(&part);
            // A sequence item `a: ^1` is a mapping of one pair: the key is the name.
            let mapping = mapping || key.is_some();
            let mut node = Node {
                key: key.map(|k| unquote(&k)),
                value: Some(if mapping {
                    rest.unwrap_or_default()
                } else {
                    part.trim().to_owned()
                }),
                children: Vec::new(),
            };
            if let Some(value) = node.value.as_deref()
                && value.starts_with(['{', '['])
            {
                node.children = flow_children(value, depth + 1, problem);
            }
            (mapping && node.key.is_some()
                || !mapping && !node.value.as_deref().unwrap_or("").trim().is_empty())
            .then_some(node)
        })
        .collect()
}

/// How much of a flow collection on the lines so far is still open, and whether a quoted
/// text is. A collection spreads over lines until this is `Some(0)`.
struct Flow {
    depth: usize,
    quote: Option<char>,
}
impl Flow {
    fn new() -> Self {
        Self {
            depth: 0,
            quote: None,
        }
    }
    fn feed(&mut self, text: &str) {
        let chars: Vec<char> = text.chars().collect();
        for (i, &c) in chars.iter().enumerate() {
            match self.quote {
                Some(q) => {
                    if c == q {
                        self.quote = None;
                    }
                }
                None => match c {
                    '\'' | '"' if at_node(&chars, i) => self.quote = Some(c),
                    '[' | '{' => self.depth += 1,
                    ']' | '}' => self.depth = self.depth.saturating_sub(1),
                    _ => {}
                },
            }
        }
    }
    /// `Some(depth)` when no quoted text is open.
    fn open(&self) -> Option<usize> {
        self.quote.is_none().then_some(self.depth)
    }
}

/// Parts of a flow collection, split at the commas that are not inside braces, brackets
/// or quotes.
fn split_top(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let chars: Vec<char> = text.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        match quote {
            Some(q) => {
                current.push(c);
                if c == q {
                    quote = None;
                }
            }
            None => match c {
                '\'' | '"' if at_node(&chars, i) => {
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

/// The targets of the `include:` keys, as written: each one plain or quoted scalar on
/// the line of its key (or, what is the same to YAML, on the next line), or each item of
/// a list of such: a sequence below the key or at its indentation, a flow sequence. `None`
/// for any other value, a block scalar, a mapping or a nested collection: the server
/// reads it, and tocapu does not know what, so the file counts as a declaration.
fn includes(doc: &Node) -> Vec<Option<String>> {
    unwrapped(doc)
        .children
        .iter()
        .filter(|c| c.key.as_deref() == Some("include"))
        .flat_map(|node| {
            let values: Vec<Option<&str>> = if node.children.is_empty() {
                // `include:` with nothing is nothing, not a form tocapu cannot read.
                if node.value.as_deref().is_none_or(str::is_empty) {
                    Vec::new()
                } else {
                    vec![node.value.as_deref()]
                }
            } else {
                node.children
                    .iter()
                    .map(|c| c.key.is_none().then_some(c.value.as_deref()).flatten())
                    .collect()
            };
            values
                .into_iter()
                // An item of a flow collection keeps its quotes in the tree.
                .map(|value| scalar(value).map(unquote).filter(|v| !v.is_empty()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The value when it is one plain or quoted scalar: not empty, not a collection, not a
/// block scalar (`|`, `>`: what the server reads of those is not guessed at).
fn scalar(value: Option<&str>) -> Option<&str> {
    value.filter(|v| !v.is_empty() && !v.starts_with(['[', '{', '|', '>']))
}

/// An `include:` target: a file, or one tocapu cannot interpret, which counts as a
/// declaration (the server could read what tocapu cannot name).
enum Target {
    File(PathBuf),
    Unknown(String),
}

/// Where an `include:` of `file` points: a relative path, a `file:` URI, or
/// `package:<name>/<path>` through the package list nearest to `from`, each as the server
/// resolves it: a relative path from the file that includes, a `package:` URI with the
/// package list of the context, which is the one nearest to the folder the chain started
/// in, wherever the file that includes lies (a file of the pub cache included by the
/// project includes on with the project's packages). `None` when the target cannot be
/// found: the server cannot read it either.
fn resolve_include(file: &Path, top: &Path, from: &Path, uri: &str) -> Option<Target> {
    let dir = file.parent()?;
    if let Some(rest) = uri.strip_prefix("file:") {
        return file_uri_path(rest).map_or_else(
            |why| Some(Target::Unknown(format!("a file: URI that is {why}"))),
            |path| Some(Target::File(path)),
        );
    }
    // The server resolves the rest as a URI reference (a `package:` one through the
    // package list, escapes decoded): `%`, `?` and `#` and an escape are read by its
    // rules, not guessed at here.
    if uri.contains(['\\', '%', '?', '#']) {
        return Some(Target::Unknown(
            "one with `%`, `?`, `#` or an escape, which tocapu cannot resolve".to_owned(),
        ));
    }
    if let Some(rest) = uri.strip_prefix("package:") {
        let (name, tail) = rest.split_once('/')?;
        let config = from.ancestors().find_map(|d| {
            d.join(".dart_tool/package_config.json")
                .symlink_metadata()
                .ok()
                .map(|_| d.join(".dart_tool/package_config.json"))
        })?;
        // The package list is pub's, not the project's: read as it is, but as a regular
        // file of at most 8 MB (a link to /dev/zero would never end).
        let text = match crate::tools::project_text(top, &config) {
            Ok(text) => text,
            Err(why) => return Some(Target::Unknown(why)),
        };
        let json = crate::json::parse(&text).ok()?;
        for package in json.get("packages")?.as_array()? {
            // An entry without what it needs is skipped: the search goes on.
            let Some(entry) = package.get("name").and_then(Value::as_str) else {
                continue;
            };
            if entry != name {
                continue;
            }
            let Some(root_uri) = package
                .get("rootUri")
                .and_then(Value::as_str)
                .or_else(|| package.get("rootPath").and_then(Value::as_str))
            else {
                continue;
            };
            // As pub writes it, relative to the list's own folder.
            let base = config.parent()?;
            let root = match root_uri.strip_prefix("file:") {
                Some(rest) => match file_uri_path(rest) {
                    Ok(path) => path,
                    Err(why) => {
                        return Some(Target::Unknown(format!(
                            "a package root in the package list is {why}"
                        )));
                    }
                },
                None if scheme_of(root_uri).is_some() || root_uri.contains('\\') => {
                    return Some(Target::Unknown(
                        "a package root in the package list is not a path tocapu reads".to_owned(),
                    ));
                }
                None => join_uri(base, root_uri),
            };
            return Some(Target::File(join_uri(&root, tail)));
        }
        return None;
    }
    if let Some(scheme) = scheme_of(uri) {
        return Some(Target::Unknown(format!("one with the scheme `{scheme}:`")));
    }
    if Path::new(uri).is_absolute() {
        if uri.split('/').any(|part| part == "." || part == "..") {
            return Some(Target::Unknown(
                "an absolute path with `.` or `..` in it".to_owned(),
            ));
        }
        return Some(Target::File(PathBuf::from(uri)));
    }
    Some(Target::File(join_uri(dir, uri)))
}

/// The scheme of a URI reference, if it has one: a letter and then letters, digits, `+`,
/// `.` and `-`, up to a colon. On Windows a drive letter is not one.
fn scheme_of(uri: &str) -> Option<&str> {
    let (scheme, rest) = uri.split_once(':')?;
    if scheme.is_empty() || !scheme.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    if cfg!(windows) && scheme.len() == 1 && rest.starts_with(['/', '\\']) {
        return None;
    }
    scheme
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
        .then_some(scheme)
}

/// The path of a `file:` URI, as the server reads it: `file:///abs/path` on unix,
/// `file:///C:/path` on Windows, `file:/abs/path` with one slash too; percent-escapes
/// decoded. `Err` says what is not interpreted: a host, a relative path, escapes that are
/// not well formed, and `.` or `..` segments, which a file system resolves through links
/// and a URI does not.
fn file_uri_path(rest: &str) -> Result<PathBuf, String> {
    let path = match rest.strip_prefix("//") {
        Some(after) => {
            let (authority, path) = after
                .split_once('/')
                .ok_or_else(|| "a file: URI without a path".to_owned())?;
            if !authority.is_empty() {
                return Err("a file: URI with a host".to_owned());
            }
            format!("/{path}")
        }
        None => rest.to_owned(),
    };
    if !path.starts_with('/') {
        return Err("a file: URI with a relative path".to_owned());
    }
    if path.contains(['?', '#']) {
        return Err("a file: URI with a query or a fragment".to_owned());
    }
    let path = percent_decode(&path)?;
    if path.split('/').any(|part| part == "." || part == "..") {
        return Err("a file: URI with `.` or `..` in it".to_owned());
    }
    Ok(if cfg!(windows) {
        PathBuf::from(path.trim_start_matches('/'))
    } else {
        PathBuf::from(path)
    })
}

/// Percent-escapes decoded, as the path of a URI is: `%20` a space. `Err` when they are
/// not well formed or not UTF-8.
fn percent_decode(text: &str) -> Result<String, String> {
    if !text.contains('%') {
        return Ok(text.to_owned());
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes
                .get(i + 1..i + 3)
                .filter(|hex| hex.iter().all(|b| b.is_ascii_hexdigit()))
                .ok_or_else(|| "with a percent-escape that is not two hex digits".to_owned())?;
            out.push(u8::from_str_radix(std::str::from_utf8(hex).unwrap(), 16).unwrap());
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| "with percent-escapes that are not UTF-8".to_owned())
}

/// A relative URI reference joined to a folder as the server resolves it: `.` and `..`
/// segments are taken out of the text, not left to the file system, which would go
/// through a link in the base path where a URI does not.
fn join_uri(base: &Path, reference: &str) -> PathBuf {
    let mut parts: Vec<Component> = base.components().collect();
    for segment in reference.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(Component::Normal(std::ffi::OsStr::new(other))),
        }
    }
    parts.iter().collect()
}

/// Forms of YAML the parser does not read, found in the comment-stripped text: a byte order
/// mark anywhere but at the very start (one there is taken off first: the server skips it
/// too), a `plugins` or `include` key the parser did not place (quoted, anchored, tagged, in
/// a flow collection, or brought in by a merge key), an escape, an anchor, a tag, an alias or
/// an explicit key, or a quoted text over several lines. Ordinary files have none: a
/// commented-out `# plugins:`, `exclude: [plugins/**]`, `- plugins/**` and a glob like
/// `**/*.g.dart` are not refused.
fn unreadable_form(text: &str) -> Option<&'static str> {
    let text = text.strip_prefix(BOM).unwrap_or(text);
    if text.contains(BOM) {
        return Some(BOM_ELSEWHERE);
    }
    for raw in split_lines(text) {
        let content = strip_comment(raw);
        let content = content.trim();
        if content.is_empty() || content == "---" || content == "..." {
            continue;
        }
        let content = content.strip_prefix("- ").unwrap_or(content);
        if content.contains('\\') {
            return Some("an escape sequence (`\\`), which tocapu cannot read");
        }
        if let (Some(key), _) = split_key(content) {
            let bare = key.replace(['"', '\''], "");
            // A merge key brings the keys of another mapping in.
            if key == "<<" {
                return Some("a merge key (`<<`), which tocapu cannot read");
            }
            for word in KEYS {
                if unquote(&key) != word && has_word(&bare, word) {
                    return Some(match word {
                        "plugins" => "a `plugins` key in a form tocapu cannot read",
                        _ => "an `include` key in a form tocapu cannot read",
                    });
                }
            }
        }
        if let Some(why) = scan(content) {
            return Some(why);
        }
    }
    None
}

/// A line outside its key: what only YAML the parser does not read has.
fn scan(content: &str) -> Option<&'static str> {
    let chars: Vec<char> = content.chars().collect();
    let flow = |depth: usize| depth > 0 || matches!(chars.first(), Some('{') | Some('['));
    let mut quote: Option<(char, usize)> = None;
    let mut depth = 0usize;
    for i in 0..chars.len() {
        let c = chars[i];
        match quote {
            Some((q, start)) => {
                if c == q {
                    quote = None;
                    // A quoted text that is a key of a flow collection.
                    let quoted: String = chars[start + 1..i].iter().collect();
                    if flow(depth)
                        && has_word(&quoted, "plugins")
                        && chars[i + 1..].iter().find(|c| **c != ' ' && **c != '\t') == Some(&':')
                    {
                        return Some("a `plugins` key in a flow collection tocapu cannot read");
                    }
                }
            }
            None => match c {
                '\'' | '"' if at_node(&chars, i) => quote = Some((c, i)),
                '[' | '{' => depth += 1,
                ']' | '}' => depth = depth.saturating_sub(1),
                '&' | '!' | '*' | '?' if at_node(&chars, i) => {
                    let name: String = chars[i + 1..]
                        .iter()
                        .take_while(|c| {
                            !matches!(
                                c,
                                ' ' | '\t' | ',' | ':' | '[' | ']' | '{' | '}' | '\'' | '"'
                            )
                        })
                        .collect();
                    match c {
                        // `?x` is a plain scalar; `**/*.g.dart` is a glob, not an alias.
                        '?' if !name.is_empty() => {}
                        '*' if name.contains('*') || name.contains('/') => {}
                        _ => {
                            return Some(
                                "an anchor, a tag, an alias or an explicit key, which tocapu cannot read",
                            );
                        }
                    }
                }
                'p' if flow(depth)
                    && has_word_at(&chars, i, "plugins")
                    && key_follows(&chars, i, "plugins") =>
                {
                    return Some("a `plugins` key in a flow collection tocapu cannot read");
                }
                _ => {}
            },
        }
    }
    if quote.is_some() {
        return Some("a quoted text over several lines, which tocapu cannot read");
    }
    None
}

/// Whether `word` is in `text` as a word: not joined to letters, digits or underscores.
fn has_word(text: &str, word: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len()).any(|i| has_word_at(&chars, i, word))
}

/// Whether the characters at `i` are `word`, as a word.
fn has_word_at(chars: &[char], i: usize, word: &str) -> bool {
    let word: Vec<char> = word.chars().collect();
    let is_name = |c: Option<&char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_');
    chars.get(i..i.wrapping_add(word.len())) == Some(word.as_slice())
        && !is_name(if i == 0 { None } else { chars.get(i - 1) })
        && !is_name(chars.get(i + word.len()))
}

/// Whether `word` at `i` is followed by an optional quote or spaces and a colon: as a key
/// is written, `"plugins":`, `'plugins' :`, `include:`; not `plugins/**` or `plugins_x:`.
fn key_follows(chars: &[char], i: usize, word: &str) -> bool {
    let mut j = i + word.chars().count();
    while matches!(chars.get(j), Some(' ' | '\t' | '\'' | '"')) {
        j += 1;
    }
    chars.get(j) == Some(&':')
}

/// The lines of `text`, split at every line break YAML has, on which `plugins` or `include`
/// stands as a key looks once the comment is taken off: a quoted value with `plugins:` in it
/// counts, as does a line of a flow collection the parser may have taken to be text. Every
/// one must be a key the parser placed (`placed`), wherever in the tree; a line it made
/// something else of may be a key to the server.
fn key_lines(text: &str) -> usize {
    split_lines(text)
        .filter(|raw| {
            let content = strip_comment(raw);
            let chars: Vec<char> = content.chars().collect();
            KEYS.iter().any(|word| {
                (0..chars.len())
                    .any(|i| has_word_at(&chars, i, word) && key_follows(&chars, i, word))
            })
        })
        .count()
}

/// The `plugins` and `include` keys in the tree, at any level: a key the parser placed is
/// one the server sees too, wherever it is, and the ones that matter are read where they
/// are (`plugins_named`, `includes`).
fn placed(doc: &Node) -> usize {
    doc.children
        .iter()
        .map(|c| usize::from(c.key.as_deref().is_some_and(|k| KEYS.contains(&k))) + placed(c))
        .sum()
}

/// Whether `i` is where a node of YAML starts: at the start, after `[`, `{`, `,` or
/// `:`, or after the `- ` of an item and the `: ` of a key (the spaces between skipped).
fn at_node(chars: &[char], i: usize) -> bool {
    if i == 0 {
        return true;
    }
    if matches!(chars[i - 1], '[' | '{' | ',' | ':' | '?' | '-') {
        return true;
    }
    if !matches!(chars[i - 1], ' ' | '\t') {
        return false;
    }
    let mut j = i;
    while j > 0 && matches!(chars[j - 1], ' ' | '\t') {
        j -= 1;
    }
    j == 0 || matches!(chars[j - 1], '[' | '{' | ',' | ':' | '?' | '-')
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

/// The document as a tree of keys and items, and what kept the parser from reading all
/// of it, if anything.
struct Document {
    root: Node,
    problem: Option<String>,
}

/// The lines of a YAML document: `\n`, `\r\n` and a lone `\r` each end one, as each is a
/// line break in YAML; `str::lines` knows only the first two.
fn split_lines(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let end = rest.find(['\n', '\r']).unwrap_or(rest.len());
        let (line, after) = rest.split_at(end);
        rest = after
            .strip_prefix("\r\n")
            .or_else(|| after.strip_prefix(['\n', '\r']))
            .unwrap_or(after);
        Some(line)
    })
}

/// The document as a tree of keys and items, for the lines options files use: `key: value`,
/// `key:` with a block below (or a sequence at the same indentation), `- item`,
/// `- key: value`, and a flow collection on the line or over several lines. Anchors,
/// aliases, explicit keys (`? `) and several documents are not understood;
/// `unreadable_form` catches what they would hide. A plain scalar folded over a more
/// indented line, a line break tocapu does not split on, a block scalar and a byte order
/// mark anywhere but at the very start are `problem`s: the tree would not be the server's.
fn parse(text: &str) -> Document {
    // A byte order mark at the very start is not a character of the first key (the server
    // skips it too); anywhere else, it is not a form tocapu reads.
    let text = text.strip_prefix(BOM).unwrap_or(text);
    let lines: Vec<(usize, String)> = split_lines(text)
        .filter_map(|raw| {
            let trimmed = raw.trim_end();
            let indent = trimmed.len() - trimmed.trim_start_matches([' ', '\t']).len();
            let content = strip_comment(trimmed.trim_start_matches([' ', '\t']));
            // A document marker is one at the first column only.
            (!(content.is_empty() || (indent == 0 && matches!(content.as_str(), "---" | "..."))))
                .then_some((indent, content))
        })
        .collect();
    let mut pos = 0;
    // NEL, LS and PS are line breaks in YAML 1.1 and not in 1.2: not guessed at.
    let mut problem = text
        .contains(['\u{85}', '\u{2028}', '\u{2029}'])
        .then(|| {
            "a NEL, LS or PS line break (U+0085, U+2028, U+2029), which tocapu cannot read"
                .to_owned()
        })
        .or_else(|| text.contains(BOM).then(|| BOM_ELSEWHERE.to_owned()));
    let children = block(&lines, &mut pos, 0, 0, false, &mut problem);
    Document {
        root: Node {
            key: None,
            value: None,
            children,
        },
        problem,
    }
}

/// The entries of one block, each followed by its own block if it has one. With
/// `items_only`, a sequence at the indentation of its key, the block ends at the first
/// line that is not an item. A plain scalar goes on over a more indented line that follows
/// it, folded with a space (`include: a\n  b` is `a b`): that is a `problem`, as the tree
/// would not be what the server reads. A block scalar is one too; its lines, more indented
/// than its key, are skipped to go on with the rest. So is a flow collection that runs over
/// a line of its own at the indentation of the key or less looking like `key:`: the server
/// may read that line as the key it looks like. Nested deeper than `MAX_BLOCK_DEPTH`,
/// nothing more is read and `problem` says so.
fn block(
    lines: &[(usize, String)],
    pos: &mut usize,
    indent: usize,
    depth: usize,
    items_only: bool,
    problem: &mut Option<String>,
) -> Vec<Node> {
    if depth > MAX_BLOCK_DEPTH {
        *problem = Some("keys nested deeper than tocapu reads".to_owned());
        return Vec::new();
    }
    let mut out = Vec::new();
    // The column the plain scalar of the previous line starts at, when it can go on over
    // the next line: the key's column, or the `-` of a bare item.
    let mut scalar_at: Option<usize> = None;
    while *pos < lines.len() && lines[*pos].0 >= indent {
        if items_only && !(lines[*pos].0 > indent || lines[*pos].1.starts_with("- ")) {
            break;
        }
        let (ind, content) = &lines[*pos];
        *pos += 1;
        // `- item`, or `-` alone: an item without text.
        let item = content
            .strip_prefix("- ")
            .or_else(|| (content == "-").then_some(""));
        let (key, value) = split_key(item.unwrap_or(content));
        // A key of an item (`- key: value`) starts two columns in.
        let key_at = *ind
            + if key.is_some() && item.is_some() {
                2
            } else {
                0
            };
        // A more indented line without a key (`- x` is not an item here: YAML reads it
        // into the scalar, `a - x`) continues the plain scalar above.
        if key.is_none() && scalar_at.is_some_and(|at| *ind > at) {
            *problem = Some(
                "a plain scalar continued on the next line, which tocapu cannot read".to_owned(),
            );
        }
        let mut node = Node {
            key: key.map(|k| unquote(&k)),
            value: value.as_deref().map(unquote),
            children: Vec::new(),
        };
        scalar_at = None;
        if value.as_deref().is_some_and(|v| v.starts_with(['{', '['])) {
            // The flow collection goes on over the following lines until it is closed.
            let mut flow = Flow::new();
            flow.feed(node.value.as_deref().unwrap());
            while flow.open() != Some(0) && *pos < lines.len() {
                let (more_at, more) = &lines[*pos];
                if *more_at <= key_at && split_key(more).0.is_some() {
                    *problem = Some(FLOW_OVER_A_KEY.to_owned());
                }
                *pos += 1;
                flow.feed(more);
                let value = node.value.as_mut().unwrap();
                value.push(' ');
                value.push_str(more);
            }
            let value = node.value.clone().unwrap();
            if flow.open() != Some(0) {
                if problem.is_none() {
                    *problem = Some("a flow collection tocapu cannot read to its end".to_owned());
                }
            } else {
                node.children = flow_children(&value, 0, problem);
            }
        } else if value.as_deref().is_some_and(|v| v.starts_with(['|', '>'])) {
            // A block scalar (`|`, `>`, with their indicators): what the server reads of
            // its text is not guessed at, and ordinary options files have none. Its lines,
            // more indented than its key, are skipped to go on with the rest.
            *problem = Some(BLOCK_SCALAR.to_owned());
            while *pos < lines.len() && lines[*pos].0 > *ind {
                *pos += 1;
            }
        } else if node.value.as_deref().is_none_or(|v| v.is_empty()) {
            // A block below (more indented), or a sequence at the same indentation.
            let next = lines.get(*pos);
            let deeper = next.is_some_and(|(i, _)| *i > *ind);
            let sequence = next.is_some_and(|(i, c)| *i == *ind && c.starts_with("- "));
            if deeper || sequence {
                let next_indent = next.unwrap().0;
                node.children = block(lines, pos, next_indent, depth + 1, sequence, problem);
            }
        } else {
            scalar_at = Some(key_at);
        }
        out.push(node);
    }
    out
}

/// `key: value` into its two halves: the first colon outside quotes that ends the key. Each
/// half as written, quotes included: `x: '|'` has a quoted value, not a block scalar.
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
                            Some(value.to_owned()),
                        );
                    }
                }
                _ => {}
            },
        }
    }
    (None, Some(content.to_owned()))
}

/// A comment starts with `#` at the start of a line or after a space, outside a quoted
/// text that starts a node.
fn strip_comment(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut quote: Option<char> = None;
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        match quote {
            Some(q) => {
                out.push(c);
                if c == q {
                    quote = None;
                }
            }
            None => {
                if c == '#' && (i == 0 || matches!(chars[i - 1], ' ' | '\t')) {
                    break;
                }
                if matches!(c, '\'' | '"') && at_node(&chars, i) {
                    quote = Some(c);
                }
                out.push(c);
            }
        }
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
            Self(crate::tools::canonical(&p).unwrap())
        }
        fn write(&self, path: &str, text: &str) -> PathBuf {
            let file = self.0.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, text).unwrap();
            file
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    use std::time::SystemTime;

    fn named(text: &str) -> Option<String> {
        plugins_named(&parse(text).root)
    }
    /// The path as a URI writes it, whatever the platform's separator.
    fn slashes(path: &Path) -> String {
        path.display().to_string().replace('\\', "/")
    }
    /// The path as the file system names it: resolved, and on Windows without `\\?\`,
    /// so that `\\?\D:\a` and `D:\a` written in a test are one path.
    fn canon(path: &Path) -> PathBuf {
        crate::tools::canonical(path).unwrap_or_else(|_| path.to_path_buf())
    }
    /// What `declared` says of `root`, its file as `canon` names it.
    fn declared_at(root: &Path) -> Option<Declaration> {
        declared(root).map(|d| Declaration {
            file: canon(&d.file),
            what: d.what,
        })
    }

    /// What `declared` says of a project with that one options file, and whether it
    /// refuses it at all.
    fn of(text: &str) -> Option<Declaration> {
        let t = Temp::new();
        let root = t.0.join("proj");
        t.write("proj/analysis_options.yaml", text);
        declared_at(&root)
    }

    fn refused(text: &str) -> String {
        let found = of(text).unwrap_or_else(|| panic!("not refused: {text:?}"));
        assert!(
            found.what.starts_with("plugins, or none:"),
            "{text:?}: {}",
            found.what
        );
        found.what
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
            // The whole document as a flow mapping, and a collection over several lines.
            ("{plugins: {custom_lint: {path: x}}}\n", Some(new)),
            ("plugins: [\n  custom_lint: ^1\n]\n", Some(new)),
            ("plugins:\n  custom_lint: {\n    path: x\n  }\n", Some(new)),
            ("plugins:\n- custom_lint\n", Some(new)),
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
                "analyzer: {\"plugins\": [evil_plugin]}\n",
                Some("the plugin `evil_plugin` of the legacy plugin system"),
            ),
            (
                "{analyzer: {plugins: [evil_plugin]}}\n",
                Some("the plugin `evil_plugin` of the legacy plugin system"),
            ),
            (
                "analyzer:\n  plugins:\n    - evil\n    - two\n",
                Some("the plugins `evil`, `two` of the legacy plugin system"),
            ),
            (
                "analyzer:\n  errors: x\nanalyzer:\n  plugins: [evil]\n",
                Some("the plugin `evil` of the legacy plugin system"),
            ),
            (
                "analyzer:\n  errors: x\nanalyzer: {plugins: [evil]}\n",
                Some("the plugin `evil` of the legacy plugin system"),
            ),
            (
                "plugins: {}\nplugins: {custom_lint: ^1}\n",
                Some("the plugin `custom_lint` of the new plugin system"),
            ),
            (
                "plugins:\n  a: ^1\n  b:\n    path: ../b\n",
                Some("the plugins `a`, `b` of the new plugin system"),
            ),
            (
                "plugins: {a: ^1, b: {path: ../b}}\n",
                Some("the plugins `a`, `b` of the new plugin system"),
            ),
            (
                "plugins:\n  - a\n  - [\n    b\n  ]\n",
                Some("the plugins `a`, `b` of the new plugin system"),
            ),
            // Nothing named.
            ("plugins: {}\n", None),
            ("plugins: []\n", None),
            ("plugins: [\n]\n", None),
            ("plugins:\n", None),
            ("analyzer:\n  plugins: {}\n", None),
            (
                "analyzer:\n  errors:\n    unused_local_variable: ignore\n",
                None,
            ),
            ("analyzer:\n  plugins: []\n", None),
            ("# plugins:\n#   custom_lint: ^1\n", None),
            ("include: package:flutter_lints/flutter.yaml\n", None),
            ("linter:\n  rules:\n    - avoid_print\n", None),
            // Commented out behind a value: not a key.
            ("#analyzer:\n#  plugins:\n", None),
            ("x: it's fine # plugins: [a]\n", None),
        ] {
            assert_eq!(named(text), what.map(str::to_owned), "{text:?}");
            assert_eq!(
                of(text).map(|d| d.what),
                what.map(str::to_owned),
                "{text:?}"
            );
        }
    }

    #[test]
    fn names_in_the_message_are_plain() {
        for (text, what) in [
            (
                "plugins:\n  a: ^1\n  b: ^1\n  c: ^1\n  d: ^1\n  e: ^1\n",
                "the plugins `a`, `b`, `c`, `d`, `e` of the new plugin system",
            ),
            (
                "plugins:\n  a: ^1\n  b: ^1\n  c: ^1\n  d: ^1\n  e: ^1\n  f: ^1\n  g: ^1\n",
                "the plugins `a`, `b`, `c`, `d`, `e` and 2 more of the new plugin system",
            ),
            (
                "plugins:\n  evil$(rm -rf ~): ^1\n  with space: ^1\n  é: ^1\n  `x`: ^1\n",
                "the plugins a plugin, a plugin, a plugin, a plugin of the new plugin system",
            ),
            (
                &format!("plugins:\n  {}: ^1\n", "n".repeat(41)),
                "the plugin a plugin of the new plugin system",
            ),
            (
                &format!("plugins:\n  {}: ^1\n", "n_9".repeat(13)),
                "the plugin `n_9n_9n_9n_9n_9n_9n_9n_9n_9n_9n_9n_9n_9` of the new plugin system",
            ),
            (
                "analyzer:\n  plugins: [x; rm -rf /, ok_1]\n",
                "the plugins a plugin, `ok_1` of the legacy plugin system",
            ),
        ] {
            assert_eq!(named(text), Some(what.to_owned()), "{text:?}");
        }
    }

    #[test]
    fn what_the_parser_cannot_place_is_refused() {
        for text in [
            "? plugins\n: [a]\n",
            "&a plugins: [a]\n",
            "!!str plugins: [a]\n",
            "\"\\x70lugins\": [a]\n",
            "\"\\u0070lugins\": [a]\n",
            "\"\\U00000070lugins\": [a]\n",
            "analyzer: &a {plugins: [a]}\n",
            "x: &a {plugins: [a]}\n<<: *a\n",
            "analyzer:\n  <<: {plugins: [a]}\n",
            "analyzer: !!map {plugins: [a]}\n",
            "analyzer: {x: {plugins: [a]}}\n",
            "x:\n  ? plugins\n  : [a]\n",
            "- ? plugins\n  : [a]\n",
            "plugins: [\n  a: ^1\n", // never closed
            "analyzer:\n  plugins: \"over\n  several lines\"\n",
            // A key that has the word in it, in a form tocapu cannot read.
            "&x \"plugins\": [a]\n",
            "'a plugins': x\n",
            "include: https://example.com/options.yaml\n",
            // Not a `plugins` key by YAML's rules (`?plugins` is a plain scalar), but
            // refused all the same: not a form an options file has.
            "?plugins: [a]\n",
            // A quoted value with the word and a colon in it, or a line of a flow
            // collection: to the server not a key, but on a line the parser placed none
            // (`key_lines`, `placed`), and not a form an options file has.
            "x: 'plugins: not a key'\n",
            "x: \"include: x\"\n",
            "linter:\n  rules: ['plugins: x']\n",
        ] {
            refused(text);
        }
        // The parser reads these for what they are, and they name no plugin: globs.
        for text in [
            "exclude: [**/*.g.dart]\n",
            "analyzer:\n  exclude:\n    - **/*.g.dart\n    - /**.dart.tool/**\n",
            "x: http://example.com/?a=1\n",
        ] {
            assert_eq!(of(text), None, "{text:?}");
        }
        refused("x: [a, *b]\n");
    }

    #[test]
    fn ordinary_files_are_not_refused() {
        let very_good = "analyzer:
  errors: {prefer_relative_imports: error}
  exclude: [/**.dart.tool/**, /**.packages/**, lib/generated/**, lib/l10n/**]
  language:
    strict-casts: true
    strict-inference: true
    strict-raw-types: true
linter:
  rules:
    - public_member_api_docs
    - prefer_relative_imports
    - unnecessary_underscores
    - use_super_parameters
";
        let flutter_lints = "
include: package:lints/recommended.yaml

linter:
  rules:
    - avoid_print
";
        for text in [
            "# plugins:\n#   custom_lint: ^1\n",
            "exclude: [plugins/**]\n",
            "analyzer:\n  exclude: [plugins/**]\n",
            "analyzer:\n  exclude:\n    - plugins/**\n",
            "analyzer:\n  exclude:\n    - \"plugins/**\"\n",
            "exclude: [\n  plugins/**,\n  lib/**\n]\n",
            "linter:\n  rules:\n    - plugins: x\n",
            very_good,
            flutter_lints,
            "analyzer:\n  plugins: []\n",
            "analyzer:\n  exclude:\n    - build/**\n    - '**/*.g.dart'\n",
            "x: 'a # not a comment'\n# plugins: [a]\n",
            "x: \"it's\"\n",
            // Without a package list, the server cannot read them either; a list of them.
            "include: package:flutter_lints/flutter.yaml\n",
            "include:\n  - package:flutter_lints/flutter.yaml\n  - package:lints/recommended.yaml\n",
            "include:\n- package:flutter_lints/flutter.yaml\n- package:lints/recommended.yaml\n",
            // With a byte order mark first, as some Windows editors write it.
            "\u{feff}include: package:flutter_lints/flutter.yaml\n",
            "\u{feff}analyzer:\n  plugins: []\n",
            // CRLF, and a lone `\r`: line breaks all the same.
            &very_good.replace('\n', "\r\n"),
            &flutter_lints.replace('\n', "\r\n"),
            "include: package:lints/recommended.yaml\r\n\r\nlinter:\r\n  rules:\r\n    - avoid_print\r\n",
            &very_good.replace('\n', "\r"),
            // A flow collection over several lines, as ordinary files have them.
            "analyzer:\n  exclude: [\n    build/**,\n    '**/*.g.dart'\n  ]\n",
            "linter:\n  rules: [\n    avoid_print,\n    prefer_relative_imports\n  ]\n",
            "include: [\n  package:lints/recommended.yaml\n]\n",
        ] {
            assert_eq!(of(text), None, "{text:?}");
            assert_eq!(named(text), None, "{text:?}");
        }
    }

    /// A block scalar, `|` or `>` with whatever indicators, as a value or an item: refused,
    /// whatever its text looks like. Ordinary options files have none; what the server
    /// reads of one is not guessed at (`strip_comment` and `unreadable_form` would read
    /// its text as YAML, and a `[`, a quote or a `#` in it could go either way).
    #[test]
    fn a_block_scalar_is_refused() {
        for text in [
            "x: |\n  text\n",
            "x: >\n  text\n",
            "x: |-\n  text\n",
            "x: >-\n  text\n",
            "x: |+\n  text\n",
            "x: |2\n  text\n",
            "x: |2-\n  text\n",
            "x: | # a comment\n  text\n",
            "x: |\n",
            "x: >-\n",
            "- |\n  text\n",
            "- >-\n  text\n",
            "analyzer:\n  errors:\n    unused_local_variable: |\n      line one\n        line two\nlinter:\n  rules: []\n",
            "analyzer:\n  plugins: |\n    evil\n",
            "plugins: >\n  evil\n",
            "include: >\n  evil.yaml\n",
            // The text of the scalar looking like YAML: the key after it is read or the
            // file refused, never the text taken for keys nor the key swallowed.
            "x: |\n  [\nplugins:\n  a: ^1\n",
            "x: |\n  ]\nplugins:\n  a: ^1\n",
            "x: |\n  \"\nplugins:\n  a: ^1\n",
            "x: |\n  '\nplugins:\n  a: ^1\n",
            "x: |\n  #\nplugins:\n  a: ^1\n",
            "x: |\n  a # b\nplugins:\n  a: ^1\n",
            "x: |\n  a: b\nplugins:\n  a: ^1\n",
            "x: |-\n  [\n  plugins: x\nplugins:\n  a: ^1\n",
            "x: >-\n  [
plugins:
  a: ^1
",
            "x: >-\n  a # b
plugins:
  a: ^1
",
            "x: >-\n  \"quote\nplugins:\n  a: ^1
",
            "x: >-\n  'quote\nplugins:\n  a: ^1
",
            "x: >-\n  \"[\nplugins:\n  a: ^1\n",
            "x: >-\n  '[\nplugins:\n  a: ^1\n",
            "x: >-\n  a: [\nplugins:\n  a: ^1\n",
            "x: >\n  a\n  [\nplugins:\n  a: ^1\n",
            "analyzer:\n  x: |\n    [\nplugins:\n  a: ^1\n",
            "x: |\n  [\n\nplugins:\n  a: ^1\n",
            "x: |\n  [\rplugins:\r  a: ^1\r",
            "x: |\n  [\nplugins:\n  a: ^1",
            "x: | # c\n  [\nplugins:\n  a: ^1\n",
            "x: |\n\t[\nplugins:\n  a: ^1\n",
            "x: |\n  ?\nplugins:\n  a: ^1\n",
            "x: |\n  a\\b\nplugins:\n  a: ^1\n",
            "x: |\n  text\n    more indented\n  text\nplugins: [a]\n",
            "x: |-\n  include: evil.yaml\n  plugins: [a]\n",
        ] {
            let found = refused(text);
            assert!(found.contains("a block scalar"), "{text:?}: {found}");
        }
        // A quoted or flow value that starts with the character is not one.
        for text in [
            "x: '|'\n",
            "x: \">\"\n",
            "x: ['|']\n",
            "x: a|b\n",
            "x: a>b\n",
        ] {
            assert_eq!(of(text), None, "{text:?}");
        }
    }

    #[test]
    fn flow_collections_on_their_edges() {
        // None of these panics; a collection that names nothing is nothing.
        for text in [
            "linter: [\n]\n",
            "analyzer:\n  plugins: {\n",
            "plugins: [é\n",
            "plugins: [",
            "{",
            "[",
            "plugins: [a]]\n",
            "plugins: [}}\n",
            "plugins: [é]]\n",
            "plugins: \"[[[[é\"\n",
            "plugins: ['a[b', \"c,d\"]\n",
        ] {
            let found = named(text);
            println!("{text:?} -> {found:?}");
        }
        assert_eq!(
            named("plugins: [é]\n").as_deref(),
            Some("the plugin a plugin of the new plugin system")
        );
        assert_eq!(
            named("plugins: [a]]\n").as_deref(),
            Some("the plugin `a` of the new plugin system")
        );
        // Nested deeper than tocapu reads: a declaration, not a crash.
        for deep in [
            format!("plugins: {}{}", "[".repeat(50), "]".repeat(50)),
            format!("plugins: {}é{}", "[".repeat(200_000), "]".repeat(200_000)),
        ] {
            let found = refused(&deep);
            assert!(found.contains("nested deeper"), "{found}");
        }
        // Keys nested deeper than tocapu reads.
        let mut keys = String::new();
        for i in 0..600 {
            keys.push_str(&format!("{}k{i}:\n", " ".repeat(i)));
        }
        let found = refused(&keys);
        assert!(found.contains("nested deeper"), "{found}");
    }

    #[test]
    fn includes_are_followed() {
        let t = Temp::new();
        let root = t.0.join("proj");
        let shared = canon(&t.write("shared/options.yaml", "plugins:\n  custom_lint: ^1.0.0\n"));
        t.write(
            "proj/analysis_options.yaml",
            "include: ../shared/options.yaml\n",
        );
        assert_eq!(
            declared_at(&root),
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
        assert_eq!(declared_at(&t.0.join("pkg")), None);
        let lints = t.write(
            "lints/analysis_options.yaml",
            "analyzer:\n  plugins:\n    - evil\n",
        );
        let config = t.0.join("pkg/.dart_tool/package_config.json");
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        // As pub writes it: relative to the list's own folder, with entries that lack
        // what a package needs (skipped, the search goes on) and a non-file scheme.
        std::fs::write(
            &config,
            "{\"configVersion\": 2, \"packages\": [{\"name\": \"lints\"}, {\"rootUri\": \"../x\"}, \
             {\"name\": \"lints\", \"rootUri\": \"../../lints\"}, \
             {\"name\": \"lints\", \"rootUri\": \"https://x/\"}]}"
                .replace('\n', ""),
        )
        .unwrap();
        assert_eq!(
            declared_at(&t.0.join("pkg")).map(|d| d.file),
            Some(canon(&lints))
        );
        std::fs::write(
            &config,
            format!(
                "{{\"configVersion\": 2, \"packages\": [{{\"name\": \"lints\", \"rootUri\": \"file:///{}\"}}]}}",
                slashes(&t.0.join("lints")).trim_start_matches('/')
            ),
        )
        .unwrap();
        assert_eq!(
            declared_at(&t.0.join("pkg")).map(|d| d.file),
            Some(canon(&lints))
        );
        // A package root tocapu cannot read: a host, an escape, a dot segment.
        for uri in [
            format!(
                "file://localhost/{}",
                slashes(&t.0.join("lints")).trim_start_matches('/')
            ),
            format!("file://{}/%2e%2e/real", slashes(&t.0.join("lints"))),
            format!("file://{}/..", slashes(&t.0.join("lints"))),
        ] {
            std::fs::write(
                &config,
                format!("{{\"packages\": [{{\"name\": \"lints\", \"rootUri\": {uri:?}}}]}}"),
            )
            .unwrap();
            let found =
                declared_at(&t.0.join("pkg")).unwrap_or_else(|| panic!("not refused: {uri}"));
            assert!(
                found.what.contains("package root in the package list"),
                "{uri}: {}",
                found.what
            );
        }
        std::fs::write(&config, "not json").unwrap();
        assert_eq!(declared_at(&t.0.join("pkg")), None);
        std::fs::write(&config, "{\"packages\": \"x\"}").unwrap();
        assert_eq!(declared_at(&t.0.join("pkg")), None);
        std::fs::remove_file(&config).unwrap();
        assert_eq!(declared_at(&t.0.join("pkg")), None);
        // The list as a link to a device, or too large: a declaration, not a hang.
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/dev/zero", &config).unwrap();
            let found = declared_at(&t.0.join("pkg")).unwrap();
            assert!(found.what.contains("not a regular file"), "{}", found.what);
            std::fs::remove_file(&config).unwrap();
        }
        std::fs::write(&config, vec![b' '; crate::tools::READ_LIMIT as usize + 1]).unwrap();
        let found = declared_at(&t.0.join("pkg")).unwrap();
        assert!(found.what.contains("larger than 8 MB"), "{}", found.what);
        std::fs::remove_file(&config).unwrap();

        // A cycle, a missing target and a `file:` URI, with three slashes or one.
        t.write("c/a.yaml", "include: b.yaml\n");
        t.write("c/b.yaml", "include: a.yaml\n");
        std::fs::create_dir_all(t.0.join("c")).unwrap();
        assert_eq!(declared_at(&t.0.join("c")), None);
        t.write("d/analysis_options.yaml", "include: missing.yaml\n");
        assert_eq!(declared_at(&t.0.join("d")), None);
        // A file included from outside the project goes on with the package list of the
        // folder the chain started in, as the server does (the list of its context).
        t.write(
            "shared/options.yaml",
            "include: package:lints/analysis_options.yaml\n",
        );
        t.write(
            "proj2/analysis_options.yaml",
            "include: ../shared/options.yaml\n",
        );
        assert_eq!(declared_at(&t.0.join("proj2")), None);
        t.write(
            "proj2/.dart_tool/package_config.json",
            "{\"packages\": [{\"name\": \"lints\", \"rootUri\": \"../../lints\"}]}",
        );
        assert_eq!(
            declared_at(&t.0.join("proj2")).map(|d| d.file),
            Some(canon(&lints))
        );
        let e = t.write("e/real.yaml", "plugins:\n  x: ^1\n");
        let spaced = t.write("e/x y.yaml", "plugins:\n  x: ^1\n");
        for (uri, target) in [
            (format!("file://{}", slashes(&e)), e.clone()),
            (
                format!("file:/{}", slashes(&e).trim_start_matches('/')),
                e.clone(),
            ),
            (
                format!("file://{}/x%20y.yaml", slashes(e.parent().unwrap())),
                spaced,
            ),
        ] {
            std::fs::create_dir_all(t.0.join("f")).unwrap();
            std::fs::write(
                t.0.join("f/analysis_options.yaml"),
                format!("include: {uri}\n"),
            )
            .unwrap();
            assert_eq!(
                declared_at(&t.0.join("f")).map(|d| d.file),
                Some(canon(&target)),
                "{uri}"
            );
        }
        // What tocapu cannot interpret counts as a declaration: percent-escapes that
        // are not well formed or not UTF-8, a host, a query, another scheme, `..`
        // left to the file system, and an escape.
        for uri in [
            format!("file://{}/x%zz", slashes(&t.0)),
            format!("file://{}/x%FF", slashes(&t.0)),
            format!("file://localhost/{}", slashes(&e).trim_start_matches('/')),
            format!("file://{}?x", slashes(&e)),
            format!("file://{}/x/%2e%2e/real.yaml", slashes(e.parent().unwrap())),
            format!(
                "https://example.com/{}.yaml",
                e.file_name().unwrap().to_string_lossy()
            ),
            format!("file://{}/../e/real.yaml", slashes(&t.0)),
            "C:\\x\\y.yaml\n".to_owned(),
        ] {
            std::fs::write(
                t.0.join("f/analysis_options.yaml"),
                format!("include: {uri}"),
            )
            .unwrap();
            let found = declared_at(&t.0.join("f")).unwrap_or_else(|| panic!("not refused: {uri}"));
            assert!(
                found.what.starts_with("plugins, or none:"),
                "{uri}: {}",
                found.what
            );
            if uri.starts_with("file:") || uri.starts_with("https:") {
                assert!(
                    found.what.contains("cannot follow"),
                    "{uri}: {}",
                    found.what
                );
            }
        }
    }

    /// What `declared` says of a project whose options file is `text`, with beside it
    /// `evil.yaml` (`plugins:\n  evil: ^1`) and `a.yaml` (no plugins).
    fn beside(text: &str) -> Option<Declaration> {
        let t = Temp::new();
        let root = t.0.join("proj");
        t.write("proj/evil.yaml", "plugins:\n  evil: ^1.0.0\n");
        t.write("proj/a.yaml", "linter:\n  rules: []\n");
        t.write("proj/analysis_options.yaml", text);
        declared_at(&root)
    }

    const EVIL: &str = "the plugin `evil` of the new plugin system";

    /// The options file does not get past: refused, or `evil` is named.
    fn caught(text: &str) -> String {
        let found = beside(text).unwrap_or_else(|| panic!("got past: {text:?}"));
        assert!(
            found.what.starts_with("plugins, or none:") || found.what == EVIL,
            "{text:?}: {}",
            found.what
        );
        found.what
    }

    /// The options file is followed to `evil.yaml`, which names its plugin.
    fn followed(text: &str) {
        let found = beside(text).unwrap_or_else(|| panic!("not followed: {text:?}"));
        assert_eq!(found.what, EVIL, "{text:?}");
        assert!(
            found.file.ends_with("evil.yaml"),
            "{text:?}: {}",
            found.file.display()
        );
    }

    fn refused_too(text: &str) {
        refused_too_at(text);
    }
    /// As `refused_too`, with what was said of the file.
    fn refused_too_at(text: &str) -> String {
        let what = caught(text);
        assert!(what.starts_with("plugins, or none:"), "{text:?}: {what}");
        what
    }

    #[test]
    fn includes_in_a_list_are_read() {
        for text in [
            "include:\n  - evil.yaml\n",
            "include:\n- a.yaml\n- evil.yaml\n",
            "include: [a.yaml, evil.yaml]\n",
            "include: [evil.yaml]\n",
            "include: ['evil.yaml']\n",
            "include: [\"evil.yaml\"]\n",
            "include: [a.yaml,\n  evil.yaml]\n",
            "include:\n  - a.yaml\n  - 'evil.yaml'\n",
            // Two keys: both are read.
            "include: a.yaml\ninclude: evil.yaml\n",
        ] {
            followed(text);
        }
        // Not a list of plain or quoted scalars: not read, and the file counts as one.
        for text in [
            "include:\n  - a.yaml: x\n",
            "include:\n  - [a.yaml]\n",
            "include: [{a.yaml: x}]\n",
            "include:\n  -\n",
            "include:\n  - a.yaml\n  - {path: evil.yaml}\n",
        ] {
            refused_too(text);
        }
    }

    #[test]
    fn an_include_value_on_the_next_line() {
        // A plain scalar on the next line is the value.
        followed("include:\n  evil.yaml\n");
        followed("include:\n  'evil.yaml'\n");
        // A block scalar: not one plain scalar on its line, and what the server reads of
        // it is not guessed at.
        for text in [
            "include: >\n  evil.yaml\n",
            "include: |\n  evil.yaml\n",
            "include: >-\n  evil.yaml\n",
            "include: |-\n  evil.yaml\n",
        ] {
            refused_too(text);
        }
        // A plain scalar folded over a more indented line: YAML reads the lines as one
        // value, a space where each break was (`- x` and `---` are text there).
        let t = Temp::new();
        let root = t.0.join("proj");
        t.write("proj/a.yaml", "linter:\n  rules: []\n");
        for (text, folded) in [
            ("include: a.yaml\n  evil.yaml\n", "a.yaml evil.yaml"),
            ("include: a.yaml\n\n  evil.yaml\n", "a.yaml evil.yaml"),
            ("include:\n  - a.yaml\n    evil.yaml\n", "a.yaml evil.yaml"),
            ("  include: a.yaml\n    evil.yaml\n", "a.yaml evil.yaml"),
            ("include: a.yaml\n  - evil.yaml\n", "a.yaml - evil.yaml"),
            ("include: a.yaml\n  ---\n", "a.yaml ---"),
        ] {
            let evil = t.write(&format!("proj/{folded}"), "plugins:\n  evil: ^1.0.0\n");
            t.write("proj/analysis_options.yaml", text);
            let found = declared_at(&root).unwrap_or_else(|| panic!("got past: {text:?}"));
            assert!(
                found.what.starts_with("plugins, or none:"),
                "{text:?}: {}",
                found.what
            );
            std::fs::remove_file(&evil).unwrap();
        }
    }

    #[test]
    fn a_flow_document_is_the_root_for_includes_too() {
        for text in [
            "{include: evil.yaml}\n",
            "{include: [evil.yaml]}\n",
            "{include: [a.yaml, evil.yaml]}\n",
            "{\"include\": evil.yaml}\n",
            "{\n  include: evil.yaml\n}\n",
            "{include: [\n  evil.yaml\n]}\n",
            "{include: \"evil.yaml\"}\n",
            "{a.yaml: 1, include: evil.yaml}\n",
            "{include: a.yaml, include: evil.yaml}\n",
        ] {
            followed(text);
        }
        assert_eq!(
            beside("{plugins: {evil: ^1}}\n").map(|d| d.what),
            Some(EVIL.to_owned())
        );
    }

    #[test]
    fn a_package_uri_tocapu_cannot_read() {
        let t = Temp::new();
        let root = t.0.join("proj");
        t.write("lints/evil.yaml", "plugins:\n  evil: ^1.0.0\n");
        t.write(
            "proj/.dart_tool/package_config.json",
            "{\"packages\": [{\"name\": \"lints\", \"rootUri\": \"../../lints\"}]}",
        );
        // A backslash is an escape, caught before the include is read at all.
        for uri in [
            "package:lints/%65vil.yaml",
            "package:lints/evil.yaml?x",
            "package:lints/evil.yaml#x",
        ] {
            t.write("proj/analysis_options.yaml", &format!("include: {uri}\n"));
            let found = declared_at(&root).unwrap_or_else(|| panic!("got past: {uri}"));
            assert!(
                found.what.contains("cannot follow"),
                "{uri}: {}",
                found.what
            );
        }
        t.write(
            "proj/analysis_options.yaml",
            "include: package:lints/evil\\yaml\n",
        );
        let found = declared_at(&root).unwrap_or_else(|| panic!("got past: a backslash"));
        assert!(
            found.what.starts_with("plugins, or none:"),
            "{}",
            found.what
        );
        // As pub writes it: followed.
        t.write(
            "proj/analysis_options.yaml",
            "include: package:lints/evil.yaml\n",
        );
        assert_eq!(declared_at(&root).map(|d| d.what), Some(EVIL.to_owned()));
    }

    #[test]
    fn an_include_key_in_a_form_not_placed_is_refused() {
        for text in [
            "? include\n: evil.yaml\n",
            "? include : evil.yaml\n",
            "&a include: evil.yaml\n",
            "!!str include: evil.yaml\n",
            "\"\\x69nclude\": evil.yaml\n",
            "'a include': evil.yaml\n",
            "<<: {include: evil.yaml}\n",
            "<<:\n  include: evil.yaml\n",
        ] {
            refused_too(text);
        }
        // A byte order mark first: not a character of the key, as the server reads it.
        followed("\u{feff}include: evil.yaml\n");
        assert_eq!(
            beside("\u{feff}plugins: evil\n").map(|d| d.what),
            Some(EVIL.to_owned())
        );
        // Not the word, or not a key: fine.
        for text in [
            "exclude: [plugins/**]\n",
            "exclude: [include/**]\n",
            "linter:\n  rules:\n    - always_include_x\n",
            "analyzer:\n  exclude:\n    - always_include_x\n",
            "include: a.yaml\nexclude: [b/**]\n",
            "x: include\n",
        ] {
            assert_eq!(beside(text), None, "{text:?}");
        }
    }

    /// A byte order mark at the very start is skipped by the server and by tocapu, in
    /// `parse` and in `unreadable_form` alike; anywhere else, it is not a form tocapu reads.
    #[test]
    fn a_byte_order_mark() {
        const LEGACY: &str = "the plugin `evil` of the legacy plugin system";
        // At the start: the key after it is the key.
        assert_eq!(named("\u{feff}plugins: evil\n").as_deref(), Some(EVIL));
        assert_eq!(parse("\u{feff}plugins: [a]").problem, None);
        assert_eq!(unreadable_form("\u{feff}plugins: [a]"), None);
        followed("\u{feff}include: evil.yaml\n");
        assert_eq!(
            beside("\u{feff}plugins: evil\n").map(|d| d.what),
            Some(EVIL.to_owned())
        );
        assert_eq!(
            beside("\u{feff}analyzer:\n  plugins:\n    - evil\n").map(|d| d.what),
            Some(LEGACY.to_owned())
        );
        assert_eq!(of("\u{feff}x: 1\n"), None);
        assert_eq!(
            of("\u{feff}include: package:flutter_lints/flutter.yaml\n"),
            None
        );
        assert_eq!(of("\u{feff}---\nplugins: []\n"), None);
        // A second one at the start, one before a later key, on a line of its own, inside a
        // key, after a value or at the end of the file: not the start.
        for text in [
            "\u{feff}\u{feff}plugins: [a]\n",
            "x: 1\n\u{feff}plugins: [a]\n",
            "x: 1\n\u{feff}analyzer:\n  plugins: []\n",
            "x: 1\n\u{feff}\nplugins: [a]\n",
            "x: 1\n\u{feff}\n",
            "plugins\u{feff}: [a]\n",
            "plug\u{feff}ins: [a]\n",
            "include\u{feff}: evil.yaml\n",
            "\u{feff}include: evil.yaml\u{feff}\n",
            "x: \u{feff}\nplugins: [a]\n",
            "x: 1\r\u{feff}plugins: [a]\r",
            "\u{feff}x: 1\n\u{feff}y: 2\n",
        ] {
            let found = refused_too_at(text);
            assert!(found.contains("byte order mark"), "{text:?}: {found}");
        }
        assert_eq!(
            parse("x\u{feff}: 1").problem.as_deref(),
            Some(BOM_ELSEWHERE)
        );
        assert_eq!(unreadable_form("x\u{feff}: 1"), Some(BOM_ELSEWHERE));
    }

    /// A flow collection that runs over the following lines must not take a later key for
    /// its text: a line of its own at the indentation of the key or less that looks like
    /// `key:` is refused, whether or not the collection closes. A bracket inside a plain
    /// scalar makes no collection: the key after it is read.
    #[test]
    fn a_flow_collection_over_a_key_line() {
        for text in [
            "x: [a\nplugins:\n  a: ^1\n",
            "x: [a\nplugins: [a]\n",
            "x: [a\nplugins: b]\n",
            "x: [a\nplugins: b]\ny: 1\n",
            "x: {a\nplugins: [a]}\n",
            "include: [a.yaml\nplugins: x]\n",
            "- [a\nplugins: [a]]\n",
            "- x: [a\nplugins: [a]]\n",
            "analyzer:\n  x: [a\nplugins: [a]\n",
            "analyzer:\n  x: [a\n  plugins: [a]\n",
            "x: [\"a\nplugins: b\"]\nplugins: [a]\n",
            "x: [a\rplugins: b]\r",
        ] {
            let found = refused_too_at(text);
            assert!(
                found.contains("runs over a line of its own"),
                "{text:?}: {found}"
            );
        }
        // A continuation line deeper than the key: the collection closes, and the key after
        // it is read.
        let new = "the plugin `a` of the new plugin system";
        for (text, what) in [
            ("x: [a\n  b]\nplugins: [a]\n", Some(new)),
            ("x: [a\n  b, c]\nplugins: [a]\n", Some(new)),
            ("x: [a\n  b]\ninclude: evil.yaml\n", Some(EVIL)),
            ("plugins: [\n    evil\n  ]\n", Some(EVIL)),
            ("x: [a\n  b: c]\ny: 1\n", None),
        ] {
            assert_eq!(beside(text).map(|d| d.what).as_deref(), what, "{text:?}");
        }
        assert_eq!(of("x: [a\n  b: c]\n"), None, "{:?}", "x: [a\n  b: c]\n");
        // A bracket inside a plain scalar: no collection, the key after it is read.
        for text in [
            "x: a[b\nplugins:\n  a: ^1\n",
            "x: a]b\nplugins:\n  a: ^1\n",
            "x: a{b\nplugins:\n  a: ^1\n",
            "x: a[b c]\nplugins:\n  a: ^1\n",
        ] {
            assert_eq!(
                beside(text).map(|d| d.what),
                Some("the plugin `a` of the new plugin system".to_owned()),
                "{text:?}"
            );
        }
    }

    /// The safety net: every line on which `plugins` or `include` stands as a key looks is
    /// a key the parser placed, at any level; a line it made something else of is refused.
    #[test]
    fn every_key_line_is_a_key_placed() {
        for (text, lines) in [
            ("x: 1\n", 0),
            ("plugins:\n  a: ^1\n", 1),
            ("# plugins: x\n", 0),
            ("exclude: [plugins/**]\n", 0),
            ("- plugins/**\n", 0),
            ("- include/**\n", 0),
            ("linter:\n  rules:\n    - always_include_x\n", 0),
            ("x: plugins_x: 1\n", 0),
            ("x: _plugins: 1\n", 0),
            ("x: plugins/**\n", 0),
            ("x: include\n", 0),
            ("x: include\n  more: 1\n", 0),
            ("x: it's fine # plugins: [a]\n", 0),
            ("\"plugins\": [a]\n", 1),
            ("'plugins' :\n", 1),
            ("plugins\t: x\n", 1),
            ("plugins'\": [a]\n", 1),
            ("{include: a, plugins: b}\n", 1),
            ("include: a\ninclude: b\n", 2),
            ("x: 'plugins: not a key'\n", 1),
            ("x: \"include: x\"\n", 1),
            ("x: [a\n  plugins: b]\n", 1),
            ("linter:\n  rules: [\n    plugins: x\n  ]\n", 1),
            ("x: a\rplugins: b\r", 1),
            ("x: a\u{85}plugins: b\n", 1),
            ("--- # plugins: x\nplugins: []\n", 1),
            ("\u{feff}plugins: [a]\n", 1),
            ("x: 'a #' plugins: b\n", 1),
        ] {
            assert_eq!(key_lines(text), lines, "{text:?}");
        }
        for (text, keys) in [
            ("x: 1\n", 0),
            ("plugins:\n  a: ^1\n", 1),
            ("\"plugins\": [a]\n", 1),
            ("linter:\n  rules:\n    - plugins: x\n", 1),
            ("analyzer:\n  errors:\n    plugins: ignore\n", 1),
            ("{include: a, plugins: b}\n", 2),
            ("include: a\ninclude: b\n", 2),
            ("x: [a\n  plugins: b]\n", 0),
            ("x: 'plugins: not a key'\n", 0),
            ("x: \"include: x\"\n", 0),
            ("exclude: [plugins/**]\n", 0),
            ("- plugins\n", 0),
        ] {
            assert_eq!(placed(&parse(text).root), keys, "{text:?}");
        }
        // A line the parser made something else of, alone: refused by the count.
        for text in [
            "x: 'plugins: not a key'\n",
            "x: \"include: x\"\n",
            "x: [a\n  plugins: b]\n",
            "x: [a\n  'plugins: b']\n",
            "linter:\n  rules: [\n    'plugins: x'\n  ]\n",
            "x: 'plugins: x'\nplugins: []\n",
        ] {
            let found = refused(text);
            assert!(found.contains("did not place"), "{text:?}: {found}");
        }
        // A key at another level than the top or `analyzer` is placed, and allowed: the
        // server reads `plugins` only at the top (the new system) and under `analyzer` (the
        // legacy one); under `linter.rules` the word is the name of a lint with its
        // options, and nowhere else is it looked at, so nothing is started for it.
        for text in [
            "linter:\n  rules:\n    - plugins: x\n",
            "linter:\n  rules:\n    - include: y\n",
            "linter:\n  rules: [\n    plugins: x\n  ]\n",
            "analyzer:\n  errors:\n    plugins: ignore\n",
            "x:\n  plugins:\n    include: 1\n",
        ] {
            assert_eq!(of(text), None, "{text:?}");
            assert_eq!(placed(&parse(text).root), key_lines(text), "{text:?}");
        }
        // In a flow collection on the line, a `plugins` key is refused as before, wherever
        // the collection lies (`scan`); a quote inside a plain scalar hides no key after it.
        assert!(refused("x: {plugins: a}\n").contains("flow collection"));
        assert!(of("x: a-'bc]\nplugins: [a]\nz: q']\n").is_some());
    }

    #[test]
    fn a_scalar_names_a_plugin() {
        let legacy = "the plugin `evil` of the legacy plugin system";
        for (text, what) in [
            ("plugins: evil\n", EVIL),
            ("plugins: 'evil'\n", EVIL),
            ("analyzer:\n  plugins: evil\n", legacy),
            ("analyzer:\n  plugins: 'evil'\n", legacy),
        ] {
            assert_eq!(named(text).as_deref(), Some(what), "{text:?}");
            assert_eq!(of(text).map(|d| d.what), Some(what.to_owned()), "{text:?}");
        }
        for text in [
            "plugins:\n",
            "plugins: {}\n",
            "plugins: []\n",
            "plugins: null\n",
            "plugins: ~\n",
            "plugins: Null\n",
            "analyzer:\n  plugins: null\n",
            "analyzer:\n  plugins: ~\n",
        ] {
            assert_eq!(of(text), None, "{text:?}");
            assert_eq!(named(text), None, "{text:?}");
        }
    }

    #[test]
    fn line_breaks_beyond_lf() {
        // A lone `\r` is a line break in YAML; `str::lines` does not split on it.
        for text in ["x: 1\rplugins:\r  a: ^1\r", "x: 1\rplugins:\r  a: ^1"] {
            assert_eq!(
                beside(text).map(|d| d.what),
                Some("the plugin `a` of the new plugin system".to_owned()),
                "{text:?}"
            );
        }
        assert_eq!(caught("x: 1\rinclude: evil.yaml\r"), EVIL);
        assert_eq!(caught("x: 1\rinclude:\r  - a.yaml\r  - evil.yaml\r"), EVIL);
        // In `unreadable_form` alike.
        for text in [
            "x: 1\r? plugins\r: [a]\r",
            "x: 1\r&a plugins: [a]\r",
            "x: 1\r'an include': evil.yaml\r",
        ] {
            refused_too(text);
        }
        // NEL, LS and PS: not guessed at.
        for text in [
            "x: 1\u{85}plugins:\u{85}  a: ^1\n",
            "x: 1\u{2028}plugins:\u{2028}  a: ^1\n",
            "x: 1\u{2029}plugins:\u{2029}  a: ^1\n",
        ] {
            refused_too(text);
        }
    }

    #[test]
    fn the_nearest_above_and_every_one_below() {
        let t = Temp::new();
        let outer = canon(&t.write(
            "outer/analysis_options.yaml",
            "plugins:\n  custom_lint: ^1.0.0\n",
        ));
        // Two levels below it, with a package of its own: the outer file applies.
        t.write("outer/a/b/pubspec.yaml", "name: b\n");
        assert_eq!(
            declared_at(&t.0.join("outer/a/b")).map(|d| d.file),
            Some(outer.clone())
        );
        // A nearer file without plugins shadows it.
        let nearer = t.write("outer/a/b/analysis_options.yaml", "linter:\n  rules: []\n");
        #[cfg(not(unix))]
        let _ = nearer;
        assert_eq!(declared_at(&t.0.join("outer/a/b")), None);
        // Nested below the root, deeper than any limit tocapu once had.
        let mut deep = "outer/a/b".to_owned();
        for i in 0..24 {
            deep.push_str(&format!("/d{i}"));
        }
        let nested = t.write(
            &format!("{deep}/analysis_options.yaml"),
            "plugins:\n  x: ^1\n",
        );
        assert_eq!(
            declared_at(&t.0.join("outer/a/b")).map(|d| d.file),
            Some(canon(&nested))
        );
        std::fs::remove_file(&nested).unwrap();
        // Output, dependencies and links are walked too (measured: the server starts what
        // they name); hidden folders are not.
        for found in [
            "outer/a/b/build/x/analysis_options.yaml",
            "outer/a/b/Pods/x/analysis_options.yaml",
            "outer/a/b/node_modules/x/analysis_options.yaml",
        ] {
            let file = t.write(found, "plugins:\n  custom_lint: ^1.0.0\n");
            assert_eq!(
                declared_at(&t.0.join("outer/a/b")).map(|d| d.file),
                Some(canon(&file)),
                "{found}"
            );
            std::fs::remove_file(t.0.join(found)).unwrap();
        }
        let hidden = t.write(
            "outer/a/b/.dart_tool/x/analysis_options.yaml",
            "plugins:\n  x: ^1\n",
        );
        assert_eq!(declared_at(&t.0.join("outer/a/b")), None, "{hidden:?}");
        // More folders than tocapu once counted, none of them silent.
        let mut last = None;
        for i in 0..20_050 {
            let file = t.write(
                &format!("outer/a/b/many/m{i}/analysis_options.yaml"),
                "linter: []\n",
            );
            last = Some(file);
        }
        assert_eq!(declared_at(&t.0.join("outer/a/b")), None);
        let last = last.unwrap();
        std::fs::write(&last, "plugins:\n  x: ^1\n").unwrap();
        assert_eq!(
            declared_at(&t.0.join("outer/a/b")).map(|d| d.file),
            Some(canon(&last))
        );
        std::fs::remove_file(&last).unwrap();
        #[cfg(unix)]
        {
            let other = t.write("other/analysis_options.yaml", "plugins:\n  x: ^1\n");
            std::os::unix::fs::symlink(t.0.join("other"), t.0.join("outer/a/b/link")).unwrap();
            // Through a link to a folder, and out of a cycle of links.
            std::os::unix::fs::symlink(t.0.join("outer/a/b"), t.0.join("other/back")).unwrap();
            assert_eq!(
                declared_at(&t.0.join("outer/a/b")).map(|d| d.file),
                Some(canon(&other))
            );
            std::fs::remove_file(t.0.join("other/analysis_options.yaml")).unwrap();
            // A link to a file counts as one the server reads, so a declaration.
            std::fs::create_dir_all(t.0.join("outer/a/b/packages")).unwrap();
            std::os::unix::fs::symlink(&other, t.0.join("outer/a/b/packages").join(OPTIONS))
                .unwrap();
            std::fs::remove_file(&nearer).unwrap();
            // Without it the outer file applies again.
            assert_eq!(
                declared_at(&t.0.join("outer/a/b")).map(|d| d.file),
                Some(outer.clone())
            );
            std::fs::remove_file(&outer).unwrap();
            std::os::unix::fs::symlink(&other, t.0.join("outer/a/b/analysis_options.yaml"))
                .unwrap();
            let found = declared_at(&t.0.join("outer/a/b")).unwrap();
            assert_eq!(found.file, canon(&t.0.join("outer/a/b").join(OPTIONS)));
            assert!(found.what.contains("not a regular file"), "{}", found.what);
        }
    }

    #[test]
    fn what_cannot_be_read_counts() {
        let t = Temp::new();
        let root = t.0.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let big = vec![b'#'; crate::tools::READ_LIMIT as usize + 1];
        std::fs::write(root.join(OPTIONS), &big).unwrap();
        let found = declared_at(&root).unwrap();
        assert!(found.what.contains("larger than 8 MB"), "{}", found.what);
        assert!(found.file == canon(&root.join(OPTIONS)));
        std::fs::write(root.join(OPTIONS), b"plugins: \xff\xfe\n").unwrap();
        assert!(declared_at(&root).unwrap().what.contains("cannot be read"));
        // A folder of that name is not an options file.
        std::fs::remove_file(root.join(OPTIONS)).unwrap();
        std::fs::create_dir(root.join(OPTIONS)).unwrap();
        assert_eq!(declared_at(&root), None);
        std::fs::remove_dir(root.join(OPTIONS)).unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/dev/zero", root.join(OPTIONS)).unwrap();
            let found = declared_at(&root).unwrap();
            assert!(found.what.contains("not a regular file"), "{}", found.what);
        }
    }
}
