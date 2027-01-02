# slot 1: recruit_hunt-recruit (slot1-20270102T135513-run7)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: NOT MET (played 9:46 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20270102T135513-run7.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-afabc154eedd85219.jsonl`

### slot 1: recruit_hunt-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 35191 frames = 587 s of game time (9:46), 266 commands; began 13:55:13, ended 14:00:53 (log time).
- **Started**: `start recruit_hunt recruit`
- **First looked**: f1204 `obs`; f1788 `look at b65`; f1848 `obs`; f2190 `look at b67`
- **First went**: f1324 `raw w 120 wake`; f1504 `raw w 180 wake`; f1744 `raw w 240 wake`; f1788 `raw w 200 wake`; f1851 `do approach b65`
- **Positions** (frame @x,z y): f1204 @-89,40 y-0; f2759 @-220,40 y-0; f4911 @-32,-4 y0; f8212 @-215,39 y-0; f11186 @-188,76 y-0; f13920 @-200,37 y0; f21937 @109,51 y7; f36395 @6,95 y4
- **Farthest from the start**: 228 m at f28002; ended 110 m from the start at f36395 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 12 long walks (284 s), 49 lines; longest stretch with nothing: 12 s at @-123,10 (walk ending f7489)
- **Early presses**: 1, sooner than 15 frames after something showed: f7933 lmb 9 after sagging
- **Chained answers**: 3, pressed before the reply that showed it was read: f7933 lmb 9 after sagging; f11775 lmb 23 after sagging; f12929 lmb 64 after sagging
- **Stuck / refused**: f1204 `go banner 30s` -> error no_target: `banner` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f3157 `go captain 30s` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f3370 `go captain 40s` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f3670 `go captain 40s` -> error no_target: `captain` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f4911 `look at near` -> error no_target: no `near` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f7489 `do goto -200 45 60s` -> woke: cannot t=7489 your bar full foes=4 nearest=b67@20.4m why="a fight: from here it is your own presses (raw, step)" run=r1 pic=66; f15040 `do goto -58 -5 120s` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f16204 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take` ... +7 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f36395 after `do goto 0 200 150s`: woke: stuck t=36395 your bar about a fifth why="stuck: no nearer the goal for 25s (best 95 m off, now 105 m)" run=r1 pic=239
- **What it said it wanted** (its words):
  - - Talk to or face the captain (frame 5468). I could see him and read "the captain, who teaches", but had no way to use that.
  - - See my own health as a number, and heal without salves. My bar stayed at a fifth from frame 14844 onward.
  - - Lock onto a target so my swings did not wander (frames 8414-9767).
  - - Get a "this swing can hit now" signal so I did not waste presses on misses.
  - - Tell "head hanging, safe to hit" from "fan or lane about to come" in the text. I read the beast's poses correctly only after I got hit (frames 7959, 12900, 14844).
- **Why it said it stopped** (section 3b):
  - frame 36395: standing on a grassy slope south of the camp after a "stuck" stop, heading for (0,200). I stopped because I had passed 36000 frames and about 250 commands, not because the game ended.
  - What I still wanted: to reach the captain, to kill the big beast, and to see what is past the mountains. Nothing in the game stopped me. I decided to stop. The walls and the captain's barrier did block me earlier.

## Audit output

```
tool_use names:
      1  SubagentHandback
    268  mcp__play1__command

prompt the tester was given (26 chars):
---
start recruit_hunt recruit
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
