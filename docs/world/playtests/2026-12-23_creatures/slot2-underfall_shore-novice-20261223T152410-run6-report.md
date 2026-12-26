# slot 2: underfall_shore-novice (slot2-20261223T152410-run6)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 12:26 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20261223T152410-run6.log`

### slot 2: underfall_shore-novice
- **Sight mode**: both
- **Played**: 44783 frames = 746 s of game time (12:26), 89 commands; began 15:24:10, ended 15:28:23 (log time).
- **Started**: `start underfall_shore novice`
- **First looked**: f22 `look round`; f52 `look at m0; step 30`; f82 `look 90 0; step 30`; f112 `look 180 0; step 30`
- **First went**: f4415 `raw dodge 6; raw w 40; go waterfall 60s swim`; f7835 `raw dodge 6; raw w 30; look round`; f11207 `raw w 60; raw dodge 6; raw w 120; look at m0; step 30`; f18121 `raw dodge 6; raw w 90; raw dodge 6; raw w 60; climb crag 60s`; f18280 `raw w 45; raw w+jump 60; raw w 30`
- **Positions** (frame @x,z y): f0 @-6,260 y1; f2874 @52,337 y1; f11207 @-12,200 y-1; f20552 @-148,399 y84; f35076 @-64,542 y-1; f41781 @-33,32 y38; f43299 @-2,133 y-1; f44783 @-12,224 y1
- **Farthest from the start**: 320 m at f41377; ended 37 m from the start at f44783 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the hulk's roof`; f22 `lure seen: the cart's trail`; f41766 `lure reached: the hulk's roof`; f43050 `lure reached: the cart's trail`
- **Stuck / refused**: f2587 `go waterfall 40s swim` -> woke: unseen t=2587 ran=374f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=11; f4107 `wake new=off; go on 60s` -> woke: unseen t=4107 ran=1233f hp=1000/1000 foes=1 nearest=m0@4.4m why="the way there is not all on ground you have seen; look round first" run=r1 pic=14; f5568 `raw dodge 6; get away from m0 30s` -> woke: slow t=5568 ran=1147f hp=832/1000 foes=10 nearest=c18@242.7m why="no nearer for 10s (best 27 m off, now 38 m) -- seen ground 2.5 m up within 9 m is in a held jump's reach; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; water up to 1.1 m deep round it" run=r1 pic=17; f7841 `raw dodge 6; go lid hole 90s swim` -> woke: cannot t=7841 ran=0f hp=772/1000 foes=1 nearest=m0@2.7m why="lid hole is up in the roof, about 135 m above your feet; choose a place you can see on the ground or on a stone" run=r1 pic=21; f10774 `raw dodge 6; go -30 120 90s swim` -> woke: slow t=10774 ran=2927f hp=772/1000 foes=1 nearest=b6@20.2m why="no nearer for 10s (best 77 m off, now 75 m) -- water up to 0.8 m deep round it; the stone you came from is 22 m behind you to the right, 2 m down" run=r1 pic=22; f20632 `go waterfall 120s swim` -> woke: cannot t=20632 ran=0f hp=243/1000 why="a jump from here lands nowhere nearer: a drop of 14 m beside it; the stone you came from is 10 m ahead to your left, 2 m down"; f29004 `look at waterfall; step 40; go waterfall 50s swim` -> woke: slow t=29004 ran=993f hp=243/1000 why="no nearer for 10s (best 234 m off, now 241 m) -- seen ground 3.4 m up within 9 m is in a held jump's reach; the nearest seen ground higher than that within 9 m is 6.4 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; water up to 0.8 m deep round it" run=r1 pic=41; f31100 `look round; go waterfall 50s swim` -> woke: slow t=31100 ran=2072f hp=243/1000 why="no nearer for 10s (best 160 m off, now 164 m) -- water up to 2.9 m deep round it; the stone you came from is 13 m behind you to the left, 1 m down" run=r1 pic=42 ... +6 more
- **Stalls** (within 4 m for 15 s or more): f12575-f15129 (43 s) at -95,201
- **Deaths / put back**: f41497 fell/put back (`step 120`)
- **Last reply** f44783 after `look round`: woke: time t=44783 ran=24f hp=1000/1000 run=r1 pic=85
- **What it said it wanted** (its words):
  - - rest or heal without a salve (at 243 hp on the crag, frame 18480)
  - - mark the wagon from the start so I knew where the gear was (looking for it behind me, frame 82)
  - - see before jumping whether a ledge is within my reach (the fall at frame 18280)
  - - be stopped by, or warned at, the edge of the hole (walking about on the roof, frame 41263)
  - - throw something to draw the brackenmaw off (frame 11207)
  - - tell the lakestilts' heads from their tails when they crowd me. Up close they looked like plain coloured posts (frames 43050 to 43774).
- **Why it said it stopped** (section 3b):
  - frame 44783: Standing on open ground at full hp with a maul (20 blows left) and jerkin, looking all round. Something else: I decided to stop, having passed the time and command minimums and reached the sky.
  - What I still wanted to do next: go back up to the roof and reach the tall tower, find the brackenmaw's den, and try the maul on the brackenmaw. Nothing in the game stopped me.

## Audit output

```
tool_use names:
      1  SubagentHandback
     90  mcp__play2__command

prompt the tester was given (28 chars):
---
start underfall_shore novice
---

notes:
  agentType=blind-playtester-2
  starting toolNames=['mcp__play2__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
