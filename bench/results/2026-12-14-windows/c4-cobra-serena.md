# c4 — cobra

Commit: `27be41434d8149d6d08273b751ec070ad9bf6479` · Tool: Serena · Date: 2026-12-15T02:46:23Z · OS: windows · Language: go · Source: https://github.com/spf13/cobra

Build failures: 0; round trip failures: 0; largest rename: 0 edits in 0 files
Passed: 28; failed: 0; refused: 2; skipped: 21

## Failures


## First 50 refusals

- command.go | /Less | Error executing tool rename_symbol: SolidLSPException: Error processing request textDocument/rename with params:
{'textDocument': {'uri': 'file:///G:/projects/rust-serena/target/bench/repos/cobra/command.go'}, 'position': {'line': 1328, 'character': 29}, 'newName': 'LessTocapu8'}
(caused by cobra/command.go:1329:30: renaming this method "Less" to "LessTocapu8"
sort/sort.go:17:6: | would make github.com/spf13/cobra.commandSorterByName no longer assignable to interface Interface
sort/sort.go:38:2: | (rename sort.Interface.Less if you intend to change both types) (0))
- doc/util.go | /Swap | Error executing tool rename_symbol: SolidLSPException: Error processing request textDocument/rename with params:
{'textDocument': {'uri': 'file:///G:/projects/rust-serena/target/bench/repos/cobra/doc/util.go'}, 'position': {'line': 50, 'character': 16}, 'newName': 'SwapTocapu14'}
(caused by doc/util.go:51:17: renaming this method "Swap" to "SwapTocapu14"
sort/sort.go:17:6: | would make github.com/spf13/cobra/doc.byName no longer assignable to interface Interface
sort/sort.go:41:2: | (rename sort.Interface.Swap if you intend to change both types) (0))

Wall: 40.030 s; median edit: 0.150 s
Left behind: []
