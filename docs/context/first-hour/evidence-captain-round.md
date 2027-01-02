# Evidence: four blind walks from the east arrival after the Camp lead's captain round (2027-01-02)

**What was asked:** the captain reachable and pointing while the hunt is unwon, veterans showing their class's move to a
Recruit within 7 m, `first_cuts` starting at the captain, the tester's view listing up to nine things. Four blind
Recruits, `start recruit_arrival recruit`, screen-only, `--way none`, build of the line at ce5aa941f merged into this
branch (bc6c3d1db), each 10:00 or more of game time. Reports, tester words and build notes:
[`docs/world/playtests/2027-01-02_first_hour_captain_round/`](../../world/playtests/2027-01-02_first_hour_captain_round/).
Camp times from `tell camp --tape` (rebuilt `tell` on the same line; an older `tell` gave wrong numbers).

| Walk | In camp before the herd's mark came within 90 m | First within 90 m of the mark | Met the herd | First cuts |
| --- | --- | --- | --- | --- |
| 1 | 18 s | 65 s | yes, fought the big animal, never killed it | finished |
| 2 | 41 s | 100 s | no (walked valleys; no creature in its words) | finished twice |
| 3 | 19 s | 50 s | yes, fought it, never killed it | 5 of 7 (two high targets not reached) |
| 4 | 23 s | 70 s | yes, fought it, never killed it | 5 of 7 (two high targets not reached) |

**Who they approached.** All four walked straight to the captain at the board (the "Training teacher", 22 to 24 s) and
took `First cuts`. None approached a veteran before the course; three of the four reached the veterans only after
`take previous` put them on the camp road, and found them standing still.

**Did they see the captain point?** None of the four says so. Nobody mentions the captain turning or pointing at any time.
The captain they describe is the one at the board ("a veteran in a coat at a board, a roll of paper in hand"), 113 m
off from the start, and all reached him by coordinates or `go`. What drew them was the blue ring and the board. The point
needs a newcomer within 8 m of the captain while the hunt is unwon; they were at the board, so whether he pointed is not
in their words. **Open: does the pointing captain stand where these walkers pass?**

**Did they find the hunt, and how long.** Three of four, at 50, 65 and 70 s of game time, by the same path: finish or
leave the course, `take previous` (which drops them on the camp road, no message), walk west, see four animals and a gold
diamond over the big one. Nobody said how they knew to go west ("out of curiosity", "walked west"). Walk 2 went into
valleys and never met them in 10 minutes.

**Did they want what a veteran has.** Yes, three of four, unprompted: walk 2 "I wish I could learn a veteran's move or
take an item from one", tried `take`, `use` and the left button on each veteran three times and lost minutes to it; walk 1
"the hunters at camp responded when struck, or showed their class moves more often"; walk 3 "I could not use the class kits
of the demonstrators". Walk 4 saw the veterans and said nothing. The veterans' shown move is read as "one line and then
nothing" (walk 1) or as standing still (walk 3): **the move-showing is not landing as "this is what you could become"**;
what they read is a display that will not answer.

**Did they find and run the course.** All four found it and ran it; two finished. **Two of four could not reach the two
high targets** (`c4`, `c6`, about 5 m up): `raw jump+lmb` in one press does nothing, it works only as a separate jump then
a swing stood about 1.3 m under the target; each spent 3 to 10 minutes on it. `take` after finishing restarts the course
(all four hit it) and `take previous` teleports without telling where.

**Their own words, the ones that repeat.** "Only the captain and a blue ring, 114 m off"; "I never met anything alive until
I walked west"; "the big creature's bar barely moves, I gave up" (walks 1, 3, 4: it mends to full while they are away);
"the lane, disc, fan, quills each had a tell I could read and I got better at it" (walks 1, 3, 4 on the fight: the fight
reads well, the length does not); "orange dots on the far mountain, and the gold diamond: what are they" (walks 2, 3, 4);
"I would go on, for the dodge-then-strike rhythm".

**No armed Recruit died.** One report of a death (walk 4, t=26195, bar about eight tenths one frame before, beside the
captain, `take` pressed, "you died -- you stand up on the camp road, whole"): see the open anomaly below.

## Open items raised by the walks

1. **Unexplained "you died" (walk 4, log line 6276 of `slot1-20270102T201345-run2.log`, tape `tell` build as above).** One
   frame after `hp769/1000` at the captain, `take` returned a death and a reset to the camp road with full health, with no
   enemy near on the screen (seven small things "2 m behind you" during the walk there). Either a hit landed that the
   screen did not show, or `take` at the captain with the hunt unwon is being read as a defeat. Needs the Fights lead.
2. **High practice targets: `jump+lmb` does nothing** in one press; only a separate jump then a swing from about 1.3 m works.
   Half the walkers never finished the course.
3. **Veterans are read as a display that does not answer.** The owner's aim ("they want what a veteran has") reached the
   walkers as a wish, and then a minute of pressing buttons on them.
4. **The herd is found without markers** (3 of 4 in under two minutes) because `take previous` drops them on the road
   that leads to it: the owner's "no markers" test is met for these walkers, on a path the course gives them.
