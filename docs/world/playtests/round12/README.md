# Round 12 -- the acceptance walks for intents over a bot (2026-12-20)

Backlog item 11, items 1-3 (`go`, `climb`, `get away`, `fight`; blindness kept; kick-outs). Three blind testers, two
Sonnet and one Haiku, each given only `start underfall novice` and the tool's command list. Tool build: line 17b2ea36
(rig head e58908de). All three audits passed (no source, design text or hints; the only warning is the harness's own
hand-back tool), all three played past 10:00, none died. Per-walk evidence: `novice-sonnet-a.md`, `novice-sonnet-b.md`,
`novice-haiku.md` (made by `rig/walk-report.py`).

## What each did with intents

| | Sonnet A (slot 1) | Sonnet B (slot 2) | Haiku (slot 3) |
| --- | --- | --- | --- |
| Played | 10:07, hp 823 at the end | 10:02, hp 437 | 10:02, hp 100 |
| Commands | 50 `do`, 20 `go`, 11 `raw`, 2 `climb`, 1 `get away` | 47 `do`, 27 `go`, 22 `raw`, 4 `climb`, 2 `get away` | 51 `do`, 16 `go`, 12 `get away`, 10 `raw`, 3 `climb` |
| Headed for the fall | yes: `go waterfall`, then `go waterfall swim` x9 (its own idea) | yes, after trying the crag and the lid hole | asked twice, never got there; spent its walking on the crag and the lid hole |
| Reached the apron | yes, t=13884, "39.2 m off; 29% of the way was in water" | yes, t=22369, "47.6 m off" | no (farthest about z 270; the apron is at z 545) |
| Asked to climb at the apron | `climb waterfall` | `climb waterfall` | -- (`climb waterfall` from z 258, on other stones) |
| How high the bot got | **y 142** (53 m in the last 21 steps) | **y 89** | **y 84** (not on the fall) |
| Then | a jump by hand dropped it in the pool; the bot could not get it out of water; swam by `raw w` | ~5 min on the fall's stones, every `go`/`climb` refused with drops of 71-84 m beside; watched | hard landings by hand (-117, -524, -45) to hp 100; watched 3.5 min |

Why they gave the intents (their words): the wreck's loot first (all three, `go` or `do goto` to each piece -- every one
arrived); `get away` when the brackenmaw closed; the waterfall "a good long goal" (A); the lid hole "the real hole to the
sky" (B, Haiku); `climb` whenever a `go` stopped at a step.

## Every kick-out of the bot

(`do attack` / `do goto` wakes -- hit, dealt, windup, kill -- are the old tool's and not counted.)

| Kind | A | B | Haiku | What they said |
| --- | --- | --- | --- | --- |
| arrived | 7 | 14 | 10 | `at -34,34 (1.3 m off)`; `at waterfall (39.2 m off)` |
| time (cap up) | 34 | 49 | 53 | mostly long `go`/`watch` caps; one 120 s `go` ran 4542 frames |
| new | 18 | 19 | 15 | creatures or places coming into view |
| done | 3 | 3 | 16 | `climbed 53.1 m in 21 steps, to y 142.1 m; the steps end here: the nearest higher ground within 9 m is 17.7 m up (a held jump makes 4.0 m); a drop of 145 m beside it`; `get away` ends `61 m from m0, out of its sight` |
| slow | 0 | 7 | 6 | `no nearer for 10s (best 280 m off, now 295 m) -- the nearest higher ground within 9 m is 4.5 m up (a held jump makes 4.0 m)` |
| cannot | 2 | 3 | 1 | `nowhere further from m0 on ground you have seen: water up to 0.9 m deep round it`; `a jump from here lands nowhere nearer: water up to 3.0 m deep round it` |
| unseen | 2 | 0 | 0 | `-10,90 has not been on your screen (ahead to your right, 50 m); look at it first` |
| hurt | 1 | 1 | 2 | `fell 6.1 m, to y 57.1 m; hp 436/1000 (lost 147)` |
| cap (fight 8 s) | 1 | 2 | 0 | |

No bot reply said "stuck"; the one `stuck` (A, t=34655) is the old `do approach`.

## What it showed

- **The harness is no longer what stops them on the way to the fall.** Two of three walked there and climbed it the
  first time they asked (round 11: one reached the apron dry, none stepped on the course). Short `go`s to loot arrived
  every time.
- **The climbs end on the world, said in sizes.** Every stop names the next step's height against the 4.0 m jump and
  the drop beside it. Eight stops (one of B's, seven of Haiku's, crag and lid-hole routes) name a next step **4.0-4.5 m up** -- just over
  the Novice's measured 3.97 m jump. For the Underfall lead: are those steps meant to be jumped, caught, or not taken?
- **High ledges are dead ends for a careful player.** B and Haiku each spent 3-5 minutes standing on stones with 70-84 m
  drops, refusing a fatal fall; both asked for a way down.
- **Falls cost a lot and say nothing first.** One hand-made fall cost 524 hp (Haiku); the tester asked to see the cost
  before committing.

## Rig faults found (mine; next)

1. **The bot cannot leave water.** In the pool at the fall's foot `go` says `cannot: water up to 3.0 m deep round it`
   (A, all of the last 5 minutes). Swimming to the nearest dry ground should be the first leg.
2. **A false `arrived`.** `go course` from below the course answers `arrived at course (31.5 m off)` / `(0.5 m off)`
   with 0 frames run (A, B): the landmark's map point is taken as reached by height-blind distance.
3. **`climb lid hole` says "on top, at lid hole" at y 36** under a hole far overhead (B): a landmark in the roof needs
   "as high as the steps go toward it", not "on top".
4. **`get away` refuses where it should run** (4 of 15 asks): it will not cross shallow water or leave seen ground.
5. The old `do approach` still says `stuck: no way on`.

Not the rig's, again in all three: **the camera points at the floor during `do attack`** (engine lead's, the `stoop`
finding of round 8).

## What these testers could no longer tell us that the old rig could

- **Whether a player can make the hops.** The bot makes every jump the class can; a tester never fails a jump, so we
  learn nothing about whether the course is too hard to *execute* -- only whether it is findable and long enough. The
  skill knob (item 6) is meant to give that number back.
- **Whether the way reads at each step.** The bot picks the stones; the tester sees only the kick-out pictures, so we
  cannot tell whether a player would have seen *which* stone comes next. The review strip (item 4) is meant to help.
- **Where in the route they would have got lost.** A `go` that arrives hides the wrong turns a person would have made
  (B's crag and lid-hole detours are visible only because the bot stopped there).
- On the other side, kept: what they chose to go for, where they stopped and why, what they feared (the falls), and the
  fights, which are still played by hand.
