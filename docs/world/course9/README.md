# The fall's course, round 9: the first step, and what it costs to draw

Built in `crates/sim/src/underfall/course.rs`, held by `crates/sim/tests/underfall_course.rs`. The round 8 course
(`docs/world/course8/README.md`) is the rule and the line; this round changes the **foot** and what the whole course costs
to draw. Why (`docs/world/playtests/round8/README.md`): both blind walkers reached the foot wading and climbed no stone, because
they stood on the lake bed in a forest of spires taller than a jump, which read as "a broad mass, at least 11 m tall".

## What changed

| | round 8 | round 9 |
| --- | --- | --- |
| where the foot starts | the lake bed | **the apron** (`course::APRON`, provisional: centre (3, 540) m, radius 7 m, top 1.0 m; to read `layout::APRON` when merged) |
| the first step | a spire off the bed, 5 m up | a **broad boulder** (6.4 to 8 m across) **1.2 m over the apron**, a hop from its rim; the next a **plain step up** (2.3 to 2.8 m), Novice tier |
| the rest of the foot | 43 stones: 16 on a braided spiral, 26 loose boulders and spires, a bypass beside most hops | **10 on the spiral** (3 low boulders on the bed that meet at their feet, 7 hung stones above them, then the lookout), 5 bypasses (48 ways up), **3 tall spires**, behind and beside only |
| a lane to wade | 2.3 to 4.2 m between neighbours at the bed | **none**: the low boulders flare (`FLARE`) and meet at the bed, the pillar's foot meets them, and `lane_free` refuses any two feet 1.0 to 4.5 m apart |
| the lookout's pillar | one 24 m stem (drawn twice as wide as it collides; the camera sat inside it) | **three stacked boulders** (`course::PILLAR`), each under 12 m, drawn as the cone they collide as |
| the line | 78 stones, rises 1.7 to 2.8 m, a rest every 9th | **67 stones**, rises 2.25 to 2.9 m (`LINE_RISE`), a rest every 12th; about 40 % long flat **shelves** (rock slabs 8 to 12 m by 4.6 to 6.8 m, 1.2 m thick), 25 % root boards, the rest round plates 0.84 to 0.98 m thick |
| total | 137 stands, 143 solids, 4 drifts | **103 stands, 120 solids** (the spires' stacks counted), 4 drifts |

The hops are the same rule: Novice tier (rise <= 3.0 m, run <= 4.5 m, stand >= 3 m) on the foot and the line, out of reach
(7.6 m over 3.0 m) and absurd (14 m) on the branches, which are as they were (their floating stones are a little larger,
`FLOAT_R`, so the Dual mage's run-up is enough). The line still turns three or more times round its axis (it turns 8.6 times), no three stones in a line.

## What it costs to draw (the numbers, and a correction to round 8's)

`scripts/profile.sh`'s counters are **running averages that take minutes to settle** under lavapipe (the first readings are the
world streaming in). Round 8's 835k and 1150k were read at the same wall time from two runs of different speed, so they were two
different points on the climb, not a steady state. Read here **at the plateau** (a run of 260 s, `--profile --novice`,
`DEMO=0`, Xvfb, release; the last readings are equal to the digit):

| build | `render/early prepass` vertex invocations | `render/main_opaque_pass_3d` vertex invocations |
| --- | --- | --- |
| round 8 without the course (`put` returns early) | 1 139 000 | 1 139 000 |
| round 8 with it | 1 267 000 (**+11.3 %**) | 1 267 000 |
| round 9 with it | **1 172 000 (+2.9 %)** | **1 172 000 (+2.9 %)** |
| round 9 without it (`put` returns early, same tree) | 1 139 000 | 1 139 000 |

Frame time under lavapipe cannot be read at a precision of five per cent on a shared machine (the machine was at load 4 on 4
cores while these ran): at the plateau 689 ms with the round 8 course, 645 without, 645 with the round 9 one (+7 % and 0 %),
which agrees with the vertex counts and is no better than them. Mesh memory on the GPU, which is exact: 125.7 MB without,
131.6 MB with round 8's course (+5.9 MB), 127.4 MB with round 9's (+1.7 MB).

How it was measured: the same tree built four ways (a binary each: round 8 as it was; round 8 with `course::put` returning
before it adds the solids; round 9; round 9 with `put` returning), each run alone, 260 s, the last six readings. The solids
dropped, not the `stands`, so what keeps clear of the course (the spray's field, the growth) is the same in both.

What got it down (not separated by experiment: the stones went from 143 solids to 120 and the meshes got cheaper together, and
the mesh memory above is the sum): **a round solid over 12 m tall is drawn as a stem of the lid's kind** (`forms::stem`: 48 sides,
a bed every 1.5 to 4 m, ribs and a flared head; its own comment says tens of thousands of faces for the tallest), and the round 8
foot was about 30 of them. Under 12 m a round rock is a worn boulder (`shore::boulder`, 16 to 32 sides and 3 to 6 bands). So
now no round solid of the course stands over 12 m: the pillar is three pieces, the spires are stacks of pieces under `PIECE`
(10.5 m) on the same cone, and the foot's low boulders stand to `GROUND_TOP` (7.4 m over the lake) with everything above hung (a
hung stone is 0.84 to 0.98 m thick, so it is drawn in three bands, not six). A turned slab is 4 bands of 24 sides whatever its
size, so a long flat shelf costs less than a large round boulder, and a root is a 3-tube log, the cheapest of all.

