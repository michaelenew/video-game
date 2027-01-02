# Build budget

## 2027-01-02: a pinned toolchain that is an empty folder (fresh container)

Seen: in a fresh cloud container `~/.rustup/toolchains/1.100.1-x86_64-unknown-linux-gnu` existed but held nothing (the
install the pin asks for had not happened), so every `cargo` call, `scripts/warm.sh` included, failed with
`the 'cargo' binary ... is not applicable to the '1.100.1-x86_64-unknown-linux-gnu' toolchain`, and the warm log said FAILED for each step.
The installed `stable` toolchain was the same 1.100.1. What works, with the pin left alone:
`export RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu` before `./scripts/cargo.sh ...` (`play` and `tell` built in 49 s). Check first with
`rustup toolchain list` and `ls ~/.rustup/toolchains/*/bin`. `scripts/cargo.sh` could detect it (run `cargo --version` once and, on that
error, print this paragraph's command instead of failing deep in a build); it does not today. Found by the evidence lead.

## 2026-12-24: the land's height, a quarter fewer instructions

`Land::work_out_with`, the same answers. The nearest point of a way's piece was
found by the prune and again by the measure; and each cell of the index now keeps
how low its ground can be (no embankment under that is looked for) and whether any
rim there asks after the lowest trodden way. Instructions in the function, over
points recorded from real runs: 25% fewer on `no_traps`'s, 22% fewer on `shelf`'s.

The clock says less. Processor-seconds, old program and new in turn, twice, on a
busy machine: `no_traps` 101.7, 100.1 before and 73.7, 88.4 after; `heights` 35.0,
44.9 and 39.5, 33.6 (no answer); `shelf` 100.9, 100.6 and 105.7, 105.5 (no gain,
not explained).

**Tried and left out**: each cell's pieces sorted lowest first (3% fewer
instructions, about twice the time to index the land); cells of 4 m (the index
took about 50 ms a land, against about 8); leaving out water no higher than what
is already there (under 1% without the sort); pruning a piece the point stands on
(more instructions, not fewer).

## 2026-12-24: what a cold build was made of

The leads' cold browser check had reached 1,060 s and a cold test build 14.5 minutes.

- **Every library that only runs while building was compiled at full strength**, so
  that one build script could draw the brush strokes quickly: 972 of the 1,389 unit-seconds
  of a cold browser check. Now only the painter is (`crates/strokes`, the same file as
  `look::strokes`, and the picture writer). A cold browser check: 736 processor-seconds
  before, 315 after, the drawing included; 374 s to 186 s by the clock, both with other
  work on the machine. A warm one is unchanged (3 s after touching `view`).
- **The strokes were drawn again at every commit**, 27 s, in each of the gate's three
  builds: the script also stamps the commit, and cargo runs a script whole. The sheet is
  kept in `target/strokes-<hash>.png` now, by what draws it.
- **The simulation was compiled twice more a gate**, because that script rested on `look`,
  which rests on `sim`.
- **One word too many compiled half the engine twice.** A test asked for the font
  reader with its default features, the game without; cargo takes those for two libraries,
  and builds everything above them twice. `scripts/one-build.sh`, in the gate, fails on it.
- **`warm.sh` judged the main checkout**, which stays at the commit a container opened
  on, so it said `warm` to a line whose libraries had changed. It judges the checkout it is
  run from. After merging a line that touches a Cargo.toml, run it in the worktree.
- **Two at once is slower than two in turn**: a gate beside a helper that was building took
  1,640 s, the next one alone 537 (with its tests already built).

**What an everyday gate still is**: 740 s after a change to the simulation, 210 building and
504 running, no better than before. A test build on its own is 517 unit-seconds: the simulation
48 and its own tests 31, first and with everything waiting on them; the 226 programs of
`sim/tests` 181, under a second each; the game's 57. Putting those programs together into a
few would save some 30 s by the clock and move everybody's files.

**Tried, no gain outside the noise** (three slow programs, twice each): compiling for this
processor's own instructions (`x86-64-v3`), and `sim` in four pieces rather than sixteen.

## 2026-12-24: where the tests' time goes, function by function

A sampling profiler hung on the test programs (a `SIGPROF` handler that keeps
the stack, preloaded) said what each was really doing. Processor-seconds, old
program and new run one after the other, on a machine that was also building:

