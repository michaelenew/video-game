# Lures, round 1 (the Underfall)

One row per idea. Ideators fill every column except the verdict; the lead fills the
verdict after the blind walks (keep / cut, and why). A cut row stays here, struck,
with its reason; the build is deleted.

| id | pull (and where it is seen from) | challenge | reward at once | where (x,z) | cost (boxes / bytes) | evidence (blind walks) | verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |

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
