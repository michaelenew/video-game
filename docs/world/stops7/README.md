# Stops, round 7: found places, not built ones

Round 6's stops (`docs/world/stops6/README.md`) were placed by one rule but built of square slabs: a
knoll was neat stepped layers and a stop in the lake stood on a square plinth. The owner's rule is
**natural terrain has a natural shape**, so this round changes what a stop is made of and gives the stair its
own stops. Code: `crates/sim/src/underfall/stops.rs`. Tests: `crates/sim/tests/underfall_stops.rs` (12 now,
10 before). Pictures: `docs/world/stops7/*.png`, taken with `docs/world/stops7/shoot.sh` (the Novice's own camera,
`--underfall --novice`, `DEMO=0`, Xvfb + lavapipe, release, `SHOT_IDLE` with `SHOT_IDLE_EXTRA=200`).

## What changed in the rule

1. **Nothing is a box.** A stop is made of rounded **boulders** (`Shape::Round`: the foot's radius, 78 % of it
   at the top, `CROWN`) and, where a slab is wanted, a **turned slab** (`Shape::Turned`, off the axes by its own
   few degrees). Sizes, offsets and turns come from the spot's hash (`Roll`), so no two stops are alike.
   `Slab` carries its `Form`; `Slab::boulder` and `Slab::laid` make them.
   - **lookout knoll**: three boulders, each a step higher and smaller than the one it leans on (the first is a
     boulder or a long fallen slab), and sometimes a low lump before it. At least 3.3 m.
   - **cairn-shelf**: a rock with a step (a turned lump 2.7-3 m, a round step boulder against it, sometimes a chip), or a
     fallen pair (a broad low boulder and a smaller one leaning on it a step higher, sometimes a chip).
   - **crystal shelf**: a broad low boulder and a flat slab laid on it, turned, 3 m over the ground.
   - **sheltered notch**: two boulders side by side at the back, a slab 0.8 m thick laid across them (turned a
     little off the axis), a body's standing room under it, a round step beside it.
2. **A lake stop stands on a shoal, not a plinth** (`shoal`): in water too deep to wade (`DEEP`, -1.5 m) the stop's rocks
   stand on a round **mound** (its crown wide enough to hold them, a hand over the surface) and, toward the way, a
   **middle rock** and an **outlying rock**, overlapping, each a third of the depth lower than the next, with
   different radii; sometimes a reef under the water on the far side. The climb from the bed is three steps of
   about a metre. The outline is a rock's, not a square's.
3. **The stair has a stop on each tread** (`stations`): a station is placed in the middle of each tread of the
   way down (a run of the way's ground within `TREAD_STEP` 2 m of where it began and `TREAD_LEAST` 6 m long: the
   landing and the terraces at 27, 18 and 9 m), the spots tried round it (`TREAD_SEARCH` 15 m) have to stand on that
   tread, and the stations along the rest of the way are every `SPACING` as before. `APART` is 4.5 m now (was
   12 m): the treads are 10 m deep.
4. **Where a stop may stand changed with its shape.** The rocks reach further than a kind's nominal ring, so the
   way, the kept-clear ground and the lens are asked of the rocks' real reach (`Slab::radius_from`), and the
   ground may **rise** round a stop (a stop against a terrace's riser) but not **fall** away beside it. A stop
   keeps `EDGE_ROOM` 3.5 m clear of ground that drops more than `EDGE_DROP` 3 m: a body walking off a stop's top
   carries its run, and `tests/underfall_catch.rs` (every fall off the way down is free, 11 m at the most) failed
   when a 3.8 m knoll and a 3 m cairn stood 2-3 m from a terrace's edge (a fall from the stop's top added its
   height to a terrace's 9 m). That is also why the terraces' stops are cairns: a tall knoll cannot stand on a
   10 m terrace.

Knobs (`stops.rs`, level data exempt from the Oven in `tests/knobs.rs`): as round 6 bar `APART` 450, plus `TREAD_STEP`
200, `TREAD_LEAST` 600, `TREAD_SEARCH` 1500, `CROWN` 78, `EDGE_ROOM` 350, `EDGE_DROP` 300; `FIRST` is where the spaced stations begin
beyond the stair. The kinds' ring (the ground that has to be level under the stop's
middle) is 3.2/2.8/3.0/2.0 m for lookout/shelf/notch/cairn, down from 6/4.4/5.6/3.2: a riser behind a stop is
allowed now.

