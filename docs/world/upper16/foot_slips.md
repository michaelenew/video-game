# The slips at the foot: three shapes, none taken (2026-12-23)

`course.rs` is unchanged. Novice, the measuring player at skill 50, 15 minutes
a run, seeds 0-19 (`climb_runs.rs.txt`, `run 50 <first> <n> fifty`).

| | today | shape 3 |
|---|---|---|
| reached 24 m (the lookout) | 19/20 | 20/20 |
| reached 50 m | 7/20 (4 on 0-9, 3 on 10-19) | 6/20 (2, 4) |
| reached 95 m / top | 0 / 0 | 0 / 0 |
| deaths | 6 | 9 |
| stuck ("nowayon") | 2 | 1 |
| median time to 50 m, of those that did | 471 s | 226 s |
| median best height / best | 36.4 / 63.0 m | 41.2 / 90.8 m (seeds 0-9 had 20 minutes) |

Health lost over twenty runs, by where the fall began and what it met:

| from, onto | today | shape 3 |
|---|---|---|
| lookout, foot stone | 8292 | 1420 |
| foot stone, water or unnamed rock | 2736 | 2401 |
| foot stone, foot stone | 812 | 1895 |
| line stone, foot stone or shore plate | 1836 | 4998 |
| line stone, water or unnamed rock | 0 | 2767 |
| line stone, line stone | 154 | 326 |
| all | 13937 | 13807 |

Seeds 0-9 only, shapes 1 and 2: 50 m 1/10 and 2/10, deaths 3 and 6.

## The shapes

1. Line stone 0 broader and 0.5 m lower, shore plate 21 trimmed, sixth upper
   stone 0.9 m north.
2. Line stone 0 at 24.55 m, line stone 1 at 26.6, `UPPER` stone 4 at 12.55 m
   (edge-on from below), `UPPER` stone 9 at 22.35 m (out of reach from two
   stones back).
3. `foot_shape3.patch.txt`: the lookout turned (yaw 196), line stone 0 at
   (-6.50, 556.20), 24.55 m, 8.4 by 5.6 m, line stone 1 at 26.2 m, `UPPER`
   stone 4 at 12.55, stone 9 at 22.15. `underfall_course` 21, `line_falls` 14,
   `summit` 6 passed; the rest of the list was not run.

## What was learned

- **The lookout is a tilted square.** The walker heading for line stone 0
  leaves its north face near x 1.9, about 5 m short of the stone, though the
  stones are 4.2 m apart at their nearest. Turning the lookout and bringing
  the stone in cut health lost there from 8292 to 1420. The falls then moved
  to line stone 0: its jump to stone 1 failed more, onto shore plate 21, 24 m
  down.
- Line stone 1 cannot be lowered much, enlarged or moved toward stone 0:
  slips from stones 43 to 74 (120 to 180 m) then come down on it and kill.
- Raising `UPPER` stone 9 to 22.35 m stopped the jump at it from two stones
  back (14 falls onto the pillar's ledge).

## Stuck in the water west of the foot (today's layout too)

A run ends "nowayon" after a fall into the water west of the foot, between foot
stones 2, 3 and 12 (x -10 to -12, z 551 to 553). Replayed (shape 2, seed 8):
the body swims at (-11.6, 551.1), 1.3 m under the surface, and `climb course`
answers "as high as the steps go ... climbed 0.0 m in 0 steps", with ground
3.8 and 4.8 m up within 9 m. It does not swim round to a shore plate, the
nearest about 13 m off. Today's runs do it too (seeds 15 and 18; where those
two stood was not read). It is the walker's: whether a person is held there was
not tried.

## Pictures (`foot_shape3.jpg`, shape 3, not taken)

- lookout: the two crystals and the body stand on the line of the jump, and
  line stone 0, half a metre over the lookout, is seen almost edge-on.
- line0: line stone 1 is seen almost edge-on.
- f5: the raised plate shows its underside, still a thin sight.
- f9: one plate, clear; the stone after it is not in view.
- f10: two plates at about one height, the same guess as before.
- f11: the lookout's underside fills the near view and its top is hidden.
