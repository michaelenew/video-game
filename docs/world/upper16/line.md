# The line in stretch 1's manner, to 97 m: tried, does not pass (2026-12-23)

`course.rs` is unchanged. `line_course.rs.txt` is the best layout: 33 rows from the lookout to 97 m in place of the first
33 of `FALLEN` (75 rows in all), joined to the unchanged rows above.

## Tests on it

- `underfall_course` (all but `a_fall_from_anywhere...` and `foot_has_many...`, not run) and `underfall_summit`: pass,
  lake and fall sight included.
- `underfall_line_falls`: **fails, 10 falls** (unchanged: passes). Stumbles off old rows 59 and 63 onto a new stone at
  28 m; slips off new rows 3 and 5 onto the foot; off new rows 12 and 23; off old rows 60 and 70 onto new stones at
  46 to 52 m; off old rows 48 and 65 into sunk rock under the water.
- `fall_way`, `no_traps` and the other underfall tests: not run.

## What stands in the way

The unchanged line above hangs over the same water, x -25 to +7 m. Nothing may be under its edges more than 15 m down,
and the old lower stones kept out of that by going west to x -42. A line that stays near the lookout and catches under
itself is in that shadow. Either the rows above are moved too, or the lower line goes west again.

## Measured (Novice from the apron, seeds 0-9, 8 minutes each, same base code)

See the table in `line_numbers.txt`.

## Pictures (the Novice's camera)

- `line_lookout.jpg`: the first stone shows under the crosshair; a large stone crowds the upper left, and the fighter
  herself is not in the picture (the camera spot was taken as for earlier pictures).
- `line_second.jpg`: the next stone is straight ahead and level with her head, readable; the stones are still flat
  plates much alike, and the one after does not show which way it goes.

## Files

`line_search.rs.txt` (the layout search, an example of `play`; reads `line_dump.rs.txt`'s output and `line_avoid.txt`,
the falls the real test showed), `line_climb.rs.txt` (the climb measure; `zz_climb climb <skill> <first> <n> lid`).
