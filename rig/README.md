# rig: blind playtesters

Spec: `docs/world/decisions/0001_blind_testers.md` (on the rig branches). Plan 4d.
A blind tester is a fresh `blind-playtester-N` subagent (N = 1, 2 or 3) whose only tool is
`mcp__playN__command`: one line in to the `play` text game, the reply (and any
`eye` picture, as an image) out.

**One slot name per tester is the rule.** A session runs one instance of each MCP server,
so two testers on one server share one game (one's `start` resets the other's) and one log.
There are therefore three independent slots, each with its own server, game, log and
pictures. There is no slot-less `play` server and no `blind-playtester` agent any more.

**One sight mode per slot** (`PLAY_SIGHT` in `.mcp.json` becomes `play --sight <mode>`): slot 1 `scene`
(`obs` and the reply to `start` also say in neutral words what fills the view: largest shapes, direction,
height, distance, tone, motion), slot 2 `picture` (the frame, as a picture, comes with every reply that
ends time), slot 3 `round` (the reply to `start` and `obs` describe the whole surroundings, not just the
view). `text` is the game's default, today's words-only behaviour. To compare modes a lead gives each slot
a tester on the same scenario and class; `walk-report.py` prints each run's sight mode.

| File | What |
| --- | --- |
| `.mcp.json` | servers `play1`, `play2`, `play3` (same script, `PLAY_SLOT=N`, `--shots /tmp/blind-shots/slotN`, and `PLAY_SIGHT`: `scene`, `picture`, `round`) |
| `rig/blind-playtester.body.md` | the ONE source of the tester's brief and report form |
| `rig/make-testers.py` | writes `.claude/agents/blind-playtester-{1,2,3}.md` from it (`--check` = in sync?) |
| `.claude/agents/blind-playtester-N.md` | generated, do not edit: `tools: mcp__playN__command`, `omitClaudeMd: true` |
| `rig/play-mcp.py` | the MCP stdio server (Python stdlib only); spawns `play` lazily on the first call from a pinned copy of the binary (`slotN-play.bin`, picked up again only at `start` or `restart`) (with `--sight $PLAY_SIGHT` when set), logs every call; each run log opens with a `SIGHT` record naming the mode |
| `rig/report-form.md` | the report form (also in the body; keep both the same) |
| `rig/audit-transcript.py` | proves from the transcript what the tester did and was given |
| `rig/walk-report.py` | one walk's evidence (sight mode, time played, where it went, wants, lures, stalls, deaths) from the slot's log and the report; game time counts from that run's `start` reply, the marker is matched on the stripped line (default regex `cue[: ]`) |
| `rig/walk-status.py` | did the run meet the 10:00 minimum (36000 frames from its `start`, or the walk ended: death and kill end it only off the Underfall maps)? if not, the exact message to resume the tester with |
| `rig/test_audit.py`, `rig/test_walk_report.py` | `python3 -m unittest discover -s rig -p 'test_*.py'` |

## How the servers are wired

The servers are declared at **project scope** in `/.mcp.json`
(`python3 ${CLAUDE_PROJECT_DIR:-.}/rig/play-mcp.py`), not inline in the agent files:
an inline server does not exist yet when the agent's `tools:` list is validated, so
the `tools:` entry resolved to nothing and the spawn was refused.
Consequences:

- **A session started before this change must be restarted** (the old `play` server
  and `blind-playtester` agent are gone; the new servers and agents exist only in
  sessions started after it lands). Cloud sessions load project servers at start
  without a prompt.
- The main session also gets `mcp__playN__command`. That is fine; the lead may use
  one, but a lead's walk is not blind, and it occupies that slot. The blind guarantee is
  the *subagent's* tool list, checked by the audit.
- Session start never waits for a build. Each server answers `initialize` at once and
  launches the game on the first tool call, one game process per server process
  (`start <scenario>` also resets that slot's world, and only that slot's).
  The cloud session-start hook starts `cargo build --release -p play` in the
  background (log `target/play-build.log`). If `target/release/play` is still missing
  at a tool call, the server starts that build if none runs and waits up to ~40 s; if
  not ready it replies (not an error) `[rig: the game is still being built -- send the
  same command again in a minute]`, and the tester sends it again. Set `PLAY_BIN` to
  use another binary.
