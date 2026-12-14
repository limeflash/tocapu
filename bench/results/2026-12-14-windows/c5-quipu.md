# c5 — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: Serena · Date: 2026-12-14T11:14:48Z · OS: windows · Language: rust · Source: local

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| src/agent_eval.rs /MAX_FILE | 5.269 | true | true |
Left behind: []
| src/agent_eval.rs /tool_read | 5.355 | true | true |
Left behind: []
| src/agents.rs /codex_block | 5.409 | true | true |
Left behind: []

Passed: 46; failed: 4; refused: 0; eligible candidates: 731; median references: 0.150 s

## Failures

- src/questions.rs | /Split | missing: src/questions.rs:127: impl Split { | extra: 
- src/sync.rs | /Folder | missing: src/sync.rs:101: impl Folder { ; src/sync.rs:109: impl Remote for Folder { ; src/sync.rs:203:     Folder(PathBuf), ; src/sync.rs:220:                 Ok(Self::Folder(PathBuf::from(rest.trim()))) ; src/sync.rs:261:             Self::Folder(path) => write!(f, "folder {}", path.display()), ; src/sync.rs:1394:             StoreConfig::Folder(folder), ; src/ui/store.rs:75:     Folder(PathBuf), ; src/ui/store.rs:134:                 Ok(Asked::Folder(path)) ; src/ui/store.rs:202:                 Some(StoreConfig::Folder(path)) => ( ; src/ui/store.rs:233:                 Some(StoreConfig::Folder(path)) => Value::Num(bytes_under(path) as f64), ; src/ui/store.rs:315:                 Asked::Folder(path) => StoreConfig::Folder(path.clone()).to_string(), | extra: 
- src/time.rs | /system_offset[1]/SystemTime | missing: src/drain.rs:2414:         let real_now = std::time::SystemTime::now() ; src/time.rs:5: use std::time::{SystemTime, UNIX_EPOCH}; ; src/time.rs:10:     SystemTime::now() | extra: 
- src/ui.rs | /parse_head | missing:  | extra: src/ui.rs:1957:         let mut request = parse_head(&head("/api/redact")).unwrap(); ; src/ui.rs:1968:                 .answer(&parse_head(&head("/api/status")).unwrap()) ; src/ui/settings.rs:392:         let mut request = parse_head(&head).unwrap();

## Refusals

