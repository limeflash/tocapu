# Step 7: install, update, doctor

Windows 11, 2026-12-15. Raw runs of the update test: `m6-quipu-run1.md` to `run3.md`.

## What was built

- `tocapu install [--agent claude|codex|opencode|vibe]`, `tocapu uninstall` (`src/agents.rs`): adds or removes
  the `tocapu` server entry in `~/.claude.json`, `~/.codex/config.toml`, `~/.config/opencode/opencode.json`,
  `~/.vibe/config.toml`, for the agents whose directory exists. The absolute path of the binary is written. Other
  entries (Serena's too) are not touched; a copy of each file goes to `~/.tocapu/backups` first; files are
  written whole through a temporary file. A JSON file with comments is refused, not rewritten.
- `tocapu doctor [--write]`: the binary and build, the home, the daemon, the four language servers with their
  versions or the install command, each agent's entry.
- `install.ps1`, `install.sh` (the second never run), `scripts/package.ps1` (archive and `SHA256SUMS`).
  The project has no repository, so the scripts take the place of the archives from `TOCAPU_RELEASE_URL`
  (a URL or a folder). `tocapu stop --retire` is accepted; a stop already lets calls in flight finish.
- `bench/m6.py`: the update test.
- 73 unit tests in the binary (5 new: install twice gives the same bytes, uninstall restores TOML bytes and
  JSON values, `--agent` touches one file, an absent agent gets no file, `doctor --write` keeps other lines).

## Measured

**Install and uninstall on a copy of a home** (four agents' files, each with a `serena` server): four entries
added; a second `install` changes nothing but says `updated`; after `uninstall` all four files are
byte-identical to the originals (`diff -r`).

**`doctor`** on this machine: rust-analyzer 1.100.0, gopls v0.23.0, basedpyright 1.40.2 found with versions;
TypeScript reported missing with its install command when the config has no `typescript_server` line.

**M6: update while sessions run** (three runs; build 0.0.0 installed by `install.ps1`, three sessions on Quipu,
`references` to `/parse` in flight, then `install.ps1` with build 0.0.1):

| | run 1 | run 2 | run 3 |
|---|---|---|---|
| The update, start to end | 2.04 s | 2.04 s | 2.03 s |
| The call in flight | answered, 77 references, 9.95 s | answered, 9.85 s | answered, 9.77 s |
| Each of the three sessions afterwards: `symbols` and `references` | all 6 calls answered | all 6 | all 6 |
| First call after the update (starts the new daemon) | 0.72 s | 0.63 s | 0.63 s |
| First cross-file call after it (the new daemon's rust-analyzer loads) | 9.48 s | 9.42 s | 8.81 s |
| The daemon afterwards | build 0.0.1 | 0.0.1 | 0.0.1 |
| No file at the path of `tocapu.exe` | 1.6 ms | 1.9 ms | 1.5 ms |
| Old copies while the sessions are open / after they close and one more run | 1 / 0 | 1 / 0 | 1 / 0 |

First install into an empty folder: 1.0 s.

## In the owner's agents (with his word, 2026-12-15)

`install.ps1` put the build in `%USERPROFILE%\.local\bin\tocapu.exe`; `tocapu install` added the entry to
`~/.claude.json`, `~/.codex/config.toml`, `~/.config/opencode/opencode.json`, `~/.vibe/config.toml`. Against
the backups each file differs by the `tocapu` entry only (2 to 5 lines); Serena's entries are as they were.
`~/.tocapu/config` got the `typescript_server` line of the test home.

| | Claude Code 2.1.346 | Codex 0.177.4 | Vibe 3.2.1 | OpenCode |
|---|---|---|---|---|
| The agent sees the server | `claude mcp list`: tocapu connected | yes | yes | not installed |
| A tool call from the agent's model (`symbols` on Quipu) | not run: "OAuth session expired" | answered | answered | |

After the three runs `tocapu status` showed one daemon, started through WMI, with one rust-analyzer and no session.

## Found on the way

- A front that runs from the renamed old file started the old build's daemon again, which the next new front
  then retired: the servers would have been loaded twice. The front now starts the program beside it that has
  the current name.
- §7.3 said there is no moment without a program at the path. On Windows there is one, between the two renames:
  1.5 to 1.9 ms per update. A session an agent starts in that moment would fail to start. Not closed: Windows
  has no rename that replaces a running program.
- `stop` returned before the retired daemon had left, so the script could not delete the old file it had just
  renamed; `stop` now waits for the daemon's lock, and the script tries the deletion for up to a second.
- The script's `tocapu stop --retire` speaks to the default home; someone who uses another home must set
  `TOCAPU_HOME` when updating.
- After an update the sessions' seen-sets are gone with the old daemon: the first `replace_symbol` of a symbol
  read before the update is refused once and shows the text.

## Not verified

- Claude Code: the model's turn (expired login of the command-line client); OpenCode: its file has the entry, the program is not installed.
- Downloading with `curl` from a URL, and a wrong checksum: the scripts were run from a local folder only.
- `install.sh`, macOS, the ad hoc signature: never run.
- An update while a **write** call is in flight.
- `.jsonc` for OpenCode; `doctor` with a daemon running.

Codex (gpt-6.1-terra, medium) wrote `src/agents.rs` and stopped on its usage limit before reporting; the rest
(JSON layout that uninstalls to the same bytes, server versions, the scripts, the update test and the three
fixes above) was done by hand.
