# start — quipu

Commit: `02f564ae6b9817b2250d6748ff0f9a81c52018bf` · Tool: tocapu · Date: 2026-12-14T13:10:23Z · OS: windows · Language: rust · Source: local


## Run 1

M1 0.042 s; M5 7 tools, 4103 characters, 4147 raw bytes

Tools: symbols, find_symbol, references, replace_symbol, insert, rename, diagnostics

M2a 0.179 s: ok

Memory right after the first call: 5 processes; private 15015936 bytes; working set 66371584 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 18996 | tocapu.exe | 1232896 | 5472256 |
| 26188 | rust-analyzer.exe | 8568832 | 39944192 |
| 17136 | conhost.exe | 1417216 | 7806976 |
| 17652 | cargo.exe | 3198976 | 11141120 |
| 22304 | cargo.exe | 598016 | 2007040 |

M3 and M4, 30 s after the first call: 5 processes; private 91357184 bytes; working set 153358336 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 18996 | tocapu.exe | 1134592 | 5419008 |
| 26188 | rust-analyzer.exe | 82288640 | 110092288 |
| 17136 | conhost.exe | 1380352 | 7790592 |
| 788 | rust-analyzer-proc-macro-srv.exe | 3276800 | 15028224 |
| 27212 | rust-analyzer-proc-macro-srv.exe | 3276800 | 15028224 |
Left behind: []

M1 second start 0.011 s; M2b 0.141 s: ok
Left behind: []

## Run 2

M1 0.010 s; M5 7 tools, 4103 characters, 4147 raw bytes

M2a 0.116 s: ok

Memory right after the first call: 5 processes; private 15089664 bytes; working set 66387968 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 21684 | tocapu.exe | 1150976 | 5369856 |
| 8088 | rust-analyzer.exe | 8552448 | 39919616 |
| 23916 | conhost.exe | 1404928 | 7802880 |
| 27364 | cargo.exe | 3379200 | 11288576 |
| 5704 | cargo.exe | 602112 | 2007040 |

M3 and M4, 30 s after the first call: 5 processes; private 89427968 bytes; working set 152342528 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 21684 | tocapu.exe | 1056768 | 5316608 |
| 8088 | rust-analyzer.exe | 80445440 | 109182976 |
| 23916 | conhost.exe | 1368064 | 7786496 |
| 21800 | rust-analyzer-proc-macro-srv.exe | 3272704 | 15028224 |
| 14924 | rust-analyzer-proc-macro-srv.exe | 3284992 | 15028224 |
Left behind: []

M1 second start 0.010 s; M2b 0.111 s: ok
Left behind: []

## Run 3

M1 0.010 s; M5 7 tools, 4103 characters, 4147 raw bytes

M2a 0.109 s: ok

Memory right after the first call: 5 processes; private 13586432 bytes; working set 65564672 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 11164 | tocapu.exe | 1138688 | 5378048 |
| 5576 | rust-analyzer.exe | 7598080 | 39518208 |
| 17252 | conhost.exe | 1417216 | 7806976 |
| 26760 | cargo.exe | 2834432 | 10854400 |
| 15256 | cargo.exe | 598016 | 2007040 |

M3 and M4, 30 s after the first call: 5 processes; private 89554944 bytes; working set 153866240 bytes

| PID | Name | Private bytes | Working set bytes |
|---:|---|---:|---:|
| 11164 | tocapu.exe | 1040384 | 5324800 |
| 5576 | rust-analyzer.exe | 80564224 | 110682112 |
| 17252 | conhost.exe | 1380352 | 7790592 |
| 8088 | rust-analyzer-proc-macro-srv.exe | 3284992 | 15032320 |
| 22072 | rust-analyzer-proc-macro-srv.exe | 3284992 | 15036416 |
Left behind: []

M1 second start 0.010 s; M2b 0.108 s: ok
Left behind: []

## Summary

M1 cold: median 0.010 s; worst 0.042 s
M1 second: median 0.010 s; worst 0.011 s
M2a: median 0.116 s; worst 0.179 s
M2b: median 0.111 s; worst 0.141 s
