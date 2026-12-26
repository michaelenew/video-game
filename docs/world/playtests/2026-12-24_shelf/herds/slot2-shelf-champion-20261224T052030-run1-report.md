# slot 2: shelf-champion (slot2-20261224T052030-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:52 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20261224T052030-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/344d0d50-54f1-5897-a988-b4da1c1f70b0/subagents/agent-ad2fde25e221588f3.jsonl`

### slot 2: shelf-champion
- **Sight mode**: both
- **Tester model**: claude-sonnet-5-6
- **Played**: 39143 frames = 652 s of game time (10:52), 136 commands; began 05:20:30, ended 05:49:46 (log time).
- **Started**: `start shelf champion`
- **First looked**: f22 `look round`; f22 `look 0 -10; eye 640x360`; f82 `look 0 -45; eye 640x360`; f142 `look at course; step 30`
- **First went**: f1013 `do approach b15 20s`; f15584 `look 225 10; step 30; raw w 20; raw w+jump 30; raw w+jump 30; raw w 30`; f16870 `do approach b25 40s`; f37147 `raw dodge+w 20; raw jump 20; raw e 15; raw f 15; raw r 15; raw side1 15; obs`; f37919 `do approach c16 40s`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f1349 @-76,580 y190; f3912 @-123,613 y234; f8942 @-329,578 y190; f14189 @-362,574 y201; f16870 @-258,512 y190; f27499 @-26,574 y190; f39143 @-268,541 y-1
- **Farthest from the start**: 481 m at f22362; ended 246 m from the start at f39143 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the seep`; f22 `lure seen: the tall grazer`; f22 `lure seen: the herd`; f22 `lure seen: the great bones`; f22 `lure seen: the near grazer`; f240 `lure seen: the thicket`; f240 `lure seen: the thing in the reeds`; f540 `lure seen: the nest's swarm`; f1013 `lure seen: the bone guard`; f1013 `lure seen: the run`; f1013 `lure reached: the near grazer`; f2881 `lure seen: the ring`; f7451 `lure seen: the west herd`; f16870 `lure reached: the run`; f18336 `lure seen: the quarrel`; f18336 `lure seen: the carpet`; f19690 `lure seen: the bones by the hole`; f19690 `lure seen: the thing by the hole`
- **Stuck / refused**: f1597 `score; look round` -> error no_score: this start cannot be scored: a replay does not repeat how it was set up -- nothing is wrong with your game; `run list` and `obs` still tell it; f4102 `look at mountain; step 30; go mountain 120s` -> woke: cannot t=4102 ran=0f hp=1000/1000 why="mountain -- walking stops 208 m short of that place: a drop of 21 m lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m" run=r1 pic=39; f4102 `go -110 604 60s` -> woke: cannot t=4102 ran=0f hp=1000/1000 why="-110,604 -- walking stops 9 m short of that place: a drop of 42 m lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m"; f10788 `climb -372 525 90s` -> woke: slow t=10788 ran=601f hp=1000/1000 why="no nearer for 10s (best 51 m off, now 118 m) -- you have seen no ground within 9 m, higher or lower, that a jump lands on; the stone you came from is 31 m behind you to the right, 3 m down" run=r1 pic=58; f15444 `go -366 514 40s` -> woke: cannot t=15444 ran=0f hp=1000/1000 why="-366,514 -- walking stops 2 m short of that place: a face 10 m high lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m"; f15704 `go -450 500 90s` -> woke: unseen t=15704 ran=0f hp=638/1000 why="the way there is not all on ground you have seen; look round first"; f16355 `look at lid; step 40; go lid 200s` -> error no_target: no `lid` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f16355 `look at lid; step 40; go lid 200s` -> error no_target: `lid` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z> ... +10 more
- **Stalls** (within 4 m for 15 s or more): f30297-f32297 (33 s) at -31,569
- **Deaths / put back**: none
- **Last reply** f39143 after `look at m0; step 60; look round`: woke: time t=39143 ran=24f hp=243/1000 foes=10 nearest=c10@7.7m run=r1 pic=117
- **What it said it wanted** (its words):
  - see where a climbable route goes before committing (mountain stair, frames 10043-15444)
  - look at a landmark and be told why the stair breaks there (frame 15364)
  - know how far a drop is and whether water will break it before stepping off (frames 15584, 30297)
  - heal somehow after a fall (frames 30297-39143)
  - keep looking at a creature I had seen earlier by name ("no m0 to look at", frame 39059-39143)
  - walk to the "lid hole" when the game had named it as a landmark (frame 22362)
- **Why it said it stopped** (section 3b):
  - frame 39143: Standing in the shallows among the trees beside the lakestilt herd, hp 243. It was something else: I had passed the 10-minute minimum and decided to stop.
  - What I still wanted to do next: find the brackenmaw, climb the stair on the cavern wall, and find the route to the mountain summit gate. Only my decision to stop prevented the first two. The summit was also blocked by the 9.4 m gap I could not solve.

## Audit output

```
tool_use names:
      1  SubagentHandback
    136  mcp__play2__command

prompt the tester was given (20 chars):
---
start shelf champion
---

notes:
  agentType=blind-playtester-2 model=claude-sonnet-5-6
  starting toolNames=['mcp__play2__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
