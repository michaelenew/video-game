### slot 1: underfall novice (sonnet), CONTROL (landmark line, no trail)
- **Sight mode**: both
- **Tester model**: unknown (pass --model or --transcript)
- **Played**: 36117 frames = 602 s of game time (10:01), 99 commands; began 05:57:57, ended 06:00:51 (log time).
- **Started**: `start underfall novice`
- **First looked**: f0 `obs`; f22 `look +26; look round`; f1066 `look 218 0; do attack b22 6s`; f1239 `look 223 0; step 10; do attack b22 6s`
- **First went**: f324 `do goto -29 92`; f333 `do goto -30 82`; f579 `do goto -30 82 30s`; f621 `do goto -30 82 30s`; f667 `do goto -37 80 30s`
- **Positions** (frame @x,z y): f0 @-21,24 y45; f784 @-31,89 y1; f1384 @-37,94 y1; f2610 @-13,133 y-1; f15766 @398,900 y2; f26812 @219,809 y2; f35593 @-39,93 y1; f36117 @-36,99 y1
- **Farthest from the start**: 1050 m at f17174; ended 76 m from the start at f36117 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the hulk's roof`
- **Stuck / refused**: f621 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f774 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f784 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f2873 `use; do attack b20 10s` -> error no_salve: you carry no salve -- `gear` shows what you carry; f3016 `do attack b20 10s` -> woke: stuck t=3016 ran=143f hp=766/1000 foes=2 nearest=b14@7.9m why="stuck: target gone: lost sight of it"; f15766 `do goto 700 1100 90s` -> error not_walkable: 700,1100 cannot be reached on foot: walking stops 140 m short of that place: a face 112 m ; f15766 `do goto 600 1000 90s` -> error not_walkable: 600,1000 cannot be reached on foot: walking stops 33 m short of that place: a face 188 m h; f15766 `do goto 570 1000 90s` -> error not_walkable: 570,1000 cannot be reached on foot: walking stops 33 m short of that place: a face 188 m h ... +4 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f36117 after `do goto -45 86 20s`: woke: windup t=36117 ran=56f hp=394/1000 foes=4 nearest=m0@1.1m ev="m0 brackenmaw rake 30f d4"

#### Lead's read
- Audit passed, 10:01. Never named the waterfall, though the first `obs` view describes it: "a bluish band streaming downward, to the left, 598 m away, about 147 m tall ... moving". It went wagon -> lake -> the far east (398,900) -> back to the wagon.
- The new `landmarks:` line never printed: it is gated off in replies that carry a picture, and testers run with pictures ("sight mode both"). So both control and trail arms ran without it.
