### slot 1: underfall novice (sonnet), TRAIL arm
- **Sight mode**: both
- **Tester model**: unknown (pass --model or --transcript)
- **Played**: 36074 frames = 601 s of game time (10:01), 107 commands; began 06:08:20, ended 06:11:24 (log time).
- **Started**: `start underfall novice`
- **First looked**: f0 `obs`; f22 `look round`; f843 `look +7; raw w 30`; f1758 `look 90 0; do goto -30 82 10s`
- **First went**: f324 `do goto -29 92`; f333 `do goto -33 94`; f576 `do goto -33 94 30s`; f633 `do goto -37 80 20s`; f668 `do goto -37 80 20s`
- **Positions** (frame @x,z y): f0 @-21,24 y45; f765 @-30,88 y1; f1670 @-31,92 y1; f3988 @-10,248 y-1; f26687 @6,125 y-1; f27446 @-36,98 y1; f32780 @-11,298 y-1; f36074 @-20,72 y1
- **Farthest from the start**: 1032 m at f13956; ended 48 m from the start at f36074 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f324 `lure seen: the hulk's roof`; f324 `lure seen: the cart's trail`; f35190 `lure reached: the cart's trail`
- **Stuck / refused**: f633 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f693 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f765 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f792 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f813 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f843 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f1670 `use; do attack b20 10s` -> woke: stuck t=1670 ran=64f hp=1000/1000 foes=2 nearest=b22@5.4m why="stuck: target gone: lost sight of it"; f13956 `do goto 900 600 60s` -> error not_walkable: 900,600 cannot be reached on foot: walking stops 272 m short of that place: a face 55 m hi ... +8 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f36074 after `raw d+dodge 8; raw w 60`: woke: time t=36074 ran=60f hp=170/1000 foes=3 nearest=m0@2.8m

#### Lead's read
- Audit passed, 10:01. The cart's trail was "seen" by the lure log at f324 (the walker never named it), and "reached" only at f35190, by chance, near the end.
- The walker mentioned "past waterfalls" in passing on a long goto but never made the fall a goal, and named no reason to go there. It went to the far east (600,850), came back, fought, and ended near the start.
- Verdict for this arm (Sonnet): the trail did NOT pull toward the fall.
