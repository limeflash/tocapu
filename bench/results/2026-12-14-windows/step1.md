# Step 1: the front and a stub daemon, Windows 11, 2026-12-14

`tocapu mcp` (MCP front, seven tools declared, every call answers "not implemented") and a stub
`tocapu daemon` (holds `daemon.lock`, writes a heartbeat every 2 s, started by the front as §1.6 says).
Build: release, 400,384 bytes, std only. Raw run: `start-quipu-tocapu.md`.

## M1, M5 and memory (harness, 5 runs)

| # | What | Serena 2.1.0 | tocapu |
|---|---|---|---|
| M1 | start to the `initialize` answer | 3.29 s | **0.009 s** median, 0.011 worst |
| M5 | `tools/list` | 21 tools, 25,186 characters | **7 tools, 4,103 characters** (the whole result object 4,113; a test fails above 4,500) |
| | the front, 30 s after start | 105 MB (Serena's own processes) | 0.8 to 0.9 MB private, 4.4 MB working set |
| | the stub daemon | | 0.8 MB private, 4.3 MB working set |
| | daemon start through WMI: front start to lock held | | 377 to 448 ms (5 starts); 68 MB of `powershell.exe` exist for that moment and are gone after it |

The daemon's parent is `WmiPrvSE.exe`. It stayed alive through five `taskkill /PID <front> /T /F` by the
harness. No process was left behind by the front.

## Under the agents

One prompt each ("call `symbols` on a.rs, then list the tocapu tools"), in a scratch project directory,
the server given per run (Claude Code `--mcp-config --strict-mcp-config`, Codex `-c mcp_servers.tocapu…`,
Vibe a project `.vibe/config.toml` with `--trust`); no global configuration of any agent was changed.

| | Claude Code 2.1.346 | Codex 0.177.4 | Mistral Vibe 3.2.1 | OpenCode |
|---|---|---|---|---|
| Lists the seven tools | the client asked `tools/list` and got them; **the model's turn did not run** (the CLI answered "OAuth session expired") | yes, the model named all seven | yes, as `mcp_tocapu.<name>` | not installed here: not run |
| Tool call reaches the front | not run | yes; shown to the model as the error text | yes | |
| Working directory of the server | the project directory | the project directory | the project directory | |
| Environment | inherited in full (87 `PATH` entries); `CLAUDE_PROJECT_DIR` set to the project | **filtered to 20 variables**: no `HOME`, `USERPROFILE` present | **filtered to 14**: no `HOME`, `USERPROFILE` present | |
| `std::env::home_dir()` | `C:\Users\…` | the same | the same | |
| Asks first | `server/discover`, then `initialize` 2025-11-25 | `server/discover`, then `initialize` 2025-06-18 | `initialize` 2025-11-25 only | |
| How the front ends | stdin closed | no end of input seen (killed) | stdin closed | |
| Stub daemon alive after the session ended | **yes** | **yes** | **yes** | |

Findings that change the design:
1. **Vibe starts the server once to list the tools and again for the tool call**: two front processes in
   one session, each living a few seconds. A "session" identified by the front process (§1.3) is then one
   call long, so the seen-check of §3.3 would refuse every `replace_symbol` under Vibe. The session id has
   to come from something that outlives the front (the project root and the agent, or no per-session state).
   Seen in one run with one call; whether a longer session reuses a process was not tested.
2. Codex also sends `server/discover` first (the design said only Claude Code and OpenCode do); the -32601
   answer made it fall back, as designed.
3. A front that lives under a second (Vibe's first start) may exit before its start-the-daemon thread is
   done: in that run the daemon was started by the second front. Harmless, but the first call after it
   pays the 0.4 s.

## Not verified

- macOS: nothing was run (the `setsid` path is written and untested).
- OpenCode: not installed on this machine.
- Claude Code: the model's side (listing and calling tools) because of the expired login; and it was
  started from inside another Claude Code session, so its environment is that session's, not a terminal's.
- Whether a console window flashes when the daemon is started through WMI: nobody was watching a screen.
- Agents started from their desktop apps rather than the command line; sessions ended by closing a window.
- The fallback (intermediate process) under a real agent; it ran only inside Codex's sandbox, where WMI is refused.
