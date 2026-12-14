# Step 3: the four reading tools on four languages. Windows 11, 2026-12-14

`tocapu mcp --no-daemon`; servers: rust-analyzer (rustup), gopls, typescript-language-server (the copy
Serena installed, named in the test `config`), basedpyright 1.40.2 (installed with the owner's word:
`uv tool install basedpyright`). Raw reports: `c5c-*.md`, `c5b-*.md`, `ops-*-tocapu.md`.

## What exists

`symbols`, `find_symbol` (one file, a directory, the whole project), `references`, `diagnostics` for
Rust, Go, TypeScript/JavaScript and Python, from one language table in `src/lang.rs`. 35 unit tests in
the binary, 16 in the harness; clippy and fmt clean.

## C5: references against the word oracle, 50 symbols per repository

| Repository (language) | tocapu passed / failed / refused | Serena 2.1.0 | Median `references`: tocapu, Serena |
|---|---|---|---|
| quipu (Rust) | 49 / 1 / 0 | 46 / 4 / 0 | 0.015 s, 0.188 s |
| ripgrep (Rust) | 45 / 5 / 1 | 38 / 12 / 1 | 0.022 s, 0.190 s |
| cobra (Go) | 48 / 2 / 0 | 47 / 3 / 0 | 0.008 s, 0.138 s |
| zod (TypeScript) | 47 / 3 / 4 | 46 / 4 / 1 | 0.019 s, 0.371 s |
| flask (Python) | 40 / 10 / 0 | 43 / 7 / 0 | 0.013 s, 0.165 s |

- The samples differ per tool (each tool's outline feeds the selection), so the rows compare rates, not
  the same symbols.
- Every tocapu failure was read. None was found to be a wrong answer of the tool; all are the oracle's:
  the word in a docstring or comment (flask 6, ripgrep 1), a call through `super()` or an untyped value
  that is another symbol (flask 4, ripgrep 1), a second symbol of the same name the uniqueness rule did
  not see (cobra 2, zod 2), lines the scanner skips (quipu 1, ripgrep 1, zod 1), a use inside a
  `macro_rules!` body (ripgrep 1), not classified (ripgrep 1: `tests/matchedf`).
  Consequence: C5 at this oracle cannot show "passes" for Python; it shows no tool error in 250 symbols.
- Refusals are the harness's: names with spaces in zod's test callbacks (4), one outline cut at the
  ceiling (ripgrep).
- First call after a cold start, 3 symbols per repository: the answer equalled the loaded answer in
  15 of 15 for tocapu (1.2-2.9 s on Go, TypeScript, Python; 12.8-30.3 s on ripgrep, 6.3 s on quipu),
  and in 15 of 15 for Serena (1.5-6.7 s; ripgrep 12.3-18.6 s).

## P1: time of one call, server loaded (`ops`, 20 runs)

| | quipu (Rust): tocapu, Serena | zod (TypeScript): tocapu, Serena |
|---|---|---|
| `symbols` | 0.003 s, 0.10 s | 0.008 s, — |
| `find_symbol` | 0.003 s, 0.10-0.15 s | 0.005 s, — |
| `references` | 0.011 s, 0.10-0.15 s | 0.158 s, 0.39 s |
| `diagnostics` | 0.003 s, 8.1 s | 0.003 s, 0.5 s |

Serena's numbers are from `README.md` (step 0). The two `diagnostics` are not the same work: Serena
waits about 8 s on Rust; tocapu answers what rust-analyzer has now and says in the header whether
`cargo check` has finished. After an edit the error from `cargo check` (E0308) was in the answer of a
call made 1 s after the file changed (one run, quipu).

## Checked by hand (one run each unless said)

- `diagnostics` with an injected type error, then the file restored: Rust, Go (3 runs), TypeScript,
  Python: the error appears and disappears.
- `find_symbol` with no `path` and with a directory: Rust, Go, Python, TypeScript.
- basedpyright probe (the Appendix B script): `positionEncoding` not named (utf-16); references and
  rename complete 0.01 s after open on a 3-file fixture; `workspace/symbol` answers an empty list until
  the log line "Found N source files" (1.2 s on flask), so tocapu waits for that line (5 s at most);
  pull diagnostics work; a file changed on disk is seen only after `workspace/didChangeWatchedFiles`;
  parameters come back as children of functions (dropped by tocapu).

## Not verified

- One Go `diagnostics` session answered "gopls has not reported on this file yet" three times in a row;
  the same sequence then passed 3 of 3 and the cause was not found.
- `system_offset` (two functions under different `cfg`): "0 references" for the variant at line 82.
- TypeScript's `6133` (unused) arrives with severity 1 and is printed as an error.
- flask has no installed dependencies: 11 "import could not be resolved" errors are the true state.
- The probe of TypeScript 7's native server, P1 on Go and Python, `max` cuts and server crashes against
  a live server, macOS, `.tsx`/`.jsx`/`.pyi` files, a repository holding two languages.
- A file changed on disk and not open is not announced to basedpyright (`didChangeWatchedFiles` is not
  sent): references from such a file may be stale. The same question for gopls and tsserver is open.

## How the work went

Executors: Codex (gpt-6.1-terra) for all rounds but the last; its usage limit ran out, and the last
round (`diagnostics` for three languages) was done by Grok, as the owner's table says. Live tests were
run by hand: the executors' sandboxes cannot start language servers.