| Program | Before | After | Why |
| --- | --- | --- | --- |
| `sim underfall_reach` | 42 | 4 | `envelope::lands` built an arena and resolved a body on every frame of a jump, touching or not, for every gap from the near end |
| `play seen` | 86 | 48 | a whole body built to say how big a creature is; an eye found again for every point of one look |
| `sim underfall_catch` | 54 | 25 | the Brackenmaw on its loop |
| `sim no_pops` | 44 | 25 | the same eye, found again for every creature |
| `sim schools`, `sim breed` | 27, 25 | 20, 18 | a part's frame worked out at every question about it |
| `sim underfall_water` | 25 | 18 | the lake swept three times; the Brackenmaw |
| `play intents`, `morph`, `rig_faults` | 71, 46, 54 | 64, 36, 45 | the frames two legs of a walk share are played once |

**What did not pay**: a square root by multiplications (slower than the three
divisions it saved); leaving the Brackenmaw out of `underfall_course` and
`fall_way` (no change); and measuring fewer of the ways at each point of the
land, which is right to the bit and has not shown a gain outside the noise in
`no_traps`, whose time is still the land's height, two thirds of it.

## 2026-12-23: a creature nobody asked about

The full run had grown to about 720 s. Two of the longest programs were paying
for a Brackenmaw: it traced a sight line to all eight seats every frame, six of
them empty and a kilometre down (now only on the frames it looks, and only to
the living: 28 to 16 us a frame, in the game too); and three tests that drop
bodies off cliffs had one walking its loop out of sight. **A test that steps a
world a million times should ask what else is in it.** Processor-seconds:
`hunt brackenmaw` 46 to under 20, those three 190 to 96, same answers.

The gate alone on the machine: 545 s before, 413 after. Then
`every_stage_of_every_line_grows`, 99 processor-seconds: a line's two ends at
full detail, the stages between on a coarser grid, which is the harder
question, and a test a line. About 25.

## 2026-12-23: two builds of a library, mixed

A warm-up ended "can't find crate for `bevy`" with the file there. `serde_core`
and `thiserror` write source as they build, and their checkout's path goes into
the result: two checkouts' builds of them have one name and do not fit each
other, nor does anything compiled on top. `seed-target.sh` handed over
whatever was missing, so a checkout could end with some of each, and cargo,
going by names and dates, never put it right. Two things now:

- a library is handed over only if nothing it rests on is held by both sides
  and differs;
- `warm.sh` knows that error, throws the misfits away and compiles them again,
  in the background, once.

**A worktree already in that state**: delete its `target/` and build again.

A browser build in a fresh worktree is 14 minutes when nobody on that machine
has built the page yet: the shipped page's libraries have a profile of their
own, and `warm.sh` leaves them out, as few sessions build it. It is paid once a
machine, and given back.

**What `lto = "off"` cost**: it left small functions uncopied, and the
simulation's dearest scene read 1.5 times slower in test builds until the one
that mattered was made cheap (budgets/frame.md). Look there first if a frame
grows and no commit explains it.

## 2026-12-22, evening: a cold build is paid for once

First gates in new worktrees were cold (12 to 32 minutes) because the main
checkout, which they are seeded from, only ever built the play tool. Now a
worktree gives back what it compiles (`seed-target.sh --give`), the browser's
target is covered, and a new container compiles everything once in the
background (`warm.sh`). Outside libraries compiled in a brand-new worktree, by
the game's build, the tests, lint and the browser check: 0, 0, 0, 0. Three
checkouts, one losing two libraries: it compiled 22, the others none.

Two traps, both met: a library file is shared, its date with it, so every
checkout must date its libraries alike or the odd one out goes cold; and
naming some packages rather than the workspace asks for other features
(`test-all.py --timed` compiled 79 libraries for that until it said
`--workspace`).

## 2026-12-22: the round that took 2.3 hours

Four cores, nothing else running.

| What | Before | After |
| --- | --- | --- |
| The merge gate, after a change to the simulation | 67 min | 11.3 min, 3.4 of it compiling |
| The gate, warm | not measured | 10.2 min |
| The full suite's run, once built | 61 min | 7.5 to 8.5 min |
| First test build in a fresh worktree | a cold Bevy, 19 to 29 min | 4.1 min |
| A `game` build in a worktree with nothing changed | 174 s | 1 s |
| A picture's game binary, source unchanged | a build | 0.5 s |
| The Underfall's map from nothing | 12.7 s | 2.0 s |

The gate is bounded by work, not by waiting: about 42 processor-minutes over
four cores. Three things made most of the difference: test programs run side
by side (`scripts/test-all.py`), the Underfall's map is planned six times
faster, and the slowest tests stopped working the same thing out twice.

