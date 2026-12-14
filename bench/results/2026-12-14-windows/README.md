# Serena 2.1.0 baseline, Windows 11, 2026-12-14

Step 0 of `docs/DESIGN.md` §9. Taken with `tocapu-bench` (this repository, `bench/`), Serena started as the
owner starts it (`start-mcp-server --context claude-code --project-from-cwd --enable-web-dashboard False`)
with an isolated `SERENA_HOME`. rust-analyzer 1.100.0; typescript-language-server 5.1.3 (Serena's copy).
Raw reports are the other files of this folder. Memory is private bytes (commit), summed over the
server's process tree.

Pinned repositories: quipu `02f564ae` (51 `.rs` files), ripgrep `3e85c6c1`, zod `3202cedf` (`packages/zod/src`).

## M: start and memory (quipu, 3 runs, median)

| # | What | Handed-over number | Measured |
|---|---|---|---|
| M1 | start to `initialize` answer | 3.3 s | 3.29 s after a clean checkout, 2.88 s on a second start |
| M2a | first outline, right after `initialize`, clean checkout | 21 s | **2.64 s** (worst 2.65). 22.9 s was seen once, on the very first start of the day on a new clone; it did not come back with a new clone, a new `SERENA_HOME`, or both (2.8 to 2.9 s). The harness cannot produce that state on demand |
| M2b | the same on a second start | 2.4 s | 2.81 s |
| M3 | Serena's own processes, 30 s after the first call | 96 MB | 105 MB: python 97, cmd 4.8, conhost 1.4, serena.exe 1.0, second python 1.0 |
| M4 | rust-analyzer for that session | 77 to 290 MB | 413 MB private (12 MB working set at that moment) plus two proc-macro servers, 3 MB each. While loading, `cargo` and `rustc` children added up to 0.6 GB for some seconds |
| M4b | seven sessions on one project | about 1 GB | **1.68 GB**: 49 processes (7 rust-analyzer, 14 python); the first session 525 MB, the others about 190 MB each 30 s after their first call |
| M5 | `tools/list` | 21 tools, 26,000 chars | 21 tools; 25,186 characters compact, 26,279 as Python prints it |

Serena starts the language server by itself after `initialize`: with a 5 s pause before the first call, the
outline took 0.09 s. No process was left behind after closing stdin, in any run.

## P1, P4: one operation on a loaded server (20 runs; median / worst seconds; characters of the answer)

| Operation | quipu | ripgrep | zod |
|---|---|---|---|
| symbols | 0.102 / 0.103; 329 | 0.102 / 0.102; 229 | 0.103 / 0.103; 2,645 |
| find_symbol with body | 0.102 / 0.102; 494 | 0.102 / 0.102; 850 | 0.103 / 0.103; 331 |
| references | 0.116 / 0.118; 855 | 0.129 / 0.131; 1,652 | 0.387 / 0.539; 45,709 |
| diagnostics | **8.116 / 8.127**; 2 | **8.124 / 8.131**; 2 | 0.516 / 0.594; 260 |
| replace_symbol | 0.103 / 0.136 | 0.103 / 0.104 | 0.116 / 0.120 |
| insert | 0.111 / 0.112 | 0.110 / 0.113 | 0.150 / 0.175 |
| rename | 0.151 / 0.158 | 0.147 / 0.152 | 0.571 / 0.871 |

No call was faster than 0.10 s; where that floor comes from was not investigated. Replace with the same
text and rename there-and-back left the tree clean in all three repositories.

## C1: identity (read a symbol, replace it with the same text)

| Repository | Symbols | Passed | Failed | Refused |
|---|---|---|---|---|
| quipu (depth 2, all) | 1,959 | 1,959 | 0 | 0 |
| ripgrep (depth 2, all) | 3,988 | 3,988 | 0 | 0 |
| zod (depth 2, every 10th of 9,446) | 945 | 878 | 0 | 67 |

**Serena has no C1 failure in Rust or TypeScript.** The 67 refusals are symbols the harness could not
address by name path (`find_symbol` returned nothing): callbacks whose generated name contains `/`, and
same-named siblings (`ZodAny[1]/…`) where the harness's guess of Serena's index may be wrong. The two causes
were not separated.

## C5: references against a word search (50 symbols each)

| Repository | Passed | Failed | First call after a cold start (3 symbols) |
|---|---|---|---|
| quipu | 46 | 4 | 5.2 to 5.4 s; equal to the loaded answer and to the oracle |
| ripgrep | 28 | 22 | 9.4 to 9.6 s; equal to both |
| zod | 43 | 7 | 1.5 s; equal to both |

Failures, read by hand:
- **One class is Serena's:** a reference on an `impl X {` or `impl Trait for X {` line is not reported. It is
  the whole failure in 8 cases (quipu 1, ripgrep 7) and part of it in 4 more. Examples: `Split`
  (quipu `src/questions.rs:127`), `MaxColumnsPreview` (ripgrep `crates/core/flags/defs.rs:4185`).
- The rest are the oracle's: the name is also a field, an enum variant, a local, a nested declaration or a
  method of a foreign type (`clone`, `as_ref`, `and_then`), none of which a depth-1 outline shows; a word in
  a doc string; a quote inside a string that hides a line. No failure of this kind was traced to a wrong
  answer from Serena. The oracle has to be tightened (names unique at every depth, fields included) before
  C5 can gate anything.
- The empty-answer race of Appendix B did not show through Serena: all nine cold first calls were complete.

## Not measured here

macOS; Go and Python; C2 to C4 and C6 to C10; P2 beyond the nine cold calls; P3, P5 to P7; M6. zod C1 on
every symbol (it was sampled). Two harness faults were found and fixed during the run (Serena's reference
line numbers are 0-based; a `\\?\` path broke the start of the TypeScript server), and the affected runs
were repeated.
