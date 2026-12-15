# c6 — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: Serena · Date: 2026-12-15T02:43:51Z · OS: windows · Language: rust · Source: local

outline: passed 3, failed 2
references: passed 3, failed 0
replace: passed 3, failed 0
closed: passed 3, failed 0
rename: passed 0, failed 3
Passed: 12; failed: 5; refused: 0; skipped: 0

## Failures

- src/context.rs | text_of | rename round trip: Ok("Successfully renamed 'text_of' to 'text_of_tocapu1' (4 changes applied)"); Ok("Successfully renamed 'text_of_tocapu1' to 'text_of' (4 changes applied)"); [" M src/context.rs"]
- src/context.rs | text_of | rename round trip: Ok("Successfully renamed 'text_of' to 'text_of_tocapu2' (4 changes applied)"); Ok("Successfully renamed 'text_of_tocapu2' to 'text_of' (4 changes applied)"); [" M src/context.rs"]
- src/json.rs | text_of | round 3: Error executing tool find_referencing_symbols: SolidLSPException: Error processing request textDocument/references with params:
- src/context.rs | text_of | rename round trip: Ok("Successfully renamed 'text_of' to 'text_of_tocapu4' (4 changes applied)"); Ok("Successfully renamed 'text_of_tocapu4' to 'text_of' (4 changes applied)"); [" M src/context.rs"]
- src/json.rs | text_of | round 5: Error executing tool find_referencing_symbols: SolidLSPException: Error processing request textDocument/references with params:

## First 50 refusals


Wall: 25.205 s; median edit: 0.104 s
Left behind: []