**What still costs**, in processor-seconds: `game`
`every_stage_of_every_line_grows` 200 (the mesh field is worked out at every
point of a 260-cell grid, near the surface or not: the next thing to fix, and
it is the game's own loading time too), `sim no_traps` 168, `play seen` 123,
`sim underfall_course` 118, `play intents` 108.

**The same day, second turn: still not under ten.** The gate after a
simulation change took 711 s and 800 s (78 of the 800 a rebuild that happens
once). The machine is the reason no better can be claimed: one fixed sum timed
either side of a run took 3.0 to 4.1 s, so runs an hour apart differ by more
than anything saved here. What was saved, in processor-seconds: growing every
stage of every line 200 to 124, with all 154 bodies the same bit for bit at
full detail; the simulation and its tests 318 to 225 to compile, with
`lto = "off"`, the slowest tests running no slower; and a checksum no longer
reads every knob again (72 to 37 us a frame with one taken), which is the
game's own time online. The rest is about 2,000 processor-seconds of tests,
each of them play: on four cores that is over eight minutes before anything
is compiled.

**Seeded, never shared.** Cargo names our crates by their path in the
workspace and judges them by mtime, so two checkouts on one target directory
take each other's builds. A worktree gets hard links to the outside crates and
compiles ours. **cargo-nextest was tried**: it starts a process a test, which
pays for the world's making every time, and takes five minutes to install.

## Before that

Measured on the 4-core development machine. Clean builds were timed on
2026-12-06 and are not re-timed; the incremental and guard timings were taken
2026-12-07.

| Case | Measured | Budget (+25%) |
| --- | --- | --- |
| clean `cargo build -p game` (debug) | 16 min | 20 min |
| clean `cargo build -p sim` | ~1 min 01 s | 1 min 16 s |
| clean `cargo test -p sim --no-run` | ~1 min 14 s | 1 min 33 s |
| incremental sim rebuild, one-line change (range seen 2026-12-06) | 5 s - 39 s | 49 s |
| incremental, comment touched in `moves.rs` (combat), `test -p sim --no-run` | 16 s | 20 s |
| incremental, comment touched in `valley.rs` (world content), same | 17 s | 21 s |
| `scripts/versus-check.sh`, cold (release, first run, builds sim/net/view tests) | 8 min 18 s | 10 min 23 s |
| `scripts/versus-check.sh`, warm (nothing changed) | 30 s | 38 s |

## Reading the numbers

World content shares the `sim` crate with combat, so a world edit recompiles
the whole crate and relinks every test binary: 17 s for `valley.rs` against
16 s for `moves.rs`, i.e. no difference. Every world edit costs a combat-sized
rebuild (about 16 s, up to 39 s in the worst case seen), and the versus guard
after it costs 30 s warm once the release test binaries are relinked.

If the budget above is broken, the remedy is a `world` cargo feature on `sim`
(on by default) so that versus work can build without world content.

## Why one gate takes 488 s and the next 657 (2026-12-23)

Two things, and neither is a test that swings.

- **What there is to build.** 67 to 267 s of a gate is compiling, by how much
  the last merge changed: a 200 s spread on its own.
- **How fast the cores are.** The same built tests, run twice ten minutes
  apart with nothing beside them the second time: 360 s and 419 s. They used
  1325 and 1657 processor-seconds for the same work, a quarter more, and no
  one program made the difference. The host reported only 5 s kept back, so it
  does not own up to it: a container's cores are shared, and run slower when a
  neighbour is busy.

There is nothing to mend in the tests. `test-all.py` now prints the
processor-seconds the tests used, what else ran, and what the host kept back,
so a slow gate says which it was. Two runs are compared by nothing finer than
a quarter.

**The two longest simulation programs, the same day**, in processor-seconds
alone on the machine: `no_traps` about 190 to 83 (plain open ground is read off
a half-metre lattice, not walked; every one of 1,010,682 such walks was also
walked and agreed, and one in 61 still is) and `underfall_course` about 66 to
40 (a body that fell in the lake was stepped for the whole fifteen seconds,
waiting for it to stand). What they ask is the same, but for one report that
failed nothing: `no_traps`' second reading of the Novice's jump is worked out
only with `TRAP_LENGTH=1`.

**`play intents` and `sim breed`** (2026-12-23). Three quarters of what the play
tests cost is the bot rehearsing its walk on copies of the world, and a fifth of
each rehearsed frame was the creatures. One more than 60 m from the body is now
left out of the rehearsal (`play::path::quiet`): all 48 play and eye programs
together went from 604 to 414 processor-seconds, and a tester's `go` thinks for
less time by the same. `sim breed`: 58 to 25. Its two guards built every move
of 5,000 bodies into its motion to ask whether the body fits its caps, which is
known before; they ask `build::fits`, and build one in eight whole to check it.

## The gate leaves out what passed here already (2026-12-24)

A test program that is **the same file, to the byte, as one that passed on this
machine** is not run again (`scripts/test-all.py --changed`, which
`scripts/gate.sh` uses). The compiler makes the same program of the same source
and everything it calls is inside it, so a second run can only say the same.

- **Always run:** a program whose own source opens a file, runs a program, or
  reads the date; one whose environment settings differ; and any program that failed or was never
  seen to pass. Changing any data file in the repository, or the compiler, runs
  everything.
- **What it saves** depends on the change. Anything in `crates/sim/src` changes
  every program that has the simulation in it, so a gate after one saves nearly
  nothing. A gate after a mended test, or a merge of pages or notes, saves
  nearly all of the running.
- **`GATE_ALL=1 ./scripts/gate.sh` runs every one.** The coordinator's own
  merge gate always does. A lead's offer says which it was; the gate's last
  lines give the number left out.

## Build only the programs under test (2026-12-31)

Use `./scripts/test-all.py --workspace --only lip,first_hunt_proof`
after a workspace build. Cargo still selects the workspace's package
features. It links only the named integration tests. A name shared by
several packages selects each of them. An unknown name fails the run.
This matters after a commit, when the game embeds a new build stamp
even if you edited only a test. Keep that stamp for matching players.

At `dc4b7c0fc` a warm full build took 1,990 s and running the required
tests took 4,306 s. With no further edits, comparing Cargo's release
artifacts showed the effect of narrowing the build request.

| Request | Cargo artifacts | Test executables |
| --- | ---: | ---: |
| Full merge gate | 1,066 | 470 |
| Development gate | 1,004 | The same 470 paths |
| Advisory timings | 183 | The same three budget paths |
| The two named tests above | 41 | The same two paths |

The four comparisons rebuilt zero artifacts. The saving comes when
unrelated targets would have been dirty. The developer gate leaves 62
example links (480 MiB here) to the full gate. Clippy still checks all
targets. `GATE_ALL=1 GATE_PLAY=1 ./scripts/gate.sh` retains the entire
build. Use `python3 scripts/tests/runner.py` from the root for a small
offline workspace that exercises selection, cache reuse and failures.

A build or test phase lasting at least a minute reports progress every
minute. Watch gate output or `target/gate-tests.log` for the completed
count and the oldest running programs. Times next to names are elapsed
seconds per program. The separate advisory phase identifies the budget
being timed. The gate's exit status still decides whether a run passed.

## Recovering work after an interruption

The runner replaces its pass file atomically on each minute report
during required tests, and once when they finish. Resume a local run
with the same selection and `--changed` to reuse eligible completed
programs. A program still running at the last report runs again.
The data, environment and executable checks still apply. Both required
clock programs always run when selected, and a full merge gate never
uses saved passes. A failed launch, a worker exception or a nonpositive
worker count must fail the command. Check the final exit status even
when the last progress report lists no failures.

## Three slow programs (2026-12-31)

The full gate at `dc4b7c0fc` identified three long-running test programs.
The follow-up used the same release profile and one Rust test thread per
program. Run `./scripts/test-all.py --workspace --only shelf,underfall_seam,rig_faults,complete`.
Both packages with a Shelf test ran, plus the manual check. All 76 tests
in five programs passed. The build took 16 s and execution took 879 s.

| Program | Full gate, before | Focused run, after | What changed |
| --- | ---: | ---: | --- |
| sim shelf | 1,560 s | 879 s | Stop only when the entire next-step state repeats on frozen terrain and the remaining guards give the same answer. |
| play rig_faults | 871 s | 628 s | Scan both starting points once each. Fork the final picture independently for every verb. |
| sim underfall_seam | 816 s | 637 s | Share the same terrain and four slabs across the body and eight camera views on a single frame. |

The runs had different competition for CPU time. Do not apply these
ratios to a whole gate. Check the work avoided directly.

- Shelf returned the same 21,840 sampled walk and jump outcomes with
  1,078,105 terrain resolutions in place of 1,458,839.
- Two roof surveys replace six, saving 9,608 setup frames. All six
  refusals still check the starting world, memory size and zero movement.
- The first five Underfall catch reports matched over 178,711 frames.
  The revised check passed at all seven rests. Keep moving geometry
  scoped to a frame so a later position cannot leak into an earlier one.

At `4ee34fc4f` all three advisory checks passed. The focused workspace
run of `lip,first_hunt_proof` built in 1 s and passed seven tests in
3 s. An immediate `--changed` repeat reused both programs and spent
1 s building. The offline fixture also rejected a launch failure and
ran the affected program again after its permissions were repaired.
The next combined gate is still needed to measure end-to-end savings.
