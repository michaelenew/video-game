# Repeating the fight

Back to [the first hunt](first-hunt.md#repeating-the-exchange).
The way back to the hunt matters too. Keep a Story test with a real loss.

Run `./scripts/cargo.sh run --release -p hunt --example harrow_exchange`.
The [rig](../../../crates/hunt/examples/harrow_exchange.rs) loads the same
arrival and walks over the saddle. Append `-- Champion pilot 1 /tmp/first.replay`
for a checked tape and a trace of every fight frame.

- Compare the delayed `pilot`, its `no-dodge` variant, direct `rush` attacks
  and a `learning` hunter who misses cues.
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
