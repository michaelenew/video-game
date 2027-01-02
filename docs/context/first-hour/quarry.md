# The Underfall ambush

[Owner direction](../intent/intro-review.md#play-the-predator-first--owner-decision-2026-12-29) · [Creature design](../../world/creatures/quarry/design.md) · [Ground](ground-break.md) · [Sound](../sound.md)

The hunter sees small feeding movements at the end of a much heavier wake.
Is it safe to approach? The returning hunter can recognise the mismatch,
provoke the animal from a distance or draw the eruption and step clear.
Let motion, traces and sound carry that information. Keep the species and
the trap out of HUD text.

## Live hunt

- Start with `cargo run --release -p game -- --ambush 24`. This is the upper
  bowl at the same clearing as the cart fight. Metres are measured from the
  initial root and clamped to 1–40. The normal starting distance gives a few
  metres of unseen approach before the tip surfaces. Try 40 for a longer trail.
  The [constructor](../../../crates/sim/src/state/bred.rs) seats only the hunters
  requested. No crew, director, cart, dialogue, other monsters or forced target.
- [The tail](../../../crates/sim/src/breed/quarry.rs) stalks underground and
  offers a low, twitching tip. The exposed plates belong to the same continuous
  body as the weapon. Their actual hit volumes, health and damage persist.
  The tip tugs twice and rests, swaying to either side over three seconds.
  Wait and it keeps fishing. Retreat beyond its reach plus 8 m and it withdraws,
  swims after the hunters and tries again.
- Closing onto the ground that will break (3.9 m from the root at default tuning)
  or striking the exposed plates spoils the lure. It withdraws the tip and
  commits to that patch of ground. The eruption gives one second to get out.
  It does not pull the explosion along after a dodging player. Now the whole
  tail comes out. The existing sweeps, slams, openings and dives run under
  the animal's own control. Each later dive lets it fish again.
- The spare flag byte on the first plate record stores the ambush distance.
  Zero preserves discovered hunts. The convoy uses 255 so retry logic cannot
  mistake its approach for a solo hunt. Older bowl recordings can still play
  if their full start checksum matches the discovered quarry. The [replay start](../../../crates/sim/src/replay.rs)
  stores the actual distance, random state and classes in `scene=ambush-…`.
  Only a fresh hunt is a recording start. A retry retains the clearing and range.

## Reading the tip from the player's camera

At 34 m the first Reaver recording exposed a blunt dark octagon instead
of believable bait. At tick 280 the hunter was nearly looking straight
into the end of the last segment. The [terminal scute](../../../crates/game/src/quarry/tip.rs)
now carries two ochre slashes, low digging hooks and paired folding scales.
The false head belongs to the same tail in every hunt, warning, eruption
and sweep. It goes with the last plate when that armour is stripped.
The two scales hinge at the final joint. Their opening follows the bend
and extension of the real body, without a separate animation clock.

Check the silhouettes on approach, at the moment of provocation and on the
raised tail. The warm slashes repeat on the side scales. They should suggest
a small armoured animal without glowing or signalling a weak spot. They add
no targets or damage. In a 765-tick replay check each mesh remained attached
through the submerged fold, emergence and slam. The [geometry test](../../../crates/game/src/quarry/tip.rs)
checks normal vectors and attachment at three lengths. The most compressed
fold is only 6 cm long. A fixed offset from the end could detach a scale there.

## Hunter and replay checks

The [hunter](../../../crates/hunt/src/quarry.rs) moves toward actual exposed
collision volumes seen a reaction ago. The old plan waited 18 m away forever
if a class had no attack in range. A hunter who can reach the bait may attack
before closing. Run `cargo run --release -p hunt --bin quarryfight -- --ambush --fights 4`.
Keep `--line` and `--swapped` for the older trials. Add `--crew 2` for two hunters.

Observed in the [input tests](../../../crates/sim/tests/quarry_ambush.rs)
and a 34 m Reaver recording made on 2026-12-29:

- After seven seconds of watching, the animal was still offering only its tip.
  A Dual Mage walking partway and firing once triggered it from outside 5 m.
  A fighter who retreated without taking the bait made it pursue underground
  and offer the tip again. A second hunter could spring it with the first still.
- A Reaver who walked into the trap and stopped was struck. Starting back after
  15 ticks escaped the committed eruption. The input tape replayed identically.
  In the separate 34 m take with a backward dodge, the lure started at tick 78,
  the trap closed at 318, the eruption at 378 missed, the sweep at 517 cost
  130 health and the slam at 699 cost 180. Both original Story tapes still
  matched their checksums, including the cart and Recruit falling into the pit.

The [hunter report](../../../crates/hunt/src/bin/quarryfight.rs) on 2026-12-29
ran 80 fights, four approaches per class and skill at 14, 20, 28 and 36 m
on seed zero. Each row below has four attempts per skill. Damage dealt
is a mean from the normal bot against a 4,500-health animal. Full plan time
is the mean in seconds, capped at 180.

| Class | Normal wins | Damage dealt | Full plan wins | Full plan time |
| --- | ---: | ---: | ---: | ---: |
| Champion | 1 | 3,688 | 4 | 65 |
| Shadow Reaver | 0 | 2,966 | 4 | 96 |
| Elementalist | 3 | 4,384 | 4 | 42 |
| Blood mage | 0 | 1,393 | 4 | 73 |
| Dual mage | 0 | 354 | 0 | 180 |

All four Dual mage full-plan attempts ran out of time. Extending the 14 m
attempt to 360 seconds produced a win in 234 seconds. Check access to plates,
the hunter's channel choices and the long recovery between chances before
adjusting damage. Normal bot success across all classes was 4/20. This is
one seed, one encounter and no evidence of human players' success rates.

## Reading an ambush tape

Run `cargo run --release -p view --example opening_read -- hunt.replay`.
The [ambush reader](../../../crates/view/examples/opening_read/ambush.rs)
uses the first hunter’s recorded look unless given `--track path.track`.
The eight-seat Story report still uses its own camera and Recruit. Both
paths check the replay checksum before reporting. A point in the 29° cone
with terrain clearance can be tiny, hidden by a body or hard to recognise.
Check the rendering and audio separately.

On the 34 m Reaver take, the tip endpoint entered view at tick 90, 19.7 m
away, and was in the estimate for all 228 above-ground lure ticks. The
hunter was 3.7 m from the root at commitment. The centre did not drift
during the warning. At tick 378 the dodging hunter was 9.4 m from it.
The sweep later caught the hunter. The slam landed at x −111, z 260.6,
4.0 m from the hunter. Ground impact and body contact are different events.

Controlled replays of the same approach, re-recorded and checked through
tick 406, show what the dodge alone cannot tell us.

- Releasing all buttons from commitment left the hunter 3.7 m from the
  eruption and cost 200 health.
- Removing only Shift while backing away left 8.9 m and cost no health.
  A dodge is optional with this lead time.
- Also turning away on ticks 131–160 of the stationary control removed
  exactly 30 of the 228 sight samples.

## Can the hunter see the ground move?

The [game manual](../../../crates/manual/src/lib.rs) lists both the hunt and the visual check.
Use [check-wake.py](../../../scripts/check-wake.py) with Pillow and a native
build on a graphical display. The [34 m tape](../../world/playtests/ambush-34.replay)
is the same Shadow Reaver approach used above. Run from the repository root.
Choose a fresh output folder outside the repository for each build.

```sh
python3 scripts/check-wake.py /tmp/wake-new --render target/release/game
python3 scripts/check-wake.py /tmp/wake-new
```

The first command captures ticks 4–80 at four-tick intervals with a fixed
800 × 450 overhead view, the default 58° field of view and no HUD. The
second reruns the check on the saved PNGs. Run with the previous binary
and a separate folder to compare builds. Keep compressed movies out of
this check. Use the raw frames with their original tick numbers.

The test counts pixels where any RGB channel changes by more than 32
from tick 4. It requires movement beside the road first, then near the
lure, while an adjacent patch stays quiet. In the same camera on software
Vulkan, the frozen mesh in 2c46430de changed zero pixels across the wake
at ticks 20, 40, 60 and 80. With the mesh fix in bf5912bb5 the counts
were 395, 741, 961 and 1,224. The control stayed at zero. A change to the
camera, lighting or field of view can invalidate these regions. Inspect
the frames before adjusting thresholds. This only checks the approach.
Look at the full fight separately for tip clarity, the torn rim, persistent
sweep marks and cracks at the slam.

## What the two views showed

The 34 m Reaver tape was watched again through the player camera and a
fixed overhead camera. The same tip now reads as a small, low animal at
tick 308. It disappears before the eruption. Grass fills the low camera
during the upswing and the highest part of the slam goes out of frame.
Check that a player can follow the next strike without aiming into the ground.

Overhead, the raised trail connects the road to the bait. The root tears a
dark rim, the sweep leaves separate divots where plates hit and the last
slam leaves splits after the dust ring goes. These are visible scars. They
do not change pathfinding. The moving soil may give too much away from a
high vantage. Try the encounter blind from the road before staging the
hunters. Ask what they think is feeding, what they expect to happen if they
close and where they would stand on a second attempt. A scripted win cannot
answer those questions.

## The convoy takes the bait

[Story](intro-scene.md) uses the same ambush. The [crew](../../../crates/sim/src/scene.rs)
respond to visible movement. The gunners put down the cart and deploy. The
Reaver closes on the twitching tip while the rest watch. The animal decides
when to strike, whom to attack and where to erupt. Never cue that response
from a film timestamp, teleport the bait or substitute a second creature.

In the [recording](../../world/intro/scene/bowl.replay) the lure surfaces at
tick 61. The Reaver moves at 86, draws the eruption warning at 330 and dodges
back. Withhold her approach and the trap waits. Hold still after committing
and the same attack takes 200 health. She gets caught on the first roll for
290. At 1009 Dace clashes while the Reaver jumps. Each saves 130 health.
She draws the second slam away, then circles the roll, saving 180 and 290.
The Vise holds at 1601. Both irons take hold and the animal runs at 1902.

The [bowl controls](../../../crates/sim/tests/bowl_intro.rs) change ordinary
inputs, never actor states. Omit just the Recruit's lash at 1844 and a taut
line throws the Recruit at 2471. They land off the deck at 2495. The lashed
Recruit is still aboard. Both outcomes precede the roof breaking at 3266.
At 3411 the second drum is just out of reach. One additional cut by Dace
saves the cart in the control. In Story the cart enters the pit at 4088. [Follow the surviving line over the lip](ground-break.md#the-surviving-cable).
Re-run with `./scripts/cargo.sh test --release -p sim --test bowl_intro -- --nocapture`.
Use `BOWL_TAPE` to save the inputs when retaking. Recheck the actual
[track](../../world/intro/scene/bowl.track), including the approach, clash,
irons and release. Later beats can move by different amounts.

## Drawing the third slam off the prow

The old menu recording sent the second gunner dodging across the deck while the animal still tracked him. The tip passed 16 cm inside the gunwale. The [gunner](../../../crates/sim/src/scene.rs) now runs diagonally off the side while targeted, five parts forward to two outward. Once the animal commits he dodges and jumps. The attack uses its ordinary aim and timing.

The [bowl test](../../../crates/sim/tests/bowl_intro.rs) checks ticks 1451–1601. All body and plate boxes clear the [gunwale](../../../crates/sim/src/cart_shape.rs) by at least 1.28 m. The [crown and moving scales](../../../crates/game/src/quarry/tip.rs) have a separate allowance of 1.2 core diameters round the nose. Even that envelope clears by 17 cm. This fixes the recorded route. Other approaches can still lead a blow into the cart.

A steeper run also cleared the prow but split the irons across plates 10 and 12, changing the tow. With this route both bite plate 12 together. Check the missing lash and extra axe cut on every retake. A clearance fix can move the landing or stop a line being cut.

## Verification and remaining work

Run `./scripts/cargo.sh test --release -p sim --test quarry_ambush` for the [behaviour checks](../../../crates/sim/tests/quarry_ambush.rs). Review from the player camera. Can hunters distinguish the tip from movement underground? Does the earth give away scale too early? Is the escape readable?

A campaign return path, the whole animal beyond its fighting tail and tuning
across every class remain open. The High Plane rehearsal and `--quarry`
range still start with a discovered animal. The same animal is the Underfall pit's clock (2027-01-02): [`clock.rs`](../../../crates/sim/src/underfall/clock.rs) lays the unbaited `quarry::born` on a schedule; fairness numbers in [the test](../../../crates/sim/tests/underfall_pass_breaker.rs). A baited one in the pit would lift its roof. **A pass's back is real** (2027-01-02, owner: "a dagger on the pass breaker deals what it deals anywhere; the danger is what comes back"): while it crests, its plates are struck like any (`quarry::balls` with each plate's own floor), a fighter touching one takes `quarry_roll` (140) and is floored (shove `quarry::pass_shove`, run speed x thickness / fighter height = 60.7 m/s; thrown about 4.8 m), once a pass, none out of its lane (`clock::tend_the_pass_breaker` returns the blow); plates lie on the floor per plate (`quarry::pass_to` samples it, kept in the unused `was` stage, no new bytes); tracks are dry of deep water (`clock::dry`); the ground swells `quarry::LEAD` (20 m) ahead of the head and the plough is heard ahead of it from the pass's first frame. [Tests](../../../crates/sim/tests/underfall_pass_crest.rs).

The [preroll test](../../../crates/game/src/bowl_holes/breakage.rs) checks buried pressure at tick 60 and flying turf from the surfaced lure by tick 120. The previous recording was still underground at 120.

A blind viewer saw a worm hunt, hooks, chase and collapse. They lost the Recruit in the group at the mast, missed the line cutting and doubted the crew could stay so neatly grouped in free fall. Preserve the pursuit while making those actions legible.
