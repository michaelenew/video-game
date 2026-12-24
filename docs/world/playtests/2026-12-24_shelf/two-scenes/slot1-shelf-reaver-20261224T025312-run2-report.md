# slot 1: shelf-reaver (slot1-20261224T025312-run2)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 11:33 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20261224T025312-run2.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/344d0d50-54f1-5897-a988-b4da1c1f70b0/subagents/agent-a6078bcd3b2f557c6.jsonl`

### slot 1: shelf-reaver
- **Sight mode**: both
- **Tester model**: claude-sonnet-5-6
- **Played**: 41601 frames = 693 s of game time (11:33), 134 commands; began 02:53:12, ended 02:57:54 (log time).
- **Started**: `start shelf reaver`
- **First looked**: f22 `look round`; f586 `look -90 ; step 10`; f696 `look 180 -30; step 30`; f756 `look 180 0; step 30; look at b15; step 30`
- **First went**: f666 `raw w 60; look 90 40; step 20`; f3765 `do approach b26 30s`; f4599 `raw w 20; raw e 6; step 45`; f4986 `look at b26; raw w 8; raw e 6; step 30; raw a+dodge 6; step 30`; f5108 `raw w+jump 6; step 40; fight b26 30s`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f2097 @-35,560 y190; f5261 @-239,525 y190; f9038 @-160,601 y190; f13513 @-348,521 y214; f22548 @-59,93 y107; f25393 @-41,87 y1; f41601 @-44,589 y197
- **Farthest from the start**: 551 m at f23047; ended 25 m from the start at f41601 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the seep`; f22 `lure seen: the tall grazer`; f22 `lure seen: the great bones`; f22 `lure seen: the near grazer`; f1316 `lure seen: the ring`; f1316 `lure seen: the nest's swarm`; f1316 `lure seen: the thing in the reeds`; f1316 `lure seen: the thicket`; f1316 `lure seen: the run`; f1316 `lure seen: the bone guard`; f1316 `lure reached: the near grazer`; f3195 `lure seen: the quarrel`; f3195 `lure reached: the tall grazer`; f3195 `lure seen: the carpet`; f4305 `lure reached: the run`; f19605 `lure seen: the bones by the hole`; f19605 `lure seen: the thing by the hole`; f19605 `lure reached: the carpet`; f22398 `lure seen: the hulk's roof`; f22398 `lure seen: the cart's trail`
- **Stuck / refused**: f576 `kit; task; bag; gear` -> error no_morph: you have no morph -- `start underfall morph`; f576 `kit; task; bag; gear` -> error no_loot: no gear -- `start underfall novice`; f756 `look 180 0; step 30; look at b15; step 30` -> error no_target: no `b15` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f2073 `go b28 30s` -> woke: unseen t=2073 ran=118f hp=750/750 why="the way there is not all on ground you have seen; look round first" run=r1 pic=17; f3259 `go b26 40s` -> woke: unseen t=3259 ran=0f hp=750/750 foes=4 nearest=b26@71.4m why="the way there is not all on ground you have seen; look round first"; f9791 `raw s+dodge 6; step 30; get away 20s` -> woke: slow t=9791 ran=687f hp=176/750 foes=1 nearest=b17@21.7m why="no nearer for 10s (best 28 m off, now 33 m) -- water up to 0.7 m deep round it" run=r1 pic=56; f11743 `do goto -400 610 40s` -> error not_walkable: -400,610 cannot be reached on foot: walking stops 3 m short of that place: a face 11 m high lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 5.1 m, and the hands catch an edge up to 7.4 m -- `obs` and `look round` say what is round you; other places can still be gone to; f13630 `do goto -338 608 60s` -> woke: stuck t=13630 ran=117f hp=176/750 why="stuck: no way on from here: 6 landings tried from 7 places, no open landing left" run=r1 pic=73 ... +7 more
- **Stalls** (within 4 m for 15 s or more): f23967-f25135 (19 s) at -46,84
- **Deaths / put back**: f22938 fell/put back (`step 120`)
- **Last reply** f41601 after `look 136 5; step 30; look +30 0; step 30; climb -132 613 60s`: woke: done t=41601 ran=0f hp=408/750 foes=2 nearest=b15@44.7m why="climbed 0.0 m in 0 steps, to y 197.0 m; the steps end here: water up to 3.0 m deep round it; the stone you came from is 10 m behind you to the right, 3 m down" run=r1 pic=127
- **What it said it wanted** (its words):
  - - know what each ability does, when I was trying out q, r, f and rmb (frames 68-576)
  - - heal without falling off the world, when I was at 176 hp (frame 6643)
  - - look at or take from the body with the lantern, which I saw at frame 22938 and which was not listed when I looked for it (frame 23047)
  - - find the start of the way up the tower (frame 7841) and past the mountain gap (frame 13259)
  - - see my character clearly when the shadow is standing with me (frame 1666)
- **Why it said it stopped** (section 3b):
  - frame 41601: Standing on a stone at the top of the climb, looking at the leaning tower. It was something else: I had passed the 10 minutes, climbed back to where I started from, and decided to stop.
  - What I still wanted to do next: climb the leaning tower, where something red sits partway up (frame 41333); reach the statue on the mountain; and see the rib-like skeleton up close (seen at frame 3765, never visited). The tower and mountain are blocked by ledges I could not reach. The skeleton I just did not get to.

## Audit output

```
tool_use names:
      1  SubagentHandback
    135  mcp__play1__command

prompt the tester was given (18 chars):
---
start shelf reaver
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
