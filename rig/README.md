# rig: blind playtesters

When the host cannot enforce one tool, use [observed walks](../docs/context/operations/observed.md) for diagnostic evidence only. Keep them separate from blind rounds.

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
| `rig/make-testers.py` | writes `.claude/agents/blind-playtester-{1,2,3}.md` from it, (`--check` = in sync?) |
| `.claude/agents/blind-playtester-N.md` | generated, do not edit: `tools: mcp__playN__command`, `omitClaudeMd: true` |
| `rig/walks.py` | the lead's command: `ready`, `status`, `collect`, `finish` |
| `rig/play-mcp.py` | the MCP stdio server (Python stdlib only); spawns `play` lazily on the first call from a pinned copy of the binary (`slotN-play.bin`, picked up again only at `start` or `restart`) (with `--sight $PLAY_SIGHT` when set), logs every call; each run log opens with a `SIGHT` record naming the mode |
| `rig/report-form.md` | the report form (also in the body; keep both the same) |
| `rig/audit-transcript.py` | proves from the transcript what the tester did and was given |
| `rig/walk-report.py` | one walk's evidence (sight mode, time played, where it went, wants, lures, stalls, deaths, and what was passed on long walks: lines told and the longest stretch with nothing) from the slot's log and the report; game time counts from that run's `start` reply, the marker is matched on the stripped line (default regex `cue[: ]`) |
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
  The cloud session-start hook starts `scripts/warm.sh` in the background, which
  builds `play` first (log `target/play-build.log`). If `target/release/play` is still missing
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
scenario and the classes. A pin that names the class too (`underfall novice`, what `walks.py ready` writes) is kept word for
word; a pin that is only a scenario takes any one class. Set it before each tester's first `start`.

**Placed starts for water**: `underfall_lake <class>` floats the tester in the lake with the Brackenmaw 11 m
off and after them, `underfall_range <class>` the same from 26 m off; `underfall_shore <class>` it comes at them on dry land from 26 m; `underfall_plain <class>` stands them by the homes of three bred land creatures; `underfall_deep <class>` floats them further out with three bred swimmers 20 m off;
`underfall_stones novice` stands them on a stone by the fall, over the plunge pool; `underfall_root novice` stands them at the low end of the giant trunk's long root; `underfall_climb <class>` stands
them on the dry land at the fall's foot, facing the way somebody arrives; `harrowgate_hunt <class>` is `harrowgate` with the fighter 2 m from the roadside hunter, facing west over the rise (quarry and hunt untouched); `recruit_hunt` is the same place as a Recruit with the wreck's spear (the take and the summit leave are played before the first reply, so it begins at frame 1204), `recruit_hunt_half`, `recruit_hunt_quarter` and `recruit_hunt_tenth` that one at half, a quarter and a tenth health, `recruit_hunt_bare` the same bare-handed, `recruit_camp` the Recruit on the road into camp, `recruit_hunter <class>` the Recruit with the plate on that camp hunter's mark. The game's
`help` does not name them. For two scenarios in one round, `ready` one and rewrite the other slot's pin file.

## A round of walks: up to three at once

1. `python3 rig/walks.py ready <scenario> [class [class class]]` (class `champion` unless given; names from
   the game's `list`). It refuses if a slot is busy or the `play` binary is missing or older than its sources,
   pins the scenario on all three slots and prints three Agent calls.
   **`--hands`** for a round meant to judge hops: the testers make every jump themselves (`hop`), `climb` is
   off and `go` only walks. The report then says so, and has a Hops section (count, misses with where,
   repeats from one place). A marker file beside the pin, `rig/slot-start/N.hands`, which `play-mcp.py`
   turns into the game's `--hands`.
2. Send the three calls in **one** message (`subagent_type="blind-playtester-N"`, prompt
   `start <scenario> <class>`). Nothing else: no hints, and nothing to do while they play.
3. When testers return, `python3 rig/walks.py status`. It finds each slot's transcript itself (the newest
   `blind-playtester-N` under `~/.claude/projects` begun after `ready`), and for each tester that has returned
   runs the audit and `walk-report.py` (lure marker `^lure (reached|seen): `) and writes
   `/tmp/blind-logs/slotN-<run>-report.md` and `slotN-<run>-tester.txt`. One line a slot: `playing m:ss`, or
   `finished MET|NOT MET, audit PASS|FAIL` and the report.
