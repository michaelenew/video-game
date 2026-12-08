# play: the game from a shell

One process holds a `World` and speaks short text lines. Time stands still until you
spend it (`step`, `raw`, `do`, `watch`). Protocol A, as chosen in
`docs/world/decisions/0002_play_protocol.md`.

## Build and start

```
scripts/play.sh                 # builds target/release/play if missing, then runs it
scripts/play.sh --shots ./shots # where `eye` and `watch` write PNGs (default ./shots)
```

Two ways to talk to it:

* **Conversation**: run it with no command; send a line, get a reply that ends with a
  line holding a single `.`. `quit` ends it.
* **One command per process**: `scripts/play.sh --log s.txt 'start gnawers champion'`,
  then `scripts/play.sh --log s.txt 'do auto 10s'`. The commands that changed the game
  are appended to `s.txt` and replayed silently first (the game is deterministic; no
  pictures are rewritten). `--start <scn> [class]` is `start` as a flag.

## A blind walk (a tester who has never seen the game)

The `play` tool is also three MCP servers (`rig/play-mcp.py`, declared in `.mcp.json` as `play1`..`play3`; see
`rig/README.md`), so `mcp__play1__command` .. `mcp__play3__command` exist in every session started with that file.
To have fresh first-time players walk scenarios, spawn up to three Agent tools at once, one per slot:
`subagent_type: blind-playtester-1` (`-2`, `-3`), each with a one-line prompt only, e.g. `start underfall champion`
(`start <scenario> <class>`; nothing else: no hints). **Never two testers on the same slot at once** (they would share
one game and one log). Afterwards audit each transcript:
`python3 rig/audit-transcript.py ~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl`,
and read each slot's log with `ls -t /tmp/blind-logs/slotN-*` (pictures in `/tmp/blind-shots/slotN/`). Sessions started
before this landed must be restarted: the servers and agents exist only in new sessions. If the binary is not built yet
(a fresh cloud session builds it in the background), the first call may reply `[rig: the game is still being built -- send the same command again in a minute]`: send the same command again.

## What a reply looks like

```
+154f                              how many frames ran
  ev +154 windup c2 dart-bite 27f d2   events, frame offset first (at most 6)
t=157 champion hp1000/1000 free ground @-1.5,-12.0 y0.0 look 86/0
c2 gnawer d2.0 L36 hp160 WINDUP dart-bite 27f     ONE observation, at the end of the line
wall: fr9 br5 b3 bl4
woke: windup t=157 ran=154f hp=1000/1000 foes=7 nearest=c2@2.0m ev="c2 dart-bite 27f d2"
```

* Chained steps (`a; b; c`) print their events only; the observation is printed once
  after the last one (or where you wrote `obs`). `obs` alone prints only the observation.
