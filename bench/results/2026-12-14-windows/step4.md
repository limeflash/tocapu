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

- C2, C3, C6 and C10 as harness tasks do not exist; only the hand checks above were made. So the step's
  condition "C1, C2, C3, C6, C10 pass for four languages on Windows and macOS" holds for C1 on Windows.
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
