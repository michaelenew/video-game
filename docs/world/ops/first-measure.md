# Where our time goes: the first measure, 2026-12-26

From the leads' own logs for the day (`rig/ops/times.py`), their gates, and one
page load timed step by step on the rig's machine (four cores, no graphics
card). This is how it stood before any mend; what each has done since is at the end.

## The day, over four leads (Look, Systems, Engine, Underfall)

| What | Builds | Minutes | One takes |
| --- | --- | --- | --- |
| The game, for a picture or a try | 324 | 570 | 98 to 152 s |
| The page's module | 40 | 266 | 363 to 512 s |
| The game's tests, built | 88 | 173 | 110 s, up to 591 s |
| All test programs, for a gate | 82 | 163 | 113 to 247 s |

The machines work 300 to 575 minutes a day with **one** job running and almost
never two: the leads queue on a lock. Systems' gate stood 45 minutes in it
today; at Underfall a two-second test can wait ten.

## The page load: 33 to 45 minutes

| Step | Now | Drawing skipped |
| --- | --- | --- |
| Build the page | 510 s | |
| Plain load | 69 s | must draw |
| Save a replay | 71 s | 34 s |
| Judge it | 45 s | |
| Front menu | **failed after 305 s** | 103 s, passed |
| Painted look | 85 s | must draw |
| Two tabs, a room | 115 s | 24 s |
| Two tabs, by the menu | 16 to 18 min (Engine) | **60 s** |
| A room that cannot form | not timed | 20 s |

Without a graphics card one picture takes 0.8 s, and the steps that press
buttons wait for pictures. **They do not look at them.** With the browser told to
skip the drawing itself (in our test script; the game is not touched), the same
steps passed, and the saved replay still reproduced bit for bit.
The front menu's failure is a limit of 30 s on a page that was only slow; in the
real script it ends the run about 18 minutes in, to be begun again.

## The gate: 12 to 18 minutes (the coordinator's 13 to 19)

- Building the 422 test programs: 202 to 324 s (588 s once).
- Running them: 501 to 618 s. The four cores are full, so only less work helps.
- **Tests of the testers' tool, `play`, are 39% of all test time** (on my machine's
  record: 1,213 of 3,143 s), and every lead runs them on every offer. They are mine.
- Ten programs are 41% of the time, forty are 75%.
- Budgets 18 to 34 s. Lint and the browser check run beside the tests.
- The lead gates a head, then the coordinator gates it again.

## A picture of a small change: 3 to 4 minutes (Look)

98 s to build, then 20 to 35 s for each picture, because each starts the game
anew, usually four in a row. Without a card at Underfall, about 2 minutes each.

## The mends, biggest saving first. None is begun

| | Mend | Saves | Risks, and what it no longer catches |
| --- | --- | --- | --- |
| 1 | Page steps that press buttons skip the drawing | 25 to 30 min a page load | A drawing fault that shows only in a room or after a menu, and those steps' pictures. The plain and painted loads still draw. Could draw for the pictures alone |
| 2 | A quick build of the page for checking (no whole-program pass) | up to 5 min a page build; being timed | The page checked is not byte for byte the one published. Keep the full build for main |
| 3 | `play` leaves the leads' gate unless `play` or `eye` changed; the coordinator's still runs it | 3 to 4 min a gate | A change to the world that breaks the testers' tool is found one step later. **This drops coverage at the lead** |
| 4 | Several places pictured in one start of the game | 1 to 1.5 min a set of four | Pictures after the first inherit the state before them |
| 5 | The lock held only while building, and the gate giving way to short jobs | up to 45 min of waiting for one job; nothing in machine time | Two jobs at once slow each other a little; budgets must still run alone |
| 6 | The compiler keeps its half-done work between builds of the game | being timed; 570 min a day is at stake | Disk, 26 GB free here |
| 7 | The coordinator skips the second gate when the head and the line are the ones the lead gated | 13 to 19 min a merge | A machine that differs. Some merges today were already taken so |

## Your targets

| | Yours | Honest |
| --- | --- | --- |
| Page load | under 5 min | The checks alone: 7 min with mend 1, about 5 if two run at once. With the build: only if mend 2 gives what I hope; not promised |
| Gate | under 8 min | 9 to 12 for a change to the simulation, with mend 3. Under 8 needs the test programs built faster: not yet understood |
| Picture | under 3 min | Yes, with mend 4 alone |

## What the mends have done

All on the rig's machine, one build at a time.

| Mend | Before | After | Cost |
| --- | --- | --- | --- |
| 1 The page load skips drawing nobody looks at | 33 to 45 min | 13 min 10 s, 376 s of it the build | A drawing fault that shows only in those steps waits for `--full` |
| 6 Picture builds keep half-done work | 91 to 150 s | 7 to 13 s for a number or a line, 44 s for a new function in the game | 1.4 GB a checkout; the first build 161 s; under 6 GB free it builds the old way |
| 2 A quick page build | 376 to 512 s | 20 to 25 s for a number or a line; the first 266 s, outside libraries included | 2.2 GB a checkout; the page checked is not the published one (58 MB, not 48) |

| 5 The lock held only while building | a short test waited for a whole gate (45 min once) | a short test, started 25 s into a gate, was done in 183 s, 182 of them its wait for the gate's build; the gate PASSed in 818 s (747 s alone before) | Two jobs at once slow each other; a gate's frame budgets wait for any build to end and run alone |
| 3 The gate leaves out the tests of `play` unless `crates/play` or `crates/eye` changed | 747 to 818 s | 586 s (3711 tests, play's 219 left out); `./scripts/test-all.py -p play` alone: 138 s | **Coverage dropped at the lead**: a change to the world that breaks the testers' tool is found at the integrator's. Lint still covers it; `GATE_PLAY=1` runs them |
| 4 Several places in one start of the game: `./scripts/places.sh` | a start and a picture each: 20 to 35 s a picture and 30 to 40 s a start (Look); 3 to 4 min a picture of a small change | three places in one start: 195 s with the build of the game (1 min 56 s); the pictures themselves are about 40 render frames apart | Looking only: a picture after the first is drawn after the ones before it. A fresh start's picture and the second place's were the same in the one place I compared (the training yard's lane, turned a quarter); hand-over pictures are still taken from a fresh start |
| versus-check (measured only) | not measured | 69 s whole: build 17 s, 51 tests 52 s, the three budgets 17 s | none to mend |

With 1 and 2 together the whole page load took **8 min 29 s**: 32 s of building and 476 s of checks.

## Not known

- One day, and one machine for the page's steps. The menu's 16 to 18 minutes is
  Engine's figure; I stopped mine.
- Films, versus-check and a new container's warm-up were not measured (the
  warm-up's own page says 20 to 30 minutes, once).
- Creature's and the coordinator's machines are not in the table.
