# Blind walks: how they run, and the bred creatures in the Underfall

Research, 2026-12-17. Nothing is built or changed except this file. Not committed.

## 1. The rig and its scenarios

- Rig: `rig/README.md`. Servers `play1`..`play3` are declared at project scope in `/home/user/video-game/.mcp.json`, each running `rig/play-mcp.py` with its `PLAY_SLOT` (`.mcp.json:3-33`).
- Tester agents: `.claude/agents/blind-playtester-N.md`, `tools: mcp__playN__command`. `python3 rig/make-testers.py --check` reports "agents in sync". The names `mcp__play1__command` etc. match server plus tool, so the old `mcp__play__command` failure does not recur.
- Scenarios are the `start` forms printed by `list` (`crates/play/src/lib.rs:488`, `start` at `:533`):
  - `start underfall <class>`: the Underfall as a place, no herd argument (`:639`).
  - `start underfall novice [class]` and `start underfall morph`: the same place with a Novice wreck or a morph cage.
  - `start underfall_walk <class>`: a second visit, after the Brackenmaw has fed (`:626`). Refused if it never fed.
- **There is no "novice" class.** `novice` is a flag token, stripped before the class is read (`lib.rs:537`). The body is a Champion (`crates/game/src/hud.rs:1434-1437`). Classes that `start` accepts: `bulwark`, `champion`, `shadowreaver` (aliases `reaver`, `shadow`), `elementalist`, `bloodmage` (`blood`), `dualmage` (`dual`) (`crates/sim/src/replay.rs:219`).

## 2. Do bred creatures exist in those scenarios?

- **Yes, armed.** `start underfall` runs the valley block (`crates/sim/src/state.rs:2052`), which calls `underfall::stock` (`state.rs:2073`, `crates/sim/src/underfall/mod.rs:204-209`). That sets `w.bred.on` and warms the dozen. `underfall_walk` and `novice` take the same path.
- **Asleep at the start.** The spawn is the Lip: the play reply reads `@-21.0,23.8 y45.0` (checked by running `start underfall novice` against the built binary). The homes are in the same frame, because the Underfall is placed at `V3::ZERO` (`underfall/mod.rs`, plan). Nearest possible home: the wall row `(-26, 76)` is about 52 m off (`breed/homes.rs:44`). Floor and shallow homes are 62 m and up (`homes.rs:34,46`).
- **Wake radius is 45 m, rest at 70 m** (the baked values, `crates/sim/src/tuned.rs:942-943`; the 5 m and 10 m in `oven.rs:1583-1584` are the knobs' lower bounds, not their values -- corrected by the lead 12-17). A creature wakes when a fighter comes within 45 m of its home (`breed/world.rs:580-605`).
- So from the spawn (nearest home about 52 m) a tester wakes one after a few metres down the way; the floor and shallow homes (62 m and more) wake further down. Nothing is named in the text view yet (below).

## 3. Can a tester's text report a bred creature?

- **No.** `crates/play` has zero references to `bred`. `Session::bodies()` (`crates/play/src/observe.rs:194`) lists monsters (`:225`), critters, Meadow herds (`:347`) and dummies. It never reads `w.bred`.
- The `eye` picture does not draw them either: `crates/eye` has no bred code. The windowed game does (`crates/game/src/bred.rs`), but a blind tester never sees that.
- A bred hit reaches the tester as an unnamed health loss (`hit_text`, `observe.rs:877`). No sound cue covers bred creatures (`crates/sound/src/cue.rs` has no bred).
- The `--bred` flag named in `crates/sim/src/state/bred.rs:175-178` does not exist in `play`. That comment is stale.

## 4. How a walk is audited and reported

- Transcript: `~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl`. `rig/audit-transcript.py` must exit 0 (exit 1 voids the walk).
- Run log: `/tmp/blind-logs/slotN-<time>-runK.log`, one per `start`. It opens with a `SIGHT` record. Lure lines go here, never to the tester.
- Minimum: every reply ends `[session time m:ss -- the session runs at least 10:00]` (`rig/play-mcp.py:246`). `rig/walk-status.py` exits 1 below 36000 frames (`:15`), and the runner resumes the same tester up to 5 times.
- Report: `rig/walk-report.py <log> --report report.txt --marker REGEX --title ...`, then the tester's REPORT form (`rig/report-form.md`). Frames in the report must match the log.

## 5. What can stop it from running

- Binary: `target/release/play` exists, built 13:16 today. No `crates/sim` or `crates/play` source is newer than it. A stale or missing binary is rebuilt by the server on the first call (`rig/README.md`).
- Pin: `rig/slot-start/<N>` is absent, so no slot is pinned.
- Agents are in sync; `.mcp.json` declares `play1`..`play3`. The current session already lists `mcp__play1__command` through `mcp__play3__command`.
- Discrepancy: `.mcp.json` sets `PLAY_SIGHT=both` on all three slots. `rig/README.md` says slot 1 `scene`, slot 2 `picture`, slot 3 `round`. Decide which is meant before running.
- Never two testers on one slot. Never give a tester a hint.

## 6. Making the bred creatures visible to a Novice: options

No change is needed to put them in the world. The gap is that nothing in the text or picture ever names them.

- **A. Smallest, and the honest one: name awake bred creatures in `obs`.** In `Session::bodies()`, add one entry per live record in `w.bred.live` (`breed/world.rs`), using its genome name. About 30 lines in `crates/play/src/observe.rs`, plus a test. Dormant creatures stay hidden, which is how a first-time player should meet them. Recommended.
- **B. A start near a home.** `World::bred_hunt` (`state/bred.rs:179`) places one creature with a standoff. It is a fight, not a walk, and it changes what "first meeting" means. Only if the brief wants that.
- **C. Start the Novice nearer the basin.** Changes where the walk begins and adds nothing visible. Not recommended.
- **D. Eye picture.** Would need `crates/eye` to draw from `w.bred`. Larger, and not needed for the first question.

## Recommended line

    start underfall novice champion

Run it on one slot only, with a tester's prompt of only that line. The Novice class is the Champion body, and the Underfall is armed, so bred creatures will wake only as the tester walks near a home, and `obs` will not name them until option A exists. Note that the Brackenmaw prowls about 90 m from the spawn (the Lip), and walk-status ends a walk on death only off the Underfall maps.
