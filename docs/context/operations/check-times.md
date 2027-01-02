# Where the page test's time goes, and what was done about it

Measured 2027-01-02 on a four-core, 15 GB cloud container with no graphics card (the same kind of machine as the
coordinator's). Scope: `scripts/web-smoke.sh` and the steps in `crates/web/*.mjs`. The rules and the table of every
check's time are in [code-health.md](../code-health.md#operational-efficiency); this page is the evidence under them.

**Which machine the times are from (2027-01-02):** the same full gate took 1,185 s on one four-core container and 2,605 s on
another, and the page test ran about twice as slow there too, so **every time in this page is of the fastest machine seen so far.**
`python3 scripts/calibrate.py` prints one number (a fixed single-thread loop, 1.0 s on the reference machine, and the same loop on
every core at once); the gate and the page test print it at their start. A session reads its own against 1.0 before judging a time
against a target: a machine at 2.0 is expected to take twice as long, and the owner's 20 minutes is for the machine the targets are
set on, so a slower host is reported with its calibration, not excused by it.

## The steps, what each protects, and what it costs

| Step | What it protects (from the step's own comments) | Drawn, full form (coordinator, 2027-01-02) | Not drawn, quick form (here) |
| --- | --- | --- | --- |
| page build | a browser can compile the module; the commit is baked in | 750 s (published profile) | 260 s warm, 7 min 28 s of cargo cold (quick profile) |
| plain page | it starts, the controls come from the manual, the town is in sun (2026-12-26), sound starts on a click (2026-12-23) | 152 s | 99 s (this one is drawn in both forms) |
| replay saved | Y downloads a replay of the fight the page was in | 138 s | 30 s |
| replay judged | the harness reproduces the page's replay bit for bit | 93 s | 82 to 124 s: this is a cargo compile of the judge, not judging |
| front menu | every way in (story, hunt, versus, valley) comes back to the menu and the browser's memory stays bounded (2026-12-28) | 864 s | 289 s |
| painted look | a painted look's shaders compile in a browser (2026-12-24) | 156 to 181 s | 112 to 127 s (drawn in both) |
| two tabs in a room | two pages meet over WebRTC and play on | 238 to 269 s | 37 s |
| two tabs by the menu | a room made in the menu is joined from the menu | not timed, over 6 min | 274 to 303 s |
| a room that cannot form | the failure says why | not timed | 24 to 30 s |

Steps total (build excluded): about 57 min drawn, 16.5 min not drawn.

## What was measured to find out where the time is

Each on the quick-form page, one browser, `?board=tabs` (straight into a fight), time to "opening: cover lifts":

- **A drawn page waits for the software renderer; it does not use the processors.** One page alone: 87 s. Two at once:
  85 s each. Three at once: 89 to 91 s each. The same page with every draw call skipped: 18 s, and two at once 26 s.
  So independent drawn steps cost nothing extra to run side by side (memory allows three: a browser is 1.5 to 3.3 GB here).
- **Reusing the compiled module does not help.** A persistent browser profile (the page's module cache kept between
  loads): 20 s against 18 s with a fresh browser, not drawn. Not worth a change.
- **A smaller window does not help.** Frames in 20 s: 18 at 1280x760, 19 at 900x700, 26 at 450x350. The drawing is
  not bound by pixels here.
- **Drawing is where a step's time goes**, not the game: 138 s against 30 s (replay), 250 against 37 (room), 864
  against 289 (front menu), for the same clicks.

## What was done (BUILT, `claude/check-times`)

1. **The page test runs on a commit in a worktree of its own**, so the line never waits for it
   ([how](../code-health.md#running-the-page-test-without-freezing-the-line)).
2. **Three lanes side by side**, `WEB_LANES` (default: one for each 5 GB of memory, at most three; 1 is the old order).
   - Quick form, measured: the steps took 397 s by the clock; one at a time they took 989 s.
   - **Full form, drawn, published profile, measured (commit 1367d71, exit 0):** the steps took **1,383 s by the
     clock (23 min)**; one lane after another they would have taken about 2,750 s. Build 864 s (cold libraries for
     that profile in a fresh container; not a steady figure). Lane by lane: the front menu 704 s; the plain page 142,
     replay 106, judge 128, painted look 115, room 176 (667 s); **the two tabs by the menu 1,306 s and the diagnosis
     77 s (1,383 s): the longest lane, and the reason the run is 23 min and not 12.**
   - **Memory while they ran:** 7.2 GB in the browser for the menu step's two drawn tabs, about 3 to 5.6 GB for the
     front menu, so three lanes at once held up to about 10 GB of a 15.7 GB machine. A smaller machine runs fewer lanes
     by itself (5 GB each) and `WEB_LANES=2` does it by hand.
3. `WEB_UNDRAWN=menu,diag,...` runs the steps it names with their draw calls skipped, as the quick form does. Nothing
   is undrawn unless asked; the last line `FORM` says which.

4. **Measured with `WEB_UNDRAWN=menu,diag` (commit 2bf5332, full form, exit 0, `FORM` line says so):** the steps took
   **674 s by the clock (11 min)**: the front menu 674 s (now the longest lane), the menu tabs 298 s plus the
   diagnosis 26 s, and the plain page 121, replay 83, judge 1 (the kept worktree had the judge compiled), painted
   look 114, room 158 (476 s). The page build after a change that touched only scripts: **538 s** (incremental,
   published profile). **Whole run 538 + 674 = 20.2 min, against about 70 min before.**

## Proposed, not decided (each needs the coordinator's word; none removes a check)

- **Run the two tabs by the menu and the diagnosis undrawn in `--full`** (`WEB_UNDRAWN=menu,diag`, to be made the
  default): 1,383 s of the longest lane become 324 s (measured: 298 s and 26 s), and the run is then as long as the front
  menu, 674 s, 11 min (measured above). What stops being shown: the picture of the room made and joined from
  the menu and of the failure text (two screens whose logic is what the step tests). Still drawn in the full form: the
  plain page, the painted look, and the front menu's first frame of every world, so every scene a player reaches is
  drawn at least once. The same could be said of the replay and the room (drawn 106 and 176 s; undrawn 30 and 37 s),
  which are not on the longest lane, so they save no wall time and stay drawn.
- **After that the front menu is the longest lane** (704 s drawn, 289 s undrawn). Its length is four ways in, one after
  another in one page, which is the property it protects (memory across repeated ways in, 2026-12-28): it is not split.
- **Judge built beside the page build**, so "replay judged" (82 to 128 s) is a run, not a compile. Saves wall time only
  if lane 3 becomes the longest; not worth doing first.
- **The page build** (864 s cold here, the coordinator's 750 s, 538 s incremental after a scripts-only change) is now
  the largest single piece: the published profile links the whole program, so any edit to the game costs most of it.
  Not yet looked at for what in it can be skipped.

**The two tabs by the menu on the coordinator's machine (2027-01-02):** it failed at its own 30 minute patience with the
browser holding 5.5 to 6.1 GB and 7 to 13 frames per 20 s; drawn here it passed in 1,306 s. So that failure was the
machine's speed and the step's patience, not a fault found in the game (the same step passes undrawn in about 300 s).
That is the second reason to run it undrawn.

## The gate: where its time goes (`GATE_PLAY=1 ./scripts/gate.sh`, commit 2da92cb, exit PASS)

Measured 2027-01-02 on the same container, nothing else running, every test program run (no earlier pass kept):
**1,185 s in all**: format 12, index 1, lint 34 and browser check 10 (beside the tests), tests 1,146 (build 231 and
run 886), frame budgets 24. The run is bound by the processors: the tests used **3,463 processor-seconds**, which on four
cores is 866 s, and the run took 886. So only less work shortens it; a longer tail or a better order would not. The
coordinator's 1,712 and 2,141 s the same day are this same work on a machine with other sessions building beside it
(`scripts/cargo.sh` logs the load), so **the processor-seconds line the gate prints is the figure to keep, not the clock**.

Where the 3,423 program-seconds go: `sim` 1,912 (56%, 286 programs), `play` 929 (27%, 56), `tell` 201 (6%), `hunt` 113,
`net` 89, `view` 79. 223 of the 486 programs take under a second; 28 take over 30 s. The ten slowest are 32% of all of
it (1,087 s), the twenty slowest 48%, the fifty slowest 71%. If all ten took no time at all the gate would be 272 s
shorter; halving each saves 136 s.

| Program | Seconds | What it is (from its own header) | Read |
| --- | --- | --- | --- |
| `sim shelf` | 241.8 | every mover walks and jumps out across the Shelf's lid: reaches every lure, can get back, no drift crushes a rider (20 tests) | the single longest; it spreads its own work over threads, so its clock is not its processor cost; which of its 20 tests costs most is not measured |
| `sim underfall_seam` | 133.8 | the catch and the seam on a real body: every mover off each lit rest and up each slab (34 tests) | same kind of all-movers flood |
| `play meadow` | 101.2 | the tester sees the Meadow's herds as the renderer will (1 test) | one long scripted walk |
| `sim underfall_hang` | 98.1 | nobody is left hanging by the way back up (3 tests) | walks until a hang is shown, 1,200 frames each |
| `play rig_faults` | 96.3 | "round 12's rig faults (scratch)": 12 tests | its own header says scratch: a candidate to prune or fold, for the play seat |
| `sim heights` | 96.3 | the High Plane's routes, every hop held to its table (16 tests) | all-movers |
| `play intents` | 88.7 | the bot's `go`, `climb`, `fight` intents (14 tests) | scripted walks |
| `sim shelf_run` | 79.8 | the hunter and two quarry on the lid, stepped (14 tests) | stepped world |
| `play seen` | 75.6 | what a creature does to another body, told to a walker (5 tests, 6 cases) | stepped world |
| `tell owner_sheet` | 75.6 | builds the owner's rating sheet once ("about a minute") and checks its shape | a deliverable built inside a test: a candidate to make on demand, for the tell seat |

**Proposals** (mine, not decided; none is done):

1. **Count the gate in processor-seconds** (3,463 today) in the table, with the clock beside it; a budget of 3,600 (about
   15 min on four cores) rather than a number of minutes that depends on who else is building.
2. **The owner of each program in the ten looks once**, at which of its tests costs the time (`cargo test --release -p
   <crate> --test <name> -- --test-threads=1` and the times it prints with `--report-time` on nightly, or by running
   each test alone) and whether the all-movers floods share what they recompute per class. Asked first of `sim shelf`,
   `underfall_seam` and `heights`, which are the same kind of work (1,087 s together with `shelf_run` and `underfall_hang`).
3. **Two candidates are not regression tests by their own headers**: `play rig_faults` ("scratch") and `tell
   owner_sheet` (builds a deliverable). Moving either out of the gate removes a check, so it waits for the
   coordinator and the seat that owns it.
4. The gate already leaves out programs that are byte for byte the same as one that passed (`--changed`), but every
   sim test program links `sim`, so any change to `sim` makes all 286 run again (56%); a way to say which programs
   can be affected by a change would be the largest saving and the largest piece of work. Not examined.
5. The ten-slowest list the gate prints carries no dates; the seat compares it with this table each day the line moves
   (rule 6, [code-health.md](../code-health.md#operational-efficiency)).

## Inside four of the slowest programs (worker's per-test profile, 2027-01-02; release, each test alone)

Almost no repeated work: the time is real single-threaded simulation. `underfall_hang` 79 s is one test walking 15,832 independent
walks of 170 frames, serially over three ranges; `heights` 47 s is one test looping the five movers (a world each, about 9 s);
`shelf_run` 41 s is one test of 5 lines x 20 starts, each a fresh world; `no_traps` 49 and 45 s are two tests each building a
172k-node flood (13 s, computed once per program) and the Novice's jump pass (23 s; `novice_pockets` repeats a subset: under
10 s). **Total CPU seconds cannot come down without changing what is walked or asserted.** Splitting the serial loops into
one test each (a patch was made: hang 75 to 44 s, heights 40 to 23 s, shelf_run 49 to 31 s wall alone) shortens a lone
run but not a gate, which already has all four cores busy, and renames tests that documents cite; **not applied.** `shelf` and
`underfall_seam` were profiled by a second worker: see below when it lands.

## Versions that decide a build (the owner, 2027-01-02: pin them and move them seldom, "I don't want this to turn into a recurring hidden cost")

Every version that changes what is compiled, or how long a fresh machine takes, and where it is held. **NOT PINNED** is a fault
in this table. A test (`scripts/check-pins.py`, in the gate) fails if the compiler channel is not an exact version or a script
runs a building `cargo` without `--locked` (`scripts/cargo.sh` adds it itself; an out-of-sync manifest was measured rewriting
`Cargo.lock` without it).

| What | Value | Where it is held | In the library cache's key |
| --- | --- | --- | --- |
| The compiler | `1.100.1`, with rustfmt, clippy and the wasm32 target | `rust-toolchain.toml`, exact | yes (`rustc -vV`) |
| Third-party libraries | every version in `Cargo.lock` | `Cargo.lock`; every cargo call is `--locked` | yes |
| Our crates' features of them | `crates/*/Cargo.toml` | the files | yes |
| Profiles | `[profile.*]` in the root `Cargo.toml` | the file | yes |
| `RUSTFLAGS`, `.cargo/config.toml` | none set; the linker is the compiler's own lld | nothing to pin; the key reads them | yes |
| `wasm-bindgen-cli` | the version of the `wasm-bindgen` crate in `Cargo.lock` | `setup-tools.sh` reads the lock | follows the lock |
| System libraries the sys-crates compile against | ALSA headers (`libasound2-dev`) and what the build scripts find | NOT PINNED: apt installs the image's current one | yes, the installed ALSA version (so a drift is a miss) |
| `zstd`, `xz`, `tar` | the image's; `zstd` is not in the image and is installed by apt | NOT PINNED, does not change the compiled libraries | no |
| Playwright and its Chromium | `playwright` 1.63.0 from npm, Chromium 1243 | `PLAYWRIGHT_VERSION` in `setup-tools.sh` (exact; a different installed one warns) | no (tests, not builds) |
| Node | 22.24.0 | the image's; NOT PINNED, recorded here (a change shows as a failed page test) | no |
| Xvfb, Mesa lavapipe, ImageMagick | the image's (apt) | NOT PINNED | no |
| Blender as `bpy` | `5.2.2` | `BPY_VERSION` in `setup-tools.sh` | no |
| mosquitto | the image's | NOT PINNED | no |
| The container image | not ours | Anthropic's environment; a new image can change any of the above | a new compiler or library shows in the key |

**The rule** (owner's words above): the compiler, the lock's versions and these tools move only in a commit of their own, with a
reason stated, that republishes the library cache in the same change and reports what it cost; not more than about once a
quarter without the owner's word. A cache miss on the line's head is reported like a build alert, with the reason
(`CACHE MISS: rustc 1.100.1 -> 1.101.0`): `scripts/libs-pack.sh unpack` prints it.

## `camera::eye_under` made cheaper, same answers (2027-01-02, offered as its own commit)

The cost is the simulation's too: every call (ten places in `aim.rs`, once per aiming ability) marches the arm let out of the head
when looking up, about 13 `in_the_ground` tests a call. The patch (`crates/sim/src/camera.rs`, `arena/mod.rs`) decides the floor test
without the box scan where the land alone settles it, bounds the solids query in height, tests a ceiling candidate before
`hangs_from`, and skips re-testing a point already found clear. Equivalence was asserted against the old formula on 20M calls
of `underfall_seam`; the whole gate ran with it (only the manual's listing failed, for new scripts, since fixed). `the_way_back_goes_round_every_stone` 44.7 to 35.5 s (about 20%). **Not done, the larger win:**
`over_body` is the same for all eight looks in a frame and every aim call of that frame; sharing it needs a per-frame value passed
in, which changes the signatures in `aim.rs`.

## The play tests: where 929 s go (worker's profile, 2027-01-02)

The cold start is about 1.8 s a program (about 100 s over 55 programs), not the waste. **The waste is the per-frame picture for
the "on the way:" text** (`Session` has `passing` on): `meadow` makes about 800 `raw w 1` calls at about 35 ms of drawing each, and
no test that does not assert on that text reads it. Turning it off in seven programs saves about 90 s of CPU with every result
identical (meadow's world checksum `eba3d8fb61fef569` before and after). Merging all 54 play programs into one binary saved 12%
of CPU but exposed a test that fails when run beside the others (`morph_egg::a_trophy_is_eaten_at_once_and_again_and_no_egg_is_in_the_pack`):
shared process state worth understanding before anyone retries.

## Results under load are not results (2027-01-02)

The page test passes on an idle machine. On the coordinator's, with `test-all.py -p play -p tell` using all four cores
beside it, two steps failed: the front menu finished every way in and then hit its own 18 minute limit; two tabs never
met. So `web-smoke.sh` reads the load before its build, doubles its patience limits (`WEB_PATIENCE=2`) when it is high and
says `MACHINE BUSY` at the start and in its last lines; the front menu's limit is now let go of when the step ends. **A
failure printed with MACHINE BUSY is not a result: run it again when the machine is idle.** Do not run a cargo test beside it.

## Not done because it was measured not to help

A shared browser profile, a smaller window: see above.

## Not verified

The lanes have been run twice end to end (quick form and full form) on one machine, both exit 0. Not run: a failing
step in a lane (the lane's log is printed and the run exits 1 by reading, not by a test), and a machine with less
than 15 GB (the lane count follows memory by reading `/proc/meminfo`, not run on a smaller one).
