# slot 2: shelf-reaver (slot2-20261224T001104-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 16:05 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20261224T001104-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/344d0d50-54f1-5897-a988-b4da1c1f70b0/subagents/agent-afab416366ef99811.jsonl`

### slot 2: shelf-reaver
- **Sight mode**: both
- **Tester model**: claude-sonnet-5-6
- **Played**: 57934 frames = 966 s of game time (16:05), 121 commands; began 00:11:04, ended 01:20:25 (log time).
- **Started**: `start shelf reaver`
- **First looked**: f22 `look round`; f22 `look +180`; f82 `look 0 -35; step 30`; f112 `look at course; step 30`
- **First went**: f798 `raw w 120`; f2714 `do approach b17 15s`; f9112 `do approach b30 4s`; f9167 `wake -new; do approach b30 3s; look at b30; step 8; raw mmb 4; step 30`; f9359 `step 30; look at b30; step 20; raw w+e 30; step 40`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f2714 @-178,592 y190; f8262 @-98,172 y190; f11211 @-83,24 y190; f18396 @-88,521 y190; f33083 @-40,542 y79; f43096 @-188,423 y2; f57934 @-42,82 y1
- **Farthest from the start**: 553 m at f11211; ended 493 m from the start at f57934.
- **Lures reached** (marker `^lure (reached|seen): `): f22 `lure seen: the seep`; f22 `lure seen: the tall grazer`; f22 `lure seen: the great bones`; f22 `lure seen: the near grazer`; f798 `lure seen: the thicket`; f798 `lure seen: the thing in the reeds`; f2109 `lure seen: the bone guard`; f2109 `lure seen: the run`; f2109 `lure reached: the near grazer`; f2109 `lure seen: the great walker`; f2109 `lure seen: the ring`; f2109 `lure seen: the nest's swarm`; f2844 `lure reached: the thing in the reeds`; f3213 `lure reached: the thicket`; f5266 `lure seen: the carpet`; f6856 `lure seen: the southern hunter`; f6856 `lure seen: the bones by the hole`; f6856 `lure seen: the thing by the hole`; f9112 `lure reached: the bones by the hole`; f9112 `lure reached: the thing by the hole`; f18151 `lure reached: the tall grazer`; f55603 `lure seen: the hulk's roof`; f56297 `lure seen: the cart's trail`
- **Stuck / refused**: f5266 `wake hit windup new; go lid hole 60s` -> woke: unseen t=5266 ran=1711f hp=750/750 foes=1 nearest=b31@132.3m why="the way there is not all on ground you have seen; look round first" run=r1 pic=27; f5683 `go lid hole 90s` -> woke: unseen t=5683 ran=417f hp=750/750 foes=1 nearest=b28@112.2m why="the way there is not all on ground you have seen; look round first" run=r1 pic=28; f6856 `go lid hole 90s` -> woke: unseen t=6856 ran=1119f hp=750/750 why="the way there is not all on ground you have seen; look round first" run=r1 pic=30; f8198 `go lid hole 90s; go on 90s` -> woke: unseen t=8198 ran=0f hp=750/750 why="the way there is not all on ground you have seen; look round first" run=r1 pic=32; f10513 `do attack b30 30s; go on 30s` -> error nothing_in_hand: there is nothing to go on with -- say it: `go <target>`, `climb <target>`, `do <intent>`; f14143 `wake -new; go -24 574 150s` -> woke: unseen t=14143 ran=653f hp=666/750 foes=1 nearest=b28@349.6m why="the way there is not all on ground you have seen; look round first" run=r1 pic=56; f15002 `look round; go -24 574 150s` -> woke: unseen t=15002 ran=835f hp=666/750 foes=1 nearest=b28@265.1m why="the way there is not all on ground you have seen; look round first" run=r1 pic=57; f17388 `look round; go -24 574 150s` -> woke: unseen t=17388 ran=2362f hp=666/750 why="the way there is not all on ground you have seen; look round first" run=r1 pic=58 ... +11 more
- **Stalls** (within 4 m for 15 s or more): f52922-f55259 (39 s) at -148,374
- **Deaths / put back**: f55579 fell/put back (`look 294 -20; step 40; raw w 20; raw w+jump 20; raw w 60; step 180`)
- **Last reply** f57934 after `look at waterfall; step 60; look +0 30; step 40`: woke: time t=57934 ran=40f hp=517/750 foes=14 nearest=c9@45.3m run=r1 pic=114
- **What it said it wanted** (its words):
  - know a way down from the plain other than finding the one stair (frame 13466, trying to reach the tree).
  - see through or past a creature when I am standing against it (frames 18342, 42489, 43180, trying to see what I was hitting).
  - tell what my shadow is for: I sent it, saw blades, but could not tell what it did that my own blade did not (frames 218-678, 9205-9239).
  - walk a long way without the walk stopping for unseen ground (frames 5266-17412, trying to reach the lid hole and get back).
  - tell whether the brackenmaw had limped off or died (frames 57355-57731).
- **Why it said it stopped** (section 3b):
  - frame 57934: Standing on the valley floor next to where the brackenmaw fell, looking at the waterfall. Why: something else. I had passed the minimum time and command count and decided to stop, with the boss down.
  - What I still wanted to do: follow the blood sign (seen at 57731), find the brackenmaw's den, go near the orange swarm (my approach at 57731 came back "stuck: no way on from here"), climb the "crag", and climb back up the fall. Only the swarm was blocked by the game; the rest was my choice.

## Audit output

```
tool_use names:
      1  SubagentHandback
    121  mcp__play2__command

prompt the tester was given (18 chars):
---
start shelf reaver
---

notes:
  agentType=blind-playtester-2 model=claude-sonnet-5-6
  starting toolNames=['mcp__play2__command', 'SubagentHandback']
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
