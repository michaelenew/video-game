# slot 3: shelf-blood (slot3-20261224T025313-run2)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:03 of at least 10:00)
- Log: `/tmp/blind-logs/slot3-20261224T025313-run2.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/344d0d50-54f1-5897-a988-b4da1c1f70b0/subagents/agent-a960197b7a98335e3.jsonl`

### slot 3: shelf-blood
- **Sight mode**: both
- **Tester model**: claude-sonnet-5-6
- **Played**: 36201 frames = 603 s of game time (10:03), 151 commands; began 02:53:13, ended 02:57:41 (log time).
- **Started**: `start shelf blood`
- **First looked**: f22 `look round`; f52 `look 0 ; step 30`; f82 `look 180 25 ; step 30`; f82 `look 180 0 ; do goto 0 574 20s`
- **First went**: f82 `look 180 0 ; do goto 0 574 20s`; f82 `do goto -12 574 15s`; f560 `do approach b15 10s`; f1110 `do approach b15 5s`; f10003 `raw w+jump 40 ; step 30 ; obs`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f1869 @-72,579 y190; f6096 @-300,504 y190; f10787 @-331,564 y190; f15623 @-24,574 y190; f20979 @-32,499 y-1; f27807 @-10,146 y-1; f36201 @-24,27 y43
- **Farthest from the start**: 550 m at f36057; ended 547 m from the start at f36201.
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the seep`; f22 `lure seen: the tall grazer`; f22 `lure seen: the great bones`; f22 `lure seen: the near grazer`; f405 `lure seen: the thicket`; f405 `lure seen: the thing in the reeds`; f405 `lure seen: the bone guard`; f560 `lure reached: the near grazer`; f560 `lure seen: the run`; f3186 `lure seen: the ring`; f3186 `lure seen: the nest's swarm`; f5241 `lure reached: the bone guard`; f5241 `lure reached: the run`; f24663 `lure seen: the cart's trail`; f24663 `lure seen: the hulk's roof`
- **Stuck / refused**: f82 `look 180 0 ; do goto 0 574 20s` -> error not_walkable: 0,574 cannot be reached on foot: walking stops 10 m short of that place: deep water (3.0 m, over a head: it is swum, not walked, and goto does not swim) lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 4.0 m, and the hands catch an edge up to 6.3 m -- `obs` and `look round` say what is round you; other places can still be gone to; f82 `do goto -12 574 15s` -> error not_walkable: -12,574 cannot be reached on foot: walking stops 9 m short of that place: deep water (3.0 m, over a head: it is swum, not walked, and goto does not swim) lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 4.0 m, and the hands catch an edge up to 6.3 m -- `obs` and `look round` say what is round you; other places can still be gone to; f13666 `go -131 606 swim 40s` -> woke: slow t=13666 ran=1137f hp=797/1000 why="no nearer for 10s (best 21 m off, now 21 m) -- seen ground 5.3 m up within 9 m is over a jump and no higher than the hands catch (a walk does not use the catch); the nearest seen ground higher than that within 9 m is 15.7 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.3 m; water up to 3.1 m deep round it" run=r1 pic=64; f19641 `go crag swim 90s` -> woke: slow t=19641 ran=1801f hp=729/1000 why="no nearer for 10s (best 167 m off, now 180 m) -- seen ground 2.5 m up within 9 m is in a held jump's reach; seen ground 4.6 m up within 9 m is over a jump and no higher than the hands catch (a walk does not use the catch); the nearest seen ground higher than that within 9 m is 8.8 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.3 m; a drop of 76 m beside it; water up to 3.0 m deep round it; the stone you came from is 6 m behind you, 2 m down" run=r1 pic=95; f20529 `go crag swim 90s` -> woke: slow t=20529 ran=804f hp=729/1000 foes=11 nearest=c0@404.0m why="no nearer for 10s (best 166 m off, now 171 m) -- seen ground 3.6 m up within 9 m is in a held jump's reach; the nearest seen ground higher than that within 9 m is 8.4 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.3 m; a drop of 100 m beside it; water up to 3.0 m deep round it; the stone you came from is 7 m behind you, 2 m down" run=r1 pic=98; f25574 `fight b4 20s` -> woke: stuck t=25574 ran=550f hp=639/1000 foes=1 nearest=b22@19.8m why="stuck: none of these blows reaches b4, 1.4 m off: move or look yourself" run=r1 pic=111; f25684 `fight b4 20s` -> woke: stuck t=25684 ran=110f hp=639/1000 foes=1 nearest=b22@22.0m why="stuck: target gone: lost sight of it" run=r1 pic=112; f30014 `get away from m0 20s` -> woke: slow t=30014 ran=1044f hp=509/1000 foes=4 nearest=b28@9.8m why="no nearer for 10s (best 16 m off, now 31 m) -- seen ground 3.5 m up within 9 m is in a held jump's reach; a held jump clears 4.0 m, and the hands catch an edge up to 6.3 m" run=r1 pic=132 ... +2 more
- **Stalls** (within 4 m for 15 s or more): f560-f2441 (31 s) at -70,582; f3186-f4166 (16 s) at -151,588; f16862-f17840 (16 s) at -4,577; f26807-f27807 (17 s) at -10,146; f33742-f35727 (33 s) at -132,385
- **Deaths / put back**: f36057 fell/put back (`look 315 -30 ; step 30 ; raw w+jump 60 ; step 4s ; obs`)
- **Last reply** f36201 after `look 315 -5 ; step 30 ; obs`: woke: time t=36201 ran=30f hp=1000/1000 run=r1 pic=142
- **What it said it wanted** (its words):
  - know what Coagulate had done, when I pressed it and saw nothing change (frame 1102).
  - see that a blow cost my own health before pressing it; "hit from nowhere you can place" read like an unseen enemy (frame 908).
  - grab the tower's ledges, when I was swimming round its base looking up (frame 13796).
  - tell water from green ground at a glance; both walking and swimming areas looked like flat floor to me early on (frames 112, 14310).
  - inspect or examine something, when I found the body (frame 36171).
  - know what the orange dots were before walking to them (frames 12529, 24757).
- **Why it said it stopped** (section 3b):
  - frame 36201: Standing on a grey stone ledge at y 42.8, looking at the small body on the green ledge. I stopped because I decided to: I had passed 36000 frames, 10 minutes of session time and a hundred commands. It was neither death nor a game ending.
  - What I still wanted to do next: get to the body properly and find out what it was, go to the big waterfall, reach the floating stones on the mountain, and find out what the "lid hole" is. Only my decision to stop prevented it, apart from the floating stones, which I could not find a way up to.

## Audit output

```
tool_use names:
      1  SubagentHandback
    152  mcp__play3__command

prompt the tester was given (17 chars):
---
start shelf blood
---

notes:
  agentType=blind-playtester-3 model=claude-sonnet-5-6
  starting toolNames=['mcp__play3__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
