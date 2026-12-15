# c10 — ripgrep

Commit: `3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f` · Tool: Serena · Date: 2026-12-15T03:01:12Z · OS: windows · Language: rust · Source: https://github.com/BurntSushi/ripgrep


| Variant | Passed | Failed | Refused | No body |
|---|---:|---:|---:|---:|
| lf | 0 | 10 | 0 | 0 |
| crlf | 10 | 0 | 0 | 0 |
| mixed | 0 | 10 | 0 | 0 |
| bom | 0 | 10 | 0 | 0 |
| nofinal | 0 | 10 | 0 | 0 |
| tabs | 0 | 10 | 0 | 0 |
| nonascii | 0 | 10 | 0 | 0 |
Passed: 10; failed: 60; refused: 0; skipped: 0

## Failures

- crates/searcher/src/lines.rs | /impl LineIter<'b>/new | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next_impl | first differing line 1: OK
- crates/searcher/src/lines.rs | /preceding | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/lines | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/prev | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_locate_weird | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_step_advance_to | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_doc | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_empty2 | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineIter<'b>/new | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next_impl | first differing line 1: OK
- crates/searcher/src/lines.rs | /preceding | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/lines | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/prev | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_locate_weird | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_step_advance_to | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_doc | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_empty2 | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineIter<'b>/new | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next_impl | first differing line 1: OK
- crates/searcher/src/lines.rs | /preceding | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/lines | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/prev | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_locate_weird | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_step_advance_to | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_doc | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_empty2 | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineIter<'b>/new | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next_impl | first differing line 1: OK
- crates/searcher/src/lines.rs | /preceding | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/lines | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/prev | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_locate_weird | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_step_advance_to | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_doc | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_empty2 | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineIter<'b>/new | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next_impl | first differing line 1: OK
- crates/searcher/src/lines.rs | /preceding | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/lines | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/prev | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_locate_weird | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_step_advance_to | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_doc | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_empty2 | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineIter<'b>/new | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next | first differing line 1: OK
- crates/searcher/src/lines.rs | /impl LineStep/next_impl | first differing line 1: OK
- crates/searcher/src/lines.rs | /preceding | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/lines | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/prev | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_locate_weird | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/line_step_advance_to | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_doc | first differing line 1: OK
- crates/searcher/src/lines.rs | /tests/preceding_lines_empty2 | first differing line 1: OK

## First 50 refusals


Wall: 34.829 s; median edit: 0.104 s
Left behind: []
