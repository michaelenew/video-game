# slot 1: harrowgate_hunt-champion (slot1-20270102T063041-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:02 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20270102T063041-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a4f52d1085bd2cfa2.jsonl`

### slot 1: harrowgate_hunt-champion
- **Sight mode**: both
- **Tester model**: claude-sonnet-5-5
- **Played**: 36138 frames = 602 s of game time (10:02), 283 commands; began 06:30:41, ended 07:16:57 (log time).
- **Started**: `start harrowgate champion`
- **First looked**: f0 `obs`; f758 `look round`; f758 `look at c0`; f818 `look 20 0`
- **First went**: f818 `raw w 60`; f1020 `raw w+lmb 90`; f1062 `raw w+lmb 40`; f1125 `raw w+lmb 60`; f1155 `raw w+jump 30`
- **Positions** (frame @x,z y): f0 @-89,40 y-0; f4804 @110,22 y6; f20638 @-210,47 y0; f21200 @-211,48 y0; f22027 @-196,51 y1; f32310 @-210,89 y-2; f33232 @-229,29 y0; f36138 @19,39 y0
- **Farthest from the start**: 200 m at f4780; ended 108 m from the start at f36138 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 18 long walks (457 s), 73 lines; longest stretch with nothing: 16 s at @-179,115 (walk ending f31637)
- **Stuck / refused**: f0 `start harrowgate champion` -> error pinned: this slot plays only `start harrowgate_hunt champion`.; f0 `go teacher 30s` -> error no_target: `teacher` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f1463 `go on` -> error nothing_in_hand: there is nothing to go on with -- say it: `go <target>`, `climb <target>`, `do <intent>`; f4780 `do goto 130 30 60s` -> woke: stuck t=4780 your bar full why="stuck: no nearer the goal for 25s (best 59 m off, now 61 m)" run=r1 pic=30; f8541 `do goto 90 130 60s` -> woke: stuck t=8541 your bar full why="stuck: no nearer the goal for 25s (best 41 m off, now 54 m)" run=r1 pic=34; f13530 `do goto 110 -60 90s` -> woke: stuck t=13530 your bar full why="stuck: no nearer the goal for 25s (best 65 m off, now 106 m)" run=r1 pic=41; f13554 `go water 60s` -> error no_target: `water` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f16409 `do goto -30 -50 120s` -> error not_walkable: -30,-50 cannot be reached on foot: walking stops 12 m short of that place: a face 6 m high lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m -- `obs` and `look round` say what is round you; other places can still be gone to ... +9 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f36138 after `raw w+jump 300`: woke: time t=36138 your bar about three-quarters run=r1 pic=213
- **What it said it wanted** (its words):
  - - know which direction the hunter's "over the rise" pointed (frame 0, and again through the long search).
  - - get a compass or a marker on the grazing herd (frames 1489-19774).
  - - read the swing range and my own aim directly (frames 20740-21265, 33368-33518).
  - - turn to a creature in one step. `look at` drifted in pitch, and I kept missing at close range.
  - - cancel a raw walk when a creature appears. A `wake` walk stops only on events, and stopping aborted attacks, so I had to switch between the two.
  - - read how many swings or how much time a tell gives me before the violet shape turns red (frames 21099-21155).
- **Why it said it stopped** (section 3b):
  - frame 36138: near the camp at about (19,39), walking back with jump-runs after killing everything. Reason: something else (I had passed 10:00 of session time and over 36,000 frames and had done what the game pointed at). The hunter job was complete.
  - What I still wanted to do:
  - - finish the hammer course;
  - - find the orange dots in the sky;
  - - find where "the rise on the road back" marker led;
  - - feed the morph all 6 quills and watch what changed;
  - - use the teacher's route `take again`.
  - What stopped me: I decided to stop, not a game barrier.

## Audit output

```
tool_use names:
      1  SubagentHandback
    283  mcp__play1__command

prompt the tester was given (30 chars):
---
start harrowgate_hunt champion
---

notes:
  agentType=blind-playtester-1 model=claude-sonnet-5-5
  starting toolNames=['mcp__play1__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
