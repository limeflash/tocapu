# c1 — ripgrep

Commit: `3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f` · Tool: tocapu · Date: 2026-12-15T01:18:11Z · OS: windows · Language: rust · Source: https://github.com/BurntSushi/ripgrep

Files: 91; symbols seen: 4602; passed: 4395; failed: 0; refused: 207

By kind (passed, failed, refused): {"Constant": (78, 0, 2), "Enum": (72, 0, 0), "Function": (1028, 0, 36), "Interface": (6, 0, 1), "Method": (1568, 0, 2), "Struct": (255, 0, 0), "field": (859, 0, 140), "impl": (375, 0, 19), "module": (106, 0, 7), "typeparameter": (48, 0, 0)}

## Failures


## First 50 refusals

- crates/cli/src/decompress.rs | /DecompressionMatcherBuilder/defaults | field | ambiguous/not found: 2 matches
- crates/cli/src/decompress.rs | /DecompressionReaderBuilder/matcher | field | ambiguous/not found: 2 matches
- crates/cli/src/decompress.rs | /tests/PRESENT_BIN | Constant | ambiguous/not found: 2 matches
- crates/cli/src/decompress.rs | /tests/PRESENT_BIN | Constant | ambiguous/not found: 2 matches
- crates/cli/src/lib.rs | /is_readable_stdin/imp | Function | ambiguous/not found: 3 matches
- crates/cli/src/lib.rs | /is_readable_stdin/imp | Function | ambiguous/not found: 3 matches
- crates/cli/src/lib.rs | /is_readable_stdin/imp | Function | ambiguous/not found: 3 matches
- crates/cli/src/pattern.rs | /InvalidPatternError/valid_up_to | field | ambiguous/not found: 2 matches
- crates/cli/src/process.rs | /CommandReaderBuilder/async_stderr | field | ambiguous/not found: 2 matches
- crates/core/flags/config.rs | /tests/error | Function | ambiguous/not found: 2 matches
- crates/core/flags/config.rs | /tests/error | Function | ambiguous/not found: 2 matches
- crates/core/flags/hiargs.rs | /HiArgs/mode | field | ambiguous/not found: 2 matches
- crates/core/flags/hiargs.rs | /HiArgs/quiet | field | ambiguous/not found: 2 matches
- crates/core/flags/hiargs.rs | /HiArgs/quit_after_match | field | ambiguous/not found: 2 matches
- crates/core/flags/hiargs.rs | /HiArgs/sort | field | ambiguous/not found: 2 matches
- crates/core/flags/hiargs.rs | /HiArgs/stats | field | ambiguous/not found: 2 matches
- crates/core/flags/hiargs.rs | /HiArgs/threads | field | ambiguous/not found: 2 matches
- crates/core/flags/hiargs.rs | /HiArgs/types | field | ambiguous/not found: 2 matches
- crates/core/flags/hiargs.rs | /impl HiArgs | impl | missing body
- crates/core/flags/lowargs.rs | /TypeChange/Clear/name | field | missing body
- crates/core/flags/lowargs.rs | /TypeChange/Add/def | field | missing body
- crates/core/flags/lowargs.rs | /TypeChange/Select/name | field | missing body
- crates/core/flags/lowargs.rs | /TypeChange/Negate/name | field | missing body
- crates/core/haystack.rs | /HaystackBuilder/strip_dot_prefix | field | ambiguous/not found: 2 matches
- crates/core/main.rs | /search | module | ambiguous/not found: 2 matches
- crates/core/main.rs | /search | Function | ambiguous/not found: 2 matches
- crates/core/search.rs | /SearchResult/has_match | field | ambiguous/not found: 2 matches
- crates/core/search.rs | /SearchResult/stats | field | ambiguous/not found: 2 matches
- crates/core/search.rs | /SearchWorker/printer | field | ambiguous/not found: 2 matches
- crates/globset/src/glob.rs | /Glob/glob | field | ambiguous/not found: 2 matches
- crates/globset/src/glob.rs | /Token/Class/negated | field | missing body
- crates/globset/src/glob.rs | /Token/Class/ranges | field | missing body
- crates/globset/src/glob.rs | /tests | module | missing body
- crates/globset/src/lib.rs | /debug | Function | ambiguous/not found: 2 matches
- crates/globset/src/lib.rs | /debug | Function | ambiguous/not found: 2 matches
- crates/globset/src/lib.rs | /Error/glob | field | ambiguous/not found: 2 matches
- crates/globset/src/lib.rs | /Error/kind | field | ambiguous/not found: 2 matches
- crates/globset/src/lib.rs | /GlobSet/len | field | ambiguous/not found: 2 matches
- crates/globset/src/pathutil.rs | /normalize_path | Function | ambiguous/not found: 2 matches
- crates/globset/src/pathutil.rs | /normalize_path | Function | ambiguous/not found: 2 matches
- crates/ignore/src/dir.rs | /Ignore/absolute_base | field | ambiguous/not found: 2 matches
- crates/ignore/src/dir.rs | /impl Ignore | impl | missing body
- crates/ignore/src/dir.rs | /IgnoreBuilder/overrides | field | ambiguous/not found: 2 matches
- crates/ignore/src/dir.rs | /IgnoreBuilder/types | field | ambiguous/not found: 2 matches
- crates/ignore/src/dir.rs | /tests | module | missing body
- crates/ignore/src/gitignore.rs | /Glob/from | field | ambiguous/not found: 2 matches
- crates/ignore/src/gitignore.rs | /Glob/original | field | ambiguous/not found: 2 matches
- crates/ignore/src/gitignore.rs | /Glob/actual | field | ambiguous/not found: 2 matches
- crates/ignore/src/gitignore.rs | /Glob/is_whitelist | field | ambiguous/not found: 2 matches
- crates/ignore/src/gitignore.rs | /Glob/is_only_dir | field | ambiguous/not found: 2 matches

Wall: 826.469 s; median replace: 0.040 s; git diff: clean
Left behind: []
