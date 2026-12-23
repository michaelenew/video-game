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
