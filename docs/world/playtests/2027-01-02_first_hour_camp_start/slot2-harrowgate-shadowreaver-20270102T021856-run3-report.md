# slot 2: harrowgate-shadowreaver (slot2-20270102T021856-run3)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:01 of at least 10:00)
- Log: `/tmp/blind-logs/slot2-20270102T021856-run3.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a2e4d59f32765b236.jsonl`

### slot 2: harrowgate-shadowreaver
- **Sight mode**: both
- **Tester model**: claude-sonnet-5-5
- **Played**: 36100 frames = 602 s of game time (10:01), 96 commands; began 02:18:56, ended 02:20:51 (log time).
- **Started**: `start harrowgate shadowreaver`
- **First looked**: f454 `look round`; f454 `obs`; f782 `look round`; f3644 `look round`
- **First went**: f430 `do goto -27.5 -8.5 30s`; f484 `raw w+lmb 30`; f3904 `raw w 240`; f4104 `raw w+jump 200`; f5015 `raw w 600`
- **Positions** (frame @x,z y): f0 @-62,24 y0; f3644 @78,18 y4; f5015 @81,90 y3; f9595 @-223,38 y-0; f10660 @-225,40 y-0; f15421 @10,5 y0; f22876 @60,101 y4; f36100 @-236,35 y1
- **Farthest from the start**: 251 m at f28268; ended 174 m from the start at f36100.
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 19 long walks (435 s), 75 lines; longest stretch with nothing: 25 s at @-287,-12 (walk ending f28268)
- **Stuck / refused**: f454 `take` -> error nothing_near: nothing lies within reach -- `obs` lists `part` and `loot` lines; f3644 `go 150 60 60s` -> woke: unseen t=3644 ran=0f hp=750/750 why="150,60 has not been on your screen (ahead to your left, 83 m); look at it first, or go to what you can see"; f3644 `go 150 60 60s` -> woke: unseen t=3644 ran=0f hp=750/750 why="150,60 has not been on your screen (ahead to your left, 83 m); look at it first, or go to what you can see"; f3664 `go 150 60 60s` -> woke: unseen t=3664 ran=0f hp=750/750 why="150,60 has not been on your screen (ahead, 83 m); look at it first, or go to what you can see"; f4415 `look 120; step 30; go 140 70 60s` -> woke: unseen t=4415 ran=0f hp=750/750 why="140,70 has not been on your screen (to your left, 35 m); look at it first, or go to what you can see" run=r1 pic=19; f4415 `go 120 120 60s` -> woke: unseen t=4415 ran=0f hp=750/750 why="120,120 has not been on your screen (ahead to your left, 68 m); look at it first, or go to what you can see"; f7349 `use` -> error nothing_near: nothing to use within reach -- `obs` to look around; f15421 `do attack c3 10s` -> woke: stuck t=15421 ran=422f hp=750/750 why="stuck: target gone: lost sight of it" run=r1 pic=66 ... +1 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f36100 after `step 200`: woke: time t=36100 ran=200f hp=750/750 run=r1 pic=101
- **Hops**: 1 (made 0, landed 1, missed 0, by the hands 0, in the water 0)
- **What it said it wanted** (its words):
  - - Have `take` or `use` at the teacher show its lesson list, so I did not have to guess where to stand (frames 430-454).
  - - See an overall map or a list of named places when `go` refused unseen ground (frames 3644-4415).
  - - See where the practice targets are when `do attack cN` loses them (frame 15421).
  - - Get a plain "you are blocked by a wall" message when walking makes no progress (frames 12971, 17436).
  - - Know whether the thrown blades hit anything (frames 15572-15698).
- **Why it said it stopped** (section 3b):
  - frame 36100: standing at -236,35 on the green rise near the kill site, after the untried-moves pass. This was "something else": I had reached the 10-minute target (10:01) and ran out of new things to try.
  - What I still wanted: find the three small creatures again, and find where "what you find" could be picked up. I did not know where to look.
  - What stopped me: I decided to stop at the time goal. Nothing in the game stopped me.

## Audit output

```
tool_use names:
      1  SubagentHandback
     97  mcp__play2__command

prompt the tester was given (29 chars):
---
start harrowgate shadowreaver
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
