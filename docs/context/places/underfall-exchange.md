# Fighting along the Underfall crossing

**BUILT**. [The comparison](../../../crates/hunt/examples/underfall_exchange.rs)
starts a Recruit on the lip, befriends the companion, takes the spear
and follows the road by ordinary inputs. To save an attempt, supply a path
as the last argument.

```sh
./scripts/cargo.sh run --release -p hunt --example underfall_exchange -- 7 step den.replay
```

Choose the ford hunter (4), spitter (17), den guard (7), armoured swimmer
(22) or far shore hunter (23). Compare the same frame and world checksum
at the first warning. Each attempt keeps moving forward for a human reaction.
Use `rush` to close and keep stabbing, `step` to circle right through the
danger, `once` to sidestep only the opener and then keep stabbing, `roll` to
dodge late, or `back` to try retreating for four seconds.
For kind 7, `clear` fights the spitter first and approaches the guard again.

The script reads the simulated attack and aims at the moving body. Check
the tape in motion for what the player can actually see. The spitter can
attack from behind while the guard has the player's attention.

## Which way to turn at the den

**BUILT**. Run `7 step` and `7 clear` as above. During each fight, look for
`spitter` lines at the first warning and the first active tick (release).
A cancelled windup has no release. Use the absolute frame to find the
moment in the tape. The +tick count restarts for each opponent.

Angles measure horizontal degrees from the recorded look, negative left
and positive right. Compare the two animals from the [aim eye](../../../crates/sim/src/camera.rs)
(`eye_under`), then read `hunter` for the turn toward the spitter from the
Recruit's position. Both use [where each animal stands](../../../crates/sim/src/breed/world.rs)
(`stands`). The rendered camera can ease in or out. Check the mouth,
overlapping bodies and stereo mix in motion before judging what a player
can see or hear.

In the 2026-12-31 comparison on `427433e1b`, the first `7 step` spit
warned at 3829, 34° left from the eye and 63° left from the Recruit.
The guard was straight ahead. Release at 3844 spent all 15 frames of the
script's reaction delay. Damage followed at 3847. At 4085 the two bearings
from the eye were only 3° apart. Check both moments when judging whether
a cue gives time to find the source. In `7 clear` the Recruit turned from
a warning 41° left at 3609 to face the next one at 3659.

The first thrust committed **before** that warning. In a replay probe of
the same run, input 3825 started the thrust. It hit the guard for 10 at
3837 and still had 11 recovery ticks at 3844. Replace one input at a time
from 3844 through 3849 with Shift+A or Shift+D, keeping the recorded look.
Neither direction started a roll before the spit took 20 HP at 3847.
Drop just the attack button at 3825 and the same roll inputs work, but
walking forward alone also avoids the shot through 3863. The guard keeps
the 10 HP. Judge whether the cue helps a player plan the next exchange.
These inputs give no evidence of a dodge saving that committed thrust.

## Seeing the spear land

[Contact at the den](den-contact.md) compares the spear’s reach with
the visible mark when the near hind leg hides the haunch. Check the
first thrust at 3837 and the spit ten ticks later.

## A second decision at the ford, 2026-12-31

**BUILT**. Slip the rush, punish the recovery, then watch the raised foot.
In `3f01c8515` a Recruit could step once and finish with ten thrusts for
no damage. The first stomp lost its windup and waited out the rest of
the cancelled move. The next landed on the far side of the body.

The [brain](../../../crates/sim/src/breed/brain.rs) aims a side stomp with
the off-centre hoof toward a remembered position. It can turn at most an
eighth of a circle and chooses before the warning. On the Underfall floor
an [interrupted stomp](../../../crates/sim/src/breed/world.rs) still wins
the flinch. Spend the cancelled recovery as protection against another
flinch while the animal makes a fresh choice. The [ford test](../../../crates/sim/tests/bred_world.rs)
checks the full new warning under pressure and compares standing with
jumping on the same tell.

With the combat change isolated from the new motion, all five attempts
began at frame 1790, world `4db2ac2d171b78e9`. In `4 step` and `4 once` the
Recruit punished the rush at +67 and +98. At +129 the third thrust stopped
the first stomp for 22 frames. A fresh warning began at +153. The fourth
thrust landed at +160 but did not stop the hoof. Circling let the Recruit
avoid the impact at +195 and punish at +208. Staying put cost 122 HP there
and again at +319. Compare those moments in the running client.

