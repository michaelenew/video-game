# slot 1: shelf-novice (slot1-20261223T150559-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 11:36 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20261223T150559-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/49eb70f1-af04-5a5e-9d0d-b57c0ac347b6/subagents/agent-a9a4fca7d78a0aa91.jsonl`

### slot 1: shelf-novice
- **Sight mode**: both
- **Tester model**: claude-sonnet-5-6
- **Played**: 41809 frames = 697 s of game time (11:36), 138 commands; began 15:05:59, ended 16:06:47 (log time).
- **Started**: `start shelf novice`
- **First looked**: f22 `look round`; f22 `obs`; f330 `look at -26.8 565; do goto -26.8 565`; f356 `look round`
- **First went**: f330 `look at -26.8 565; do goto -26.8 565`; f9133 `look 264 -15; step 30; raw w 40; obs`; f9185 `raw w 12; raw w+jump 30; raw w 10; obs`; f9405 `raw w 14; raw w+jump 45; step 40; obs`; f9675 `look 172 -20; step 40; raw w+jump 90; step 30; obs`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f4675 @-342,526 y204; f9003 @-340,543 y201; f10524 @-344,523 y204; f16885 @-115,118 y190; f27415 @-8,564 y177; f37489 @-83,194 y-1; f41809 @-24,78 y1
- **Farthest from the start**: 556 m at f19559; ended 496 m from the start at f41809.
- **Lures reached** (marker `^lure (reached|seen): `): f35728 `lure seen: the cart's trail`; f35728 `lure seen: the hulk's roof`; f41809 `lure reached: the cart's trail`
- **Stuck / refused**: f1425 `go -200 575 60s` -> woke: unseen t=1425 ran=0f hp=1000/1000 why="-200,575 has not been on your screen (ahead, 102 m); look at it first, or go to what you can see"; f2451 `go -250 572 90s` -> woke: unseen t=2451 ran=380f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=8; f3275 `go -330 570 90s` -> woke: unseen t=3275 ran=387f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=10; f5658 `look 270 10; go -340 550 60s` -> woke: cannot t=5658 ran=0f hp=1000/1000 why="-340,550 -- walking stops 3 m short of that place: a face 11 m high lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m"; f7320 `go -420 500 90s` -> woke: unseen t=7320 ran=0f hp=1000/1000 why="-420,500 has not been on your screen (ahead to your left, 83 m); look at it first, or go to what you can see"; f7440 `go -300 495 60s` -> woke: unseen t=7440 ran=0f hp=1000/1000 why="-300,495 has not been on your screen (to your left, 41 m); look at it first, or go to what you can see"; f16815 `go lid hole 150s` -> woke: unseen t=16815 ran=4312f hp=875/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=60; f16815 `go -34 34 90s` -> woke: unseen t=16815 ran=0f hp=875/1000 why="-34,34 has not been on your screen (ahead, 117 m); look at it first, or go to what you can see" ... +9 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f41809 after `raw a 15; step 30; raw lmb 4; step 30; obs`: woke: time t=41809 ran=30f hp=372/1000 foes=2 nearest=b1@37.4m run=r1 pic=119
- **What it said it wanted** (its words):
  - see where my jump would land, or how close an edge must be for the hands to catch it (mountain stairs, frames 9215-12443)
  - pull myself up from a hang and know which button does it (frame 11611)
  - see how far down a drop is before dodging near it (frame 27344)
  - be told what a Rush is bound to (the kit lists only sword, spear, hammer, dodge, jump, crouch; frame 27194)
  - ask what the beams and the orb are (frames 27895, 41730)
  - find a way to the wagon whose wheel I could hear (frame 16815)
  - heal; the Champion left the Novice's salves at the rock (frame 27194)
- **Why it said it stopped** (section 3b):
  - frame 41809: Standing by the green beam and orb on the cavern floor, with 372 hp. Which of these: something else. I had passed 10 minutes and 100 commands, the biggest creature I met was dead, and I decided to stop.
  - What I still wanted to do next: find out what the green, blue and amber beams are for (in the game, walking up to and swinging at the green one did nothing visible); finish the mountain stairs to the frame on top (my jumping); reach the wagon (a drop); go to the lakestilt herd and its "LEADER" (I just stopped).

## Audit output

```
tool_use names:
      1  SubagentHandback
    138  mcp__play1__command

prompt the tester was given (18 chars):
---
start shelf novice
---

notes:
  agentType=blind-playtester-1 model=claude-sonnet-5-6
  starting toolNames=['mcp__play1__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
