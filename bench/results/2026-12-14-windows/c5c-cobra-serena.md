# c5 — cobra

Commit: `27be41434d8149d6d08273b751ec070ad9bf6479` · Tool: Serena · Date: 2026-12-14T14:01:02Z · OS: windows · Language: go · Source: https://github.com/spf13/cobra

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| active_help.go /AppendActiveHelp | 3.823 | true | true |
Left behind: []
| active_help.go /activeHelpGlobalEnvVar | 3.810 | true | true |
Left behind: []
| args.go /ExactValidArgs | 3.822 | true | true |
Left behind: []

Passed: 47; failed: 3; refused: 0; eligible candidates: 254; median references: 0.138 s
Removed: uniqueness 20; name length/shape 51; bindings 21; quotes 35; fewer than two lines 304

## Failures

- command.go | /HasAvailableInheritedFlags | missing: command.go:1962: {{.LocalFlags.FlagUsages | trimTrailingWhitespaces}}{{end}}{{if .HasAvailableInheritedFlags}} | extra: 
- command.go | /HasHelpSubCommands | missing: command.go:1965: {{.InheritedFlags.FlagUsages | trimTrailingWhitespaces}}{{end}}{{if .HasHelpSubCommands}} | extra: 
- command.go | /IsAdditionalHelpTopicCommand | missing: command.go:1967: Additional help topics:{{range .Commands}}{{if .IsAdditionalHelpTopicCommand}} | extra: 

## Refusals

