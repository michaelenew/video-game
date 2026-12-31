# Repeating the fight

Back to [the first hunt](first-hunt.md#repeating-the-exchange).
[Three first visits](hunt-review.md) cover practice, approach and retreat.
The way back to the hunt matters too. Keep a Story test with a real loss.

Run `./scripts/cargo.sh run --release -p hunt --example harrow_exchange`.
The [rig](../../../crates/hunt/examples/harrow_exchange.rs) loads the same
arrival and walks over the saddle. Append `-- Champion pilot 1 /tmp/first.replay`
for a checked tape and a trace of every fight frame.

- Compare the delayed `pilot`, its `no-dodge` variant, direct `rush` attacks
  and a `learning` hunter who misses cues.
- Compare `--offset 2 --interval 10 ShadowReaver rush` with the same
  command ending in `pursue`. This extra trial delays aim by 15 frames,
  caps turning at one revolution per second and holds the camera pitch.
  The pursuit still knows the exact distance. Check it to distinguish
  passing by a leg through ordinary movement from perfect tracking.
- `counter` reads the lane after a reaction delay, steps aside and waits
  by its far end. It dodges toward a shoulder to stay within reach
  for a short opening. It only attacks after seeing recovery. Compare damage
  in openings, health lost and time to win. Hits can still arrive late.
- Elementalist `kite` backs away and plants pillars at 11–14 m without
  dodging or crossing the leash.

Trace frames are absolute. Add the first warning tick to each relative tell
and incoming hit. `incoming` records new quarry contact and health lost on that
frame. `other_loss` counts losses on frames without fresh contact, especially
on Dual Mage. `interrupted` counts staggered windups. `closest` and `gap`
measure horizontal distance to the moving body root via `world::stands`.
The stored position stays at the start of a charge until the move ends.
Inspect bones at the closest frame. Passing between the legs, dodging and
standing inside the ribs can all produce the same distance.

Compare the last windup pose, active motion, contact, player action and first
open frame at 60 Hz. A sidestep should beat the full charge, then a new
warning should precede any further hit. Check again at normal speed from the
player camera. Only a player can judge how engaging the fight is.

Watch the small hits in particular. A large number of ticks may obscure
the value of a single input. Judge advancement in a live view as well as
over an equal timed exchange.

### Comparing approaches

Use `--offset` before the class to move the saddle waypoint along the
map's z axis by a signed whole number of metres. The hunter walks from
camp via the same watcher. The new line can change both the angle and
the time of first contact as the herd feeds. Large offsets can miss the
pass or run into obstacles. Zero keeps the original route and output.

Run both sides with all five jobs. For a checked replay of one attempt
append `Champion rush 1 /tmp/rush.replay` after the offset value.

```sh
for metres in -8 8
do
    ./scripts/cargo.sh run --release -p hunt --example harrow_exchange -- --offset "$metres"
done
```

The seed controls the [hunter's choices](../../../crates/hunt/src/bred.rs).
It cannot vary the direct rush, which ignores the pilot. Use a different
approach to test whether a shortcut depends on a particular opening.

On 2026-12-30 with the simulation at `23f97630b` and pilot seed 1,
the same three jobs could rush to victory on all three approaches.
Each pair shows health left after **rush / pilot**.

| Job | −8 m | Centre | +8 m |
| --- | ---: | ---: | ---: |
| Champion | 492 / 906 | 103 / 684 | 240 / 654 |
| Shadow Reaver | 11 / 750 | 169 / 592 | 169 / 614 |
| Elementalist | fell / 1000 | fell / 1000 | fell / 1000 |
| Blood Mage | 731 / 1000 | 132 / 1000 | 636 / 922 |
| Dual Mage | fell / 1000 | fell / 1000 | fell / 990 |

The rushing Blood Mage took the opening charge on all three lines.
Both outside routes drew more tail sweeps and fewer rear slams than
the centre. Compare which attacks connect before tuning health. The
scripts track the quarry directly and cannot measure player success rates.

### Testing the plates

Check the phases in [first_hunt](../../../crates/sim/tests/first_hunt.rs)
and class throughput in [first_job](../../../crates/sim/tests/first_job.rs).
Use `FirstBraceShare` to test the cost of swinging through a warning.
Leave `FirstGuardShare` alone so the standing target stays comparable.

An early seed 1 comparison sampled the phase before each step. Changing
the braced share from 55% to 30% kept all five pilot victories. Mean
time from first warning to victory grew from 30.0 to 31.8 seconds.
Champion took 48 seconds instead of 32, while Elementalist won sooner.
Three rushes won at 55%. At 30% the rushing Champion fell with 21 quarry
health left. Shadow Reaver scraped through with 11 health and Blood Mage
won with 222. This was a probe before the minimum chip and muzzle changes.
Repeat on the current build and look for a reason to risk another swing.
One route and one seed tell us little about a player's actual odds.

### Watching the lane

The first charge commits past a nearby hunter. Its floor warning points to
the final driven pose, which can be short of the move's nominal range.
The near end must follow the body's acceleration. If the far end slides
back toward the quarry, a player at the tip sees safety while the horns
still advance. [The lane test](../../../crates/sim/tests/charge_lane.rs)
checks every active frame against the posed body. In motion also check that
the warning survives the slope and the dust and clears when the head stops.

## Seeing the charge from the side

Use the example above with `-- Champion side 1 /tmp/side.replay`. Compare
`-- Champion late 1 /tmp/late.replay` in the same build. These two short
takes start at the ordinary camp pitch and use fixed keyboard sequences
after the saddle. The first steps aside during the warning. The second
continues forward for another 79 frames. Each then turns in for the
same three cuts. They stop after the answer. Neither counts as a full
fight. Changing the approach road can require rewalking this sequence.

In the native game use `--replay /tmp/side.replay`. Check the paw lifting,
the space between horns and hunter on the pass, and the frill falling as
the animal skids. Compare the first contact and health loss in the late
take. Look also for a hunter or foreground grass obscuring the warning.

### A low head that can still be hit

Watch the near side through the whole recovery. A charging head should
drop with the shoulders. After a bite the muzzle is already low. A fixed
bow buried the horns, while clamping each joint separately crushed the
lower jaw. [Pose the neck](../../../crates/sim/src/breed/world/contact.rs)
according to where the attack left it. Fit the chain to the support plane
using the rotated corners as a group. The [hold check](../../../crates/view/tests/first_hunt_spent.rs)
covers each recovery on flat ground. Use the side approach above to inspect
the skinned muzzle against the real sloping meadow as well.

## What players tried at Harrowgate

In the [observed rig](../operations/observed.md) on `7666a906d`, two fresh
testers brought back reports that matched their terminal exchanges. These
were agents with the prose and picture tools. Neither report establishes
native timing or blind sign-off.

- The Reaver went to the teacher, followed water and found animals late
  (frame 33341). After a kill, bare Take named a practice quill 206 m away
  (35041). Keep bare interactions local even if a named search can refer to
  something remembered. This player wanted to watch the animals again.
- The Champion found the herd at frame 38592, fled, returned and took a
  stomp at 41202. They got away with 731 health. Keep the choice to
  withdraw and try another approach.
- A third report failed citation checking. Exclude it from these findings.

Two additional testers were **given the direction** to the herd. They used
the same build and ordinary controls. Their accounts help judge combat
separately from finding the place.

- The Elementalist won with 300 health at frame 4072. Missed fire on moving
  prey, caught smaller animals in the attack and wanted to retry with more
  deliberate spacing. The effect of raising stone on the prey was hard to
  tell. Check how the column, animal and timing of the impact read together.
- The Reaver won with 242 health at 2842. A late side dodge, step back in
  and plunge during the slam recovery (2531–2615) was the sequence worth
  doing again. A late roll against the stomp still took damage during the
  visible roll (2786). Compare the end of protection with the return to a
  planted pose. The tester could not attribute the last point of damage
  from the rig's score. They took the plate but reached the training teacher
  instead of finding the watcher. Verify the return by following the light.

The deliberate controller won five out of five class runs on this pass.
Only the Blood Mage won the same approach by rushing. A policy that
waited for openings but did little else lost as Champion, Reaver and Dual
Mage. Use these as comparisons when the ground or guard changes. A
scripted win cannot judge whether it was worth learning.

### Testing attack timing and apparent misses

Repeat the same approach and vary only the spacing between inputs.
For instance, use `-- --offset 0 --interval 14 ShadowReaver rush`.
The three-frame press repeats every 14 ticks instead of 18. Try 12, 14
through 22 and the even intervals from 24 through 30. Only the rush
uses this option. It follows the animal's root every tick and holds
forward until four metres away. It never chooses a dodge. A lunge can
still carry it past a foot. Look for a string of easy wins at adjacent
intervals, especially if the animal keeps offering the same opening.

In a single trace, a non-flat active melee volume against the living
animal reports `blade` and `extra`. The latter is how much radius
would have to be added before the simulation's posed parts accept the
blade, searched to one centimetre up to three metres. This diagnoses
apparent overlap in that snapshot. A zero gap alone says nothing about
a second hit on a swing already paid, immunity or damage dealt.

In the Champion late approach at 2a198c1b1 the camera puts the second
swing over the thigh. The shortfalls on 1390–93 are 41, 78, 87 and
87 cm. Looking back from `SHOT_EYE=-204,4.5,61,-206,1.8,56` shows the
blade passing in front. The third swing reaches the hind leg on 1418.

### The club on both sides

With `-- --offset 2 ShadowReaver rush`, check the first sweep against
the default approach. A one-way windup once passed the right hip while
still harmless. The hunter could keep attacking on that side through
both swings. The [quarry](../../../crates/sim/src/breed/strike.rs) now
winds back from the threatened hip, follows through it and keeps its
new facing. Aim stays locked. Compare the [paired
contacts](../../../crates/sim/tests/bred_contact.rs) at the hips and
the end of the lunge. A step to the shoulder should still escape.

With `-- --offset 8 ShadowReaver counter`, watch what happens after a
missed sweep. Following a metre off the club once kept both circling for
over half a minute. Trotting through the turn just widened the circle.
The quarry should turn to face a hunter who holds the pocket behind the
leg. A hunter moving back through the club's reach risks a fresh sweep
with its full warning. Check both sides in
[`chasing_the_club_after_a_sweep_exposes_the_hunter_again`](../../../crates/sim/tests/bred_contact.rs)
and compare a hunter who leaves the arc during the tell.

Compare `rush` and `pursue` at offsets +2 and +3 with 9–13 frames between
presses. Lunging under the club or the shake can leave a hunter beside
the folded shins. A step to the head should beat the kick. Check that
`counter` at +8 can still take the opening after the sweep.