What remains (not geometry): `forms::shore::boulder`, `slab` and `stem` have no far form, so a stone is drawn at full detail from
550 m. That is the Look lead's (`crates/game/src/forms/*`, `growth.rs`), and a far form for round and turned stones would take
most of the remaining +2.9 %. The line is already about as few stones as a 166 m climb in Novice-tier hops can be (166 m over
a hop of at most 2.9 m is 57; it is 67 with the rests and the finish).

## Two things for the land lead

- `spray::stones` (the field of low slabs in the lake before the fall) keeps clear of every course stand by a square round each
  (`way()`), so the fewer stands of round 9 leave the field more room near the foot. Not measured (the picture costs the same to
  the thousand vertices with the old stands and the new). The field's slabs, 1 to 3.4 m, in a grid, are the nearest thing left to
  a wading lane: the course's own bed is closed, theirs is not.
- `course::footprint()` is still the foot's old room (the lookout's middle and `FOOT_REACH` each way), not the bounding box of the
  stands, so `stops::ways` ends the main way where it did (8 m before the box) and the stops and growth keep clear as they did.
  Read off the stands it would end the way at the apron's south edge, which may be what the apron wants; it is a one-line change
  (`footprint` in `course.rs`) for whoever joins the two.

## Checks

- `cargo test --release -p sim --test underfall_course`: 17 pass, 4 print. The Novice and every mover walk the line from the first
  step to the lid; every Novice-tier hop of the foot up and down; every branch failed by the Novice and made by the Dual mage's
  spring; the absurd made by nobody; the line winds; the falls (`a_fall_from_anywhere_the_novice_can_stand_is_survived`: 0 dead);
  and, new, `the_first_step_is_low_and_plain_and_no_spire_stands_in_front_of_it`, `the_bed_between_the_foots_stones_is_not_a_lane`.
- **The hop off the apron is on paper until the apron is in the tree.** `paper_faults` holds the first step at `FIRST_RISE` over
  the apron's top and `TIER_RUN` or less from its rim; the pilot hop from the apron is in the tests and skips itself while there
  is no apron under the pad (`apron_is_here`): at the merge it runs. It is a 1.2 m step.
- `the_lookout_sees_up_the_fall` now asks 21 lines (three across the fall, seven high) and wants a quarter clear (it had 3 of 7;
  the line's turns pass across the view). 7 of 21 are clear.
- `camcheck` up the foot at the landing of each stand: cramped 1.0 %, snapped 0, jumped 0 (bars 5 % and 1 %); at the middle of each, the same.
- `cargo test --release --workspace --no-fail-fast`: 306 test results, none failed. `scripts/versus-check.sh`: PASS, timing OK.

## Pictures

From the Novice's own camera, `--underfall --novice`, `DEMO=0`, `SHOT_IDLE` with `SHOT_IDLE_EXTRA=200`, Xvfb and lavapipe, release.
**The apron is not in this tree** (the land lead's), so the pictures were taken with a stand-in: a round slab at `APRON` and a 6 m
causeway south of it, put on the plan for the picture build only and not committed (`docs/design/level-design.md` L9: a stand-in
drawn for a screenshot lives in that screenshot set only).

1. `1_from_the_approach.png`: 20 m south of the apron, looking at the first step: the broad boulder at its rim, the next steps
   rising behind it, the pillar's tiers, the hung stones above, the spires beside.
2. `2_on_the_first_step_looking_up.png`: on the first boulder, looking up at the next two and the way round the pillar.
3. `3_the_lookout_looking_up.png`: the lookout, looking up the fall: the camera is clear of the pillar, the fall and the line's
   stones overhead.

## Plain faults

- The spires and the pillar read as stacks of lumps with seams (they are boulders stacked, because a stem is what costs); the
  Look lead may want a stack form.
- The hung stones' undersides draw nearly black; the plates read as stepping stones, not lumps. Look's.
- The first step's flared foot is a cone 2 to 3 m wider than its top, so the apron's rim meets a sloping side; the land lead's apron
  will want to meet it (the first boulder's centre is about 13 m from the apron's centre at its north-west).
- The first picture shows the pillar as the biggest thing in the middle; the way up is the low boulders at its foot and the hung
  stones round it, not the pillar. If a walker still reads it as a wall, the pillar's foot (`PILLAR_BED`, 7 m) is what to thin.
- `pkill Xvfb` was run once by the worker, which may have ended another session's virtual display on this machine. Said here so
  a picture that failed to start at that hour is not a mystery.
