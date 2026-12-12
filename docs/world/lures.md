# Lures, round 1 (the Underfall)

One row per idea. Ideators fill every column except the verdict; the lead fills the
verdict after the blind walks (keep / cut, and why). A cut row stays here, struck,
with its reason; the build is deleted.

| id | pull (and where it is seen from) | challenge | reward at once | where (x,z) | cost (boxes / bytes) | evidence (blind walks) | verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |

## Round 1 -- all lures, hunted start

**Evidence, build 400b363.** Three of three blind testers (champion, bloodmage,
dualmage, each started with only `start underfall <class>`) went for the
brackenmaw, which is in view 90 m off at frame 0. They played 25-50 s, and none
looked up or mentioned any lure. Logs:
`/tmp/blind-logs/slot{1,2,3}-20261212T163552-*.log`. (The blood mage's log also
found a reed stalk that held it hanging 324 frames; see `tests/no_traps.rs`,
`no_solid_on_the_underfall_is_a_post_a_body_can_hang_from`.)

**The hunted start stays as one arm of every mix from now on**; the other arm is
a walk start (`start underfall_walk`, coming from the rig).

## A

Ideator A (branch `lures-a`, code `crates/sim/src/underfall/lures_a.rs`, tests
`crates/sim/tests/lures_a.rs`). Four pulls, all on the far shore, built to be
played together: the first two are on different stems, the third on the great
fall, and the fourth is a line of stones that joins the first to the second.
Every reward is a stand-in (a pale 2.6 m stub, `lures_a::reached(pos)` names
the one a body is on) plus the sight of the next pull; no lore, credit or
other reward exists in the world to use. Nothing is drawn specially: the
shapes are the stock `form_of` look of a round rock/sand box, a drift and a
vent (the vent is a faint column).

| id | pull (and where it is seen from) | challenge | reward at once | where (x,z) | cost (boxes / bytes) | evidence (blind walks) | verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 shelf stair | A pale spiral of fourteen bracket shelves climbing the north-east face of the nearest stem, the dark column at the lake's south-west corner; the Lip's rail and the way down, 620 m off, 13 degrees up | Fourteen 2.7 m jumps with a 1-2 m gap each, 35 m up, no catch ledge, the first in the knee-deep edge of the lake; every mover climbs it (`tests/lures_a.rs`) | The nest shelf at 37 m: the lake, the Lip and the great fall's gallery (A3) laid out below; stub cue `A1 nest` | stem (-250, 640); first step (-180, 706), nest (-276, 559) | 44 boxes (2112 B) | | |
| A2 the throat | A ring of five low stones (a mouth) at the foot of a slim stem, and a bracket stair winding down its face from a shelf 40 m up that is seen from the cairn road's end | An updraft at the ring's middle (drawn as a faint pale column, `a2_throat.jpg`) carries a body to the shelf, 3 m above its rim, and it is steered onto it; the way down is the bracket stair, eleven steps, the last an 8.5 m drop that costs nothing. Up by wind, down on foot | The shelf at 40 m, 570 m from the first stem and 1.2 km from the Lip: the whole far plain under the lid and the other stems; stub cue `A2 shelf` | stem (-340, 1210); throat (-301, 1140) | 46 boxes + 1 vent (2208 B + 1 vent) | | |
| A3 the bucket | A ledge stuck to the face of the great fall, 58 m up, a small pale shelf against the water, seen from the Lip as a notch on the fall's near face (550 m) | A round slab that waits ten seconds at the foot, rises fifteen, stays fifteen and comes back (a drift); step on, ride, step across a half metre to the gallery. Timing is the only difficulty | The gallery at the fall's face, 58 m up, in the spray, a view down the length of the lake to the Lip; stub cue `A3 gallery` | foot (7, 569), gallery (5, 579) | 4 boxes + 1 drift (192 B + 72 B) | | |
| A4 the cairn road | Eleven pale standing stones, 4-6 m tall, no two alike, about forty metres apart across the far plain from the foot of A1's stair to the throat of A2, wandering a few metres off a line; it starts at the foot of A1 | None: it is a trail, there to be followed across 400 m of bare plain | At its end, the ring of A2 and its updraft with the shelf above it: the next pull; stub cue `A4 last cairn` | (-208, 742) to (-290, 1115) | 33 boxes (1584 B) | | |

Total 127 boxes (6096 bytes of solids) + 1 drift + 1 vent. Costs and what
each does to the others are in the report that came with the branch.

