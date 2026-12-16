# c10 — yaml-cpp

Commit: `fce6a3c2ead8ac4146e7f6345f8e34b63f989311` · Tool: Serena · Date: 2026-12-16T00:16:58Z · OS: windows · Language: cpp · Source: https://github.com/jbeder/yaml-cpp


| Variant | Passed | Failed | Refused | No body |
|---|---:|---:|---:|---:|
| lf | 0 | 1 | 0 | 9 |
| crlf | 1 | 0 | 0 | 9 |
| mixed | 0 | 1 | 0 | 9 |
| bom | 0 | 1 | 0 | 9 |
| nofinal | 0 | 1 | 0 | 9 |
| tabs | 0 | 1 | 0 | 9 |
| nonascii | 0 | 1 | 0 | 9 |
Passed: 1; failed: 6; refused: 0; skipped: 63

## Failures

- util/parse.cpp | /main | first differing line 1: OK
- util/parse.cpp | /main | first differing line 1: OK
- util/parse.cpp | /main | first differing line 1: OK
- util/parse.cpp | /main | first differing line 1: OK
- util/parse.cpp | /main | first differing line 1: OK
- util/parse.cpp | /main | first differing line 1: OK

## First 50 refusals


Wall: 23.097 s; median edit: 0.104 s
Left behind: []
