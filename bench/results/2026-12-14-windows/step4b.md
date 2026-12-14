# Step 4b: diagnostics after `replace_symbol` and `insert`

Windows 11, 2026-12-14/15. tocapu only. Files: `c4b-*-tocapu.md`, `c1-*-tocapu-4b.md`, `c2-*-tocapu-4b.md`,
`c3-*-tocapu-4b.md`.

## What was built

After a write the answer of `replace_symbol` and `insert` ends with one of: `no new errors (<server>)`,
`K new errors (<server>):` with at most ten `line: message` lines, `diagnostics skipped: ...`, or
`diagnostics not ready (<server>); call diagnostics`; the count of warnings in the file is appended when
it is not zero. "Before" is read just before the write and "after" just after it, by one function:
pull (`textDocument/diagnostic`) for rust-analyzer (4 s) and basedpyright (3 s); for gopls the push that
names the version just sent (2 s); for typescript-language-server two requests to tsserver itself
(`syntacticDiagnosticsSync`, `semanticDiagnosticsSync`) through the server's command
`typescript.tsserverRequest`, with the pushes (taken when 1 s passed without a new one, 3 s) as the
fallback when the command fails. Errors are compared as multisets of (code, message); of several errors with the
same text, those inside the edited lines are reported as the new ones.

## Harness task `c4b`

In the repository's default file an old type error is appended from outside; then for 10 functions:
add a correct statement ("good"), replace it with a type error ("bad"), restore the original ("back").
Passes: good and back answer `no new errors`; bad answers `1 new error` with the line of the bad statement.

| Repository | good | bad | back | median per edit |
|---|---|---|---|---|
| quipu (Rust) | 10/10 | 10/10 | 10/10 | 0.03 s |
| ripgrep (Rust) | 10/10 | 10/10 | 10/10 | 0.06 s |
| cobra (Go) | 10/10 | 10/10 | 10/10 | 0.015 s |
| zod (TypeScript) | 10/10 | 10/10 | 10/10 | 0.19 s (1.59 s with pushes, and 1 "not ready") |
| flask (Python) | 10/10 | 10/10 | 10/10 | 0.10 s |


## C1 to C3 with it on (passed / failed / refused)

| Repository | C1 | C2 | C3 | median edit C1 / C2 / C3 |
|---|---|---|---|---|
| quipu | 2,549/0/50 | 50/0/0, build same | 100/0/0, build same | 0.036 / 0.127 / 0.234 s |
| ripgrep | 4,395/0/207 | 50/0/0, build same | 100/0/0, build same | 0.042 / 0.172 / 0.110 s |
| cobra | 789/0/0 | 50/0/0, build same | 100/0/0, build same | 0.048 / 0.111 / 0.090 s |
| zod | 472/0/986 (every 20th symbol) | 50/0/0, same 228 errors | 100/0/0, same 228 errors | 0.048 / 0.059 / 0.062 s |
| flask | 411/0/254 | 50/0/0 | 100/0/0 | 0.018 / 0.107 / 0.090 s |

Cost: before 4b the median C2 edit was 0.03 / 0.04 / 0.09 / 0.017 / 0.02 s (quipu, ripgrep, cobra, zod,
flask). With the first version, which read the pushes, a TypeScript edit took 1.6 s in `c4b` and 3 to 3.7 s
in C2 and C3 (median): the server asks tsserver only 300 to 800 ms after a change, publishes nothing
when a file stays clean, and marks no end. Asking tsserver directly: 0.19 s in `c4b`, 0.06 s in C2 and C3.

## Found and fixed

- gopls sends late pushes for older versions of a file; counting pushes took one of them for the answer
  and reported the old error as new (1 of 10 on the first run). Pushes are now matched by version.
- With an old and a new error of the same text, the line of the old one was printed; errors inside the
  edited lines are now preferred.

## Not verified

- How often C2 and C3 edits answered "skipped" or "not ready": those tasks do not read the answer text.
- Errors that only `cargo check` finds (borrow checker, lints) are not waited for; the label says so.
- An edit that introduces an error in ANOTHER file: only the edited file is compared.
- `insert` in `c4b` (only `replace_symbol` is exercised there); `rename` is step 5.
- The fallback to pushes on TypeScript (the command did not fail in any run).
- macOS. Serena was not run through `c4b`.

Codex (gpt-6.1-terra, medium) wrote the feature and the task in one round of about 6 minutes; the two
fixes above were made by hand.
