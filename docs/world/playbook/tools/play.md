# play: the game from a shell

One process holds a `World` and speaks short text lines. Time stands still until you
spend it (`step`, `raw`, `do`, `watch`). Protocol A, as chosen in
`docs/world/decisions/0002_play_protocol.md`.

## Build and start

```
scripts/play.sh                 # builds target/release/play if missing, then runs it
scripts/play.sh --shots ./shots # where `eye` and `watch` write PNGs (default ./shots)
```

Two ways to talk to it:

* **Conversation**: run it with no command; send a line, get a reply that ends with a
  line holding a single `.`. `quit` ends it.
* **One command per process**: `scripts/play.sh --log s.txt 'start gnawers champion'`,
  then `scripts/play.sh --log s.txt 'do auto 10s'`. The commands that changed the game
  are appended to `s.txt` and replayed silently first (the game is deterministic; no
  pictures are rewritten). `--start <scn> [class]` is `start` as a flag.

## A blind walk (a tester who has never seen the game)

The `play` tool is also three MCP servers (`rig/play-mcp.py`, declared in `.mcp.json` as `play1`..`play3`; see
`rig/README.md`), so `mcp__play1__command` .. `mcp__play3__command` exist in every session started with that file.
To have fresh first-time players walk scenarios, spawn up to three Agent tools at once, one per slot:
`subagent_type: blind-playtester-1` (`-2`, `-3`), each with a one-line prompt only, e.g. `start underfall champion`
(`start <scenario> <class>`; nothing else: no hints). **Never two testers on the same slot at once** (they would share
one game and one log). Afterwards audit each transcript:
`python3 rig/audit-transcript.py ~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl`,
and read each slot's log with `ls -t /tmp/blind-logs/slotN-*` (pictures in `/tmp/blind-shots/slotN/`). Sessions started
before this landed must be restarted: the servers and agents exist only in new sessions. If the binary is not built yet
(a fresh cloud session builds it in the background), the first call may reply `[rig: the game is still being built -- send the same command again in a minute]`: send the same command again.
After a pull and rebuild the server notices the new binary on the next call, starts a fresh game and prefixes the reply
`[rig: the game was rebuilt -- a fresh game was started; send start again]`; the line `restart` relaunches the game by hand.

Each slot shows its tester what `--sight` says (set by `PLAY_SIGHT` in `.mcp.json`; the game's own
default is `text`): `text`; `scene` (`obs` and `start` add what fills the view, in neutral words); `picture` (the
frame comes with every reply that ends time); `both` (the picture **and** the scene words in the same reply, with
the short obs; decision 0003: pictures alone moved testers toward the columns, the words alone named the
waterfall); `round` (the whole surroundings are described). **All three slots are `both` by default
(2026-12-12)**; the other modes stay selectable by editing `PLAY_SIGHT`. **A lead compares modes by giving each slot a tester** on the
same scenario and class; each run log opens with a `SIGHT` record and `walk-report.py` prints it.

Walks are meant to be long (the brief says so; section 3b of the report says why it stopped and
what it still wanted). Evidence per walk, without reading a transcript:
`python3 rig/walk-report.py $(ls -t /tmp/blind-logs/slotN-*.log | head -1) --report report.txt --marker 'REGEX'`
prints game time, first looks and goings, positions over time, lures reached (lines matching the
marker, default `cue[: ]`), stuck lines, stalls, deaths and the tester's own wants. The audit
(`rig/audit-transcript.py`) takes the slot's tool from the agent type, not a literal; tests:
`python3 -m unittest discover -s rig -p 'test_*.py'`. Every reply the rig returns ends with
`[session time m:ss -- the session runs at least 10:00]`; `python3 rig/walk-status.py <run log>` says
whether the minimum was met and gives the neutral message to resume the same tester with. Full recipe in
`rig/README.md`.

## What a reply looks like

```
+154f                              how many frames ran
  ev +154 windup c2 dart-bite 27f d2   events, frame offset first (at most 6)
t=157 champion hp1000/1000 free ground @-1.5,-12.0 y0.0 look 86/0
c2 gnawer d2.0 L36 hp160 WINDUP dart-bite 27f     ONE observation, at the end of the line
wall: fr9 br5 b3 bl4
woke: windup t=157 ran=154f hp=1000/1000 foes=7 nearest=c2@2.0m ev="c2 dart-bite 27f d2"
```

