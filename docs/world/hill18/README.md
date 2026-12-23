# The way down off the builder's hill: tried, not ready

Four blind walkers of four fell off the hill trying to get down. A first
build (broken shelves of rock on the east face, each a free drop) mends much
of the fall damage, but **it is not in the game**: it looks built, and two
tests find traps in it. The code is unchanged on this branch.

## What was measured

A Novice stands on the summit (12 places) or on each of the 21 treads of the
front way and holds forward in 16 directions for 20 s. Fall damage only.
Full table: `table.txt`.

| toward the east half | walks under 150, before / after | walks that kill | mean health lost |
| --- | --- | --- | --- |
| from the summit | 14 of 108 / 61 of 108 | 29 / 0 | 734 / 226 |
| from the treads | 53 of 189 / 165 of 189 | 6 / 0 | 429 / 69 |
| summit, north-east quadrant | 8 of 60 / 39 of 60 | 18 / 0 | 739 / 191 |
| summit, south-east quadrant | 6 of 60 / 24 of 60 | 13 / 0 | 703 / 303 |

The target was 9 of 10 from the summit; this is under 6 of 10. No direction
kills more often than before. One got slightly worse: from the treads,
walking west, 19 of 21 under 150 became 18.

## What stands in the way

- **It looks like a heap of blocks, not a hill** (`after_plain.jpg` against
  `before_plain.jpg`). The 117 shelves, most of them tall (foot sunk up to
  14 m), cover the whole east face. This is the look the owner has already
  refused. Shorter, thinner shelves were not tried.
- **Two tests fail with them**: `no_traps` (a Novice can reach a place it
  cannot get back from, a drop near (-137, 61, 419)) and `hang_ends` (six
  hangs that never get up, near (-140, 71, 412) and (-137, 63, 417)). The
  shelves beside those points are the suspects; none has been removed yet.
- **The count of shelves is the cost of catching a straight walk in every
  direction** over half a circle and about 65 m of height. The north way's
  treads lie just under the summit on the east side, and a shelf may not roof
  them, which is most of what is left unmet due east and east-south-east.
- **From the summit the shelves cannot be seen** (`after_fall.jpg` is all but
  the same as `before_fall.jpg`): they are under the brow. Less damage, but
  the way down is still not plain to the eye. `before_southeast.jpg` and
  `after_southeast.jpg` show the same.

A likely better answer, not tried: one or two places to leave the summit that
are seen from it (a short chain of big ledges toward the north-east and one
toward the south-east), with rock or a lip that turns a walker toward them,
in place of catching every line. That changes the target from "any line" to
"the lines people take", which is the lead's call. A change to the land
itself (a gentler east face) is in `layout.rs`, outside this task, and would
make a new way up.

## Tests with the 117 shelves in

`sim`: 282 passed, 2 failed (`no_traps`, `hang_ends`), across every
`underfall*` program, `fall_way`, `budget`, `stone_corners`, `breed`,
`bred_world` and the others run with them; `underfall_table` passed, so no
plant moved; `no_floats` and `knobs` passed in an earlier run. `water_exits`
was in the list and nothing of it failed. The `play` tests were not run. The
step cost near the hill was not measured (`budget` passed).

## Pictures

- `before_fall.jpg` / `after_fall.jpg`: from the summit toward the fall.
  Still wrong: nothing shows a way down.
- `before_southeast.jpg` / `after_southeast.jpg`: from the summit toward the
  south-east. Still wrong: the same.
- `before_plain.jpg` / `after_plain.jpg`: from the plain to the east, looking
  up. Still wrong: after, the hill is a stack of blocks.

## Files

`shelves_117.rs.txt` (the module, as `underfall/hill_down.rs`, one
`hill_down::put` in `underfall::plan`), `test_of_the_way_down.rs.txt` (the
walk and the no-new-way-up check), `walker_and_placer.rs.txt` (the throwaway
tool that placed them; it read a file the temporary module loaded).
