# slot 1: shelf-novice (slot1-20261223T192420-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 11:55 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20261223T192420-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/49eb70f1-af04-5a5e-9d0d-b57c0ac347b6/subagents/agent-a929172082a4675ff.jsonl`

### slot 1: shelf-novice
- **Sight mode**: both
- **Tester model**: claude-sonnet-5-6
- **Played**: 42946 frames = 716 s of game time (11:55), 148 commands; began 19:24:20, ended 20:51:39 (log time).
- **Started**: `start shelf novice`
- **First looked**: f22 `look round`; f22 `obs`; f24 `look 0; step 2`; f26 `look 90; step 2`
- **First went**: f387 `do goto -26.8 565 20s`; f2176 `do approach b19 20s`; f5609 `raw w+jump 24; step 30; obs`; f5717 `raw w+jump 24; step 30; raw w+jump 24; step 30; obs`; f5942 `raw w+jump 60; step 40; obs`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f2548 @-140,637 y190; f5842 @-354,517 y214; f13157 @-30,567 y190; f19391 @-350,526 y212; f25277 @-115,85 y190; f28850 @-61,-28 y190; f42946 @181,678 y-1
- **Farthest from the start**: 603 m at f28850; ended 230 m from the start at f42946 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the lookout on the drop`; f22 `lure seen: the seep`; f22 `lure seen: the tall grazer`; f22 `lure seen: the great bones`; f24 `lure seen: the drag's end`; f24 `lure seen: the green`; f24 `lure seen: the feeders`; f387 `lure seen: the nest's swarm`; f387 `lure seen: the southern grazer`; f417 `lure seen: the thicket`; f417 `lure seen: the flitter`; f417 `lure seen: the thing in the reeds`; f1398 `lure seen: the bone guard`; f1398 `lure reached: the flitter`; f1684 `lure seen: the ring`; f2176 `lure reached: the nest's swarm`; f9309 `lure reached: the bone guard`; f9309 `lure reached: the great bones`; f22981 `lure seen: the spoor's end`; f22981 `lure seen: the thing by the hole`; f24437 `lure reached: the spoor's end`; f24980 `lure reached: the thing by the hole`; f34818 `lure reached: the lookout on the drop`
- **Stuck / refused**: f3967 `go mountain 90s` -> woke: unseen t=3967 ran=760f hp=968/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=26; f11825 `go -26.8 566 90s` -> woke: cannot t=11825 ran=1241f hp=831/1000 why="a jump from here lands nowhere nearer: seen ground 5.9 m up within 9 m is over a jump and no higher than the hands catch (a walk does not use the catch); the nearest seen ground higher than that within 9 m is 6.3 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; water up to 3.0 m deep round it" run=r1 pic=51; f11849 `look round; go -40 560 60s` -> woke: cannot t=11849 ran=0f hp=831/1000 why="a jump from here lands nowhere nearer: seen ground 5.9 m up within 9 m is over a jump and no higher than the hands catch (a walk does not use the catch); the nearest seen ground higher than that within 9 m is 6.3 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; water up to 3.0 m deep round it" run=r1 pic=52; f13071 `step 30; obs; gear` -> error no_loot: no gear -- `start underfall novice`; f21328 `look at lid hole; step 20; go lid hole 90s` -> woke: unseen t=21328 ran=1504f hp=469/1000 foes=1 nearest=b25@84.8m why="the way there is not all on ground you have seen; look round first" run=r1 pic=83; f22981 `wake new=off; go lid hole 90s` -> woke: unseen t=22981 ran=1609f hp=469/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=85; f23595 `look round; go lid hole 90s` -> woke: unseen t=23595 ran=590f hp=469/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=86; f23801 `look round; go lid hole 90s; obs` -> woke: cannot t=23801 ran=182f hp=469/1000 why="a jump from here lands nowhere nearer: you have seen no ground within 9 m, higher or lower, that a jump lands on" run=r1 pic=87 ... +2 more
- **Stalls** (within 4 m for 15 s or more): f24980-f26294 (22 s) at -115,85; f27098-f28358 (21 s) at -80,22; f35048-f35948 (15 s) at -28,552
- **Deaths / put back**: none
- **Last reply** f42946 after `watch 12s every 12s`: woke: time t=42946 ran=720f hp=211/1000 foes=10 nearest=c23@27.2m run=r1 pic=140
- **What it said it wanted** (its words):
  - see which ledge the climb message meant ("6.4 m up within 9 m") while trying to get higher on the mountain (frame 19241).
  - heal somehow; I carried "salves 0/2" all game while trying to recover from the fall (frame 19804).
  - know that lmb raises a stone; `kit` did not list it and I found it by guessing (frame 13071-13157).
  - tell whether my Cataclysm (e) was hitting; I saw no hit line for it during the fight (frame 25026-26238).
  - know what the coloured beams are when I was walking toward the lid hole (frame 25771-27098).
  - know what "sword active" meant on my bare-handed Novice after the swarm died (frame 2548).
- **Why it said it stopped** (section 3b):
  - frame 42946: Standing in shallow water about 27 m from the lakestilts, watching. It was something else: I had passed the minimum time and command count and decided to stop on a good moment.
  - What I still wanted: walk to the waterfall and the crag, see what the LEADER does, find a way back up, try the coloured beams, and reach the summit frame on the mountain. Nothing in the game stopped me from the first three. The summit beat me earlier.

## Audit output

```
tool_use names:
      1  SubagentHandback
    148  mcp__play1__command

prompt the tester was given (18 chars):
---
start shelf novice
---

notes:
  agentType=blind-playtester-1 model=claude-sonnet-5-6
  starting toolNames=['mcp__play1__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
