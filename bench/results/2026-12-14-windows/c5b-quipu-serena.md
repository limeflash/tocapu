# c5 — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: Serena · Date: 2026-12-14T13:29:04Z · OS: windows · Language: rust · Source: local

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| src/agent_eval.rs /MAX_FILE | 10.721 | true | true |
Left behind: []

Passed: 46; failed: 4; refused: 0; eligible candidates: 588; median references: 0.188 s
Removed: uniqueness 118; name length/shape 584; bindings 80; quotes 80; fewer than two lines 264

## Failures

- src/agents.rs | /claude_spaces | missing:  | extra: src/ui/settings.rs:273:                 let spaces = crate::agents::claude_spaces(&roots); ; src/ui/settings.rs:327:                 if let Some(other) = crate::agents::claude_spaces(roots)
- src/index.rs | /Index | missing: src/index.rs:102: impl Index { | extra: 
- src/json.rs | /impl Value[0]/as_array | missing:  | extra: src/ui.rs:1912:         let hours = activity.get("hours").and_then(Value::as_array).unwrap(); ; src/ui.rs:1915:             .map(|h| match h.as_array().unwrap()[2] { ; src/ui.rs:1923:         let day = &calls.get("days").and_then(Value::as_array).unwrap()[0]; ; src/ui/settings.rs:419:                 .and_then(Value::as_array) ; src/ui/settings.rs:500:             .and_then(Value::as_array) ; src/ui/settings.rs:530:         let agents = list.get("agents").and_then(Value::as_array).unwrap(); ; src/ui/settings.rs:548:             .and_then(Value::as_array) ; src/ui/settings.rs:562:                 .and_then(Value::as_array) ; src/ui/settings.rs:616:                 .and_then(Value::as_array)
- src/ui.rs | /parse_head | missing:  | extra: src/ui.rs:1957:         let mut request = parse_head(&head("/api/redact")).unwrap(); ; src/ui.rs:1968:                 .answer(&parse_head(&head("/api/status")).unwrap()) ; src/ui/settings.rs:392:         let mut request = parse_head(&head).unwrap();

## Refusals

