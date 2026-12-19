# Trees as columns (branch `trees4`, 2026-12-16)

The owner's idea: the Underfall's trees are columns, and going up is by jumping and
dashing. A few of the tallest dry trees have a spiral of branches up the trunk, a
Novice's jump apart, and a perch at the top. Made by rule in
`crates/sim/src/underfall/columns.rs`; the growth table is untouched
(`tests/underfall_table.rs` pin unchanged). Judged by
`crates/sim/tests/underfall_columns.rs`.

## The rule (every number is a constant at the top of `columns.rs`)

Which trees: a hard tree of the table at least 12 m tall (`MIN_HEIGHT`), on dry ground
(`growth::damp` at most 400), with no more than 3 m of fall in the ground round it
(`FLAT_MAX`, the ring where somebody stands to jump to the first branch), clear of the
way down's walking line, the herd's room and the kept-open sight lines
(`growth::keep_clear`, `growth::in_the_lens`), and with no other solid of the table in
the branches' way. Best first, by height plus two weights: a tree within 9 m of a terrace
of the way down is a **crossing** (+25 m, `WEIGHT_CROSS`), and one within 65 m of the line
from the way down to the great fall is **on the route** (+8 m, `WEIGHT_ROUTE`). Each at
least 35 m from the last (`SPACING`), at most 8 (`MAX_COLUMNS`). Each tried with the
spiral turning either way, and for a view with the perch at the fall or turned off it by
45 or 90 degrees (`VIEW_TURNS`); the first that fits is kept.

Branches: the first is 2.3 m over the lowest ground at its foot (`FIRST`; a held jump
rises 4.0 m), each is at most 3.2 m over the last (`RISE`, under the 3.5 m margin), each
is 105 degrees round the trunk from the one under it (`PITCH`), so the outer ends are
about 4 m apart. A branch is a turned board 2.5 m out of the trunk (`DEPTH`), 1.6 m
across (`WIDE`), 0.4 m thick (`THICK`), let 0.3 m into the trunk (`EMBED`). The trunk over
the tree's own collision (which ends at its bole, 3.5 to 8 m) is a round box of the
trunk's own radius.

The top: a perch, a 3 m wide platform 3.4 m out of the trunk (`PERCH_DEPTH`,
`PERCH_WIDE`) on a neck that is a board of its own, so none of it is over the board under
it. For a crossing the perch points at the terrace, is at its height (9 m), and is
lengthened up to 5.2 m so the gap across is at most 4.5 m (`GAP_MAX`). For the rest it is
45 % of the way up the tree (`TOP_SHARE`, at most 22 m) and points at the great fall.

A first version of the branches was planks laid round the trunk, a second was spokes at
120 degrees; both failed the test (the inner end of a neighbouring board is over a body
that jumps near the trunk). The jump from one board to the next is made outside the trunk,
from the end of one to the end of the next.

## The eight columns (map metres)

| Tree | Height | Boards | Perch over ground | Kind |
| --- | --- | --- | --- | --- |
| (-97, 65) | 16 m | 3 | 5.1 m | crossing to the third terrace (9 m) |
| (89, 69) | 14 m | 3 | 7.2 m | crossing to the third terrace (9 m) |
| (99, 110) | 34 m | 6 | 14.2 m | view of the fall (the tallest tree) |
| (-105, 130) | 26 m | 4 | 10.5 m | view |
| (56, 127) | 16 m | 3 | 7.5 m | view, on the route |
| (-55, 125) | 12 m | 3 | 5.6 m | view, on the route |
| (-117, 172) | 17 m | 3 | 6.5 m | view |
| (111, 145) | 16 m | 3 | 6.0 m | view |

41 boxes in all (28 boards, 8 necks, 5 trunk pieces), in the plan's extras, none in the
snapshot. The route columns are about 55 m east and west of the walk to the herd.

## What was run

- `tests/underfall_columns.rs`: every mover in `sim::class::MOVERS` (not the Bulwark) jumps
  from the ground to the first board, board to board, and to the perch of every column,
  and **jumps back down** each board to the one under it and off the first to the ground;
  each crossing's perch is jumped on to its terrace. Plus the data: rises at most 3.5 m,
  boards at most 5 m apart, every box at least 0.3 m thick and across, columns at least
  35 m apart, on dry ground, one at least on the route. 6 tests, all passing.
