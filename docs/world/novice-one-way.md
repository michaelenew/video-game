# Where the Novice cannot get back from

Written 2026-12-16 by the `novback` worker from
`crates/sim/tests/no_traps.rs::the_novice_can_get_back_to_where_it_came_to`
(`#[ignore]`d on this list; run it with
`cargo test --release -p sim --test no_traps the_novice_can_get_back -- --ignored --nocapture`,
about three minutes). The level was not changed and nothing was loosened.

## What was asked

Flood the Novice (walk 7 m/s, held jump rising 4.0 m, flying 6.3 m from a walk,
no wall-jump, no ability; the Systems lead's numbers of 12-16) from the spawn
on the 2 m lattice, walking, dropping and jumping from the edge of every
footing. Then search backward from a goal region: every node reached must be
able to get back to it.

- **Spawn**: within 6 m across and 2 m up of the spawn (-21, 45, 24): 18 nodes.
- **Hulk**: within 3 m across and 1.5 m up of the cue "the hulk's roof"
  (-37, 3, 90): 6 nodes (4 on the length reading).

## Results

| Reading of "4.0 m" | Goal | Nodes reached | Cannot get back |
| --- | --- | --- | --- |
| **Height** (gates; full hold rises 4.0 m) | spawn | 264,777 | **260,918** (98.5%) |
| Height | hulk | 264,777 | 0 |
| Length (side figure; rise 1.71 m) | spawn | 264,240 | 260,385 |
| Length | hulk | 264,240 | 2 (a 3-5 m step down into one-node holes at x -120, z 696, y -12..-5, near the pool's west side) |

So the hulk and its wagon are a place a Novice can always return to, on the
height reading. The spawn is not: the Lip is a stair of 9 m cliffs and nothing
on it, or below it, climbs one.

## The one-way drops (height reading, to the spawn)

Grouped by the ground left and the ground landed on (each a set of lattice
nodes the Novice can move about on and come back to), sorted by how many nodes
the landing ground holds. Metres; `x` and `z` are the extent of the nodes
involved, `y` the floor.

| # | Left (x, z, floor y) | Landed (x, z, floor y) | Climb back | Strands |
| --- | --- | --- | --- | --- |
| 1 | x -103..102, z 49..60, y 18 | x -103..102, z 52..66, y 9 | 9 m | 258,971 (the whole valley below: the y 9 terrace walks down to the plain) |
| 2 | x -113..112, z 11..27, y 42..45 (the Lip's front) | x -111..108, z 12..34, y 36 | 9 m | 763 |
| 3 | x -109..106, z 27..40, y 36..39 | x -103..102, z 30..42, y 27 | 9-12 m | 583 |
| 4 | x 44, z 27, y 42 | x 44, z 34, y 27 | 15 m | 583 (joins 3) |
| 5 | x -103..100, z 35..50, y 27 | x -101..100, z 40..54, y 18 | 9 m | 575 |
| 6..31 | single-node ledges along each terrace edge (x -97, -78, -69, -51, -49, -39, -29, -27, -25, -23, -5, 16, 23, 31, 33, 39, 44, 56 ...) | the next terrace down | 9 m | 1 each |

In words: the Lip is five terraces at y 45, 36, 27, 18, 9 (the last walks down
to the plain), each 9 m below the one above and each its own pocket, 760 to 580
lattice nodes. Every drop is 9 m; the Novice jumps 4.0 m. Rows 2, 3, 5 and 1
are the four edges that matter (45-36, 36-27, 27-18, 18-9); the rest are
single nodes where a walk off a terrace's rim came down a lattice cell
sideways. Row 4 is a 15 m drop at (44, 27), the east end of the 36-27 step, off
the Lip's own wall.

The length reading is the same ladder with the lowest step lower (y 9 to
0..6, 8 m, and a 5 m step at x -79 z 66 and x 87..91 z 64..66) and 48 groups.

## Reading it

The way back to the spawn, as the lattice has it, is none: the one way up the
Lip is the chimney (a wall-jump), which the Novice does not have. The test
asks for a return the Novice can make, so it stays `#[ignore]`d on this list
until the lead decides whether the way back is a stair (a trail up the terraces
the Novice's 4.0 m can climb: 3.5 m steps, or less), or the spawn is not a
place a Novice is promised a return to.

Notes on the measurement. A reach on the 2 m lattice has a grain: a drop
between lattice nodes under 2 m is not listed. The goal regions are the
lattice's, not the cue's exact points.
