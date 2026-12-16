# Step 9: C/C++, Kotlin, Swift, Vue, and React files (Windows, 2026-12-15)

Servers: clangd 19.1.2, Kotlin LSP by JetBrains 0.1 (build 262.9593), sourcekit-lsp of Swift 6.4.3,
@vue/language-server 3.4.1 with typescript-language-server 5.1.3 and TypeScript 5.9.3.
Every run went through the daemon (`--mode daemon`); the files are `c*-<project>-tocapu-daemon.md` here.

## The suite on one project per language (passed / failed / refused)

| Project (language) | C1 symbol text | C2 replace | C3 insert | C4 rename | C6 session | C10 file forms |
|---|---|---|---|---|---|---|
| sds (C) | 44/0/0 | 40/0/0 | 85/1/0 | 30/0/0 | 15/0/0 | 54/0/0 |
| yaml-cpp (C++) | 377/0/105 | 50/0/0 | 56/0/0 | 29/1/0 | 15/0/0 | 36/0/0 |
| kotlinx-cli (Kotlin) | 139/0/66 | 29/0/0 | 63/5/0 | 19/2/9 | 15/0/0 | 35/0/0 |
| swift-argument-parser (Swift) | 615/0/714 | 50/0/0 | 100/0/0 | 30/0/0 | 25/0/0 | 7/0/0 |
| zustand (React, `.tsx`) | 609/0/996 | 50/0/0 | 36/0/0 | 28/0/2 | 15/0/0 | 18/0/0 |
| vitesse-lite (Vue) | 7/0/5 | 1/0/0 | 2/0/0 | 1/0/0 | 15/0/0 | 6/0/0 |

No build was run for these projects, so "passed" for C2 to C4 means the bytes are the expected ones, not
that the project compiles. vitesse-lite has seven small components: its numbers are small.
C6 shows 15 where the chosen symbol has no reference in another file (the closed-file and rename
scenarios were not run there).

### The failures, each looked at

- **sds C3, 1:** a comment, then a `#define`, then the function. tocapu inserts "before" the function
  below the `#define`; the harness expects above the comment. Not counted as a fault of either.
- **yaml-cpp C4, 1:** renaming a constructor back (`EmitFromEvents`); the first rename renamed the class.
  Not looked at further.
- **kotlinx-cli C3, 5:** harness faults, checked by hand on two of them: three files have no final
  newline (the insert after the last symbol is right), and kotlin-lsp's range starts at the KDoc
  comment, so "before" is above the comment, which is what the harness reports as wrong.
- **kotlinx-cli C4, 2 failed, 9 refused:** the server's own refusals ("already declared",
  "will be shadowed", "cannot be renamed" for property getters), and three operator functions where
  the server's edit is not the name (refused, nothing written).
- **Refused in C1:** symbols that share a line with other code (enum cases, constructor parameters,
  callbacks inside a call); the answer says to edit them as text.

## What had to be built for these servers (each found by a failing run)

- **A start that outlives the call.** kotlin-lsp's first `initialize` in a project took 39.7 s (Gradle
  import), 5.6 s after that. A server now starts on its own thread (limit 180 s for Kotlin, 60 s for the
  others); a call that cannot wait answers "kotlin-lsp is starting (N s); call again".
- **clangd pushes twice.** After a header changes it pushes diagnostics built from the old headers,
  reports the file idle, and pushes the right ones 70 ms later (measured). tocapu asks for clangd's
  file status and takes the answer once it has stood for 0.5 s. Without this a correct rename was
  reported as "1 new error".
- **clangd without `compile_commands.json`** parses guesses: in yaml-cpp `class YAML_CPP_API Emitter`
  became a variable. tocapu adds the line "clangd: no compile_commands.json; only open files are
  searched" to `references` and `rename`.
- **kotlin-lsp renames by the smallest difference** (`printWarning` → `printWarn` arrives as
  "delete `ing`"). The check that an edit really is the rename now accepts that.
- **sourcekit-lsp answers from a partial index** while it indexes (12 references instead of 44, no
  error), starts indexing about 5 s after start, and re-indexes a file only when the client says it
  changed. tocapu waits for the index, compares the modification time of every `.swift` file before each
  call, reports the changed ones and waits for that index run. Before this: 15 of 30 renames back left
  files behind, and references after an outside change were stale (0 of 5); after: 30 of 30, 5 of 5.
  The price: a rename's median is 6.4 s.
- **Rename sends every file's new text before it checks any of them** (one file's errors depend on the
  others): a Swift rename over two files reported 2 errors that were gone a moment later.
