//! What an Xcode or XcodeGen project says of its targets, how their files are compiled
//! together for the index (swift.rs), and what of a Swift file the other files can see.
//! A project file is data here: names of targets, folders and files, compared with the files
//! found below the root; nothing of it becomes an argument but the module name, which
//! `module_name` reduces to letters, digits and `_`.

use crate::json::Value;
use crate::swift::{hash_bytes, module_name};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// A target as the project file names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    /// `application`, `bundle.unit-test`, `framework`, …
    pub kind: String,
    /// Folders and files, relative to the project's folder.
    pub sources: Vec<String>,
    /// The names of the targets it depends on.
    pub needs: Vec<String>,
}

/// The objects of a `project.pbxproj` by their id.
pub struct Objects(HashMap<String, Value>);
impl Objects {
    pub fn parse(text: &str) -> Option<Self> {
        let Value::Obj(top) = plist(text)? else {
            return None;
        };
        let (_, objects) = top.into_iter().find(|(k, _)| k == "objects")?;
        match objects {
            Value::Obj(all) => Some(Self(all.into_iter().collect())),
            _ => None,
        }
    }
    fn list<'a>(&self, of: &'a Value, key: &str) -> Vec<&'a str> {
        let list = of.get(key).and_then(Value::as_array).unwrap_or(&[]);
        list.iter().filter_map(Value::as_str).collect()
    }
    fn isa(&self, id: &str, isa: &str) -> Option<&Value> {
        self.0.get(id).filter(|o| o.str_at("isa") == Some(isa))
    }
    pub fn targets(&self) -> Vec<Target> {
        let mut parents: HashMap<&str, &str> = HashMap::new();
        for (id, object) in &self.0 {
            for child in self.list(object, "children") {
                parents.insert(child, id);
            }
        }
        // The path of a file or folder: its own below that of the group it is in.
        let path = |id: &str| -> Option<String> {
            let mut parts = Vec::new();
            let mut at = Some(id);
            // A group that holds itself would not end.
            for _ in 0..64 {
                let Some(id) = at else {
                    break;
                };
                let object = self.0.get(id)?;
                parts.extend(object.str_at("path"));
                match object.str_at("sourceTree") {
                    Some("<group>") => at = at.and_then(|id| parents.get(id).copied()),
                    Some("SOURCE_ROOT") => break,
                    _ => return None,
                }
            }
            parts.reverse();
            // Nothing named is not the whole project.
            (!parts.is_empty()).then(|| parts.join("/"))
        };
        let mut natives: Vec<(&String, &Value)> = self
            .0
            .iter()
            .filter(|(_, o)| o.str_at("isa") == Some("PBXNativeTarget"))
            .collect();
        natives.sort_by_key(|(id, _)| *id);
        let name = |target: &Value| {
            let name = target.str_at("name").or(target.str_at("productName"));
            name.unwrap_or("").to_owned()
        };
        natives
            .iter()
            .map(|(_, target)| {
                let mut sources = Vec::new();
                for phase in self.list(target, "buildPhases") {
                    if let Some(phase) = self.isa(phase, "PBXSourcesBuildPhase") {
                        for file in self.list(phase, "files") {
                            let file = self.0.get(file).and_then(|f| f.str_at("fileRef"));
                            sources.extend(file.and_then(path));
                        }
                    }
                }
                // Xcode 16: a folder whose files all belong to the target.
                for folder in self.list(target, "fileSystemSynchronizedGroups") {
                    sources.extend(path(folder));
                }
                let needs = self
                    .list(target, "dependencies")
                    .into_iter()
                    .filter_map(|id| self.0.get(self.0.get(id)?.str_at("target")?))
                    .map(name)
                    .collect();
                let kind = target.str_at("productType").unwrap_or("");
                Target {
                    name: name(target),
                    kind: kind
                        .strip_prefix("com.apple.product-type.")
                        .unwrap_or(kind)
                        .to_owned(),
                    sources,
                    needs,
                }
            })
            .collect()
    }
}

