# The climb's stones drawn as broken rock (Look, round 15)

`game::forms::stone`: a hung disc or slab is a broken outline, a flat top, a chipped rim and flat fracture faces to an
off-centre bottom. A top is one fracture edge to edge, off the middle, with a clean tone step across it; a large one
has a short branch, a small one a short crack or none; moss and damp are patches against the rim. Collision is
unchanged. Everything is drawn from the course's table.

**Edge.** Near, the drawn outline is never past the solid and at most 15 cm inside it (slabs 16 cm)
(`a_broken_edge_stays_by_the_solids_edge`). Far (no bites, fewer corners) a large disc is up to 30 cm inside, and
every stone has one pale 11 cm rim.

## Cost, like for like

Before is the line (f889a3af) drawing; after is this branch. Same source otherwise. `--profile --underfall --novice`,
`DEMO=0`, two runs each, alternating, 1280x760 on lavapipe, a shared machine. Median of `frame_time` readings after the
first five. Triangles and vertices are the last reading's invocations summed over all passes.

| Spot | Median frame, ms (run 1, run 2) | Vertices | Triangles | Mesh memory |
| --- | --- | --- | --- | --- |
| `a_up` before | 257.1, 254.9 | 1 282 227 | 1 253 475 | 152.5 MB |
| `a_up` after | 236.8, 254.9 | 1 281 717 | 1 236 902 | 151.9 MB |
| `e_down_top` before | 173.7, 178.3 | 1 809 720 | 1 790 551 | 146.9 MB |
| `e_down_top` after | 176.3, 174.3 | 1 808 085 | 1 757 608 | 146.4 MB |

Frame time differs by less than two runs of one binary do.

## Waterfall and Pinewood

`--arena pinewood --open` (Waterfall at `SHOT_AT=772,-4`), pixels of 972 800 that differ by more than 3.2 %:
Waterfall 5957 between two before-runs, 24 before to after; Pinewood 3151 and 2198.

## Pictures

Both sides from the two binaries above. `--underfall --novice`, `DEMO=0 SHOT_IDLE=<png> SHOT_IDLE_EXTRA=200`. The
small animal in some of them moves between runs.

| | SHOT_AT | SHOT_FACE | SHOT_YAW | SHOT_PITCH | Still wrong |
| --- | --- | --- | --- | --- | --- |
| `a_up` (up the line) | 3.5,552,24.1 | 156 | 2.72 | 0.22 | Far stones are small grey-tan chips of much one value: the rims find them, little else does. |
| `b_on` | -36.09,574.85,36.5 | -16 | -0.287 | 0.05 | The stone overhead is a flat dark disc of facets; undersides are one dull grey-green. The big slab underfoot is mostly plain. Moss patches have hard straight edges. |
| `c_down` | -27.47,549.62,110.5 | 72 | 1.27 | -0.6 | The crack and its branch are ruled straight lines, more cut than broken. The slab's underside is a few large plain faces. |
| `d_spur` (down the hole) | -10.9,536.5,192 | 90 | 1.57 | -1.0 | Round stones from above are still near circles (the solid is a circle and the edge may bite only 15 cm). The brown spur is not this work. |
| `e_down_top` | -16.59,569.39,187.4 | -110 | -2.0 | -0.85 | The small top underfoot is one plain tone with three patches. Cracks are barely seen at this distance; the pale sky washes the picture. |
| `f_side` | -34.57,572.29,50.9 | 208 | 3.63 | 0.1 | The sides are plainly triangles: low-polygon more than broken rock, no ledges or strata. |
| `g_second` (from the second stone) | -15.6,561.8,27.1 | 110 | 1.917 | 0.05 | **The next stone is still hard to pick out**: it and the two after it stack in one column behind the fighter, before and after. A layout matter, passed to Underfall. |
