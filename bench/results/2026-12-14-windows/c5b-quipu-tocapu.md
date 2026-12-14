# c5 — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: tocapu · Date: 2026-12-14T13:28:23Z · OS: windows · Language: rust · Source: local

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| src/agent_eval.rs /MAX_FILE | 6.289 | true | true |
Left behind: []

Passed: 49; failed: 1; refused: 0; eligible candidates: 600; median references: 0.015 s
Removed: uniqueness 150; name length/shape 594; bindings 79; quotes 69; fewer than two lines 264

## Failures

- src/agents.rs | /claude_spaces | missing:  | extra: src/ui/settings.rs:273:                 let spaces = crate::agents::claude_spaces(&roots); ; src/ui/settings.rs:327:                 if let Some(other) = crate::agents::claude_spaces(roots)

## Refusals