/// An old-style property list (`{ key = value; }`, `( a, b, )`, quoted and bare strings,
/// comments), the form of `project.pbxproj`. `None` for anything else.
pub fn plist(text: &str) -> Option<Value> {
    struct Reader<'a>(&'a [u8], usize);
    impl Reader<'_> {
        fn space(&mut self) {
            loop {
                let rest = &self.0[self.1..];
                let skip = if rest.starts_with(b"/*") {
                    let end = rest.windows(2).skip(2).position(|w| w == b"*/");
                    end.map_or(rest.len(), |n| n + 4)
                } else if rest.starts_with(b"//") {
                    let end = rest.iter().position(|b| *b == b'\n');
                    end.unwrap_or(rest.len())
                } else {
                    let end = rest.iter().position(|b| !b.is_ascii_whitespace());
                    end.unwrap_or(rest.len())
                };
                if skip == 0 {
                    return;
                }
                self.1 += skip;
            }
        }
        fn take(&mut self, byte: u8) -> bool {
            self.space();
            let there = self.0.get(self.1) == Some(&byte);
            self.1 += usize::from(there);
            there
        }
        fn string(&mut self) -> Option<String> {
            let quoted = self.take(b'"');
            let mut out = Vec::new();
            while let Some(&b) = self.0.get(self.1) {
                if quoted && b == b'"' {
                    self.1 += 1;
                    return String::from_utf8(out).ok();
                }
                if quoted && b == b'\\' {
                    self.1 += 1;
                    out.push(match self.0.get(self.1)? {
                        b'n' => b'\n',
                        b't' => b'\t',
                        other => *other,
                    });
                } else if quoted || b.is_ascii_alphanumeric() || b"_$/:.-".contains(&b) {
                    out.push(b);
                } else {
                    break;
                }
                self.1 += 1;
            }
            (!quoted && !out.is_empty())
                .then(|| String::from_utf8(out).ok())
                .flatten()
        }
        fn value(&mut self, depth: usize) -> Option<Value> {
            if depth > 32 {
                return None;
            }
            if self.take(b'{') {
                let mut out = Vec::new();
                while !self.take(b'}') {
                    let key = self.string()?;
                    let value = self.take(b'=').then(|| self.value(depth + 1))??;
                    out.push((key, value));
                    self.take(b';').then_some(())?;
                }
                return Some(Value::Obj(out));
            }
            if self.take(b'(') {
                let mut out = Vec::new();
                while !self.take(b')') {
                    out.push(self.value(depth + 1)?);
                    if !self.take(b',') {
                        return self.take(b')').then_some(Value::Arr(out));
                    }
                }
                return Some(Value::Arr(out));
            }
            self.string().map(Value::Str)
        }
    }
    Reader(text.as_bytes(), 0).value(0)
}

/// Files compiled together as one module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// Stable from one run to the next: the folder of its build and its units are named by it.
    pub name: String,
    pub module: String,
    pub files: Vec<PathBuf>,
}
/// How the files of a project are compiled: for the index (`builds`), and each opened file
/// for its own diagnostics (`views`: with the files of its target only).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub builds: Vec<Group>,
    pub views: Vec<Group>,
    /// The modules of several targets, which can be built target by target as well.
    pub joined: BTreeSet<String>,
}
/// More versions of one file name than this in one module are not told apart.
const VARIANTS: usize = 16;

