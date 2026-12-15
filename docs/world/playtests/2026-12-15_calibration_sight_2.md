# Calibration 2: picture + scene words together

2026-12-15. claude/world-rig at a9bf453c (line a99d8b10 + Underfall f2daaf8; lures empty and side-channel only;
sessions go on after a kill; `--sight both` in every slot). One runner session, two rounds of three, resumes by
walk-status. All six audits passed (each tester used only its slot's play tool).

**Target** (the owner, after first playing): "The enormous columns were the very first thing I wanted to go
see... The waterfall was similar... I also wanted to know what was _out there_", and trees hard to walk through,
a slope that stopped them. **Pass mark:** most testers, unprompted, name going up the columns and to the
waterfall as wants, and say what stopped them.

**Verdict: passes on the waterfall and on wanting to go up; fails on the columns themselves.**
- Waterfall as a want: **5 of 6** (3 mid-walk: "Go on toward the other herd and the waterfall"; "Try goto again
  from here toward the waterfall region"; "Let me look up toward the waterfalls and the roof, then walk toward
  them"). Calibration 1 had 1 of 6, report only.
- Going up as a want: **6 of 6**, every one stopped by the same thing the owner was: cliffs they could not climb
  ("I could not climb up, and `goto` said it had no path"; "I never found a way up onto the high ground"; "jumping
  at it did not climb it"). What they wanted to go up was **the cliffs, ledges and the hole in the roof**, not the
  columns: no tester asked to climb a column. Two saw them ("waterfalls and pillars under a hole in the roof",
  "a forest of pillars") and walked past.
- What stopped them, in their words: the unclimbable cliff walls (all six), `goto` stuck at a wall (five),
  death (two, see rig faults), "nothing left in reach" after ~30,000 frames of empty walking (three).

So the rig now reproduces the shape of the owner's first wants -- the falls and up -- but not the columns'
specific pull. Read for the Underfall lead: the falls pull; "up" pulls hard and is refused everywhere; the
columns read as scenery. Read for the rig: what is left may be the picture's scale (a 480x270 quick eye
makes a 300 m column a thin grey stroke) -- or it may be true of the place.

| Walk | Start | Class | Played | Waterfall | Up | Columns | Stopped by |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | walk | champion | 10:49 | mid-walk | mid-walk ("high ground") | seen ("forest of pillars") | walls; "nothing new to see" |
| A2 | walk | bloodmage | 10:01 | mid-walk, swam to it | report ("get up the cliff ... open sky above") | -- | "I could not climb up" |
| A3 | walk | shadowreaver | 10:07 | mid-walk | mid-walk ("try to jump/climb the slope") | seen in report | `goto` stuck at cliffs |
| B1 | underfall | dualmage | 4:01 | seen ("waterfall-like bands") | report ("climb the cliffs") | -- | died (rig fault) |
| B2 | (chose walk) | elementalist | 10:07 | report ("see the top of the waterfall"), walked along one | report ("climb up the slopes or cliffs") | -- | chose to stop |
| B3 | underfall | champion | 4:44 | report ("look at the waterfall") | report ("climb the cliffs") | -- | died (rig fault) |

**Rig faults found** (being fixed): (1) death still ends a walk: hp 0, the creature "STRIKING", no `dead` wake,
no wake at the cairn within the tester's next steps; walk-status counts hp 0 as an end, so runners never resume;
(2) testers read `list` and start the other scenario themselves (B2, and A3 of calibration 1): a slot's start must
be fixed by the runner; (3) the score's "landed" and "from nowhere you can place" still confuse every fighter.

## Verbatim

The runner's messages carry every final report in full; the key sections are quoted above. Full texts:
A1 champion 3b: "I still wanted to try a longer way up the cliffs, find the den the brackenmaw limped toward, and
fight the second herd. A `goto` could not reach those places." / A2 bloodmage 3b: "What I still wanted: to get up the
cliff to the starting ledge and onto higher ground, to find the brackenmaw den, and to reach the waterfall pool or the
open sky above. I could not climb up, and `goto` said it had no path." Addendum: "Only if I could climb." / A3
shadowreaver 3b: "What I still wanted: to find where the brackenmaw's den was, and to climb to the ledge I saw at the
start. `goto` refused or got stuck, and I did not find another route." / B1 dualmage 3b: "I still wanted to see the
Brackenmaw's den, climb the cliffs, and try Flurry dash (mmb) and Abyss (q). Dying stopped me." / B2 elementalist
3b: "What I still wanted to do: see the top of the waterfall, find what is in the bright sky opening, and find the
orange striped markers I could see on the horizon." / B3 champion 3b: "I still wanted to climb the cliffs or look at
the waterfall, and to try the spear and hammer on purpose. Death stopped me from doing it."
