# Skill-graded crossing tables

Back to [the crossing comparison](underfall-exchange.md).

`bredfight --kind 4,7,17,22,23 --by beginner|normal|expert --novice --repeats 8`
fights the crossing as the Recruit (spear, no class; `--novice` now sets the
class, it used to do nothing with a class given). Wins of 8 (mean win time):
ford 4: 0 / 8 / 8 (beginner loses all, in 58 s; normal 37 s, 341 HP lost);
den 7: 7 / 8 / 8 (86 / 32 / 40 s); spitter 17: 8 / 8 / 8 (55 / 19 / 20 s);
swimmer 22: 8 / 8 / 8 (49 / 20 / 22 s); far shore 23: 1 / 8 / 8 (67 / 34 / 36 s).
The scripted policies above are perfect pilots (5-13 s, cannot lose); these graded
pilots take 20-40 s and a beginner loses at the ford and far shore. Tune against
these, not the scripts. Summaries of many runs: pipe through a parser of the
`WON/LOST` and `openings used` lines (no opening count for Underfall kinds).

## Can the crossing be walked past? (2027-01-02, fights lead; the owner asked)

`target/release/examples/underfall_exchange 0 pass` (`Run::pass`): the armed Recruit walks all 62 waypoints of `MAIN_WAY`, never attacking or dodging. It reaches the end alive in 5,316 frames, **having lost 482 of 1000 HP**: kind 4 (ford) begins a move at waypoint 4 and the walker takes 90, then 52, 52 and 31 as it walks on; the spitter (17) begins one at waypoint 35 and the guard (7) at 38 for 94, 94 and 20; the swimmer (22) begins one at waypoint 45 for nothing; the far shore hunter (23) at 53 for 49. So the fights do not force themselves: a walker pays about half its health and arrives. Knockdown (the line's, merged) floors from the ford hunter's Stomp, Rear slam and Rush, the guard's Belly flop and Rush, and the far shore hunter's Rush.
