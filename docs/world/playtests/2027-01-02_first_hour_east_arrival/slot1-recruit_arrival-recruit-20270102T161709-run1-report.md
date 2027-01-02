# slot 1: recruit_arrival-recruit (slot1-20270102T161709-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:01 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20270102T161709-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a551baf11c460286a.jsonl`

### slot 1: recruit_arrival-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 36102 frames = 602 s of game time (10:01), 295 commands; began 16:17:09, ended 16:26:54 (log time).
- **Started**: `start recruit_arrival recruit`
- **First looked**: f0 `obs`; f22 `look round`; f22 `obs`; f1051 `look at near`
- **First went**: f22 `do approach captain 30s`; f142 `raw w 120`; f1111 `raw w 60`; f1111 `do approach near 8s`; f1301 `raw w 120`
- **Positions** (frame @x,z y): f0 @86,-17 y0; f9393 @-62,89 y4; f21185 @-212,48 y0; f22075 @-231,57 y-0; f23369 @-244,36 y2; f25438 @-217,40 y-0; f29210 @22,-4 y0; f36102 @18,-4 y0
- **Farthest from the start**: 340 m at f23761; ended 70 m from the start at f36102 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 15 long walks (364 s), 70 lines; longest stretch with nothing: 12 s at @4,35 (walk ending f9369)
- **Early presses**: 2, sooner than 15 frames after something showed: f21595 lmb 2 after sagging; f24727 w 1 after mark
- **Chained answers**: 2, pressed before the reply that showed it was read: f21595 lmb 2 after sagging; f24727 w 1 after mark
- **Stuck / refused**: f0 `go captain 30s` -> error no_target: `captain` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f22 `do approach captain 30s` -> error usage: `captain` means nothing after `do approach` -- do <intent> [c3|m0|d1|near] [8s]; dodge takes l r f b; f1051 `look at near` -> error no_target: no `near` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f1111 `do approach near 8s` -> error no_target: nothing in view or remembered to aim at -- turn to find it (`look`, `step`); `obs` lists what is on screen; f1301 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f6236 `go 200 0 60s` -> woke: unseen t=6236 your bar full why="200,0 has not been on your screen (behind you to the right, 137 m); look at it first, or go to what you can see"; f6690 `go on` -> error nothing_in_hand: there is nothing to go on with -- say it: `go <target>`, `climb <target>`, `do <intent>`; f9369 `climb up 30s` -> error no_target: `up` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z> ... +5 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f36102 after `look 0 0; step 300`: woke: time t=36102 your bar full foes=1 nearest=c4@1.3m run=r1 pic=245
- **Hops**: 1 (made 0, landed 0, missed 1, by the hands 0, in the water 0)
  - missed: from @84,-15 y9 to @89,-20 y8
- **What it said it wanted** (its words):
  - - target the camp hunters and the captain by id or name (`go captain`, `look at captain`) and not by coordinates.
  - - see a clear prompt on arrival about what to do (fight the herd, take the plate to a hunter).
  - - see a health number or a finer bar on a large creature. "About four tenths" stays the same for many hits.
  - - heal during a fight. The Novice has no salves at the start.
  - - know the jump and reach limits before I spent time on the practice target c4.
  - - get a text hint which hunter gives which class.
  - - find out what the second `take` at the captain's board was meant to teach.
- **Why it said it stopped** (section 3b):
  - frame 36102: at 17.6,-4.5 in the sword course, with c4 still unbroken. It was nothing left I wanted to do. I had passed the 10:00 minimum and I was stuck on c4.
  - I still wanted to break c4, try the second lesson type at the captain (the second `take` gave the same sword course), and look for the other hunters' classes. Nothing in the game stopped me except that I could not reach c4.

## Audit output

```
tool_use names:
      1  SubagentHandback
    295  mcp__play1__command

prompt the tester was given (29 chars):
---
start recruit_arrival recruit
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
