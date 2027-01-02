# slot 1: recruit_hunt_quarter-recruit (slot1-20270102T120319-run4)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:01 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20270102T120319-run4.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a387d5647ecc628c5.jsonl`

### slot 1: recruit_hunt_quarter-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 36069 frames = 601 s of game time (10:01), 224 commands; began 12:03:19, ended 12:07:39 (log time).
- **Started**: `start recruit_hunt_quarter recruit`
- **First looked**: f1408 `obs`; f1992 `look at b65`; f2361 `look at b65`; f2488 `look at b65`
- **First went**: f1528 `raw w 120 wake`; f1648 `raw w 120 wake`; f1828 `raw w 180 wake`; f1948 `raw w 120 wake`; f1992 `raw w 90 wake`
- **Positions** (frame @x,z y): f1408 @-89,40 y-0; f2806 @-212,54 y1; f3754 @-203,46 y0; f4740 @-192,40 y1; f5707 @-196,37 y0; f8604 @-23,0 y0; f13052 @-203,80 y0; f37477 @-203,44 y-0
- **Farthest from the start**: 217 m at f22113; ended 114 m from the start at f37477 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 15 long walks (294 s), 53 lines; longest stretch with nothing: 23 s at @17,33 (walk ending f33253)
- **Early presses**: 1, sooner than 15 frames after something showed: f5457 w 1 after mark
- **Chained answers**: 1, pressed before the reply that showed it was read: f5457 w 1 after mark
- **Stuck / refused**: f2052 `go b65 30s` -> woke: unseen t=2052 your bar about three tenths foes=1 nearest=b65@62.3m why="the way there is not all on ground you have seen; look round first"; f10644 `look at c0; step 25; raw rmb 40; step 90; look at c1; step 25; raw rmb 60; step 90` -> error no_target: no `c1` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f10984 `look at c4; step 25; raw rmb 50; step 90; look at c3; step 25; raw rmb 60; step 90` -> error no_target: no `c3` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f11137 `take` -> error no_loot: nothing to take here -- `start underfall novice`; f12592 `go -300 100 60s` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f13052 `go 203 100 swim 60s` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f13452 `climb up 30s` -> error no_target: `up` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f18122 `go 200 -40 90s` -> woke: unseen t=18122 your bar full why="200,-40 has not been on your screen (ahead, 164 m); look at it first, or go to what you can see"
- **Stalls** (within 4 m for 15 s or more): f8564-f9743 (20 s) at -23,0; f25318-f27053 (29 s) at -56,-44; f33253-f37477 (70 s) at -203,44
- **Deaths / put back**: f8564 fell/put back (`take`)
- **Last reply** f37477 after `step 900`: woke: time t=37477 your bar full foes=1 nearest=b67@20.5m run=r1 pic=221
- **Hops**: 5 (made 0, landed 3, missed 2, by the hands 0, in the water 0)
  - missed: from @-237,156 y7 to @-237,160 y12
  - missed: from @-230,86 y2 to @-230,94 y0
- **What it said it wanted** (its words):
  - - Read an enemy's health as a number or a finer bar. I could not tell whether my 8-damage hits were worth it (frames 3000-6000).
  - - Have `look at` turn instantly while fighting. I was trying to keep my swings on a moving creature.
  - - Be told when a held key gets me nowhere, for example "blocked by wall". I lost about 2000 frames at 22753 and 26518.
  - - Get a salve or some healing before a hunt that starts at 3/10 health (frame 1408).
  - - Know what the practice targets want. "left button lit" helped, but c1 and the "rocks on its pin" targets stayed unexplained.
  - - Go back to the other hunters' classes after taking one (frame 11137).
- **Why it said it stopped** (section 3b):
  - frame 37477: I was standing at (-202.7,44.4), throwing spells at the calves (b67 at about 8/10 health), next to the dead b65. I stopped because I had passed the 10-minute and 100-command minimums, and the three things I had left to try (new areas, climbing, the other classes) were all blocked. So: nothing left I wanted to do, mostly.
  - What I still wanted: to see over the mountain rim, to find the wreck or a way out of the valley, and to try the Shadow Reaver, Blood mage and Dual mage classes. The hunters who held them were gone from camp after I took the Elementalist, and the wall climbs kept failing.

## Audit output

```
tool_use names:
      1  SubagentHandback
    225  mcp__play1__command

prompt the tester was given (34 chars):
---
start recruit_hunt_quarter recruit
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
