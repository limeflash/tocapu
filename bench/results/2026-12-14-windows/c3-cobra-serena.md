# c3 — cobra

Commit: `27be41434d8149d6d08273b751ec070ad9bf6479` · Tool: Serena · Date: 2026-12-15T02:45:43Z · OS: windows · Language: go · Source: https://github.com/spf13/cobra

Before passed/failed/refused: [31, 19, 0]; after: [50, 0, 0]; oracle start disagreements: 0
build: baseline exit Some(0), errors 0; edited exit Some(0), errors 0
build: same
Passed: 81; failed: 19; refused: 0; skipped: 10

## Failures

- cobra.go | /CheckErr | declaration is not before comments: OK
- command.go | /SetOut | declaration is not before comments: OK
- command.go | /OutOrStdout | declaration is not before comments: OK
- command.go | /UsageString | declaration is not before comments: OK
- command.go | /Traverse | declaration is not before comments: OK
- command.go | /ValidateRequiredFlags | declaration is not before comments: OK
- command.go | /AddGroup | declaration is not before comments: OK
- command.go | /HasAlias | declaration is not before comments: OK
- command.go | /LocalNonPersistentFlags | declaration is not before comments: OK
- command.go | /HasAvailableInheritedFlags | declaration is not before comments: OK
- command.go | /defaultVersionFunc | declaration is not before comments: OK
- command_test.go | /TestGlobalNormFuncPropagation | declaration is not before comments: OK
- command_test.go | /TestMergeCommandLineToFlags | declaration is not before comments: OK
- doc/man_docs.go | /GenManHeader | declaration is not before comments: OK
- doc/rest_docs.go | /defaultLinkHandler | declaration is not before comments: OK
- shell_completions.go | /MarkPersistentFlagDirname | declaration is not before comments: OK
- active_help.go | /AppendActiveHelp | declaration is not before comments: OK
- active_help.go | /GetActiveHelpConfig | declaration is not before comments: OK
- active_help.go | /activeHelpEnvVar | declaration is not before comments: OK

## First 50 refusals


Wall: 37.948 s; median edit: 0.104 s
Left behind: []
