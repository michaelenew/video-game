# slot 1: recruit_hunt-recruit (slot1-20270102T121721-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:00 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20270102T121721-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a3649d8d5fc251d1d.jsonl`

### slot 1: recruit_hunt-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 37214 frames = 620 s of game time (10:20), 298 commands; began 12:17:21, ended 12:22:33 (log time).
- **Started**: `start recruit_hunt recruit`
- **First looked**: f1204 `obs`; f1798 `look round`; f1890 `look at b65`; f2160 `look at b65`
- **First went**: f1384 `raw w 180 wake`; f1504 `raw w 120 wake`; f1624 `raw w 120 wake`; f1774 `raw w 150 wake`; f1812 `raw w 120 wake`
- **Positions** (frame @x,z y): f1204 @-89,40 y-0; f2905 @-209,58 y1; f4318 @-209,65 y1; f5727 @-221,62 y0; f6909 @-219,52 y0; f9667 @0,-2 y0; f21270 @-1,-42 y-0; f37214 @-76,91 y3
- **Farthest from the start**: 249 m at f29535; ended 53 m from the start at f37214 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 25 long walks (420 s), 92 lines; longest stretch with nothing: 25 s at @-276,-16 (walk ending f31375)
- **Stuck / refused**: f1890 `go b65 30s` -> woke: unseen t=1890 your bar full foes=4 nearest=b67@46.3m why="the way there is not all on ground you have seen; look round first"; f7290 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f8481 `go hunters 60s` -> error no_target: `hunters` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f9667 `climb 30s` -> error usage: where to? -- climb <target> [30s]: take the stones and steps up toward it; f10407 `go 200 100 60s` -> woke: unseen t=10407 your bar full why="200,100 has not been on your screen (behind you to the left, 210 m); look at it first, or go to what you can see"; f21270 `climb 270 20 40s` -> woke: unseen t=21270 your bar full why="270,20 has not been on your screen (to your right, 278 m); look at it first, or go to what you can see"
- **Stalls** (within 4 m for 15 s or more): f24055-f24955 (15 s) at -30,-14; f34419-f36094 (28 s) at -71,-11
- **Deaths / put back**: none
- **Last reply** f37214 after `step 120`: woke: time t=37214 your bar full run=r1 pic=227
- **What it said it wanted** (its words):
  - - see a path to the unreachable target. At frame 1890 `go b65` refused, and I had no compass or map.
  - - tell when I'm blocked by a wall. At frame 10707 I held w for 600 frames against a wall.
  - - see the enemy's health bar as a number, so I could tell whether my hits mattered. At frame 2530 I could not tell whether 15 damage was a lot.
  - - get the dodge and the strike in one `raw` line without the turn delay. I wanted to dodge the stomp disc and counter-stab (frames 3137-3189).
  - - know where the practice targets are when they are behind walls (frame 19176).
  - - hit a far target with shuriken and see the flight path (frame 9465).
- **Why it said it stopped** (section 3b):
  - frame 37214: standing on a steep slope near the stream (-76, 91), in the Shadow Reaver form. I stopped because the session clock reached 10:00 and I had used over 150 commands. Something else: the game did not end and I did not die.
  - What I still wanted to do next: find the grazing herd again and try the Reaver on the two smaller creatures (b66-b68); finish the blades course; take the shadow-send into combat; find out what the orange dots in the sky are (I saw them at frames 2244 and 2361, near the mountain, and never went to look). Nothing in the game stopped me; I stopped because of the time limit.

## Audit output

```
tool_use names:
      1  SubagentHandback
    298  mcp__play1__command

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
