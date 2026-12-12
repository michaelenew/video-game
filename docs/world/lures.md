# Lures, round 1 (the Underfall)

One row per idea. Ideators fill every column except the verdict; the lead fills the
verdict after the blind walks (keep / cut, and why). A cut row stays here, struck,
with its reason; the build is deleted.

| id | pull (and where it is seen from) | challenge | reward at once | where (x,z) | cost (boxes / bytes) | evidence (blind walks) | verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |

## C

Ideator C (module `crates/sim/src/underfall/lures_c.rs`, tests `crates/sim/tests/lures_c.rs`
and `crates/play/tests/lures_c.rs`). Lean: out there, and the small finds between. One
chain: the cairn line leads out along the lake's east shore and over the far plain to the
pale snag; the stem stair is the near stem seen all the way; the jam is under the great
fall. Every reward is a stand-in (a crystal-shard cluster at the lure, nothing in the
game pays out): `lures_c::reached(x, z, y)` says a find is got, for the play tool to report.
Evidence cells are filled when the blind walks are handed back; verdicts are the lead's.

| id | pull (and where it is seen from) | challenge | reward at once | where (x,z) | cost (boxes / bytes) | evidence (blind walks) | verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C1 | **The cairn line**: eleven stacked-stone cairns, each 0.9 m taller than the last (3.5 m to 13 m), 65-105 m apart, wandering out from the east of the near shore, along the lake's east shore and across the far plain. Seen from the Lip as a line of pale ticks in the shallows (first cairn 320 m off); each is seen from the one before it (`each_cairn_is_seen_from_the_last`: 0 blocked legs). | Distance only, and the way: 1.1 km of wading and walking, 2.7 minutes by every mover. The challenge is going on to the next one. | A find at every foot (a different small thing each: shard, whistle, bowl, comb...), and the next cairn standing taller ahead: a reward every ninety metres, the answer to "no reward for exploration". | (150,300) to (48,1140) | 11 cairns (54 rounded tiers) and 11 finds (33 shards); about 87 solids, 4.2 KB of map data, none in the snapshot | All 11 finds reached by all 5 movers by `do goto` (2.7 min, `play/tests/lures_c.rs`); blind walks pending | |
| C2 | **The pale snag**: a bleached dead giant, 60 m tall with two dead arms, at the end of the line, on the far plain under the Shelf. Seen from the Lip as one pale vertical in the dark under the lid (60 m at 1.2 km: about 3 degrees), and from every cairn from the fifth on. | A ramp of fifteen rubble steps, a metre higher each and two metres of arc apart (a one-and-a-half-metre-wide line), that winds once round the trunk to its nest 15 m up. Falling off costs about 100 health at the top, the drop being past the free nine. | The nest hoard (a find) and the view back down the whole line of cairns to the lake and the Lip, and the lid's underside close above. | (30,1185) | 29 solids, 1.4 KB | Ramp hopped up and down by all 5 movers (`sim/tests/lures_c.rs`); `goto` cannot climb it; blind walks pending | |
| C3 | **The stem stair**: the fourth stem (230,1300), 46 m across at its foot, climbed round by six drums of rock, each 2.5 m higher than the last, to a ledge 15 m up where the stem goes on up 120 m more without you. Seen from the snag's nest and from the east shore. | Hops of 2.5 m up and 6 m round, six of them: climbed by every mover (`every_mover_climbs_and_comes_down`, which also hops back down), with a fall off the outside of 15 m for those who miss. | The ledge's cache (a find) and a sight up the stem to the lid, the up-there promised and half kept. | (230,1300) | 10 solids, 0.5 KB | Stair hopped up and down by all 5 movers; blind walks pending | |
| C4 | **The jam**: a heap of bleached trunks (twelve, three courses, 6.5 m over the lake floor) stacked at the foot of the great fall, 20 m in front of the water, in the deep part of the lake. Seen from the Lip as a pale heap under the white column (z 566, 540 m off). | Wading the deep water (3 m, walkable) and climbing three courses of 2 m logs. | A lodged shard on the top and the fall's whole height over your head. | (2,566) | 15 solids, 0.7 KB | Reached and left by all 5 movers by `goto` from the near shore; blind walks pending | |

What C found on the way, for the lead (not verdicts):

- **The 30 m pool is a trap for the movers' goto, and it is not a lure's.** A walk from the
  far plain toward the jam goes down into the pool (`y -26`, `(10, 645)`) and none of
  the five movers' `do goto` gets out ("no nearer the goal for 25s, best 552 m off"):
  the shortest line from out there to anywhere near crosses the pool (z 650-800, x -70..70),
  and the pool's rim is walkable down and not up. A player who walks into it is stuck
  exactly as the owner was by the falls. The no-traps flood test should catch it; C's
  play test reads it as `could not leave`.
- **`do goto` does not plan up.** The snag's ramp and the stem's stair are climbed in
  `sim`'s `tests/lures_c.rs` with `pilot::jump`; a tester who asks the tool to `goto` the
  nest gets the foot of the snag and a stuck report. Testers will have to jump the steps by
  hand (`raw w+jump`), which is what a player does.
- **Drawing reach.** `game/src/growth.rs` draws trees to 420 m and low growth to 130 m;
  how far the map's solids are drawn is the stream's (`game/src/stream.rs`). The first
  cairn is 320 m from the Lip, the snag 1.2 km: whether they are *seen* from the Lip is
  not known until the build is looked at. (If they are not, the line starts from the near
  shore and works as one cairn at a time.)