| Ford response | Frames | HP lost |
| --- | ---: | ---: |
| Rush | 369 | 212 |
| Step once | 392 | 244 |
| Step each time | 400 | 0 |
| Roll | 433 | 0 |
| Withdraw 17.5 m | 240 | 0 |

Keep the spitter and den guard as a separate comparison.
In a trial at frame 4082, world `504c3fae293c662a`, giving
the same protection to interrupted belly flops, repeated flops between spit
hits cost the circling Recruit 838 HP instead of 120. With the spitter
cleared in the original `7 clear` tape the guard still completes a flop,
warning at 4144, active at 4195 and landing at 4211.

## Earlier crossing comparison, 2026-12-31

In a240da5e0, the six-legged ford hunter charged from shallow water onto the
bank but kept its starting depth. During recovery its barrel was buried
and the feet rose 1.4 m in one frame at the end. [Settle the body](../../../crates/sim/src/breed/actor.rs)
using water and floor at the same point under the moving pose. [The long
walk](../../../crates/sim/tests/underfall_land.rs) checks the whole rush
including the recovery on dry land and a dodge from the same warning.

With that correction, these attempts all started from the wagon. Each cell
gives **frames from first warning to kill / HP lost** at 60 frames per second.
These are scripted comparisons for retuning, without a player skill estimate.

| Opponent | Rush | Step | Roll |
| --- | ---: | ---: | ---: |
| 4, ford | 360 / 90 | 363 / 0 | 428 / 0 |
| 7, den with spitter alive | 515 / 440 | 516 / 120 | 788 / 220 |
| 22, armoured swimmer | 325 / 33 | 362 / 0 | 324 / 0 |
| 23, far shore | 485 / 170 | 389 / 29 | 458 / 29 |

At the ford the straight approach took the rush at +44. Stepping let the
spear land at +67, during recovery. Backing out for four seconds cost no
health and opened 17.5 m. At the den the straight approach took the rush,
seven spits and a belly flop. Clearing the spitter took 230 frames and 20 HP.
The scavenging guard hesitated over the carcass. Closing on it and stepping
around its belly flop took another 410 fighting frames with no damage.

Both far bank guards open with a stone cast. In the straight approach
the swimmer curled after three spear hits. The larger shore hunter rushed
past the Recruit and caught the return with two tail trips.

## Whose hit was it?

In the den comparison at `2a198c1b1` an independent viewer mistook the
spitter's hits for the guard's. The old trail narrowed to a line when the
shot ran horizontally across the camera. A bead now gathers on the lifting
jaw. The [flight record](../../../crates/view/src/spoor.rs) joins overlapping
segments and puts a splash on the near edge of the hunter's body on fresh
contact. The [strand](../../../crates/game/src/spoor.rs) keeps its width
across the view and a round leading drop when seen head-on. Check the
[quick eye](../../../crates/eye/src/marks.rs) for the same mouth and shot
on a single tick. A snapshot cannot show the fading strand.

Repeat `7 step` and watch the little animal by the wheel, then the guard.
In the reference tape the mouth fills at 3829–3843, the spit travels at
3844–3848 and the hunter takes 20 at 3847, 3899 and 3950. Check at speed
and at 3846, 3849 and 3897 from the player's camera. Can a viewer tell
where the damage came from while watching the big animal? Compare `7 clear`
without that pressure. The [test](../../../crates/view/tests/spoor.rs)
covers the jaw, consecutive intervals and a single splash per struck player.

## Keep the water behind the fight

In the den after clearing the spitter, the camera turns toward the river.
At frame 4212 the lake glints could fill more of the screen than a raised
foot. Their bright cores reached 55 by 17 pixels in the upper left of
the water at 800 by 450. The [shader](../../../crates/game/src/light.wgsl)
bounds their projected size and fades them at the bank.

Record `7 clear` from the ordinary game camera at `SHOT_WIDTH=800`,
`SHOT_REC=4044,4260,3`, with `SHOT_OUT=/tmp/guard/f`. On a machine with
Pillow, NumPy and SciPy, run
`python3 scripts/check-crossing-glints.py /tmp/guard`. This checks connected
bright patches against the old view in six frames. Review the motion as well.
If the route or light changes, inspect the crop before using the numbers.

