# Wood above the lake

[Underfall](../places/underfall.md#where-the-great-trunk-emerges) · [Owner review](../intent/quality-evidence.md) · [Sign-off](../coordinating.md#required-sign-off)

**In review, 2026-12-30.** The owner wants the branching giants of
[the world plan, §2g](../../design/plans/world-engagement.md) to be recognisable
after the climb. Judge continuity from normal play. The rejected surface shaft
looked like a tower, the road trees like garden ornaments. A player should
recognise a living landmark above the lake and want to walk up to it.

## Where to change it

- [The lake boughs](../../../crates/sim/src/underfall/root.rs) reach into the
  roof at 135 m. Each last row anchors a leader in
  [the bowl](../../../crates/sim/src/underfall/bowl.rs). Keep the leaders
  separate from the numbered breakable trees. They and the central shaft are
  solid wood, buried to 180 m. The four other lake shafts are beyond the crest.
- [The plant table](../../../crates/game/src/bowl_trees.rs) names the shaft
  with variant 4 and its leaders with 5 through 8, in bough order.
  [Bark](../../../crates/game/src/forms/bark.rs) shares the lake's plate
  pattern and folds the grain toward the elbows of
  [the crown](../../../crates/game/src/forms/growth/trees/daylight.rs).
  Keep the bark rows at 18 and 20 m above the buried shoulder fixed in height.
  A slanted break can otherwise pull the fluting into walking range.
  Check `daylight_bark_meets_the_solid_on_a_walk_around_it` on all five trunks.
  The low limbs let a person see which way the wood splits even when
  the upper crown is out of frame.
- In the groves keep the same crooks and tips through the distance swap.
  Test the budgets and the accessible face in
  [the forms](../../../crates/game/src/forms/growth/trees.rs) and clearance
  in [the bowl tests](../../../crates/sim/tests/bowl.rs).

## What to check before accepting

Use the [lake reference](../../world/trunk26/README.md) at the wake and at
`SHOT_AT=123,295,8 SHOT_YAW=0 SHOT_PITCH=.22`. Compare the last lift
and the rim at the unchanged player camera. Walk around (307, 295), tilt
up through the branches and follow a leader back toward the camp. Review
the distant saddle, ambush and tow at play speed. Look for detached crowns,
straight horizontal joints, repeated globes, unsupported branches, a visible
change of shape with distance, foliage concealing an actor, and breaks that
take the wrong tree. Repeat with independent observers before signing off.

### Wind and distance · 2026-12-30

[The streaming code](../../../crates/game/src/growth.rs) uses 32 m near
and 96 m far tiles in the bowl. Seed the swap from the same world
position in [the vertex stage](../../../crates/game/src/cover.wgsl).
A hash of the tile-local position gave the two forms different thresholds,
allowing a tree to disappear or double between 90 and 110 m.

Only the near trees and their see-through copies get a simulation clock.
The sign of vertex alpha marks flexible leaves and hanging moss. Restore
the absolute bounce gain for lighting. Keep wood and attachment points
still, fade out motion before the distance swap and inspect a replay at
rest and at speed. [The clock](../../../crates/game/src/cover.rs) must
notify Bevy when tags change, including on shadow casters. The branch
budgets are 86,000 vertices for the giant, 27,000 per leader, 800 near and
140 far per ordinary tree. Measure the complete scene at the lift and
during a swap with the camera near the trunk.
