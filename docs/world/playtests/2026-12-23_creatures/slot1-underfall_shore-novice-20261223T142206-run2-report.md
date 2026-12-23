# slot 1: underfall_shore-novice (slot1-20261223T142206-run2)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:15 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20261223T142206-run2.log`

### slot 1: underfall_shore-novice
- **Sight mode**: both
- **Played**: 36933 frames = 616 s of game time (10:15), 95 commands; began 14:22:06, ended 14:25:13 (log time).
- **Started**: `start underfall_shore novice`
- **First looked**: f22 `look round`; f182 `watch 8s every 8s`; f182 `obs`; f276 `look at m0; raw lmb 4; step 20; raw lmb 4; step 10`
- **First went**: f542 `step 25; raw w+dodge 8; raw w 180 wake`; f624 `step 22; raw a+dodge 6; step 30; raw w+dodge 8; raw w 150 wake`; f660 `step 20; raw w 120 wake`; f744 `step 24; raw a+dodge 6; step 20; raw w 200 wake`; f902 `wake new=off; raw w+dodge 8; raw w 300 wake`
- **Positions** (frame @x,z y): f0 @-6,260 y1; f1020 @-3,204 y-0; f5344 @-35,31 y36; f6416 @-4,71 y1; f11926 @-129,398 y54; f25664 @-43,585 y197; f31800 @-282,502 y190; f36933 @-282,503 y190
- **Farthest from the start**: 497 m at f27894; ended 368 m from the start at f36933.
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the hulk's roof`; f22 `lure seen: the cart's trail`; f3560 `lure reached: the cart's trail`; f5187 `lure reached: the hulk's roof`
- **Stuck / refused**: f342 `get away from m0 15s` -> woke: cannot t=342 ran=0f hp=922/1000 foes=11 nearest=m0@0.9m why="nowhere further from m0 on ground you have seen: water up to 0.8 m deep round it"; f1860 `go wreck 90s` -> error no_target: `wreck` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f3560 `go -34 34 90s` -> woke: slow t=3560 ran=1700f hp=766/1000 foes=2 nearest=m0@2.8m why="no nearer for 10s (best 149 m off, now 151 m) -- seen ground 5.9 m up within 9 m is over a jump and no higher than the hands catch (a walk does not use the catch); a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; the stone you came from is 25 m behind you to the right, 1 m down" run=r1 pic=19; f5187 `take boiled; take guard; gear; obs` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f5187 `take boiled; take guard; gear; obs` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f5344 `step 5; take guard; step 5; gear; obs` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f7171 `go -9 75 15s; obs; take; step 5; gear` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f7572 `wake -dealt; raw s+dodge 6; get away from m0 20s` -> woke: cannot t=7572 ran=0f hp=949/1000 foes=1 nearest=m0@1.2m why="nowhere further from m0 on ground you have seen: seen ground 4.0 m up within 9 m is in a held jump's reach; seen ground 5.9 m up within 9 m is over a jump and no higher than the hands catch (a walk does not use the catch); a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m" run=r1 pic=48 ... +3 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f36933 after `score`: (no woke line)
- **What it said it wanted** (its words):
  - see where a flight of floating steps begins (frames 29941-35719, trying to reach the gate)
  - keep the camera out of walls in a fight (frames 6598-6934, trying to see the wall creature)
  - tell at a glance what a coloured beam marks before walking there (frames 22 and 30031, wondering if they were loot)
  - tell which nearby things are dangerous, since grazing lakestilts 400-600 m away counted as "foes" (frames 5655, 12922)
  - know whether the thing I was fighting had died or left (frame 6934, looking for the wall creature)
  - know what the brackenmaw's lying down meant before I poked it (frame 7483)
- **Why it said it stopped** (section 3b):
  - frame 36933: Standing on the upper plateau looking at the spiral mountain and its gate. It was something else: I had reached the time and command minimums, and I decided to stop.
  - What I still wanted to do next: get to the gate, go to the far beams (frame 30031), climb the ledged tower, and see what became of the brackenmaw. The gate was blocked by my not finding the first step. The others I simply chose not to do.

## Audit output

```
tool_use names:
      1  SubagentHandback
     96  mcp__play1__command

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
