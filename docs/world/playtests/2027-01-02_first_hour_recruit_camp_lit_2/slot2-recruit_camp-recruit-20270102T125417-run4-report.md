# slot 2: recruit_camp-recruit (slot2-20270102T125417-run4)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:00 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20270102T125417-run4.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-aedbde7c71ed0d344.jsonl`

### slot 2: recruit_camp-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 36040 frames = 601 s of game time (10:00), 349 commands; began 12:54:17, ended 12:59:57 (log time).
- **Started**: `start recruit_camp recruit`
- **First looked**: f0 `obs`; f22 `look round`; f1155 `look at b65`; f1337 `look at b65`
- **First went**: f322 `raw w 300 wake`; f722 `raw w 400 wake`; f846 `raw w 400 wake`; f855 `raw w 300 wake`; f1155 `raw w 300`
- **Positions** (frame @x,z y): f0 @-62,24 y0; f1833 @-193,45 y1; f3087 @-214,33 y-0; f4908 @-213,31 y-0; f6355 @-217,28 y-0; f9017 @20,13 y3; f20664 @-251,46 y1; f36040 @-168,46 y11
- **Farthest from the start**: 276 m at f33980; ended 108 m from the start at f36040 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 18 long walks (362 s), 78 lines; longest stretch with nothing: 19 s at @-239,-23 (walk ending f22164)
- **Stuck / refused**: f0 `go 128 wake` -> error no_target: `128 wake` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f22 `go banner 30s` -> error no_target: `banner` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f22 `go -188 46 30s` -> woke: unseen t=22 your bar full why="-188,46 has not been on your screen (ahead, 128 m); look at it first, or go to what you can see"; f6304 `go -217.9 29.0 10s` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f6324 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f8351 `look at c0 -15` -> error no_target: no `c0 -15` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f15068 `climb 150 20 40s` -> woke: unseen t=15068 your bar full why="150,20 has not been on your screen (to your left, 38 m); look at it first, or go to what you can see"; f20164 `climb 16 30s` -> error no_target: `16` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z> ... +1 more
- **Stalls** (within 4 m for 15 s or more): f11321-f12221 (15 s) at -50,-26; f34710-f36040 (22 s) at -171,46
- **Deaths / put back**: f8351 fell/put back (`take`)
- **Last reply** f36040 after `step 800`: woke: time t=36040 your bar full foes=4 nearest=c0@154.6m run=r1 pic=287
- **Hops**: 4 (made 0, landed 1, missed 3, by the hands 0, in the water 0)
  - missed: from @-316,27 y7 to @-318,27 y10
  - missed: from @-312,81 y6 to @-327,100 y0
  - missed: from @-328,102 y0 to @-328,102 y2
- **What it said it wanted** (its words):
  - - see a marker toward the hunters from frame 0 (I went the wrong way for 7000 frames and only found them by accident).
  - - tell whether my blow would land while the creature is recovering. Eight damage versus fifteen depends on timing I could not read.
  - - know how much health the big creature had. I only saw "nearly empty" and running totals of about 55.
  - - know when I am blocked by a wall. `raw w 900` just stood still.
  - - see where the stone pillar will end up, so I can aim it at a target in the practice stage.
  - - have `go <place name>` for the camp and the tower.
- **Why it said it stopped** (section 3b):
  - frame 36040: standing on a hill at -167.7,45.8, looking at the camp in the distance. Nothing left that I could get working; the session was at least 10:00.
  - What I still wanted to do next: get a target to break with the stone stage; leave the valley over a cliff; find out if the small critters can be fought. Nothing stopped me except that the game gave no hint how, and I decided to stop at 10:00.

## Audit output

```
tool_use names:
      1  SubagentHandback
    350  mcp__play2__command

prompt the tester was given (26 chars):
---
start recruit_camp recruit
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
