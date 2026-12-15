# c6 — ripgrep

Commit: `3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f` · Tool: Serena · Date: 2026-12-15T03:00:43Z · OS: windows · Language: rust · Source: https://github.com/BurntSushi/ripgrep

outline: passed 3, failed 2
references: passed 3, failed 0
replace: passed 3, failed 0
closed: passed 3, failed 0
rename: passed 0, failed 3
Passed: 12; failed: 5; refused: 0; skipped: 0

## Failures

- crates/searcher/src/searcher/core.rs | locate | rename round trip: Ok("Successfully renamed 'locate' to 'locate_tocapu1' (3 changes applied)"); Ok("Successfully renamed 'locate_tocapu1' to 'locate' (3 changes applied)"); [" M crates/searcher/src/searcher/core.rs"]
- crates/searcher/src/lines.rs | locate | round 2: Error executing tool find_referencing_symbols: SolidLSPException: Error processing request textDocument/references with params:
- crates/searcher/src/searcher/core.rs | locate | rename round trip: Ok("Successfully renamed 'locate' to 'locate_tocapu3' (3 changes applied)"); Ok("Successfully renamed 'locate_tocapu3' to 'locate' (3 changes applied)"); [" M crates/searcher/src/searcher/core.rs"]
- crates/searcher/src/lines.rs | locate | round 4: Error executing tool find_referencing_symbols: SolidLSPException: Error processing request textDocument/references with params:
- crates/searcher/src/searcher/core.rs | locate | rename round trip: Ok("Successfully renamed 'locate' to 'locate_tocapu5' (3 changes applied)"); Ok("Successfully renamed 'locate_tocapu5' to 'locate' (3 changes applied)"); [" M crates/searcher/src/searcher/core.rs"]

## First 50 refusals


Wall: 27.205 s; median edit: 0.104 s
Left behind: []
