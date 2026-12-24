# The great trunk as a tree (look20)

Shaft, buttress roots, boughs, the way's limbs, burl and shelves are all drawn
from `sim::underfall::root` (at c6e43518) by `crates/game/src/forms/bark.rs`.
The stopgap (`trunk_stopgap.rs`) and the old drum head are gone. Nothing in
`sim` was changed.

`--underfall --novice`, `SHOT_AT=x,z,y` / `SHOT_YAW` / `SHOT_PITCH`:

| picture | spot | what is still wrong |
| --- | --- | --- |
| `lake.jpg` | -20,590,8 / 2.93 / 0.22 | In the fog it is one pale tan: the dark foot and the colour by height hardly read. The fighter covers the foot, the head is cut off by the frame. The great root at the left is a black lump. |
| `shore.jpg` | -140,440,12 / 2.07 / 0.20 | Furrows are alike in weight over the middle of the shaft. The limbs are thin sticks at this range. Trees hide the roots' feet; the bare bay cannot be judged. |
| `wake.jpg` | -21,24,100 / 1.93 / 0.02 | Small: it reads as a tree but the bark does not. The hill hides the lower half. The two heads still meet the roof nearly flat. |
| `foot.jpg` | -147,617,8 / 2.92 / 0.38 | Taken after the merge of `claude/world-picture`. The left root's flank is nearly black with green smears, and a flat mass; moss is a soft wash. **The fighter is not in the picture**: it was before the merge, and is missing with the trunk single-sided too, so it is not the second winding; not looked into (the merge changed how swimming is drawn). |
| `root.jpg` | -175.4,633.5,30 / 3.05 / 0.12 | The worst picture. Large flat brown panels, no grain at a body's scale, moss a flat green carpet on the walked face. Nothing says wood up close. |
| `boughs.jpg` | -193,558,10 / 2.18 / 0.80 | The best of them. The small cracks are few; the ribbed head is faceted like rock. |
| the other pictures | | taken before the second winding was added, so the odd sliver of sky can show in them |
| `grey.jpg`, `grey_wake.jpg` | the shape alone, first pass | kept as the record of the shape step |
| `before_lake`, `before_shore`, `before_wake`, `before_foot` | the same spots at 7cd828cf, the tub this replaces (its solids are the old ones) | |

## Against the solids

**The shaft** (`the_great_shaft_is_drawn_where_it_is_solid`, passes): up to 66 m
at most 0.139 m outside its solid and 0.489 m inside.

**Roots and limbs are not within 0.15 m out / 0.5 m in everywhere**, and no
limit was changed. The solids are stepped by up to 0.65 m and a smooth face
cannot sit inside that everywhere. The full check is an `#[ignore]`d
measurement, `the_great_trunks_roots_against_their_solids`. Last run, points
over 0.3 m outside or over 0.8 m inside, metres along from the bark:

| piece | inside: from to | outside: from to (half of them) |
| --- | --- | --- |
| the long root | 10 to 88 | 12 to 98 (62 to 66: the cleft) |
| the far great root | 16 to 118 | 16 to 28 |
| the forked root | 26 to 86 | 22 to 30 |
| its fork | 4 to 44 | none |
| the west root | 28 to 74 | 26 to 32 |
| the small roots | 24 to 50 | 24 to 28 |
| the low limb | 10 to 66 | 4 to 50 |
| the crown limb | 4 to 88 | 0 to 64 |
| the fork | none | 6 to 12 |

Of 780,328 drawn points 3,840 are over 0.15 m outside (worst: over 1.6 m, 30
points on the long root at the cleft). Of 91,429 points on the solids' faces
6,083 are over 0.5 m from the drawing, 1,907 over 0.8 m, 454 over 1.2 m. **On
the limbs, where players walk, the rule therefore does not hold strictly.**

The boughs are drawn from `bough_at` with ribs cut in and the crease to the
shaft filled, both from 68 m up, out of reach. Their solids already stand up to
2.5 m off the smooth line.

## Cost

- Triangles: 87,760 before (the tub, look19/solid) to 198,384, one mesh, one
  draw.
- Building the mesh: 1.4 to 1.9 s on one core in release tests on a busy
  machine. It is built **once and kept** (`bark::stem`), so walking away and
  back costs only a copy. It is built when the streaming first draws the
  trunk: from the wake ledge start that is in the first view, behind the
  opening cover. It is not part of a loading step of its own, so a way into
  the place that first sees it in play would freeze once.
- Every face is drawn with both windings so that no sky shows through: 396,768
  triangles are sent, half of them culled. A patch over the holes, not a
  mend of the folds that made them.
- Frame time: not measured.
