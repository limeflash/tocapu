# Step 5: `rename`

Windows 11, 2026-12-15. tocapu only. Files: `c4-*-tocapu.md`, `c6-*-tocapu.md`.

## What was built

`rename` (name, path, new_name, optional line): finds the symbol, waits for the server to be loaded,
`prepareRename`, `rename`; accepts `documentChanges` and `changes`; refuses file operations; checks that
the text on disk under every edit is the old name (if not: opens the files and asks once more); refuses
an edit outside the project root, inside a dependency or build directory below the root, with a stale
version, overlapping, out of range, in a file that is not UTF-8 or is read-only; writes every file
atomically and restores the ones already written if a later one fails; then tells the server and reports
new errors over the changed files (ten lines at most). 61 unit tests in the binary, 24 in the harness.

## C4: rename round trip (30 symbols per repository)

Rename to a fresh name, build, rename back, the tree must be as in git. Passed / failed / refused; skipped
are candidates the task did not try (trait impls, tests, names like `new` and `main`, ambiguous names).

| Repository | Result | Largest rename | Median call |
|---|---|---|---|
| quipu (Rust) | 30/0/0 | 24 edits in 2 files | 0.24 s |
| ripgrep (Rust) | 29/0/1 | 18 edits in 2 files | 0.14 s |
| cobra (Go) | 29/0/1 | 122 edits in 21 files | 0.11 s |
| zod (TypeScript) | 27/2/1 | 99 edits in 16 files | 0.25 s |
| flask (Python) | 30/0/0 | 27 edits in 5 files | 0.24 s |

- The three refusals are the servers' own: gopls (the rename would break an interface of `sort`),
  typescript-language-server (a constructor), rust-analyzer ("No references found" for a test function).
- The two zod failures are `ZodError/toString` and `ZodError/message`, overrides of members of the
  built-in `Error`: tsserver renames every `toString` it finds (also `Object.prototype.toString`, 10
  edits in 6 files), the project no longer type-checks and renaming back does not restore the tree.
  The tool's answer listed 8 new errors for that rename (read by hand). It is the server's edit, applied
  as given; the design reports and does not judge (§3.7). The harness does not exclude such names.
- Build check as in C2; for zod "the same 228 errors", for flask syntax only.

## C6 with the rename half

A file that uses the symbol and that the session never opened is changed from outside (3 lines added at
the top), the symbol is renamed at once and renamed back: the file equals the outside version and
nothing else changed, 5 of 5 on each of the five repositories. The other four C6 checks still pass
(25/0/0 per repository).

## Found and fixed

The check for dependency and build directories looked at the whole path, so a project that itself lies
under a directory named `target` (the harness's repositories do) was refused entirely. It now looks only
at the part below the session root.

## Not verified

- The retry of §3.7 step 4 (the server answered from an old copy): whether it ran in the C6 rounds is
  not recorded; the rounds pass either way.
- A write that fails partway (restore of the files already written): unit level only.
- A rename whose edit touches a dependency directory (C9), a read-only file, a file held open.
- Renaming types, fields and methods was sampled together with functions; no count per kind.
- Serena through C4. macOS.

Codex (gpt-6.1-terra, medium) wrote the tool and the tasks in one round of about 10 minutes; the fix
above was made by hand.
