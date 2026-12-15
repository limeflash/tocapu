# c4 — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: Serena · Date: 2026-12-15T02:33:15Z · OS: windows · Language: rust · Source: local

Build failures: 0; round trip failures: 0; largest rename: 0 edits in 0 files
Passed: 27; failed: 2; refused: 1; skipped: 3

## Failures

- src/agent_eval.rs | /Arm | hung: Error executing tool rename_symbol: Tool execution timed out after 240 seconds. 
- src/sync.rs | /Remote/get | hung: Error executing tool rename_symbol: Tool execution timed out after 240 seconds. 

## First 50 refusals

- src/seal.rs | /os[0]/open | Error executing tool rename_symbol: SolidLSPException: Error processing request textDocument/rename with params:
{'textDocument': {'uri': 'file:///G:/projects/rust-serena/target/bench/repos/quipu/src/seal.rs'}, 'position': {'line': 219, 'character': 11}, 'newName': 'open_tocapu19'}
(caused by No references found at position (-32602))

Wall: 634.676 s; median edit: 0.123 s
Left behind: []
