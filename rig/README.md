# rig: blind playtesters

Spec: `docs/world/decisions/0001_blind_testers.md` (on the rig branches). Plan 4d.
A blind tester is a fresh `blind-playtester` subagent whose only tool is
`mcp__play__command`: one line in to the `play` text game, the reply (and any
`eye` picture, as an image) out.

| File | What |
| --- | --- |
| `.claude/agents/blind-playtester.md` | the agent: tools, `omitClaudeMd`, the fixed brief and report form |
| `rig/play-mcp.py` | the MCP stdio server (Python stdlib only); spawns `play` lazily on the first call, logs every call |
| `rig/report-form.md` | the report form (also inlined in the agent; keep both the same) |
| `rig/audit-transcript.py` | proves from the transcript what the tester did and was given |

## How the server is wired

The `play` MCP server is declared at **project scope** in `/.mcp.json`
(`python3 ${CLAUDE_PROJECT_DIR:-.}/rig/play-mcp.py`), not inline in the agent file:
an inline server does not exist yet when the agent's `tools:` list is validated, so
`tools: mcp__play__command` resolved to nothing and the spawn was refused.
Consequences:

- **A session started before `.mcp.json` existed on its branch must be restarted**:
  merge the branch (the file), then start a new session. Cloud sessions load project
  servers at start without a prompt.
- The main session also gets `mcp__play__command` now. That is fine; the lead may use
  it, but a lead's walk is not blind. The blind guarantee is the *subagent's* tool list
  (`tools: mcp__play__command`, `omitClaudeMd: true`), checked by the audit.
- Session start never waits for a build. The server answers `initialize` at once and
  launches the game on the first tool call, one game process per server process (a
  fresh subagent run is a fresh game; `start <scenario>` also resets the world).
  The cloud session-start hook starts `cargo build --release -p play` in the
  background (log `target/play-build.log`). If `target/release/play` is still missing
  at a tool call, the server starts that build if none runs and waits up to ~40 s; if
  not ready it replies (not an error) `[rig: the game is still being built -- send the
  same command again in a minute]`, and the tester sends it again. Set `PLAY_BIN` to
  use another binary.
- Logs: `/tmp/blind-logs/play-<time>-<pid>.log` (one file per server process).
  Extra play flags (`--shots <dir>`) go in `.mcp.json` `args` after the script path;
  pictures the game names by a `.png` path are sent to the tester as images.

## The one command: a blind walk

Agent tool, `subagent_type: blind-playtester`, one-line prompt:

    start underfall champion

(`start <scenario> [class]`; names from `list`). Then audit it:

    python3 rig/audit-transcript.py ~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl

and read the log in `/tmp/blind-logs/`. Details below.

## Verifying a run (the coordinator, not the tester's word)

1. Find the transcript: `~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl`.
2. `python3 rig/audit-transcript.py <that file>`. Exit 0 = every `tool_use` was the
   play tool, the tester was started with only that tool, no CLAUDE.md /
   skill listing was recorded in its context, the agent type is `blind-playtester`,
   and the prompt is short and free of repository text. Exit 1 voids the run's testimony.
   It prints the prompt the tester was given and every tool name it used.
3. Read the play log (`PLAY_LOG`, default `/tmp/blind-logs/play-<time>-<pid>.log`): the
   rig's own timestamped record of each command and reply. Check the report's frame
   numbers against it; every claim must point at a frame the log shows.
4. Behaviour beside testimony (plan 4d): judge what the tester *did* in the log
   (did it look, back away, come back) against what it wrote.

## What is NOT guaranteed

- **The system prompt is not recorded** in transcripts (only a hash), so the audit
  cannot see text injected there. It checks tools used, the starting tool list
  (`prefix.json`), recorded context attachments (`instructions`, `skill_listing`)
  and the prompt.
- `tools:` and `omitClaudeMd` are documented filters, not stated guarantees; that is
  why the audit exists. If the audit ever fails, decision 0001's fallback applies
  (headless child with a key, or a separate cloud session with no repository).
- The harness may add `SubagentHandback` to every subagent in cloud sessions; the
  audit tolerates it with a warning (it reads nothing).
- The tester is a model: it may know things from training and may not write the report
  faithfully. Frame numbers checked against the log are the defence, not trust.
- A tester can still wander outside the game only through the game's own commands;
  `play` must not expose a file or shell command (check `help` once).
- Concurrent testers: give each a distinct `PLAY_LOG` directory file (a directory
  gets one file per process), and a distinct `--shots` dir.

## Not yet tested end to end

The server is tested by piping JSON-RPC; the subagent spawn needs a fresh session. First run must check that the tester's tool list is exactly the play
tool, `help` works through the MCP server, an `eye` picture arrives as an image, no
CLAUDE.md is in its context, and the audit passes.
