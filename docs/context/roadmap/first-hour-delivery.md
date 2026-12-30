# First hour and the next playable build

[Latest playthrough direction](../intent/first-job.md) governs the first job, tree, floor fights, safe camp and hunt. Defer the first ability pass.

The owner, 2026-12-28: “I want to make sure we aren't dropping anything. There was morph work, continuity work (trees poking through), initial cutscene work, the monster under the underfall, and a few other streams to complete the first hour. Your gameplay plan is fine, but I want those, the cutscene finished, a character builder, and first pass abilities once the gameplay is in good enough shape I can have others try it”

## Continuous checks at the wreck and camp

The [journey runner](../../../crates/tell/src/journey.rs) checks the choice by
the wagon. Run `tell journey champion --solo` to walk away after seeing the
offer. Leave out `--solo` to accept. Both routes check the class, kit and
companion decision on a fresh camp load, after victory, after lifting the
plate and after receiving the notch. They serialize and parse the camp save
separately so the replay still runs uninterrupted. The save check exercises
the camp format. It does not simulate a browser closing or a disk write.
Compare each reload against the live companion, accepted meal count and bag
at that milestone. The Champion reached camp empty, kept three Quill
pieces through victory and notch reloads, then fed one. The next rest
kept the changed body and two pieces. Replay matched at frame 18820. Rest clears temporary
combat effects. See [keeping a hunter](../first-hour.md#keeping-a-hunter).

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
| Abilities and combat | [Class designs](../classes.md), [ability layer](../../design/exploration/0041_the_ability_layer.md), five prototype moves | Test real advancement, damage, marks and a complete three-click class without player abilities. Preserve advanced techniques for the recorded crew. |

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

## Blind route after the guidance changes

On 2026-12-30 a fresh guest on the build merged as e3dab07e4 skipped the
opening, played by keyboard and mouse and earned **First notch** without
a route, save or source. The tester knew to look for a completed hunt. After
killing an unrelated animal in the shallows, they asked what would count.
The coordinator specified a named reward and a hunter's acknowledgment.
They got no directions to the target.

Maren and the wagon light led to the maul. The waterfall, crystals and lifts
led out. The tester previewed Elementalist, walked away, chose Champion,
followed the gold diamond and heard the plate request as on-screen dialogue.
They turned to find the marked giant, died to its slam and returned to finish
it with its earlier wounds intact. The diamond led from giant to plate to
hunter. Showing the plate produced the reward and the line together.
This route bypassed training. In the separate practiced Champion run with
training and companion, all four reloads and the replay matched at tick 18819.

The blind run took about 71 minutes including slow software rendering,
loading and screenshot review. It verifies discovery, not human pacing or
audio. In the next field review check the hunter's facing when the quarry is
outside the view, loss of the fighter behind a large body at close range and
whether Bear's effect is apparent from play. Keep those checks visual.
