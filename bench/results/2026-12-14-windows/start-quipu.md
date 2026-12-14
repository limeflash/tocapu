# start — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: Serena · Date: 2026-12-14T10:33:47Z · OS: windows · Language: rust · Source: local


## Run 1

M1 3.289 s; M5 21 tools, 25186 characters, 25232 raw bytes

Tools: replace_content, replace_in_files, replace_symbol_body, insert_after_symbol, insert_before_symbol, get_symbols_overview, find_symbol, find_referencing_symbols, find_implementations, find_declaration, get_diagnostics_for_file, rename_symbol, safe_delete_symbol, write_memory, read_memory, list_memories, delete_memory, rename_memory, edit_memory, onboarding, initial_instructions

M2a 2.649 s: ok

Memory right after the first call: 14 processes; private 313090048 bytes; working set 472305664 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 13056 | serena.exe | 1085440 | 5382144 |
| 13604 | python.exe | 995328 | 4304896 |
| 18144 | python.exe | 96591872 | 117755904 |
| 20384 | cmd.exe | 7909376 | 8478720 |
| 21332 | conhost.exe | 1413120 | 7979008 |
| 13944 | rust-analyzer.exe | 135888896 | 167669760 |
| 10104 | rust-analyzer-proc-macro-srv.exe | 3284992 | 15020032 |
| 24776 | rust-analyzer-proc-macro-srv.exe | 3280896 | 15020032 |
| 2304 | cargo.exe | 3239936 | 11321344 |
| 15284 | cargo.exe | 3235840 | 15765504 |
| 17840 | rustc.exe | 3203072 | 11309056 |
| 17516 | rustc.exe | 3469312 | 11481088 |
| 24048 | rustc.exe | 24309760 | 40013824 |
| 12524 | rustc.exe | 25182208 | 40804352 |

M3 and M4, 30 s after the first call: 8 processes; private 523956224 bytes; working set 87097344 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 13056 | serena.exe | 999424 | 5337088 |
| 13604 | python.exe | 970752 | 4292608 |
| 18144 | python.exe | 96591872 | 19025920 |
| 20384 | cmd.exe | 4747264 | 8437760 |
| 21332 | conhost.exe | 1376256 | 7958528 |
| 13944 | rust-analyzer.exe | 412880896 | 12103680 |
| 10104 | rust-analyzer-proc-macro-srv.exe | 3198976 | 14970880 |
| 24776 | rust-analyzer-proc-macro-srv.exe | 3190784 | 14970880 |
Left behind: []

M1 second start 2.904 s; M2b 2.797 s: ok
Left behind: []

## Run 2

M1 3.302 s; M5 21 tools, 25186 characters, 25232 raw bytes

M2a 2.642 s: ok

Memory right after the first call: 14 processes; private 309071872 bytes; working set 466837504 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 21600 | serena.exe | 1089536 | 5382144 |
| 22140 | python.exe | 987136 | 4304896 |
| 11948 | python.exe | 98181120 | 118079488 |
| 24084 | cmd.exe | 7909376 | 8478720 |
| 17368 | conhost.exe | 1421312 | 7979008 |
| 22984 | rust-analyzer.exe | 135131136 | 167071744 |
| 8780 | rust-analyzer-proc-macro-srv.exe | 3284992 | 15028224 |
| 16864 | rust-analyzer-proc-macro-srv.exe | 3284992 | 15024128 |
| 22188 | cargo.exe | 3141632 | 11214848 |
| 11712 | cargo.exe | 3371008 | 15835136 |
| 4740 | rustc.exe | 3293184 | 11337728 |
| 16096 | rustc.exe | 3387392 | 11337728 |
| 17912 | rustc.exe | 24444928 | 39800832 |
| 20468 | rustc.exe | 20144128 | 35962880 |

M3 and M4, 30 s after the first call: 8 processes; private 525750272 bytes; working set 87076864 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 21600 | serena.exe | 999424 | 5337088 |
| 22140 | python.exe | 962560 | 4292608 |
| 11948 | python.exe | 98181120 | 18984960 |
| 24084 | cmd.exe | 4751360 | 8437760 |
| 17368 | conhost.exe | 1384448 | 7958528 |
| 22984 | rust-analyzer.exe | 413081600 | 12111872 |
| 8780 | rust-analyzer-proc-macro-srv.exe | 3194880 | 14979072 |
| 16864 | rust-analyzer-proc-macro-srv.exe | 3194880 | 14974976 |
Left behind: []

M1 second start 2.876 s; M2b 2.817 s: ok
Left behind: []

## Run 3

M1 3.285 s; M5 21 tools, 25186 characters, 25232 raw bytes

M2a 2.621 s: ok

Memory right after the first call: 14 processes; private 307712000 bytes; working set 466436096 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 21156 | serena.exe | 1081344 | 5382144 |
| 15552 | python.exe | 991232 | 4304896 |
| 2292 | python.exe | 97185792 | 117649408 |
| 14696 | cmd.exe | 7921664 | 8716288 |
| 10164 | conhost.exe | 1425408 | 7983104 |
| 12784 | rust-analyzer.exe | 136192000 | 168005632 |
| 25416 | rust-analyzer-proc-macro-srv.exe | 3280896 | 15020032 |
| 20524 | rust-analyzer-proc-macro-srv.exe | 3284992 | 15020032 |
| 4316 | cargo.exe | 3346432 | 11407360 |
| 19092 | cargo.exe | 3055616 | 15630336 |
| 18728 | rustc.exe | 3239936 | 11304960 |
| 20416 | rustc.exe | 3178496 | 11255808 |
| 14044 | rustc.exe | 22958080 | 38408192 |
| 24472 | rustc.exe | 20570112 | 36347904 |

M3 and M4, 30 s after the first call: 8 processes; private 524124160 bytes; working set 87089152 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 21156 | serena.exe | 999424 | 5337088 |
| 15552 | python.exe | 962560 | 4292608 |
| 2292 | python.exe | 97185792 | 19005440 |
| 14696 | cmd.exe | 4763648 | 8441856 |
| 10164 | conhost.exe | 1388544 | 7962624 |
| 12784 | rust-analyzer.exe | 412438528 | 12107776 |
| 25416 | rust-analyzer-proc-macro-srv.exe | 3190784 | 14970880 |
| 20524 | rust-analyzer-proc-macro-srv.exe | 3194880 | 14970880 |
Left behind: []

M1 second start 2.876 s; M2b 2.805 s: ok
Left behind: []

## Summary

M1 cold: median 3.289 s; worst 3.302 s
M1 second: median 2.876 s; worst 2.904 s
M2a: median 2.642 s; worst 2.649 s
M2b: median 2.805 s; worst 2.817 s
