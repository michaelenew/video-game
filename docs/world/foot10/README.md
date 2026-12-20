# The foot, round 10: a stair from the west and from the south

Built in `crates/sim/src/underfall/course.rs`; held by `crates/sim/tests/underfall_course.rs`. Why
(`docs/world/playtests/round9/README.md`): both round-9 walkers reached the foot and tried no stone. Haiku came in from the
west along z 549 and met tall grey stacks, low blocks and dark discs (the hung plates, seen from below). Round 9 cleared
the spires from the south side only. Now that water has depth, walkers come over the land bridges to the apron from the south
and south-west.

## What changed

| | round 9 | round 10 |
| --- | --- | --- |
| first steps | one, on the apron's north-west | **two**: that one, and `course::WEST_BEARING` (a **west step** at (-7.9, 537.2) m, r 3.2 m, 1.2 m over the apron, level with the first, a hop from it and from the apron's rim) |
| the three steps nearest the approach | boulder, boulder, **hung plate** (7.56 m) | boulder, boulder, **boulder** (7.40 m, `GROUND_TOP`): sides show from below |
| tall spires | 3, at 19 to 34 m from the lookout in every direction but south; two stood west of it, on the line from the west | **1**, 6.8 m over the lookout (the three were 7 to 12 m over), north-east only, at (25.2, 571.8) m (`SPIRE_BEARING` 20 to 230 thousandths, east to north) |
| arms (ways from the apron) | 1 | 2 (`the spiral`, and `the west step` which joins it at its first stone) |
| stands / solids | 103 / 120 | 102 / 113 |
| ways up the foot | 48 | 48 |

(One stand more on the foot, two spires fewer.) The rise
of the third step was cut from 241 cm to 225 and the difference given to the hops above, none over the tier (`rise[0]` in `foot`).
No round Rock solid is over 12 m: the third step is 11.9 m tall from its foot (`GROUND_TOP` 740, foot -450).

## The sight tests

`a_walker_30_m_west_or_south_sees_the_first_steps_and_the_ones_behind`: from (-27, 540) m and (3, 510) m, at a standing
eye (1.7 m over the apron's top) and at the camera's (5.2 m), a line to the rim, a hand under the lip, of each Foot
boulder, through `Terrain::near` and `covers_at` (water not counted), as `the_lookout_sees_up_the_fall` does.

| from | eye | steps in sight (top over the lake, cm) |
| --- | --- | --- |
| 30 m west | standing and camera | 245, 401, 515, 740 |
| 30 m south | standing and camera | 245, 401, 515 |

The test wants the first step and two more of three different heights, and at the camera's eye both first steps clear.
**From due south the spiral's own third step (740) is behind the lookout's pillar** (it is at (-0.8, 563), the pillar at
(3.5, 552)); the third seen from there is the 401 braid beside the second, so the stair reads, but the pillar stands
behind it dead ahead. The pillar is the lookout's and was not moved. At the standing eye the west step hides the lower
half of the first step behind it (both are 245): two first steps side by side, the near one in front.

`no_tall_rock_stands_in_the_cone_to_the_first_steps`: for each approach and each first step, a cone of 12 degrees either
side of the line, out to the step: no spire and not the pillar has its middle in it with its near face nearer than the step.
(The pillar is 16 degrees off the line from the south to the first step, so it passes by 4; a 15-degree cone fails it. Said
so rather than sized round it.)

## Profile (settled, 260 s, `DEMO=0`, `--underfall --novice`, Xvfb :95, lavapipe, release)

`render/early prepass` and `render/main_opaque_pass_3d` vertex invocations: **1 178 206** (plateau from the 18th reading
of 87; the last 70 are equal to the digit). The merged round is 1 180 000 as given; the wake-spot profile without the course
is 1 139 000, so this is **+3.4 %** over it (limit 5 %, 1 196k): 2k under the merged round. Two spires fewer and one boulder more. Not measured here: the merged tree in this session (the
figure for it is the lead's). Mesh memory 127.7 MB on the GPU.

## Pictures (the Novice's own camera, `SHOT_AT`, `SHOT_YAW`, `DEMO=0`, `SHOT_IDLE_EXTRA=200`)

1. `1_from_30m_west.png`: (-27, 540) looking east: the west step and the low boulders behind it, the pillar's tiers; no spire.
   The Novice is swimming here: it is lake bed.
2. `2_from_30m_south.png`: (3, 510) on the land bridge looking north: the low boulders to the right (west) of the pillar, the
   pillar in the middle with plates hung round it, **one spire** to its left.
3. `3_on_the_apron_at_the_first_step.png`: on the apron (-1, 538.5) looking west: the west step and the first stone side by
   side, a plain hop each, the lake beyond.

## Plain faults

- The pillar is still the biggest thing from the south and sits dead ahead of the walker on the bridge; the stair reads to
  its right (west) and is small at 40 m. Moving the lookout is a rebuild of the whole line and was not done.
- Two first steps at the same height read as one wide step from the south at a standing eye.
- The apron picture is a stand at the apron's west rim; the west step is 5 m from the rim at its nearest.
