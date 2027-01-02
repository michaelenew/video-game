# Code health: the owner's standard, and where the code falls short of it

The standard is the owner's (2026-12-27), in their words. A change is judged against it like any other rule. The
list of hot spots below is a list of debts: whoever works in one of them leaves it better, and deletes its line when
it is paid.

## The standard

1. **Code isolation comes first.** "The most important code quality metric is code isolation. A change that needs to
   be made in two places will lead to bugs, and a file that is large, intricately connected, or changed frequently is
   a hot spot for issues related to the gaps between modules. Decentralized declaration is important, though I know
   Rust may not let us get all the way there."
2. **The code documents itself, and stale prose is a bug.** "outdated prose will mislead future agents, so to the
   greatest extent possible the code should read as self documenting via good variables, clear function names with
   well defined responsibilities, etc. Any outdated prose needs to be treated as if it were a bug."
3. **Doubly so for the core.** "The standards apply doubly so for core elements of the game, like hit detection,
   collision, etc. There needs to be a 1:1 link between code and concept. We should make sparing and intentional use
   of advanced features like macros to realize this."
4. **An engine under the game.** "The code should be structured as a standalone engine for core elements upon which
   the game elements are built. Warning signs are that files belonging to the engine are modified frequently or for
   changes similar to what has been done before."
5. **No compile warnings.** The owner asked for them to be taken care of (2026-12-27); the gate is to fail on one.

What follows from it, for anyone making a change:

- If your change has to be made in two places, stop: make the one place first (a table, a declaration, a function),
  then make the change there.
- A new kind of thing (a move, a creature, a place, a course, a flag) is declared in one place of its own, not added
  to several central lists. Where the code today makes you edit a central file to add one, that file is a hot spot.
- A comment or document your change makes untrue is fixed in the same commit ([MAINTAINING.md](MAINTAINING.md)).
- If you are editing an engine file (aiming, hit tests, collision, terrain, the snapshot, the camera) for a change
  like one made there before, say so in your report: it is the warning sign the owner named.

## Operational efficiency

