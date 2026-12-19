### round 8, slot 1: underfall novice (Haiku)
- **Sight mode**: both
- **Tester model**: haiku
- **Played**: 36102 frames = 602 s of game time (10:01), 201 commands; began 06:57:02, ended 07:59:14 (log time).
- **Started**: `start underfall novice`
- **First looked**: f0 `obs`; f22 `look round`; f1263 `look at b21`; f1272 `look 85 0`
- **First went**: f324 `do goto -29 92 60s`; f333 `do goto -29 92 60s`; f544 `do goto -29 92 60s`; f687 `do goto -29 92 30s`; f690 `do goto -29 92 20s`
- **Positions** (frame @x,z y): f0 @-21,24 y45; f1722 @-25,101 y0; f3781 @-37,89 y2; f5754 @60,82 y1; f9543 @-42,92 y1; f12252 @33,178 y-1; f16670 @259,422 y4; f36102 @254,457 y-1
- **Farthest from the start**: 527 m at f17792; ended 514 m from the start at f36102.
- **Lures reached** (marker `cue[: ]`): none
- **Stuck / refused**: f22 `goto -29 92 60s` -> error unknown_command: no command `goto` -- `help`; f544 `take mail coat` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f858 `take guard's spear` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f902 `take guard's spear` -> error no_such_piece: no piece like `guard's spear` is the nearest; the nearest is the wheelwright's maul -- `t
- **Stalls** (within 4 m for 15 s or more): f8434-f9543 (18 s) at -42,92; f17792-f19652 (31 s) at 278,457; f19852-f36102 (271 s) at 254,457
- **Deaths / put back**: none
- **Last reply** f36102 after `raw rmb 20`: woke: time t=36102 ran=20f hp=451/1000 foes=1 nearest=c19@502.5m
- **What it said it wanted** (its words):
  - - ... rest and heal: hp never regenerated (50 hp for about 900 frames, 451 hp from 8578 to 36052). Only salves heal.
  - - ... see my own facing clearly while attacking: attack intent pitched the view to about -70 and stayed there, so I could not see the target.
  - - ... walk to a landmark by name: landmarks give bearing and distance but no coordinates, so goto needed me to guess.
  - - ... wake on a single event without the many "new" creature wakes: goto kept stopping every few hundred frames for a creature appearing.
  - - ... pick up a specific weapon when two are nearby: take took the nearest piece (maul) when I wanted the spear.
- **Why it said it stopped** (section 3b):
  - frame 36052 (10:00 session time): alive on the lake shore at about 254,457, hp 451/1000, 1 salve pot, guard's spear (26 blows), boiled jerkin. Stopped because the 10-minute requirement was reached and I had tried the listed items. The reason I stopped is "the session minimum was reached", not that nothing was left: I still wanted to go to the lid hole (landmark d520 R37) and the waterfall (d290 L48), which I never reached.
  - What I still wanted to do next: reach the lid hole and the waterfall; kill a lakestilt; watch a brackenmaw take one. Stopped by: I did not have coordinates for these landmarks, and the herd and brackenmaw were 450-500 m away across a lake.

_The tester report above keeps sections 3-6; sections 1, 2 and 7 (its frame-by-frame diary) are in the transcript._
