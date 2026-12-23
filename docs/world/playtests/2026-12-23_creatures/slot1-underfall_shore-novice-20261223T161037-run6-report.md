# slot 1: underfall_shore-novice (slot1-20261223T161037-run6)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:17 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20261223T161037-run6.log`

### slot 1: underfall_shore-novice
- **Sight mode**: both
- **Played**: 37059 frames = 618 s of game time (10:17), 98 commands; began 16:10:37, ended 16:14:18 (log time).
- **Started**: `start underfall_shore novice`
- **First looked**: f0 `look at m0; eye`; f0 `obs`; f22 `look round; eye`; f22 `look at lid hole; eye`
- **First went**: f192 `raw w 120; eye; obs`; f23677 `look 95 0; step 20; raw w 40; raw w+jump 30; raw w+jump 30; raw w 30; eye; obs`; f31399 `do approach c0 40s`; f31535 `look at b22; raw a+dodge 8; step 20; raw w 40; raw lmb 4; step 30; raw lmb 4; step 30; eye; obs`; f32293 `look at c3; step 30; raw w+crouch 300; eye; obs`
- **Positions** (frame @x,z y): f0 @-6,260 y1; f576 @13,257 y-1; f9199 @-148,248 y6; f16152 @-35,56 y18; f23527 @-1,538 y1; f32893 @-4,154 y-1; f34462 @6,98 y-1; f37059 @-28,172 y-1
- **Farthest from the start**: 291 m at f23677; ended 91 m from the start at f37059 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the hulk's roof`; f22 `lure seen: the cart's trail`; f12261 `lure reached: the cart's trail`; f16962 `lure reached: the hulk's roof`
- **Stuck / refused**: f17252 `take maul; step 90; take mail; step 200; gear; obs` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f17252 `take maul; step 90; take mail; step 200; gear; obs` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f33751 `look at c3; watch 8s every 4s` -> error no_target: no `c3` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f36430 `raw s+dodge 8; get away from m0 15s` -> woke: slow t=36430 ran=774f hp=727/1000 foes=1 nearest=b20@29.5m why="no nearer for 10s (best 24 m off, now 40 m) -- seen ground 1.7 m up within 9 m is in a held jump's reach; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; water up to 0.8 m deep round it" run=r1 pic=89
- **Stalls** (within 4 m for 15 s or more): f3342-f5172 (30 s) at -145,259
- **Deaths / put back**: none
- **Last reply** f37059 after `raw d+dodge 8; raw d 40; fight b20 20s`: woke: loot t=37059 ran=58f hp=569/1000 foes=4 nearest=m0@0.4m ev="the maul's head works loose and flies off; you are bare-handed" run=r1 pic=92
- **What it said it wanted** (its words):
  - see the direction of a landmark as a compass heading, when trying to walk to the beams (frame 1016)
  - see the brackenmaw stand out from the ground when it is listed as ahead, when looking for it (frames 0-222)
  - have the camera move clear of trees and rocks, when trying to look from the crag (frame 26812)
  - know what the beams meant before walking to them, when choosing where to go (frame 22)
  - tell what the floating red cubes were, when looking around after the kill (frame 33815)
  - take something from the creatures I killed, after the "bright steel-grey" glint (frames 31963, 33689)
- **Why it said it stopped** (section 3b):
  - frame 37059: in the shallows, bare-handed, 569 hp, no salves, with the brackenmaw on top of me (flinching) and a crawler beside me. Something else: I had passed the 10 minutes and 36000 frames and had over a hundred commands, and the maul breaking was a natural place to end. Not dead, game not over.
  - What I still wanted to do next: go back up for the spear, reach the lid hole or find a climb up the falls, see the brackenmaw's den, and walk to the curled rock shape. Nothing in the game prevented it; I decided to stop.

## Audit output

```
tool_use names:
      1  SubagentHandback
     99  mcp__play1__command

prompt the tester was given (28 chars):
---
start underfall_shore novice
---

notes:
  agentType=blind-playtester-1
  starting toolNames=['mcp__play1__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
