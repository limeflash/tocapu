# Step 4: `replace_symbol` and `insert`. Windows 11, 2026-12-14

`tocapu mcp --no-daemon`. Built: `src/edit.rs` (the symbol text of §3.2, text preparation and the atomic
write of §3.4) and the two tools with the seen-check of §3.3. 55 unit tests in the binary, 16 in the
harness; clippy and fmt clean. `find_symbol` with `body` now prints the symbol text, not the server's range.

## C1: read every symbol with `body`, write the same text back, the file must not change by a byte

| Repository | Symbols | Passed | Failed | Refused | Median `replace_symbol` |
|---|---|---|---|---|---|
| quipu (Rust) | 2,599 | 2,549 | 0 | 50 | 0.026 s |
| ripgrep (Rust) | 4,602 | 4,395 | 0 | 207 | 0.030 s |
| cobra (Go) | 789 | 789 | 0 | 0 | 0.042 s |
| zod (TypeScript) | 29,158 | 9,624 | 0 | 19,534 | 0.026 s |
| flask (Python) | 665 | 411 | 0 | 254 | not recorded |

`git diff` was clean after every run. Serena at step 0: quipu 1,959 of 1,959, ripgrep 3,988 of 3,988,
zod (every 10th) 878 passed, 67 refused; its median replace was 0.10-0.15 s.

Refusals change nothing. Their classes, from the first 50 of each report (the reports list no more):
- the name path matches two or three symbols and the harness does not pass `line` (quipu 42, ripgrep 40,
  zod 22 of the first 50);
- the body does not fit the output ceiling, so there is nothing to write back (quipu 8, ripgrep 10, zod 28);
- flask: 243 of 254 are variables, which basedpyright reports as the name only (`T = TypeVar(…)`), so
  the symbol "shares its line with other code"; 7 constants the same; 4 classes too long.
- zod's 19,534 were not classified beyond the first 50. flask's run was made before the fix to `impl`
  names, which does not concern Python; quipu was rerun after it (before: 134 refused, 89 of them `impl`).

## Checked by hand (one run each)

- Go: an unseen `replace_symbol` is refused with the current text and the same call then replaces; the
  doc comment is replaced with the function; `insert` before lands above the doc comment and `insert`
  after below the function, each with one blank line between; `go build ./...` passes afterwards.
- Rust, C6 in part: after `find_symbol` with `body`, the file was changed from outside (a line added at
  the top, the signature altered); `replace_symbol` refused and printed the new text at its new lines
  (61-80); the repeated call replaced those lines, text given at 4 spaces of indentation was re-based to
  column 0; `diagnostics` then answered for the new content.

## Not verified

- C2, C3, C6 and C10 now exist as harness tasks (section below) and pass on Windows; macOS is not run, so
  the step's condition holds for Windows only.
- The rename half of C6 (rename within the same second of an outside change) waits for step 5.
- C10 `nonascii` on Go and TypeScript: the tool refuses ("shares its line with other code"), so the
  position conversion behind a non-ASCII prefix is exercised on Rust only (20 of 20).
- C2, C3, C6, C10 were not run against Serena (the tasks are tocapu-only until step 8).
- `insert` was run by hand on Go and Rust only; `replace_symbol` with a different text on Go and Rust only.
- A locked or read-only file, a file changed during the call, a symbolic link, a BOM: unit tests on
  temporary files only, not through the tool.
- The seen-check lives in the front process: under Vibe, which starts a new process for every call,
  every `replace_symbol` would be refused once (not run under Vibe).
- Diagnostics after an edit are step 4b and are not built: the results say nothing about errors.
- macOS.

## How the work went

Grok did both rounds (29 and 23 minutes); Codex was tried once after its limit's stated reset time and
stopped on the limit again. One fix was made by hand: `insert` placed the text on the far side of an
existing blank line, gluing it to the neighbouring symbol; it now goes next to the anchor.

## C2, C3, C6, C10 (added after the first report)

Harness tasks `c2`, `c3`, `c6`, `c10` (`bench/edits.rs`), tocapu only. Files `c2-*`, `c3-*`, `c6-*`,
`c10-*-tocapu.md`. Passed / failed / refused; "skipped" are candidates the task did not use (ambiguous
name, no body opener, a name inside a Go `var (` group).

| Repository | C2 (50 functions) | C3 before + after (50 symbols) | C6 (5 rounds x 4 checks) | C10 |
|---|---|---|---|---|
| quipu | 50/0/0, build same | 100/0/0, build same | 20/0/0 | 70/0/0 |
| ripgrep | 50/0/0, build same | 100/0/0, build same | 20/0/0 | 70/0/0 |
| cobra | 50/0/0, build same | 100/0/0, build same | 20/0/0 | 54/0/0, 16 no body |
| zod | 50/0/0, 228 type errors before and after | 100/0/0, 228 before and after | 20/0/0 | 48/0/0, 22 no body |
| flask | 50/0/0, compiles | 100/0/0, compiles | 20/0/0 | 60/0/0 |

- Build check: `cargo check --all-targets`, `go build ./...`, `python -m compileall` (syntax only), and for
  zod `tsc --noEmit` through a config outside the repository; zod has no dependencies installed, so the
  check is "the same 228 errors", not "no errors".
- C2: the file differs from the old one by exactly the added line, after the body's opening line.
  1,068 candidates skipped on zod (names that match several symbols).
- C3: the oracle's own start of the comment run agreed with the tool's in 250 of 250 cases.
- C6 checks, each 5 of 5 per repository: outline after an outside change, references after it, replace
  with the old text (refused with the current text, then applied to the new lines), references after an
  outside change of a file the session never opened.
- C10 variants: LF, CRLF, mixed, BOM, no final newline, tabs/spaces flipped, non-ASCII before the name.
  In a mixed file the added line gets LF, the dominant ending (47 of 47). "No body": all 20 `nonascii`
  cases on Go and TypeScript and 3 `mixed` ones.
- Every checked-out source file of the five repositories has CRLF endings (git on Windows), so C1 to C6
  ran on CRLF files; LF is covered by C10 only.

Found by C10 and fixed: `replace_symbol` rewrote the line endings of unchanged lines of the symbol in a
file with mixed endings. `replace_lines` now keeps the bytes of the lines that open and close both texts
alike. C1 re-run after the fix: cobra 789/0/0, flask 411/0/254, quipu 2,549/0/50, `git diff` clean.

Harness faults found on the first run and fixed, not tool faults: LF was assumed for checked-out files;
a declaration was inserted inside a Go `var (` group; a TypeScript return type literal `): {` was taken
for the body's opening line.

Codex (gpt-6.1-terra, medium) wrote the harness tasks in one round of about 5 minutes.
