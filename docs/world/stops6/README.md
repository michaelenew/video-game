# Stops, round 6: placed by one rule

The first pass (ten one-box "sign stands", 1.2 m blocks no picture showed) was judged too
slight to be stops and is replaced. This is the second: a **stop** is a small place a player
stops at on the way from the wake spot (-21, 24) down the terraces and across the shore and
the lake to the great fall: something to climb, to look from, to shelter in, or to be drawn to.
Code: `crates/sim/src/underfall/stops.rs`. Tests: `crates/sim/tests/underfall_stops.rs`.
Ideas read: `docs/world/stops6-ideas-h.md` (R1 backbone, R5 alcoves, R6 lookout knolls, R8
crystal shelves, R9 landings) and `docs/world/stops4-ideas-h.md`.

## The rule (one, no hand placing)

1. **The main way** (`stops::ways`): the way down's walking line (the wake spot and each
   terrace's stretch, `growth::walking_line`), leaving it at the plain's exit (the line's last
   leg goes into the herd's kept-clear room) to go round that room's foot to the east bank, then
   down the shore, across the shallows and the lake to the near edge of the stone field at the
   fall's foot (`spray::FIELD_Z`, z 536). 592 m. Past that the way is the crag's own stones and heaps.
2. **A station** every `SPACING` (40 m) along it, the first at 18 m.
3. Round each station, every spot on a 2 m grid within `SEARCH` (24 m) of it and within
   `LATERAL` (20 m) of a way is asked **what it offers**, first offer first:
   - **lookout knoll**: the spot is a local high point (`HIGH` 0.9 m over the lowest ground
     within `HIGH_RING` 16 m: a terrace's front, a bank over the water) and a line from a
     lowest-case top (3.3 m up, eye 1.6 m over it) to the fall's foot hits no trunk, boulder
     or log of the table. 3 to 5 stepped rock slabs, each rising 1.1-1.4 m, each 0.7-0.9 m
     smaller on every side and nudged off-centre, the top 3-3.8 m by 2.6-3.4 m.
   - **crystal shelf**: a crystal cluster of `LIT_SIZE` 4 or more hangs within `LIT_REACH`
     9 m of the spot (`crystals::table()`; the roof is 130 m up, so "hangs 8 m or more" is
     true of every cluster). A rock shelf block 3.0-3.2 m high, 4.2-5.2 by 5.2-6.4 m, and
     one step 1.4-1.5 m high at its side nearest the way.
   - **sheltered notch**: a big boulder (`BIG_BOULDER` 0.85 m radius or more) or a wreck piece
     or the hulk within `LEE_REACH` 12 m, with the way on the spot's side of it (the thing at
     its back). A back wall 2.4-2.6 m high, a roof slab 0.8 m thick lying on it and reaching
     out over a body's standing room (2.4-2.6 m clear under it, 3.8 m deep), a step 1.5 m
     high against the roof's side for a jump onto it. It opens toward the way.
   - **cairn-shelf**: otherwise (and last offer of every spot): 2 or 3 stepped stones, tops
     2.2 to 3.9 m, base 3.6-5 m.
   Every offer a spot has is tried in that order and the first that fits (level, clear) is
   used. Of a station's spots the best kind wins, then the nearest to the station; a kind the
   last two stops already were is passed over for another offer where there is one.
4. **Where none is put**: within `WAY_CLEAR` (4.5 m) of any way (so none is on a way or on
   the walking line), where the ring round the spot varies by more than `LEVEL` (0.6 m: a
   terrace's edge, a bank), in the lens or the kept-clear ground (`growth::in_the_lens`,
   `keep_clear`: the herd's room, the carcass, the cover's lines of sight), over the crag's
   footprint, within `CLEAR_OF` (2.5 m) of any solid already on the map (debris flights,
   wreck, columns, shore cover, stone field, the table's trunks and boulders) or within 12 m of
   another stop.
5. **In deep water** (ground under -1.5 m) the stop stands on a **plinth**: one wide slab to
   0.2 m over the surface (3.2-3.4 m over the bed, a jump), and the kind's slabs on it.

Sized to the Novice (held jump 4.0 m high, 6.3 m long): no tread more than 1.5 m over the one
below it bar a shelf's top (3.1 m, off a 1.5 m step) and a plinth (3.4 m); every slab wider
than it is tall and none under 2 m on a side (`every_slab_is_wider_than_tall_and_no_column`).

## Knobs (`stops.rs`, level data exempt from the Oven in `tests/knobs.rs`)

`SPACING` 4000, `FIRST` 1800, `SEARCH` 2400, `GRID` 200, `LATERAL` 2000, `WAY_CLEAR` 450,
`CLEAR_OF` 250, `APART` 1200, `LEVEL` 60, `HIGH` 90, `HIGH_RING` 1600, `LIT_SIZE` 4,
`LIT_REACH` 9, `BIG_BOULDER` 85, `LEE_REACH` 1200, `DEEP` -150, `PLINTH_OVER` 20, `SINK` 60,
`COVER` 3500 (all centimetres but the two sizes and the reach in metres).

## The stops: 15, 43 boxes (map metres, ground height)

| # | kind | at (x, z) | ground | top over it | boxes |
|---|------|-----------|--------|-------------|-------|
| 0 | lookout knoll | -38.3, 31.1 | 36.0 (landing) | 3.6 | 3 |
| 1 | cairn-shelf | -41.0, 65.9 | 9.0 (third terrace) | 2.4 | 2 |
| 2 | cairn-shelf | 17.0, 65.4 | 9.0 (third terrace) | 3.9 | 3 |
| 3 | sheltered notch (lee of the boulder at 67, 67) | 62.7, 78.3 | 1.0 | 3.3 | 3 |
| 4 | cairn-shelf | 65.3, 116.0 | 1.0 (east bank) | 3.6 | 3 |
| 5 | cairn-shelf | 51.7, 167.9 | -0.8 (shallows) | 3.6 | 3 |
| 6 | crystal shelf | 67.6, 209.6 | -0.7 | 3.2 | 2 |
| 7 | cairn-shelf | 42.6, 245.3 | -0.7 | 3.9 | 3 |
| 8 | cairn-shelf | 36.6, 284.9 | -0.7 | 2.7 | 2 |
| 9 | crystal shelf | 20.4, 334.4 | -0.8 | 3.2 | 2 |
| 10 | lookout knoll | 42.3, 373.9 | -0.8 (the near shore) | 6.3 | 5 |
| 11 | cairn-shelf, on a plinth | 18.1, 403.4 | -3.0 (deep) | 5.7 | 4 |
| 12 | crystal shelf, on a plinth | 9.8, 434.9 | -3.0 | 6.2 | 3 |
| 13 | crystal shelf, on a plinth | 3.0, 482.4 | -3.1 | 6.3 | 3 |
| 14 | cairn-shelf, on a plinth | -1.6, 517.8 | -3.0 | 5.6 | 3 |

By kind: 8 cairn-shelves, 4 crystal shelves, 2 lookout knolls, 1 sheltered notch.
("Top over it" in deep water counts the water: the shelf's top is 3.2 m over the plinth's.)

**Coverage**: the farthest point of the main way from a stop (to its footprint) is **27.9 m**
(bar 35 m, `COVER`), at 68 m along: the foot of the third terrace.

## Checks

- `tests/underfall_stops.rs`, 10 tests: count 12-20 and under 80 boxes and deterministic; at
  least three kinds, each shelf under a cluster, each notch in a lee; every point of the main
  way within 35 m of a stop; every slab wider than tall, none under 2 m, no rise over 3.4 m;
  no stop within 3.5 m of a way or on the walking line or on any solid already on the map;
  **every MOVERS class jumps every hop up to every stop's top and every hop back down**
  (`pilot::jump`, on the real collision); a body walks into every notch and stands under its
  roof; **every MOVERS class walks the whole main way, from the plain's exit to the stone
  field, with the stops standing**; and the top of every lookout sees the fall (`aim::line_clear`
  from a standing eye on the top to the fall's foot, on the world's own ground).
- `tests/underfall_rocks.rs`, `a_terrace_is_open_to_the_sky_where_it_shows`: now also skips
  the ground within a metre of a stop's slabs, as it already does for the debris heaps
  (a stop on a terrace is on purpose; the rest of the terrace stays open). The only
  edit to an existing test.
- camcheck, the standard route (`underfall "-21,23.8,100; -23,34,100; -25,46,100; -27,56,100;
  -28,66,100; -26,76,100; -20,86,100; -8,100,100"`): PASS, 0 jumped, **0.5 % snapped** (bar 1 %),
  0 wall cut, **3.1 % cramped** (bar 5 %), 0 eye in the land.
  Up a lookout (the knoll at 42, 374: `31,372; 36,374; 42,374; 41.3,374.1; 42,374; 31,372`):
  PASS, 0 jumped, 0.3 % snapped, 1.7 % cramped.

## Pictures (fighter's own camera, `--underfall --novice`, `DEMO=0`, the stream idle)

`SHOT_AT=x,z,100 SHOT_YAW=<atan2(dz, dx)> SHOT_PITCH=-0.08 SHOT_FRAME=60` (`SHOT_FRAME=3` for 4).

1. `1_wake_spot_lookout_on_the_landing.png`: from the wake spot (-21, 24) looking at the landing
   lookout (yaw 2.75, pitch -0.35). A pale stack of three stones stands on the landing below.
2. `2_lookout_in_the_shallows.png`: the five-slab knoll at (42, 374), from the way 11 m off.
3. `3_cairn_on_the_bank.png`: the cairn at (65, 116) from the way, 9 m off.
4. `4_notch_in_the_lee_of_a_boulder.png`: the notch at (62.7, 78.3) from 14 m: the dark opening
   under its roof slab and the step beside it.
5. `5_crystal_shelf_in_the_shallows.png`: the shelf at (67.6, 209.6) from the way.
6. `6_crystal_shelf_on_its_plinth_in_the_lake.png`: the shelf at (9.8, 435) on its plinth in the
   deep water, crystals overhead.
7. `7_cairn_in_the_shallows.png`: the cairn at (42.6, 245.3).

## Plain faults

- **They are blue-grey blocks.** The generic dry-stone form draws a slab as a rounded pillow
  above the first (a flat box at the foot) and lit by the cave they are the same blue as the
  water, so in the lake (2, 5, 6, 7) the stop reads against the far shore, not against the water
  at its foot. Request for the Look lead: a pale rock for `Material::Rock` stops.
- **Picture 4 has a large dark body at the right of the frame** that is not a stop and is not
  in the plan's solids (the only solid near is the 1 m boulder at 57, 86): probably a creature
  of the shore (the first picture I took there, at frame 60, shows the fighter in hit-stun).
  The notch is on the herd's east flank, where they work. Retake from the north side, or once
  the creature is somewhere else; I did not find what it is.
- **The notch's roof is only 3.3 m up and its opening faces the way, not the fall**, so it
  shelters from the side the fall is not on. The "lee" is the boulder's far side from the way.
- **Only 2 lookouts.** A local high point needs 0.9 m of relief within 16 m: the plain and the
  shallows are flat, so the terraces' fronts (too narrow for a knoll's footprint but the
  landing, 15 m deep) and the banks are all there are. The others fall to the next offer.
- **One notch.** Big boulders (0.85 m radius and over) are few and mostly off the way; only the
  one at (67, 67) is within a notch's reach of a spot clear enough to build on.
- **The way ends at the stone field** (z 536). From there the crag's stones and heaps
  (`spray.rs`, tested by `fall_way.rs`) are the stops; none is added there.
- **The lake stops are in water 3 m deep** on plinths 3.3 m high: a Novice can climb them
  (tested) but a body in the water is never told so.
- **The terraces are 9-12 m deep**, so a stop on one has to be a cairn (or the landing's
  lookout): nothing is on the middle two terraces (z 40-60); the stretch is covered by the
  landing lookout and the two cairns at the third terrace's foot, at up to 27.9 m.
- `underfall_table` is not re-pinned: the growth table is unchanged.
