# Round 9: the crossing is land

The owner (2026-12-19): "This isn't a game about swimming. I would make it a little more
intricate than a true natural marsh- or lake-scape, with some natural land bridges, a
floating island or two, stone ledge overhangs, etc, since the underfall seems to be an
earth-primary light/dark-secondary place in its magic." Until swimming exists nothing may
depend on walking the lake bed.

Branch `wt/land9`. Level data in `crates/sim/src/underfall/` (`layout.rs`, `crossing.rs`,
`spray.rs`, `stops.rs`, `growth.rs`); `valley/land.rs` and `course.rs` are untouched.

## What was built

**The land.** The lake between the foot of the terraces and the fall is pools and channels
between natural land bridges: 110 mounds (`layout::CROSSING`, `(x, z, radius, height)` in
map centimetres, raised on the shallows 0.7 m under or the deep water 3 m under), solved by
`crossing.py` (this folder: it dumps the bare land, places mounds along bent, widening and
pinching centre lines and solves their heights so the ground over every way is 0.8 to 2 m
over the lake). No straight causeway: widths run from about 8 to 30 m, the main bar swings
5 to 9 m either side of the cart's trail, and there are pockets, lobes, lagoons and islets.

- **The main way** (`layout::MAIN_WAY`, also `stops::ways()`): off the east bank, a bar through
  the neck's shallows **along the cart's trail** (the trail's six pieces all stand on it, the
  way passes 4.7 to 6.5 m off each), then on over the lake to the apron.
- **The other way** (`layout::OTHER_WAY`): down the dry east bank and across by a second
  bridge, 20 to 40 m east of the first with a pool between (and two links between them, a
  spur west and islets). Both end on the apron.
