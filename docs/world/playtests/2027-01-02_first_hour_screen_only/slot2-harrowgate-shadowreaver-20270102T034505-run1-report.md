# slot 2: harrowgate-shadowreaver (slot2-20270102T034505-run1)

- **Audit**: PASS
- **Resumes**: 3
- **Minimum**: MET (played 10:01 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20270102T034505-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a40a12b4d42ba3bf6.jsonl`

### slot 2: harrowgate-shadowreaver
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 36079 frames = 601 s of game time (10:01), 306 commands; began 03:45:05, ended 03:49:10 (log time).
- **Started**: `start harrowgate shadowreaver`
- **First looked**: f436 `look at c0`; f458 `look at c1`; f493 `obs`; f493 `look at c1`
- **First went**: f974 `raw w 60`; f1252 `raw w 240 wake`; f1292 `raw w+jump 40`; f1302 `raw w+dodge 10`; f1502 `raw w 200 wake`
- **Positions** (frame @x,z y): f0 @-62,24 y0; f1302 @-41,-0 y5; f7021 @8,-5 y0; f7758 @-62,24 y0; f10354 @-214,46 y0; f11344 @-179,57 y9; f28618 @57,-48 y6; f36079 @-219,64 y1
- **Farthest from the start**: 186 m at f18646; ended 162 m from the start at f36079.
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 18 long walks (350 s), 60 lines; no stretch with nothing in it
- **Stuck / refused**: f1012 `go -40 60 30s` -> woke: unseen t=1012 your bar full why="-40,60 has not been on your screen (to your right, 42 m); look at it first, or go to what you can see"; f6648 `take again` -> error nothing_near: no `again` lies about here -- `obs` lists `part` and `loot` lines; `take <name>` goes for the nearest that matches; f6648 `take` -> error nothing_near: nothing lies within reach -- `obs` lists `part` and `loot` lines; f9743 `go b68 30s` -> woke: cannot t=9743 your bar full foes=4 nearest=b68@19.4m why="a fight: from here it is your own presses (raw, step); the stone you came from is 177 m to your left, 1 m down" run=r1 pic=103; f11036 `gear` -> error no_loot: no gear -- `start underfall novice`; f11320 `take` -> error nothing_near: nothing lies within reach -- `obs` lists `part` and `loot` lines
- **Stalls** (within 4 m for 15 s or more): f13842-f14742 (15 s) at -98,-36; f15642-f16602 (16 s) at -76,-24; f24694-f27994 (55 s) at 59,-44; f28294-f30671 (40 s) at 57,-48; f35155-f36079 (15 s) at -219,64
- **Deaths / put back**: none
- **Last reply** f36079 after `step 300 wake`: woke: time t=36079 your bar nearly full run=r1 pic=238
- **What it said it wanted** (its words):
  - - see the marker "The rise on the road back" explain itself when I arrived (frame 11320).
  - - know how far a blade flies (frames 587 to 984).
  - - see my own blow land; numbers show only "over it" (frames 9931 to 10995).
  - - pull up from a ledge once hanging (frames 29641 to 30345).
  - - tell which enemy moves I can stun, and which blows make my hit do 23 (frames 9931 to 10995).
- **Why it said it stopped** (section 3b):
  - frame 36079: standing at -218.7,64.4 on the green hills in the west, after the fight with b66. The reason was something else: the 10-minute minimum was reached.
  - What I still wanted: to finish b66, b67 and b68, and to see what the hunter's "Bring back what you find" leads to. Nothing stopped me except reaching the minimum.

## Audit output

```
tool_use names:
      4  SubagentHandback
    306  mcp__play2__command

prompt the tester was given (29 chars):
---
start harrowgate shadowreaver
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
