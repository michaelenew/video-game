# slot 2: underfall_plain-novice (slot2-20261223T141049-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:10 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20261223T141049-run1.log`

### slot 2: underfall_plain-novice
- **Sight mode**: both
- **Played**: 36641 frames = 611 s of game time (10:10), 115 commands; began 14:10:49, ended 14:17:59 (log time).
- **Started**: `start underfall_plain novice`
- **First looked**: f22 `look round`; f22 `look 270 0`; f4575 `look at -34 34; step 30; obs`; f4600 `look round`
- **First went**: f302 `raw w 4s`; f662 `raw w 6s`; f819 `do goto -24 77`; f894 `do goto -24 77`; f1040 `wake new=off; do goto -24 77`
- **Positions** (frame @x,z y): f0 @-46,181 y-1; f1958 @-58,71 y1; f4871 @-40,75 y1; f7880 @98,30 y36; f22457 @-324,545 y190; f27467 @-326,531 y190; f32199 @-28,565 y191; f36641 @21,559 y-1
- **Farthest from the start**: 477 m at f21083; ended 384 m from the start at f36641.
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the hulk's roof`; f22 `lure seen: the cart's trail`; f4545 `lure reached: the cart's trail`; f6174 `lure reached: the hulk's roof`
- **Stuck / refused**: f2768 `do goto -34 36` -> woke: stuck t=2768 ran=0f hp=934/1000 foes=12 nearest=b2@2.6m why="stuck: no way on from here: 0 landings tried from 1 places, no open landing left"; f4871 `get away from m0 8s` -> woke: cannot t=4871 ran=0f hp=934/1000 foes=3 nearest=m0@0.4m why="nowhere further from m0 on ground you have seen: seen ground 3.9 m up within 9 m is in a held jump's reach; seen ground 5.9 m up within 9 m is over a jump and no higher than the hands catch (a walk does not use the catch); the nearest seen ground higher than that within 9 m is 7.9 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m"; f6515 `climb lid hole 30s` -> woke: cannot t=6515 ran=0f hp=934/1000 foes=10 nearest=c29@675.0m why="lid hole is up in the roof, about 100 m above your feet; choose a place you can see on the ground or on a stone"; f21043 `go -250 680 90s` -> woke: unseen t=21043 ran=1544f hp=934/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=54; f27467 `look 58 5; step 30; go -345 515 30s` -> woke: slow t=27467 ran=1670f hp=934/1000 why="no nearer for 10s (best 11 m off, now 25 m) -- you have seen no ground within 9 m, higher or lower, that a jump lands on" run=r1 pic=70; f31018 `do goto 0 560 60s` -> error not_walkable: 0,560 cannot be reached on foot: walking stops 25 m short of that place: deep water (3.0 m, over a head: it is swum, not walked, and goto does not swim) lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m -- `obs` and `look round` say what is round you; other places can still be gone to; f32564 `do goto 13 541 60s` -> error not_walkable: 13,541 cannot be reached on foot: walking stops 12 m short of that place: deep water (1.6 m, over a head: it is swum, not walked, and goto does not swim) lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 5.1 m, and the hands catch an edge up to 7.4 m -- `obs` and `look round` say what is round you; other places can still be gone to; f35956 `wake new=off; go c29 swim 40s; obs` -> woke: slow t=35956 ran=1462f hp=700/750 foes=10 nearest=c29@209.4m why="no nearer for 10s (best 203 m off, now 207 m) -- seen ground 3.8 m up within 9 m is in a held jump's reach; the nearest seen ground higher than that within 9 m is 9.3 m up; a held jump clears 5.1 m, and the hands catch an edge up to 7.4 m; water up to 2.5 m deep round it; the stone you came from is 4 m behind you to the left, 2 m down" run=r1 pic=98
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f36641 after `look at lid hole; step 60; obs; score`: woke: time t=36641 ran=60f hp=700/750 run=r1 pic=100
- **What it said it wanted** (its words):
  - see what was biting me when my back or face was against the cliff (frame 1727)
  - be told where a climb starts, when I can see slabs spiralling up a mountain but no first step (frames 24005-25767)
  - have `climb` say it did not climb, instead of "on top" at ground level (frame 30047)
  - read what each class does in play before choosing, or take it back (frame 32199)
  - know why I lost 234 hp on changing class (frame 32200)
- **Why it said it stopped** (section 3b):
  - frame 36641: treading water near the foot of the course, looking up at the roof hole. It was something else: I had passed the ten minutes and 36000 frames and decided to stop.
  - What I still wanted to do next: use the Shadow Reaver on a real creature, get near the lakestilts, get onto the mountain with the frame on top, and see the other classes. Only my decision stopped me; the mountain also had the 11 m face.

## Audit output

```
tool_use names:
      1  SubagentHandback
    115  mcp__play2__command

prompt the tester was given (28 chars):
---
start underfall_plain novice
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
