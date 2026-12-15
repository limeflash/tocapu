# Step 8: both tools through the suite

Windows 11, 2026-12-15. The comparison table is the repository's `README.md`; this file says where each
number comes from and what was done to trust it.

## Sources

| Numbers | Files |
|---|---|
| Serena C2, C3, C4, C6, C10 | `c2-*-serena.md` … `c10-*-serena.md` (this step) |
| tocapu C1 to C6, C10 through the daemon | `*-tocapu-daemon.md` (this step) |
| C5 both tools | `c5c-*`, `c5b-quipu-*` (step 3) |
| C7, C8, C9 | `c7-*`, `c8-*`, `c9-*-tocapu.md` (step 6) |
| Time, memory, `tools/list` | `README.md` here (step 0), `step1.md`, `step3.md`, `step6.md`, `step7.md` |

## tocapu through the daemon (regression, passed / failed / refused)

| | quipu | ripgrep | cobra | zod | flask |
|---|---|---|---|---|---|
| C1 | 2,549/0/50 | 4,395/0/207 | 789/0/0 | 472/0/986 (every 20th) | 411/0/254 |
| C2 | 50/0/0 | 50/0/0 | 50/0/0 | 50/0/0 | 50/0/0 |
| C3 | 100/0/0 | 100/0/0 | 100/0/0 | 100/0/0 | 100/0/0 |
| C4 | 30/0/0 | 29/0/1 | 29/0/1 | 27/2/1 | 30/0/0 |
| C5 | 49/1/0 | not obtained | 48/2/0 | 47/3/4 | 40/10/0 |
| C6 | 25/0 | 25/0 | 25/0 | 25/0 | 25/0 |
| C10 | 70/0 | 70/0 | 54/0 | 48/0 | 60/0 |

The same as without the daemon, to the symbol. C5 on ripgrep through the daemon ended with exit code 1 twice
and no report; the cause was not found (the log's last line is a `git clean` warning about a file in
`target/debug` that could not be removed). The README uses the step 3 number for it.

## Serena: how the failures were checked

The harness code for Serena's edit tasks was written in this step, so every class of failure was looked at
before it was counted.

- Two classes were faults of the harness and were fixed, then the task was run again: Serena's symbol text
  starts at the name (no indent, in TypeScript no `export const`), and the check compared the first line
  literally. Before the fix: C2 on Quipu 33/17, on zod 20/30. After: 50/0 both.
- C10, by hand: `src/json.rs` of Quipu made LF-only (513 LF, 0 CRLF), one `replace_symbol_body` → 514 CRLF.
- C6 rename half, by hand with CRLF-only content, so that line endings are not the cause: references to
  `text_of`, three comment lines put on top of `src/context.rs` by another program, rename to `text_of_zz`
  ("4 changes applied") and back ("3 changes applied"): the file keeps `.text_of_zz_end(&mut raw)` where
  `.read_to_end(&mut raw)` was.
- C4 on Quipu: the first run stood still for 50 minutes. Serena's log shows `rename_symbol` of `/Remote/get`
  with no end, "Tool execution timed out after 240 seconds", and the same for every later call. The harness
  now starts a new Serena after such a call and counts the symbol as failed; the second run had two (`/Arm`,
  `/Remote/get`). tocapu renames both.
- C3 "declaration is not before comments" (19 cobra, 6 zod, 2 flask): not looked at by hand in this step; it is
  the behaviour the design recorded from a probe (§8.3, row C3).
- Not looked at by hand: Serena's two C6 outline failures per Rust repository (the report shows an error of
  `find_referencing_symbols` in rounds 3 and 5).

Time of the whole C4 task on Quipu: Serena 635 s (two 240 s hangs in it), tocapu 93 s. C2: 51 s and 19 s;
most of both is `cargo check`.

## Not done in this step

- macOS for either tool. The step's row names both systems.
- Serena through C1 on Go and Python; P2, P3, P5, P6, P7.
- The owner's rule files still name Serena: switching them is his act. By the table, tocapu is not behind
  Serena on any edit task in any of the four languages; on references it is behind on flask by 3 of 50 with
  an oracle that cannot pass Python.
- §8.4 (B1 to B6): the daemon's log has the events; nothing counts them yet.

Codex (gpt-6.1-terra, medium) made the harness run Serena's edit tasks in one round (5 minutes); the two
oracle fixes, the restart after a hung call and the checks by hand were done in the main session.
