# c10 — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: Serena · Date: 2026-12-15T02:44:18Z · OS: windows · Language: rust · Source: local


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

- src/json.rs | /impl Value[0]/get | first differing line 1: OK
- src/json.rs | /impl Value[0]/str_at | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/peek | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/literal | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/escape | first differing line 1: OK
- src/json.rs | /impl Value[1]/num_at | first differing line 1: OK
- src/json.rs | /first_object | first differing line 1: OK
- src/json.rs | /to_string | first differing line 1: OK
- src/json.rs | /tests/round_trip | first differing line 1: OK
- src/json.rs | /tests/the_first_object_is_taken_whatever_follows_it | first differing line 1: OK
- src/json.rs | /impl Value[0]/get | first differing line 1: OK
- src/json.rs | /impl Value[0]/str_at | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/peek | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/literal | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/escape | first differing line 1: OK
- src/json.rs | /impl Value[1]/num_at | first differing line 1: OK
- src/json.rs | /first_object | first differing line 1: OK
- src/json.rs | /to_string | first differing line 1: OK
- src/json.rs | /tests/round_trip | first differing line 1: OK
- src/json.rs | /tests/the_first_object_is_taken_whatever_follows_it | first differing line 1: OK
- src/json.rs | /impl Value[0]/get | first differing line 1: OK
- src/json.rs | /impl Value[0]/str_at | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/peek | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/literal | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/escape | first differing line 1: OK
- src/json.rs | /impl Value[1]/num_at | first differing line 1: OK
- src/json.rs | /first_object | first differing line 1: OK
- src/json.rs | /to_string | first differing line 1: OK
- src/json.rs | /tests/round_trip | first differing line 1: OK
- src/json.rs | /tests/the_first_object_is_taken_whatever_follows_it | first differing line 1: OK
- src/json.rs | /impl Value[0]/get | first differing line 1: OK
- src/json.rs | /impl Value[0]/str_at | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/peek | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/literal | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/escape | first differing line 1: OK
- src/json.rs | /impl Value[1]/num_at | first differing line 1: OK
- src/json.rs | /first_object | first differing line 1: OK
- src/json.rs | /to_string | first differing line 1: OK
- src/json.rs | /tests/round_trip | first differing line 1: OK
- src/json.rs | /tests/the_first_object_is_taken_whatever_follows_it | first differing line 1: OK
- src/json.rs | /impl Value[0]/get | first differing line 1: OK
- src/json.rs | /impl Value[0]/str_at | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/peek | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/literal | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/escape | first differing line 1: OK
- src/json.rs | /impl Value[1]/num_at | first differing line 1: OK
- src/json.rs | /first_object | first differing line 1: OK
- src/json.rs | /to_string | first differing line 1: OK
- src/json.rs | /tests/round_trip | first differing line 1: OK
- src/json.rs | /tests/the_first_object_is_taken_whatever_follows_it | first differing line 1: OK
- src/json.rs | /impl Value[0]/get | first differing line 1: OK
- src/json.rs | /impl Value[0]/str_at | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/peek | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/literal | first differing line 1: OK
- src/json.rs | /impl Parser<'_>/escape | first differing line 1: OK
- src/json.rs | /impl Value[1]/num_at | first differing line 1: OK
- src/json.rs | /first_object | first differing line 1: OK
- src/json.rs | /to_string | first differing line 1: OK
- src/json.rs | /tests/round_trip | first differing line 1: OK
- src/json.rs | /tests/the_first_object_is_taken_whatever_follows_it | first differing line 1: OK

## First 50 refusals


Wall: 35.816 s; median edit: 0.104 s
Left behind: []
