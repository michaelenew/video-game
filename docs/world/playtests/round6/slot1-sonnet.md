### slot 1: underfall novice (sonnet)
- **Sight mode**: both
- **Tester model**: unknown (pass --model or --transcript)
- **Played**: 36162 frames = 603 s of game time (10:02), 134 commands; began 01:05:30, ended 01:36:11 (log time).
- **Started**: `start underfall novice`
- **First looked**: f0 `obs`; f2166 `look 150 0`; f2671 `look round`; f3260 `look 90 0`
- **First went**: f294 `do goto 30 90 30s`; f936 `do goto -29 92 60s`; f1297 `do goto -29 92 60s`; f1361 `do goto -37 96 20s`; f2822 `do goto -37 80 15s`
- **Positions** (frame @x,z y): f0 @-21,24 y45; f2646 @-35,91 y1; f7895 @-6,431 y-3; f18928 @58,762 y-14; f26520 @-54,109 y1; f27636 @-31,182 y-1; f28707 @-43,96 y1; f36162 @98,680 y-15
- **Farthest from the start**: 978 m at f14895; ended 667 m from the start at f36162.
- **Lures reached** (marker `^lure (reached|seen): `): f294 `lure seen: the hulk's roof`; f2646 `lure reached: the hulk's roof`
- **Stuck / refused**: f294 `take mail coat` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f1297 `take guard's spear` -> error no_such_piece: no piece like `guard's spear` is the nearest; the nearest is the mail coat -- `take` take; f2125 `do attack b20 8s` -> woke: stuck t=2125 ran=195f hp=911/1000 foes=2 nearest=b21@4.9m why="stuck: target gone: lost sight of it"; f13118 `do goto 400 1000 60s` -> error not_walkable: 400,1000 cannot be reached on foot: walking stops 39 m short of that place: a face 188 m h; f14895 `do goto 260 1050 40s` -> error not_walkable: 260,1050 cannot be reached on foot: walking stops 84 m short of that place: a face 188 m h; f26464 `do goto -60 40 30s` -> error not_walkable: -60,40 cannot be reached on foot: walking stops 26 m short of that place: a face 8 m high ; f27857 `use` -> error no_salve: you carry no salve -- `gear` shows what you carry; f29203 `do attack c7 8s` -> woke: stuck t=29203 ran=44f hp=1000/1000 foes=9 nearest=c4@2.5m why="stuck: target gone: lost sight of it"
- **Stalls** (within 4 m for 15 s or more): f1361-f2671 (22 s) at -34,93; f34958-f36162 (20 s) at 101,678
- **Deaths / put back**: none
- **Last reply** f36162 after `step 400`: woke: time t=36162 ran=400f hp=1000/1000

#### Lead's read (round 6)
- Audit passed (with the usual system-prompt warning); 10:02 played.
- The tester never named the waterfall. It crossed the lake at x -6, z 431 (past the lake stops), went on to (58, 762) and the back wall at z ~950, refused at a 188 m face, and ended at (98, 680) on "a cyan slope" it read as water-walls. The fall was not a goal; the crag was not tried; no stop was named or climbed.
- Its time went to the wagon loot, the Brackenmaw fight (the best part, it says) and long empty goto walks.
- Faults it named that are ours: long empty walks; cyan slopes read as walls; "the plain is closed off". Not ours: the camera pitching down in `do attack` (engine), hp bars and take-in-one (rig/systems).
