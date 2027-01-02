# Plan: operational efficiency, cold, in 20 minutes (10 of them the build)

**Owner, 2027-01-02** (verbatim in [code-health.md](../../context/code-health.md#operational-efficiency)): no single block
of waiting over 20 minutes; a completely cold build of everything we run at most 10; cold build plus every full check at
most 20, on a four-core machine with no graphics card. "Operational efficiency" means everything regularly run, not only
the gate and the page test. Status: PLAN, DRAFT 2027-01-02, for the coordinator. Measurements here are from one
four-core, 15.7 GB container and are labelled; estimates are labelled ESTIMATE.

## 1. The budget today, cold (measured unless marked)

| Piece | Cold time | Work (unit-seconds, 4 cores give 1 s of wall for 4) | Note |
| --- | --- | --- | --- |
| native test build, `cargo test --release --workspace --no-run` | **735 s** | 2,707: libraries we do not write 1,647 (61%), ours 1,060 | `cargo --timings`; peak memory 4.9 GB (not near the machine's 15.7) |
| ... with libraries at opt-level 1 | 694 s | 2,546 | only 6% better: the cost is front-end compile, not optimisation. **Rejected** |
| game binary, release (pictures, launchers) | 195 s on top, warm libraries | | shares the libraries above |
| lint (`clippy --workspace --all-targets`) | 219 s on top | | beside the tests in the gate |
| page build, quick profile | 449 s | | cold wasm libraries; bevy is compiled again for wasm, nothing is shared with native |
| page build, published profile | 843 s cold, 538 s incremental | | whole-program link |
| gate tests, run | 886 s | 3,463 processor-seconds | bound by processors; ten programs hold 32% |
| frame budgets | 24 s | | |
| page steps, three lanes, menu and diagnosis undrawn | 674 s | | longest lane: the front menu |

Cold everything one after another today: 735 + 843 (page build) + 886 + 24 + 674, about **53 minutes**, with lint and the
browser type-check overlapping. Against 20 that is a cut of 2.6 times, and against the build's 10 (735 + 843 = 26 minutes)
2.6 times as well.

## 2. What is and is not reachable on this machine (plainly)

- **Not reachable by settings.** Four cores give 240 s of work a minute. The native libraries alone are 1,647
  unit-seconds (7 min at perfect packing), our crates 1,060 (4.4 min), and the page's libraries are a second, separate
  set of about the same size. Perfect packing of the builds is over 20 minutes; no linker or flag closes that. Measured:
  cheaper optimisation of libraries saves 6%. The linker is already lld on this compiler, and a release build has no
  debug information, so those two levers are not available to us here.
- **Reachable only by doing less work**, and there are three ways, each with a cost:
  1. **Libraries we do not write come from somewhere other than compiling them** (a cache of the compiled libraries, keyed by
     `Cargo.lock` and the compiler). Cold would then be ours alone: about 1,060 native unit-seconds, 265 s. **This is what
     `scripts/warm.sh` already does, as a background step before anyone waits.** Whether "cold" may count it is the
     owner's call, not ours: **QUESTION FOR THE OWNER**, below.
  2. **Fewer whole builds.** One page build instead of two (the quick profile for the test page, the published profile only
     where it is published), and one native profile for the tests, the pictures and the launchers. Saves 449 to 843 s.
  3. **Tests that do less for the same protection** (section 4).
- **Sizes:** if (1) is allowed, cold build is about 5 minutes and the rest of the 20 is tests; if not, the cold build cannot
  be 10 minutes on four cores with this dependency set, and the honest target is the smallest one we can reach (section 3).

## 3. Levers for the cold build, in order of value

| Lever | Expected saving | Risk | State |
| --- | --- | --- | --- |
| Libraries from a cache keyed by `Cargo.lock` | 1,647 of 2,707 native unit-seconds; about 7 minutes wall for native, and the page's libraries too | the owner said from scratch | NEEDS THE OWNER |
| Build the test page with the quick profile always (`--quick`, 449 s cold, 229 s warm); the published profile only in the workflow that publishes | 400 s cold | the quick page is a third larger and slower; what only the published profile shows is its size and its whole-program link, which `build-game.sh` already validates | PROPOSED |
| `game`'s own unit-test binary is the longest single unit (238 s, and the last to start): build it as a library target so it overlaps, or move its tests next to what they test | up to 238 s off the critical path (about 60 s of wall: the rest is packed) | moving tests | ESTIMATE, NOT TRIED |
| 286 `sim` test programs each link `sim` (about 330 unit-seconds beyond the library): merge them into a few programs | ESTIMATE 150 to 200 unit-seconds, 40 to 50 s wall | loses a test's isolation and its name in `--only` | ESTIMATE, NOT TRIED, low value |
| One native profile for tests, pictures and launchers | 195 s (game binary) shares, already true for libraries | none found | already so |
| Libraries at opt-level 1 | 6% | slower pictures and budgets | REJECTED, measured |

## 4. Levers for the tests (3,463 processor-seconds today; about 866 s on four cores)

To fit in 20 minutes with a 5 to 10 minute build, the tests get at most 10 minutes, about 2,400 processor-seconds: **a cut
of 30%**. The ten slowest programs hold 1,087 of 3,423 program-seconds, the fifty slowest 71%:
[check-times.md](../../context/operations/check-times.md). The coordinator's machine, with other sessions beside it, ran
6,368 to 8,031 processor-seconds the same day: the same work costs more when the machine is shared, so the figure to hold is
processor-seconds on an otherwise idle machine, and the wall clock follows.

1. **Profile the ten** (the first job of the two workers): which tests inside `sim shelf` (20), `underfall_seam` (34),
   `underfall_hang`, `heights`, `shelf_run`, `no_traps` cost the time, and which recompute a walk or a flood the others
   also compute. Most are "every mover, every place" floods; one shared flood per class and place computed once per
   program, not per test, is the likely saving. ESTIMATE 30 to 40% of those programs = 330 to 430 s of 3,463 (10 to 12%).
2. **`tell owner_sheet`** (builds the owner's rating sheet; 76 to 218 s) is out of the gate, approved by the coordinator
   2027-01-02: `#[ignore]`, run by `scripts/on-demand.sh`. **`play rig_faults` is NOT moved**: its header said "scratch" (rewritten 2027-01-02 to say what it guards), but
   its tests are cited as the guard of real rules (a climb goes on past its landmark's height, a bot in deep water swims
   out first: `docs/world/climb25`, `ease12`, `climb27`), so it is a regression test and moving it removes a check; returned
   to the coordinator.
3. **Fewer runs of the same long simulation:** to be found by (1) and by running the fifty slowest with a per-test clock.
   The sum of what (1) and (2) can give is short of 30%; the rest has to come from (3) in the list below.
4. **Tests built less:** the `game (bin game)` unit program is 147 to 39 s to run and 238 s to build (section 3).
5. **A killed gate is noticed** (BUILT, this branch): the gate writes a note with its start and a due time (one and a half
   times the last gate) and `./scripts/gate.sh --state` says running, or KILLED before it ended. On the restarts of the
   Underfall lead's machine, twice, in the build stage: the cold native test build peaks at 4.9 GB used here (sampled every
   5 s) on a 15.7 GB machine, so it is not this build alone on this kind of machine. Asked of that lead: memory, and
   whether another cargo ran. A cap is `CARGO_BUILD_JOBS`; not needed on the evidence here.

## 5. Levers for the page test (drawn: 37 min; with the menu and diagnosis undrawn: 20 min, 538 build + 674 steps)

- BUILT: the test runs in its own worktree on a commit, in three lanes, with the menu and diagnosis undrawn by default.
- Next: the front menu is the longest lane at 674 s (289 s undrawn); its four ways in, one after another in one page, are the
  property it protects. **Undrawn in the full form would cut the run to about 6 minutes of steps**, at the cost of the drawn
  first frame of each world; what each drawn step has caught before (from the steps' own comments): the plain page: the town
  in shade, because a browser dropped the sun (2026-12-26), silence until a click (2026-12-23), a timeout that called a good
  page broken (2026-12-24); the painted look: a shader a browser refused took the page down (2026-12-24, `wash.wgsl`); the
  front menu: a screenshot that never came back, memory that killed the tab at 5.5 GB (2026-12-28). A world's first drawn
  frame is where the last two live. **The coordinator takes this one to the owner with this plan.**
- A page load costs 100 to 190 s on the coordinator's machine and 80 s here before anything is tested; it is latency (one frame
  a second), not processors, so lanes take it off the clock. One page and one browser across steps would save the loads
  but the steps test different entry points (a bare address, a fight, a room, a look), so that is not proposed.

## 6. Everything else regularly run (reported by the leads 2027-01-02; their machines are shared and mostly warm, so these are not cold figures)

| What | Who, how often | Time today |
| --- | --- | --- |
| the gate, `GATE_PLAY=1` | every lead, once per change, 3 to 5 a day each | 400 to 1,075 s (Fights); 695 to 781 s full, 210 to 219 cached (Camp); 1,421 s (Underfall); 1,185 s idle here; 2,141 to 2,704 s on the coordinator's shared machine |
| `test-all.py -p sim` (whole sim suite) | Fights, before the gate, so twice | 390 to 520 s; the gate then runs it again |
| `--only <a dozen programs>` | Underfall, the inner loop | 1 to 3 min plus a 50 to 160 s build |
| `cargo test -p game --bin game` | Underfall | 5 to 11 min cold (a BUILD ALERT at 11.4) |
| `game-bin.sh` (pictures), release | Camp, Fights, Underfall | 1 m 49 s to 5 min after an edit; cold libraries add up to 25 min |
| a picture or film run (Xvfb, software Vulkan) | Camp, Fights | 10 to 60 s a picture; 3 to 10 min for 81 frames; a whole picture task 10 to 25 min |
| bred-creature pilots (`bredfight`, 8 seeds x 4 skills) | Fights, per change | 5 to 6 min; crossing tables 4 to 5 min |
| `cargo check -p game -p sound -p look` | Underfall | 3 m 16 s cold, 20 s warm |
| `cargo test -p play -p tell -p eye` | Evidence | 4 to 7 min |
| `cargo build -p play -p tell` | Evidence | 10 to 60 s warm; cold not measured |
| a blind walk | Evidence, 2 to 4 times a day | 100 to 460 s, almost all of it the tester's thinking, not the machine |
| `warm.sh` (a fresh container's libraries) | every new container, in the background | about 25 min (Fights), 40 min here |
| `fmt` 8 to 12 s, `check-context.py` 1 s, `components.py check` under 1 s | everybody | fine |

Not timed by anyone: `camcheck`, `critcheck`, `fightspace`, `frametable`, the art rebuild, `advancement-film.sh`, `places.sh`.
Camp will time game-bin, places and the film. **What waits longest, by the leads' own words: the gate, then `game-bin` after
an edit, then the play/tell suite; every one of them also waits for the single cargo turn when two sessions build.**

**Restarts under the gate's build (Underfall, twice on 2027-01-02, 13:36 and 15:11 UTC):** both froze at "test-all: progress
240 s, building test programs", the second with nothing else running. No kernel log survives. The cold native build peaks at
4.9 GB used here (sampled every 5 s) with four jobs on 15.7 GB, so this build alone has not been seen to run a machine out;
the lead's guess (four rustc of the big test programs at 1 to 2 GB each beside the page cache) is not confirmed. A killed gate
is now noticed (`./scripts/gate.sh --state`); a cap, `CARGO_BUILD_JOBS=3`, is the cheapest thing to try if it happens again.

## 7. Question for the owner, and the order of work

**Question:** may the compiled third-party libraries (pinned by `Cargo.lock`, built by the same compiler) come from a
cache that a fresh container downloads, for the purpose of the 10 minute cold build? Without it the cold build on four
cores is about 26 minutes (735 + 843) and can be brought to about 15 by the levers above; with it, about 5 to 6.

**Order:** (1) profile the ten slowest programs and the game test binary (two workers, measurement only); (2) take the page
test's quick-profile and front-menu questions and this owner question to the owner; (3) apply what is measured to be
worth it, each with its number in [code-health.md](../../context/code-health.md); (4) re-measure cold, end to end, on a fresh
container, and write the true figure.

## 8. The library cache: measured and proved (2027-01-02; nothing published)

The owner's answer is in [code-health.md](../../context/code-health.md#operational-efficiency): precompiled libraries are
fine "as long as it's reasonably done", in a way I (the lead) choose. `scripts/libs-pack.sh` packs the compiled
registry-package units (`build/<package>/<hash>/`, what `seed-target.sh` moves between worktrees) into one archive per set, keyed by
a hash of `Cargo.lock`, every `Cargo.toml`, the exact compiler, the root profiles, RUSTFLAGS and the set's name; `unpack` takes
only an archive with this checkout's key (otherwise exit 3: compile instead); `warm.sh` does it first when `WARM_LIBS=<dir>`.
Cargo itself refuses any unit whose inputs differ, so a wrong archive costs a compile and never links a stale library.

| Set | Raw | zstd -3 (pack, unpack) | zstd -19 (pack) |
| --- | --- | --- | --- |
| native release (tests, pictures) | 1,676 MB, 388 packages | 399 MB (11 s, 2 to 3 s) | 268 MB (276 s) |
| page, quick profile | 927 MB, 303 | 233 MB (6 s, 2 s) | 150 MB (136 s) |
| page, published profile | 1,135 MB, 303 | 280 MB (8 s, 2 s) | not measured |
| the build machine's half of each page set (build scripts, macros) | 236 MB each, 102 | 56 MB each | not measured |

Everything at -3 is 1.07 GB; a release file holds 2 GB and GitHub takes no file over 2 GiB, so each set is one file. **A git
submodule is recommended against** (every version of a multi-GB binary stays in history for ever; a file over 100 MB needs LFS):
release files, or the cloud environment's own setup script, are the cheaper ways.

**Proof (fresh worktree at a different path, empty `target/`, archives unpacked, plain cargo):**
- native test build: **288 s** and 16 crates compiled (ours only), against 735 s and 691 cold. Under the 10 minute target by itself.
- page, quick profile: **195 s** and 12 crates compiled, against 449 s cold. (A first try compiled 240 crates and took 409 s:
  a cross build also runs build scripts and macros on the build machine, under `target/<profile>`, and those were not in the
  set; they are now, as the two `-host` sets.)
- So **every cold build of what the tests and the page test need is 288 + 195 = 483 s, 8 minutes**, with the archives in hand;
  the published-profile page and the release game binary for pictures are not in that figure.

**What it leaves over the 20 minutes:** builds 8, then the gate's tests (886 s, 3,463 processor-seconds) and the page test's
steps (674 s). One after another that is 8 + 15 + 11 = 34 minutes. The page lanes wait on the software renderer and the tests
use the processors, so running both at once is the next experiment, but a loaded machine fails the page test (see
[check-times.md](../../context/operations/check-times.md)), so it is not assumed.

**Inside `sim shelf` and `underfall_seam` (worker's per-test profile):** `shelf`'s one big test is 157 of its 207 s: five movers
each flood jumps over about 107k nodes (29 to 49 s each); nothing is shared between classes, so it is real work. In
`underfall_seam`, `the_way_back_goes_round_every_stone` is 41 s, of which **25.6 s is eight `camera::eye_under` calls per
falling frame**: the only lever found that cuts CPU and not just wall time, and it is in `camera.rs` (engine code: the
engine seat's call, not changed here).

## 9. The ten slowest test programs, for the owner: what each walks, what it protects, what the options cost

Times are the gate's on an idle four-core machine (2027-01-02, 3,463 processor-seconds in all); "per test" is from a worker's
profile, each test alone. **None has repeated work to remove** (sections 4 and 8): their time is real simulation. So the only ways
to spend less are to run less of the same, or less often.

| Program (s) | What it walks | What it protects | Where the time is |
| --- | --- | --- | --- |
| `sim shelf` (242) | five movers, each a jump flood over about 107k nodes of the Shelf's lid (29 to 49 s each), after one 19 s walking flood | every mover reaches every lure from the exit and can get back: the lid traps nobody; no drift crushes a rider | one test, 157 s |
| `sim underfall_seam` (134) | every mover off each lit rest and up each slab, 16 directions, falling frame by frame | the catch and the seam carry a real body; the way back costs seconds and no health | 41 s in one test, 26 s of it eight `camera::eye_under` calls a frame |
| `play meadow` (101) | one scripted walk through the Meadow's herds | the tester sees the herds as the renderer will | one test |
| `sim underfall_hang` (98) | 15,832 independent walks of 170 frames over three ranges of heaps | nobody is left hanging by the way back up | one test, 79 s |
| `play rig_faults` (96) | 12 scripted tester sessions | the bot swims out of deep water, a climb goes past its landmark, a roof hole is refused | spread |
| `sim heights` (96) | five movers, a fresh world each, over every plain hop and gully of the High Plane | each hop is inside every mover's jump and the tool hops need the tools | one test, 47 s |
| `play intents` (89) | 14 scripted sessions of `go`, `climb`, `fight` | the tester's intents arrive dry, refuse plainly, and kick out with a reason | spread |
| `sim shelf_run` (80) | 5 lines x 20 starts, each a fresh world stepped | the hunter and its quarry on the lid never pop, keep off what they must | one test, 41 s |
| `play seen` (76) | 6 cases of a creature's take told to a walker | what the screen shows of a creature reaching another body | spread |
| `tell owner_sheet` (76) | builds the owner's rating sheet | nothing (now out of the gate) | one test |

Together about 1,087 s of 3,423. Options for the five exhaustive walks (`shelf`, `underfall_seam`, `underfall_hang`, `heights`,
`no_traps`, about 710 s, 21%):

- **(a) As now.** No protection lost. Gate 15 minutes of tests.
- **(b) Run the exhaustive form only when what it reads changed**, else record the last result. Today's `--changed` is by program
  file byte for byte (`scripts/test-all.py`), and every sim test program links `sim`, so *any* change to `sim` reruns all 286.
  A finer key would be a per-program list of the sim modules it depends on. The walks depend on the land, the movement rules, the
  state step and the camera: in practice most of `sim`, so a list short enough to help is a list that can be wrong, and a
  wrong list skips a test silently. **Protection lost if the list is right: none; if wrong: a regression passes the gate.**
  I would not do this without a way to keep the list true by machine (cargo's dependency information lists crates, not modules).
- **(c) A fixed deterministic sample in the gate** (say a quarter of the starts, chosen by a fixed pattern), **the exhaustive form
  before main and on demand.** Saves about 530 s of 3,463 processor-seconds (15%). **Protection lost in the gate:** a trap or a
  hang in the unsampled starts is found at main, not at the change that made it; that is the cost, and it is bounded by how often
  main is taken.
- **(d) Make the camera cheaper** (`eye_under`, 26 s of `underfall_seam`'s 41 s test): protects everything, costs only engine
  work, and also speeds the game; measured share is small (about 26 of 3,463).

**My choice:** (a) for everything except these five, (c) for these five once the owner agrees that "exhaustive before main" is a
check that actually runs (the page test is the model: `--full` before main), and (d) as ordinary engine work. Neither (b) nor (c)
gets the gate to 2,400 processor-seconds alone: the five are 710 and (c) returns about 530. The rest has to be fewer cores
wasted (no test beside the page test), and a cut in `play` (27%), not yet profiled.

**Publishing, 2027-01-02:** a session was refused creating the release (HTTP 403, "not permitted for this session type"); nothing was
created. The owner chooses; one option, drafted and not committed into `.github`, is [build-cache-workflow.md](build-cache-workflow.md).
The archives' key now uses the ALSA headers' upstream version (1.2.11), so a distribution patch does not make a miss.
