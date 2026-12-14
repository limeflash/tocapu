# c5 — cobra

Commit: `27be41434d8149d6d08273b751ec070ad9bf6479` · Tool: tocapu · Date: 2026-12-14T13:54:22Z · OS: windows · Language: go · Source: https://github.com/spf13/cobra

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| active_help.go /AppendActiveHelp | 2.936 | true | true |
Left behind: []
| active_help.go /activeHelpEnvVarSuffix | 1.581 | true | true |
Left behind: []
| active_help_test.go /activeHelpMessage | 1.860 | true | true |
Left behind: []

Passed: 48; failed: 2; refused: 0; eligible candidates: 163; median references: 0.008 s
Removed: uniqueness 12; name length/shape 182; bindings 19; quotes 21; fewer than two lines 288

## Failures

- command.go | /tmplFunc | missing: cobra.go:85: func AddTemplateFunc(name string, tmplFunc interface{}) { ; cobra.go:86:  templateFuncs[name] = tmplFunc | extra: 
- shell_completions.go | /MarkFlagCustom | missing: bash_completions_test.go:107:  assertNoErr(t, rootCmd.MarkFlagCustom("custom", "__complete_custom")) ; shell_completions.go:54: func (c *Command) MarkFlagCustom(name string, f string) error { | extra: 

## Refusals

