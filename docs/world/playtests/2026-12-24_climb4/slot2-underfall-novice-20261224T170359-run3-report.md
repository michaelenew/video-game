# slot 2: underfall-novice (slot2-20261224T170359-run3)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:01 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20261224T170359-run3.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/ee811d4d-3f16-596f-a516-0529fed709d7/subagents/agent-ae3ac86c7c492c6fe.jsonl`

### slot 2: underfall-novice
- **Sight mode**: both
- **Tester model**: sonnet
- **Hands mode**: the jumps were the tester's own (`climb` off, `go` only walked)
- **Played**: 36106 frames = 602 s of game time (10:01), 125 commands; began 17:03:59, ended 17:09:16 (log time).
- **Started**: `start underfall novice`
- **First looked**: f22 `look round`; f1987 `look 30 -15; step 20; obs`; f2418 `look at b19; watch 6s every 3s`; f2825 `look at b19; step 30; obs; raw lmb 4; step 60`
- **First went**: f562 `do goto -34 34`; f644 `do goto -45 29 ; obs`; f733 `do goto -54 24 ; obs`; f1023 `do goto -34 34; look 0 -10; obs`; f1143 `do goto -31 30; take maul; step 12; look round`
- **Positions** (frame @x,z y): f0 @-21,24 y45; f2731 @53,80 y1; f9772 @49,415 y2; f12776 @0,548 y2; f18696 @-219,502 y-1; f27492 @-186,418 y18; f30694 @-107,270 y1; f36106 @-97,348 y1
- **Farthest from the start**: 545 m at f19297; ended 333 m from the start at f36106.
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the hulk's roof`; f1305 `lure seen: the cart's trail`
- **What was passed**: 12 long walks (361 s), 68 lines; longest stretch with nothing: 19 s at @-137,534 (walk ending f17936)
- **Stuck / refused**: f1023 `do goto -34 34; look 0 -10; obs` -> woke: stuck t=1023 ran=290f hp=1000/1000 why="stuck: a jump from here on is yours (`hop`); in this session `go` only walks" run=r1 pic=7; f19297 `go crag 40s` -> woke: slow t=19297 ran=601f hp=965/1000 why="no nearer for 10s (best 305 m off, now 331 m) -- water up to 0.8 m deep round it" run=r1 pic=83
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f36106 after `raw a+dodge 8; raw a 30; do attack b24 15s`: woke: kill t=36106 ran=81f hp=853/1000 ev="you killed b24 a four-legged creature, about 3 m (it is dead; the last blow 27)" run=r1 pic=144
- **What it said it wanted** (its words):
  - see where a jump would land before making it (trying the floating stones).
  - have a run-up stop at the edge and jump, instead of running off (frames 13557 and 28048).
  - ask to be taken to the foot of the stairs I could see (looking for the first block).
  - tell two landmarks with the same name apart ("crag", frame 19297).
  - see the whole creature when I am under it. The screen was solid red (frames 29872, 30487).
  - know whether a dead creature leaves anything behind (frames 30965, 36106; I saw no loot listed).
- **Why it said it stopped** (section 3b):
  - frame 36106: Standing over the dead four-legged creature near the foot of the stairs. It was something else: I had passed the minimum session length (10:01 of session time) and decided to stop.
  - Still wanted to do: climb the stairs to the top, finish the floating stones to the roof hole, go up close to the brackenmaw, find out what the yellow lights are, and try the sparkling slab. Nothing in the game prevented these. I just stopped.

## Audit output

```
tool_use names:
      1  SubagentHandback
    126  mcp__play2__command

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
