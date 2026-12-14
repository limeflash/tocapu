# Step 6: the daemon

Windows 11, 2026-12-15. tocapu only, harness option `--mode daemon` (home `target/bench/daemon-home`).
Files: `sessions-quipu-tocapu-daemon.md`, `start-quipu-tocapu-daemon.md`, `c7-*`, `c8-*`, `c9-*-tocapu.md`.

## What was built

- `src/pipe.rs`: the transport. Windows: a named pipe `\\.\pipe\tocapu-<user SID>-<8 hex of FNV-1a of the home
  path>` with a security descriptor for the user's SID only, `FILE_FLAG_FIRST_PIPE_INSTANCE`,
  `PIPE_REJECT_REMOTE_CLIENTS`; the client checks the pipe's owner before it speaks. Unix: a socket in the home
  directory with a peer check (compiled for `aarch64-apple-darwin`, never run).
- The daemon: session, call and admin connections (§1.3), the version rule with `retire`, one set of language
  servers shared by all sessions, the seen-set per session, one write lock for the process.
- The front: answers `initialize`, `tools/list`, `ping` itself; forwards each `tools/call` on its own connection;
  starts a daemon when it can take `daemon.lock`; repeats a read once when the daemon dies, never a write.
- Lifetimes: a server idle for 30 minutes is stopped; at most 6 servers; servers kept 10 minutes after the last
  session, then the daemon exits; a server that died is restarted on the next call after 1, 5, 25 s, and marked
  broken after 3 failures in 5 minutes; `tocapu restart`; each server in a Job Object that kills its tree.
- 68 unit tests in the binary (transport round trip, protocol, lifetime decisions), 26 in the harness.

## Measured on Quipu (Rust)

| | Serena 2.1.0 (step 0) | tocapu through the daemon |
|---|---|---|
| M1 `initialize` | 3.29 s | 0.009 s |
| M2a first outline, no daemon running | 2.64 s | 0.48 s (includes starting the daemon through WMI) |
| M2b outline in a second session | 2.81 s | 0.003 s |
| M3 a session's own process, private bytes | 96 MB (two Python processes) | 1.0 MB |
| M4b seven sessions, private bytes in all | 1,681 MB | 102 MB |

The 102 MB: seven fronts 7.1 MB, the daemon 1.8 MB, one rust-analyzer with two proc-macro servers and two
`conhost.exe` 93.2 MB. Serena's seven sessions ran seven rust-analyzers.
First cross-file call: 24.7 s in the first session (rust-analyzer loading), 0.007 s in a second session on the
same daemon (hand run).

## Correctness through the daemon (passed / failed)

| | quipu (Rust) | cobra (Go) | zod (TypeScript) | flask (Python) |
|---|---|---|---|---|
| C7 two sessions, different symbols at the same moment | 10/0 | 10/0 | 10/0 | 10/0 |
| C7 two sessions, the same symbol | 10/0 | 10/0 | 10/0 | 10/0 |
| C8a language server killed, then reads | 5/0 | 5/0 | 5/0 | 5/0 |
| C8b daemon killed, then a read | 5/0 | 5/0 | 5/0 | 5/0 |
| C8c daemon killed 0 to 38 ms into a write | 20/0 | 20/0 | 20/0 | 20/0 |
| C8d file held open so the rename is refused | 5/0 | 5/0 | 5/0 | 5/0 |
| C9 paths outside the root (4 forms x 3 tools) | 4/0 | 4/0 | 4/0 | 4/0 |

- C7 same symbol: one session replaces, the other is refused and shown the winner's text; the file holds
  exactly the winner's line.
- C8c: the file was never anything but the original or the complete edit. Where the kill landed: quipu and
  flask before the write (20 of 20 "error, unchanged"), zod after it (20 "error, changed": the answer says the
  file is either unchanged or completely changed), cobra after the answer (20 "success, changed"). No round
  caught the write itself in progress.
- C8d: an error, the file unchanged, no temporary file left; after the handle is closed the replace succeeds.
- C9: `..`, an absolute path, a junction inside the repository pointing outside, an alternate data stream:
  every `symbols`, `find_symbol` and `replace_symbol` refused, the outside file unchanged.

Hand run of lifetimes (rust-analyzer, daemon with `--idle 6 --life 8`): a killed server → "restarting; wait 1
seconds; call again", then the next call works; an idle server is stopped while the session stays; after the
session closes the daemon exits with code 0 and leaves no process.

## Under the agents (the real daemon, 2026-12-15)

Project `target/bench/repos/quipu`, a separate home (`target/bench/agent-home`), the server given per run as in
step 1; no global configuration of any agent was changed. One prompt: `symbols` on `src/json.rs`, then
`references` to `/parse`.

| | Claude Code 2.1.346 | Codex 0.177.4 | Mistral Vibe 3.2.1 |
|---|---|---|---|
| Front started, session opened in the daemon | yes | yes | yes |
| Tool calls answered through the daemon | **not run**: the CLI answered "OAuth session expired" before the model's turn | both (77 references in 27 files) | both, the same answers |
| The front's end seen by the daemon | session closed | session closed (step 1: no end of input seen) | session closed |
| Daemon and rust-analyzer alive after the agent exited | no server was started, so the daemon exited with its last session, as designed | **yes** (`status`: the server, no sessions) | **yes** |
| Daemon started by | the front, through WMI | the front, through WMI | Codex's daemon reused; in a second run started by Vibe's front through WMI |

- Vibe after Codex used the daemon Codex's front had started: one rust-analyzer for two agents.
- Vibe, one prompt with `find_symbol` then `replace_symbol` on the same symbol: both calls went through one
  front, so the seen-check passed and the replace was made (one line added, no new errors). Step 1's finding
  stands in part: Vibe may start one more front only to list the tools, but the calls of one prompt share a
  front. Whether a second prompt of an interactive session keeps that front was not tested.

## Found on the way

- The pipe name used the standard hasher, which is not promised to be the same in every build; a front and a
  daemon of two builds would not have met. Replaced by FNV-1a.
- basedpyright did not start under a daemon created through WMI ("uv trampoline failed to canonicalize script
  path"). Not a fault of the tool: it had been installed from inside the Claude desktop app, which keeps its own
  private copy of `%APPDATA%`, so the real system had the launcher but not the tool. Reinstalled from an ordinary
  terminal (`uv tool install basedpyright --force`, the same 1.40.2).
- Harness faults, not tool faults: C7 reused sessions between rounds (a session that was once shown a text has
  seen it), and passed a line number that the other session's edit had shifted.

## Not verified

- **macOS**: nothing of the Unix side was run. The step's condition names both systems.
- **Claude Code with the real daemon**: the model's turn did not run (expired login of the command-line client), so no tool call and no surviving server were seen under it. OpenCode: not installed. Agents started from desktop apps, and sessions ended by closing a window: not run.
- **A second Windows account connecting to the pipe** (the test §6.2 asks for): needs a second account on the
  machine, which was not created.
- A language server suspended (C8e); a server or the daemon killed while a read is in flight (the kills here
  come before the call); a write caught mid-commit.
- The version rule (`retire`) between two real builds, the limit of 6 servers with eviction, the "broken" state
  after three failures: unit tests only. M6 (update while sessions run) belongs to step 7.
- Whether the two `conhost.exe` under the daemon ever show a window.
- ripgrep was not run through C7 to C9.

Codex (gpt-6.1-terra, medium) wrote it in five rounds (the first stopped after the state split; transport,
protocol, lifetimes and harness followed, 3 to 7 minutes each). By hand: the stable pipe name, the two harness
fixes, the reinstall of basedpyright.