* Chained steps (`a; b; c`) print their events only; the observation is printed once
  after the last one (or where you wrote `obs`). `obs` alone prints only the observation.
* After anything that ran time, the last line is `woke: <reason> <key=value ...>`.
  Reasons: `time` (the time you asked for ran out), `cap` (an intent's cap), `done`
  (an intent finished: `why=`), `arrived` and `stuck` (a `goto`/far `approach` got there, or
  could not: `why=` says how far and why), `hit` `cost` `windup` `new` `seen` `kill` `fell` `task` `dead` `won` (events). `foes`/`nearest` count only bodies on the screen right now (`aim::in_view`); with none in view they are left out.
* **What a creature on the screen does to another body is an event too** (`seen`, a wake on
  by default, `wake -seen` to silence): `ev f544 the brackenmaw lunges at a young lakestilt 99 m
  ahead`, `ev f614 a young lakestilt goes down under the brackenmaw, 99 m ahead`, `ev f733 the
  herd bolts away to the left, 104 m ahead`. Written with the world frame (`f614`), not an offset.
  **Every `do`/`step`/`raw` reply lists the last six seen on the way**, woken by them or not, so
  a long `goto` with `wake -seen` still says what happened in front of it. Off the screen they
  are not named (only `heard`). A stalk is described from the body: `head down on the ground,
  standing still, facing the herd` / `creeping at the herd, head carried at the ground`.
* **You are told only what the screen shows or the speakers play.** A windup or a kill that
  happens off the screen is not named: at most `ev +N heard <sound> d<m> <bearing>`, from the
  sound table (`wake -windup` silences both). `wall:` lists only what is ahead (`f`, `fr`, `fl`,
  the screen's width), never the sides or behind: what is solid (`f9`, nine metres to a wall) and
  where the ground ahead changes, `|`-separated: `f ledge 9m in 3m` (a drop with nothing at this
  level beyond it), `fl gap 4m in 5m` (a drop with the same level again across it: a gap, where a
  bridge would show no change at all), `fr climb 2m in 6m` (it steps up).
* **A blow taken says what a player would know**: `ev hit -25 from L40 swing 10f hp975` (a bearing
  off the look and the sound; no id or name, the thing may be off the screen) and a fall is
  `ev hit -25 from underfoot, a hard landing (step stone) hp975`. **A fall the game undoes**
  (dead on the ground, stood back up where you came in, health full) is `ev fell -- put back
  at -3.0,22.0` and wakes (`woke: fell`).
* **On the Underfall maps the session never ends** (`start underfall`, `underfall_walk`), because
  the game's own rules do not (`sim::state`, the valley arm of the round-over pause): a won hunt
  is `ev won the hunt is won -- the world goes on`, the place goes quiet after the 2.5 s pause and
  time keeps running; a death stands the fighter back up, whole, on the last cairn (or the seam
  it came in by), the herd and creature as they were, and is told the frame hp reaches 0:
  `ev dead you died -- you wake at <x>,<z> in <n> s` (`woke: dead`, map coordinates; it always
  stops a run, `wake -dead` cannot silence it). hp stays 0 through the pause, then `ev fell -- you
  wake at <x>,<z>, whole`: **that is not the end, step on.** There is no `over`
  there. Hunts (`start hunt`, `gnawers`) and halls end as before: `error over`.
* **Health spent on magic** appears as `cost`. A Blood Mage holding middle at
  camp can see `ev +1 cost -50 for Black spike`. A Dual Mage can burn while
  the bars are apart. The event shows the gap and the band when a point
  is spent. A gap alone is no evidence of a loss. The summary counts the
  whole cost separately from blows. Use `wake +cost` to stop on payment.
  A blow during a cast can still trigger `wake +hit`. When both are enabled
  on a frame with a payment and a blow, both events are printed. The
  wake reason is `cost`. Use `wake +hit -cost` to stop on the hit alone.
* **`do goto` refuses at once a place walking cannot reach** (`error not_walkable`, no time spent): a coarse grid over
  the terrain (`play::reach`, generous: climbs to the class's own full jump (3.97 m for the Novice and Champion; `jump::rise`), drops to 13 m, voids of 7.5 m) says what stops it with a size
  (`a face 56 m high`, `a drop of 20 m`, `a fall of water`) and that it is the limit of walking, not of the class.
  The planner keeps 14 m from any live creature it is not already inside the margin of (the last 8 m to a goal beside
  one excepted). Cost about 5 ms a `goto`.
  **A far goal is judged on coarser cells, not waved through** (round 8): the grid is at most 220 cells a side, so a
  goal more than ~500 m off on an axis used to be "could not judge", and a goal behind a face was walked at for two
  or more minutes before `stuck`; the cell now grows (up to 10 m) to fit, about +40 ms for a far open goal. A `goto`
  that ends `stuck: no nearer the goal ...` asks the grid again from where it stands and adds `-- from here walking
  stops N m short of that place: a face 8 m high ...` when it is shut from there.
* **After a death a Novice holds no kit** (the world rebuilds the seat; only frame 1 sends the Novice word): `obs`
  stops offering `(take)` and says so, and `take` answers `error no_kit`. That is the game's rule, reported not hidden.
* **No picture carries a name**: `eye` and `watch` draw the crosshair only, like the auto pictures (`--sight`). The
  scene words name nothing, and no landmark is named anywhere: the game shows no place name, and a design name
  (`the first terrace`) is a route hint. `obs` still lists a creature by species, as before.
* **`landmarks:`** (the Underfall, every sight mode including `both`): the large things the walker's own eye has
  on the screen and not behind terrain (`aim::in_view`), as `landmarks: waterfall d570 ahead`, distance to ten
  metres. It was gated off in picture replies until round 8, so no tester had seen it; it is what a person
  recognises in the picture, said in words. Names are the line's own and never a route.
* **The fight, in words** (every reply that ran time): `ev +N hit -25 from <source> hpN` for each blow taken;
  `ev +N dealt you hit c1 gnawer for 64, hp 96` for each of your blows that landed, with what the body has left
  (`hp 96/160` where the maximum is known); `ev +N kill you killed c0 gnawer (it is dead; the last blow 96)` in one
  line (`c3 gnawer is dead` when something else did it; a bred creature too); your death as before. After the
  events, `  you: hp 842/1000 (was 1000); took 3 blow(s), -158; landed 5 blow(s); you killed c0 gnawer` totals the
  stretch (only the parts that happened). Blows, kills and deaths are never crowded out by the six-event cap
  (up to 14). `dealt` does not wake an intent (`wake +dealt` makes it). `do attack c0` on a body that has
  fallen ends `woke: done why="c0 is dead"`, not `stuck: ... lost sight of it`.
* **`do approach|attack|circle|retreat` at a short body within 4 m keeps your pitch** (`tests/attack_look.rs`):
  the yaw turns onto it, the pitch stays what it was before the intent, and returns to that when the
  intent ends. The swing stoops to a knee-high body by itself (`aim::swing_stands`), so a level look
  lands blows (7 against a gnawer pack in 10 s, 6 with the steep look) and nobody has to type `look 0 0`.
  Ranged classes aim their own shots as before.
* **`look at` a body close by pitches steeply down (about -70 deg at 1-2 m)**: that is the true
  answer, not a fault. The camera is a boom over the shoulder (about 9 m up and 2 m behind at
  that pitch), so the ray that meets a point 1.3 m ahead on the floor is that steep
  (`aim::look_onto_closely`, checked against `camera::eye`). A close target is aimed at by looking
  almost straight down; step back to a few metres for a shallower look. **Measured round 8
  (`tests/close_aim.rs`)**: at 1-2.5 m a gnawer's body is on the crosshair's ray only for a window of pitches
  about 10 degrees wide, all steeper than the swing's 45 degree dead zone (at 2.1 m: 57..68 deg; at 15 m:
  10..12 deg), and `aim::stoop` needs exactly that ray through the body. Aiming beyond the body, or
  clamping the look, loses the stoop; no aim the rig can choose is both shallow and keeps it. Engine's.
* **Underfall lures are told to the log, never to the player** (`start underfall` and `underfall_walk`
  only): `lure reached: <cue name>` the first frame the feet satisfy a cue's own `reached`
  (`lures_a::reached`, `lures_b::reached`, `lures_c::reached`), and `lure seen: <cue name>` the first
  frame its point is on the screen and in sight (`aim::in_view`, every 4th frame, within 250 m), once a
  cue per session. They are **not in any reply, not an event and not a wake** (a tester who read "lure"
  followed the cue ids): `Session::take_side` hands them to the binary, which appends `f<frame> lure ...`
  to the file named by `--lure-log <path>` (not in `help`). `rig/play-mcp.py` passes one, copies the lines
  into the run log as `lure seen: X` / `lure reached: X` (and `SIDE` records with the frame), and strips
  any such line from a reply as a second guard. Cost about 30 us a frame.
* **A target must be seen.** `look at <id|near>`, `do approach|attack|circle-*|retreat` and
  their `near` resolve only against bodies on screen now or remembered (last seen place, up
  to 10 s); otherwise `error no_target`. A remembered target is aimed at where it was last
  seen, not where it is.
* **`start` looks along the fighter's facing**, level, as the game's own opening camera does
  (`Look::default` in `crates/game/src/main.rs`: yaw 0, the start pitch; it never turns to the
  creature). The creature may be off the screen; `look` and `obs` find it.
* One command runs at most 600 s (36,000 frames): `error usage: too long`. Words after an
  intent that mean nothing (`do auto zz`) are an error.
* Errors are one line: `error <code>: <message> -- <hint>`. Codes: usage, no_scenario,
  no_species, no_arena, no_target, no_class, no_hall, no_plan, no_intent, no_target, no_event, bad_key,
  unknown_command, over, io, cannot_judge.

## Commands

| Command | What it does |
| --- | --- |
| `list` | species (id, name, `*` = a hunter plan), arenas, classes |
| `start <scn> [class]` | `start gnawers champion`: a named fight in its own arena; `start hall champion`: a tutorial hall |
| `start underfall_walk [class]` | the Underfall as a second visit: same place and spawn as `start underfall`, but the Brackenmaw's first take is already over (it fed, 'the hunt' at frame 0 is gone) and it is calm at its den; the herd grazes. Built by playing the real take out first with an idle fighter at the spawn (about 9,000 frames, frame counter starts there, the tape records them, so `save` replays). It is on its loop, not hurt, so not the `after-the-hunt` rest state; its next take is minutes off |
| `start hunt <species id 0-127 or name> <arena> [class]` | any species the sim knows, in any named arena (`list`) |
| `kit` | Ground buttons and instant actions from the HUD, including Raise. Attacks list frame counts and reach. Bolt and Cataclysm describe what they affect, since the beams themselves pass through bodies. |
| `obs` (`o`) | what is on screen, heard, and what the ground does round you |
| `eye [WxH]` | a quick-eye PNG (CPU picture, default 320x180) from the look the governor has SENT, into `--shots`; prints `eye: <absolute path>` |
| `task` | a hall's checklist |
| `step <n\|2s> [wake]` | idle that long |
| `raw <keys> <n\|2s> [wake]` | hold keys (`w+lmb`, `w+dodge`; `-` is none) |
| `do <intent> [target] [8s]` | reflex layer: `auto` (the creature's scripted hunter plan; species marked `*`), `approach` `attack` `circle-left` `circle-right` `retreat` `wait` `dodge [l\|r\|b\|f]` `next` `prev` (hall rooms). Target `c3`, `m0`, `d1` or `near` |
| `watch <N>s [every <k>s]` | stand idle N seconds; with `every`, a picture each k seconds (`f123 eye: path` in the log); one log line per change of a visible creature's move or state, with the frame; wake events stop it |
| `look round` | in every sight mode: turn all the way round through eight bearings (the frames a hand's turn takes are run) and say what dominates each |
| `look <yaw> [pitch]` / `look +20` / `look at <id>` | set the WANTED look (degrees; yaw 0 = +x, 90 = +z; pitch < 0 is down) |
| `wake [+hit -windup new=on seen windup=10]` | which events stop `do`/`watch`/`step ... wake` (done, cap, won, dead always do) |
| `save <path>` / `score` | write the tape; the hunter's judge's report |
| `help` | the full text |

## `goto`: taking the way a player would

`do goto` to a place that stands over the walker looks for its steps as high as the class jumps (2 m until 2026-12-24,
which missed the Underfall's 2.25 m treads); `climb <x> <z>`, when the stones end short of the place, walks on to it as `go`
does. `climb <landmark>` is as it was.

`do goto <x> <z>` (and `do approach <id>` while the target is over 25 m off) plays the level the
way a skilled player does, in `crates/play/src/path.rs`: straight on while the ground stays level;
at an edge, the next top that is nearer the goal (looked for on rings round the body with
`Terrain::ground_under`, nothing walks the box tables), reached by **a walk off the edge** (nine
metres or less costs nothing) **or a run and a jump** (with a run-up backed off first, or braking
once over the top). Every leg is **rehearsed first on a clone of the world with a clone of the
hand**, and taken only if the clone stands on the top with no health lost (if nothing is free,
the cheapest step that leaves half the health: the 12 m drop on the Underfall's spur costs 50 to
75 for most). That is the recipe of `sim/tests/pilot` (what the level checks walk their routes
with: `hunt` has no movement search of its own), played live from where the body stands.
Every frame goes through the hand. The look is level along the direction of travel; a target is
looked at only when in reach (and after any intent the pitch is what it was before the intent). It wakes on `arrived` (within 2.5 m), `stuck` (no nearer for 10 s, or no
top nearer the goal that a walk or jump reaches: `why=` says which), `hit`, `fell`, `new`.

Proof: `crates/play/tests/goto.rs` sends every mover (`sim::class::MOVERS`) from the Underfall's
start to `0 330` within two minutes of game time, and each ends within 21 m of the herd's home
(about 3000 frames, 50 s), with a tape the hand audit passes. Not done: a wall to kick up, a
catch to climb above a jump's height, a ledge only a wall slide makes free (the 12 m drop's slide
is not used, so that step hurts), a way that must go *away* from the goal first (the search is
greedy by distance to the goal, with ten seconds' patience).

## The bot: `go`, `climb`, `get away`, `fight` (2026-12-20, backlog item 11)

The tester says what it wants and a bot plays the stick (`crates/play/src/bot.rs`; the owner: "the AI
can express intent but not moment to moment control"). **Top-level verbs** (not `do`), each with an optional cap (`30s`):

| Verb | Does |
| --- | --- |
| `go <target> [swim] [90s]` | Walks there over land, dry ground first (a frame wading costs three frames in the search, so the lake bed is not a road), hops the stones and steps a body of the class can make. **Swims only if told, or when water is the only way, and then the reply opens with `note: the only way to <t> is through deep water, over a head; swimming it`.** A landmark is gone to by the dry place walking reaches within its arrival (`reach::can_walk_to`), a creature to 3 m. |
| `climb <target> [60s]` | Takes the stones and steps upward from here toward what it points at, as far as they go: the planner's search with the goal up (`Opts.top`), landings looked for a class's jump high (11.5 m out), a hop over a gap to a higher stone jumped **at the edge** and with a run-up found by looking round the body (a stand's long way, not straight back from the target). Ends `arrived` over the place, or `done` where nothing higher is reached, with how many steps, how high and what is above in sizes (only of ground that has been on the screen). **Toward a landmark it does not stop at the landmark's height**: once that high it takes whatever higher step there is, and ends `done: climbed 1.0 m in 1 step, to y 191.0 m, past the top of waterfall (y 135 m); no higher step to take from here over ground you have seen (look up and round, then climb again)` -- the same words whether there is no step or one over ground not looked at. |
| `get away [from <id>] [20s]` | Runs from the nearest creature (seen or remembered, or the one named) on ground that has been on the screen, never through it, breaking its line of sight (`aim::sight_clear`) where it can; done at 40 m out of its sight or 70 m. |
| `fight <id\|near> [8s]` | `do attack`, with the words a fight has. The Elementalist judges time to cast by the time requested and any visible windup. The hand can miss, be interrupted or fire into empty air. Use `raw` for your own timing and aim. |

Targets: a creature id (`c3`, `m0`), a name from the `landmarks:` line (`waterfall`; the nearest one of that name
that has been seen; the reply says `going to crag: the one you saw 42 m ahead to your right` when one of that name has been seen, and `going to crag: the nearest you have seen, 42 m ahead to your right` when several have; nothing is said of an unseen one), `down` / `back` (the last place you stood on that is lower than this one; `going to the stone you came from: 14 m behind you, 3 m down`), or `<x> <z>` / `x,z` / `@x,z` (the numbers `obs` prints). A `go`/`climb` that ends `slow`, `done` or `cannot` on a stone adds `; the stone you came from is 14 m behind you, 3 m down` to its why. Every input goes through the hand
governor (`Session::frame`), every aim through `sim::aim` (the bot only sets a direction of travel; a fight is
`hunt::Hands`).

**Blindness kept** (`crates/play/src/seen.rs`): the bot targets only what has been on the tester's screen and
routes only over ground that has. The ground memory is the quick eye read back into the world (`eye::Depth::point_at`,
a 240x135 picture from the same camera as the reply's, 6 m cells, written at the end of every reply that ends time,
every `obs`, `eye`, `watch` and `look round`, and from the feet). Landmarks seen, creatures seen (`last_seen`).
A route is checked a sample every 4 m before a step: where it begins at, or passes through, ground never on the
screen, it says so and does not go: `the way there is not all on ground you have seen; look round
first` (`woke: unseen`, no time spent) -- never where that ground is, which would say a way is there. A place by its numbers that was never on the
screen: `3,600 has not been on your screen (behind you to the right, 63 m); look at it first ...`. It learns nothing
while it walks: the kick-out's picture is what the tester gets and what the bot then knows, so the next `go` carries on.

**Kick-outs** (`woke: <reason> ... why="..."`, each with the picture and observation every reply that ends time has):
`hurt` (health lost: how much, from what; a fall that cost health says both), `new` (a creature not seen before, or a
landmark: several that come into view together are one kick-out, 30 frames' worth), `dropped` (an unplanned fall: how
far, to what height), `slow` (no nearer for 10 s, or standing within 1 m for 5 s: `no nearer for 10s (best 45 m off,
now 48 m) -- the nearest higher ground you have seen within 9 m is 11.4 m up (a held jump makes 4.0 m)`), `arrived` / `done`
(finished), `cannot` (the reason in sizes: `walking stops 6 m short of that place: a face 8 m high lies across the
way`, `a drop of 30 m`, `deep water (3.0 m, over a head)`, `the nearest higher ground you have seen within 9 m is 6.4 m up (a held
jump makes 4.0 m)`), `unseen`. `dead`, `won` and the game's own `fell` (put back) always stop it. The words "stuck",
"no way", "no path" and "unreachable" are never a verdict in these replies (`tests/intents.rs`); the old `do goto`
keeps its `stuck`.

**Measured (2026-12-20, `tests/intents.rs`)**: the Novice from the Underfall's wake spot, after looking round, `go waterfall`
arrives at the apron (-4.0, 543.4) over four replies (`new` lid hole, `time`, `new` herd, `arrived`), 6,744 frames, **23 of
them in water** (0.3 %). `climb waterfall` from the apron (y 1.45) to y 142 m: 13 steps in the last stretch, and `climb course`
ends `arrived` on the lookout (y 24.0 m, 22.5 m up, 11 steps). Run-jumps measured by running them from the apron: Novice
and Champion 5.7 m, Blood mage 5.8, Reaver 6.7, Dual mage 6.8, Elementalist 7.0; the planner looks as far as `HOP_REACH`
(11.5 m); full held jumps 4.0 (Novice, Champion), 4.0 (Blood), 5.1 (Reaver), 5.0 (Elementalist), 6.0 m (Dual mage), read by
`jump::rise` for the reach grid and the planner both (the grid's climb was 3.9 and its probe 2.0 above the feet).

**Cost**: `obs` and every reply that ends time add **about 11 ms** (the picture read back for the memory, 240x135).
`go`/`climb` are the planner's rehearsals on cloned worlds, more of them than `goto` (landings a jump high, more run-ups):
**about 4 ms of wall time per game frame, about 130 rehearsal frames per game frame**; a 40 s `go` is 3 to 14 s, a
`climb` of the whole fall 2.5 to 5 s a call; a plan spends at most 90,000 rehearsal frames (`BUDGET`). Counted by
`play::rehearsed_frames()`. The reach grid check before a `go` is the 5 ms the old one was, plus up to 40 ms for a landmark
(the search goes on to find the driest cell near it).

**Round 12's four faults, mended** (`tests/rig_faults.rs`): a body **already in deep water** swims out first, to the
nearest dry ground on the screen's memory that a swimmer can climb onto, and the reply opens `note: you are in deep water;
swimming out to dry ground first (to your left, 8 m)`; a `go` to a **landmark is not `arrived` at without a step** (inside
its radius at the start but not on it, the walk goes at least half the way in; standing on the nearest dry ground to a
place in the water is `done: already on the nearest dry ground to course (7.0 m off); the rest is water: go course swim`)
and not from more than 6 m above or below its foot; a `climb` **to something far over the stones** is not "on top" (a `climb` to a creature or `<x> <z>`
whose height has passed says `as high as asked`; toward a landmark it goes on, see above; toward a landmark in the roof
it is refused, see below); `get away`
counts water short of a swim as ground to run over (3 of the 4 refusals that could be rebuilt are runs now).

**A landmark up in the roof is not walked to** (`lid hole`): `go`, `go ... swim` and `climb` (from below it) all say at
once, with no frame run, `lid hole is up in the roof, about 135 m above your feet; choose a place you can see on the ground
or on a stone`. It says nothing of whether a way up exists and names no other landmark. A `climb` already on the hole's
level is not refused (`tests/rig_faults.rs`, `every_verb_refuses_a_hole_in_the_roof_before_a_step`).

**A wader held by a low step jumps** (`path::Wade`, `tests/wading.rs`): walking never takes a body with its feet in the
water up a step taller than `movement.step`, so a bot that is wading, pushing and getting no further for a sixth of a
second holds the jump, on the swim out and on a planned leg alike (`go`, `climb`, `get away`; not `do goto`). It is
asked of the live frames only: the planner rehearses its own hops as before.

**A run out of time comes down first** (`tests/time_cap.rs`): a cap that falls mid-leap goes on until the body is on
its feet or afloat (3 s at most), so `15s are up` can report a few frames more.

**No way out of the lake is not the end** (`tests/water_stuck.rs`): a swimmer's legs are planned to the line it floats
at, not the lake's bed, and a stroke is given its time; the dry ground swum to first is one whose straight way there the
body's own push leaves open (a round rock stands out well past its top). Where
no straight way is open (behind the great fall) it swims round, over water and ground that have been seen (`swimming
round to dry ground first (...)`: the place named is the first turn), and a swim that comes no nearer for 4 s is left
for other ground. A `climb` on its feet or afloat at the surface,
with deep water round it and nothing higher to take, swims to other seen ground with seen ground over it and goes on,
saying `note: found no step up from here; swimming to other ground you have seen (behind you to the left, 14 m)`;
a spot it has left that way is not swum back to.

### The skill knob: `skill <0-100> [seed <n>]` (2026-12-20, backlog item 6)

How clumsy the bot's hand is, **100 = the bot as it always was** (the default; the generator is never touched), lower
mistimes what a person mistimes -- a heading that drifts, a jump pressed late, let go too soon, a run-up lost -- all
through the inputs, after the plan and before the hand governor (`crates/play/src/hand.rs`; nothing in `sim`). Also
`start underfall novice skill 50 seed 3`. The planner still rehearses with a perfect hand (the bot's idea of what is
possible); what is played is the clumsy one, so a rehearsed hop can come up short and the bot plans again from where it
landed. A run is a function of the seed, the skill and the frame it began on: reproducible, a `fork` included. It touches
`go`, `climb`, `get away`, not `fight`, `raw` or `do`. What it did to the Underfall's course:
`docs/world/playtests/round12/skill.md` (`cargo run --release -p play --example skill_course`).

Not yet (the design keeps room): a swim to a place across a lake from the apron can end `slow` (`go 60 560` from the apron
makes no headway: the first step into the water is not found); `get away` keeps 8 m clear of the creature on the way,
which a narrow place can refuse.

## What hit the blind testers on the Underfall (2026-12-08)

Nothing alive. Reproduced with one session (`raw w`, and the dual mage's own buttons): the -25 is
**fall damage**, a ten-metre drop off a spur ledge onto the catch apron under the next one (free
to nine metres, 25 a metre after); a fall off the spur's end is death and the game stands you
back on the Lip with full health (the "reset"). The "swings and windups heard at 16-19 m behind"
are **the tester's own** `lmb`/`rmb`: the Dual mage's lance and chain leave from behind her
(`aim::behind`), and the cue is placed where the effect starts, so her own casts sound behind
her. (The first walk was also two testers in one game, void as evidence.) Own casts are not yet
told apart from other sounds in the `snd:` line.

## Every input is a hand's

Everything that reaches the world, raw buttons and intents alike, passes through one
`hunt::hand::Governor` per seat, kept in the session. A one-frame `raw lmb 1` becomes
a two-frame press; presses are spaced and rate-capped (a press that would break a cap
waits, and is dropped after 10 frames); the look turns at most 30 degrees a frame. So a
`look +170` takes six frames to arrive: `obs` and `eye` show the look that has been
SENT, and `look` says when the screen has not caught up. The tape a session saves
passes `hunt::hand::audit_tape` clean (`tests/session.rs`).

## Costs

Measured in release on this machine (`cargo run --release -p play --example cost`):

| What | Cost |
| --- | --- |
| Frames stepped a second, whole session, ridgeback fight with the hunter (`do auto`: governor, tape, books, event detection, sound cues) | about 8,700 to 9,300 frames/s (about 0.11 ms a frame; real time is 60/s) |
| `obs` | 0.007 ms (ridgeback), 0.016 ms (gnawer pack) |
| `eye` 320x180 in an arena (draw 2.7 ms; the command with the PNG written 2.7 to 3.8 ms) | about 3 ms |
| `eye` 320x180 in the valley (draw alone) | 4.8 ms at the hearth, 2.8 ms at the commons |
| `do goto` down the Underfall, start to the shore, planning and rehearsals included (`cost` example) | about 6,700 frames/s (0.148 ms a frame) against 9,800 for the same session layer walking raw: planning is about a third of the time. 3,000 frames, 450 ms |
| A start | one `World` build; not measured per call |

The per-frame stepping path allocates nothing: the example runs a counting global
allocator and counts allocations around `World::advance_with`, `Governor::step` and the
hunter's `watch`/`act` over 2,000 frames of a ridgeback fight: all three count zero. (The
session layer around them builds event strings and a `World` clone for event detection
every frame; that is the play tool's cost, not the simulation's, and is within the
figure above.)

`do goto`'s rehearsals clone a `World` and advance it (a plan tries at most 9,000 rehearsal
frames and keeps a `Vec` of at most 40 candidate tops): that is the play tool's allocation, about
12 a frame over a whole goto (the session's event strings are most of it), and happens at the
start of a leg, not per frame of a leg. `World::advance_with` still counts zero allocations.

Reading the numbers: an agent thinks in seconds; a ten-second `do auto` is about 600
frames, about 70 ms. Pictures are the dearest thing, and still milliseconds.

## What a tester can see on the Underfall (measured 2026-12-08)

| Sight | What it shows from the Lip | Cost |
| --- | --- | --- |
| Words (`obs`) | Only bodies on screen and not behind anything (`aim::in_view`); sounds by kind, distance and bearing; the ground ahead | < 0.02 ms |
| Quick eye (`eye`) | Lake, cliffs, stems, falls, plain; animals too small to see are a 3x3 marker (as small as the real game draws them, magnified, and only if not hidden); one label per herd ("Lakestilts x10 361M"). Not the way down (it starts below the rail), flat shading | 2.6-4 ms at 320x180 |
| Real picture | The game itself under a software driver: from the Lip looking 17 deg down, the lake, cliffs, falls and stems, the herd as 3-4 dark pixels | ~40 s per look (one launch each; land streams in for 20-40 s), ~40 ms per simulated frame after; a rebuild after source changes is ~7.5 min. Rationed to key moments |

A level look from the Lip shows no basin (the Lip's edge hides it below 6.5 deg down): a tester has to look down.

A runner may **pin a slot to one scenario** (`rig/slot-start/<N>`, or `PLAY_START`): `start` of any other is
refused (`error pinned`) and `list` shows only that one and the classes (rig/README.md).

## The review strip (`strip`, `note`, `shot`, `fork`, `runs`)

Every reply that ends game time keeps a numbered picture: the reply's `woke:` line
carries `run=<id> pic=<n>` (a run is the walk, `r1`, or a fork of it, `r1.1`). A
picture is the game at the end of that reply, and it can be drawn again or played on
from:

* `strip [run]` lists a run's pictures, one line each: number, game time, why the
  reply stopped, and what it said of it. `note <n> <text>` puts the tester's words on
  picture `n`, and `strip` shows them.
* `shot <n>` draws picture `n` again, with its `eye:` picture, as the reply showed it.
* `fork <n> [then <command>]` starts a new run from picture `n`: the game as it was
  there, the ground the screen had shown by then, and the hand. The reply is the
  screen at that picture, or the result of `then <command>` run at once. A fork
  is `r1.1` (a fork of `r1`), and a fork of that is `r1.1.1`. `runs` lists them with
  where each forks. Address another run's picture as `r1:7`.
* A fork does not carry an intent that was in hand (`do`, `go`), and the scripted
  hunter starts again at the fork's frame. Only the last 200 pictures of a run are kept.
