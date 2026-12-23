# slot 2: underfall_plain-novice (slot2-20261223T161037-run7)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 12:48 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20261223T161037-run7.log`

### slot 2: underfall_plain-novice
- **Sight mode**: both
- **Played**: 46120 frames = 769 s of game time (12:48), 97 commands; began 16:10:37, ended 16:13:56 (log time).
- **Started**: `start underfall_plain novice`
- **First looked**: f22 `look round`; f262 `look at m0; watch 4s`; f982 `watch 12s every 4s`; f1008 `look at b20; raw w 3s wake`
- **First went**: f1008 `look at b20; raw w 3s wake`; f1108 `raw w 100 wake`; f1149 `do approach b20 3s`; f2117 `do approach c2 8s; look at c2; step 60`; f4121 `wake new=off; do goto -34 34 40s`
- **Positions** (frame @x,z y): f0 @-46,181 y-1; f1803 @-29,173 y-1; f10773 @-33,32 y38; f23999 @-128,640 y190; f30310 @-346,498 y190; f37127 @-31,44 y27; f40711 @-28,125 y-1; f46120 @97,78 y3
- **Farthest from the start**: 496 m at f27316; ended 176 m from the start at f46120 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the hulk's roof`; f22 `lure seen: the cart's trail`; f10691 `lure reached: the hulk's roof`; f42209 `lure reached: the cart's trail`
- **Stuck / refused**: f1763 `fight b20 15s; fight b20 15s; fight b20 15s` -> error no_target: nothing in view or remembered to aim at -- turn to find it (`look`, `step`); `obs` lists what is on screen; f5317 `fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s` -> error no_target: nothing in view or remembered to aim at -- turn to find it (`look`, `step`); `obs` lists what is on screen; f5317 `fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s` -> error no_target: nothing in view or remembered to aim at -- turn to find it (`look`, `step`); `obs` lists what is on screen; f5317 `fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s` -> error no_target: nothing in view or remembered to aim at -- turn to find it (`look`, `step`); `obs` lists what is on screen; f5317 `fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s` -> error no_target: nothing in view or remembered to aim at -- turn to find it (`look`, `step`); `obs` lists what is on screen; f5317 `fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s; fight b2 20s` -> error no_target: nothing in view or remembered to aim at -- turn to find it (`look`, `step`); `obs` lists what is on screen; f29894 `look 250 0; step 30; go -370 470 30s; go -430 480 30s` -> woke: unseen t=29894 ran=0f hp=835/1000 why="-430,480 has not been on your screen (to your left, 62 m); look at it first, or go to what you can see" run=r1 pic=51; f36073 `do goto -34 34 30s` -> error not_walkable: -34,34 cannot be reached on foot: walking stops 43 m short of that place: a drop of 154 m lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m -- `obs` and `look round` say what is round you; other places can still be gone to ... +23 more
- **Stalls** (within 4 m for 15 s or more): f0-f1008 (17 s) at -46,181
- **Deaths / put back**: f45031 fell/put back (`fight m0 20s; fight m0 20s; fight m0 20s; fight m0 20s; fight m0 20s; fight m0 20s; fight m0 20s; fight m0 20s; fight m0 20s; fight m0 20s; fight m0 20s; fight m0 20s`)
- **Last reply** f46120 after `obs; score`: (no woke line)
- **What it said it wanted** (its words):
  - see where a climb starts (when the slabs were over my head at the mountain, frame 26701)
  - know what the coloured beams meant before walking to them (I guessed they marked loot, frames 262-10691)
  - see how high the drop was before going over, and be told what it would cost (at the rim, frame 35485)
  - get the spear back easily after swapping to the maul (I left it at the wagon, frame 38422)
  - fight with a dodge I could time myself; the auto fight just traded blows with the brackenmaw (frames 42470-44393)
- **Why it said it stopped** (section 3b):
  - frame 46120: Standing among pine trees, 40 m from the brackenmaw and out of its sight, at full health with nothing in hand. Which one: something else. I had passed the 10-minute and 36000-frame marks and decided to stop.
  - What I still wanted to do next: get up the mountain to the frame on its summit, look at the other coloured beams, swim, and see the brackenmaw's den. Only my decision to stop prevented it, apart from the mountain, where I could not find the first step.

## Audit output

```
tool_use names:
      1  SubagentHandback
     98  mcp__play2__command

prompt the tester was given (28 chars):
---
start underfall_plain novice
---

notes:
  agentType=blind-playtester-2
  starting toolNames=['mcp__play2__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
