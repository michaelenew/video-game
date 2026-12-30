# First hour and the next playable build

The owner, 2026-12-28: “I want to make sure we aren't dropping anything. There was morph work, continuity work (trees poking through), initial cutscene work, the monster under the underfall, and a few other streams to complete the first hour. Your gameplay plan is fine, but I want those, the cutscene finished, a character builder, and first pass abilities once the gameplay is in good enough shape I can have others try it”

## Continuous checks at the wreck and camp

The [journey runner](../../../crates/tell/src/journey.rs) checks the choice by
the wagon. Run `tell journey champion --solo` to walk away after seeing the
offer. Leave out `--solo` to accept. Both routes check the class, kit and
companion decision on a fresh camp load, after victory, after lifting the
plate and after receiving the notch. They serialize and parse the camp save
separately so the replay still runs uninterrupted. The save check exercises
the camp format. It does not simulate a browser closing or a disk write.
The checkpoint keeps the companion and bag as they were on arrival. Only
hunt progress advances. A Champion who arrived empty and collected three
Quill pieces after victory reloaded with an empty bag. Compare against the
arrival snapshot at every reload and print both item counts in the journey
report. Treat loss of later loot as a limitation when judging persistence.


`--bank` used to stall after the wagon detour. The pilot could not see the
west bank and kept turning on the same spot. Now it heads down toward the
waterfall before looking across. A Champion with the companion reached the
watch at 52.5 s, saw both warnings and crossed the remaining ridge. The
first notch took 643.1 s including this deliberate wait. Without the companion
or the bank wait, the route reached the same milestone at 322.9 s. These
are practiced runs. Do not count waiting as more playable content.

## First handoff to other players

The immediate question is whether somebody can discover the route and enjoy a hunt without
developer help. The coordinator's proposed check is a fresh start in the actual build. Climb
out as the Recruit, choose any class, find the teacher, try a lesson, leave it, find the
quarry, read the warning, survive an opening, fail and retry, then finish the hunt.
Check that the companion and kit survive the trip. Record where a player stops or needs help.

[The route](../first-hour.md) has a continuous simulation check. Run
`tell journey champion --save story.replay` for the Recruit's wake through the first notch,
including the climb, teacher, defeat and retry. The pilot knows the route, the course and the fight.
The shorter `tell first-hour` still stages the summit and stops at the warning.
[The two guided tapes and human check](../../world/playtests/2026-12-29_first_hour/README.md)
predate the plate return and record victories at 4m55s and 4m39s including a deliberate loss. The hunt itself
lasts about a minute. The very short approach, discovery of the loose plate and hunter and
the chance that the player leaves before the second upheaval need playtest attention.
Use `tell walk underfall`, `tell course`, the [visual review tool](../operations.md) and a
blind playtest together. A passing simulation alone does not establish readiness or an hour of play.
Check loss of progress on leaving the game before asking someone to invest an hour.

## Committed work once the route is ready to share

The earlier pause on the opening and character selection no longer means to omit them.
The rows below can proceed together where dependencies allow. Keep a row until its result
is visible to players and verified in the joined game.

| Lead | Reuse | What finishes the work |
| --- | --- | --- |
| Companion and camera | [Morph in Play](../../world/systems/morph-in-play.md), `game/src/meal.rs` | The feeding camera is wired. The earlier film collected only four parts. Verify six pickups before feeding. Film the feedings in dusk, verify each body change reads without callout text and control returns cleanly. Preserve the companion through training and hunting. |
| Underfall and world art | [Bowl, Shelf and pass](../intent/late-december.md), [Underfall](../places/underfall.md) | Connect the giant trunks and roots below to the woods above. Check the ceiling from both sides for missing trees and unintended clipping. Match broken rock and Shelf scars to the monster's collapse of the pass. |
| World simulation | [Burrowing quarry and ground breakage](../first-hour/intro-scene.md) | During ordinary traversal, let the player see and feel the monster travel beneath the ground and carve moving hills. Check footing, routes, camera and replay through the disturbance. The fixed fracture demo and the separate Harrowgate hunt do not cover this. |
| Opening scene | [Script, staging, and existing fight](../first-hour/intro-scene.md) | Guest Story and a named Recruit replay the recorded crew fight, then fall into the playable pit. Space skips it. Restart goes to gameplay, and saved graduates go straight to camp. Check the attack, camera, collapse and handoff with a new viewer. |
| Character builder | [Front door §5](../../world/front-door/README.md), existing class models and Recruit progression | [Characters](../first-hour.md#keeping-a-hunter) gives a Recruit a name and crest, keeps local slots and saves the summit choice at camp. Check guest vs saved play, persistence after a reload and whether the crest feels like enough customization. |
| Abilities and combat | [Class designs](../classes.md), [ability layer](../../design/exploration/0041_the_ability_layer.md), five prototype moves | First pass on 1 after class choice or in standalone fights, paid for in startup and recovery. Exercise counters and balance in PvP and show the same moves in the opening. Keep basic class actions useful. |

## Carry forward alongside the main route

- [Training](../first-hour/courses.md) needs human difficulty and hint checks. Medals are feedback.
  Verify the remaining tutorial coverage, retry messages and screen occlusion at actual play speed.
- [First hunt](../creatures/first-hunt.md) needs comparison across classes, clear openings,
  recoverable defeat and a readable victory. The next activity after the hunt remains undecided.
- [Creatures](../creatures.md) still need coordinated packs of related individuals, a replenishing
  population, and a decision on the drift between generated tables and saved skins.
- [Feedback](../intent/late-december.md) includes visible contact on surfaces beyond water.
  Retain the [camera and performance backlog](../roadmap.md), including the waterfall slowdown.
- [Playtest calibration](../intent/feel-and-fun.md) still needs owner ratings, blind readings,
  and comparison of on-screen evidence with what the prose claims.
