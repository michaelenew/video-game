# Integration handover · 2026-12-31

Return to [outcomes](streams.md) and [coordination](coordinating.md).
[PR 268](https://github.com/michaelenew/video-game/pull/268) collects the work
on `codex/experience`. The simulation baseline includes `efcbdb30f`.
The branch contains main through `8006e3d32`. Fetch both before resuming.
**Main promotion and final creative review remain open.** The priority is
[fights worth replaying](intent/fight-feel.md).

## Combat review

The clean full gate at `dc4b7c0fc` passed all 470 test programs
(4,362 passed, 67 ignored), all three advisory timing checks, lint,
format, context, single-build and browser type checks. This includes
both fixes below. It took 1,990 s to build and 4,306 s to run the
required tests. See [development costs](../world/budgets/build.md).
Subsequent [test and runner revisions](../world/budgets/build.md) through
`4ee34fc4f` passed focused review. Rerun the full gate for promotion.
Browser play and creative review remain open. The integrated game includes
[den measurements](places/underfall-exchange.md), [target motion](first-hour/courses.md)
and [the spitter's voice](look-and-sound/hunt-listening.md#hearing-the-den-spitter).
The earlier `427433e1b` run found a failure in `no_pops`. All eight walks
passed, but the guard stayed 8.83 m from home after a minute in view.
Check the dry den approach and return together. Dropping both nearby
cairns freed the guard but failed the climbing stop coverage check.
At `e69ae0a45` one cairn moved out of the generated set. All remaining
13 stayed in place. All 26 walkers settled. The guard came home from
all 66 clear starts. A forced placement with its leg already inside
the southern rock still wedged. See [the return](places/underfall-exchange.md).
The crowded-home frame budget also missed at `427433e1b`. With the
Blood Mage at home 26, the 99th percentile reached 388,628 ns against
347,222 ns. Two isolated attempts passed at 224,644 and 320,166 ns.
[Required frame checks](operations.md) now run after the parallel tests.
Both blocking limits passed in the combined run. Keep them blocking.

- In the earlier den pair recording the spitter was briefly visible near
  the wheel. The guard hid part of the green strand. During the turn the
  source went off screen. Its original warning shared a short snarl with
  bites. A listener could hear air and thuds over the falls without
  identifying a second attacker. After a first pass sounded like
  seven identical zaps, the revised wet intake at `654d36354` varied the
  catch of each breath. Both [den approaches](places/underfall-exchange.md)
  matched replay checksums. An interrupted shot made no launch sound.
  Check whether fresh players hear a second animal in time to react.
### What held in the combined simulation

Before the return fix, at `427433e1b` all seven [crossing runs](places/underfall-exchange.md) and
three [Harrowgate exchanges](creatures/exchange.md) reproduced the inputs
and fight logs from `1584de542`. The two den mixes also matched byte for
byte before the change to the spitter's voice. These comparisons used
the release simulation and separately compiled harnesses.

| Recruit decision | Health lost during the exchange |
| --- | ---: |
| Ford, continue circling | 0 |
| Ford, step once | 244 |
| Ford, rush | 212 |
| Fight the guard with the spitter alive | 120 |
| Spitter first, then guard | 20, then 0 |
| Armoured swimmer, circle | 0 |
| Far shore, circle | 29 |

The first spear press at 3825 precedes the second animal's warning at
3829. Both dodge directions failed in recovery. Withholding that press
let the Recruit keep walking and avoid the shot at 3847. Read the
[warning measurements](places/underfall-exchange.md) before attributing
a hit to slow reactions. A fresh viewer of the
revised pair saw the small attacker on the left and the green trail.
The [second thrust revision](places/den-contact.md) made the first two
contacts easier to place. Incoming damage remains hard to attribute.

[Practice targets](first-hour/courses.md) at `00de340a1` now rock the
marked face and keep the stand still. The command sequence and
its regression both passed. At 5.9 m the hammer missed, at 1.5 m the
face rocked once at 615 with all three marks intact, and the next cut
took a mark. The earlier observer had described the boards as gnats.
**Rejected in the client at `04ab5fb5d`.** At 592 and 626 the hunter
and companion hide the centre of the face from the straight approach.
The post stays put but a rotation in place leaves the response hidden.
At `854d1cff0` the same camera saw the button swing clear at 622 and
return by 642. Keep the discovery question open.

The [Blood Mage charge fork](operations/observed.md#checking-incoming-damage)
at 1279 showed a cost of 50 and impact of 350. Dodging instead preserved
all 1000 HP. The observer lost the name of the cast in hitstun. At
`f8aa4e89c` the charge regression and ambiguous-cast fallback passed.

## First hour and advancement

- [Camp and pasture](first-hour/pasture.md). Harrowgate gives room to
  train, climb, observe feeding animals, back out or hunt over the saddle.
  Try the lookout and the road. The first hunt should feel earned. Check
  the pitch from ground level, the walk back to the plate and the hand-in.
  Fresh visitors tried the closed gate and found some practice misses
  hard to distinguish from wrong moves. Clarify the response with body
  motion. Retain optional training and a safe camp.
- [Recruit and jobs](intent/first-job.md). Preserve the distinct Recruit,
  the summit transition and the step up in damage and complexity. Check
  mid-single digits unarmed, teens with a weapon, roughly double the armed
  rate after advancement. Compare sustained play and actual openings.
  [Class notes](classes.md) cover marks, the separate valley calibration
  and the withheld ability layer. Verify rising whirl and thrown shuriken
  place marks and Reave collects them. Keep added powers unavailable until
  the owner restores them. Character creation, longer progression and the
  running animation and silhouette pass remain open.
- [Companion](../world/systems/morph-in-play.md). Start alone. Find the
  unformed companion in the wreck by choice, feed it and check persistence.
  Compare skipping it and returning later. Avoid explanatory stats.
  Test a guest, a named save, unskipped arrival and a fresh reload.
- On the `427433e1b` simulation with the `00de340a1` observer, all five
  jobs matched reloads at camp arrival, victory, plate and notch. Full
  replays matched at 16742 (Reaver, lessons skipped), 17225 (Champion),
  17069 (Elementalist), 18068 (Dual Mage) and 18564 (Blood Mage). The automated route took roughly five minutes. A fresh,
  unprompted hour of discovery and reasons to return still need judgment.

## Hunt, crossings and creatures

- [Approach and contact review](creatures/crossing-review.md) and
  [prior rejections](creatures/hunt-review.md) explain the accepted
  windups, failed rushes, punishment windows and remaining occlusion.
  All three approach reports at `427433e1b` matched `1584de542` byte for
  byte, including 75 job trials and three extra Elementalist kiting runs.
  Deliberate play and counters each won 15/15. Rushing won 2/15.
  These are scripted probes. Of three observed visits two hunters wanted
  another hunt and one sought food for the companion. The visits used
  prose and pictures without enforced isolation. Recheck in real time.
- [Floor and pods](places/underfall-exchange.md). Keep the first weak
  Recruit fight fair. Check that climbing early pays in flight over
  danger. Compare circling at the ford, separating the spitter and guard
  at the den and moving off the far cast. Preserve a reason for each
  animal to be there. Compare grabbing food, fighting and avoiding them.
- The ten input and audio comparisons matched at `1584de542`. Later
  changes include the dry den at (55,388) and a guard still at (48,394).
  The guard saw a loitering Recruit and hit 40 frames after warning in
  the focused test. Check the actual view of the mouth. The last clearance
  patch changed the sampled road warning and hit by one frame together,
  to 2156 and 2196. Inspect it in motion before using previous footage.
  Rerun all kinds in `in_the_rock`, the road in `underfall_land`, the
  den in `marks` and the timing budgets. The three targeted clearance
  probes alone cannot certify the combined code.

## Opening, art and sound

- [Recorded opening](first-hour/intro-scene.md) and [owner review](intent/intro-review.md).
  Use Story for the column and upper-bowl recording through the first
  controlled step. The standalone `--scene` still selects an older rehearsal.
  This pass did not complete the cinematic. Keep the [later hunt](first-hour/quarry.md)
  playable. Its burrowing predator uses the tail as bait. Reaver baits and
  dodges, Champion meets the blow. Preserve real hunter moves in the
  recording while player unlocks are withheld.
- Follow [ground break](first-hour/ground-break.md) and [look review](look-and-sound/look-stream.md).
  Judge the run against the length and danger of the fight, tree crowns
  against the massive underground roots, bowl scale and the intact plug.
  Demand a surprising body reveal before the destructive blow. Check
  continuous churn along the surface, broken banks and persistent damage.
  The new cable and fault controls in the [Oven](code/sim-world/places.md)
  preserve defaults. They do not close visual review.
- The sound lead covers gameplay as well as the opening. Compare the
  [hunt](look-and-sound/hunt-listening.md) and [opening](look-and-sound/opening-listening.md)
  against silent cuts. Verify the warning, weight, material, distance
  and aftermath. Offline stereo comparisons still need device listening.
  After review, deliver the full current recording in at least two
  playable parts and the same ride lashed and unlashed. Check the fall,
  wreck, skip and unskipped control transfer.
- Keep [design threads](roadmap/gameplay-threads.md) and
  [the shared vision](../design/intent.md) in scope. Review how
  movement, skill and discovery feel together before adding complexity.

## Verification and release

Start on the working branch. Read [the operating procedure](operations.md)
and [sign-off responsibilities](coordinating.md#required-sign-off).
Use a clean, fixed revision for the full run. Check disk space before
building native and browser releases. Record the exact SHA for evidence.

1. Recheck the den, turning and climbing in the combined build. Check
   the low root visually, the revised bank approaches, all bowl returns,
   the final climb jump and the plated recovery. Exercise the updated
   [prose controls](operations/observed.md) including a Blood Mage
   payment and enemy hit in the same frame. Confirm the first-hit warning
   in the actual player camera. Check the character’s weapon at the wreck.
2. Run the story route for all jobs with and without training represented,
   then the three approach lines and [floor pairs](places/underfall-exchange.md).
   See [the encounter commands](creatures/exchange.md).
3. Run unbriefed visits with [different affinities](operations/affinities.md).
   Preserve evidence from the first attempt, including what the player
   missed. Repeat the [quality review](intent/quality-evidence.md) on
   revisions affecting a decision, warning or sightline.
4. Complete the checks below. Inspect the browser picture and timing
   report. Recheck timing alone if the machine was busy. A long run
   can read changed files from disk, especially the Oven bake.

```sh
python3 scripts/check-context.py
GATE_ALL=1 GATE_PLAY=1 ./scripts/gate.sh
./scripts/web-smoke.sh --full
```

Earlier failures at `23a8d6a56` and the changes to check again follow.

| Area | Changes and evidence since that run |
| --- | --- |
| Manual, prose, rollback | Added the missing capture tools. Verify a fresh help page. The rollback crew holds through a roll to exercise real damage. |
| Valley and classes | All 13 original Ridgeback replay checksums recovered. The revised class checks exercise a copy, blood pools and dodge. A corrected sphere miss changes solo tail seed 3 at ticks 2811–2812. The other two solo hashes stand. |
| Simulation | Focused duels, pursuit, swarms and Dual Mage spells passed at `1584de542`. At `9813d5c72` the Oven, motion, water exits, growth and bowl edge tests passed. The growth comparison removed nine soft trees and one bush for visibility. Solids matched. |
| World and view | Keep the 1 KiB pool cap. Eight Reaver tallies bring the total to 1,008 B. Check the two Shelf paths, slide inputs, trunk falls, bark distance and swarm budget. Review root, mouth and waterline continuity from the game camera. |
| Latest changes | Recheck all tuneable values and the bake after `9d9d9fbbb`, the den after `78d264afe` and body clearance after `efcbdb30f`. The full gate covers these changes. Browser sign-off is still open. |

An independent run on the `e69ae0a45` simulation passed all 16 active
checks in `no_pops`, `in_the_rock` and `underfall_water`. Three reports
were ignored. All 736 near-road swims passed. No stranded cells among
86,206. The physical pilot got home on all 689 swims, 359 under cover.
It routed around six impassable steps onto stones. This covers return
paths. Individual stone edges can still block a direct climb.

Push each coherent fix and merge it into the working branch after review.
Update this record as evidence changes. Keep PR 268 open until a clean
combined revision meets engineering and creative review.
