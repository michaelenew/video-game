# The first hour: what a new player meets, and what the screen tells them

The goal is one hour of play the owner finds compelling. The order now: climb out of the pit, choose a class
at the top, appear at a camp under a city wall, run timed target courses, then one small hunt. The pit, the
menu, the hit feedback and the courses are BUILT. The class choice is PAUSED on a branch, the first hunt is
only an outline, and the intro's cutscene and attack are PAUSED by the owner (2026-12-26). The working line
described here is as of 2026-12-27.

## Read these first

- [first-hour/direction.md](../world/first-hour/direction.md): the owner's current words (2026-12-26): courses instead of one click at a time, the camp, what is paused. It supersedes the older text below it in the same file.
- [first-hour/plan.md](../world/first-hour/plan.md): the ten-minute walk-through from the top of the fall to the hunt. A plan; its "you never fail a course" is superseded by courses that send you back.
- [plans/world-engagement.md](../design/plans/world-engagement.md): the accepted world plan (2026-12-06). Section 2g holds the opening premise and every dated ruling up to 2026-12-23. Sections 1 to 3 give the rules Q1-Q6 and the creature standard C1-C8.
- Premise in one line: you are a low-level recruit of a hunting party, fallen into a roofed pit (the Underfall), and the only way out is up the waterfall. The recruit replaced the escaped prisoner on 2026-12-23.

## Deeper pages

- [first-hour/courses.md](first-hour/courses.md): the challenge courses. What exists per class, how they are made, medals, hints, commands, the owner's rules, unmerged work.
- [first-hour/intro-scene.md](first-hour/intro-scene.md): the intro cutscene and attack. PAUSED. The pieces already built behind developer flags.

## The way through, stage by stage

| Stage | State | Where |
| --- | --- | --- |
| Wake in the pit, arm from the wreck, climb the fall | BUILT | `crates/sim/src/underfall/` (`course.rs`, `wreck.rs`, `orders.rs`); run `cargo run --release -p game -- --underfall --novice` |
| A dying hunter's orders on screen | BUILT | `crates/sim/src/underfall/orders.rs`, drawn by `crates/game/src/voice.rs` |
| The bowl above the pit, where you climb out | BUILT (block-out) | `crates/sim/src/underfall/bowl.rs`, [bowl30](../world/bowl30) |
| Class choice at a camp at the top | PAUSED, ON BRANCH `origin/claude/world-systems-choice` (2026-12-26) | On the branch: `docs/world/first-hour/choice-status.md` says what works and what was not run |
| Arrive at the camp under the wall (no journey) | BUILT as the course yard (2026-12-27); the arrival by road is not built | `crates/sim/src/harrow/`, [harrow plan](../world/first-hour/harrow/README.md) |
| Timed target courses | BUILT, never played by hand (2026-12-27) | [first-hour/courses.md](first-hour/courses.md) |
| One small first hunt | OWED. Outline only, ON BRANCH `origin/claude/world-first-hunt` | See "The first hunt" below |

## The Novice, looting, growth

- The Novice (bare kit, one click, takes weapons, armour and salve from the wreck): BUILT. `crates/sim/src/salvage.rs`, `crates/game/src/novice.rs`; flag `--novice`; `X` takes, `Z` mends.
- The morph (a companion that eats monster parts and lends a virtue): BUILT, flag `--morph`. `crates/sim/src/morph_seat.rs`, `crates/game/src/tended.rs`. Walkers ran out of parts before the loop closed; kills now drop parts.
- Loot design: equipment that changes your clicks plus a carried mend; no survival subsystem (provisional, [decision 0108](../world/decisions/0108_novice_and_looting_first_call.md)). Seat log: [status/systems.md](../world/status/systems.md) (its "Running" section is old, 2026-12-16 to 25).
- Loot beacons are one gold colour (2026-12-24): [loot](../world/loot/README.md), `crates/look/src/beacon.rs`.
- Gathering plants or stones: NOT DECIDED, build nothing. The owner leans to kills giving armour, weapons, enchantments, guild standing and morph food (2026-12-24, from coordinator, recorded in docs/context/intent.md).
- Animals that come back: OWED. A killed bred kind stays dead today; the owner wants a standing pool that refills, some not hostile (2026-12-24, from coordinator, recorded in docs/context/intent.md).
- Class advancement ([0039](../design/exploration/0039_class_advancement.md)) and the ability layer on keys 1-3 ([0041](../design/exploration/0041_the_ability_layer.md)): direction notes, not built beyond the intro's one ability a class.
- Trap: `docs/world/growth/` is pictures of how plants and boulders grow, not player progression.

## The first hunt

