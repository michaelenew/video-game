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
2. **Two are not regression tests by their own headers** (`play rig_faults`, "scratch"; `tell owner_sheet`, builds a
   deliverable): 170 s together. Moving them out removes a check: the coordinator's and the owner of each's decision.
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

## 6. Everything else regularly run (to fill in from the other leads; times ask-pending)

`setup-tools.sh` (web about 90 s, desktop ALSA, browser), `warm.sh` (the cold container's libraries, about 40 minutes cold
on this machine, in the background), the session hook, `game-bin.sh` (pictures: 195 s warm), `screenshot.sh`,
`places.sh`, `reel.sh`, `advancement-film.sh`, `profile.sh`, the play rig and `tell`, the fight-space tool, `camcheck`,
`critcheck`, the art rebuild (`art/blender.sh`), `check-context.py` (1 s), `one-build.sh` (2 s), `fmt` (12 s). The four leads
were asked for theirs. Filled in as they answer; the table in [code-health.md](../../context/code-health.md) gets a row each.

## 7. Question for the owner, and the order of work

**Question:** may the compiled third-party libraries (pinned by `Cargo.lock`, built by the same compiler) come from a
cache that a fresh container downloads, for the purpose of the 10 minute cold build? Without it the cold build on four
cores is about 26 minutes (735 + 843) and can be brought to about 15 by the levers above; with it, about 5 to 6.

**Order:** (1) profile the ten slowest programs and the game test binary (two workers, measurement only); (2) take the page
test's quick-profile and front-menu questions and this owner question to the owner; (3) apply what is measured to be
worth it, each with its number in [code-health.md](../../context/code-health.md); (4) re-measure cold, end to end, on a fresh
container, and write the true figure.
