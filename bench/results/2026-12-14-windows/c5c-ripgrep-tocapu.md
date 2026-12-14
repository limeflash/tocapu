# c5 — ripgrep

Commit: `3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f` · Tool: tocapu · Date: 2026-12-14T13:55:35Z · OS: windows · Language: rust · Source: https://github.com/BurntSushi/ripgrep

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| crates/cli/src/decompress.rs /default_decompression_commands/ARGS_BROTLI | 30.268 | true | true |
Left behind: []
| crates/cli/src/decompress.rs /impl DecompressionMatcherBuilder/associate | 15.410 | true | true |
Left behind: []
| crates/cli/src/escape.rs /tests/backslash | 12.843 | true | false |
Left behind: []

Passed: 45; failed: 5; refused: 1; eligible candidates: 591; median references: 0.022 s
Removed: uniqueness 639; name length/shape 722; bindings 76; quotes 26; fewer than two lines 370

## Failures

- crates/cli/src/escape.rs | /tests/backslash | missing: crates/globset/src/lib.rs:94: * When backslash escapes are enabled, a backslash (`\`) will escape all meta | extra: 
- crates/core/messages.rs | /ignore_messages | missing: crates/core/messages.rs:101:         if crate::messages::messages() && crate::messages::ignore_messages() { | extra: 
- crates/ignore/src/gitignore.rs | /parse_excludes_file | missing:  | extra: crates/ignore/src/gitignore.rs:645:         .and_then(|x| parse_excludes_file(&x)) ; crates/ignore/src/gitignore.rs:647:             gitconfig_home_contents().and_then(|x| parse_excludes_file(&x)) ; crates/ignore/src/gitignore.rs:650:             gitconfig_xdg_contents().and_then(|x| parse_excludes_file(&x)) ; crates/ignore/src/gitignore.rs:655:             gitconfig_system_contents().and_then(|x| parse_excludes_file(&x))
- crates/ignore/src/incremental.rs | /tests/matchedf | missing: crates/ignore/src/incremental.rs:715:         assert!(matchedf(&mut m, "foo").is_ignore()); ; crates/ignore/src/incremental.rs:716:         assert!(matchedf(&mut m, "./foo").is_none()); ; crates/ignore/src/incremental.rs:717:         assert!(matchedf(&mut m, "a/allowed").is_none()); ; crates/ignore/src/incremental.rs:718:         assert!(matchedf(&mut m, "a/foo").is_ignore()); ; crates/ignore/src/incremental.rs:719:         assert!(matchedf(&mut m, "./a/foo").is_none()); | extra: crates/ignore/src/incremental.rs:1083:         assert!(matchedf(&mut ms[0], "drop.tmp").is_ignore()); ; crates/ignore/src/incremental.rs:1084:         assert!(matchedf(&mut ms[0], "keep.log").is_none()); ; crates/ignore/src/incremental.rs:1085:         assert!(matchedf(&mut ms[1], "anything").is_none()); ; crates/ignore/src/incremental.rs:1087:         assert!(matchedf(&mut ms[2], "keep.tmp").is_none()); ; crates/ignore/src/incremental.rs:1088:         assert!(matchedf(&mut ms[2], "drop.log").is_ignore()); ; crates/ignore/src/incremental.rs:1104:         let mat = matchedf(&mut m, "file"); ; crates/ignore/src/incremental.rs:1149:         assert!(matchedf(&mut m, "file").is_ignore()); ; crates/ignore/src/incremental.rs:1154:         assert!(!matchedf(&mut m, "a/file").is_ignore()); ; crates/ignore/src/incremental.rs:1159:         assert!(!matchedf(&mut m, "a/b/file").is_ignore()); ; crates/ignore/src/incremental.rs:1160:         assert!(matchedf(&mut m, "a/b/c/file").is_ignore()); ; crates/ignore/src/incremental.rs:1166:         assert!(matchedf(&mut m, "a/b/c/d/file").is_ignore()); ; crates/ignore/src/incremental.rs:1206:         assert!(matchedf(&mut m, "empty").is_none()); ; crates/ignore/src/incremental.rs:1207:         assert!(matchedf(&mut m, "at-limit").is_none()); ; crates/ignore/src/incremental.rs:1208:         assert!(matchedf(&mut m, "over-limit").is_ignore()); ; crates/ignore/src/incremental.rs:1259:         assert!(matchedf(&mut m, ".hidden-file").is_ignore()); ; crates/ignore/src/incremental.rs:1263:         assert!(matchedf(&mut m, "visible-file").is_none()); ; crates/ignore/src/incremental.rs:1271:         assert!(matchedf(&mut m, ".hidden-file").is_none()); ; crates/ignore/src/incremental.rs:1286:         assert!(matchedf(&mut m, ".hidden-file").is_whitelist()); ; crates/ignore/src/incremental.rs:1304:         assert!(matchedf(&mut m, ".hidden/file").is_ignore()); ; crates/ignore/src/incremental.rs:1305:         assert!(matchedf(&mut m, ".hidden/nested/file").is_ignore()); ; crates/ignore/src/incremental.rs:1306:         assert!(matchedf(&mut m, "visible/.hidden/file").is_ignore()); ; crates/ignore/src/incremental.rs:1321:         assert!(matchedf(&mut m, ".hidden/file").is_none()); ; crates/ignore/src/incremental.rs:1353:         assert!(matchedf(&mut m, "a/git-blocked").is_ignore()); ; crates/ignore/src/incremental.rs:1354:         assert!(matchedf(&mut m, "a/b/c/git-blocked").is_none()); ; crates/ignore/src/incremental.rs:1355:         assert!(matchedf(&mut m, "a/b/c/tool-blocked").is_ignore()); ; crates/ignore/src/incremental.rs:1356:         assert!(matchedf(&mut m, "a/b/c/allowed").is_whitelist()); ; crates/ignore/src/incremental.rs:1359:         assert!(matchedf(&mut m, "a/b/c/git-blocked").is_none()); ; crates/ignore/src/incremental.rs:1361:         assert!(matchedf(&mut rebuilt, "a/b/c/git-blocked").is_ignore());
- crates/regex/src/literal.rs | /impl TSeq/max_cross_len | missing: crates/regex/src/literal.rs:530:         self.seq.max_cross_len(&other.seq) | extra: 

## Refusals

- crates/core/flags/defs.rs |  | overview | invalid outline range
