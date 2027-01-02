# slot 1: recruit_camp-recruit (slot1-20270102T150450-run3)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:01 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20270102T150450-run3.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a4d1b1c8666498549.jsonl`

### slot 1: recruit_camp-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 36070 frames = 601 s of game time (10:01), 79 commands; began 15:04:50, ended 15:06:09 (log time).
- **Started**: `start recruit_camp recruit`
- **First looked**: f0 `obs`; f22 `look round`; f22 `look +60`; f22 `obs`
- **First went**: f82 `do approach Champion`; f391 `raw w 120`; f584 `raw w 150 wake`; f704 `raw w 120 wake`; f804 `raw w 100 wake`
- **Positions** (frame @x,z y): f0 @-62,24 y0; f231 @-55,12 y0; f828 @-29,-17 y0; f1169 @-32,-2 y0; f2909 @-140,99 y1; f13586 @-55,11 y0; f22766 @84,98 y11; f36070 @25,-45 y0
- **Farthest from the start**: 172 m at f9509; ended 111 m from the start at f36070.
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 18 long walks (566 s), 53 lines; longest stretch with nothing: 30 s at @-8,102 (walk ending f18086)
- **Stuck / refused**: f82 `do approach Champion` -> error usage: `Champion` means nothing after `do approach` -- do <intent> [c3|m0|d1|near] [8s]; dodge takes l r f b; f201 `look at near` -> error no_target: no `near` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f231 `go captain` -> error no_target: `captain` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f1169 `do near` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f2759 `climb up 30s` -> error no_target: `up` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f2879 `go -100 200 60s` -> woke: unseen t=2879 your bar full why="-100,200 has not been on your screen (to your right, 108 m); look at it first, or go to what you can see"; f2909 `go -100 200 60s` -> woke: unseen t=2909 your bar full why="-100,200 has not been on your screen (to your right, 108 m); look at it first, or go to what you can see"
- **Stalls** (within 4 m for 15 s or more): f30670-f33670 (50 s) at 48,-44
- **Deaths / put back**: none
- **Last reply** f36070 after `raw w+jump 2400 wake`: woke: time t=36070 your bar full run=r1 pic=63
- **What it said it wanted** (its words):
  - - Address the captain or Champion by name or id with `go` or `approach`. `obs` listed no ids for camp figures.
  - - Be told when I am walking into a wall, so `raw w` does not burn thousands of frames.
  - - Talk to the captain. No interact key was bound.
  - - See a compass or map of where things are.
- **Why it said it stopped** (section 3b):
  - frame 36070: I was facing a grey wall at 25,-45 after 10:01 of game time. I stopped because the minimum time was reached, not because I had run out of things to try.
  - I still wanted to talk to the captain, work out what the training post does, and reach the top of the waterfall cliff. Nothing in the game stopped me. I could not find a way to talk to him, and I decided to stop.

## Audit output

```
tool_use names:
      1  SubagentHandback
     81  mcp__play1__command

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