/// The targets of a project as modules. Targets that share a file, or of which one uses the
/// other's code, are one module: a declaration then has one USR, whoever uses it. Such a
/// module is built at once, unless its targets have files of one name (swiftc refuses two)
/// or it is in `split` (they declare one name twice): then target by target. A file no
/// target names is compiled with the app.
pub fn layout(
    root: &Path,
    files: &[PathBuf],
    targets: &[Target],
    module: &str,
    split: &BTreeSet<String>,
) -> Result<Layout, String> {
    let mut own: Vec<BTreeSet<usize>> = targets
        .iter()
        .map(|target| {
            let sources: Vec<PathBuf> = target.sources.iter().map(|s| below(root, s)).collect();
            let named = |f: &PathBuf| sources.iter().any(|s| f.starts_with(s));
            (0..files.len()).filter(|&i| named(&files[i])).collect()
        })
        .collect();
    let app = targets.iter().position(|t| t.kind == "application");
    let mut needs: Vec<Vec<usize>> = targets
        .iter()
        .map(|t| {
            let kind = |i: usize| targets[i].kind.as_str();
            t.needs
                .iter()
                .filter_map(|n| targets.iter().position(|t| t.name == *n))
                .filter(|&i| {
                    // An app does not see the code of an extension it embeds.
                    t.kind.ends_with("unit-test")
                        || kind(i).contains("framework")
                        || kind(i).contains("library")
                })
                .collect()
        })
        .collect();
    let mut names: Vec<String> = targets.iter().map(|t| t.name.clone()).collect();
    let rest: BTreeSet<usize> = (0..files.len())
        .filter(|i| !own.iter().any(|o| o.contains(i)))
        .collect();
    if !rest.is_empty() {
        needs.push(
            app.or((!targets.is_empty()).then_some(0))
                .into_iter()
                .collect(),
        );
        own.push(rest);
        names.push(String::new());
    }
    // What each target is compiled with: its files and those of the targets it uses.
    let count = own.len();
    let mut with: Vec<BTreeSet<usize>> = Vec::new();
    let mut joined: Vec<usize> = (0..count).collect();
    for i in 0..count {
        let mut seen = BTreeSet::from([i]);
        let mut next = vec![i];
        while let Some(t) = next.pop() {
            next.extend(needs[t].iter().filter(|n| seen.insert(**n)));
        }
        for &t in &seen {
            join(&mut joined, i, t);
        }
        with.push(seen.iter().flat_map(|&t| own[t].iter().copied()).collect());
    }
    for a in 0..count {
        for b in 0..a {
            if own[a].intersection(&own[b]).next().is_some() {
                join(&mut joined, a, b);
            }
        }
    }
    let mut out = Layout::default();
    let mut modules = BTreeSet::new();
    for first in 0..count {
        let members: Vec<usize> = (first..count)
            .filter(|&i| joined[i] == joined[first])
            .collect();
        if (0..first).any(|i| joined[i] == joined[first]) {
            continue;
        }
        let name = match app.filter(|a| members.contains(a)) {
            Some(app) => module_name(&names[app]),
            None if names[first].is_empty() => module.to_owned(),
            None => module_name(&names[first]),
        };
        let mut unique = name.clone();
        for n in 2.. {
            if modules.insert(unique.clone()) {
                break;
            }
            unique = format!("{name}_{n}");
        }
        let paths =
            |set: &BTreeSet<usize>| set.iter().map(|&i| files[i].clone()).collect::<Vec<_>>();
        let mut views = Vec::new();
        for &i in &members {
            if !with[i].is_empty() {
                let name = format!("{unique}/{}", names[i]);
                views.extend(variants(&name, &unique, &paths(&with[i]))?);
            }
        }
        let all: BTreeSet<usize> = members
            .iter()
            .flat_map(|&i| own[i].iter().copied())
            .collect();
        if all.is_empty() {
            continue;
        }
        if members.len() > 1 {
            out.joined.insert(unique.clone());
        }
        let whole = variants(&unique, &unique, &paths(&all))?;
        if members.len() > 1 && (whole.len() > 1 || split.contains(&unique)) {
            // A target whose files are all compiled with another one needs no build.
            for (n, view) in views.iter().enumerate() {
                let covered = views.iter().enumerate().any(|(m, other)| {
                    let within = view.files.iter().all(|f| other.files.contains(f));
                    m != n && within && (other.files.len() > view.files.len() || m < n)
                });
                if !covered {
                    out.builds.push(view.clone());
                }
            }
        } else {
            out.builds.extend(whole);
        }
        out.views.extend(views);
    }
    Ok(out)
}
fn join(joined: &mut [usize], a: usize, b: usize) {
    let (from, to) = (joined[a].max(joined[b]), joined[a].min(joined[b]));
    for j in joined {
        if *j == from {
            *j = to;
        }
    }
}
/// `path` below `root`, `.` and `..` resolved as text. What it names outside is no source.
fn below(root: &Path, path: &str) -> PathBuf {
    let mut out = root.to_path_buf();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            part => out.push(part),
        }
    }
    out
}
/// swiftc takes no two files of one name in a module. Of files that have one, each version
/// gets a group with the others that lie nearest to it: a use is resolved in the group with
/// the version it means, and the index holds what all of them found.
fn variants(name: &str, module: &str, files: &[PathBuf]) -> Result<Vec<Group>, String> {
    let mut named: BTreeMap<&std::ffi::OsStr, Vec<&PathBuf>> = BTreeMap::new();
    for file in files {
        named
            .entry(file.file_name().unwrap_or_default())
            .or_default()
            .push(file);
    }
    let group = |name: String, mut files: Vec<PathBuf>| {
        files.sort();
        Group {
            name,
            module: module.to_owned(),
            files,
        }
    };
    let twice: Vec<&Vec<&PathBuf>> = named.values().filter(|v| v.len() > 1).collect();
    if twice.is_empty() {
        return Ok(vec![group(name.to_owned(), files.to_vec())]);
    }
    let folders: BTreeSet<&Path> = twice
        .iter()
        .flat_map(|v| v.iter().filter_map(|f| f.parent()))
        .collect();
    let mut out: Vec<Group> = Vec::new();
    for folder in folders {
        let near = |f: &Path| {
            let same = f.components().zip(folder.components());
            same.take_while(|(a, b)| a == b).count()
        };
        let chosen = named
            .values()
            .filter_map(|v| {
                v.iter()
                    .rev()
                    .max_by_key(|f| (near(f), std::cmp::Reverse(f.components().count())))
            })
            .map(|f| (*f).clone())
            .collect();
        let next = group(format!("{name}#{}", folder.display()), chosen);
        if !out.iter().any(|g| g.files == next.files) {
            out.push(next);
        }
    }
    if out.len() > VARIANTS {
        return Err(format!(
            "{} files of the module {module} share their names with others, in more than {VARIANTS} folders ({}, …); swiftc takes no two files of one name in a module",
            twice.iter().map(|v| v.len()).sum::<usize>(),
            twice[0][0].display()
        ));
    }
    Ok(out)
}

