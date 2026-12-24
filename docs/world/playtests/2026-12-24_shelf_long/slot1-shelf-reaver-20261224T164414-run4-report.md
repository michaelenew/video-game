# slot 1: shelf-reaver (slot1-20261224T164414-run4)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:37 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20261224T164414-run4.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/ee811d4d-3f16-596f-a516-0529fed709d7/subagents/agent-a85ddba05da3faa08.jsonl`

### slot 1: shelf-reaver
- **Sight mode**: both
- **Tester model**: sonnet
- **Played**: 38257 frames = 638 s of game time (10:37), 116 commands; began 16:44:14, ended 16:49:02 (log time).
- **Started**: `start shelf reaver`
- **First looked**: f22 `look round`; f103 `look 180 0; raw rmb 4; step 30`; f456 `look at b28; watch 3s`; f456 `look at b31; eye 960x540`
- **First went**: f2789 `raw w+dodge 6; step 30; look at b28; raw rmb 4; step 30; do attack b28 20s`; f5546 `raw w 420; obs`; f6446 `raw w 900; obs`; f7246 `raw w 800; obs`; f7976 `raw w 700; look 274 -30; step 30; obs`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f1699 @-91,529 y190; f3124 @-93,483 y190; f8446 @-32,26 y37; f11982 @-60,150 y1; f19630 @-0,552 y-1; f27434 @-137,668 y4; f38257 @-138,668 y5
- **Farthest from the start**: 549 m at f8446; ended 148 m from the start at f38257 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the seep`; f22 `lure seen: the tall grazer`; f22 `lure seen: the herd`; f22 `lure seen: the great bones`; f22 `lure seen: the near grazer`; f68 `lure seen: the thicket`; f276 `lure seen: the thing in the reeds`; f276 `lure seen: the nest's swarm`; f1002 `lure seen: the run`; f1002 `lure seen: the bone guard`; f1002 `lure reached: the tall grazer`; f2088 `lure seen: the quarrel`; f2112 `lure seen: the ring`; f2112 `lure seen: the west herd`; f3626 `lure seen: the carpet`; f3982 `lure reached: the herd`; f6446 `lure seen: the bones by the hole`; f6446 `lure seen: the thing by the hole`; f7976 `lure seen: the hulk's roof`; f9967 `lure seen: the cart's trail`
- **What was passed**: 16 long walks (364 s), 84 lines; longest stretch with nothing: 15 s at @-106,536 (walk ending f24597)
- **Stuck / refused**: f5086 `go lid hole 90s` -> woke: cannot t=5086 ran=0f hp=571/750 foes=1 nearest=b31@178.3m why="lid hole is up in the roof, about 55 m below your feet; choose a place you can see on the ground or on a stone"; f5126 `go -40 180 40s` -> woke: unseen t=5126 ran=0f hp=571/750 foes=1 nearest=b31@178.1m why="-40,180 has not been on your screen (ahead, 215 m); look at it first, or go to what you can see"; f11982 `raw s+dodge 6; step 10; obs; get away from m0 15s` -> woke: slow t=11982 ran=781f hp=341/750 foes=5 nearest=b16@1.8m why="no nearer for 10s (best 26 m off, now 30 m) -- water up to 0.8 m deep round it" run=r1 pic=67; f17956 `go on 20s` -> woke: slow t=17956 ran=1174f hp=341/750 foes=10 nearest=c29@214.0m why="no nearer for 10s (best 46 m off, now 49 m) -- seen ground 1.2 m up within 9 m is in a held jump's reach; a held jump clears 5.1 m, and the hands catch an edge up to 7.4 m; the stone you came from is 13 m behind you to the right, 1 m down" run=r1 pic=75; f18312 `raw w 80; hop run 1m; obs` -> error not_footed: you are not on your feet -- a hop starts from standing; `obs` says how you are; f21104 `go 1 538 30s swim; look at 1.6 548.6; step 30; hop run 2m; hop at -6.5 558.5; look 127 -20; step 20; hop at -9 562` -> error not_footed: you are not on your feet -- a hop starts from standing; `obs` says how you are; f21597 `go -130 590 60s swim` -> woke: cannot t=21597 ran=0f hp=341/750 foes=3 nearest=c12@229.4m why="a jump from here lands nowhere nearer: water up to 3.0 m deep round it; the stone you came from is 25 m behind you to the left, 2 m down"; f29983 `go -138 668 30s swim; go -125 700 30s` -> woke: cannot t=29983 ran=458f hp=341/750 foes=10 nearest=c29@296.7m why="a jump from here lands nowhere nearer: walking stops 4 m short of that place: deep water (1.7 m, over a head: it is swum, not walked) lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 5.1 m, and the hands catch an edge up to 7.4 m; the stone you came from is 8 m behind you to the left, 3 m down" run=r1 pic=115 ... +3 more
- **Stalls** (within 4 m for 15 s or more): f20039-f21104 (18 s) at -4,555
- **Deaths / put back**: none
- **Last reply** f38257 after `score`: (no woke line)
- **Hops**: 3 (made 0, landed 1, missed 0, by the hands 0, in the water 2)
  - water: from @1,550 y2 to @-0,552 y-1
  - water: from @2,548 y2 to @-4,555 y-1
  - missed again from the same place: 2 from @1,550 y2
- **What it said it wanted** (its words):
  - see past a creature's body when it is on top of me (fighting b28, f2667).
  - see my own shadow without it covering the thing I was looking at (watching b28, f1242).
  - see how far a jump will carry before taking it (floating stones, f18121-21104).
  - climb out of water onto a ledge right beside me (by the second stone f21274, by the stairs f37703).
  - know what the shadow does for me: whether it saved me from the fall (f8446) and what "guillotine still out" meant (f181).
- **Why it said it stopped** (section 3b):
  - frame 38257: Standing on a root of the giant trunk, looking up at the opening in the roof. Something else: I had passed the 10 minutes and 100 commands, and I decided to stop. Not dead, and the game had not ended.
  - What I still wanted to do next: climb the root staircase to the lantern walkways, and reach the big blue crystal. My own jumping and aiming stopped me, plus my decision to stop. Of my last untried things, I did the jump-with-dodge, the crouch and the look up at the roof; I did not go back to fight the Brackenmaw.

## Audit output

```
tool_use names:
      1  SubagentHandback
    117  mcp__play1__command

prompt the tester was given (18 chars):
---
start shelf reaver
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