- **Vue needs two servers for one file.** vue-language-server gives the outline and asks the client to
  relay `tsserver/request` to typescript-language-server, which carries `@vue/typescript-plugin` and
  answers references, rename (also inside `<template>`) and errors. Seen by hand: a rename of a
  function used in `@click` changed the template; a rename in a `.ts` file changed the `.vue` file that
  imports it; an inserted type error was reported with its line in the `.vue` file.

## The four first languages after these changes

C2, C3, C4, C6, C7, C8, C10 on quipu, cobra, flask and zod through the daemon: the same numbers as on
2026-12-14 (zod C4 27/2/1 as before), no new failure. zod C2, C4, C6 again with the Vue build: same.

## Not verified

- macOS for all of this; the build and unit tests run in CI only.
- A Kotlin project larger than 33 files; a Swift package larger than 145 files (the per-call scan of
  modification times and the 5 s wait are sized for this one).
- Swift on Windows needs `SDKROOT` and the toolchain on `PATH`; a program started before the toolchain
  was installed does not have them ("Loading the standard library failed").
- clangd writes `.cache/` into the project and sourcekit-lsp writes `.build/`.
- Serena was not run on these projects: there is no comparison for the new languages.
- `insert` on a `.tsx` file by hand; the harness's C3 covers it (36/0/0).

## Serena 2.1.0 on the same projects (passed / failed / refused; skipped where it matters)

Same harness, same commits, `--tool serena`, Serena's own language servers (clangd 19.1.2, its Kotlin LSP,
sourcekit-lsp 6.4.3 from PATH, its Vue and TypeScript servers). Serena's `tool_timeout` was lowered from 240 to
60 s in the bench home after the first sds run lost two hours to timeouts. Three runs went in parallel, so no
times are compared. Files: `c*-<project>-serena.md`.

| Project | C1 | C2 replace | C3 insert | C4 rename | C6 session | C10 file forms |
|---|---|---|---|---|---|---|
| sds (C) | 44/0/0 | 8/0/0, 35 skipped | 6/2/0, 39 skipped | 4/0/0, 39 skipped | 15/0/0 | 1/18/0, 51 skipped |
| yaml-cpp (C++) | 18/0/28 | 32/0/0, 332 skipped | 35/0/27 | 1/2/27, 140 skipped | 15/0/0 | 1/6/0, 63 skipped |
| kotlinx-cli (Kotlin) | 139/0/1 | 38/0/0 | 91/5/0 | 15/15/0 | 15/0/0 (clean rerun) | 7/42/0 |
| swift-argument-parser | 751/0/12 | 50/0/0 | 86/14/0 | 10/17/3 | 15/10/0 | 1/6/0 |
| zustand (React) | 480/0/4 | 50/0/0 | 98/2/0 | 28/0/2 | 15/0/0 | 6/36/0 |
| vitesse-lite (Vue) | 1/0/0 | 1/0/0 | 2/0/0 | 1/0/0 | 0/5/0 (harness) | 1/6/0 |

What the differences are:

- **C and C++: Serena's clangd stops answering.** After a few edits a `textDocument/documentSymbol` request
  gets no answer; every later call times out (235 s, then 55 s with the lower limit). Seen in three of three
  repeats of sds C2 (8 passed, 35 timed out each time) and in every C/C++ task with edits; yaml-cpp C2 lost
  325 of 364 calls. tocapu with the same clangd: 40/0 and 50/0. Cause not proven; the log shows a fast
  open–change–close–open of one file just before the hang.
- **Swift: stale answers.** C6 closed-file references 0 of 5, references 3 of 5, renames back leaving files
  changed (16 of the 17 C4 failures; one Windows "access denied" on Serena's temp file). The same faults tocapu
  had before its index wait and changed-file reports.
- **Kotlin C4:** 5 server refusals ("already declared"), 1 "file not found", 9 renames back leaving files
  changed (tocapu 19/2/9 with the 9 refused before writing).
- **C10:** Serena passes only the CRLF variant on every project, as on cobra on 2026-12-14 (Serena writes
  `line_ending: native`).
- **C3 differences** are mostly placement: Swift 12 of 14 and zustand 2 of 2 put the new code below the
  doc comment where the harness expects it above. Not counted as anyone's fault.
- **Not Serena's fault:** vitesse-lite C6 (the harness asks for depth 0, `go` is inside `script setup`); the
  first kotlinx-cli C6 run (a file left by the C4 run; 15/0 on a clean clone). C1 counts differ because
  the harness sees different outlines from each tool; compare failure rates, not counts.
