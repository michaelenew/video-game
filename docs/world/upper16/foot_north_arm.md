# The moved foot: the upper stones over the lake (tried, not taken, 2026-12-23)

`foot_north_arm.patch.txt` (on `course.rs`, before today's widening): foot
stones 6 to 10 moved north over the deep water and widened, no side stone on
those hops, nine shore plates moved out and one added. It needs the spray
stone's trim too.

## Numbers (Novice at skill 50, to 50 m, 15 min, `climb_runs.rs.txt`)

Today's layout: 0/10 reach 50 m, 7 deaths.

First form (narrower, side stones kept), seeds 0-9: 0/10, no death, all out of
time; best heights 43.7 19.9 31.5 33.9 21.0 41.2 43.7 33.9 45.7 36.4. The
health still lost was mostly stone 11, jumped from straight at line stone 0,
down onto stone 3 (195 each, 22 times).

Second form (the patch), seeds 0, 1, 2, 5, 6, 7 only: 0 reached 50 m at 504 s
and 6 at 276 s; 1 and 5 out of time (31.5, 43.7 m); 2 and 7 died (31.5,
19.9 m). Stopped there.

A slip off a moved stone comes down in the lake and costs nothing but the swim
and the climb back, so runs end on the clock and not on health.

## What fails

1. `underfall_plunge::a_body_off_the_stones_is_caught_by_the_pool` wants a
   stone at five fixed places (stones 5, 6, 10, 11, 16). Engine has ruled that
   their test will read the stones from `course().stands` (floating, top 9 to
   23 m, middle over 1.6 m of water or more, at least four); it is on
   `claude/world-engine`.
2. `underfall_line_falls` (two tests): the plates moved west and north sit under
   the line. Slips from up to 180 m come down on them and kill (40 falls), and a
   slip off the third lead-in stone costs 479 (under 450 asked).
3. `underfall_summit::the_look_down_from_the_rim_point_is_clear`: 32% of the
   lake in sight, 33% asked.

## How to mend the two that stay (not tried)

**The plates.** Do not move the ring out at all: put `SHORE_OUT` and
`SHORE_MORE` out of the patch. The line covers the lake west and north, so no
place out there is free of it. Instead keep the moved stones off the ring as
it is: the arm goes north only as far as `z` about 568 (the ring's north
plates are at 566.7 to 574.1), zigzagging between the two bed stones (4, 5)
and the ring, where a slip still lands in the water. Where a stone must stand
over a plate, take the one plate from the ring only if
`no_side_of_the_foot_is_a_wall_to_somebody_arriving` still passes without it.
Check `underfall_line_falls` first: it runs in seconds.

**The lake view.** It is one point in a hundred short. The stones over the
north water stand between the rim point and the lake: keep their radius at
3 m or less there (the patch has 3.2 to 3.7), or drop one of the five and
share its rise (hops of 2.3 m are inside the 3 m tier).

**Stone 11.** Move it away from line stone 0 (the patch does) so the lookout is
the nearer jump.

## Taken further the same day: the arm east, north and back (`course.rs`)

`foot_north_arm.patch.txt` with no plate moved and new places (`UPPER`): stones
6 and 7 go out east, 8 and 9 come west over the bed stones, south of the shore's
ring, and 10 and 11 reach the lookout from the east, away from line stone 0.
Engine's pool test now reads the stones from the course. Skill 50 to 50 m,
seeds 0-9: **4/10** reached (today 0/10), at 565, 421, 745 and 493 s; deaths 3
(today 7).

Shape 1, on the way (stone 11 west of the lookout): 0/8. Stone 11 was jumped
from straight at line stone 0 (196 each) and line stone 0's slips met a shore
plate (399 each).

## Line stone 0: two ideas, tried against the tests only (not measured)

**Let the jump from stone 11 work** (line stone 0's top 24.9, not 25.5: a rise
of 2.95 m from stone 11's 21.95): **possible**. `underfall_line_falls`,
`underfall_course` and `underfall_summit` pass (41). The worst slip the test
makes off it then costs 336 (351 today). It only helps where stone 11 stands
west of the lookout (today's layout or shape 1), not with 11 to the east.

**Move line stone 0 so its slips meet water**, not the plate: not found.
- 2 m north (-7.47, 559): a slip from line stone 70 kills on it, and the hop
  to line stone 1 breaks the paper rule.
- 1.5 m east (-6.0, 556.5): the hop to line stone 1 is 4.82 m, over 4.5.
- A move small enough to keep that hop does not carry the slips (z 561.3 to
  563) past the plate.

**Moving the plate**: every place tried west of the foot lies under the high
line (slips from 110 to 170 m kill on it).