/// A hash of what other files can see of a Swift file: its text without comments and
/// without the bodies of functions and of computed properties that only return a value. A
/// change that leaves it as it was concerns no other file. `None` where the text is not
/// read with certainty (a `/` that may begin a regular expression, brackets that do not
/// match): then every change counts.
pub fn interface(text: &str) -> Option<u64> {
    let bytes = text.as_bytes();
    /// The end of a string literal that begins at `i` (at a `#` or a quote).
    fn string(b: &[u8], mut i: usize, depth: usize) -> Option<usize> {
        let hashes = b[i..].iter().take_while(|c| **c == b'#').count();
        i += hashes;
        let long = b[i..].starts_with(b"\"\"\"");
        i += if long { 3 } else { 1 };
        let marked =
            |at: usize| b.len() >= at + hashes && b[at..at + hashes].iter().all(|c| *c == b'#');
        while i < b.len() {
            match b[i] {
                b'"' if long && !b[i..].starts_with(b"\"\"\"") => i += 1,
                b'"' => {
                    let end = i + if long { 3 } else { 1 };
                    if marked(end) {
                        return Some(end + hashes);
                    }
                    i += 1;
                }
                b'\\' if marked(i + 1) => {
                    i += 1 + hashes;
                    if b.get(i) == Some(&b'(') {
                        i = skip(b, i, depth + 1)?;
                    } else {
                        i += 1;
                    }
                }
                b'\n' if !long => return None,
                _ => i += 1,
            }
        }
        None
    }
    /// The end of a comment or string that begins at `i`, if one does.
    fn literal(b: &[u8], i: usize, depth: usize) -> Option<Option<usize>> {
        let rest = &b[i..];
        if rest.starts_with(b"//") {
            let end = rest.iter().position(|c| *c == b'\n');
            return Some(Some(i + end.unwrap_or(rest.len())));
        }
        if rest.starts_with(b"/*") {
            let (mut n, mut level) = (2, 1);
            while level > 0 {
                let rest = rest.get(n..).filter(|r| !r.is_empty())?;
                level += i32::from(rest.starts_with(b"/*"));
                level -= i32::from(rest.starts_with(b"*/"));
                n += if rest.starts_with(b"/*") || rest.starts_with(b"*/") {
                    2
                } else {
                    1
                };
            }
            return Some(Some(i + n));
        }
        let quote = rest.iter().find(|c| **c != b'#') == Some(&b'"');
        if rest[0] == b'"' || rest[0] == b'#' && quote {
            return string(b, i, depth).map(Some);
        }
        if rest[0] == b'/' {
            let space = |c: Option<&u8>| c.is_some_and(|c| c.is_ascii_whitespace());
            if !(i > 0 && space(b.get(i - 1)) && space(b.get(i + 1))) {
                return None;
            }
        }
        Some(None)
    }
    /// The end of the bracket that opens at `i`.
    fn skip(b: &[u8], mut i: usize, depth: usize) -> Option<usize> {
        if depth > 32 {
            return None;
        }
        let mut open = Vec::new();
        loop {
            b.get(i)?;
            if let Some(end) = literal(b, i, depth)? {
                i = end;
                continue;
            }
            match b[i] {
                b'(' | b'[' | b'{' => open.push(b[i]),
                b')' | b']' | b'}' => {
                    let same = matches!(
                        (open.pop()?, b[i]),
                        (b'(', b')') | (b'[', b']') | (b'{', b'}')
                    );
                    if !same {
                        return None;
                    }
                    if open.is_empty() {
                        return Some(i + 1);
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
    #[derive(PartialEq)]
    enum Pending {
        No,
        Function,
        Property,
    }
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80;
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let (mut i, mut braces, mut pending) = (0, 0usize, Pending::No);
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() || bytes[i..].starts_with(b"//") || bytes[i..].starts_with(b"/*")
        {
            let start = i;
            while i < bytes.len() {
                if bytes[i].is_ascii_whitespace() {
                    i += 1;
                } else if bytes[i..].starts_with(b"//") || bytes[i..].starts_with(b"/*") {
                    i = literal(bytes, i, 0)??;
                } else {
                    break;
                }
            }
            out.push(if bytes[start..i].contains(&b'\n') {
                b'\n'
            } else {
                b' '
            });
            continue;
        }
        if let Some(end) = literal(bytes, i, 0)? {
            out.extend(&bytes[i..end]);
            i = end;
            continue;
        }
        if ident(b) || b == b'`' {
            let start = i;
            i += 1;
            while i < bytes.len() && (ident(bytes[i]) || b == b'`' && bytes[i] != b'`') {
                i += 1;
            }
            i += usize::from(b == b'`');
            let word = bytes.get(start..i)?;
            let member = out.last() == Some(&b'.');
            match word {
                b"func" | b"init" | b"deinit" if !member => pending = Pending::Function,
                b"var" => pending = Pending::Property,
                b"let" | b"subscript" | b"case" | b"struct" | b"class" | b"enum" | b"actor"
                | b"extension" | b"protocol" | b"typealias" | b"associatedtype" | b"import"
                | b"macro" | b"operator" | b"precedencegroup" => pending = Pending::No,
                _ => {}
            }
            out.extend(word);
            continue;
        }
        match b {
            b'(' | b'[' => {
                let end = skip(bytes, i, 0)?;
                out.extend(&bytes[i..end]);
                i = end;
                continue;
            }
            b'{' => {
                let body = &bytes[i + 1..];
                let at = body.iter().position(|c| !c.is_ascii_whitespace());
                let first = &body[at.unwrap_or(body.len())..];
                let word: Vec<u8> = first.iter().copied().take_while(|c| ident(*c)).collect();
                let returns = !word.is_empty()
                    && ![
                        &b"get"[..],
                        b"set",
                        b"willSet",
                        b"didSet",
                        b"mutating",
                        b"nonmutating",
                        b"nonisolated",
                        b"borrowing",
                        b"consuming",
                        b"yielding",
                        b"read",
                        b"modify",
                        b"init",
                        b"_read",
                        b"_modify",
                        b"unsafeAddress",
                        b"unsafeMutableAddress",
                        b"isolated",
                        b"__consuming",
                    ]
                    .contains(&&word[..]);
                if pending == Pending::Function || pending == Pending::Property && returns {
                    i = skip(bytes, i, 0)?;
                    out.extend(b"{}");
                    pending = Pending::No;
                    continue;
                }
                braces += 1;
                pending = Pending::No;
            }
            b'}' => {
                braces = braces.checked_sub(1)?;
                pending = Pending::No;
            }
            b')' | b']' => return None,
            b';' => pending = Pending::No,
            b'=' if pending == Pending::Property => pending = Pending::No,
            _ => {}
        }
        out.push(b);
        i += 1;
    }
    (braces == 0).then(|| hash_bytes(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(name: &str, kind: &str, sources: &[&str], needs: &[&str]) -> Target {
        let all = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
        Target {
            name: name.to_owned(),
            kind: kind.to_owned(),
            sources: all(sources),
            needs: all(needs),
        }
    }
    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(|n| Path::new("/p").join(n)).collect()
    }
    fn plan(files: &[&str], targets: &[Target], split: &[&str]) -> Layout {
        let split = split.iter().map(|s| s.to_string()).collect();
        layout(Path::new("/p"), &paths(files), targets, "Whole", &split).unwrap()
    }
    /// The groups as `module: file file`, relative to `/p`.
    fn shown(groups: &[Group]) -> Vec<String> {
        groups
            .iter()
            .map(|g| {
                let names: Vec<_> = g
                    .files
                    .iter()
                    .map(|f| {
                        f.strip_prefix("/p")
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/")
                    })
                    .collect();
                format!("{}: {}", g.module, names.join(" "))
            })
            .collect()
    }

    #[test]
    fn targets_become_modules() {
        // No target known: all of it is one module.
        let all = plan(&["a.swift", "b/b.swift"], &[], &[]);
        assert_eq!(shown(&all.builds), ["Whole: a.swift b/b.swift"]);
        assert_eq!(shown(&all.views), ["Whole: a.swift b/b.swift"]);
        assert!(all.joined.is_empty());
        // Two targets with nothing in common, each with a Config.swift.
        let two = [
            target("App", "application", &["App"], &[]),
            target("Tool", "tool", &["Tool/"], &[]),
        ];
        let files = [
            "App/Config.swift",
            "App/a.swift",
            "Tool/Config.swift",
            "Tool/main.swift",
        ];
        let both = plan(&files, &two, &[]);
        let apart = [
            "App: App/Config.swift App/a.swift",
            "Tool: Tool/Config.swift Tool/main.swift",
        ];
        assert_eq!(shown(&both.builds), apart);
        assert_eq!(shown(&both.views), apart);
        // An app, its extension with shared sources, and its tests; a file of no target.
        let four = [
            target("Tests", "bundle.unit-test", &["Tests"], &["My App"]),
            target("My App", "application", &["App", "Shared"], &["Ext"]),
            target(
                "Ext",
                "app-extension",
                &["Ext", "./x/../Shared/s.swift"],
                &[],
            ),
        ];
        let files = [
            "App/a.swift",
            "Ext/e.swift",
            "Shared/s.swift",
            "Tests/t.swift",
            "loose.swift",
        ];
        let whole = plan(&files, &four, &[]);
        assert_eq!(
            shown(&whole.builds),
            ["My_App: App/a.swift Ext/e.swift Shared/s.swift Tests/t.swift loose.swift"]
        );
        let views = [
            "My_App: App/a.swift Shared/s.swift Tests/t.swift",
            "My_App: App/a.swift Shared/s.swift",
            "My_App: Ext/e.swift Shared/s.swift",
            "My_App: App/a.swift Shared/s.swift loose.swift",
        ];
        assert_eq!(shown(&whole.views), views);
        assert!(whole.joined.contains("My_App"));
        // Told apart, the app itself needs no build: its files are in that of the tests.
        let parts = plan(&files, &four, &["My_App"]);
        assert_eq!(shown(&parts.builds), [views[0], views[2], views[3]]);
        assert_eq!(shown(&parts.views), views);
        // The same because swiftc takes no two files of one name.
        let files = ["App/x.swift", "Ext/x.swift", "Shared/s.swift"];
        assert_eq!(
            shown(&plan(&files, &four, &[]).builds),
            [
                "My_App: App/x.swift Shared/s.swift",
                "My_App: Ext/x.swift Shared/s.swift"
            ]
        );
        // Two modules of one name stay apart, and a target may need itself.
        let same = [
            target("A-", "tool", &["a"], &["A-"]),
            target("A+", "tool", &["b"], &["nobody"]),
        ];
        assert_eq!(
            shown(&plan(&["a/a.swift", "b/b.swift"], &same, &[]).builds),
            ["A: a/a.swift", "A_2: b/b.swift"]
        );
    }

    #[test]
    fn files_of_one_name_without_targets() {
        let files = [
            "App/Config.swift",
            "App/Deep/main.swift",
            "Tool/Config.swift",
            "Tool/main.swift",
            "common.swift",
        ];
        let layout = plan(&files, &[], &[]);
        assert_eq!(
            shown(&layout.builds),
            [
                "Whole: App/Config.swift App/Deep/main.swift common.swift",
                "Whole: Tool/Config.swift Tool/main.swift common.swift",
            ]
        );
        let names: BTreeSet<_> = layout.builds.iter().map(|g| &g.name).collect();
        assert_eq!(names.len(), 2);
        let many: Vec<PathBuf> = (0..20)
            .map(|n| PathBuf::from(format!("/p/{n}/main.swift")))
            .collect();
        let why = layout_error(&many);
        assert!(
            why.contains("main.swift") && why.contains("20 files"),
            "{why}"
        );
    }
    fn layout_error(files: &[PathBuf]) -> String {
        layout(Path::new("/p"), files, &[], "M", &BTreeSet::new()).unwrap_err()
    }

    #[test]
    fn property_lists() {
        let text =
            "// !$*UTF8*$!\n{ a = b; \"c d\" = ( 1, /* x */ \"q\\\"\\n\", ); e = { }; f = (g); }\n";
        assert_eq!(
            plist(text).map(|v| crate::json::to_string(&v)),
            Some(r#"{"a":"b","c d":["1","q\"\n"],"e":{},"f":["g"]}"#.to_owned())
        );
        for bad in [
            "",
            "{ a = b }",
            "{ a b; }",
            "{ a = \"b; }",
            "( a",
            "{ a = ; }",
            "/* {",
        ] {
            assert_eq!(plist(bad), None, "{bad}");
        }
        assert_eq!(plist(&"(".repeat(100_000)), None);
    }

    #[test]
    fn targets_of_an_xcode_project() {
        let text = r#"// !$*UTF8*$!
{ objects = {
  T1 = { isa = PBXNativeTarget; name = App; buildPhases = ( S1, R1 ); dependencies = ( D1 );
         productType = "com.apple.product-type.application"; };
  T2 = { isa = PBXNativeTarget; name = "App Ext"; buildPhases = ( S2 ); fileSystemSynchronizedGroups = ( Y );
         productType = "com.apple.product-type.app-extension"; };
  D1 = { isa = PBXTargetDependency; target = T2; };
  S1 = { isa = PBXSourcesBuildPhase; files = ( B1, B2, B3, B4, B5 ); };
  S2 = { isa = PBXSourcesBuildPhase; files = ( B2 ); };
  R1 = { isa = PBXResourcesBuildPhase; files = ( B9 ); };
  B1 = { isa = PBXBuildFile; fileRef = F1; };
  B2 = { isa = PBXBuildFile; fileRef = F2; };
  B3 = { isa = PBXBuildFile; fileRef = F3; };
  B4 = { isa = PBXBuildFile; fileRef = F4; };
  B5 = { isa = PBXBuildFile; fileRef = GONE; };
  B9 = { isa = PBXBuildFile; fileRef = F1; };
  F1 = { isa = PBXFileReference; path = "a b.swift"; sourceTree = "<group>"; };
  F2 = { isa = PBXFileReference; path = Shared/s.swift; sourceTree = SOURCE_ROOT; };
  F3 = { isa = PBXFileReference; path = /etc/x.swift; sourceTree = "<absolute>"; };
  F4 = { isa = PBXFileReference; path = l.swift; sourceTree = "<group>"; };
  G0 = { isa = PBXGroup; children = ( G1, Y ); sourceTree = "<group>"; };
  G1 = { isa = PBXGroup; children = ( F1 ); path = App; sourceTree = "<group>"; };
  L = { isa = PBXGroup; children = ( L, F4 ); path = l; sourceTree = "<group>"; };
  Y = { isa = PBXFileSystemSynchronizedRootGroup; path = Ext; sourceTree = "<group>"; };
}; }"#;
        let mut targets = Objects::parse(text).unwrap().targets();
        // A group that holds itself ends somewhere, and names no file there is.
        assert!(targets[0].sources.pop().unwrap().ends_with("l/l.swift"));
        assert_eq!(
            targets,
            [
                target(
                    "App",
                    "application",
                    &["App/a b.swift", "Shared/s.swift"],
                    &["App Ext"]
                ),
                target("App Ext", "app-extension", &["Shared/s.swift", "Ext"], &[]),
            ]
        );
    }

    #[test]
    fn what_other_files_see() {
        let seen = |text: &str| interface(text).unwrap_or_else(|| panic!("not read: {text}"));
        let base = "import A\nstruct S {\n  var a: Int { 1 }\n  func f(x: Int = 2) -> Int { return x }\n  init() { a() }\n}\n";
        for (from, to) in [
            ("{ return x }", "{ let y = { \"}\" }; return y / x }"),
            (
                "{ return x }",
                "{\n  // }\n  /* } /* */ */ return \"\\(g(\"}\"))\" }",
            ),
            ("{ return x }", "{ \"\"\"\n } \"\n\"\"\"; #\"}\"\\\"# }"),
            ("{ 1 }", "{ if b { 2 } }"),
            ("{ a() }", "{}"),
            ("import A\n", "import A // why\n"),
        ] {
            assert!(base.contains(from), "{from}");
            assert_eq!(seen(base), seen(&base.replace(from, to)), "{to}");
        }
        for (from, to) in [
            ("x: Int = 2", "x: Int = 3"),
            ("x: Int = 2", "x: Int = 2, y: Int = 0"),
            ("-> Int", "-> String"),
            ("var a: Int { 1 }", "var a: Int { get { 1 } }"),
            ("var a: Int { 1 }", "var a = 1"),
            ("struct S", "class S"),
            ("}\n", "}\nfunc g() {}\n"),
        ] {
            assert_ne!(seen(base), seen(&base.replacen(from, to, 1)), "{to}");
        }
        for (a, b) in [
            // No body: the braces after it are another declaration's.
            (
                "protocol P { func f()\n var x: Int { get } }",
                "protocol P { func f()\n var x: Int { get set } }",
            ),
            (
                "protocol P { init()\n subscript(i: Int) -> Int { get } }",
                "protocol P { init()\n subscript(i: Int) -> Int { get set } }",
            ),
            (
                "protocol P { func f()\n var `init`: Int { get } }",
                "protocol P { func f()\n var `init`: Int { get set } }",
            ),
            // The type of a value comes from what it is given.
            ("let x = { 1 }()", "let x = { 1.0 }()"),
            ("var x = f { 1 }", "var x = f { 2 }"),
            ("let x = S.init { 1 }", "let x = S.init { 2 }"),
            ("let s = \"a\"", "let s = \"b\""),
        ] {
            assert_ne!(seen(a), seen(b), "{b}");
        }
        for text in [
            "let r = /{/\nfunc f() {}",
            "func f() { a /{/ }",
            "func f() {",
            "}",
            "func f( {}",
            "let s = \"a\n\"",
            "/* a",
            "func f() { ( ] }",
        ] {
            assert_eq!(interface(text), None, "{text}");
        }
        assert_eq!(interface(&"(".repeat(100_000)), None);
        assert_eq!(interface(&"\"\\(".repeat(100_000)), None);
    }
}
