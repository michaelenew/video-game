# Skill-graded crossing tables

> **CORRECTION 2027-01-02: every row on this page was fought BARE-HANDED** (`bredfight --novice` gave the Recruit no weapon: a poke of 5 damage and 1.9 m reach, not the spear's 10 and 3.4 m). `bredfight` now gives the Recruit the wreck's spear (`HUNT_BARE=1` for the old bare hands). Armed, 8 seeds, wins / mean win time: ford 4: beginner 3/8 (38 s), normal 8/8 (11 s, 112 HP), expert 8/8 (9 s); den 7: 8/8 (47 s), 8/8 (12 s), 8/8 (11 s); spitter 17: 8/8 (28 s), 8/8 (7 s), 8/8 (5 s); swimmer 22: 8/8 (23 s), 8/8 (9 s), 8/8 (8 s); far shore 23: 6/8 (37 s), 8/8 (13 s), 8/8 (10 s). So armed, the crossing is much easier than the rows below say: a normal or expert Recruit finishes each in 5 to 13 s.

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

## Re-run with Combat's v4 merged (2027-01-02, line at 2752040; armed Recruit, 8 seeds, baked)

Moved: **far shore (kind 23)**: beginner 6/8 (37 s) became 1/8, the rest UNRESOLVED at 120 s (each floored once, 1.8 s down); normal 8/8 (13 s) became 7/8 (one UNRESOLVED; wins 10-17 s). Unmoved: ford 4 (beginner 3/8, normal and expert 8/8), den 7, spitter 17 and swimmer 22 (8/8 at all three skills); expert 8/8 everywhere; the walker (`underfall_exchange 0 pass`) still reaches the end alive and loses 482 of 1000 HP (5,268 frames, was 5,316). Kind 23 is not the first quarry, so none of the fights lead's changes touch it: the cause is the line's v4 (throws, ledge falls). Not looked into: why the far shore fight stalls for a fighter who is knocked down once (the animal may end somewhere the pilot does not reach); for the Underfall threat lead.
