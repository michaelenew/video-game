# rig: blind playtesters

Spec: `docs/world/decisions/0001_blind_testers.md` (on the rig branches). Plan 4d.
A blind tester is a fresh `blind-playtester-N` subagent (N = 1, 2 or 3) whose only tool is
`mcp__playN__command`: one line in to the `play` text game, the reply (and any
`eye` picture, as an image) out.

**One slot name per tester is the rule.** A session runs one instance of each MCP server,
so two testers on one server share one game (one's `start` resets the other's) and one log.
There are therefore three independent slots, each with its own server, game, log and
pictures. There is no slot-less `play` server and no `blind-playtester` agent any more.

**Sight mode** (`PLAY_SIGHT` in `.mcp.json` becomes `play --sight <mode>`): all three slots are set to
`both`. The other modes (`scene`, `picture`, `round`, and `text`, the game's default) are chosen by editing
`.mcp.json`; `walk-report.py` prints each run's sight mode.

| File | What |
| --- | --- |
| `.mcp.json` | servers `play1`, `play2`, `play3` (same script, `PLAY_SLOT=N`, `--shots /tmp/blind-shots/slotN`, `PLAY_SIGHT`) |
| `rig/blind-playtester.body.md` | the ONE source of the tester's brief and report form |
| `rig/make-testers.py` | writes `.claude/agents/blind-playtester-{1,2,3}.md` from it, with the stop hooks (`--check` = in sync?) |
| `.claude/agents/blind-playtester-N.md` | generated, do not edit: `tools: mcp__playN__command`, `omitClaudeMd: true`, hooks |
| `rig/walks.py` | the lead's command: `ready`, `status`, `collect`, `finish` |
| `rig/walk-stop.py` | the testers' stop hook: holds a tester to the minimum, then audits and writes its report |
| `rig/play-mcp.py` | the MCP stdio server (Python stdlib only); spawns `play` lazily on the first call from a pinned copy of the binary (`slotN-play.bin`, picked up again only at `start` or `restart`) (with `--sight $PLAY_SIGHT` when set), logs every call; each run log opens with a `SIGHT` record naming the mode |
| `rig/report-form.md` | the report form (also in the body; keep both the same) |
| `rig/audit-transcript.py` | proves from the transcript what the tester did and was given |
| `rig/walk-report.py` | one walk's evidence (sight mode, time played, where it went, wants, lures, stalls, deaths) from the slot's log and the report; game time counts from that run's `start` reply, the marker is matched on the stripped line (default regex `cue[: ]`) |
| `rig/walk-status.py` | did the run meet the 10:00 minimum (36000 frames from its `start`, or the walk ended: death and kill end it only off the Underfall maps)? if not, the exact message to resume the tester with |
| `rig/test_*.py` | `python3 -m unittest discover -s rig -p 'test_*.py'` |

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

## A round of walks: up to three at once

1. `python3 rig/walks.py ready <scenario> [class [class class]]` (class `champion` unless given; names from
   the game's `list`). It refuses if a slot is busy or the `play` binary is missing or older than its sources,
   pins the scenario on all three slots and prints three Agent calls.
2. Send the three calls in **one** message (`subagent_type="blind-playtester-N"`, prompt
   `start <scenario> <class>`). Nothing else: no hints, and nothing to do while they play.
3. `python3 rig/walks.py status`, one line a slot: `playing m:ss`, or `finished MET|NOT MET, audit PASS|FAIL`
   and the report's path.
4. `python3 rig/walks.py collect <round dir>` copies the reports and the testers' own words there and unpins.

**How the minimum is enforced.** Each tester's agent file carries hooks, scoped to that agent, running
`rig/walk-stop.py N` when it stops and when it hands its report back (`SubagentHandback`, which is how a
subagent reports in auto mode and ends its run). While the run is short of 10:00 from its `start` (and has not
died or ended; death and ending do not count on the Underfall maps) the hook blocks with `walk-status.py`'s
message and no other words, at most 5 times per run log and agent (10 per tester in all). Then it runs the
audit and `walk-report.py` (lure marker `^lure (reached|seen): `) and writes
`/tmp/blind-logs/slotN-<run>-report.md` (audit, resumes, MET or NOT MET, any rig error on top) and
`slotN-<run>-tester.txt`. Any error in the hook lets the tester stop and is named in the report. **Do not put
this hook in `.claude/settings.json`**: there it would act on every session in the repository.

**Busy slot.** A walk is in progress when the slot's newest run log was written to in the last 10 minutes,
does not end with `SERVER END` and no report has been written since; or `ready` reserved the slot in the last
10 minutes and no tester has started. **Never two testers on one slot at once** (they would share the game and
the log). `ready --force` takes a slot you know to be dead. Slot state is in `/tmp/blind-logs/slotN-state.json`.

**If no hook fired** (no report appears after a tester returns): agent files are read when a session starts,
and project agents' hooks run only in a trusted folder. Run
`python3 rig/walks.py finish N ~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl`: it writes
the same report. If it says NOT MET it prints the message; SendMessage that, and nothing else, to the same
tester, and run `finish` again (up to 5 times).

**By hand**, the parts are `rig/walk-status.py <run log>`, `rig/audit-transcript.py <transcript>` and
`rig/walk-report.py <run log> --report <file> --marker '^lure (reached|seen): '`.

**Lures are not in what the tester reads**: the game writes `lure reached/seen` lines to a side file
(`--lure-log`), `play-mcp.py` puts them in the run log only, and strips any such line from a reply. Frames in
a report are those of the reply that carried the line. A lure that prints no cue shows as "none": that is a
build fact, not a tester fact.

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
  and `--shots` dirs. Leads in separate sessions on one machine share `/tmp/blind-logs`. More than three needs another server in `.mcp.json` and another
  `SLOTS` in `make-testers.py` / `audit-transcript.py`.

## Choosing a tester's model (per walk)

A runner picks the model per walk with the Agent tool's `model` override -- e.g.
`Agent(subagent_type="blind-playtester-2", model="haiku", prompt="start underfall champion")` --
which takes precedence over the agent file's `model: sonnet`; no agent file is edited.
Record it in the walk's evidence: `python3 rig/walk-report.py <run log> --transcript <agent-<id>.jsonl>`
(reads the model the transcript recorded) or `--model <name>`; the report prints **Tester model**.
`rig/audit-transcript.py` prints it too (`model=`). Report half-and-half trials per model.
