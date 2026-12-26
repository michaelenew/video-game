# The clicks trial: what six walks did

2026-12-23. Flag `claude/world-systems-clicks` at 5c053a19 (line 3f02e628, **not for merging**). Three blind walkers an arm,
ten minutes of game time each, all audits passed. Their reports are in [`walks/`](walks/). The plan and what the arms are:
[README](README.md) section 6.

**In a sentence:** walkers given the clicks one at a time used all three and fitted the click to the animal; walkers given
all three at once went straight at the biggest creature in the place and leaned on one click. **Six machine walkers cannot say why, and
cannot say it felt like less to take in.**

| | Staged 1 | Staged 2 | Staged 3 | At once 1 | At once 2 | At once 3 |
| --- | --- | --- | --- | --- | --- | --- |
| First thing they fought | 0.5 m animal | 2 m animal | 1.9 m crawler | **Brackenmaw** | **Brackenmaw** | **Brackenmaw** |
| Clicks they chose for a fight | all three | all three | all three | spear, then hammer | hammer once, then sword | hammer only |
| Swings: sword / spear / hammer | 9 / 13 / 14 | 26 / 6 / 23 | 5 / 10 / 13 | 4 / 4 / 60 | 54 / 0 / 2 | 0 / 0 / 8 |
| Share taken by the favourite | 39% | 47% | 46% | 88% | 96% | 100% |
| Health lost to blows, whole walk | 167 | 480 | 796 | 1810 | 251 | 1329 |
| Spear given, then first swung | 0:09, **9:44** | 0:07, **7:41** | 0:05, 0:51 | at waking, 0:40 | at waking, never in a fight | at waking, never as a Novice |
| Hammer given, then first swung | 1:13, 1:23 | 0:36, **7:42** | 1:02, 1:03 | at waking, 0:41 | at waking, 1:02 | at waking, 0:29 |

At once 1's four sword swings were the scripted helper's, not a choice. At once 3 took a first class later and fought on as an
Elementalist; the numbers are for before that. Swings on empty ground, to try a button, are counted.

## What it says

1. **Being given a click is not the same as learning it.** Two of three staged walkers picked up the spear in the first ten seconds and
   did not swing it for more than seven minutes. The one who used it soon met a crawler soon. That is the plan's main claim (a piece needs a
   situation straight after it), and the trial left the situations out.
2. **What a new player is handed changes what they pick a fight with.** All three with a full set walked up to a 7000-health hunter first.
   All three with a sword alone started on something small. The plan had not thought of this; it matters for the hour's pace, and for the order of its fights.
3. **The words did some of the choosing.** The hammer is described as knocking "a big creature down sooner", and it was what most
   reached for against the big creature, in both arms. That is the description working, not the staging.
4. **Which click to use was asked once or twice a walk and then not again.** Nobody stalled on it.

## What it does not say

- **Whether one at a time is easier to take in.** No walker in either arm called the clicks a lot. They do not get overloaded the way people do.
- **Cause.** The arms differ in what was fought as well as in when the clicks came, and one led to the other. Matching the click to the
  animal may only mean that the staged walkers met more kinds of animal.
- **Whether it lasts.** Most walks ended on the surface, where nothing lives, so "still in use at the end" could not be judged.
- Three a side. The pattern is the same in all three pairs, which is encouraging and not proof.

One more walk was thrown out: the tester typed the ordinary Novice's start instead of the one given. Its report is kept as
`slot3-underfall-novice-20261223T205219-run2`, and a replacement was walked.

## Next, cheapest first

1. **People.** Two or three who have not played, ten minutes each, on the same flag. It is meant to work in the real game (F7, `SalvageClicks`,
   then restart), but **nobody has yet run it there**: that is the first thing to check.
2. **One situation, for the spear.** Put one animal that suits it by the wreck and see whether the seven-minute gap closes. Needs the Creature lead.
3. **The ability order** cannot be tried until two real abilities exist.

## Found on the way

- **A fault on the line today: winning the hunt strips the Novice.** Two walkers killed the Brackenmaw. A little later "the hunt is won", their
  weapons, armour and salves were gone, and the game told them "you have a class now". `World::quiet` (`crates/sim/src/state.rs`) stands each
  fighter up fresh and does not carry the kit, as every other such place does. A few lines and a test. Not fixed here.
- **The first class at the top works for somebody who was not told of it.** Two walkers found the broken rock and became Elementalists; one went back
  down and toppled the Brackenmaw with it. Their complaints: nothing lists which button raises a stone, and the salves and armour are left
  behind without being asked.
- `take` answers "nothing within reach" for things listed 4 m away: four of the seven walkers tripped on it at the wreck.