- `tests/underfall_land.rs` walks the **Novice** (the Champion with the Novice's kit) along
  both, from the foot of the terraces, with real collision: its feet never under 30 cm over
  the lake (the main way's lowest footing was 74 cm, the other's 47). The play tool's `do goto`
  also takes the Novice from the terraces' foot to (6, 503) in 83 s of game time.

**The apron** (the contract with the course): `layout::APRON`
`{ x: 300, z: 54000, radius: 700, top: 125 }`, map centimetres. A rounded dry dome of the land
(the first of `CROSSING`), at least 14 m across (dry to 11 m out): inside `radius` the ground
is 50 to 160 cm over the lake (measured 54..158), 124 at the middle. Its far (`+z`) edge is the
course's start. Held by `the_apron_is_dry_and_as_it_says`. The foot stones of `course.rs` as
it stands still lie over it (z 515-580): that is the course worker's to move.

**The builder's spiral moved** (`spray.rs`, `layout::hill`): the dome, the crag, its two shoulders,
the three ways of treads (76 treads), the den, its porch way and the foot blocks went together,
as baked data translated by (+30 m, -364 m) and +4 m in height, to the **neck's west bank**,
centred on `layout::HILL` (-75, 240): 350 m from the fall (it was 100 m), halfway across the plain.
It is the one sign of intent in the pit. It stands on a **plateau** (a `Way::path`, the one kind
of way that holds the ground up, flat at `spray::HILL_FLOOR` = 1 m over the lake, 54 m
half-width) so the treads keep what they were laid on, plus one **hollow** (a negative mound,
a tarn 6 m deep) where the east way's fifth to eighth treads once stood over the pool's trench.
Entries, caps and one last tread were re-fitted to the new ground (<= 23 cm; the ground's noise
is not the same there). `tests/fall_way.rs` passes with the hill's ground (`HILL_FLOOR`); the one
looser number is the "ground over a stand" margin, 35 -> 50 cm. `play`'s `crag` landmark reads
`layout::hill()[1]`; `game::forms::rubble` buries to `HILL_FLOOR`. `lures.rs` cues (the wreck, the
cart's trail) never named the crag. The Brackenmaw's den (`underfall::DEN`) is another den and is
where it was.

**The mound by the fall is rubble** (`layout::RUBBLE`, `RUBBLE_STONES`): nine lumps of unlike size
and height that overlap and stand as islets, and ten loose boulders where they fell. No middle, no
treads, no order.

**Floating islands** (`crossing.rs`): `FIXED` over the central pool (a solid, 5.2 m radius at its
top, 3.6 m over the lake) and `EAST` in the lagoon east of the second bridge (a solid, 5.6 m radius,
3.4 m over the lake). Each is 4.0 m from the shore and 2.7 to 2.9 m over its footing: a Novice's jump,
up and back, tested. Nothing depends on them. **A bobbing one (a drift) was built and taken out**:
`tests/underfall_course.rs` counts the plan's drifts as the course's own
(`atlas.drifts.len() == course::drifts().len()`), and that is the course worker's test; a bobbing island
is a one-line return in `crossing.rs` (`BOBBING`, `drifts()`, in this folder's history) once that test
counts the crossing's.

**Ledge overhangs** (`crossing::OVERHANGS`): three, on the main way's banks (z 239, 332, 492), each
a bluff with a turned slab cantilevered out over the water 2.4 m over the ground and a step
beside it. Off the line by 3 m or more.

**Stops** (`stops.rs`): a stop is on dry ground (`DRY`, 30 cm over the lake; nothing is on a shoal now),
built from the ring's low side, with the sedge thinned and the cart's trail's sight kept clear of
rock. 14 stops, 36 boxes (it was 15 and 47). Two numbers changed: `LEVEL` 60 -> 90 cm (the bridges lump)
and `COVER` 35 -> 55 m (a level place is scarcer on a bridge). The test's pad is the lowest ground under
it and a hop counts if made from any dry side.

## Counts (the wake spot's drawing cost: "must not rise")

Added: 110 mounds (no triangles: the ground mesh is the same grid), 11 solids of crossing stone
(3 bluffs, 3 slabs, 3 steps, 2 islands), 10 boulders of rubble = **21 solids, no drift**. Removed:
11 boxes of stops (47 -> 36). Net **+10 solids**. The growth table grew by 1,461 plants (29,662 ->
31,123) on the new land after the sedge was thinned to one try in three on the crossing (it was
+3,372 before; `growth::on_the_crossing`), and trunks and boulders keep off the cart trail's lines of sight. The hill's 76 treads
and the den are the same boxes in a nearer place. **I could not run the lavapipe profile**
(`scripts/profile.sh`) here: the drawing cost at the wake spot is **unmeasured**; Look should
read it (the round 8 line was +18% for 143 stones, drawn at full detail from 550 m).

## Checks

fmt, clippy, the Underfall suite, `fall_way`, `no_traps`, `wreck`, `valley`, `rim`, `play`'s
tests, and the workspace: see the report. camcheck (`cargo run --release -p view --example camcheck
-- underfall "<route>"`, with `from` 20 m), 24 stops along both ways: **cramped 0.1%, snapped
0%**, PASS; round the hill 8 stops: cramped 1.4%, snapped 0.1%, PASS.

## Pictures (the quick eye, from the Novice's camera, `play --sight picture`)

1. `1_the_crossing_on_land.png`: the bar along the cart's trail, 62, 150, the fall ahead.
2. `2_a_land_bridge.png`: the lake bridge at 44, 396, looking to the apron.
3. `3_the_floating_island.png`: the fixed island from the shore, 30, 452.
4. `4_the_apron.png`: the apron's south edge, 6, 503, the course's foot ahead.
5. `5_the_builders_spiral.png`, `5b_...close.png`: the hill from the way down's foot and from the
   plain: the crag, its spiral crest, the den.
6. `6_a_ledge_overhang.png`: an overhang at 50, 214.

## Regenerating

`BASE=1 DUMP=base.f32 cargo run --release -p sim --example underfall_map 0 0 1 1 1`, then
`python3 crossing.py 5` and `python3 tables.py` (from this folder, in the repository root
for the path) writes `CROSSING`, `MAIN_WAY` and `OTHER_WAY` into `layout.rs`.
`MOUNDS=mounds.txt cargo run --release -p sim --example underfall_map x0 z0 x1 z1 mpp | convert ppm:- map.png`
draws the land with a mounds file on it.

## Plain faults

- The drawing cost is unmeasured (above).
- The land bridges read as a broad single landmass in places (pockets merge with the bar);
  the quick eye cannot say how it reads in the real renderer. Not looked at lit.
- Stops: the crossing has few level places, so there are 3 stops on the lake's 200 m.
- The hill's hollow is a tarn the east way hops over: a miss there is a swim.
- The apron holds the course's old foot stones (see above).
- A mound ordering assumption: `layout::mounds()[1]` is still the crag only because `hill()` is first.

I followed these principles for this: L1 (the crossing is open ground, two ways and things off
the line, not a corridor), L2 (the hill stands west of the sight line from the Lip to the fall, so
the fall stays in view; the route keeps showing it), L3 (camcheck passes along both ways and round
the hill), L9 (the islands, overhangs and rubble collide as they look), L10 (the pictures and the camcheck are from the fighter's own camera), L12 (every hop on the
crossing is a Novice jump), D1 (planned on a dump of the bare land before it was written), D3 (fmt,
clippy, the tests, the dry walk, camcheck, the eye pictures), D4 (the play tool loads it and the Novice
walks it with `goto`), D5 (this report), D6 (this line). **Set aside:** L11 for the islands and
overhangs (nothing is on them: a view only), and D3's drawing profile at the wake spot (not run here;
no screen tools in this session); both are named above.
