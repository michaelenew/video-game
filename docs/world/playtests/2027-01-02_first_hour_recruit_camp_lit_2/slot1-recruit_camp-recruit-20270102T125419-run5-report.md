# slot 1: recruit_camp-recruit (slot1-20270102T125419-run5)

- **Audit**: PASS
- **Resumes**: 1
- **Minimum**: MET (played 10:04 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20270102T125419-run5.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-ad50707227b17fd3e.jsonl`

### slot 1: recruit_camp-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 36283 frames = 605 s of game time (10:04), 225 commands; began 12:54:19, ended 13:00:30 (log time).
- **Started**: `start recruit_camp recruit`
- **First looked**: f0 `obs`; f22 `look round`; f846 `look at b65`; f1279 `look at b65`
- **First went**: f322 `raw w 300 wake`; f622 `raw w 300 wake`; f846 `raw w 300 wake`; f1583 `raw w 30 wake`; f1603 `raw w+lmb 20 wake +dealt`
- **Positions** (frame @x,z y): f0 @-62,24 y0; f1822 @-196,42 y0; f2431 @-189,39 y2; f4244 @-81,-2 y4; f14300 @-207,41 y-0; f16974 @-222,134 y-2; f20946 @-56,-11 y0; f36283 @-174,-6 y8
- **Farthest from the start**: 255 m at f15741; ended 116 m from the start at f36283 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 22 long walks (399 s), 72 lines; longest stretch with nothing: 15 s at @-274,-17 (walk ending f32953)
- **Stuck / refused**: f0 `go banner 20s` -> error no_target: `banner` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f846 `go 2 w 10s` -> error no_target: `2 w` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f1279 `go b67 15s` -> woke: cannot t=1279 your bar full foes=4 nearest=b67@17.9m why="a fight: from here it is your own presses (raw, step)" run=r1 pic=7; f2159 `go b65 3s` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f4481 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f6297 `climb up 30s` -> error no_target: `up` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f11162 `do goto 200 -40 60s` -> woke: stuck t=11162 your bar about eight tenths why="stuck: no nearer the goal for 25s (best 96 m off, now 101 m)" run=r1 pic=91; f14145 `do goto -300 60 90s` -> woke: cannot t=14145 your bar about eight tenths foes=4 nearest=b67@19.0m why="a fight: from here it is your own presses (raw, step)" run=r1 pic=101 ... +5 more
- **Stalls** (within 4 m for 15 s or more): f33853-f35683 (30 s) at -224,-25
- **Deaths / put back**: none
- **Last reply** f36283 after `raw w 600`: woke: time t=36283 your bar about four tenths run=r1 pic=190
- **Hops**: 2 (made 0, landed 2, missed 0, by the hands 0, in the water 0)
- **What it said it wanted** (its words):
  - - Talk to or see the camp people. I walked onto them and nothing was drawn or said.
  - - Have `look at <creature>` keep my aim level (I was trying to keep facing a moving creature).
  - - Be told when I am pushing into a wall and not moving.
  - - Find the wreck loot, or get health back. I was trying to heal after the big hit at frame 18381.
- **Why it said it stopped** (section 3b):
  - frame 36283: I was on a hillside at about -174,-6, walking. This was "something else": I reached the 10 minute minimum. I had nothing left that I could reach. I still wanted to find the wreck loot and kill the big creature, but I was at about four tenths health with no salves, so I stopped.

## Audit output

```
tool_use names:
      2  SubagentHandback
    226  mcp__play1__command

prompt the tester was given (26 chars):
---
start recruit_camp recruit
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
