# slot 2: underfall-novice (slot2-20261224T212104-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:00 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20261224T212104-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/ee811d4d-3f16-596f-a516-0529fed709d7/subagents/agent-a6315575be7716e47.jsonl`

### slot 2: underfall-novice
- **Sight mode**: both
- **Tester model**: sonnet
- **Played**: 36050 frames = 601 s of game time (10:00), 124 commands; began 21:21:04, ended 21:27:54 (log time).
- **Started**: `start underfall novice`
- **First looked**: f22 `look round`; f934 `look round`; f1052 `look +60 -20; obs`; f2262 `watch 20s every 5s`
- **First went**: f899 `wake new=off; do goto -34 34 30s`; f908 `do goto -37 30 10s; take spear; gear`; f1052 `do goto -34 38 8s`; f2454 `do goto -30 54 40s`; f2483 `do goto -33 55 10s; take salve; step 2; gear`
- **Positions** (frame @x,z y): f0 @-21,24 y45; f7927 @14,533 y1; f9660 @-5,551 y0; f13192 @1,556 y-1; f21311 @-169,365 y25; f29603 @-31,87 y2; f33809 @-53,72 y1; f36050 @-0,106 y-1
- **Farthest from the start**: 537 m at f8447; ended 85 m from the start at f36050 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the hulk's roof`; f1052 `lure reached: the hulk's roof`; f2454 `lure seen: the cart's trail`; f7903 `lure reached: the cart's trail`
- **What was passed**: 13 long walks (397 s), 72 lines; longest stretch with nothing: 14 s at @-108,545 (walk ending f18748)
- **Stuck / refused**: f899 `wake new=off; do goto -34 34 30s` -> woke: stuck t=899 ran=749f hp=1000/1000 why="stuck: a jump from here on is yours (`hop`); in this session `go` only walks" run=r1 pic=4; f934 `take salve` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f8867 `hop at 270 140 run 0.4s` -> error unseen: that place is not on your screen -- look at it first; f18748 `do approach c17 15s` -> woke: stuck t=18748 ran=0f hp=1000/1000 foes=10 nearest=c10@33.0m why="stuck: no way on from here: 0 landings tried from 1 places, no open landing left"; f20233 `step 30; do dodge l 1s; fight c17 10s` -> error no_target: nothing in view or remembered to aim at -- turn to find it (`look`, `step`); `obs` lists what is on screen; f20286 `get away from c10 15s` -> woke: cannot t=20286 ran=53f hp=970/1000 foes=9 nearest=c19@1.3m why="a jump from here on is yours (`hop`); in this session `go` only walks" run=r1 pic=73; f33394 `go -31 30 30s` -> woke: cannot t=33394 ran=868f hp=757/1000 foes=6 nearest=m0@6.1m why="a jump from here on is yours (`hop`); in this session `go` only walks" run=r1 pic=117; f35254 `gear; get away from m0 20s` -> woke: slow t=35254 ran=1008f hp=441/1000 foes=7 nearest=m0@7.2m why="no nearer for 10s (best 22 m off, now 41 m) -- water up to 0.8 m deep round it" run=r1 pic=129
- **Stalls** (within 4 m for 15 s or more): f1052-f2262 (20 s) at -36,37; f30355-f31326 (16 s) at -32,80
- **Deaths / put back**: none
- **Last reply** f36050 after `do goto -0.9 104 10s; look round`: woke: time t=36050 ran=24f hp=143/1000 foes=3 nearest=b5@1.3m run=r1 pic=139
- **Hops**: 2 (made 0, landed 1, missed 0, by the hands 0, in the water 1)
  - water: from @-1,548 y2 to @4,553 y-1
- **What it said it wanted** (its words):
  - see where a jump will land before I take it (trying for the first floating disc, frames 9685-13898)
  - ask for a gentle or short hop to a stone I'm looking at (same place)
  - know which stone is the first one of the climb (frames 8637-8867)
  - walk back up to the wagon for the maul (frames 31326-33394)
  - know whether I was the one who killed the young lakestilt (frame 20233)
  - go back and help the hurt man, or talk to him (frame 0 onward)
- **Why it said it stopped** (section 3b):
  - frame 36050: Standing in shallow water, bare-handed, no armour, no salves, 143 hp, with a swarm beside me and the brackenmaw limping off. Something else: I had reached the 10 minutes asked for.
  - What I still wanted to do: follow the blood to the brackenmaw's den, get the maul, climb the floating stones to the sky, and see what the "lid hole" is. What stopped me was my own decision to stop, though low hp and a climb I couldn't manage made the first three look hard.

## Audit output

```
tool_use names:
      1  SubagentHandback
    124  mcp__play2__command

prompt the tester was given (22 chars):
---
start underfall novice
---

notes:
  agentType=blind-playtester-2 model=sonnet
  starting toolNames=['mcp__play2__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
