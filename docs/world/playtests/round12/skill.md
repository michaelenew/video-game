# Round 12 follow-up: the skill knob, and what it does to the Underfall's course (2026-12-20)

**Correction (2026-12-22):** deaths may be counted here as reaching the lookout, so the figures at skill 75 and below may be too
high; see `../round14/skill.md`.

Backlog item 6. The blind walks of round 12 could not say whether a person can *make* the hops of the course, only
whether it can be found: the bot makes every jump it rehearsed. `skill <0-100> [seed <n>]` puts back what a person gets
wrong (`crates/play/src/hand.rs`, `docs/world/playbook/tools/play.md`). **100 is the bot as it was; lower is clumsier.**

## What "clumsy" is

Mistakes drawn from a seeded generator (the seed and the frame a run began on, so a run is reproducible), put into the
inputs after the plan and before the hand governor. The planner still rehearses with a perfect hand; what is played is
the clumsy one. With `c = (100 - skill) / 100`:

| Mistake | What happens | Chance (of each jump) |
| --- | --- | --- |
| Heading drifts | The way faced wanders off the planned heading, up to `14 c` degrees either side (a slow drift, pulled back) | always |
| Late jump | The press comes 1 to `10 c` frames after the edge | `0.7 c` |
| Short hold | The jump is let go after 3 to 17 frames, so it is a lower hop | `0.5 c` |
| Lost run-up | The stick is let go for 3 to 11 frames as the jump goes, so the run is lost | `0.4 c` |

At skill 50 that is a heading 7 degrees off on a bad moment (clamped at 21), and about a third of the jumps late, a
quarter short, a fifth without their run. These constants are guesses at what a person gets wrong, set once; none was
fitted to the numbers below.

## The measurement

`cargo run --release -p play --example skill_course -- 100,75,50,25 20 8`

The Novice, Underfall, bred creatures off (as the intents tests have them), stood 3 m short of the apron (3.0, 537.0),
looked all the way round (what a tester does first). Then `climb course 15s` is asked over and over until: the lookout
is reached (**success**: y at or above 22.5 m, the lookout's top 24.0 m less a step; seen at the end of an ask), or
8 game minutes pass, or six asks in a row get no higher, or the Novice dies. Kick-outs are answered as a tester would:
ground not looked at is looked at, a fall is climbed again. Twenty seeds (0 to 19) for each skill; "highest y" is the
highest the Novice stood at the end of any ask, so it can miss a brief pass over a stone. The run is not the whole course
(the lookout is 24 m up, the lid 190 m); it is the foot of it, 24 m of hops over the lake.

| Skill | Reached the lookout | Median time to it (game seconds) | Highest y: median | Highest y: lowest to highest | Falls (median per run) | Ended on the clock, short |
| --- | --- | --- | --- | --- | --- | --- |
| 100 | 20 of 20 | 15 | 24.0 | 24.0 to 24.0 | 0 | 0 |
| 75 | 12 of 20 | 50 (15 to 180) | 23.9 | 8.1 to 45.0 | 2 | 8 |
| 50 | 6 of 20 | 155 (17 to 408) | 14.7 | 8.1 to 36.7 | 6 | 14 |
| 25 | 3 of 20 | 79 (39 to 375) | 12.6 | 4.0 to 34.8 | 15 | 17 |

(The highest figures above 24 are runs that went on past the lookout inside one 15-second ask.) A fall is any
unplanned drop of 2.5 m or more that ends an ask (`dropped` or `hurt`); most are into the pool at the fall's foot.

In plain words: **with a perfect hand the Novice is at the lookout in 15 seconds every time; with a hand that is
three-quarters as good it gets there six times in ten, and takes a minute or three when it does; with half a hand, three
in ten; with a quarter, one in seven.** Lower skill
did not do better in any row: reaching the lookout, the median highest point and the falls all move one way. The
course is steep in skill: a person who mistimes a jump one time in four will still get up it, but not quickly.

Note what the failing runs do: they fall into the pool (`dropped`, `fell 4 to 13 m`), swim out (the round 12 fault 1
mended, and a body standing on a shelf under a metre of water now swims out too), and climb again; every failed
run in this table was still doing that when the clock ran out, not stuck.

## Costs

A run at skill 100 is 3 s of wall time (the whole 24 m is one ask). A clumsy run is the same plans many times over:
median wall time per run 17 s at skill 75, 37 s at 50, 95 s at 25 (up to 167 s), because every fall is a fresh plan
(a plan spends at most 90,000 rehearsal frames). The whole table (80 runs) took **30 minutes of wall time**, with
the four skills running at the same time on four cores, so a single run alone is faster than these. The
fast test (`crates/play/tests/skill.rs`) asks one `climb course 6s` for two seeds at skill 100 and at skill 15, and
the same seed twice at skill 30: about 25 seconds of wall time alone.

## What is weak

- Twenty seeds a row: a rate of 6 in 20 is 30 percent give or take 20 points. The order of the rows is clear; the gap
  between 50 and 25 (6 and 3) is not.
- The knob is mine, not a measured person's. It says how the course reads for a hand that is `x` clumsy in these four
  ways; it does not say what skill a tester or a player has. The chances and sizes above are one table in `hand.rs`
  to be argued with.
- A clumsy body is clumsy only in what it presses; the planner still sees every hop it can make and picks the stones,
  so this measures *executing* the course, not finding it (the review strip is for finding).
- `go`, `climb`, `get away` only. `fight`, `raw` and `do` are as they were.
- Only the Novice and only the first 24 m. The higher course (the line, to the lid) has not been run at a clumsy hand.

## For the Underfall lead: tester A's stop at y 142

Neither a missed hop nor a break in the course. Tester A stood on course stone 65 (top y 142.15, at 8.6, 575.6). It had
asked `climb waterfall`, and the waterfall landmark's top is the lid's underside, y 135, so the climb had already passed
the height it was asked for and stopped. The next stone, 66 (top y 144.5, at -4.2, 574.2), is a 2.4 m gap and 2.4 m
up; the bot's own rehearsal of that hop succeeds. From stone 65, `climb course` reaches the lid (y 190.9) in three asks
(`tests/rig_faults.rs`, `a_climb_stops_at_the_height_asked_and_the_course_goes_on`).

The reply misled: it said "the steps end here: the nearest higher ground within 9 m is 17.7 m up". That figure came
from a ring 9 m round the feet, which counts only ground out of a jump's reach and misses stone 66 (its centre is 13 m
off). Now a passed height says `as high as asked: waterfall tops out at y 135 m and this is y 142.1 m; this climb did
not look for higher steps`, and a climb's end names ground in a jump's reach when the ring finds any.