4. A `NOT MET` walk (under 10:00 from its `start`, not died or ended; death and ending do not count on the
   Underfall maps) also prints the agent id and a message. SendMessage exactly that, nothing else, to that
   agent, and run `status` again when it returns (at most 5 times).
5. `python3 rig/walks.py collect <round dir>` does the same, then copies the reports and the testers' own words
   there and unpins (a slot still to be resumed stays pinned).

Agent-file hooks were tried and did not fire in cloud sessions (2026-12-22); do not try them again.

**Busy slot.** A walk is in progress when its tester has not returned, or (no tester of this round) the
slot's newest run log holding a `CALL` was written to in the last 10 minutes, without `SERVER END` or a
returned tester to account for it; or `ready` reserved the slot in the last 10 minutes. A log with no `CALL`
(a server's startup lines) is not a walk. **Never two testers on one slot at once** (they would share the game
and the log). `ready --force` takes a slot you know to be dead.

**Your own words can reach a tester.** Claude Code copies the starting session's last message into an agent it
spawns. In a lead driven by other sessions that is an empty sentence; if a person has just written to you, it can be
their words, and the audit then fails the walk. Start testers from a turn no person's message opened.

**By hand**: `python3 rig/walks.py finish N <agent-<id>.jsonl>` audits and reports one walk; its parts are
`rig/walk-status.py <run log>`, `rig/audit-transcript.py <transcript>` and `rig/walk-report.py <run log>`.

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

## What a tester is shown (audited 2026-12-23)

The picture (`crates/eye`) now draws, besides the land, the bodies and the boxes: every shot, effect and
swing; the amber and red marks on the floor under a blow (the first quarry's charge lane is violet, red when live, as the game paints it); a species' own signs, hazards and marks; raised
stones, planted shields and plants; the ground in the game's colours (rock through turf, a trodden way, a den's earth); a Blood mage's ground; the Reaver's shadow; the wreck's pieces under their
beams. The words say the six largest. A veiled creature is neither drawn nor listed. `obs` has a `meters:` line,
the class's own bars as the game's screen shows them. A piece of the wreck is told only in sight or in reach.

**Still not shown:** the pines on the cave's roof (the game places them itself); the dark of a cave; water you can see
into; dens; the roar of the great fall; the
valley's waystones and updrafts; capture points. (Fighters stand in the game's own pose since 2026-12-23, the
player's own body included, which every level look had left out. Trees have their crowns, bushes, reeds and fallen wood are drawn from the
game's own table, the roof is turf with a pale broken rim round its hole, and an `edge:` line says where the ground
ends with a hurtful drop past it. Grass stands near the camera, tuft for tuft the game's. On a body: the curse's motes
and the Reaver's pips, which is all the game shows there; the bar under a creature's health is `(topple bar N% full)`.)

**Still told, though no screen shows it:** a bred creature's exact health; `sign blood` and `sign drag` (the game
does not draw the trail yet, so it is Look's to draw or the rig's to drop); who struck you from off the screen;
that the Brackenmaw has limped home, when nobody saw it; the `wall:` line's measures; a windup's exact frames.

**`--way none` (2027-01-02):** `python3 rig/walks.py ready --screen --way none recruit_camp recruit` runs the slot's game with `--way none` (the game's switch: no lit stakes, banner or way-back marks; the tester's picture draws none, `eye::set_way_marks`; the opening look still faces the road); the run log carries a `WAY none` record. `tell camp --tape FILE` says when a tape left the camp for the hunt and what it stopped at.

**`recruit_arrival`** is the new beginning: the Recruit with the spear on the east rise as a first crossing leaves him (`start::recruit_arrival_start()`), opening looking west and down over the camp as the game's first view does (`guidance::opening_yaw`, `RISE_PITCH`: 0.22 rad down); `recruit_camp` is now the bend where a reload lands. Figures in the camp are told as figures beyond 40 m, and with what they hold within it.
