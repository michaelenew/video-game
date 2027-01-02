# Code: `crates/play` (the game as text, for blind testers)

A process holding a `World`: one short command line in, a few lines (and optionally a picture) out.
Time passes only when asked. BUILT. Testers reach it through `rig/play-mcp.py`; rules for running
them: [operations](../operations.md). Recipe: [play.md](../../world/playbook/tools/play.md). Paths under `crates/play/`.

Run: `./scripts/play.sh [--log s.txt] [--shots dir] [--sight scene|picture|both|round|screen|text] ['start hunt <species> <arena> [class]']`.
Also `--start`, `--hands`, `--lure-log` (`src/main.rs`). The full command list is `HELP` in `src/lib.rs`.
`GATE_PLAY=1` forces its tests in the gate; whoever merges runs `./scripts/test-all.py -p play`.

## Playing through advancement

At the top of the Underfall, hear the relief captain out near him, then `take`:
the Recruit goes to Harrowgate as a Recruit. After the hunt, `take` lifts the
plate and `take` on a camp hunter's mark is the class and the notch in one.
Tests: [step_up.rs](../../../crates/play/tests/step_up.rs) and
[first_hunt_proof.rs](../../../crates/play/tests/first_hunt_proof.rs). The Recruit's
placed starts are [listed here](../first-hour/evidence-order-dependencies.md#starts).
With a class, look for the teacher. The optional companion keeps its Story presentation.

### Returning from practice

BUILT 2026-12-30. In Harrowgate, `take` and `use` both accept a nearby
lesson or handle a plate. In practice, `take` advances, `take again` retries,
and `take previous` steps back one lesson. The first lesson goes back to
camp. The [same count as the native keys](../../../crates/sim/src/targets.rs)
appears even at the finish. On the first lesson `take leave` also returns.
Later it explains how many presses are needed. Each press records one frame.
Walking out of the yard leaves practice active and the hunt paused. The exit
hint appears on crossing and on request with `obs` outside.

In observed runs on `8f11cdc82`, the Reaver missed the offer below the scene
at f457 and `use` tried the Novice's salve at f37095. The Champion tried
`take leave` at f5411. The Blood Mage only discovered the exit at f36152.
The [walk and replay check](../../../crates/play/tests/step_up.rs) covers
the in-reach offer, immediate lesson feedback and return through the fence.
**BUILT**. The yard uses the gnat pack with a target flag.
[The observer](../../../crates/play/src/observe.rs) names the visible board and lit button
and reports [the face rocking](../first-hour/courses.md#seeing-a-blow-that-did-not-count)
even when a command outlasts it. A section reset can also shake the boards.
The Champion collected quills in practice. Check those rewards separately.

A bare `take` should never send a player back across the map for old gear.
Only name a far item in response to an explicit search. Distinguish the
Harrowgate proof plate, actual loose trophies and ordinary kills. A generated
Underfall kill has no harvest interaction in the simulation. Record the desire
to harvest as player feedback and check for real drops before diagnosing a
missing prompt.

## Checking a fight

BUILT 2026-12-30. In `start harrowgate reaver`, use `wake +windup +dealt +kill`
and `raw w 5s wake` when approaching a visible animal. On a charge, the
floor line and remaining warning appear even if you enter range mid-windup.
A dodge shows the frames of protection left, then its vulnerable recovery.

[The command check](../../../crates/play/tests/fight_words.rs) stages the
charge and a one-HP finish. It checks a blade arriving in recovery and
turning away before it lands. Off-screen contacts give sound only.
[Replay scoring](hunt.md#reading-hit-frames) counts contacts whether seen or
not. Use normal-speed native play to judge whether the warning reads.

## Source (`src/`)

| File | Lines | What it holds |
| --- | --- | --- |
| `lib.rs` | 2,890 | `Session`, scenarios (`Scenario`), commands, `HELP`, event kinds (`Kind`), tape saving. |
| `observe.rs` | 2,660 | `detect` reports attacks on the animals in `Pool::drawn`. The Underfall row count excludes the Wood and the first hunt. |
| `intent.rs` | 670 | The reflex layer behind `do attack/goto/...`. |
| `bot.rs` | 2,000 | `go`, `climb`, `get away`, `fight`: the tester says what, the bot moves. |
| `path.rs`, `reach.rs`, `jump.rs` | 1,730, 620, 110 | Route over ledges and gaps; refuse an unreachable goal at once; measured jump sizes. |
| `seen.rs` | 360 | Ground, landmarks and creatures that have been on screen; the bot uses only these. |
| `hop.rs`, `hand.rs` | 630, 230 | The tester's own single jump with a report; the `skill <0-100>` clumsiness knob. |
| `loot_c.rs`, `morph.rs` | 720, 530 | The Novice with the wreck's loot; the morph (`start underfall novice [morph]`). |
| `seam.rs` | 210 | `climb course` on the Underfall's one-minute climb. |
| `strip.rs` | 640 | Numbered picture per reply, notes, forks back to a picture. |
| `passing.rs`, `round.rs`, `lures.rs` | 1,150, 370, 160 | What was passed on a long walk; `look round`; lure reports to the side log only. |

## Examples (`cargo run --release -p play --example <name>`)

`cost` (what the tool costs), `meals`, `skill_course` / `skill_falls` (course success by skill),
`course_dump`, `peek` (where the Brackenmaw was in a log), `grid`, `sides12` / `sides12_scan`,
`shots10` / `shots11` (pictures from the Novice's camera for dated rounds).

## Tests (`tests/`, one rule each)

| Files | What they enforce |
| --- | --- |
| `session.rs`, `goes_on.rs` | A session tapes and replays to the same end; only what is in view is listed; the open place continues after a kill or death. |
| `intents.rs`, `goto.rs`, `goto_early.rs`, `far_goal.rs`, `west_way.rs`, `walk_back_up.rs`, `way_down.rs`, `crag_down.rs` | Bot verbs arrive, or refuse at once with a plain reason; ways up and down stay walkable. |
| `climb_seam.rs`, `step_up.rs`, `hop.rs`, `skill.rs`, `time_cap.rs`, `stuck.rs` | The climb and jumps work from the tool; seeded skill repeats; nobody is left hanging mid-leap. |
| `water.rs`, `wading.rs`, `water_stuck.rs`, `rig_faults.rs`, `placed.rs` | No walking the lake bed; swimmers get out; the water starts put the tester where said. |
| `attack_look.rs`, `close_aim.rs`, `retreat.rs`, `fight_words.rs`, `bred.rs`, `stone_words.rs`, `seen.rs`, `meadow.rs`, `mites_on_a_kill.rs` | Fighting and creatures are told in plain words, as the screen shows them. |
| `landmarks.rs`, `look_at.rs`, `round.rs`, `passing.rs`, `lures.rs`, `unseen_things.rs`, `eye_unnamed.rs`, `wake_new_off.rs` | Nothing off screen or named is leaked; lures never reach a reply. |
| `morph.rs`, `morph_egg.rs`, `novice_morph.rs`, `feed_reach.rs`, `named_take.rs`, `take_piece.rs`, `take_reasons.rs`, `take_after_death.rs` | Taking, feeding and the morph work and say why not. |
| `sight.rs`, `strip.rs`, `walk.rs`, `shelf.rs` | Picture modes, the review strip, the `underfall_walk` and `shelf` starts. |

The folder `shots` under `crates/play/` is run output: it is not committed and exists only after a run.
