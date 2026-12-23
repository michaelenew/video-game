# slot 1: underfall_plain-novice (slot1-20261223T141049-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 11:29 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20261223T141049-run1.log`

### slot 1: underfall_plain-novice
- **Sight mode**: both
- **Played**: 41364 frames = 689 s of game time (11:29), 99 commands; began 14:10:49, ended 14:17:33 (log time).
- **Started**: `start underfall_plain novice`
- **First looked**: f22 `look round`; f22 `look 270 -5`; f52 `obs`; f72 `look at 0 0; look 240 -5; step 20`
- **First went**: f282 `look 307 -10; raw w 180`; f480 `look 305 -10; raw w 300 wake`; f483 `do goto -34 34 30s`; f534 `wake new=off; do goto -34 34 40s`; f1272 `do goto -24 77 30s`
- **Positions** (frame @x,z y): f0 @-46,181 y-1; f2070 @-52,69 y4; f4674 @-39,118 y1; f8984 @-35,30 y36; f11531 @-52,75 y1; f24416 @-88,434 y1; f36342 @-339,507 y190; f41364 @-202,569 y190
- **Farthest from the start**: 482 m at f37066; ended 418 m from the start at f41364.
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the hulk's roof`; f22 `lure seen: the cart's trail`; f1272 `lure reached: the cart's trail`; f8450 `lure reached: the hulk's roof`
- **Stuck / refused**: f7188 `take; step 60; gear` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f8570 `take jerkin; step 120; gear; obs` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f8690 `take spear; step 120; gear; obs` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f9474 `take; step 90; gear` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f10433 `wake new=off; go crag 90s` -> woke: slow t=10433 ran=852f hp=964/1000 why="no nearer for 10s (best 431 m off, now 439 m) -- seen ground 3.4 m up within 9 m is in a held jump's reach; seen ground 4.5 m up within 9 m is over a jump and no higher than the hands catch (a walk does not use the catch); the nearest seen ground higher than that within 9 m is 9.0 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; the stone you came from is 19 m ahead to your right, 2 m down" run=r1 pic=46; f12535 `fight b2 20s` -> woke: stuck t=12535 ran=683f hp=964/1000 foes=3 nearest=b1@17.4m why="stuck: target gone: lost sight of it" run=r1 pic=55; f12535 `fight b2 20s` -> error no_target: nothing in view or remembered to aim at -- turn to find it (`look`, `step`); `obs` lists what is on screen; f16699 `go crag 90s` -> woke: slow t=16699 ran=4164f hp=964/1000 foes=10 nearest=c0@270.4m why="no nearer for 10s (best 116 m off, now 131 m) -- seen ground 3.6 m up within 9 m is in a held jump's reach; the nearest seen slope above a jump within 9 m is 4.1 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; the stone you came from is 4 m ahead to your left, 3 m down" run=r1 pic=56 ... +7 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f41364 after `runs`: (no woke line)
- **What it said it wanted** (its words):
  - ... be told how high the wagon was before I tried to walk to it (I was looking for the caravan, frame 3989).
  - ... know what the green, blue and amber beams mean without walking to them (frame 4314).
  - ... find out whether the crawler I hit died or just slipped away (frame 12535).
  - ... keep the camera out of the wall while fighting beside it (frame 2453).
  - ... be shown where a climb begins when I can see its upper steps (tower, frame 35897).
- **Why it said it stopped** (section 3b):
  - frame 41364: standing on the upper land looking at the tower and the masted hill. It was something else: I had passed the time and command minimums and decided to stop.
  - I still wanted to climb the tower and reach the masted hill. For the tower, I could not find the first step. For the hill, the goto I tried toward it (-130,610) said a 5 m fall of water lay across the way; I did not try swimming or going round.
  - Not tried: using a salve (I was never low enough), the maul, and fighting the brackenmaw or a large creature.

## Audit output

```
tool_use names:
      1  SubagentHandback
     99  mcp__play1__command

prompt the tester was given (28 chars):
---
start underfall_plain novice
---

notes:
  agentType=blind-playtester-1
  starting toolNames=['mcp__play1__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester used the review strip (`runs`)
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
