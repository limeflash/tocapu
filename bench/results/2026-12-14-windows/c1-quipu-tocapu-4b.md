# c1 — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: tocapu · Date: 2026-12-14T20:57:44Z · OS: windows · Language: rust · Source: local

Files: 51; symbols seen: 2599; passed: 2549; failed: 0; refused: 50

By kind (passed, failed, refused): {"Constant": (391, 0, 0), "Enum": (22, 0, 0), "Function": (960, 0, 23), "Interface": (3, 0, 0), "Method": (299, 0, 0), "Struct": (103, 0, 0), "field": (576, 0, 14), "impl": (84, 0, 5), "module": (101, 0, 8), "typeparameter": (10, 0, 0)}

## Failures


## First 50 refusals

- src/agents.rs | /tests | module | missing body
- src/bucket.rs | /tests | module | missing body
- src/chain.rs | /Ollama/name | field | ambiguous/not found: 2 matches
- src/chain.rs | /Claude/name | field | ambiguous/not found: 2 matches
- src/chain.rs | /Codex/name | field | ambiguous/not found: 2 matches
- src/chain.rs | /Program/name | field | ambiguous/not found: 2 matches
- src/chain.rs | /tests/Scripted/name | field | ambiguous/not found: 2 matches
- src/chain.rs | /tests/Scripted/provider | field | ambiguous/not found: 2 matches
- src/coverage.rs | /tests | module | missing body
- src/drain.rs | /impl Session<'_> | impl | missing body
- src/drain.rs | /process_alive | Function | ambiguous/not found: 2 matches
- src/drain.rs | /process_alive | Function | ambiguous/not found: 2 matches
- src/drain.rs | /tests | module | missing body
- src/json.rs | /impl Value | impl | ambiguous/not found: 2 matches
- src/json.rs | /impl Value | impl | ambiguous/not found: 2 matches
- src/log.rs | /sync_dir | Function | ambiguous/not found: 2 matches
- src/log.rs | /sync_dir | Function | ambiguous/not found: 2 matches
- src/redact.rs | /impl Scan<'_> | impl | missing body
- src/run.rs | /Run/records | field | ambiguous/not found: 2 matches
- src/run.rs | /Run/sum_len | field | ambiguous/not found: 2 matches
- src/run.rs | /Run/table | field | ambiguous/not found: 2 matches
- src/run.rs | /read_at | Function | ambiguous/not found: 2 matches
- src/run.rs | /read_at | Function | ambiguous/not found: 2 matches
- src/seal.rs | /os | module | ambiguous/not found: 3 matches
- src/seal.rs | /os/seal | Function | ambiguous/not found: 3 matches
- src/seal.rs | /os/open | Function | ambiguous/not found: 3 matches
- src/seal.rs | /os/random | Function | ambiguous/not found: 3 matches
- src/seal.rs | /os | module | ambiguous/not found: 3 matches
- src/seal.rs | /os/seal | Function | ambiguous/not found: 3 matches
- src/seal.rs | /os/open | Function | ambiguous/not found: 3 matches
- src/seal.rs | /os/random | Function | ambiguous/not found: 3 matches
- src/seal.rs | /os | module | ambiguous/not found: 3 matches
- src/seal.rs | /os/seal | Function | ambiguous/not found: 3 matches
- src/seal.rs | /os/open | Function | ambiguous/not found: 3 matches
- src/seal.rs | /os/random | Function | ambiguous/not found: 3 matches
- src/space.rs | /Config/language | field | ambiguous/not found: 2 matches
- src/space.rs | /restrict | Function | ambiguous/not found: 2 matches
- src/space.rs | /restrict | Function | ambiguous/not found: 2 matches
- src/store.rs | /Store/records | field | ambiguous/not found: 2 matches
- src/store.rs | /Store/metas | field | ambiguous/not found: 2 matches
- src/store.rs | /Store/supers | field | ambiguous/not found: 2 matches
- src/store.rs | /Store/sum_len | field | ambiguous/not found: 2 matches
- src/sync.rs | /tests | module | missing body
- src/time.rs | /system_offset | Function | ambiguous/not found: 2 matches
- src/time.rs | /system_offset | Function | ambiguous/not found: 2 matches
- src/ui.rs | /impl Server | impl | missing body
- src/ui.rs | /secret_key | Function | ambiguous/not found: 2 matches
- src/ui.rs | /secret_key | Function | ambiguous/not found: 2 matches
- src/ui/resources.rs | /running | Function | ambiguous/not found: 2 matches
- src/ui/resources.rs | /running | Function | ambiguous/not found: 2 matches

Wall: 141.573 s; median replace: 0.036 s; git diff: clean
Left behind: []