* After anything that ran time, the last line is `woke: <reason> <key=value ...>`.
  Reasons: `time` (the time you asked for ran out), `cap` (an intent's cap), `done`
  (an intent finished: `why=`), `hit` `windup` `new` `kill` `task` `dead` `won` (events),
  `stuck`. `foes`/`nearest` count only bodies on the screen right now (`aim::in_view`); with none in view they are left out.
* **You are told only what the screen shows or the speakers play.** A windup or a kill that
  happens off the screen is not named: at most `ev +N heard <sound> d<m> <bearing>`, from the
  sound table (`wake -windup` silences both). `wall:` lists only what is ahead (`f`, `fr`, `fl`,
  the screen's width), never the sides or behind.
* **A target must be seen.** `look at <id|near>`, `do approach|attack|circle-*|retreat` and
  their `near` resolve only against bodies on screen now or remembered (last seen place, up
  to 10 s); otherwise `error no_target`. A remembered target is aimed at where it was last
  seen, not where it is.
* **`start` looks along the fighter's facing**, level, as the game's own opening camera does
  (`Look::default` in `crates/game/src/main.rs`: yaw 0, the start pitch; it never turns to the
  creature). The creature may be off the screen; `look` and `obs` find it.
* One command runs at most 600 s (36,000 frames): `error usage: too long`. Words after an
  intent that mean nothing (`do auto zz`) are an error.
* Errors are one line: `error <code>: <message> -- <hint>`. Codes: usage, no_scenario,
  no_species, no_arena, no_target, no_class, no_hall, no_plan, no_intent, no_target, no_event, bad_key,
  unknown_command, over, io, cannot_judge.

## Commands

| Command | What it does |
| --- | --- |
| `list` | species (id, name, `*` = a hunter plan), arenas, classes |
| `start <scn> [class]` | `start gnawers champion`: a named fight in its own arena; `start hall champion`: a tutorial hall |
| `start hunt <species id 0-127 or name> <arena> [class]` | any species the sim knows, in any named arena (`list`) |
| `kit` | the class's buttons: frames, damage, reach |
| `obs` (`o`) | what is on screen, heard, and what the ground does round you |
| `eye [WxH]` | a quick-eye PNG (CPU picture, default 320x180) from the look the governor has SENT, into `--shots`; prints `eye: <absolute path>` |
| `task` | a hall's checklist |
| `step <n\|2s> [wake]` | idle that long |
| `raw <keys> <n\|2s> [wake]` | hold keys (`w+lmb`, `w+dodge`; `-` is none) |
| `do <intent> [target] [8s]` | reflex layer: `auto` (the creature's scripted hunter plan; species marked `*`), `approach` `attack` `circle-left` `circle-right` `retreat` `wait` `dodge [l\|r\|b\|f]` `next` `prev` (hall rooms). Target `c3`, `m0`, `d1` or `near` |
| `watch <N>s [every <k>s]` | stand idle N seconds; with `every`, a picture each k seconds (`f123 eye: path` in the log); one log line per change of a visible creature's move or state, with the frame; wake events stop it |
| `look <yaw> [pitch]` / `look +20` / `look at <id>` | set the WANTED look (degrees; yaw 0 = +x, 90 = +z; pitch < 0 is down) |
| `wake [+hit -windup new=on windup=10]` | which events stop `do`/`watch`/`step ... wake` (done, cap, won, dead always do) |
| `save <path>` / `score` | write the tape; the hunter's judge's report |
| `help` | the full text |

## Every input is a hand's

Everything that reaches the world, raw buttons and intents alike, passes through one
`hunt::hand::Governor` per seat, kept in the session. A one-frame `raw lmb 1` becomes
a two-frame press; presses are spaced and rate-capped (a press that would break a cap
waits, and is dropped after 10 frames); the look turns at most 30 degrees a frame. So a
`look +170` takes six frames to arrive: `obs` and `eye` show the look that has been
SENT, and `look` says when the screen has not caught up. The tape a session saves
passes `hunt::hand::audit_tape` clean (`tests/session.rs`).

## Costs

Measured in release on this machine (`cargo run --release -p play --example cost`):

| What | Cost |
| --- | --- |
| Frames stepped a second, whole session, ridgeback fight with the hunter (`do auto`: governor, tape, books, event detection, sound cues) | about 8,700 to 9,300 frames/s (about 0.11 ms a frame; real time is 60/s) |
| `obs` | 0.007 ms (ridgeback), 0.016 ms (gnawer pack) |
| `eye` 320x180 in an arena (draw 2.7 ms; the command with the PNG written 2.7 to 3.8 ms) | about 3 ms |
| `eye` 320x180 in the valley (draw alone) | 4.8 ms at the hearth, 2.8 ms at the commons |
| A start | one `World` build; not measured per call |

The per-frame stepping path allocates nothing: the example runs a counting global
allocator and counts allocations around `World::advance_with`, `Governor::step` and the
hunter's `watch`/`act` over 2,000 frames of a ridgeback fight: all three count zero. (The
session layer around them builds event strings and a `World` clone for event detection
every frame; that is the play tool's cost, not the simulation's, and is within the
figure above.)

Reading the numbers: an agent thinks in seconds; a ten-second `do auto` is about 600
frames, about 70 ms. Pictures are the dearest thing, and still milliseconds.

## What a tester can see on the Underfall (measured 2026-12-08)

| Sight | What it shows from the Lip | Cost |
| --- | --- | --- |
| Words (`obs`) | Only bodies on screen and not behind anything (`aim::in_view`); sounds by kind, distance and bearing; the ground ahead | < 0.02 ms |
| Quick eye (`eye`) | Lake, cliffs, stems, falls, plain; animals too small to see are a 3x3 marker (as small as the real game draws them, magnified, and only if not hidden); one label per herd ("Lakestilts x10 361M"). Not the way down (it starts below the rail), flat shading | 2.6-4 ms at 320x180 |
| Real picture | The game itself under a software driver: from the Lip looking 17 deg down, the lake, cliffs, falls and stems, the herd as 3-4 dark pixels | ~40 s per look (one launch each; land streams in for 20-40 s), ~40 ms per simulated frame after; a rebuild after source changes is ~7.5 min. Rationed to key moments |

A level look from the Lip shows no basin (the Lip's edge hides it below 6.5 deg down): a tester has to look down.
