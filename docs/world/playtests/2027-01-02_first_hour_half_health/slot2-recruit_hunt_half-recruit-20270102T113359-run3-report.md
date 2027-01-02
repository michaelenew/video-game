# slot 2: recruit_hunt_half-recruit (slot2-20270102T113359-run3)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:00 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20270102T113359-run3.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a9ca3efe30240e4df.jsonl`

### slot 2: recruit_hunt_half-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 36050 frames = 601 s of game time (10:00), 358 commands; began 11:33:59, ended 11:39:22 (log time).
- **Started**: `start recruit_hunt_half recruit`
- **First looked**: f1375 `obs`; f1397 `look round`; f1983 `look at b65`; f2112 `look at b65`
- **First went**: f1577 `raw w 180 wake`; f1667 `raw w 90 wake`; f1787 `raw w 120 wake`; f1937 `raw w 150 wake`; f1983 `raw w 120 wake`
- **Positions** (frame @x,z y): f1375 @-89,40 y-0; f3079 @-205,46 y0; f4172 @-210,44 y0; f5346 @-191,37 y2; f6420 @-184,39 y4; f8998 @-62,24 y0; f26747 @-87,93 y2; f37425 @5,34 y0
- **Farthest from the start**: 227 m at f14608; ended 94 m from the start at f37425 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 22 long walks (374 s), 71 lines; longest stretch with nothing: 30 s at @-313,53 (walk ending f14464)
- **Stuck / refused**: f6380 `take plate` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f6380 `do goto -182.7 38.3` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f6400 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f6421 `go hunter` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f6621 `go The hunters in camp 60s` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f7541 `go Champion 20s` -> error no_target: `Champion` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f11840 `go -300 40 60s` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f12664 `climb up 20s` -> error no_target: `up` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z> ... +3 more
- **Stalls** (within 4 m for 15 s or more): f12640-f14488 (31 s) at -313,40; f23447-f24347 (15 s) at 36,94; f32575-f33585 (17 s) at 93,-50
- **Deaths / put back**: f8206 fell/put back (`take`)
- **Last reply** f37425 after `step 200`: woke: time t=37425 your bar full run=r1 pic=270
- **What it said it wanted** (its words):
  - - Read how much armour was left on the big creature. I could not tell whether my hits were wearing anything down (frame 2618).
  - - Know how far my dash reaches. I never learned that (frames 8290-8500).
  - - Use `go` while creatures were only nearby. It refused at frames 6380 and 8998-9201 ("screen_only").
  - - Climb with a real command. `climb up` is refused and `climb <x> <z>` gave no clear answer (frame 14464).
  - - See a landmarks line. I never saw one, so I had to guess coordinates.
- **Why it said it stopped** (section 3b):
  - frame 37425: I was in the third (shadow) practice course at 5.1,33.9, with a full bar, doing nothing in particular. Reason: the session reached 10:00 and I had done about 200 commands. It was "something else": I stopped because the minimum time was reached, not because I was dead or the game ended.
  - What I still wanted to do next: find the grazing-ground wreck (the 5 m grey structure with the flag), finish the blades course, and reach the top of the tall pillar. Nothing in the game stopped me. I just decided to stop.

## Audit output

```
tool_use names:
      1  SubagentHandback
    359  mcp__play2__command

prompt the tester was given (31 chars):
---
start recruit_hunt_half recruit
---

notes:
  agentType=blind-playtester-2 model=claude-sonnet-5-5
  starting toolNames=['mcp__play2__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
