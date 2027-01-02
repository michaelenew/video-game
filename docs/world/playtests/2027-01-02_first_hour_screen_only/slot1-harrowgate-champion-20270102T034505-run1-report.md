# slot 1: harrowgate-champion (slot1-20270102T034505-run1)

- **Audit**: PASS
- **Resumes**: 4
- **Minimum**: NOT MET (played 5:12 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20270102T034505-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a077fcf5688b69c91.jsonl`

### slot 1: harrowgate-champion
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 18772 frames = 313 s of game time (5:12), 145 commands; began 03:45:05, ended 03:48:17 (log time).
- **Started**: `start harrowgate champion`
- **First looked**: f436 `look at c0`; f481 `look at c0`; f525 `look at c1`; f637 `look at c2`
- **First went**: f525 `raw w+lmb 40`; f569 `raw w+lmb 40`; f679 `raw w+lmb 40`; f772 `raw w+lmb 90`; f816 `raw w+jump+lmb 40`
- **Positions** (frame @x,z y): f0 @-62,24 y0; f940 @16,-3 y0; f1607 @10,0 y0; f2195 @7,-2 y0; f2677 @-12,-0 y-0; f4134 @-118,58 y-3; f13417 @34,107 y11; f18772 @112,24 y8
- **Farthest from the start**: 226 m at f7145; ended 174 m from the start at f18772.
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 10 long walks (213 s), 40 lines; no stretch with nothing in it
- **Stuck / refused**: f0 `go Training teacher` -> error no_target: `Training teacher` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f2502 `go c1` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f2677 `go c2` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f2914 `go c4` -> error screen_only: in this mode a fight is fought with your own presses (raw, step); f4941 `climb 60s` -> error usage: where to? -- climb <target> [30s]: take the stones and steps up toward it; f11227 `go c3 90s` -> woke: slow t=11227 your bar full why="no nearer for 10s (best 99 m off, now 102 m) -- seen ground 3.8 m up within 9 m is in a held jump's reach; the nearest seen slope above a jump within 9 m is 4.2 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; the stone you came from is 13 m ahead to your right, 2 m down" run=r1 pic=79; f12038 `go c3 swim 90s` -> woke: slow t=12038 your bar full why="no nearer for 10s (best 98 m off, now 100 m) -- seen ground 3.9 m up within 9 m is in a held jump's reach; the nearest seen slope above a jump within 9 m is 4.0 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; the stone you came from is 3 m behind you to the left, 2 m down" run=r1 pic=82; f13050 `go c3 swim 90s` -> woke: slow t=13050 your bar full why="no nearer for 10s (best 103 m off, now 109 m) -- seen ground 3.8 m up within 9 m is in a held jump's reach; the nearest seen slope above a jump within 9 m is 4.0 m up; a held jump clears 4.0 m, and the hands catch an edge up to 6.2 m; the stone you came from is 1 m behind you to the right, 1 m down" run=r1 pic=85 ... +3 more
- **Stalls** (within 4 m for 15 s or more): none
- **Deaths / put back**: none
- **Last reply** f18772 after `look round`: woke: time t=18772 your bar full run=r1 pic=110
- **Hops**: 5 (made 1, landed 3, missed 1, by the hands 0, in the water 0)
  - missed: from @34,107 y11 to @34,107 y11
- **What it said it wanted** (its words):
  - - Turn to face a target at once (frames 481, 1130, 2401).
  - - Have `go` route over a ledge slightly higher than a jump.
  - - See a map or have the game point me to where the next real job is.
- **Why it said it stopped** (section 3b):
  - frame 18772: at 112,24, y8.0, at the foot of a steep grey-green wall. I stopped because I decided to stop, not because the game ended.
  - What I still wanted to do: try `climb` with a target name, follow the beach, and find what growled at frame 2741.

## Audit output

```
tool_use names:
      5  SubagentHandback
    145  mcp__play1__command

prompt the tester was given (25 chars):
---
start harrowgate champion
---

notes:
  agentType=blind-playtester-1 model=claude-sonnet-5-5
  starting toolNames=['mcp__play1__command', 'SubagentHandback']
  the harness copied in its empty note about the lead's session (harmless)
  attachments recorded: credential_org x1, date x1, environment x1, mcp_instructions_delta x1, model x1, prompt_snapshot x2, queued_command x1, remote_session_change x1, session_context x1
WARN: the tester called SubagentHandback (harness hand-back, harmless)
WARN: SubagentHandback was offered (harness hand-back, harmless)

NOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text injected there cannot be seen; the verdict covers tools used, tools offered, recorded context attachments and the prompt.

AUDIT PASSED (with warnings)
```