## Read the ground and the source

At `5b2c640b0` a fresh viewer of the crossing mistook the small animal's
spit for fire from the guard. They saw the raised leg at the ford but
couldn't tell why the player took a hit well to its side. Watch the runs
at normal speed and then examine these ticks. Tapes saved from either
exchange example hold the final aim with no buttons for one second after
a kill. Keep watching for the other animal. Scoring ends on the kill.

- At the ford, compare `4 once` and `4 step` at 1985. The hoof landed
  beside the Recruit. Grass hid the fracture. A gold hoop appeared by
  the head. The [ground response](../../../crates/game/src/spoor.rs)
  now lifts ragged cut faces as far as the actual blow travels, with the
  height bounded by the low wave. The edges settle before the loose dirt.
  Keep a normal hit reaction to the descending limb. Only the last tick
  of the blow belongs to the ground. A hunter who kept circling cleared it.
- At the den, compare `7 step` with `7 clear`. Look left of the large
  animal. The little one draws beads into its mouth before it fires.
  The launch leaves a fan of drops behind as the wet strand runs to the
  target. [Check the first segment](../../../crates/view/tests/spoor.rs)
  for 13 ticks, including the splash, and check that a gap in the flight
  never invents another launch. Keep the shot behind solid bodies.

## The guard’s post

At the second ford, U07 wakes and returns to its post at (48, 394) m.
[`homes::home`](../../../crates/sim/src/breed/homes.rs) sets that post and the
centre of its pursuit. The den lies between the paths at (55, 388) m.
[`marks_of`](../../../crates/sim/src/breed/marks.rs) sets the mouth back
two metres from `homes::den`, within the half of the leash where the guard
fights hardest. [Check both positions](../../../crates/sim/tests/marks.rs)
when changing the ford.

**Return to the post, 2026-12-31.** In the [watched return](../../../crates/sim/tests/no_pops.rs)
on `427433e1b`, the dry spot eight metres east was inside a cairn. The
guard also wedged 8.83 m from home when started clear of rock at the
mouth facing south. [Stop placement](../../../crates/sim/src/underfall/stops.rs)
leaves 2.5 m either side of the path from post to mouth. This drops one
cairn at (55.07, 393.99) and retains the other 13 [stops](../../../crates/sim/tests/underfall_stops.rs).
The widest gap to a stop is 54.8 m. Using the den centre loses the
southern cairn too and leaves a 74.8 m gap.

Repeat the watched return at the mouth and two, four, six and eight
metres either side of the post, facing as at rest and along both axes
in each direction. All 45 returned. For forced starts check the
[body and limbs](../../../crates/sim/tests/in_the_rock.rs) first. At
(48, 386) facing +z, a leg started 88 cm inside the southern cairn and
the guard stayed stuck in both versions.

Both `7 step` and `7 clear` replayed exactly. Re-record `22 step` for
the new checksum. U07 turns differently at 4275. Excluding its live
record, all 4,588 checksums matched. The six spear contacts held.

## Skill-graded crossing, Recruit (2027-01-02, fights lead)

`bredfight --kind 4,7,17,22,23 --by beginner|normal|expert --novice --repeats 8`
fights the crossing as the Recruit (spear, no class; `--novice` now sets the
class, it used to do nothing with a class given). Wins of 8 (mean win time):
ford 4: 0 / 8 / 8 (beginner loses all, in 58 s; normal 37 s, 341 HP lost);
den 7: 7 / 8 / 8 (86 / 32 / 40 s); spitter 17: 8 / 8 / 8 (55 / 19 / 20 s);
swimmer 22: 8 / 8 / 8 (49 / 20 / 22 s); far shore 23: 1 / 8 / 8 (67 / 34 / 36 s).
The scripted policies above are perfect pilots (5-13 s, cannot lose); these graded
pilots take 20-40 s and a beginner loses at the ford and far shore. Tune against
these, not the scripts. Summaries of many runs: pipe through a parser of the
`WON/LOST` and `openings used` lines (no opening count for Underfall kinds).
