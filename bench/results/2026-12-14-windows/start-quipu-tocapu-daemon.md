# start — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: tocapu · Date: 2026-12-14T23:40:01Z · OS: windows · Language: rust · Source: local


## Run 1

M1 0.014 s; M5 7 tools, 4103 characters, 4147 raw bytes

Tools: symbols, find_symbol, references, replace_symbol, insert, rename, diagnostics

M2a 0.483 s: ok

Memory right after the first call: 1 processes; private 1130496 bytes; working set 6303744 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 151448 | tocapu.exe | 1130496 | 6303744 |

Daemon: 6 processes; private 16961536 bytes; working set 81104896 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 123840 | tocapu.exe | 1306624 | 7225344 |
| 75976 | conhost.exe | 1982464 | 11165696 |
| 117072 | rust-analyzer.exe | 8589312 | 40329216 |
| 59224 | conhost.exe | 1359872 | 8261632 |
| 122432 | cargo.exe | 3125248 | 11612160 |
| 53656 | cargo.exe | 598016 | 2510848 |

M3 and M4, 30 s after the first call: 1 processes; private 1069056 bytes; working set 6270976 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 151448 | tocapu.exe | 1069056 | 6270976 |

Daemon: 6 processes; private 93331456 bytes; working set 168407040 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 123840 | tocapu.exe | 1273856 | 7217152 |
| 75976 | conhost.exe | 1945600 | 11145216 |
| 117072 | rust-analyzer.exe | 82345984 | 110837760 |
| 59224 | conhost.exe | 1323008 | 8241152 |
| 110396 | rust-analyzer-proc-macro-srv.exe | 3219456 | 15482880 |
| 148596 | rust-analyzer-proc-macro-srv.exe | 3223552 | 15482880 |
Left behind: []

M1 second start 0.009 s; M2b 0.003 s: ok
Left behind: []

## Run 2

M1 0.009 s; M5 7 tools, 4103 characters, 4147 raw bytes

M2a 0.479 s: ok

Memory right after the first call: 1 processes; private 1122304 bytes; working set 6529024 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 87680 | tocapu.exe | 1122304 | 6529024 |

Daemon: 5 processes; private 14626816 bytes; working set 75243520 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 90956 | tocapu.exe | 1318912 | 7217152 |
| 84820 | conhost.exe | 1986560 | 11149312 |
| 33936 | rust-analyzer.exe | 8335360 | 40333312 |
| 52292 | conhost.exe | 1368064 | 8269824 |
| 168012 | cargo.exe | 1617920 | 8273920 |

M3 and M4, 30 s after the first call: 1 processes; private 1060864 bytes; working set 6496256 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 87680 | tocapu.exe | 1060864 | 6496256 |

Daemon: 6 processes; private 93712384 bytes; working set 168759296 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 90956 | tocapu.exe | 1249280 | 7184384 |
| 84820 | conhost.exe | 1949696 | 11128832 |
| 33936 | rust-analyzer.exe | 82722816 | 111226880 |
| 52292 | conhost.exe | 1331200 | 8249344 |
| 123536 | rust-analyzer-proc-macro-srv.exe | 3223552 | 15482880 |
| 80612 | rust-analyzer-proc-macro-srv.exe | 3235840 | 15486976 |
Left behind: []

M1 second start 0.010 s; M2b 0.003 s: ok
Left behind: []

## Run 3

M1 0.009 s; M5 7 tools, 4103 characters, 4147 raw bytes

M2a 0.479 s: ok

Memory right after the first call: 1 processes; private 1142784 bytes; working set 6541312 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 84784 | tocapu.exe | 1142784 | 6541312 |

Daemon: 6 processes; private 16125952 bytes; working set 80826368 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 104832 | tocapu.exe | 1302528 | 7208960 |
| 124868 | conhost.exe | 1986560 | 11141120 |
| 116452 | rust-analyzer.exe | 7729152 | 40087552 |
| 96880 | conhost.exe | 1368064 | 8265728 |
| 121372 | cargo.exe | 3141632 | 11612160 |
| 44676 | cargo.exe | 598016 | 2510848 |

M3 and M4, 30 s after the first call: 1 processes; private 1081344 bytes; working set 6508544 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 84784 | tocapu.exe | 1081344 | 6508544 |

Daemon: 6 processes; private 91766784 bytes; working set 168763392 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 104832 | tocapu.exe | 1273856 | 7200768 |
| 124868 | conhost.exe | 1949696 | 11120640 |
| 116452 | rust-analyzer.exe | 80756736 | 111222784 |
| 96880 | conhost.exe | 1331200 | 8245248 |
| 39792 | rust-analyzer-proc-macro-srv.exe | 3227648 | 15486976 |
| 164080 | rust-analyzer-proc-macro-srv.exe | 3227648 | 15486976 |
Left behind: []

M1 second start 0.009 s; M2b 0.003 s: ok
Left behind: []

## Summary

M1 cold: median 0.009 s; worst 0.014 s
M1 second: median 0.009 s; worst 0.010 s
M2a: median 0.479 s; worst 0.483 s
M2b: median 0.003 s; worst 0.003 s
