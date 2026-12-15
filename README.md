# tocapu

A small MCP server that gives coding agents symbol-level reading and editing through language servers:
`symbols`, `find_symbol`, `references`, `replace_symbol`, `insert`, `rename`, `diagnostics`. One binary, Rust,
standard library only. One daemon per user keeps the language servers and shares them between every agent
session. Working name; the design is in [docs/DESIGN.md](docs/DESIGN.md).

Languages: Rust (rust-analyzer), Go (gopls), TypeScript and JavaScript (typescript-language-server),
Python (basedpyright or pyright). The servers are not shipped; `tocapu doctor` says what is missing.

## Install

```powershell
$env:TOCAPU_RELEASE_URL = '<folder or URL with the release archive>'; .\install.ps1
tocapu install     # adds the server to Claude Code, Codex, OpenCode, Mistral Vibe
tocapu doctor
```

Running `install.ps1` again is the update; it works while sessions are open. `tocapu uninstall` removes the
entries. macOS: `install.sh` (written, not yet run on a Mac).

## Compared with Serena 2.1.0

Every number was taken on one machine (Windows 11, 2026-12-14 and 2026-12-15) by the harness in `bench/`,
which drives both tools over MCP. Raw reports and what each number means: `bench/results/2026-12-14-windows/`
(`step8.md` is the summary). Repositories, pinned by commit: Quipu and ripgrep (Rust), cobra (Go), zod
(TypeScript), flask (Python). Nothing has been measured on macOS.

### Time and memory (Quipu, Rust)

| | Serena | tocapu |
|---|---|---|
| Server start to the `initialize` answer | 3.29 s | 0.009 s |
| First outline of a file, nothing running | 2.64 s | 0.48 s |
| The same in a second session | 2.81 s | 0.003 s |
| Memory of one idle session | 96 MB | 1.0 MB |
| Seven sessions on one project, in all | 1,681 MB | 102 MB |
| `tools/list` | 21 tools, 25,186 characters | 7 tools, 4,103 characters |
| One call, server loaded: outline / find a symbol / references | 0.10 / 0.10-0.15 / 0.10-0.15 s | 0.003 / 0.003 / 0.011 s |
| Update while three sessions run | not run; the recorded incident is an update that broke the installation | 2.0 s, all sessions keep working (3 runs) |

### Correctness (passed / failed / refused)

| Task | Tool | Quipu | ripgrep | cobra | zod | flask |
|---|---|---|---|---|---|---|
| C2 replace a function body, 50 per repository | Serena | 50/0/0 | 50/0/0 | 50/0/0 | 50/0/0 | 50/0/0 |
| | tocapu | 50/0/0 | 50/0/0 | 50/0/0 | 50/0/0 | 50/0/0 |
| C3 insert before and after, 100 | Serena | 100/0/0 | 100/0/0 | 81/19/0 | 94/6/0 | 94/2/4 |
| | tocapu | 100/0/0 | 100/0/0 | 100/0/0 | 100/0/0 | 100/0/0 |
| C4 rename and back, 30 | Serena | 27/2/1 | 30/0/0 | 28/0/2 | 27/2/1 | 30/0/0 |
| | tocapu | 30/0/0 | 29/0/1 | 29/0/1 | 27/2/1 | 30/0/0 |
| C5 references against a word search, 50 | Serena | 46/4/0 | 38/12/1 | 47/3/0 | 46/4/1 | 43/7/0 |
| | tocapu | 49/1/0 | 45/5/1 | 48/2/0 | 47/3/4 | 40/10/0 |
| C6 a file changed from outside, 25 checks | Serena | 12/5 | 12/5 | 20/5 | 20/5 | 20/5 |
| | tocapu | 25/0 | 25/0 | 25/0 | 25/0 | 25/0 |
| C10 line endings, byte-order mark, tabs, non-ASCII | Serena | 10/60 | 10/60 | 9/54 | 7/54 | 10/50 |
| | tocapu | 70/0 | 70/0 | 54/0 | 48/0 | 60/0 |

What is behind the rows where the tools differ, each seen again by hand:

- **C10.** On Windows Serena writes every line of an edited file with CRLF. A file that had LF endings is
  changed on every line by one edit (Quipu `src/json.rs`: 513 LF lines before, 514 CRLF lines after one
  `replace_symbol_body`). Only the all-CRLF variant passes.
- **C6.** After another program changed a file, Serena's rename edited it by the old positions: with three
  lines added on top of `src/context.rs`, renaming `text_of` turned `.read_to_end(` into `.text_of_zz_end(`,
  and renaming back left it so. 0 of 21 such round trips passed. On the two Rust repositories 2 of 5 rounds
  also ended in an error of the references call.
- **C3.** Serena's `insert_before_symbol` puts the new code between a symbol and its comment in Go,
  TypeScript and Python (27 of 300).
- **C4.** On Quipu two of Serena's renames never answered (240 s limit), and every later call of that session
  timed out too until the server was restarted. Both tools fail the same two zod symbols (`ZodError.message`,
  `ZodError.toString`): the TypeScript server renames unrelated built-in members.
- **C5** is the task where tocapu is behind on one language: flask, 40 of 50 against Serena's 43. The samples
  differ per tool, and the word-search oracle cannot pass Python fully for either.

Only tocapu has these, so there is no Serena column: two sessions editing one file at the same moment (40 of
40), killed language server and daemon (120 of 120 rounds without a half-written file), paths outside the
project (16 of 16 refused).

### Not measured

macOS, for both tools. OpenCode. Serena through the identity task on Go and Python. Time of first cross-file
call against completeness (P2), daemon overhead (P3), the remaining performance rows of the design (P5 to P7).
What agents do with the tool in ordinary work (§8.4 of the design) starts being counted now.
