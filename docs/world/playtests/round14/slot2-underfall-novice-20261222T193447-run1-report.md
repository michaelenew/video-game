# slot 2: underfall-novice (slot2-20261222T193447-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:02 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20261222T193447-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/ee811d4d-3f16-596f-a516-0529fed709d7/subagents/agent-a3d260a464e35eb8c.jsonl`

### slot 2: underfall-novice
- **Sight mode**: both
- **Tester model**: haiku
- **Played**: 36157 frames = 603 s of game time (10:02), 118 commands; began 19:34:47, ended 23:01:39 (log time).
- **Started**: `start underfall novice`
- **First looked**: f0 `obs`; f120 `look +64; step 2s`; f740 `look round`; f960 `look 0 -10; obs`
- **First went**: f389 `do goto -34 34 40s`; f403 `do goto -34 30 20s`; f588 `do goto -44 29 30s`; f656 `do goto -45 28 10s`; f960 `do goto -34 36 30s`
- **Positions** (frame @x,z y): f0 @-21,24 y45; f960 @-33,34 y38; f2607 @-44,64 y14; f5490 @-4,70 y1; f7115 @41,113 y1; f14387 @-30,576 y44; f20703 @-18,590 y-1; f36157 @-22,567 y-1
- **Farthest from the start**: 574 m at f21604; ended 543 m from the start at f36157.
- **Lures reached** (marker `^lure (reached|seen): `): f120 `lure seen: the hulk's roof`; f389 `lure seen: the cart's trail`; f389 `lure reached: the hulk's roof`; f5349 `lure reached: the cart's trail`
- **Stuck / refused**: f389 `take boiled jerkin` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f648 `take mail coat; step 1s; gear` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f1752 `take salve` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f2209 `go course 60s` -> woke: unseen t=2209 ran=221f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=17; f2233 `go course 60s` -> woke: unseen t=2233 ran=0f hp=1000/1000 why="the way there is not all on ground you have seen; look round first"; f2293 `go waterfall 60s` -> woke: unseen t=2293 ran=0f hp=1000/1000 why="the way there is not all on ground you have seen; look round first"; f2413 `go waterfall 60s` -> woke: unseen t=2413 ran=0f hp=1000/1000 foes=10 nearest=c29@669.5m why="the way there is not all on ground you have seen; look round first"; f3428 `get away from m0 15s` -> woke: unseen t=3428 ran=157f hp=1000/1000 foes=2 nearest=b1@26.0m why="the way there is not all on ground you have seen; look round first" run=r1 pic=27 ... +11 more
- **Stalls** (within 4 m for 15 s or more): f15719-f16943 (20 s) at -12,566; f26557-f36157 (160 s) at -22,567
- **Deaths / put back**: none
- **Last reply** f36157 after `look at near; wake +dealt; wake`: (no woke line)
- **What it said it wanted** (its words):
  - - Find a salve and check where the wreck's loot lies: I wished for a list of every piece's position (out-of-sight items were not listed) when searching round the wagon at frame 1152-1964.
  - - Walk to `course` in one go: I wished the bot would look round for me when it said "unseen" (frame 2233).
  - - Use `look at near` at frame 10:02: it said "no near"; I wished `near` worked for looking (not only ids).
  - - Know whether I was swimming: the status said "free air" while in deep water (frame 15539), so I could not tell from the status line.
- **Why it said it stopped** (section 3b):
  - frame 36157 (game clock 10:02): standing in water near the waterfall at -21.5,567, held 927/1000 hp, mail coat and spear. Reason: "something else" -- I reached the minimum 10 minutes and over 120 commands, and I had covered the wreck, fights, falls, swims, the course, the waterfall, and watch. I then started the morph scenario at frame 0 and stopped there, without playing it.
  - What I still wanted to do next: take the morph's cage and parts (gnawers tooth at -34,82, hornback egg at -39,83), and look at how the brackenmaw kills a lakestilt herd from a safe distance. What stopped me: I was out of time I had planned for, and the bot's walking through stone and water kept getting stuck.

## Audit output

```
tool_use names:
      1  SubagentHandback
    119  mcp__play2__command

prompt the tester was given (22 chars):
---
start underfall novice
---

notes:
  agentType=blind-playtester-2 model=haiku
  starting toolNames=['mcp__play2__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1, total_tokens_reminder x118
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
