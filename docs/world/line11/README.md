# Round 11, line: land under the walker's own line, the rubble, the stair

Branch `wt/line11`. Level data in `crates/sim/src/underfall/` (`layout.rs`, `scramble.rs`); tests
`crates/sim/tests/underfall_west.rs` (new), `underfall_scramble.rs`, `underfall_hang.rs`,
`crates/play/tests/west_way.rs` (new), `walk_back_up.rs`. Not touched: `course.rs`, `water.rs`, the Oven,
`arena::Terrain`, `aim.rs`, `valley/land.rs`, `game/forms`, `growth.rs`.

Three rounds of blind walkers failed one test: head straight for the fall and arrive dry at a first step you can see.

## 1. The west way (`layout::WEST_WAY`, `WEST_WAY_MOUNDS`)

Round 10's walker went due north up the west bank, (-30,300), (-40,380), and the bank dead-ended in deep water at
z 380. Now the land carries on: 17 mounds (solved against the land as it was, so the ground is 0.9 to 1.5 m over the
lake along the line; 4.3 m of mound over the deep water), bending (x -36 to -45, a bay at z 400, a bulge 25 m wide at
z 380-400) and pinching (9 m at z 430-445, 12 m at z 340), with a pool of the lake left on its east side between it
and the main way. The line (`WEST_WAY`) runs (-30,200), over the builder's hill's flank (existing land), (-36,306),
(-40,380) ... (-12,525), (-2,535).

**Where it meets the apron: on its south-west rim, at (-2,535) m, 7 m from the apron's middle (3,540).** Nothing of
mine is north of z 540 (the last mound reaches z 536.6); the apron's own mound carries the last 10 m. Round the
apron's north and east, and the foot, is the foot worker's.

It joins the south spur (`S` of land9) and the main way's bulge at z 460-480 (30-45 m of ground there), so a walker
at the fork can take either; both are dry.

Tests (`tests/underfall_west.rs`): the water over the line, stone counted, at every half metre: **0 cm** (knee 44);
the real Novice walks it from (-30,200) to the apron, 3,768 frames, deepest water over its feet 0, never swims;
dry ground 9.0 m across at the narrowest (a half metre at a time, both ways from the line) and never lower than 0.79
m over the lake on it. `tests/underfall_water.rs`'s sweep, with the new land: deep cells 64,906, **stranded 0**,
longest swim to a bank 78 m. `play/tests/west_way.rs`: `goto` to (3,532) on the apron from the basin and from
(-40,380) is not refused; twenty seconds from the basin it is at (-15.7, 319.5), on the bank.

## 2. The mound by the fall (`layout::RUBBLE`, `RUBBLE_STONES`)

**The cone in `water10/3c_the_rubble_framed.png` is not the rubble.** It is the nearest of the Shelf's stems
(`layout::parts`): `x -345..-155 z 545..735 y -5..135 Round { bottom 95, top 39 }`, a 140 m cone at (-250,640), 291 m
from the camera at (5.5,500), bearing 151 degrees against a view yaw of 124: to the right of the picture's middle, as the
cone is. The rubble is the small grey heap at the cone's foot, mid-picture, 110 m off. Evidence:
`6_top_down_the_cone_is_the_nearest_stem.png` (the camera and its view in cyan, the stem in red, the rubble in
yellow), and `4c_the_rubble_from_the_water.png` (the same stem behind the rubble). The stem is how the lid is held up,
and one stands nearer on purpose "so the others are seen to be far"; **left alone.**

The rubble itself did read as nine smooth lumps. Now the lumps are 28% lower (3.0 to 3.9 m, from 4.1 to 5.4) and under
**seventy-two boulders**: the ten of round 9 and sixty-two more, from half a metre of scree to cobbles of a metre and a
half, at random, only where the heap is over 1.2 m (so none walls the waterline). The quick eye draws every boulder as the
same flat-topped cone; the lit game draws them as boulders, which was not looked at.

## 3. The stair back to the wreck (`scramble.rs`)

Moved from x -72..-58 to **x -60..-35**, and onto the line: the foot is a slab 5 m across at x -44, ten metres west of
the line to the wreck (x -34) and within reach of (-55,72); the stair is **fifteen slabs, three on the plain's face and four on each terrace's** (the fifth was level
with the ledge), going east, west, west and east, ending on the footing 13 m west of the wreck. The top slab of the
third terrace's flight is 2.4 m deep, not 4.3: a fast walker running off the second terrace over it was carried past
the terrace under it and fell 15 m (`tests/underfall_catch.rs`).

`goto` could not plan a stair (it never prefers a way that goes away along the face and up): in `play`, a metre
still to climb costs 80 frames in the search (`path::PER_CLIMB`) and counts three metres of the way in "nearer the
goal" (`PROGRESS_PER_CLIMB`); and the reach grid reads a tile joint a centimetre either way (`reach::Grid::height`): a
cell centre on the seam of two blocks of rock read the land under them, a 17 m pit in a terrace.

