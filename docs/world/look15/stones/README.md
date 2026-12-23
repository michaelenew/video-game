# The climb's stones drawn as broken rock (Look, round 15)

`game::forms::stone`: a hung disc or slab is a broken outline, a cracked flat top, a chipped rim of uneven depth and
flat fracture faces to an off-centre bottom. Collision is unchanged. Everything is drawn from the course's table.

**Edge.** The drawn outline is never past the solid and never more than 15 cm (slabs 16 cm) inside it near
(`a_broken_edge_stays_by_the_solids_edge`). Far (no bites, fewer corners) a large disc is up to 30 cm inside.
The top is flat at the solid's top; under its edge a round stone's side follows the solid's cone inward.

**Vertices** over every course and rubble stone: near 58768 -> 65360 (+11 %), far 16666 -> 23924 (+44 %; hung
stones 8484 -> 15818). **Frame cost was not measured.**

## Pictures

Same command before and after, 1280x760, `--underfall --novice`, `DEMO=0 SHOT_IDLE=<png> SHOT_IDLE_EXTRA=200`.
`before` is the line with round 14 (33581f9c's tree); `after` also has 05910612 merged (rounds 14 and 15; `FALLEN`
is unchanged, some scenery under `columns` and `spray` differs).

| | SHOT_AT | SHOT_FACE | SHOT_YAW | SHOT_PITCH | Still wrong |
| --- | --- | --- | --- | --- | --- |
| `a_up` (up the line) | 3.5,552,24.1 | 156 | 2.72 | 0.22 | Far stones are small grey-tan chips of much one value; the pale rim is thinner than before, so a far top is picked out less sharply. |
| `b_on` | -36.09,574.85,36.5 | -16 | -0.287 | 0.05 | Undersides are one dull grey-green; the stone overhead is a flat dark disc of facets. Round stones with a lump under them still read a little as cap and neck. The slab's main crack is a ruled straight-ish line. |
| `c_down` | -27.47,549.62,110.5 | 72 | 1.27 | -0.6 | The top's tone patches are soft gradients, not rock; cracks are thin and meet at one point. The broad slab's underside is two or three large plain faces. |
| `d_spur` (down the hole) | -10.9,536.5,192 | 90 | 1.57 | -1.0 | Round stones seen from above are still near circles (the solid is a circle and the edge may only bite 15 cm); several show the same spoked cracks. The brown spur is not this work. |
| `e_down_top` | -16.59,569.39,187.4 | -110 | -2.0 | -0.85 | The worst view: cracks meeting at a hub read as cut pies, the same motif stone after stone. The pale sky washes the picture. |
| `f_side` | -34.57,572.29,50.9 | 208 | 3.63 | 0.1 | The faces are plainly triangles: low-polygon more than broken rock, with no ledges or strata at this distance. |
| `g_second` (from the second stone) | -15.6,561.8,27.1 | 110 | 1.917 | 0.05 | **The next stone is still hard to pick out.** It and the two or three after it stack in one column behind the fighter, their rims one over another. This redraw does not fix it, before or after. |

Not done: waterfall and pinewood comparisons (every changed path is asked for only under `ArenaId::UNDERFALL`; not
verified by picture), frame timing.
