# The relief party's camp (2026-12-26)

The things and marks are `crates/sim/src/underfall/campsite.rs`; the checks are
`crates/sim/tests/campsite.rs`. It stands where `summit::RISE[0..3]`'s three
north-western boulders were. Pictures are the recruit's own camera. Nobody is
drawn at the marks: that is Systems'.

| Picture | What it shows | Still wrong |
| --- | --- | --- |
| `climb_out.jpg` | The first step out, facing west (yaw 3.0): the rope frame either side, the camp ahead and left | The camp is left of centre, not filling the middle third, and small at 23 m. The fire does not read. Rope, rags, beam and path are not drawn |
| `captain.jpg` | From the captain's mark toward the fire | The row of five cannot be judged without people. The tents read as stacks of planks. A frame tree and the rope posts stand in the view |
| `rack.jpg` | The Champion's rack and, beyond, the stones and the table | The fire ring is scattered stones |
| `back_to_hole.jpg` | From behind the camp back toward the hole | The fire ring is faint |

**For the Look lead:** every row of `THINGS` with `solid: false` (rope, rags,
beam, embers, log, flame, ridge poles, path) is not drawn by anything yet.
Upright timber draws as a tree trunk or not at all, so posts are `Peat`.

**Drawn-only change in `crates/game`:** `bowl_trees::rim` no longer puts the
brink's pines and bushes within 26 m of the climb-out.

**Not done:** no second round of looking at it; no newcomer has walked it; the
animals were checked against their tables (the nearest ring is the near
grazer's, over 15 m west), not watched.
