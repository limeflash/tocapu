# c4 — cobra

Commit: `27be41434d8149d6d08273b751ec070ad9bf6479` · Tool: tocapu · Date: 2026-12-14T22:44:04Z · OS: windows · Language: go · Source: https://github.com/spf13/cobra

Build failures: 0; round trip failures: 0; largest rename: 122 edits in 21 files
Passed: 29; failed: 0; refused: 1; skipped: 21

## Failures


## First 50 refusals

- doc/util.go | /byName/Swap | not renamed: language server error 0: doc/util.go:51:17: renaming this method "Swap" to "SwapTocapu14"
sort/sort.go:17:6: | would make github.com/spf13/cobra/doc.byName no longer assignable to interface Interface
sort/sort.go:41:2: | (rename sort.Interface.Swap if you intend to change both types)

Wall: 44.988 s; median edit: 0.105 s
Left behind: []
