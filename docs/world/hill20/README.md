# The way down off the builder's hill, second try: two chains of shelves, not ready

The code is unchanged. This folder holds the try (shape 2) as text.

## What was tried

Two chains of broad shelves down the hill, north-east (10 shelves) and
south-east (8), each drop 6.4 to 8.5 m, sizes 6 to 12 m, each shelf with one
rock under it (four of them standing up behind). 36 solids.

## Following a chain, with errors of aim (25 degrees, 1.5 m), 100 walks each

| start | down under 100 health lost | killed | never reached the foot |
| --- | --- | --- | --- |
| north-east from the summit | 67 | 0 | 10 |
| north-east from the first tread | 67 | 0 | 14 |
| south-east from the summit | 66 | 0 | 8 |
| south-east from the first tread | 64 | 0 | 5 |

The target was 90.

## Straight walks, 16 directions (20 s, fall damage only)

"Before" is `../hill18/table.txt` (same starts). Full "after": `table.txt`.

| | walks that kill, before / after | under 150, before / after |
| --- | --- | --- |
| summit (192 walks) | 55 / 46 | 17 / 22 |
| treads (336 walks) | 18 / 18 | see `table.txt` |

Worse in one direction each: from the summit at 315 degrees, 4 deaths became
8; from the treads at 0 degrees, 7 walks under 150 became 4.

## Why it is not in the game

- **New ways up.** By play, a shelf of each chain is climbed from a shelf of
  the other (67 m to 73 m), and from a tread at 59.7 m the shelves lead to
  79.2 m. From the ground at 64.9 m they lead to 79.2 m too.
- **One hold that does not get up** (`hang_ends`), at (-130, 55, 415), by the
  third north-east shelf.
- **The share that gets down** is two in three, not nine in ten. The misses:
  walkers go over the north side of the brow onto the front way's treads and
  walk off them; the south-east chain's long hop back east (to its sixth
  shelf) is missed one time in five.
- **The summit still shows nothing** from the two summit cameras.

The other `sim` programs run (`no_floats`, `knobs`, `budget`, every
`underfall*`, `fall_way`, `no_traps`, `water_exits`, `stone_corners`,
`breed`, `bred_world`): 284 tests passed; the 3 failures are the two of the
try's own test and `hang_ends`. No plant moved. The `play` tests and clippy
were not run. Step time near the hill, best of 7: 20.4 to 20.8 microseconds
a frame both without and with the 36 solids.

## A back a person can walk: arithmetic only, nothing built

Supposing one ridge, 10 m wide on top, its sides as steep as the crag (1.9),
bending from the summit south-south-east toward the wreck. Numbers from the
land's heights (`ridge_arithmetic.py.txt`).

| slope | length | most it stands over the hill | width at its base | treads buried (of 76) | trees under it |
| --- | --- | --- | --- | --- | --- |
| 0.45 | 182 m | 48 m | 60 m | 32 | 86 |
| 0.57 | 145 m | 40 m | 52 m | 31 | 58 |
| 0.70 | 118 m | 32 m | 44 m | 29 | 28 |

- **Pace.** The limit is 1.05. Going up, a walk starts to slow at 0.70 and is
  a quarter pace from 0.91, so 0.45 to 0.70 is all full pace.
- **It does not fit.** The crag falls at about 2, so a ridge at half that is
  not a back of this hill but a second hill leaning on it, up to 48 m proud.
  It buries about 30 treads, some of each of the three ways, so all three are
  cut. Its foot takes about 160 square metres of the ground kept for the den.
- **South or south-west does not work**: the land there rises (46 to 146 m
  where the ridge would come down), so it never reaches a plain. Only the
  south-south-east run ends on flat ground (land 1 m).
- **What reads that ground**: `layout::hill` and `layout::mounds` (the ridge
  would be a new mound or way there), `spray::WAYS` (to be laid again),
  `spray::work_reach` and `BUILDER_DEN` with `breed::ecology_place` and
  `breed::habitat` (the builder's home and leash), `tests/builder.rs`,
  `underfall_table` (plants are placed from the ground, so re-pinned),
  `fall_way`, `underfall_hill_holds`, `underfall_perch`, `underfall_sides`.
- **The treads would not be the quicker way up.** 145 m at a walk of 7 m/s is
  about 21 s with no jump and no risk; the front way is an estimated 30 s
  (not measured). The treads stay quicker only if the ridge is longer than
  about 210 m, which is a slope under 0.40, below the range asked.

## Pictures

- `before_plain_east.jpg`, `before_plain_southeast.jpg`: the hill as it is.
- `shape1_plain_*.jpg`: bare slabs. Wrong: they look like tabs stuck on.
- `shape2_plain_east.jpg`: still a hill. Wrong: cap and rock read as
  mushrooms or tables, not rock bedded in.
- `shape2_plain_southeast.jpg`: the same. Wrong: two long thin bars run out
  to the right from the shelves; not explained.
- `before_summit_fall.jpg`, `shape2_summit_fall.jpg`,
  `before_summit_southeast.jpg`, `shape2_summit_southeast.jpg`: wrong: no
  shelf is in sight from either place.
- `shape2_brow_northeast.jpg`, `shape2_brow_southeast.jpg`: from the brow,
  where walkers leave. Wrong: still no shelf to make for.
- `shape2_half_northeast.jpg`: from the fifth north-east shelf. Wrong: the
  shelf above hangs over the view and the next one down is not plainly seen.
- `shape2_half_southeast.jpg`: from the fourth south-east shelf. Wrong: the
  next shelf is not in view; two thin spikes stand beyond the edge, not
  explained.
- There are no "before" pictures from the brow or the shelves.

## Files

`hill_down.rs.txt` (the module, as `underfall/hill_down.rs`, joined by
`mod_rs.diff.txt`), `test_of_the_way_down.rs.txt` (following the chains, the
table of walks, no new way up by play), `chain_search.py.txt`,
`optimiser.py.txt` and `tables_from_search.py.txt` (how the shelves were
placed; throwaway, they read files the run made), `table.txt`,
`ridge_arithmetic.py.txt`.
