# The top of the climb, drawn (round 15, Look)

Novice, Xvfb 1280x760, lavapipe, release. `*_before.jpg` is the branch before
this work, **without the Shelf's round 1** (`l_rock_before.jpg` is the line at
f889a3af); `*_after.jpg` is this work with the line merged, so the peg, the
Tumble and the stair show only after. `b_down`, `c_mountain`, `f_trees`,
`i_newhole` and `k_stair_foot` were not retaken after the last changes (the
ground's own mesh, the hanging blades taken out): nothing in them shows
either. The two
`j_`/`k_` spots are the Shelf lead's; their befores are
`../../shelf-r2/shots/exit.png` and `stair_foot.png`.

`DEMO=0 SHOT_IDLE=<png> SHOT_IDLE_EXTRA=200 SHOT_AT=x,z,y SHOT_FACE=deg
SHOT_YAW=radians SHOT_PITCH=p game --underfall --novice`

| picture | x,z,y | face | pitch |
| --- | --- | --- | --- |
| a_exit | -24,574,190.2 | 196 | -0.12 |
| b_down | -11.2,536.2,191.6 | 85 | -0.95 |
| c_mountain | -33.5,572,190.2 | 184 | 0.03 |
| d_spur | -11.2,536.2,191.6 | 186 | -0.05 |
| e_first | the spawn (no SHOT_ settings) | | |
| f_trees | -45,548,190.2 | 218 | -0.02 |
| g_edge | -40,547,190.2 | -10 | -0.38 |
| h_below | 6,470,0 | 100 | 1.0 |
| i_newhole | -34,108,190.2 | 270 | -0.3 |
| j_shelf_exit | -24,574,190.2 | 178 | -0.03 |
| k_stair_foot | -316,548,190.2 | 181 | 0.22 |
| l_rock | -27.6,561,190.2 | 55 | -0.35 |

## What changed

- **The drawn edge.** The lid's top is drawn from the same boxes it is solid
  from (`forms::summit::Top`): no drawn ground over air, none missing more than
  30 cm in from an edge, at both holes (tested). The rent inside the roof's
  infill is now drawn.
- **The ground** is turf, dry turf, gravel and rock, worn by the rim and the
  walk, with tufts and pebbles. It was washed out because the whole top took
  the haze of the first look from the cave floor (about half horizon colour).
- **Trees** by the walk and the new hole are smaller ragged pines, kept out of
  the line from the exit and the spur to the mountain and off the Shelf's
  solids.
- **The mountain** is one mesh a horn: ridges, gullies, shoulders, nothing
  level. It reads `sim::shelf::peak::PEAK`.
- **Boulders and spur** are faceted rock in the mountain's colour.
- **What stands on the lid is a mesh of its own** (`summit::OnTheLid`), drawn
  only when the camera is over the lid's underside (135 m): the lid is never
  culled from the cave. The broken lip at the holes and a dark backing just
  under the ground by them stay in the lid's body, or the sky shows through a
  slit in the throat from below.

## The first class rock (`l_rock`)

The drop beside `summit::BROKEN[0]` is drawn where it is solid and reads as an
edge from the fighter's camera: a broken lip, the dark face under it, the
stones below. No paler rim was added.

## Cost

Line (f889a3af) against this branch, lavapipe, `--profile`, two runs each,
alternating, other workers' builds and runs on the same four cores. Measured at
1435a9c7; after it only the lip and backing moved into the lid's body.

| spot | frame, ms | vertices | triangles | mesh memory, MB |
| --- | --- | --- | --- | --- |
| spawn | 393, 414 -> 369, 374 | 1.29 M -> 1.21 M | 1.22 M -> 1.17 M | 133.8 -> 147.9 |
| a_exit | 231, 243 -> 246, 257 | 0.64 M -> 0.96 M | 0.57 M -> 0.74 M | 145.0 -> 159.1 |
| h_below | 230, 208 -> 218, 203 | 0.54 M -> 0.45 M | 0.39 M -> 0.34 M | 169.5 -> 183.6 |

The last binary at the spawn: 1.18 M vertices, 1.14 M triangles, 148.0 MB.

First view built whole at the spawn, five runs each: median 1603 -> 1908 ms
(+0.3 s; before 1551 to 1685, after 1883 to 2392). At the other two spots,
about +0.2 s. With the top in the lid's body it had been 1.76 M vertices at the
spawn (+36 %) and up to +1.1 s.

## Still wrong, picture by picture

- **a_exit:** the lilac slab on the left edge is the lit lip crystal
  (`course::lip_crystals()[0]`, 36 m, 8 m from the exit); not this job. The
  edge is stair-stepped, in square blocks. The ground near the feet is soft.
  The peg and the Tumble are the old tan smears (not this job) and hide part
  of the mountain.
- **b_down:** the pit's walls are flat blue slabs and the climb's stones flat
  discs (not this job). Little of the lid shows.
- **c_mountain:** the Tumble and the peg stand in front of the mountain. One
  boulder fills the left.
- **d_spur:** the throat beds under the far rim are pale flat pink slabs.
- **e_first:** as the line: 2317 of 972,800 pixels differ from the line's
  binary at 2 % fuzz, the fall's own movement.
- **f_trees:** pines are flat-shaded cut shapes and one tone of green; far rows
  are spiky and regular. The ground is banded with distance.
- **g_edge:** the big leaning green column is the dark twin spire
  (`lip_crystals()[1]`), drawn as a stem; not changed. Its foot hangs over the
  rim. The square blocks of the edge show plainly.
- **h_below:** the lip is bare. The old pale fringe of canopy round the hole is
  gone; the hole reads a little plainer, not worse to my eye
  (`h_below_before.jpg` against `h_below_after.jpg`).
- **i_newhole:** the ground is one flat green with a hard-edged bare band; the
  pines repeat; the far wall of the hole is a row of like columns.
- **j_shelf_exit:** the lid plate, the trees and the mountain's gaps are fixed.
  The lilac slab is not. A few faint ink dashes on the lip's lower row. The
  mountain is small behind the Tumble.
- **k_stair_foot:** no stacked cones or dark gaps, and the slabs hang clear of
  the rock. Close up it is a smooth faceted dome, pinkish, with very large flat
  triangles at the foot: partly fixed only.
- **l_rock:** the green twin spire and the lilac crystal crowd the view; the
  edge is square-stepped; the stones below are flat discs (not this job). The
  class list covers the right third.

## For the solids' owners

The edge is square because the collision is: `layout::lid` and `roof::infill`
cut in 5 m slices with whole-metre ends. A torn-looking edge needs finer
slices round `rent::FALL_HOLE` and the new hole, or turned solids along them.

## Other arenas

Waterfall (render frame 150): before/before 0 pixels differ, before/after 0.
Pinewood: before/before 3078, before/after 2978 and 100. Before is the line.