- **A walk runs a pinned copy of the binary.** When the game is launched (the first call, a `restart`,
  or a `start` that finds a newer build), `play-mcp` copies the binary atomically to `slotN-play.bin` beside
  the run logs (`/tmp/blind-logs/slotN-play.bin`) and runs that copy. A rebuild on disk does **not** touch a
  walk in progress: no relaunch, no lost state, whatever the cargo build does. A newer build is picked up
  only at the next `start` (a new walk: the game is relaunched from a fresh copy and the reply starts
  `[rig: a newer build of the game was picked up -- this walk runs it]`, logged as `RELAUNCH`) or at the line
  `restart` (exactly), which relaunches and replies with the greeting. A `start` that the pin refuses does not
  relaunch anything. A cargo build still running at those points is waited for (same ~40 s, same "still being
  built" reply), never copied half-written. A missing binary is still built on launch as before. Test:
  `rig/test_play_mcp.py` (`RebuildTest`).
- **The server reloads itself.** Claude Code starts these servers once per session, so a branch updated mid-session would keep the old `play-mcp.py`. Before each `tools/call` the server compares its own file's (mtime_ns, size) with its start; if changed it logs `RELOAD`, stops the game and re-execs (`PLAY_MCP_REEXEC=1`, the pending request passed in `PLAY_MCP_PENDING`) on the same pipes, no new `initialize`. The reply starts `[rig: the play tool was updated -- a fresh game was started; send start again]`.
- Logs: `/tmp/blind-logs/slotN-<time>-runK.log`, one file per run (a new file on every `start`, `restart` and relaunch; `help` before the first `start` stays in that run); the
  slot's pictures are in `/tmp/blind-shots/slotN/`. Pictures the game names by a `.png`
  path are sent to the tester as images. After editing `make-testers.py` or the body,
  run `python3 rig/make-testers.py` and commit the three agent files.

**Pinning a slot's scenario.** A tester who reads `list` may start a different scenario than the one it was given.
A runner pins the slot: write the scenario name to `rig/slot-start/<N>` (e.g. `echo underfall > rig/slot-start/1`;
`rm` it to unpin), or set `PLAY_START` in the server's `.mcp.json` env for a fixed pin. `play-mcp` reads the file
(then the variable) at every call, so a runner changes it between runs without restarting servers; the file wins.
While pinned, `start <other> ...` is refused (`error pinned`, the game never sees it) and `list` shows only the pinned
scenario and the classes. Any class is allowed. Set it before each tester's first `start`.

## The one command: up to three blind walks at once

Agent tool, `subagent_type: blind-playtester-N`, one-line prompt, one tester per slot:

    start underfall champion

(`start <scenario> <class>`; names from `list`). Run up to three at once, N = 1, 2, 3,
each its own scenario or class. **Never two testers on the same slot at once**, in parallel
or while an earlier one is still running: they would share the game and the log. Then, per
slot, audit its transcript:

    python3 rig/audit-transcript.py ~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl

and read that slot's log, `ls -t /tmp/blind-logs/slotN-*`. Details below.

## Running a walk, auditing it, reporting it (the whole round, no transcript reading)

1. **Run**: Agent tool, `blind-playtester-N`, prompt `start <scenario> <class>`, one tester per slot.
   The brief tells the tester the session is long (many minutes of game time, a hundred or more
   commands), that `woke:` lines are not endings, that it stops only when dead, finished or truly out
   of wants, and must try something new before stopping. Its last message is the report form, whose
   section 3b says where and why it stopped and what it still wanted.
   **The runner's loop (the minimum is enforced from outside).** Every reply ends with the plain line
   `[session time m:ss -- the session runs at least 10:00]` (frames since the run's `start`). When the tester
   returns, run `python3 rig/walk-status.py $(ls -t /tmp/blind-logs/slotN-*.log | head -1)`. Exit 0: met (10:00
   played, or it died, or the game ended): go on. Exit 1: not met; the script prints the neutral message
   ("The session is not over: you have played m:ss of at least 10:00. Keep playing; try something you have not
   tried yet."). Resume the SAME tester with it (SendMessage to its agent id), and repeat, up to 5 times; only
   then audit and report. Never add hints. **Lures are not in what the tester reads**: the game writes
   `lure reached/seen` lines to a side file (`--lure-log`), `play-mcp.py` puts them in the run log only, and
   strips any such line from a reply; there is no `lure` wake. `walk-report.py --marker '^lure (reached|seen): '`
   reads them from the log.
2. **Audit**: `python3 rig/audit-transcript.py <agent-id>.jsonl` (exit 1 voids the walk). The slot is
   read from the agent type `blind-playtester-N`, else from the one `mcp__playN__command` the agent
   started with; the only tool allowed is that slot's own.
3. **Report**: save the tester's final message to a file, then
   `python3 rig/walk-report.py $(ls -t /tmp/blind-logs/slotN-*.log | head -1) --report report.txt --marker 'REGEX' --title 'slot N: scenario'`
   and paste the markdown into the round's evidence. It prints game time (frames and seconds), the first
   looks and goings, positions over time, the farthest point and whether it turned back, each lure
   reached (reply lines matching `--marker`, default `cue[: ]`; set it to whatever the lures print),
   `woke: stuck` lines and stalls (default: within 4 m for 15 s), deaths / put-backs, the last reply, and
   the tester's own "I wish" lines and section 3b. Frames in it are the frame of the reply that carried
   the line. A lure that prints no cue in the reply will show as "none": that is a build fact, not a
   tester fact.

## Verifying a run (the coordinator, not the tester's word)

1. Find the transcript: `~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl`.
2. `python3 rig/audit-transcript.py <that file>`. Exit 0 = every `tool_use` was the
   play tool, the tester was started with only that tool, no CLAUDE.md /
   skill listing was recorded in its context, the agent type is `blind-playtester-N` and its tool is exactly `mcp__playN__command` for that same N (another slot's tool fails),
   and the prompt is short and free of repository text. Exit 1 voids the run's testimony.
   It prints the prompt the tester was given and every tool name it used.
3. Read the slot's play log (`/tmp/blind-logs/slotN-<time>-runK.log`): the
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
- Concurrent testers: only one per slot (see above); slots give distinct games, logs
  and `--shots` dirs. More than three needs another server in `.mcp.json` and another
  `SLOTS` in `make-testers.py` / `audit-transcript.py`.

## Not yet tested end to end

The server is tested by piping JSON-RPC; the subagent spawn needs a fresh session. First run must check that the tester's tool list is exactly the play
tool, `help` works through the MCP server, an `eye` picture arrives as an image, no
CLAUDE.md is in its context, and the audit passes.


## Choosing a tester's model (per walk)

A runner picks the model per walk with the Agent tool's `model` override -- e.g.
`Agent(subagent_type="blind-playtester-2", model="haiku", prompt="start underfall champion")` --
which takes precedence over the agent file's `model: sonnet`; no agent file is edited.
Record it in the walk's evidence: `python3 rig/walk-report.py <run log> --transcript <agent-<id>.jsonl>`
(reads the model the transcript recorded) or `--model <name>`; the report prints **Tester model**.
`rig/audit-transcript.py` prints it too (`model=`). Report half-and-half trials per model.
