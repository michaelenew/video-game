# rig: blind playtesters

Spec: `docs/world/decisions/0001_blind_testers.md` (on the rig branches). Plan 4d.
A blind tester is a fresh `blind-playtester` subagent whose only tool is
`mcp__play__command`: one line in to the `play` text game, the reply (and any
`eye` picture, as an image) out.

| File | What |
| --- | --- |
| `.claude/agents/blind-playtester.md` | the agent: tools, `omitClaudeMd`, inline `play` MCP server, the fixed brief and report form |
| `rig/play-mcp.py` | the MCP stdio server (Python stdlib only); spawns `play`, logs every call |
| `rig/report-form.md` | the report form (also inlined in the agent; keep both the same) |
| `rig/audit-transcript.py` | proves from the transcript what the tester did and was given |

## Before the first run

- Build the game's tool: `cargo build --release -p play` gives
  `/home/user/video-game/target/release/play` (the path the agent file uses; edit
  `PLAY_BIN` in the agent's `env` if yours lives elsewhere). Extra play flags
  (`--shots <dir>`, `--start ...`) go in the server's `args` after the script
  path, e.g. `args: ["/home/user/video-game/rig/play-mcp.py", "--shots", "/tmp/blind-shots"]`.
  Pictures the game names by a `.png` path in a reply are found there (or by absolute path) and sent to the tester as images.
- The agent file uses absolute paths in `/home/user/video-game`; use it from that checkout.
- Inline servers in `.claude/agents/` load only after the folder is trusted.

## Starting a tester

Agent tool, `subagent_type: blind-playtester`, prompt = **only the scenario**, e.g.

    Start the scenario `gnawers` as the champion.

**Nothing else in the prompt.** The prompt is the one channel the lead controls
into the tester's head; any hint, name, goal, "look out for ..." or description
of the level spoils the first sight, which is the only thing a blind tester is
worth. Not even "this is a fight with ..." (the scenario name is already too much
when the tester can learn it from `help`/`list`; name it only if it must be chosen).
The audit fails a prompt over 600 characters or mentioning repository text.
Start a fresh agent every time; never resume one (no memory of earlier runs).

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

The rig was built without being able to spawn the subagent. See the lead's checklist
in the hand-off: first run must check that the tester's tool list is exactly the play
tool, `help` works through the MCP server, an `eye` picture arrives as an image, no
CLAUDE.md is in its context, and the audit passes.