Pictures (`docs/world/lures-a/`, Xvfb and lavapipe, `SHOT_IDLE_EXTRA=200`,
the camera on the Lip's spur at (-21, 24, 45) for the first two):
`first.jpg` (the true first frame), `a1_from_lip.jpg` (yaw 1.927 toward the
nearest stem: **the spiral is not legible from the Lip**, the stem is a dim
flat-topped mass in the haze and the pale brackets are lost in its shade),
`a3_from_lip.jpg` (toward the great fall: the gallery is not legible either,
the fall is), `a1_near.jpg` (from the lake's edge at (-120, 520): the lowest
brackets read as a row of pale lumps along the stem's foot), `a2_throat.jpg`
(from the cairn road's end at (-290, 1100) looking up: the updraft IS drawn,
a pale translucent column, with the shelf, its arm and the bracket stair
winding down the stem: this one reads), `a3_near.jpg` (from the lake at
(7, 540): the gallery's underside is an olive boulder stuck to the water).

## B

Ideator B (`crates/sim/src/underfall/lures_b.rs`, tests `crates/sim/tests/lures_b.rs`;
branch `lures-b`). Three pulls laid together, all stand-in shapes (rock lumps from
`crag::slices`, one water box the renderer draws as a fall, one drift). Every one is
walked in and out by every mover in `sim::class::MOVERS` (`lures_b.rs`). The "reached"
cue of each is `lures_b::reached(pos)` (bits of `lures_b::CUES`, ids below). Cost is the
whole module: 282 boxes (13.5 KB of `Solid`) and one drift (72 B), about 60 / 150 / 72
for B1 / B2 / B3; nothing in the snapshot, nothing per frame but the car's raising when
a fighter is near. **Nothing is added to the way down's edges** (a first B1 with a porch
over the first terrace broke `underfall_catch.rs` and `underfall_rocks.rs`, and was
moved out onto the plain).

| id | pull (and where it is seen from) | challenge | reward at once | where (x,z) | cost (boxes / bytes) | evidence (blind walks) | verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B1 | A knoll of rock on the plain east of the carcass with a white sheet, seven metres, pouring off its front; seen from the way down and the terraces, 40 to 90 m off. | Walk round the sheet's end to get behind it (it is a wall, 4.5 m across); to see where the water comes from, climb the knoll's east end: three rough steps of two to three metres. Cue `B1`, `B1.top`. | Behind: a gallery five metres high and six deep under the knoll's overhang, the way down and the herd seen through the sheet. Up: the spring's top, seven metres over the plain, flat, the lake and the carcass below. Stand-in only: no lore or prize exists to put there. | Spring (70, 102); sheet z 97; steps (83,105) (80,108) | 60 boxes, 2.9 KB | pending | |
| B2 | A 160 m spire of rock standing in the lake against the rent's east wall, with a car on it; the lid's whole edge, and far across the rent the notch of the great fall. Seen from the Lip as the tallest thing on the right of the rent. | Wade round the east shore, wait for the car (a 32 s cycle, 10 s of it at the quay), and ride 190 m. The lid's rim has no rail: a step off it is 190 m. | Standing on the lid at 190 m: the whole basin under the feet, the sky over the rent, and the great fall's brink in view across the rent, on foot along the rim (cue `B2.top`, `B2.rim` over the small fall, `B2.brink` over the great fall). The car comes back to take you down. | quay (108, 321); lid top (117, 190, 317); brink (0, 190, 592) | about 150 boxes, 7.2 KB, one drift | pending | |
| B3 | Five cairns leaving the Spring across the east shore, each in sight of the next, taller as they go (3, 4, 3, 4, 5 m); the last stands in the shallows at B2's quay. | Nothing but the walk: 230 m, about 35 s, the herd's bowl on the right and the lid's edge coming overhead. | Each cairn shows the next; the end is B2's spire, a thing to do. Cues `B3.1`..`B3.5`. | (84,140) (101,190) (121,240) (127,276) (112,297) | 72 boxes, 3.5 KB | pending | |

What each does to the others: B1 is the near answer to "the waterfall" (a fall you can
get behind and above, 70 m from the carcass) and its steps teach that falls have tops;
B3 leads from it, east; B2 pays at the end (its top is the first place from which the
great fall is a thing you can walk to). A tester who does B1, B3, B2 has been behind a
fall, across the east side of the basin and 190 m up.

Suffers from the engine lead's items: none met in the walks; no steep ground is
climbed (`tests/lures_b.rs`), and the lid's rim is flat and level. The camera in the
gallery and at the car's head is unjudged (no play). Natural shape: every rock is a
lump (`lures_b::blob`), but the knoll's overhang is a flat slab on a mass, and the
spire is eight-sided under its wobble: a Look pass should round both.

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
| C4 | ~~The jam: a heap of bleached trunks at the great fall's foot (2,566)~~ | | | (2,566) | | | **cut**: same spot as A3; cut by the lead before testing |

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
