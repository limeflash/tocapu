# c5 — ripgrep

Commit: `3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f` · Tool: Serena · Date: 2026-12-14T14:08:03Z · OS: windows · Language: rust · Source: https://github.com/BurntSushi/ripgrep

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| crates/cli/src/decompress.rs /DecompressionCommand | 18.575 | true | true |
Left behind: []
| crates/cli/src/decompress.rs /resolve_binary | 13.388 | true | true |
Left behind: []
| crates/cli/src/pattern.rs /patterns_from_reader | 12.298 | true | true |
Left behind: []

Passed: 38; failed: 12; refused: 1; eligible candidates: 652; median references: 0.190 s
Removed: uniqueness 1262; name length/shape 845; bindings 115; quotes 47; fewer than two lines 490

## Failures

- crates/core/flags/defs.rs | /Count | missing: crates/core/flags/complete/powershell.rs:16:     for ($i = 1; $i -lt $commandElements.Count; $i++) { ; crates/core/flags/defs.rs:1253: impl Flag for Count { ; crates/core/flags/defs.rs:1300:         args.mode.update(Mode::Search(SearchMode::Count)); ; crates/core/flags/defs.rs:1312:     assert_eq!(Mode::Search(SearchMode::Count), args.mode); ; crates/core/flags/defs.rs:1315:     assert_eq!(Mode::Search(SearchMode::Count), args.mode); ; crates/core/flags/defs.rs:1318:     assert_eq!(Mode::Search(SearchMode::Count), args.mode); ; crates/core/flags/defs.rs:1321:     assert_eq!(Mode::Search(SearchMode::Count), args.mode); ; crates/core/flags/hiargs.rs:135:                     *mode = SearchMode::Count; ; crates/core/flags/hiargs.rs:138:                 SearchMode::Count if low.only_matching => { ; crates/core/flags/hiargs.rs:223:                 | SearchMode::Count ; crates/core/flags/hiargs.rs:588:                 | SearchMode::Count ; crates/core/flags/hiargs.rs:600:                 SearchMode::Count => SummaryKind::Count, ; crates/core/flags/lowargs.rs:209:     Count, ; crates/printer/src/summary.rs:45:             kind: SummaryKind::Count, ; crates/printer/src/summary.rs:67:     Count, ; crates/printer/src/summary.rs:110:             Count | CountMatches | QuietWithMatch | QuietWithoutMatch => false, ; crates/printer/src/summary.rs:121:             Count | PathWithMatch | PathWithoutMatch | QuietWithMatch ; crates/printer/src/summary.rs:133:             Count | CountMatches | PathWithoutMatch | QuietWithoutMatch => { ; crates/printer/src/summary.rs:766:             SummaryKind::Count => { ; crates/printer/src/summary.rs:853:             .kind(SummaryKind::Count) ; crates/printer/src/summary.rs:868:             .kind(SummaryKind::Count) ; crates/printer/src/summary.rs:888:             .kind(SummaryKind::Count) ; crates/printer/src/summary.rs:907:             .kind(SummaryKind::Count) ; crates/printer/src/summary.rs:927:             .kind(SummaryKind::Count) ; crates/printer/src/summary.rs:947:             .kind(SummaryKind::Count) ; crates/printer/src/summary.rs:967:             .kind(SummaryKind::Count) ; crates/printer/src/summary.rs:987:             .kind(SummaryKind::Count) ; crates/printer/src/summary.rs:1007:             .kind(SummaryKind::Count) | extra: 
- crates/core/flags/defs.rs | /MaxColumns | missing: crates/core/flags/defs.rs:4127: impl Flag for MaxColumns { | extra: 
- crates/core/flags/defs.rs | /NoIgnoreMessages | missing: crates/core/flags/defs.rs:4949: impl Flag for NoIgnoreMessages { | extra: 
- crates/core/flags/defs.rs | /Pretty | missing: crates/core/flags/defs.rs:6006: impl Flag for Pretty { | extra: 
- crates/core/flags/defs.rs | /TypeList | missing: crates/core/flags/defs.rs:7543: impl Flag for TypeList { | extra: 
- crates/globset/src/lib.rs | /RegexSetStrategy | missing: crates/globset/src/lib.rs:1009: impl RegexSetStrategy { | extra: 
- crates/ignore/src/gitignore.rs | /expand_tilde | missing:  | extra: crates/ignore/src/gitignore.rs:742:     std::str::from_utf8(candidate).ok().map(|s| PathBuf::from(expand_tilde(s))) ; crates/ignore/src/gitignore.rs:989:         assert_eq!(path_string(got), super::expand_tilde("~/foo/bar"));
- crates/ignore/src/incremental.rs | /impl IncrementalIgnore/matched_with_errors | missing:  | extra: crates/ignore/src/incremental.rs:1223:         let (mat, err) = m.matched_with_errors("ignored", false);
- crates/ignore/src/walk.rs | /WalkEventIter | missing: crates/ignore/src/walk.rs:1327: impl From<WalkDir> for WalkEventIter { ; crates/ignore/src/walk.rs:1333: impl Iterator for WalkEventIter { | extra: 
- crates/regex/src/literal.rs | /impl TSeq/is_inexact | missing: crates/regex/src/literal.rs:521:         self.seq.is_inexact() | extra: 
- crates/regex/src/literal.rs | /impl TSeq/singleton | missing: crates/regex/src/literal.rs:456:         TSeq { seq: Seq::singleton(lit), prefix: true } | extra: 
- crates/searcher/src/line_buffer.rs | /LineBufferReader | missing: crates/searcher/src/line_buffer.rs:213: impl<'b, R: io::Read> LineBufferReader<'b, R> { | extra: 

## Refusals

- crates/core/flags/defs.rs | /test_glob | declaration line not found