## The stops: 16, 53 boxes (map metres, ground height)

| # | kind | at (x, z) | ground | top over it | boxes |
|---|------|-----------|--------|-------------|-------|
| 0 | cairn-shelf (landing) | -36.2, 28.2 | 36.0 | 2.7 | 2 |
| 1 | cairn-shelf (second terrace) | -39.6, 41.6 | 27.0 | 2.7 | 2 |
| 2 | cairn-shelf (third terrace, against the riser) | -41.0, 53.0 | 18.0 | 2.6 | 2 |
| 3 | cairn-shelf (fourth terrace) | 15.0, 63.4 | 9.0 | 2.8 | 2 |
| 4 | sheltered notch (lee of the boulder at 67, 67) | 60.7, 76.3 | 1.0 | 3.35 | 4 |
| 5 | cairn-shelf | 67.3, 114.0 | 1.0 (east bank) | 2.8 | 2 |
| 6 | cairn-shelf | 49.7, 169.9 | -0.75 (shallows) | 2.9 | 2 |
| 7 | crystal shelf | 67.6, 203.6 | -0.7 | 3.0 | 2 |
| 8 | cairn-shelf | 58.6, 249.3 | -0.7 | 2.7 | 2 |
| 9 | cairn-shelf | 34.6, 284.9 | -0.7 | 2.8 | 2 |
| 10 | crystal shelf | 20.4, 334.4 | -0.75 | 3.0 | 2 |
| 11 | lookout knoll | 42.3, 373.9 | -0.76 (the near shore) | 3.5 | 4 |
| 12 | cairn-shelf, on a shoal | 42.1, 403.4 | -3.0 (deep) | 5.85 | 6 |
| 13 | crystal shelf, on a shoal | 5.8, 436.9 | -2.9 | 6.15 | 6 |
| 14 | crystal shelf, on a shoal | 31.0, 476.4 | -3.1 | 6.25 | 6 |
| 15 | cairn-shelf, on a shoal | -9.6, 515.8 | -3.0 | 5.8 | 7 |

By kind: 10 cairn-shelves, 4 crystal shelves, 1 lookout knoll, 1 sheltered notch. "Top over it" in deep water
counts the water. **Solids: 53** (was 43; the bar is about 80); the shoals are 25 of them.

**Coverage**: the farthest point of the main way (592 m) from a stop is **29.9 m** (bar 35 m), at 64 m along:
the plain's exit, past the fourth terrace's stop. Every tread of the stair has a stop (new test
`every_tread_of_the_stair_has_a_stop`).

## Checks

- `tests/underfall_stops.rs`, 12 tests: round 6's ten (the hops now go up and down **boulder tops and turned slabs**: the pilot
  (`tests/pilot/mod.rs`) found the nearest point and the far edge of a round or turned top by the solid's own
  `nearest_on_top` and `over`, a box exactly as before; every mover jumps every hop up to every stop's top and back
  down; the pad it takes off from is on whichever side of the stop has the stop's own ground, since a stop may stand by a
  terrace's edge) plus `nothing_is_a_square_slab_and_a_lake_stop_stands_on_a_shoal` (no `Form::Box`; a boulder in
  every stop; a deep stop has three or four round rocks of different radii, each lower than the next, overlapping
  and not concentric) and `every_tread_of_the_stair_has_a_stop`.
- The Novice is a mover: held jump 4.0 m high; the tests pass for all of `MOVERS` (Champion, Shadow Reaver,
  Elementalist, Blood mage, Dual mage).