**The owner, 2027-01-02, on a cache of compiled third-party libraries for the cold build:** "Precompiled external libs is fine
as long as it's reasonably done. I could spin up a second repo to hold the precompiled modules and we could link by git
submodules, for example. You tell me if there's a better way". **Then: "Publish them as release files on this repository."** **And on versions: "Make sure the compiler version and any
other versions not covered by the lock is pinned and seldom updated. I don't want this to turn into a recurring hidden
cost."** So: the inventory of every version that decides a build, and where each is held, is in
[check-times.md](operations/check-times.md#versions-that-decide-a-build-the-owner-2027-01-02-pin-them-and-move-them-seldom-i-dont-want-this-to-turn-into-a-recurring-hidden-cost);
the compiler, the lock's versions and those tools move only in a commit of their own, stating why, that republishes the
library cache in the same change and reports the cost, about once a quarter at most without the owner's word; `scripts/check-pins.py`
(in the gate) fails on a compiler channel that is not exact or a building `cargo` without `--locked`; a cache miss on the line's
head is reported like a build alert ("CACHE MISS: reason"). What is built and measured: [the plan](../design/plans/operational-efficiency.md).

**The owner's targets, 2027-01-02, verbatim (these replace the proposed targets below where they differ):** "Any single
block of waiting time over 20 minutes is a fault. That means we must build from scratch and run a full test suite in 20
minutes. I do not care how the time is distributed among different checks in that 20 minutes beyond the cold build not
taking more than 10. Note: this is COMPLETELY COLD timing for everything we might ever want to run on the machine you are
on (no graphics card, etc). That means a warm build or targeted run would be much less than 20 minutes, but I know Rust
cold builds can take a while and some rendering stuff might be slower on your machine so I am being extremely generous
with my allowances. Were I running this on my machine I would set targets around 5 minutes all in." And on the name:
"I call it operational efficiency, not build and test, because I mean it to encompass everything that gets regularly run,
and I don't want to miss something with an overly specific term." **So: a completely cold build of everything we run, at
most 10 minutes; cold build plus every full check, at most 20 minutes, on a four-core machine with no graphics card. The
table and the plan ([plans/operational-efficiency.md](../design/plans/operational-efficiency.md)) cover everything
regularly run, not only the gate and the page test.**

"The general standard is someone owns operational efficiency or everyone does. I don't care who does." (2026-12-27;
earlier: a 42 minute check "is not acceptable"; the Underfall "should take a second or two" to load.)

"The page test is a bottleneck. The index should indicate someone is responsible for operationally relevant timings,
such as a test that consistently takes a long time to run. Why is this not being handled? The imperative should be in
the repo to prevent exactly this scenario: waiting on builds and tests instead of working, and consistent maintenance
to prevent loss of efficiency." (2027-01-02, the owner.) Why it was not handled: the seat that owned it was empty, the
table below had no targets, the page test froze the shared line while it ran, and nothing made a check that had become
slow anybody's job.

**The rules, for every agent** (short form in [CLAUDE.md](../../CLAUDE.md), "Nobody waits"):

1. **Nobody waits on a build or a test instead of working.** Start it in the background, do other work, come back when
   it finishes. If no other work exists because the check holds the line, the check is the fault.
2. **A check that freezes shared work is a fault to fix, not a cost to pay.** While a check runs, nobody may be kept
   from committing, merging or offering. A check that cannot stand that is run from its own worktree on the commit it
   names ([the page test's way](#running-the-page-test-without-freezing-the-line)), never in the coordinator's.
3. **Someone owns the times: the engine seat.** The owner may change that. **When nobody is in the seat, the
   coordinator holds it, and says so in its first report of the day.** The seat keeps the table true, brings times
   down, and is where anyone who finds a slow check sends it.
4. **Every check in the table has a measured time, the date and machine it was measured on, a target, and a "last
   looked" date.** A line without all four is a fault in the table. Measure with nothing else running, or say what was.
5. **A check over its target is reported the same turn it is seen**, like a build over ten minutes:
   `CHECK OVER TARGET: <name>, <time> against <target>`, sent to the coordinator (the coordinator to the owner in its next
   report). A target is changed only by the coordinator with the owner's word, and the old one is kept beside the new.
6. **The gate's ten slowest programs are read by someone.** `scripts/test-all.py` prints `slowest programs:` at the end
   of every gate. The seat reads that list each day the line moves and writes the date in the table. Whoever makes a
   program newly appear in it, or a quarter slower than the table says, fixes it or reports it in that change.
7. **A slow step is cut by making it faster, not by weakening it.** No test is skipped, loosened or moved out of the
   gate to make a number smaller. A step may move to a quicker form only when the document says what the quick form no
   longer shows and which run still shows it.

**Owner of the table: the engine seat** ([engine/open-work.md](engine/open-work.md)). **Today (2027-01-02) that seat has
no one in it, so the coordinator holds it, and started an efficiency lead on its branch `claude/check-times`.**

**The times.** TARGETS BELOW ARE PROPOSED by the efficiency lead and are not the owner's until the coordinator confirms
them with the owner. "Last looked" is the last day the seat read the time and what makes it up.

| What | Measured (date, machine) | Proposed target | Last looked |
| --- | --- | --- | --- |
| `./scripts/gate.sh` for an ordinary change | not measured this year | 10 min | never |
| `GATE_PLAY=1 ./scripts/gate.sh` | 1,185 s, 3,463 processor-seconds of tests (2027-01-02, four cores, nothing else running); 1,712 s and 2,141 s the same day on the coordinator's machine, which had other builds beside it; 870 to 1,410 s with `GATE_ALL=1` (2026-12-27) | 20 min, and 3,600 processor-seconds (proposed) | 2027-01-02 |
| the gate's ten slowest programs | 1,087 s of 3,423 (32%); `sim shelf` 242 s the longest: [check-times.md](operations/check-times.md) | none set; each over 100 s is looked at | 2027-01-02 |
| `./scripts/web-smoke.sh --full`, whole, before the lanes | about 70 min (2027-01-02, four cores, no graphics card) | 20 min | 2027-01-02 |
| `./scripts/web-smoke.sh --full` with three lanes | 864 s build + 1,383 s of steps = 37 min (2027-01-02, same kind of machine; the build was cold for that profile) | 20 min; reached only with `WEB_UNDRAWN=menu,diag` (the line below; proposed as the default) | 2027-01-02 |
| `./scripts/web-smoke.sh --full` with three lanes and `WEB_UNDRAWN=menu,diag` | 538 s incremental build + 674 s of steps = 20.2 min (2027-01-02, exit 0) | 20 min | 2027-01-02 |
| page build, published form | 750 s (2027-01-02) | 10 min (the build alert) | 2027-01-02 |
| page step: plain page | 152 s | 60 s | 2027-01-02 |
| page step: replay saved / judged | 138 s / 93 s | 60 s each | 2027-01-02 |
| page step: front menu | 864 s (one step alone), 704 s (beside two others) | 300 s | 2027-01-02 |
| page step: painted look | 156 to 181 s | 60 s | 2027-01-02 |
| page step: two tabs in a room | 238 to 269 s | 120 s | 2027-01-02 |
| page step: two tabs by the menu | 1,306 s drawn, 274 to 303 s undrawn (2027-01-02); the longest lane | 120 s | 2027-01-02 |
| page step: a room that cannot form | 77 s drawn, 24 to 30 s undrawn | 60 s | 2027-01-02 |
| the page's cover lifting, no graphics card | 70 s (2026-12-27) | "a second or two" on a real card; no real-card time exists | 2026-12-27 |
| a cold container's first build | 20 to 30 min (2026-12-27) | 20 min, once per container | 2026-12-27 |

- The game draws about one frame a second in software on these machines, so every page step that waits for frames is
  slow for that reason, and a drawn page waits on the renderer and not on the processors, so steps run side by side
  for free. Where the time goes, step by step, and what each step protects: [check-times.md](operations/check-times.md).
- Known waste, 2027-01-02: the page test froze the line for its whole length (three offers queued behind it) and was run
  three times in a day, for a stale expectation in `crates/web/smoke.mjs`, a race in `front-smoke.mjs` and a 60 minute
  limit. Two leads lost a gate to a full disk on 2026-12-27.

### Running the page test without freezing the line

What "voided by a commit" meant (read from `scripts/web-smoke.sh`, 2027-01-02): the page is built from the checkout as
it stands, and the script's last step compared the page's stamp (`target/web-from.txt`: the commit, and a digest of any
uncommitted change) with `crates/web/build-game.sh --from` now. If HEAD moved or any file changed while it ran, it exited 1
however well the steps went, and the build itself may have read files from two commits. Running it in the coordinator's
own checkout therefore barred every commit there for its length.

**How to run it now (BUILT on `claude/check-times`; run end to end twice, quick and full form, exit 0):**

- `./scripts/web-smoke.sh --full` in a clean checkout tests `HEAD` in a worktree of its own
  (`target/smoke/tree`, one worktree, kept and moved to each commit so its compiled crates are warm). Nothing anyone commits,
  merges or edits in their checkout can touch it, so **the line never waits for it**.
- `./scripts/web-smoke.sh --at <rev> [--full]` tests any commit, whatever is checked out. The script is the asking
  checkout's; the page and the `crates/web/*.mjs` steps are the commit's.
- `./scripts/web-smoke.sh --here` keeps to this checkout as it stands (uncommitted changes included, the quick form by
  default); it must not change meanwhile, and says so if it did.
- Its last lines are `PAGE BUILT FROM`, **`TESTED <full hash>`** (with how many commits the asking checkout is past it:
  information, not a failure), `FORM` and the exit status. An offer quotes the `TESTED` hash.
- One page test at a time on a machine (`target/.paging`; a browser holds 3 to 5.6 GB). A second waits, and says so.
  Each run picks a free port, so two checkouts never collide on 8080.
- The worktree under `target/smoke/` is disk (about its own target directory); `git worktree remove --force target/smoke/tree`
  gives it back (`scripts/clean-targets.sh` lists targets).
- **Steps run in three lanes side by side** (`WEB_LANES`, 1 for the old order; `WEB_UNDRAWN=menu,diag` skips the drawing
  in the steps named): [check-times.md](operations/check-times.md) has the numbers and what each step protects.

## Hot spots (debts; measure before trusting, last measured in the line below)

**QUEUED until after the playtest** (the owner, 2026-12-28: "Queue the refactoring. This is a moment to incur some tech debt. Some of what we built may get scrapped, so let's get it live now and refactor after we get real feedback"). The list below is a measurement, not a plan to start.

Measured 2026-12-28 on the line at 24ac560fe plus the engine branch: `wc -l` over `git ls-files '*.rs'`, and
`git log --no-merges -300 --name-only` (the last 300 non-merge commits that touched code or documents, from every
lead's branch). Re-run both to refresh; a line is deleted when its debt is paid.

**Largest files (lines).** `crates/sim/src/state.rs` 22,870 (the `World`, every player step, every effect: 330
functions); `crates/game/src/main.rs` 11,475 (178 functions and 126 registrations in one app); `sim/src/tuning.rs`
8,014 and `sim/src/tuned.rs` 4,322 (knob accessors and baked values); `view/src/baked.rs` 5,923 and
`anim/src/clips/champion.rs` 4,995 (generated or baked, not hot); `sim/src/aim.rs` 4,160; `game/src/introfilm.rs`
3,978; `sim/src/arena/mod.rs` 3,841; `sim/src/oven.rs` 3,803; `sim/src/monster.rs` 3,741.

**Changed most (of the last 300 non-merge commits).** `sim/src/targetcourses.rs` 44; `game/src/main.rs` 24;
`sim/src/state.rs` 23; `manual/src/lib.rs` 19; `sim/src/tuned.rs` 17; `hunt/src/course.rs` 16; `sim/src/targets.rs`
15; `sim/src/oven.rs` 13; `hunt/src/course_plans.rs` 12; `game/src/stream.rs` 12; `game/src/course_hud.rs` 11;
`sim/src/tuning.rs` 11; `aim.rs` 6; `camera.rs` 8 (of 300 including merges). Counting merges as well, `main.rs` is in
every one of the last 300 commits and `state.rs` in 242.

**Engine files changed most, and the repeated reason.**

| File | Changes | Repeated reason | What a split would take |
| --- | --- | --- | --- |
| `sim/src/state.rs` | 23 | each new ability, effect or course rule adds a function or a field here (7 of the 23 also touched `main.rs`, 7 `oven`/`tuned`) | One module per class's moves (the `state/lasting/` split is the start), and the step loop leaving a thin core: weeks, because the snapshot, the field list (`state/fields.rs`) and `shift` all name every field |
| `sim/src/oven.rs` + `tuning.rs` + `tuned.rs` | 13 / 11 / 17 | every new knob is edited in all three (oven 13 of 13 with `tuned.rs`, 11 of 13 with `tuning.rs`) | One declaration that produces the accessor and the baked slot (a macro, as the owner allows sparingly) so a knob is one line |
| `sim/src/aim.rs` | 6 | a function per new ability, always for the same reason ("where does this one go") | Already one place on purpose; the cost is its size, so split by line-of-effect kind into modules under `aim/` keeping `one_aim.rs` true |
| `sim/src/camera.rs` | 8 | looking up, water, slopes, plates: each a new exception to the same sphere | A table of "what the floor, water and plates ask of the eye" instead of inline cases |
| `sim/src/arena/mod.rs` | 60 of 300 incl. merges | a new place or box rule | `Terrain` queries separate from the table of places |

**Where adding one thing means editing several central files** (co-change among the last 300 non-merge commits):

- **A knob:** `oven.rs`, `tuning.rs`, `tuned.rs`, then `bake_tuning` (11 to 13 of 13 commits touch all of them).
- **A flag or environment variable:** the code in `game/src/main.rs` and a line in `manual/src/lib.rs` (10 of the 19
  manual edits came with `main.rs`).
- **A course:** `sim/src/targetcourses.rs` (44 commits) with `sim/src/targets.rs` (13), `hunt/src/course_plans.rs`
  (12) and the class's plan (`course_plans/champion.rs`, 9), `hunt/src/course.rs` (10), `game/src/course_hud.rs`
  (7) and `sim/tests/targets.rs` (8): a course is declared in one table but its plan, its hints, its hud and its
  test live in five other files.
- **A system in the game:** a function in a module plus its registration in `main.rs`'s one app builder (126
  registrations, 178 functions in the file).
- **A move:** `state.rs`, `aim.rs`, `tuning.rs` and the class's clips (not measured per commit).

Not measured: compile time per file, and whether `state.rs`'s size costs the gate. A split is proposed only
after the coordinator has taken this list to the owner.
