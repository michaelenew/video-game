# The foot, round 11: no side of it is a wall to somebody arriving

Built in `crates/sim/src/underfall/course.rs`; held by `crates/sim/tests/underfall_course.rs`. Why
(`docs/world/playtests/round10/README.md`): a blind walker swam to the foot from the north-west, stood in the water at
(-13, 548) m facing the low boulders (6 to 7 m over the bed, a wall from the water), and jumped at them twice. The first
steps were on the apron, out of its view. Water has depth now: a body over its head swims, and climbs out onto ground or a
stone whose top is within `water_climb_out` (0.8 m) over the surface; a stone whose top is under the surface cannot be
climbed from a swim (the Engine's known fault), so no step top is put under it.

## What changed

| | round 10 | round 11 |
| --- | --- | --- |
| a place to climb out of the water | the apron only | **the shore**: 12 broad plates (`Course::shore`, `SHORE_TOP`), tops 0.35 to 0.69 m over the surface, 6.6 to 8.3 m across, round the foot's water side from the south-west by the west and the north to the east, each a hop (2.5 to 3.3 m) from the last, hugging the foot's outline |
| from the shore onto the arms | none | the plates meet the west braid's stone (brought down to 3.53 m over the surface, `BRAID_LOW`, from 4.01) and the first low boulders (245); **two boulders up the north-east side** (`Course::ramps`: 3.20 and 5.90 m) reach the third step (7.40) |
| the spire | 1, 20 to 35 m from the lookout | 1, **37 to 45 m out** (`SPIRE_FAR`): the ring runs where it stood |
| stands / solids | 102 / 113 | **116 / 127** (+12 plates, +2 boulders) |
| foot stands | 19 | 33 |
| ways up the foot | 48 | 192 (the plates are starts too) |

The plates are hung stones of the foot (`Sort::Float`, 0.9 m thick, the line's own plate: three bands to draw), so they leave
the bed open. The two ramp boulders are on the bed, meet the third step at their feet, and keep the lane rule
(`lane_free`). No round Rock solid is over 12 m (the tallest new stone is 5.9 m over the surface and 10.4 m from its foot).
The rule for the plates is the foot's own: a hop is a rise of at most 3.0 m (`TIER_RISE`) and a run of at most 4.5 m.

## The every-side test (`no_side_of_the_foot_is_a_wall_to_somebody_arriving`)

From the lookout, at every 15 degrees (0 east, 90 north, 180 west, 270 south), a line is walked in from 45 m off, with the
body's width, and stops at the first thing the foot has in the water at a swimmer's height (a stone on the bed, the pillar,
or a plate; the spire, out in the lake, is swum round) or at dry land (`Terrain::water_depth_at`). It asserts a plate whose
top is 20 to 80 cm over the surface (the surface read off the land: 0), 3 m across or more, within 5 m (edge to edge) of that
place, and a chain of hops onto an arm in at most 8 stones. All 24 bearings:

| bearing | arrives at (m) | step-out stone (cm off) | stones onto the arms |
| --- | --- | --- | --- |
| 0 | (21.7, 552.0) | 114 (49) | 4 |
| 15 | (31.2, 559.4) | 113 (47) | 4 |
| 30 | (31.0, 567.9) | 112 (47) | 4 |
| 45 | (20.5, 569.0), a ramp boulder | 111 (298) | 4 |
| 60 | (19.2, 579.3) | 111 (50) | 4 |
| 75 | (10.4, 577.7) | 110 (47) | 5 |
| 90 | (3.5, 567.5), the third step | 110 (473) | 5 |
| 105 | (-3.5, 578.3) | 109 (45) | 6 |
| 120 | (-8.9, 573.5) | 108 (46) | 6 |
| 135 | (-14.3, 569.8) | 108 (45) | 6 |
| 150 | (-19.4, 565.2) | 107 (45) | 5 |
| 165 | (-26.8, 560.1) | 106 (48) | 4 |
| 180 | (-21.2, 552.0), the west braid stone | 106 (284) | 4 |
| 195 | (-29.1, 543.3) | 105 (46) | 3 |
| 210 | (-22.2, 537.2) | 104 (44) | 2 |
| 225 | (-12.1, 536.4), the first west step | 104 (216) | 2 |
| 240 to 300 | dry land (the apron's and the west bank's: the land worker's) | | |
| 315 | (16.0, 539.5) | 115 (49) | 5 |
| 330 | (19.0, 543.1) | 115 (44) | 5 |
| 345 | (10.4, 550.2), the pillar | 115 (337) | 5 |

Worst step-out distance 473 cm; longest chain 6 stones. The north (105 to 135) has the longest walk: the ramp is on the
north-east side, so a swimmer arriving north-west walks the ring round to it. A second ramp on the north-west was tried
(a boulder beside the second step) and made the ring unfindable (the ring is found by walking the foot's outline, and
the bump broke the walk); not kept.

The real body (`a_swimmer_4_m_off_the_foot_climbs_out_and_walks_up_to_the_lookout`): the Novice and every mover, put swimming
4 m off the arrival on the north (90), the west (180) and the north-west (135), swim at the step-out stone, climb out onto it
(`bank_at`), and hop the chain (`pilot::jump`) to the lookout. All pass.

## What was kept and what was changed

- Every round 8, 9 and 10 course test passes, among them the two sight tests (from the west the steps seen are 245, 353, 515,
  740; from the south 245, 353, 515: the braid's stone at 353 is the third height at the south, so it was brought down to
  353 and not lower, to stay 100 cm clear of the first step in the test's count), the cone test and the lane test.
- **The lane rule and the step-out stones do not conflict**: the plates are hung (the lane rule is for what stands on the
  bed, `on_the_bed`), and the two boulders meet at their feet. Nothing was loosened.
- **One assertion of ours was scoped, not loosened**: `every_novice_tier_hop_...` jumped onto every low foot stone from a pad
  on the apron's top (and asserts the pad is dry); a plate a lake away has no apron under it, so the loop now takes the
  stones a hop from the apron's rim (`apron_gap <= TIER_RUN`), which is every stone it ever meant (the first steps). The
  plates are hopped up and down by the same test as every other pair of the foot (`foot_hops`), and walked from the water by
  the new real-body test.
- The spire moved out (`SPIRE_FAR`), so the ring could pass; the test for the spires (north and east of the lookout,
  higher than it) is unchanged and passes.

## Profile (settled, 260 s, `DEMO=0`, `--underfall --novice`, Xvfb :96 started and killed by its own PID, lavapipe, release)

`render/early prepass` and `render/main_opaque_pass_3d` vertex invocations: **1 180 982** (the last readings equal to the
digit). Round 10 was 1 178 206: **+2 776 (+0.24 %)**. Over the wake-spot profile without the course (1 139 000) it is
**+3.7 %** (limit 5 %, 1 196k). Mesh memory 128.1 MB on the GPU (round 10: 127.7).

## Checks

- `cargo test --release --workspace --no-fail-fast`: 315 test results, 2 968 passed, 0 failed.
- `./scripts/versus-check.sh`: PASS (51 test names), timing OK.
- `cargo clippy --workspace --all-targets`: no warning in a file touched (the two there are `breed/`'s).
- `camcheck underfall` over the 12 plates and the ramp's 3 boulders (15 stops): cramped 0.3 %, snapped 0, jumped 0
  (bars 5 % and 1 %): PASS.

## Pictures (the Novice's own camera, `SHOT_AT`, `SHOT_YAW`, `DEMO=0`, `SHOT_IDLE_EXTRA=200`)

1. `1_swimming_up_from_the_west.png`: swimming at (-36, 553.5) looking east: plates at the water line in front of the low
   boulders, the pillar and the hung stones behind.
2. `2_from_the_north.png`: swimming at (-8, 577) looking south-south-east, in the fall's mist: three plates in front of the
   foot's north side.
3. `3_on_a_step_out_stone_looking_up_the_way.png`: standing on the plate at (27.4, 569.2), looking west and up: the ramp's
   first boulder, the pillar and the hung stones above it.

## Plain faults

- From the north and north-west the way on is 5 to 6 stones, three of them along the ring; the north-east ramp is not where
  a north-west swimmer lands.
- The plates are drawn as flat discs sitting on the water, like lily pads; the bed under them is open water, so a wader can
  wade under their edges in the shallows on the east.
- Ring and ramp positions are found by walking the foot's outline (`shore`), not set by hand; a change to the foot's stones
  can leave the walk with no place and the build panics with a message naming the step.
