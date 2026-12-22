# Round 10, water: the land against the water, a way back up, a hang

Branch `wt/water10`. Level data in `crates/sim/src/underfall/` (`scramble.rs` new, `debris.rs`);
tests in `crates/sim/tests/underfall_water.rs`, `underfall_scramble.rs`, `underfall_hang.rs` and
`crates/play/tests/walk_back_up.rs`. Nothing of the Engine lead's was touched (`water.rs`, tuning,
`arena::Terrain`, `aim.rs`, `valley/land.rs`), nor `course.rs`.

## 1. The land against the new water (`tests/underfall_water.rs`)

The Engine's water: a knee (0.44 m) walks, a waist (0.89 m) slows, over 1.6 m a body swims at 0.3 of
a walk, and climbs out onto ground or a stone within 0.8 m of the surface.

**a. The ways are dry.** The deepest water over either way, stone counted, at every half metre of
`stops::ways` (from the stair's foot) and `layout::OTHER_WAY`, is **0 cm** (the knee is 44): the
bridges stand 0.5 to 1.6 m over the lake. The same measure along the straight line across the lake
says 3 m, so it can tell. The real Novice walks both ways, the main one from the foot of the
terraces to the apron's middle, and never swims, never has water over its feet.

**b. The apron and every edge of the ways can be climbed onto.** The brief said "3 m off the
apron's rim"; **there is no deep water there**: the apron is ringed by shallows 13 to 15 m wide on
nine sides of twelve (18 m on one, 35 and 45 m on the last two), nowhere over 0.6 m for the first
8 m. So the test puts the real body in the **nearest deep water in each of twelve sectors** round
the apron and has it find its way onto the apron by the engine's own rules: all 12 do. And from
**every cell of deep water within 12 m of either way** (734 of them) the real body gets onto the
way: 734 of 734.

**c. Nothing strands a swimmer.** A one-metre sweep of the lake (x -220..220, z 100..620, 228,800
cells, 66,661 of them deep) with the Terrain: a cell is deep at 1.6 m of water; a bank is ground
within 0.8 m over the surface (a stone only if it breaks the surface, because `water::buoy` pulls a
swimmer off a submerged top as she climbs it: see "For the Engine lead"); stone that stands out
higher than a swimmer climbs is a wall, tested at the height of her feet. **Before (= after, nothing
had to change): 0 deep cells without a bank that leads to the ways.** The longest swim to a bank is
**79 m** (37 s at the swim's 2.1 m/s), in the south-east corner by the fall, so the lake is a real
obstacle and no more. The real body, put in the water on a 16 m grid and **under everything that
hangs over it** (385 swims, 127 of them under the overhangs, islands and the course's hung stones;
once at a 6 m grid, 1,990 swims), follows the sweep's way home and stands on the ways: 0 fail. When
the real body is held on a step the sweep believed in, the step is struck from the map and she tries
another way (what a person does): **3 steps in all were struck**, all of one kind (a flared stone
standing 0.6 m out of the water, climbed from no side that matters; see below), at (-18, 570), (-12,
559) and (14, 493). None is anybody's only way.

**d. The land bridges** have no stretch deeper than the knee (a), so `layout::CROSSING` was not
touched.

Nothing in the level was changed for any of this. **What it cost to find that out:** the first
sweep said 215 of 426 real swims failed. Each was a mistake of the sweep's model (a stone it saw
as a bank, a body pressed against a wall it did not see), not of the level; the model is now
what the engine does, and the test that runs is the strict one.

## 2a. The way back up from the plain (`scramble.rs`)

The ledge under the wreck can be climbed back **by the heaps** (`debris.rs`: three treads of 2.25 m and
a last rise, against each of the Lip's face and the three terraces', at x -21 and 79): the real
Novice walks them from the third terrace to the landing (`tests/underfall_scramble.rs`). **But the
fifth face, the plain's eight metres under the third terrace, has none**, and a walker on the plain
could not get back at all. And `goto` could not even try, from the plain or from (-31, 65) on the
third terrace: `play`'s `reach` grid, asked at frame zero, looks for the next top two metres over the
last (its `CLIMB` says 3.9, its probe says `h + 2.0`), and the heaps rise 2.25: "a face 8 m high
lies across the way".

**What was built: four stairs of five slabs of fallen rock**, one against each face (the plain's to the
third terrace, then the second's, the first's and the footing's), at **x -72 to -58**, 40 m west of
the heaps and 55 m from where you wake, off the first look (the herd and the fall are ahead). Rises of
1.6 m (the plain's face is 8 m) or 1.8 m (9 m), against a Novice's tier of 3.0 and the grid's 2.0;
slabs 3.7 to 3.8 m across, 3.5 m apart along the face (a 27 degree climb), turned a few degrees so
it is a pile and not a ruled stair; the four go east, west, east, west up the same 14 m of the faces
and the last ends on the footing at y 36, which runs 25 m east to the landing and the wreck.

**It was first built as round boulders 2.1 m apart (a 40 degree climb) and failed the camera:**
camcheck cramped 7.2% (the walking camera goes inside the steps). The heaps are the same: **7.5%**
(measured on the route up them; they were never checked). On 3.5 m slabs: **cramped 0.3%, snapped
0.0%**. The grid sees the way because rectangles tile the row of its 2.5 m cells where the round
tops left gaps it fell into (boulders 3.5 m apart, rounds touching, and 2.1 m apart both
failed).

Tests: the real Novice climbs from the plain to the wreck's pieces (1,701 frames, 28 s) and comes down again
(`underfall_scramble.rs`); every slab is a Novice tier (rise <= 3.0, gap <= 4.5, top >= 3 m); `goto`
is no longer refused at frame zero from the plain or from the third terrace, and climbs the first
slabs leg by leg (`play/tests/walk_back_up.rs`). **`goto` still does not find the stair by itself
from a distance:** its search for hops is on rings out to 9 m, and its first test is a straight
walk at the goal; the stair is 30 to 40 m off the wreck's line on purpose. A walker who has looked
round goes to it and then `goto`s up it. (Placing it on the line to the wreck would have put it in
the first look.)

## 2b. The hang at y 9.5, found and fixed in level data

**Reproduced exactly with the sim.** Standing on the second terrace at map (-30.96, 18.1, 58.5) and
walking toward +x +z with W held, a body falls onto the heap's west flank and stops, 0.47 m over the
third terrace, at **(-25.33, 9.47, 64.02)**, `grounded` false, velocity zero, for as long as it is
left (`tests/underfall_hang.rs`, `the_walk_that_hung_a_blind_walker_lands`).

**Cause:** it is a **ledge hold**. The engine lets a body falling beside a box catch its top edge
(`Terrain::ledge_near`) and holds the edge whether or not there is room to climb onto it
(`Terrain::room_on_top`'s question, asked only when the climb begins). The heaps' treads were each
narrower than the one under, so each lower tread's top showed along the flank as a strip 0.1 to 0.6
m wide beside the next tread's wall: here a rim at (-24.76, 11.36, 64.02) whose stand place was 6 cm
inside the next tread's wall. Pressing into the wall (what `goto`'s forward is) does not climb it;
pressing away drops the body; shuffling 0.1 m along the edge and then in climbs it. A person finds
that; a forward walker does not, and nothing lets go.

**Measured:** walking bodies off every tier on a lattice round the heap in four directions, **326 of
15,832 ended hanging from a rim that pushing into its wall did not climb** (2%).

**Fixed in level data** (`debris.rs`): each tread is now 0.5 m wider than the one under it on each
flank, so the body that would hang from a lower rim has the tread above in its head and there is no
rim to catch. **0 of 15,832** on the same lattice, **0 of 21,548** over the heaps at x -21 and
79, and 0 over the scramble. `tests/underfall_hang.rs` keeps it (9,900 walks, 33 s; with the
old widths it finds 35 on a coarser lattice and the exact walk above fails). Other things tried
and not kept: the same width all the way up (319 stuck: the flush seam is an edge too), three
separate blocks (207).

**Not mine to fix, and left:** the same hold is there wherever a rim has no room on it. The sweep
over the heaps' region found **3 of 21,548 walks** ending on the first terrace's front rim at (-54.25,
27.0, 43.5), a notch of the tiled outline where the stand place is unsupported (`ledge::slices`,
`tests/underfall_rocks.rs`). See "For the Engine lead".

## 3. Pictures (the quick eye from the Novice's camera, `play` example `shots10`)

`cargo run --release -p play --example shots10 -- docs/world/water10` writes them. In the quick eye
the body is the blue cylinder and the water is flat cyan.

1. `1a_swimming_to_the_apron.png`: afloat, 13 m off the apron's east rim, the apron a green strip
   at the waterline ahead. `1b_wading_onto_the_apron.png`: in the shallows 4 m off the south rim.
2. `2a_the_way_back_up_from_the_plain.png`: the foot of the plain's stair, the slabs going up the
   face. `2b_the_whole_pile_from_the_plain.png`: from 30 m out, the four stairs and the faces.
   `2c_the_top_of_it_and_the_wreck_beyond.png`: standing on the footing at its top, the way east to
   the landing, and the wagon.
3. **The retake the coordinator asked for**, the approach to the fall from the main dry way with the
   rubble in view: `3_the_approach_with_the_rubble.png` (from (5, 470) on the main way, the fall
   ahead left and the rubble's boulders small at the right edge), `3b_the_approach_closer.png` (from
   (5.5, 500)), **`3c_the_rubble_framed.png`** (the same place turned 12 degrees to the right: the
   rubble is the grey heap at the waterline, centre right; the fall's foot at the left edge).
   The rubble is 100 m west of the apron and 100 m across and low (4 to 5 m): from the main way
   it is never large. It is in view at the end of the way; it does not frame the approach.

## Checks

`cargo fmt --all`: clean. `cargo clippy --workspace --all-targets`: nothing in the files touched.
`./scripts/versus-check.sh`: PASS (51 test names, 48 s; TIMING OK). `cargo test --release --workspace
--no-fail-fast`: **2,964 passed, 0 failed, 35 ignored** (an earlier run found two failures, both the scramble's
(`underfall_rocks`: a terrace "open to the sky"; `far_goal`: a goto whose way had changed), mended as above). camcheck (`cargo run --release -p view --example camcheck -- underfall
...`, from 15 to 52 m for what is underfoot):

| Route | Frames | Cramped | Snapped | Result |
| --- | --- | --- | --- | --- |
| the apron, 7 stops round it | 1,688 | 1.3% | 0.1% | PASS |
| the way back: the plain, 20 slabs, the footing, the landing (24 stops) | 4,795 | 0.3% | 0.0% | PASS |
| (for comparison) the heaps at x -21, third terrace to the Lip's foot | 1,729 | 7.5% | 1.2% | not run before |

## For the Engine lead (fixed 2026-12-21 on `water-exits`: see `docs/design/feel-log.md`; the text below is as it was found)

1. **A swimmer cannot climb onto a stone whose top is under the surface** (top between 0.8 m under
   it and level). `water::bank_at` raises her to the top (it is above `from.y + step_over`), then
   `buoy` sees her pos below the surface and her centre not yet over the stone, and puts her back at
   `surface - water_float` (1.3 m): every frame, for ever. Repro: a swimmer at
   (-22.79, -0.69, 572.0), W held toward +x, against the stone `Box x -22.29..-18.87, y -10..-10 cm,
   z 571.6..576.2` (map metres; its top is 10 cm under the surface): she does not move. A stone
   whose top breaks the surface climbs. Tops between `surface - float` and `surface - float +
   step_over` (-1.30 to -0.80 m) are a plain wall: one box, at x -39.4..-35.4, z 572.2..577.1, top
   -1.19 m.
2. **A stone that flares is not found by `bank_at`.** The probe is `body_radius + water_climb_reach`
   ahead (0.47 + 0.19 m) and the swimmer is stopped by the stone's waist, which is wider than its
   top. Repro: swimmer at (13.84, -1.3, 492.53) facing +z, against the `Round` boulder at
   (14.28, 494.22), foot radius 1.4 at y -2.75, top radius 1.05 at y +0.61: the probe falls 5 cm
   short of the top disc and she is stopped there. (Two more in the same place, 3 in all.)
3. **A ledge hold with no room on top has no way out for a forward-walker** (2b above). The easy
   remedy would be in `ledge_near`: refuse an edge whose `room_on_top` fails unless something is
   over it (the shelf under a roof it was meant for); or let go after some frames of "into the wall"
   that does not climb. Repro: second terrace, (-30.96, 18.1, 58.5), W held toward +x +z for 80
   frames (with the heaps' old widths, `debris.rs` before this branch; the `50` in `let half = base + (k - 1) * 50` at -40 reproduces it): hangs at
   (-25.33, 9.47, 64.02) from the edge (-24.76, 11.36, 64.02), normal -x. Left in level data: 3 in
   21,548 walks on the first terrace's front rim at (-54.25, 27.0, 43.5).
4. **`play`'s reach grid sees rises of 2.0 m, not its `CLIMB` of 3.9** (`g.height(.., h + 2.0)`):
   every stair of 2.25 m (the heaps) is a "face" to its frame-zero check, and its margin is 40 m past
   the two ends, so a detour further round than that is "shut". (`goto`'s own search sees hops of 2.3
   within 9 m.)

## Plain faults

- `goto` still cannot find the scramble from the wreck's line (above); only a walker who goes to it.
- The first look's camera framing of the rubble (3c) is a small heap: 4 to 5 m high at 100 m.
- The sweep's model is mine (a metre grid, walls tested by `Solid::covers_at` at the feet and the
  chest); it is made honest by the real body in the same test, not the other way about, and it
  took six rounds to be (see c).
- The scramble adds 20 solids to a plan the course lead is also changing; it is appended last in
  `plan()` so no index moves. The terrace test (`underfall_rocks.rs`, "open to the sky") lets it
  stand where the heaps do.
- `underfall_hang.rs` takes 33 s and `underfall_water.rs` 22 s; the 6 m grid of 1,990 swims is 90 s
  and is not in the suite.
- The camera check of the apron's own route skips 410 frames "inside a solid" (the stops lie among the
  course's foot stones); the 1.3% is of the rest.
- The pictures are the CPU quick eye, flat colour, not the lit game: not looked at lit.

I followed these principles for this: **L1** (the pile is a stair against four faces, a heap, not a
corridor, with a second way back off the first), **L2** (it is off the first look: 55 m west, the
herd and the fall stay ahead), **L3** (camcheck on the apron and the way back, 0.3% and 1.3%
cramped; the heaps found at 7.5% and the stair rebuilt to 0.3%), **L9** (every slab collides as it
looks), **L10** (the pictures and the camera check are from the fighter's own camera), **L12**
(every rise is a Novice tier: 1.6 to 1.8 m against 3.0), **D1** (planned on measurements of the
faces' fronts), **D3** (fmt, clippy, versus-check, the tests, the sweep walked by the real body,
camcheck, the eye pictures), **D4** (the play tool's `goto` loads it and climbs it), **D5** (this
report), **D6** (this line). **Set aside:** L11 for the stair (nothing is on it: it is a way,
not a place), and the lit-game drawing profile (not run here).
