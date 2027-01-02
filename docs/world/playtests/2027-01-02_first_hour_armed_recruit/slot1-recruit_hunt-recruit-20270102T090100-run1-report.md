# slot 1: recruit_hunt-recruit (slot1-20270102T090100-run1)

- **Audit**: PASS
- **Resumes**: 0
- **Minimum**: MET (played 10:00 of at least 10:00)
- Log: `/tmp/blind-logs/slot1-20270102T090100-run1.log`
- Transcript: `/root/.claude/projects/-home-user-video-game/8df49132-382d-5724-97a8-63d5280f07c9/subagents/agent-a8ddd9903ce99569d.jsonl`

### slot 1: recruit_hunt-recruit
- **Sight mode**: screen
- **Tester model**: claude-sonnet-5-5
- **Played**: 37204 frames = 620 s of game time (10:20), 171 commands; began 09:01:00, ended 09:41:39 (log time).
- **Started**: `start recruit_hunt recruit`
- **First looked**: f1204 `obs`; f1788 `look at b65`; f2305 `look at b65`; f2394 `look at b65`
- **First went**: f1384 `raw w 180 wake`; f1624 `raw w 240 wake`; f1744 `raw w 120 wake`; f1788 `raw w 120 wake`; f2356 `raw w 60 wake`
- **Positions** (frame @x,z y): f1204 @-89,40 y-0; f2597 @-206,54 y0; f3042 @-199,61 y0; f3442 @-199,61 y0; f4293 @-194,73 y0; f7012 @-57,2 y0; f19862 @-183,50 y7; f37204 @92,-30 y5
- **Farthest from the start**: 223 m at f23037; ended 195 m from the start at f37204.
- **Lures reached** (marker `^lure (reached|seen): `): none
- **What was passed**: 13 long walks (425 s), 62 lines; longest stretch with nothing: 29 s at @-290,2 (walk ending f25694)
- **Early presses**: 3, sooner than 15 frames after something showed: f2987 lmb 0 after sagging; f5241 lmb 8 after sagging; f5489 lmb 10 after sagging
- **Chained answers**: 5, pressed before the reply that showed it was read: f2987 lmb 0 after sagging; f4246 lmb 19 after sagging; f4588 lmb 25 after sagging; f5241 lmb 8 after sagging; f5489 lmb 10 after sagging
- **Stuck / refused**: f2305 `go b65 20s` -> woke: cannot t=2305 your bar full foes=4 nearest=b67@17.0m why="a fight: from here it is your own presses (raw, step)" run=r1 pic=7; f6566 `go The hunters in camp 60s` -> error no_target: `The hunters in camp` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f9869 `climb up 20s` -> error no_target: `up` is not a creature, a landmark you have seen, or a place -- a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>; f13381 `do goto 150 150 60s` -> woke: stuck t=13381 your bar about two-thirds why="stuck: no nearer the goal for 25s (best 81 m off, now 94 m)" run=r1 pic=116; f15253 `do goto 100 200 60s` -> woke: stuck t=15253 your bar about two-thirds why="stuck: no nearer the goal for 25s (best 114 m off, now 120 m)" run=r1 pic=119; f23037 `do goto -400 60 90s` -> woke: stuck t=23037 your bar about two-thirds why="stuck: no nearer the goal for 25s (best 83 m off, now 90 m)" run=r1 pic=129; f25694 `do goto -300 -60 90s` -> woke: stuck t=25694 your bar about two-thirds why="stuck: no nearer the goal for 25s (best 51 m off, now 68 m)" run=r1 pic=132; f29095 `do goto -80 -110 90s` -> woke: stuck t=29095 your bar about two-thirds foes=2 nearest=b67@79.6m why="stuck: no nearer the goal for 25s (best 180 m off, now 186 m)" run=r1 pic=137 ... +4 more
- **Stalls** (within 4 m for 15 s or more): f36304-f37204 (15 s) at 92,-30
- **Deaths / put back**: none
- **Last reply** f37204 after `step 900`: woke: time t=37204 your bar about two-thirds run=r1 pic=154
- **What it said it wanted** (its words):
  - - see my bar as a number and the creature's bar as a number. "about two-thirds" was hard to track when each hit took a sliver.
  - - have `look at` hold the creature. My aim slid off it every moment and I re-aimed about 60 times.
  - - say `go` with a plain name like "camp" and have it work. The hunters' marker text did not work as a target.
  - - get a reason when goto is "stuck". I wanted to be told which way is open.
  - - place a pillar at my feet. I wanted to climb a wall with it and the game put it 10 m away.
- **Why it said it stopped** (section 3b):
  - frame 37204: I stood still at the foot of a grey stone wall at (92.5,-30.3). It was "something else": I had played past the 10:00 minimum, several goto routes were blocked, and nothing I tried gave a new response.
  - What I still wanted to do: find out what the orange dots on the ridge are, see what the 30 to 40 m tall bluish and grey structures are, go through the block wall, and try the Elementalist spells on the big creature. Cliffs and stuck goto stops prevented the first three. The last needed another big one and I did not look for it.

## Audit output

```
tool_use names:
      1  SubagentHandback
    171  mcp__play1__command

prompt the tester was given (26 chars):
---
start recruit_hunt recruit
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