- Outline (2026-12-27; the owner said "Hunt looks right"): `docs/world/first-hour/first-hunt/outline.md` on `origin/claude/world-first-hunt`, a meadow past the west saddle, about three minutes. Its quarry is SUPERSEDED: the hand-shaped squat animal was the wrong method; the owner picked generated seed 33:5 as the starting body (see [creatures](creatures.md), [streams](streams.md)).
- Same branch: a "menace" gene pass for the creature generator (horns, humps, tusks) and grown-skin contact sheets. Work in progress, held, not merged.
- Earlier attempt, SUPERSEDED as to its site: `docs/world/creatures/first-hunt.md` and `tests/first_hunt.rs` on `origin/claude/world-creatures`. Its body and single warned flash are worth keeping; measure the fights again.
- The older Underfall hunt (the Brackenmaw) is playable. Blind walks on it: [2026-12-23_hunt](../world/playtests/2026-12-23_hunt/README.md), [2026-12-24_hunt1](../world/playtests/2026-12-24_hunt1/README.md).

## Hit feedback: numbers, bars, reactions (BUILT, on by default)

- Switch `--hits both|body|stream|rise|off`, default `both`: `crates/game/src/hits.rs` (`Trial`). The module note in `crates/view/src/hits.rs` still says "off without it"; that is stale.
- Damage numbers (one stream per body, on the body, size by distance) and the running total (one per player, top of their screen): `crates/view/src/hits.rs`, `crates/game/src/hits.rs`.
- The struck body's reaction (pale flash, rock, one streak, two rings) and the crosshair warming: `crates/look/src/hit.rs`, `crates/game/src/hitfx.rs`, `flash.rs`, `crosshair.rs`. Fighters and creatures use one path.
- "!" numbers: BUILT for the Champion's true link and the Reaver's fifth mark (`crates/view/src/hits.rs`, `SPECIAL`). Other causes are proposed only; the list and the owner's refusals: [numbers/special-hits.md](../world/numbers/special-hits.md). The Elementalist's combined hits are asked for and not built.
- Owner's rules: a "!" needs a cause the player notices unaided; no new place for numbers without asking; nothing thrown by a generic hit; lines follow the blade and fade: [hits](../world/hits/README.md) (also holds the mock-ups and films).
- Creature health bars (every creature): BUILT. `crates/view/src/bars.rs`, `crates/game/src/bars.rs`; pictures and known faults in [bars](../world/bars/README.md).

## HUD, tiles, menu

- Move tiles (one per mouse button, bottom centre) and the "what can be done here" line: BUILT. `crates/view/src/hud.rs`, `crates/game/src/tiles.rs`. They show the standing tap only; held, air and `Q`/`E` moves are named nowhere. Faults: [hud](../world/hud/README.md).
- Health label at the top left (a label, not a button), the rest of the HUD: BUILT, `crates/game/src/hud.rs`.
- Front door (Story, Courses, Hunt, Versus, Join a friend, Explore, Settings; Esc menu with "Main menu"): BUILT 2026-12-25, `crates/game/src/front.rs`. Plan and open questions: [front-door](../world/front-door/README.md).
- Known gaps: the Story is not saved, so Main menu ends it; Versus asks five things on one screen; the title is still a placeholder. Only course best times and trophies are kept (`records.rs`, `trophies.rs`).
- Characters: a player will build several and pick one; no class switching in play outside dev mode; no character screen yet (owner, 2026-12-24).
- Class tutorial halls (a ten-room checklist per class): BUILT, `crates/sim/src/tutorial/`, `crates/game/src/tutorial.rs`, [tutorials.md](../design/tutorials.md). No longer the new player's path.
- What happens when you lose a fight: three proposals, none chosen: [lost-fight](../world/lost-fight/README.md). Only the words "the ... stands" were removed.

## What blind play has taught (machine testers, not people)

- Index of rounds: [docs/world/playtests/](../world/playtests); how to drive a walk: [playbook/tools/play.md](../world/playbook/tools/play.md) (`scripts/play.sh`).
- With the hunter's orders, 3 of 3 walkers knew to go to the waterfall: [2026-12-24_hunter](../world/playtests/2026-12-24_hunter/README.md).
- The climb by hand is where walkers stall: [round14-underfall](../world/playtests/round14-underfall/README.md), then `2026-12-24_climb` to `_climb6`.
- Given all three clicks at once, walkers leaned on one and went straight at the biggest creature; machines cannot say whether it overwhelms: [intro-clicks/results.md](../world/intro-clicks/results.md). The one-click-at-a-time idea is SUPERSEDED BY the courses.
- Creature density on the opening walk: [creatures/opening.md](../world/creatures/opening.md) (measured 2026-12-22; `cargo run --release -p hunt --bin opening -- map|density|stand|walk`).
- The owner's own play found ledge grabs failing: [2026-12-23_owner](../world/playtests/2026-12-23_owner/README.md). Rule since: every ledge can be grabbed.

## Older and superseded, do not build from

- [docs/design/opening.md](../design/opening.md) (prison, climb, first fight): SUPERSEDED BY the plan's section 2g and first-hour/direction.md.
- Anything set in Hearth or on the valley's map: SCRAP for the first hour (owner, 2026-12-26: the valley is parts to take from).
- [docs/design/courses.md](../design/courses.md) is about JUMP courses (`crates/sim/src/course.rs`), a different thing from the challenge courses (`crates/sim/src/targets.rs`).
