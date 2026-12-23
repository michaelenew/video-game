# The top of the climb, drawn (round 15, Look)

Novice, Xvfb 1280x760, lavapipe, release. `*_before.jpg` is the branch before
this work, **without the Shelf's round 1**; `*_after.jpg` is this work with the
Shelf merged, so the peg, the Tumble and the stair show only after. The two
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

## Still wrong, picture by picture

- **a_exit:** the lilac slab on the left edge is the lit lip crystal
  (`course::lip_crystals()[0]`, 36 m, 8 m from the exit); not this job, not
  changed. The edge is stair-stepped, in square blocks. The hanging blades at
  lower right look like flat green strips. The ground near the feet is soft
  and smeared.
- **b_down:** the pit's walls are flat blue slabs and the climb's stones flat
  discs (not this job). Little of the lid shows.
- **c_mountain:** the Tumble and the peg now stand in front of the mountain,
  and are still the old tan smears (not this job). One boulder fills the left.
- **d_spur:** the fringe reads as a row of striped flags, the worst thing
  drawn here. The throat beds under the far rim are pale flat pink slabs.
- **e_first:** unchanged, as asked (689 of 972,800 pixels differ, at 2% fuzz).
- **f_trees:** pines are still flat-shaded cut shapes and one tone of green;
  far rows are spiky and regular. The ground is banded with distance.
- **g_edge:** the big leaning green column is the dark twin spire
  (`lip_crystals()[1]`), drawn as a stem; not changed. Its foot hangs over the
  rim. Fringe as in d_spur. The square blocks of the edge show plainly.
- **h_below:** the pale fringe of canopy that showed round the hole before is
  mostly gone; the hanging blades that replace it barely show from here.
- **i_newhole:** the ground is one flat green with a hard-edged bare band; the
  pines repeat; the far wall of the hole is a row of like columns.
- **j_shelf_exit:** the lid plate, the trees and the mountain's gaps are
  fixed. The lilac slab is not (see a_exit). The blades are large and bright
  at the bottom. The mountain is small behind the Tumble.
- **k_stair_foot:** no stacked cones or dark gaps now, and the slabs hang clear
  of the rock. Close up it is a smooth faceted dome, pinkish, with very large
  flat triangles at the foot: partly fixed only. The slabs and plaque are the
  Shelf's and look as before.

## For the solids' owners

The edge is square because the collision is: `layout::lid` and `roof::infill`
cut in 5 m slices with whole-metre ends. A torn-looking edge needs finer
slices round `rent::FALL_HOLE` and the new hole, or turned solids along them.

## Not done

Frame cost was not measured (the only before binary lacks the Shelf, so a
comparison would not be like for like). The fringe wants redoing.

Waterfall (render frame 150): before/before 0 pixels differ, before/after 0.
Pinewood: before/before 3401, before/after 4335. Both after pictures were
taken before the Shelf merge and the last drawing changes, all of which are
Underfall-only.
