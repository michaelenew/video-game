### round 8, slot 1: underfall novice (Sonnet)
- **Sight mode**: both
- **Tester model**: sonnet
- **Played**: 36227 frames = 604 s of game time (10:03), 135 commands; began 08:00:03, ended 08:03:59 (log time).
- **Started**: `start underfall novice`
- **First looked**: f22 `look round`; f778 `look at b21`; f798 `look 72 0`; f1485 `look 0 0`
- **First went**: f324 `do goto -29 92 60s`; f333 `do goto -29 92 60s`; f544 `do goto -29 92 60s`; f687 `do goto -29 92 60s`; f690 `do goto -29 92 20s`
- **Positions** (frame @x,z y): f0 @-21,24 y45; f798 @-30,94 y1; f2436 @17,78 y1; f14419 @-0,131 y-1; f15598 @-23,78 y1; f17712 @-100,186 y1; f30826 @64,117 y1; f36227 @112,114 y7
- **Farthest from the start**: 586 m at f8975; ended 161 m from the start at f36227 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `cue[: ]`): none
- **Stuck / refused**: f690 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f735 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f15598 `use` -> error no_salve: you carry no salve -- `gear` shows what you carry; f16544 `do goto -250 105 60s` -> error not_walkable: -250,105 cannot be reached on foot: walking stops 46 m short of that place: a face 54 m hi; f24114 `do goto -100 620 90s` -> woke: stuck t=24114 ran=3f hp=873/1000 why="stuck: no nearer the goal for 25s (best 40 m off, now 48 m)"; f31060 `do goto 200 110 60s` -> error not_walkable: 200,110 cannot be reached on foot: walking stops 7 m short of that place: a face 56 m high; f31060 `do goto 190 110 60s` -> error not_walkable: 190,110 cannot be reached on foot: walking stops 3 m short of that place: ground that step; f31060 `do goto 180 110 60s` -> error not_walkable: 180,110 cannot be reached on foot: walking stops 1 m short of that place: ground that step
- **Stalls** (within 4 m for 15 s or more): f31643-f36227 (76 s) at 112,114
- **Deaths / put back**: none
- **Last reply** f36227 after `watch 75s every 25s`: woke: time t=36227 ran=4500f hp=386/1000
- **What it said it wanted** (its words):
  - - keep my look level after being hit, so I could see what hit me (frames 769, 14436).
  - - see where the brackenmaw den is on `obs`, because the brackenmaw pounced from off screen (frame 15598).
  - - know how much a salve restores before taking it (it says "mends 350", which helped).
  - - tell which loot is worth taking without it silently setting down my weapon (frames 1504 and 15991).
  - - have a command to reach the base of the waterfall.
- **Why it said it stopped** (section 3b):
  - frame 36227: standing at (112,114) on a ledge, hp 386/1000, maul with 5 blows left, no armour, no salves. I was watching an idle lakestilt herd. This was "something else": I had reached the 10 minutes of game time and over a hundred commands.
  - I still wanted to find the brackenmaw's den, and to see whether the Novice can kill it or only avoid it. I wanted to reach the crag. I stopped only because I had hit the time target. Nothing in the game stopped me.

_The tester report above keeps sections 3-6; sections 1, 2 and 7 (its frame-by-frame diary) are in the transcript._