- `tests/no_traps.rs` (the flood for every class, the Novice flood, the way back): passing.
- `tests/underfall_table.rs`: passing, unchanged pin.
- `tests/underfall.rs`: one check, `what_is_under_the_lid_is_the_shore_from_under_it`, asked
  the floor from y 100 along a strip at z 111-114; the giant's boards (12 m up at (98, 111))
  are the answer there. It now skips the points within 7 m of a column's trunk.
- camcheck, the standard route: 1935 frames, 0 jumped, 0 eye in the land, PASS. A route up
  the giant (foot, then each board's middle, then the perch): 1619 frames, 0 jumped, 0 snapped
  in, 0 cramped, PASS.

## Pictures (fighter's own camera; `--underfall`, champion, DEMO=0, Xvfb and lavapipe, release)

1. `1_giant_from_foot.png`: `SHOT_AT=91,109.4,100 SHOT_FACE=11 SHOT_PITCH=0.25`. The foot of
   the tallest column. **The boards cannot be seen**: the giant's drawn crown is low and the
   leaf mass fills the right of the frame.
2. `2_giant_perch_view_to_fall.png`: `SHOT_AT=99.1,113.5,17.5 SHOT_FACE=101 SHOT_PITCH=0.05`.
   The view from the top: the pool, the far shore, the roof's hole and the fall's mist at the
   right, the cliff on the left, the tree's own limbs in front. This is the reward. A dark
   grey board shows in the middle of the frame.
3. `3_route_column_56_127_from_foot.png`: `SHOT_AT=59.1,130.6,100 SHOT_FACE=232 SHOT_PITCH=0.3`.
   The foot of a route column. Only the trunk and foliage show; no board.
4. `4_crossing_perch_to_terrace.png`: `SHOT_AT=-96.3,64.0,10.5 SHOT_FACE=295 SHOT_PITCH=0`. The
   crossing at (-97, 65), from near its perch: three boards drawn as dark grey boxes with
   brown ends, standing in the pine's foliage, the terrace's slope at the right.
5. `5_from_the_wake_spot_toward_the_columns.png`: `SHOT_AT=-21,23.8,100`. From the wake spot
   no column shows at all (the face and camera point at the fall; the columns stand 50 to
   120 m to either side).

## Known faults

- **Nothing says "climb".** From the wake spot and from the ground the columns read as
  ordinary trees; the boards are small dark boxes hidden in the foliage (pictures 1 and 3).
  The owner's rule for a route is a silhouette, a light or a moving thing at 500 m. This
  gives none. Look should draw the columns (below), and crystals or light over them would
  help.
- The boards are drawn as plain Wood boxes (`forms::form_of`): dark grey with brown ends
  (picture 4). They do not look like branches, and the trunk piece over the tree's own bole
  is a thin round box of the trunk's radius, not the tree's drawn trunk, so the two can
  disagree. The perch of the tallest tree is on the underside of its drawn crown (picture 2
  from 17.5 m: leaves above, a clear view across).
- A view's height is 45 % of the tree: 5.6 to 7.5 m on the 12 to 17 m trees. Above the
  scrub, under their crowns, and not over the canopy. A higher perch was inside the giant's
  crown and showed leaves only.
- The crossings only go to the third terrace (9 m over the plain); no tree here is tall
  enough, or near enough, for the 18 m and 27 m ones. They are a shortcut to a place the
  rubble heaps already reach.
- The wake spot's walk, the herd's room and the lines of sight are kept clear by the rule,
  but nothing tests that a column does not stand in the way of a view that is not on those
  lists.

## For Look to draw

Column boards (Wood, turned boxes, `sim::underfall::columns::column_solids`, one per branch
and one neck per perch) as limbs growing out of the trunk, with leaf clumps; the trunk piece
(Wood, round) as the tree's own trunk carried up to the perch; the perch as a broad limb or
a fungus shelf. A pale light or a bracket-fungus mark on each board, so the spiral reads from
below and across the pit. `columns::columns()` has each tree, its boards and which perch
crosses to a terrace.
