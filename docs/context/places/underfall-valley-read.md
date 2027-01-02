# Reading the Underfall from the road, the breach and the climb

Scope: how the valley, the breach and the climb read to a player. Up: [the Underfall](underfall.md). Moved out of that page on 2027-01-02 to keep it under its line limit; the text is unchanged.


The river enters from the north and spills into the old fall. Keep both fords
and the wet shelf. South of the fall the cart follows **dry** flood deposits.
A broad root saddle buried the approach to the shelf in a relief study.
Overlapping banks leave room to see the great fork and choose a crossing
([level design](../../design/level-design.md) L1–4, L9–10).

* Shape the land in [BANKS](../../../crates/sim/src/underfall/bowl.rs).
  Check the banks in grey without props from the cart, then with the trees
  and mist from the player's height. Keep the animal ground clear, the lure
  legible against quiet turf and the southern spurs behind the breach.
  [Bowl ground](../../../crates/game/src/bowl_ground.rs) carries the old
  gravel bars and shade. Reeds need actual water under them.
* Changing the banks can move the ground under the edge returns. After
  `393e681b9`, eleven of the 28 stretches in `RING` returned a hunter to
  steep ground. Another point overlapped a rock at (−380, 543). Recheck [all landings](../../../crates/sim/tests/bowl_edge.rs)
  whenever the land changes. Keep the boundary beyond the crest. Move the
  return points to dry, level turf with a clear walk back into the bowl.
* Keep fixed trunks in TREES and roots on the rising back in COPSE. The
  [moving plates](../../../crates/sim/src/heave/scenery.rs) decide which
  trunks strike and become logs. Never leave a fixed copy in their place.
  Ordinary play inherits the settled grove. Exercise a stopped and a full
  pass in [the bowl tests](../../../crates/sim/tests/bowl.rs), then watch
  the same groups fall in the hunt and find them again from the climb.
