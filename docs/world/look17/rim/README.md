# One wall round the fall's hole (round 17, Look)

Novice, Xvfb 1280x760, lavapipe, release. `*_before.jpg` is the torn solids
(`bbbb8488`, `2f23b858`) with the old throat, `*_after.jpg` this work, same
commands:

`ARENA_CHECKOUT=$PWD DEMO=0 SHOT_IDLE=<png> SHOT_IDLE_EXTRA=200 SHOT_AT=x,z,y
SHOT_FACE=deg SHOT_PITCH=p game --underfall --novice`

| picture | x,z,y | face | pitch |
| --- | --- | --- | --- |
| a_exit | -24,574,190.2 | 196 | -0.12 |
| g_edge | -40,547,190.2 | -10 | -0.38 |
| h_below | 6,470,0 | 100 | 1.0 |
| l_rock | -27.6,561.3,190.2 | 55 | -0.35 |
| m_below_west | -45,480,0 | 62 | 0.95 |
| n_north | 30,628,0 (`SHOT_YAW=3.3`) | 260 | 0.95 |
| o_notch | 31,551,190.2 | 100 | -0.55 |

## What changed (`forms::fallwall`; nothing in `crates/sim`)

- Round the fall's hole no box draws a throat face. One wall follows
  `rent::FALL_TORN`, rounded between its points: eight beds with treads,
  broken in blocks of 7 to 11 m, cut up to 2.4 m back into the rock, darker
  downward.
- A lip goes from the drawn ground's own edge down to the wall (3.5 m).
- A collar under the wall turns back into the rock. Roof and lid undersides
  stop 3.75 m short of the wall's line (beyond the foot's furthest cut) and
  are flat within 6 m of it; the collar lies 3 cm under them, in the roof's
  own colour, darker only toward the wall, over an uneven width. The lid's
  own torn face is left out there (it stood up to 5 m into the hole).
- The new hole's throat is as it was.

## Drawn against solid

- At the top: the drawn ground is unchanged and the lip starts on its edge, so
  no gap either way there.
- Below: the wall is at most 1.35 m inside the solid's outline (drawn air over
  solid) and 1.17 m outside it (drawn rock over air), 1.47 m from the curve to
  the nearest solid edge. The lip closes this over its 3.5 m; nothing drawn
  below the top 1.5 m is ground to stand on.
- The wall's foot and collar hang up to 1.7 m under `SHELF_UNDER`, 135 m over
  the cave floor.

## Still wrong, picture by picture

- **a_exit:** the edge of the ground is still in square steps (it is the
  solid's), with flat triangular facets under each. The wall in shade is one
  slate blue and its beds hardly read from here.
- **g_edge:** the same steps on the far side; the wall there is a dark, nearly
  plain band. The pale column and flat ground are as before.
- **h_below:** the dark ring and the lit slivers are gone. The rock round the
  hole is now a soft pale band, still readable as a rim, paler and smoother
  than the faceted roof farther out; small black ink flecks sit in it (the
  collar and the roof 3 cm apart, most likely). The hanging stones are flat
  discs (not this job).
- **l_rock:** the beds read, but as regular courses, closer to masonry than to
  torn rock. The edge is square-stepped. The class list covers the right.
- **m_below_west:** as `h_below`; the pale band is the smoothest thing in it.
- **n_north:** the fall's sheet covers most of the hole, so little of the wall
  is judged from here; the band shows pale along the top edge.

## Cost

Built once with the scene; nothing per frame. Roof slabs and the lid's body,
counted from the meshes: 107,606 triangles before, 118,579 after (+10 %, the
cut-back undersides in 1 m parts). The frame figures below were measured
before that change and were not retaken.

At the `h_below` spot with `--profile`, one run each, other work on the same
cores: frame 234 ms before, 183 ms after (too noisy to claim a gain; no
loss shows); primitives out in the main pass 170,379 -> 169,564, in the
prepass 202,992 -> 200,637.

## Checks

- `cargo test --release -p game`: 201 passed. New:
  `the_wall_follows_the_table_and_the_solid_outline` and
  `no_underside_lies_between_the_walls_foot_and_the_collar`. The lid's volume test
  now allows the wall's foot and the wall over the rent's infill.
- `cargo fmt`; `clippy -p game` shows two warnings, neither in these files.
  With `-D warnings` this toolchain fails in `crates/sim`, untouched.
- `--arena waterfall` (`SHOT_FRAME=60 SHOT_RENDER=150`): two befores
  identical, after identical. `--arena pinewood --open`: two befores
  identical, after differs in 387 pixels, all on the moving pink egg.

`h_below_after`, `m_below_west_after`, `n_north_*` and `l_rock_after` are of
the last wall. `a_exit_after`, `g_edge_after` and `o_notch_after` were taken
before the collar and undersides changed; nothing seen from above did, and
`l_rock` retaken shows the same.
