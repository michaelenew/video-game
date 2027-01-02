# slot 1: recruit_hunt_half-recruit (slot1-20270102T113358-run3)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:04 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20270102T113358-run3.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a2d4ccfc505fb7bd6.jsonl`

### slot 1: recruit_hunt_half-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 36278 frames = 605 s of game time (10:04), 180 commands; began 11:33:58, ended 11:38:08 (log time).
- **Started**: `start recruit_hunt_half recruit`
- **First looked**: f1375 `obs`; f2270 `look round`; f2968 `look +90`; f5452 `look round`
- **First went**: f1517 `do goto -70 40 30s`; f1774 `do goto -40 40 30s`; f2031 `do goto -10 40 30s`; f2246 `do goto 15 40 30s`; f2483 `do goto 40 40 30s`
- **Positions** (frame @x,z y): f1375 @-89,40 y-0; f8775 @-176,29 y9; f9625 @-201,55 y0; f10379 @-216,55 y1; f11138 @-222,55 y0; f11958 @-248,46 y1; f14813 @-18,-3 y0; f37653 @85,-13 y10
- **Farthest from the start**: 198 m at f35375; ended 182 m from the start at f37653.
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 13 long walks (470 s), 71 lines; no stretch with nothing in it
- **Stuck / refused**: f5512 `go stream` -> error no_target: `stream` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f8144 `look at b65` -> error no_target: no `b65` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f9001 `do approach b65` -> woke: cannot t=9001 your bar about half foes=3 nearest=b67@17.7m why="a fight: from here it is your own presses (raw, step)" run=r1 pic=23; f13525 `go hunters` -> error no_target: `hunters` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f14813 `do goto -30 -60 60s` -> error not_walkable: -30,-60 cannot be reached on foot: walking stops 20 m short of that place: a face 25 m high lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 5.1 m, and the hands catch an edge up to 7.4 m -- `obs` and `look round` say what is round you; other places can still be gone to; f14813 `do goto -30 -40 40s` -> error not_walkable: -30,-40 cannot be reached on foot: walking stops 4 m short of that place: a face 11 m high lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 5.1 m, and the hands catch an edge up to 7.4 m -- `obs` and `look round` say what is round you; other places can still be gone to; f19253 `do goto -170 -60 60s` -> woke: stuck t=19253 your bar full why="stuck: no nearer the goal for 25s (best 146 m off, now 163 m)" run=r1 pic=153; f26134 `do goto -200 150 60s` -> woke: stuck t=26134 your bar full why="stuck: no nearer the goal for 25s (best 133 m off, now 167 m)" run=r1 pic=164 ... +2 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: f14416 fell/put back (`take`)
- **Last reply** f37653 after `do goto 120 -20 60s`: woke: stuck t=37653 your bar full why="stuck: no nearer the goal for 25s (best 65 m off, now 95 m)" run=r1 pic=180
- **What it said it wanted** (its words):
  - - Know which way the hunter pointed. I was trying to find "over the rise" (frames 1375-5428).
  - - Lock on to a creature so the camera stays on it. I was chasing b65 and lost many swings to turn lag (frames 10001-11900).
  - - Be told how long a dodge roll lasts. My short rolls at 10865 and 11041 cost me health.
  - - See what my hit was worth. Attacks during "head up" did 8 and during "head hanging" 15, but the game never said so.
  - - Read what blocked a path when `go` said "stuck" (frames 19253, 26134).
- **Why it said it stopped** (section 3b):
  - frame 37653: standing on a hillside at about 85,-12 after a "stuck" wake. I stopped because the 10 minutes and 100 commands were reached and I had done the hunt, become the Shadow Reaver and walked most of the valley. It was "nothing left I wanted to do" from the quest's side.
  - What I still wanted: to throw blades properly at the practice targets, to see where the water at 95,75 led, and to find the camp's other teachers. Nothing in the game stopped me; I decided to stop.

## Audit output

```
tool_use names:
      1  SubagentHandback
    181  mcp__play1__command

prompt the tester was given (31 chars):
---
start recruit_hunt_half recruit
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