- `underfall_stops` 12/12, `underfall` 16, `underfall_rocks` 11 (+1 ignored), `underfall_columns` 6, `no_traps` 6,
  `roof` 5, `underfall_table` 1 (**not re-pinned**: the growth table is unchanged), `underfall_catch` 1 (the one that
  made `EDGE_ROOM`). **`cargo test --release --workspace --no-fail-fast`: 2789 passed, 0 failed, 27 ignored.**
- camcheck, the standard route: PASS, 0 jumped, **0.5 % snapped** (bar 1 %), 0 wall cut, **3.1 % cramped** (bar 5 %),
  0 eye in the land. (The stops are a long way from the camera's route, as before.)
- `cargo fmt --all`; `cargo clippy --release --workspace --all-targets` has nothing in `stops.rs`, `pilot/mod.rs` or
  `underfall_stops.rs`.

## Pictures

1. `1_wake_spot_cairn_on_the_landing.png`: from the wake spot (`SHOT_AT=-21,24,100 SHOT_YAW=2.72 SHOT_PITCH=-0.42`),
   the landing's cairn is the grey rock at the foot of the fighter's left shoulder, 15 m off and 9 m down.
2. `2_lookout_knoll_in_the_shallows.png`: the lookout at (42, 374) from the way (`30,366,100`, yaw 0.57): a heap of three
   boulders at the water's edge, the high one behind; the shoal stop at (42, 403) is at the right.
3. `3_cairn_on_the_east_bank.png`: the fallen pair at (67, 114) from the way (`57,106,100`, yaw 0.66).
4. `4_cairn_on_the_third_terrace.png`: the cairn at (-41, 53) on the 18 m terrace (`-26,57,100`, yaw -2.88): a turned rock with
   a step boulder, against the riser.
5. `5_lake_shelf_on_its_shoal.png`: the same stop as stops6's picture 6 (the shelf at (6, 437), `20,431,100`, yaw 2.84, was
   (10, 435) in round 6): the outlying and middle rocks, the mound, and the shelf laid on it.
6. `6_cairn_on_the_second_terrace.png`: the cairn at (-40, 42) on the 27 m terrace (`-27,45,100`, yaw -2.88), a pair.

## Plain faults

- **The shelf's slab is still a (turned) box.** On the lake mound it reads as a flat stone laid on rocks, which it is, but the
  top 0.5 m of that picture is the one square-looking thing left. A turned `Shape::Box` is all the sim has for a slab;
  the Look lead's `forms` could draw a `Turned` Rock as a slab with a worn edge.
- **Only one lookout now (the shallows' at 374).** A tall knoll cannot stand on a terrace under the free-fall rule
  (`EDGE_ROOM`), so the landing's and the plain's lookouts of round 6 became cairns: from the wake spot the stair's
  stops are small (2.6-2.8 m) and the great fall is looked at from the lake only.
- **Picture 1: the landing cairn is small**, 15 m away and partly behind the fighter's shoulder (turning the
  camera clears it, but then the terraces' edge is lost). Nothing else of the stair's stops can be seen from the wake spot.
- **Picture 3: the fighter's health is down** (about 60 %): something on the east bank, where the herd works, hurt it
  before the frame was taken. The cairn is clear.
- **Picture 5 and 2: the fighter swims** (the stop is in deep water); the rocks read against the far shore, and the
  outlying rock is nearly the water's colour.
- **The shoals are big**: a mound's crown has to hold the stop's rocks, so a shoal is 10-14 m across with its outlying
  rock (the old plinth was 6 by 7.6 m). The lake's stops do not touch the way (`WAY_CLEAR` is asked of the shoal's
  real reach) but they take up more of the water.
- **A boulder's side is a cylinder to a body**: the sim pushes a body out of a `Round` solid at its widest radius, so
  the crown's 78 % is only where a body stands, not how far a shoulder reaches. A body cannot stand on a boulder's
  slope as the drawing suggests, only on its top disc. Walking round one is free; climbing one is by jump (tested).
- **No picture of the notch** (the one at 61, 76 is on the herd's flank, as in round 6, and was not retaken).
- Pictures are 2.5 minutes each on lavapipe; a shot occasionally fails when two Xvfb starts collide (retaken).
