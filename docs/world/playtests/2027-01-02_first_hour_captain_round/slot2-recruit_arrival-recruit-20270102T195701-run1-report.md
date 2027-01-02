# slot 2: recruit_arrival-recruit (slot2-20270102T195701-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:12 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20270102T195701-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-aa9c63cf2550d42f9.jsonl`

### slot 2: recruit_arrival-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 36728 frames = 612 s of game time (10:12), 132 commands; began 19:57:01, ended 20:07:15 (log time).
- **Started**: `start underfall recruit`
- **First looked**: f0 `obs`; f1874 `look at c4`; f1969 `look at c5`; f2381 `obs`
- **First went**: f300 `raw w 300 wake`; f1520 `do approach c0`; f1730 `do approach c2`; f1848 `do approach c4`; f1974 `do approach c5`
- **Positions** (frame @x,z y): f0 @86,-17 y0; f1974 @9,-6 y0; f3973 @-6,8 y0; f6114 @-135,37 y4; f11564 @84,79 y3; f17673 @10,-4 y0; f22134 @-32,-38 y5; f36728 @-317,42 y7
- **Farthest from the start**: 420 m at f34328; ended 407 m from the start at f36728.
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 23 long walks (405 s), 85 lines; longest stretch with nothing: 20 s at @-316,49 (walk ending f36728)
- **Stuck / refused**: f0 `start underfall recruit` -> error pinned: this slot plays only `start recruit_arrival recruit`.; f0 `go captain 30s` -> error no_target: `captain` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f2361 `do approach c1` -> woke: stuck t=2361 your bar full why="stuck: not getting anywhere: no way on from here" run=r1 pic=19; f4937 `do approach c1` -> woke: stuck t=4937 your bar full why="stuck: not getting anywhere: no way on from here" run=r1 pic=40; f6114 `look at near; obs` -> error no_target: no `near` to look at -- a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>; f6965 `take` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f7085 `use` -> error no_salve: you carry no salve -- `gear` shows what you carry; f7627 `go -27.5 -6 20s; take next` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take` ... +8 more
- **Stalls** (within 4 m for 15 s or more): f28405-f29605 (20 s) at 33,94; f29935-f30835 (15 s) at 15,96
- **Deaths / put back**: none
- **Last reply** f36728 after `raw w 2400 wake`: woke: time t=36728 your bar full run=r1 pic=137
- **Hops**: 2 (made 1, landed 1, missed 0, by the hands 0, in the water 0)
- **What it said it wanted** (its words):
  - - `go captain` or `go <name>`, when I first wanted to reach the teacher. Only landmarks and ids worked.
  - - Learn a veteran's move or take an item from one. I walked up to each and nothing happened.
  - - Know how the target course ends and what comes after "Course complete". Every `take` repeated it.
  - - Have jump+attack work in a single `raw jump+lmb`.
  - - Tell which target is the one I can't see, since the last one was hidden behind a block (frame 2361).
- **Why it said it stopped** (section 3b):
  - frame 36728: Standing on a cliff wall at @-317,42, y7. Reason: something else. I had passed 10 minutes of game time and about 110 commands, and the far west held only cliffs and turf.
  - What I still wanted: find anything beyond the camp (a creature, a wreck, a real fight), use a veteran's class move, and find a second lesson. Nothing stopped me except that I decided to stop. I found no way to do any of them.

## Audit output

```
tool_use names:
      1  SubagentHandback
    132  mcp__play2__command

prompt the tester was given (29 chars):
---
start recruit_arrival recruit
---

notes:
  agentType=blind-playtester-2 model=claude-sonnet-5-5
  starting toolNames=['mcp__play2__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
