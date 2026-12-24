# slot 1: shelf-champion (slot1-20261224T165607-run5)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:13 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20261224T165607-run5.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/ee811d4d-3f16-596f-a516-0529fed709d7/subagents/agent-a19cb96f67e1cb0ad.jsonl`

### slot 1: shelf-champion
- **Sight mode**: both
- **Tester model**: sonnet
- **Played**: 36818 frames = 614 s of game time (10:13), 102 commands; began 16:56:07, ended 17:00:50 (log time).
- **Started**: `start shelf champion`
- **First looked**: f22 `look round`; f22 `look at b15 ; eye 960x540`; f152 `look at b28 ; step 30 ; eye 960x540`; f182 `look at b15 ; step 30 ; eye 960x540`
- **First went**: f122 `raw jump 20 ; raw w+dodge 20 ; raw w 60`; f362 `raw w 180 ; eye 960x540`; f541 `do approach b15 8s ; eye 960x540`; f2239 `do approach b15 6s ; raw lmb 4 ; raw - 16 ; raw lmb 4 ; raw - 16 ; raw lmb 4`; f2298 `look at b15 ; raw w+lmb 6 ; raw w 10 ; raw lmb 4 ; raw - 16 ; raw lmb 4 ; raw - 16`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f1176 @-81,583 y190; f3315 @-117,614 y196; f7898 @-326,546 y190; f12503 @-118,456 y190; f19274 @-81,28 y190; f26717 @-130,455 y190; f36818 @-23,28 y43
- **Farthest from the start**: 550 m at f36630; ended 547 m from the start at f36818.
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the seep`; f22 `lure seen: the tall grazer`; f22 `lure seen: the herd`; f22 `lure seen: the great bones`; f22 `lure seen: the near grazer`; f122 `lure seen: the thicket`; f122 `lure seen: the thing in the reeds`; f362 `lure seen: the bone guard`; f541 `lure seen: the run`; f541 `lure reached: the near grazer`; f3415 `lure seen: the nest's swarm`; f3415 `lure seen: the ring`; f6400 `lure seen: the west herd`; f6648 `lure reached: the great bones`; f12353 `lure seen: the quarrel`; f12353 `lure reached: the run`; f12353 `lure seen: the carpet`; f12503 `lure reached: the seep`; f14617 `lure reached: the herd`; f19226 `lure seen: the bones by the hole`; f19226 `lure seen: the thing by the hole`; f19226 `lure reached: the bones by the hole`; f19226 `lure reached: the thing by the hole`; f28421 `lure reached: the bone guard`; f36666 `lure seen: the hulk's roof`; f36708 `lure seen: the cart's trail`
- **What was passed**: 13 long walks (360 s), 65 lines; longest stretch with nothing: 21 s at @-92,254 (walk ending f19226)
- **Stuck / refused**: f4584 `go -185 575 90s ; eye 960x540` -> woke: cannot t=4584 ran=0f hp=513/1000 why="-185,575 -- walking stops 61 m short of that place: a drop of 37 m lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m"; f5579 `go down 30s ; go down 30s ; eye 960x540` -> error no_target: there is no lower place you have stood on -- `go <x> <z>`, or a name from the `landmarks:` line; f12509 `get away 8s ; eye 960x540` -> woke: cannot t=12509 ran=0f hp=183/1000 why="a jump from here lands nowhere nearer: water up to 3.0 m deep round it"; f28459 `hop at 300 150 run 3m ; eye 960x540` -> error unseen: that place is not on your screen -- look at it first; f36708 `look 120 -35 ; raw w 30 ; eye 960x540 ; gear ; bag ; take` -> error no_loot: no gear -- `start underfall novice`; f36708 `look 120 -35 ; raw w 30 ; eye 960x540 ; gear ; bag ; take` -> error no_morph: you have no morph -- `start underfall morph`; f36708 `look 120 -35 ; raw w 30 ; eye 960x540 ; gear ; bag ; take` -> error no_loot: nothing to take here -- `start underfall novice`
- **Stalls** (within 4 m for 15 s or more): f1176-f2149 (16 s) at -81,583; f28589-f30389 (30 s) at -228,558; f32840-f36140 (55 s) at -28,574
- **Deaths / put back**: f36630 fell/put back (`step 60 ; eye 960x540 ; step 120 ; eye 960x540 ; step 180 ; eye 960x540`)
- **Last reply** f36818 after `step 90 ; look at m0 ; step 20 ; eye 960x540`: woke: time t=36818 ran=20f hp=1000/1000 foes=27 nearest=m0@58.7m run=r1 pic=116
- **What it said it wanted** (its words):
  - frame 2149 and 3693: My own character filled the screen next to a wall or enemy and hid what I wanted to see.
  - eat, rest or find something to heal with (wanted at frame 10057 and after)
  - reach the top of the mountain and see what the frame up there is (frame 9774)
  - find out what the red-brown block on the tower was (frame 362)
  - climb onto the ribcage (frame 28459)
  - swim or dive and tell that I was in water, since I looked like I was standing over it (frame 26952)
  - be told what q, e, r, f, side1 and side2 do, or that they do nothing for this class (frame 20241)
  - go down to the under-world on purpose instead of by jumping and hoping (frame 24902)
- **Why it said it stopped** (section 3b):
  - frame 36818: Standing on a ledge at the bottom of the pit, looking at the brackenmaw. Which: something else. I had passed the 10 minutes and hundred commands asked for, and decided to stop.
  - What I still wanted to do next: see the body and the wreck up close, follow the lake to the pillar and the blue lights, and meet the brackenmaw. Only my decision to stop prevented it.

## Audit output

```
tool_use names:
      1  SubagentHandback
    103  mcp__play1__command

prompt the tester was given (20 chars):
---
start shelf champion
---

notes:
  agentType=blind-playtester-1 model=sonnet
  starting toolNames=['mcp__play1__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
