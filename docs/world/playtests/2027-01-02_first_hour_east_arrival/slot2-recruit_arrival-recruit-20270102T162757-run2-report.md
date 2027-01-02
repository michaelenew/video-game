# slot 2: recruit_arrival-recruit (slot2-20270102T162757-run2)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:03 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20270102T162757-run2.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a1c99aa34b66e5fa2.jsonl`

### slot 2: recruit_arrival-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 36206 frames = 603 s of game time (10:03), 210 commands; began 16:27:57, ended 16:32:18 (log time).
- **Started**: `start recruit_arrival recruit`
- **First looked**: f0 `obs`; f22 `look round`; f22 `obs`; f1445 `look round`
- **First went**: f142 `raw w 120 wake`; f442 `raw w 300 wake`; f842 `raw w 400 wake`; f1421 `do goto -20 -12 30s`; f1706 `do goto -36 -13 20s`
- **Positions** (frame @x,z y): f0 @86,-17 y0; f3342 @-158,19 y14; f4448 @-205,50 y0; f5358 @-202,52 y0; f6690 @-200,66 y1; f10754 @-188,59 y4; f30551 @-27,-4 y0; f36206 @-158,-5 y12
- **Farthest from the start**: 405 m at f13791; ended 245 m from the start at f36206.
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 11 long walks (415 s), 55 lines; longest stretch with nothing: 16 s at @-310,65 (walk ending f13791)
- **Early presses**: 1, sooner than 15 frames after something showed: f4188 lmb 0 after sagging
- **Chained answers**: 3, pressed before the reply that showed it was read: f4188 lmb 0 after sagging; f5751 d 40 after mark; f5959 a 38 after mark
- **Stuck / refused**: f0 `go captain 30s` -> error no_target: `captain` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f22 `go on` -> error nothing_in_hand: there is nothing to go on with -- say it: `go <target>`, `climb <target>`, `do <intent>`; f1706 `look at near` -> error no_target: no `near` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f1706 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f9096 `use` -> error no_salve: you carry no salve -- `gear` shows what you carry; f11724 `climb down` -> error no_target: there is no lower place you have stood on -- `go <x> <z>`, or a name from the `landmarks:` line; f23857 `do goto 260 -30 120s` -> woke: stuck t=23857 your bar about four tenths why="stuck: no nearer the goal for 25s (best 153 m off, now 166 m)" run=r1 pic=150; f29053 `do goto 100 200 120s` -> woke: stuck t=29053 your bar about four tenths why="stuck: no nearer the goal for 25s (best 108 m off, now 138 m)" run=r1 pic=153 ... +8 more
- **Stalls** (within 4 m for 15 s or more): f35006-f36206 (20 s) at -158,-5
- **Deaths / put back**: none
- **Last reply** f36206 after `step 1200`: woke: time t=36206 your bar full run=r1 pic=187
- **What it said it wanted** (its words):
  - - talk to or target the captain and hunters (`go captain`, `look at captain`), since they showed no ids.
  - - see my own and the enemy's actual numbers (HP). I only saw bars rounded to tenths.
  - - hold my swing or spell without `wake` cancelling it. The reply often came back mid-swing at a frame change.
  - - turn and aim faster while fighting. Chaining look and raw commands cost me my worst hits (frames 5782, 6620).
  - - know what the Dark and Light auto spells did. No number showed when I fired them (frames 10754-10945).
  - - know which lesson I was on, and have the practice exit be obvious (frame 31355).
- **Why it said it stopped** (section 3b):
  - frame 36206: standing on a hill near (-158, -5) in camp's west, Dual mage, full bar. Reason: something else. I had passed 10 minutes of game time and over 190 commands, and I chose to stop.
  - What I still wanted: the other three herd creatures (b67 and b68, about 2 m), the other hunter classes (Champion, Shadow Reaver, Elementalist, Blood mage), and to see what is above the 15 m faces and past the east cliff. The game did not stop me. My walking just could not reach them, and I did not want to spend more time grinding.

## Audit output

```
tool_use names:
      1  SubagentHandback
    212  mcp__play2__command

prompt the tester was given (29 chars):
---
start recruit_arrival recruit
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
