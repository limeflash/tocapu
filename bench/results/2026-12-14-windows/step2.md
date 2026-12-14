# Step 2: the LSP client inside the front, and `symbols` for Rust. Windows 11, 2026-12-14

`tocapu mcp --no-daemon` starts rust-analyzer 1.100.0 itself (found through `rustup which`), one per server
root, and answers `symbols`. The other six tools still answer "not implemented". 25 unit tests.
Raw run: `start-quipu-tocapu-step2.md`.

## First call (quipu `src/json.rs`, clean checkout, the call sent right after `initialize`; 3 runs)

| # | What | Serena 2.1.0 | tocapu |
|---|---|---|---|
| M1 | start to the `initialize` answer | 3.29 s | 0.010 s median (0.042 worst) |
| M2a | first outline, clean checkout | 2.64 s | **0.116 s** median (0.179 worst) |
| M2b | the same on a second start | 2.81 s | 0.111 s (0.141 worst) |
| | process tree 30 s after the first call | 524 MB private (rust-analyzer 413) | 91 MB private: rust-analyzer 82, two proc-macro servers 3.3 each, the front 1.1 |

The memory rows are not like for like: tocapu sends `cachePriming.enable: false` (§4.1) and Serena's
settings differ; both were read 30 s after the first call, tocapu's after rust-analyzer reported
quiescent (21.8 s, below). No process was left behind after the harness killed the front's tree, and no
orphaned rust-analyzer after a Codex session.

## The probe of Appendix B, repeated by the real client (`tocapu probe src/json.rs`, one run, clean checkout)

| | Appendix B (Python stand-in) | tocapu |
|---|---|---|
| `initialize` answered after | 0.24 s | 0.053 s |
| Position encoding chosen | utf-8 | utf-8 |
| `documentSymbol` after `didOpen`, before the project is loaded | 0.03 s | 0.038 s, 17 top-level symbols |
| `quiescent: true` after a cold start | 21.8 s | 21.756 s |
| Server → client requests | `window/workDoneProgress/create`, `client/registerCapability` (only with watcher=client) | `window/workDoneProgress/create`, `workspace/diagnostic/refresh` |
| `shutdown` + `exit` | exit code 0 | exit code 0 |

It agrees. `workspace/diagnostic/refresh` is new in the list (the stand-in did not declare pull
diagnostics); it is answered `null` as §4.0 says.

## From an agent

- Codex 0.177.4, in the quipu checkout: the model called `symbols` on `src/time.rs` with depth 1 and
  printed the outline (14 top-level symbols, two functions named `system_offset`).
- Claude Code 2.1.346 (after the owner logged its command-line client in again, the same day): the model
  called `symbols` on `src/time.rs` with depth 1, printed the same outline, and listed the seven tools as
  `mcp__tocapu__<name>`. The condition of the step holds. This also closes the open point of step 1 (the
  model's side under Claude Code).

## Not verified

- That the outline equals Serena's symbol for symbol (not compared).
- Line ranges are the server's `range`; the symbol text of §3.2 (whole lines, attached comments) is step 4.
- A server crash and restart, the 45 s "still starting" answer, a file changed between two calls
  (`didChange`): written, not exercised against a real server.
- `rustup which` with a `rust-toolchain.toml` naming a toolchain that is not installed.
- The server's process tree is not in a Job Object yet (step 6).
- macOS.