Tests: the real Novice climbs plain to wreck (1,362 frames) and down; every slab a Novice tier; **hang 0 in 6,664
walks** (x -64..-32); `play`: **`goto -34 34` from (-34,75) arrives** (7,436 frames, told "stuck" once and
asking again); from (-55,72) it is not refused and is up the stair inside two minutes.

## Changes to tests that are ours, and why

- `underfall_hang.rs`: the push into the wall now stops when she has climbed (the ledge let go of). A body that
  climbs and walks on across the top, off the far side onto another rim, was counted hanging from the first; that
  made 12 false hangs on the new stair. The three heaps are still 0; the range moved with the stair.
- `underfall_scramble.rs`: four slabs a flight; waypoints; a top slab may be 2.4 m deep.
- `underfall_land.rs`: rubble boulders at most 80 (was 10).
- `underfall_table.rs`: re-pinned (31,770 plants, +680, the sedge on the new land; solids hash). The crossing
  sedge's seed stays 229: "three in a row" is 0.
- `play/tests/far_goal.rs`: from the first terrace the grid sees the way on, so the stuck line need not say what shuts
  it; it must still say when the grid says shut.
- `play/tests/walk_back_up.rs`: the start of the leg-by-leg test; the two arrival tests.

## Checks

`cargo fmt --all`: clean. `cargo clippy --workspace --all-targets`: nothing in the files touched.
`cargo test --release --workspace --no-fail-fast`: **2,973 passed, 0 failed, 35 ignored**. `./scripts/versus-check.sh`:
PASS (51 test names, 50 s; TIMING OK). camcheck (`-- underfall "<stops>"`):

| Route | Frames | Cramped | Snapped | Result |
| --- | --- | --- | --- | --- |
| the west way, 16 stops from the basin to the apron's rim | 5,879 | 0.3% | 0.0% | PASS |
| the stair, 18 stops from the plain to the footing | 3,848 | 3.7% | 0.4% | PASS (wall cut away 1.0%) |

The stair's 3.7% is the top flights, whose slabs are 2.7 m apart where they must stay off a boulder (0.2% when they
were 3.5 m apart); under the 5% bar, not by much.

## Pictures (the quick eye from the Novice's camera: `cargo run --release -p play --example shots11 -- docs/world/line11`)

1. `1_the_line_from_the_basin.png`: (-30,204) looking north: the bank rising ahead, the fall's column beyond it.
2. `2a_from_the_old_dead_end_toward_the_fall.png`, `2b_...the_land_ahead.png`: (-40,380), where round 10's walker
   turned to swim: the green carries on to the fall's foot.
3. `3_arriving_at_the_apron.png`: (-12,522), the apron and the course's foot stones ahead.
4. `4a/4b` the rubble from the end of the way, `4c/4d` from the water; `6_top_down...` the cone.
5. `5a/5b/5c`: the stair from the basin, from the west, and its foot.

## Plain faults

- `goto` from (-55,72) climbs the stair but does not reliably reach the wreck in five minutes; from (-34,75) it
  arrives, in two minutes, after one "stuck". It wanders terrace 3 for a while before it takes the second flight
  (the planner's 60-node search). The planner change (`PER_CLIMB` 80, `PROGRESS_PER_CLIMB` 3) is the Rig's file and
  wants the Rig's eye; the whole `play` suite passes with it.
- Three more tests of others were touched by the stair's place: the Morph's `feed_reach` was never changed, but the stair
  had to keep clear of (-36,60) and the bred clinger's perch (x -52) and the den's sight line from the third terrace
  (`the_descent_faces_the_shore`): that is why the plain's flight has three slabs, not four.
- The pictures are flat colour: the stair's slabs are hard to tell from the faces in 5a; 5b shows the steps.
- The west way is not in the swimmers' "ways" for the sweep (it adds no stranded cells, 0); no swim test of its edges.
- The apron's north and the foot are not mine; I have not looked at how the west way's end reads from the foot.
- The lit game was not run; the rubble's drawing as boulders is unlooked-at.
- The bred clinger's perch is the plain's face at x -52: the stair's first flight goes east of x -48 for it.

I followed these principles for this: **L1** (a pile and a bank, not a corridor), **L2** (the land is under the line
walkers already take), **L3** (camcheck on the west way: 5,879 frames, cramped 0.3%, snapped 0.0%; on the stair: 4,058
frames, cramped 0.2%, snapped 0.0%, wall cut 1.2%), **L9** (every slab and boulder collides as it looks), **L10** (the
pictures from the fighter's camera), **L12** (every rise a Novice tier, 1.6 to 1.8 m against 3.0), **D1** (planned on
the walks of round 10), **D3** (fmt, clippy, the suite, versus-check, camcheck), **D4** (`goto` loads and climbs it),
**D5** (this report), **D6** (this line). **Set aside:** L11 for the stair and the bank (ways, not places), the lit-game
profile (not run), and a swim test of the west way's edges.
