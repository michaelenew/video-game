# slot 2: shelf-novice (slot2-20261223T191050-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 14:21 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20261223T191050-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/cba3beb4-9039-5b28-bb10-9a9c0ed8b5f0/subagents/agent-ade7f2abebf482491.jsonl`

### slot 2: shelf-novice
- **Sight mode**: both
- **Played**: 51697 frames = 862 s of game time (14:21), 110 commands; began 19:10:50, ended 19:17:01 (log time).
- **Started**: `start shelf novice`
- **First looked**: f22 `look round`; f82 `look +180; step 1s`; f142 `look at course; step 1s`; f511 `look round`
- **First went**: f484 `do goto -26.8 565 10s`; f1055 `do goto -70 570 20s`; f1835 `do goto -140 560 30s`; f1994 `do goto -148 556 8s; look -20 -35; step 1s`; f7083 `do goto -340 543 60s`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f7083 @-327,547 y190; f13361 @-420,588 y190; f19309 @-338,520 y190; f27715 @-133,103 y190; f34863 @-39,519 y190; f43398 @125,575 y190; f51697 @-11,515 y2
- **Farthest from the start**: 553 m at f28868; ended 60 m from the start at f51697 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): none
- **Stuck / refused**: f3156 `go mountain 90s` -> woke: unseen t=3156 ran=1042f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=12; f3483 `go mountain 90s` -> woke: unseen t=3483 ran=207f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=14; f24397 `go on 100s` -> woke: unseen t=24397 ran=1534f hp=589/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=52; f25760 `go lid hole 120s` -> woke: unseen t=25760 ran=1243f hp=589/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=54; f25880 `look at lid hole; step 2s; go lid hole 120s` -> woke: unseen t=25880 ran=0f hp=589/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=55; f27124 `do approach near 2s; look 303 -12; step 2s; go lid hole 120s` -> error no_target: nothing in view or remembered to aim at -- turn to find it (`look`, `step`); `obs` lists what is on screen; f27124 `do approach near 2s; look 303 -12; step 2s; go lid hole 120s` -> woke: unseen t=27124 ran=1124f hp=589/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=56; f27715 `look at lid hole; look +0 -12; step 2s; go lid hole 120s` -> woke: unseen t=27715 ran=471f hp=589/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=57 ... +11 more
- **Stalls** (within 4 m for 15 s or more): f8993-f10037 (17 s) at -350,522
- **Deaths / put back**: none
- **Last reply** f51697 after `look at m0; step 3s; obs`: woke: time t=51697 ran=180f hp=582/1000 foes=1 nearest=m0@425.1m run=r1 pic=97
- **What it said it wanted** (its words):
  - - see where the climbing route goes next when the stair seems to end (mountain, frame 8993-22339)
  - - walk toward a far place without stopping to look at the ground first (lid hole, frame 22863-27715)
  - - tell how far a drop is safe before I step off (hard landings, frame 10158-22863)
  - - tell that water below would catch me (before frame 48055)
  - - follow a creature I had seen after it left the screen (LEADER, frame 43398)
  - - get to the wagon I could hear (frame 28748-30298)
- **Why it said it stopped** (section 3b):
  - frame 51697: Standing in the underground forest as a Champion, hp 582, looking toward the brackenmaw. Which of these: something else. I had decided to stop, having passed the 10 minutes and 100 commands asked of me and ending on a new place.
  - What I still wanted to do next, and what stopped me from doing it: Find the brackenmaw and fight something, go to the three beams, and finish the mountain. Only my decision to stop, apart from the mountain, where I never found the next step.

## Audit output

```
tool_use names:
      1  SubagentHandback
    110  mcp__play2__command

prompt the tester was given (18 chars):
---
start shelf novice
---

notes:
  starting toolNames=['mcp__play2__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
