# Lures, round 1 (the Underfall)

One row per idea. Ideators fill every column except the verdict; the lead fills the
verdict after the blind walks (keep / cut, and why). A cut row stays here, struck,
with its reason; the build is deleted.

| id | pull (and where it is seen from) | challenge | reward at once | where (x,z) | cost (boxes / bytes) | evidence (blind walks) | verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |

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
