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

## Crossing review, 2026-12-31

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
