# slot 2: harrowgate_hunt-shadowreaver (slot2-20270102T063041-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:04 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20270102T063041-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a6b7e5345a75d24a8.jsonl`

### slot 2: harrowgate_hunt-shadowreaver
- **Sight mode**: both
- **Tester model**: claude-sonnet-5-5
- **Played**: 36242 frames = 604 s of game time (10:04), 194 commands; began 06:30:41, ended 07:15:35 (log time).
- **Started**: `start harrowgate shadowreaver`
- **First looked**: f0 `obs`; f787 `look at c0`; f820 `look at c3`; f890 `look round`
- **First went**: f820 `raw w+lmb 30`; f864 `raw w+lmb 40`; f890 `do goto 40 -60 40s`; f1929 `do goto 0 0 40s`; f2680 `do goto 40 -30 40s`
- **Positions** (frame @x,z y): f0 @-89,40 y-0; f11657 @62,89 y-2; f21992 @-208,60 y1; f22405 @-200,61 y0; f23740 @-91,40 y-0; f25628 @-214,38 y-0; f28687 @-25,-0 y0; f36242 @33,94 y2
- **Farthest from the start**: 210 m at f3527; ended 134 m from the start at f36242.
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 21 long walks (491 s), 85 lines; no stretch with nothing in it
- **Stuck / refused**: f0 `start harrowgate shadowreaver` -> error pinned: this slot plays only `start harrowgate_hunt shadowreaver`.; f0 `go Training teacher 20s` -> error no_target: `Training teacher` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f864 `go on` -> error nothing_in_hand: there is nothing to go on with -- say it: `go <target>`, `climb <target>`, `do <intent>`; f890 `go hunter 20s` -> error no_target: `hunter` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f890 `do goto 40 -60 40s` -> error not_walkable: 40,-60 cannot be reached on foot: walking stops 12 m short of that place: a face 18 m high lies across the way. That is the limit of walking over this ground, which climbs no higher than a jump; by hand, a held jump clears 5.1 m, and the hands catch an edge up to 7.4 m -- `obs` and `look round` say what is round you; other places can still be gone to; f3557 `go stream 40s` -> error no_target: `stream` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f7634 `do goto 150 -20 60s` -> woke: stuck t=7634 your bar full why="stuck: no nearer the goal for 25s (best 49 m off, now 54 m)" run=r1 pic=21; f10705 `do goto 120 40 60s` -> woke: stuck t=10705 your bar full why="stuck: no nearer the goal for 25s (best 60 m off, now 67 m)" run=r1 pic=23 ... +9 more
- **Stalls** (within 4 m for 15 s or more): f34142-f36242 (35 s) at 33,94
- **Deaths / put back**: none
- **Last reply** f36242 after `step 600`: woke: time t=36242 your bar full run=r1 pic=159
- **What it said it wanted** (its words):
  - - Point to "over the rise" on a map. I was trying to find the herd at frame 1929.
  - - Go to a named place like "the herd" or "the hunter". I was trying `go hunter` and it was rejected.
  - - See whether a shuriken hit or missed. At frame 21852 I only saw a grey blob hanging in the air.
  - - Know what the "send shadow" button did. At frame 23740 all I got was "send shadow still out".
  - - Have a way to face a creature automatically. I re-sent `look at b65` before nearly every swing.
- **Why it said it stopped** (section 3b):
  - frame 36242: I was pressed against a tree on a slope at 33,94, trying to climb, and I stopped after the 10-minute minimum was passed. It was "something else": I had met the minimum time and the hunt's task was complete.
  - What I still wanted to do next: follow the stream and falling water to see where it goes, and explore the grey structures on the far left. I also wanted to understand the shadow ("send shadow") ability and see a shuriken hit land. Nothing in the game stopped me. I decided to stop.

## Audit output

```
tool_use names:
      1  SubagentHandback
    194  mcp__play2__command

prompt the tester was given (34 chars):
---
start harrowgate_hunt shadowreaver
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
