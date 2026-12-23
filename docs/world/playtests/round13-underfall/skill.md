# Round 13: the skill table to the lookout and to the lid, before and after the bot's mends

**Correction (2026-12-22):** deaths may be counted here as reaching the lookout, so the figures at skill 75 and below may be too
high; see `../round14/skill.md`.

**Method.** The Novice, Underfall, bred creatures off, stood 3 m short of the apron, looked all round, then
`climb course 15s` asked over and over with a hand of the given `skill` (`examples/skill_course.rs`, as in round 12's
`skill.md`). A run ends at the goal, after 8 game minutes, after six asks in a row that get no higher ("no way on"), or
on death. Lookout: y 22.5 or more. Lid: y 188.5 or more. Heights and times are read at the end of an ask, so to 15 s.
*Before* is the bot at `11dffea7`; *after* has the three mends (a wader held by a low step jumps, a climb goes on past
its landmark's height, a landmark in the roof is refused).

**Seeds were cut** to fit the time, the same on both sides: the lid has 5 seeds (0 to 4, not 10), the lookout 10 seeds
(those 5 lid runs, and seeds 10 to 14 run to the lookout only; not 20).

| Skill | | Lookout | Median s to it | Lid | Median s to it | Falls, median a run | Deaths |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 100 | before | 10 of 10 | 15 | 5 of 5 | 117 | 0 | 0 |
| 100 | after | 10 of 10 | 15 | 5 of 5 | 117 | 0 | 0 |
| 75 | before | 9 of 10 | 35 | 2 of 5 | 178 | 11 | 0 |
| 75 | after | 9 of 10 | 35 | 1 of 5 | 222 | 8 | 0 |
| 50 | before | 9 of 10 | 273 | 0 of 5 | - | 27 | 0 |
| 50 | after | 9 of 10 | 155 | 0 of 5 | - | 18 | 0 |

Highest point of each lid run (m), lowest to highest:

| Skill | Before | After |
| --- | --- | --- |
| 75 | 52, 123, 162, 190, 191 | 28, 50, 123, 162, 192 |
| 50 | 22, 48, 48, 48, 167 | 22, 45, 48, 110, 112 |

**What to read in it.** A perfect hand is unchanged. At 75 and 50 the runs differ seed by seed (any change to what is
pressed changes every later mistake the seeded hand makes), and 5 seeds cannot tell 2 of 5 from 1 of 5. Reaching the
lid with a clumsy hand is rare on both sides, and most runs that fail end "no way on", not on the clock.
