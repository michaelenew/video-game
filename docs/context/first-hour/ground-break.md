# Upper bowl ground break

Scope is the recorded quarry attack above the Underfall and the ground inherited by play.
The original film sold the surprise with apparently sound grass, turf splitting under
the blow, slabs pitching down and earth torn up behind the burrower. Keep those causes
visible in the game. Never mark the future opening with a brown patch, a cutaway or
text, and never just switch off a lid.

- The new hole and the waterfall are different. The waterfall stays open. Use the
  simulation's intact plug rows, the surrounding meadow's palette and the normal
  ground material right up to rupture. Keep the fresh lip and debris out of sight.
- Use the recorded tail. Where the moving solid actually crosses the surface, it
  should look like an enormous plough. Throw angular earth, roll up both banks and
  leave a dark, irregular track through turns, camera cuts and the handoff. A buried
  piece, empty air or a hole cannot churn fresh ground. No particles on a timer.
- The landing blow that starts the body's rise removes support. Break from that
  contact outwards, exposing side strata and the actual pit between moving pieces.
  Earth in flight falls under gravity. The falling debris is scenery and does not
  restore a platform, change a replay or add invisible walls.
- Judge the moving wide shot before and after the drum cut, the low view across
  the wake, the view into the pit, and the same ground after the cart falls.
  Check nearby actors, camera clearance and contact against gameplay and prose
  as well as screenshots. Keep sound tied to the same contact and breach.

Start with [the live roof](../../../crates/sim/src/underfall/bowl.rs),
[the quarry's core](../../../crates/sim/src/breed/quarry.rs) and
[the ground renderer](../../../crates/game/src/bowl_holes.rs).

## Implementation and checks

[Breakage](../../../crates/game/src/bowl_holes/breakage.rs) clips the grass to the
same unsupported spans used by the bowl renderer. A raw plug also covers permanent
ledges, which must stay after the fall. The world removes footing on the slam.
The fracture front moves across the falling blocks and ejects angular debris
over roughly 0.7 seconds. Throw more soil at the strike and less at the far
bank so the body stays readable. Keep the grass in small meadow facets even
on broad slabs. Gravity is the Oven's heave clod gravity.

Record the wake in the local simulation loop, including every shot pre-roll tick.
The two banks and dark centre are scenery on the original walkable ground.
A complete recording carries the wake into the playable pit. A fresh start,
a skip or a save load does not reconstruct unobserved contacts. Check with
`cargo test -p game bowl_holes::breakage` and watch the full recording on Story.

In `show_roof`, the fresh rim, falling slabs and loose earth each change visibility.
Keep their Bevy queries disjoint. The clod colour selection uses remainder to
support the workspace's Rust 1.85 minimum.
