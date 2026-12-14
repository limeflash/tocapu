# Step 3, stopped part-way. Windows 11, 2026-12-14

## What exists (Rust only, `tocapu mcp --no-daemon`)

- `find_symbol` with `path` naming one file: name paths (suffix, anchored, substring, `Foo/new` matching
  `impl Foo` and `impl Trait for Foo`), `kind`, `body`, `max`.
- `references`: picks the symbol by name path, lists candidates when several match (`line` selects one),
  waits until rust-analyzer reports it has loaded (at most 45 s, then "still loading; call again"), brings
  open documents in line with the disk, and prints each reference with its enclosing symbol and line text.
- 24 unit tests in the binary, 16 in the harness.

## What does not exist

`find_symbol` over a directory or the whole project (answers an error); `diagnostics`; Go, TypeScript and
Python; the probe of TypeScript 7's server; C5 for four languages. Appendix B still has its unprobed
Python column. Nothing was installed.

## Measured: C5 on quipu (50 symbols, the tightened oracle), `c5b-quipu-*.md`

| | tocapu | Serena 2.1.0 |
|---|---|---|
| Passed / failed / refused | 49 / 1 / 0 | 46 / 4 / 0 |
| Median time of one `references`, server loaded | 0.015 s | 0.188 s |
| First call after a cold start (1 symbol): seconds; equal to the loaded answer and the oracle | 6.3 s; yes | 10.7 s; yes |

- tocapu's one failure and three of Serena's four are the oracle's: both tools report lines in
  `src/ui.rs` and `src/ui/settings.rs` that the word scanner does not see (the same lines for both tools;
  the scanner's fault was not found yet).
- Serena's fourth is its known class: `impl Index {` (`src/index.rs:102`) is not reported. tocapu reports
  such lines (`impl Split {`, `src/questions.rs:127`, checked by hand).
- The two samples are not the same 50 symbols (600 and 588 eligible candidates): each tool's own outline
  feeds the selection.
- The tightened oracle (names unique at full depth, longer function names, no other binding of the word,
  lifetimes not counted as quotes) was run on quipu only. ripgrep was not rerun.

## Not verified

- Two functions of one name under different `cfg` (`system_offset`, `src/time.rs`): with `line` 82 the
  answer was "0 references"; whether that is right for the inactive variant was not checked.
- `references` under `max`, the ceiling, files outside the project, a file changed between calls, a server
  crash: unit-tested on canned data or not at all; not exercised against a live server.
- P1 and P4 for tocapu's tools (the `ops` task was not run for tocapu).
- macOS.

## What went wrong in this step

Two Codex executors were run at once in one checkout. One of them rolled `bench/` and `docs/` back with
git to "leave them untouched", erasing the other's work and two document edits; all three were redone.
Executors now run one at a time and are told not to run git commands that change files. Large briefs also
came back a third done twice; the work was split into smaller rounds at the same model and effort.
