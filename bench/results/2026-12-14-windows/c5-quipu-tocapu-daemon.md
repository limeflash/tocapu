# c5 — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: tocapu · Date: 2026-12-15T01:08:01Z · OS: windows · Language: rust · Source: local

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| src/agent_eval.rs /MAX_FILE | 0.013 | true | true |
Left behind: []
| src/agent_eval.rs /tool_read | 0.011 | true | true |
Left behind: []
| src/agents.rs /claude_spaces | 0.022 | true | false |
Left behind: []

Passed: 49; failed: 1; refused: 0; eligible candidates: 600; median references: 0.023 s
Removed: uniqueness 150; name length/shape 594; bindings 79; quotes 69; fewer than two lines 264

## Failures

- src/agents.rs | /claude_spaces | missing:  | extra: src/ui/settings.rs:273:                 let spaces = crate::agents::claude_spaces(&roots); ; src/ui/settings.rs:327:                 if let Some(other) = crate::agents::claude_spaces(roots)

## Refusals

