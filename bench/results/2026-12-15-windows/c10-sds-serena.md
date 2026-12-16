# c10 — sds

Commit: `5347739b1581fcba74fd5cab1fc21d2aef317d71` · Tool: Serena · Date: 2026-12-15T17:08:39Z · OS: windows · Language: c · Source: https://github.com/antirez/sds


| Variant | Passed | Failed | Refused | No body |
|---|---:|---:|---:|---:|
| lf | 0 | 9 | 0 | 1 |
| crlf | 1 | 0 | 0 | 9 |
| mixed | 0 | 9 | 0 | 1 |
| bom | 0 | 0 | 0 | 10 |
| nofinal | 0 | 0 | 0 | 10 |
| tabs | 0 | 0 | 0 | 10 |
| nonascii | 0 | 0 | 0 | 10 |
Passed: 1; failed: 18; refused: 0; skipped: 51

## Failures

- sds.c | /sdsHdrSize | first differing line 1: OK
- sds.c | /sdsnew | first differing line 1: OK
- sds.c | /sdsMakeRoomFor | first differing line 1: OK
- sds.c | /sdsgrowzero | first differing line 1: OK
- sds.c | /sdscpylen | first differing line 1: OK
- sds.c | /sdscatvprintf | first differing line 1: OK
- sds.c | /sdstolower | first differing line 1: OK
- sds.c | /sdsfreesplitres | first differing line 1: OK
- sds.c | /sdsmapchars | first differing line 1: OK
- sds.c | /sdsHdrSize | first differing line 1: OK
- sds.c | /sdsnew | first differing line 1: OK
- sds.c | /sdsMakeRoomFor | first differing line 1: OK
- sds.c | /sdsgrowzero | first differing line 1: OK
- sds.c | /sdscpylen | first differing line 1: OK
- sds.c | /sdscatvprintf | first differing line 1: OK
- sds.c | /sdstolower | first differing line 1: OK
- sds.c | /sdsfreesplitres | first differing line 1: OK
- sds.c | /sdsmapchars | first differing line 1: OK

## First 50 refusals


Wall: 2713.579 s; median edit: 0.105 s
Left behind: []
