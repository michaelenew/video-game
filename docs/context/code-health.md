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

"The general standard is someone owns operational efficiency or everyone does. I don't care who does." (2026-12-27;
earlier: a 42 minute check "is not acceptable"; the Underfall "should take a second or two" to load.)

- **Owner: the engine seat** (the coordinator's decision, 2026-12-27; the owner may change it). It keeps the table
  below true and brings each time down. Everyone still reports a build over ten minutes the same turn.
- **Measured 2026-12-27, on a four-core cloud machine:**

| What | Time | Target |
| --- | --- | --- |
| `./scripts/gate.sh` with everything (`GATE_ALL=1 GATE_PLAY=1`) | 870 to 1,410 s | NOT SET |
| `./scripts/web-smoke.sh --full` | about 25 min to the front-menu step, which then fails for memory ([engine/open-work.md](engine/open-work.md)) | NOT SET |
| The page's cover lifting, no graphics card | 70 s | "a second or two" on a real card; no real-card time exists |
| A cold container's first build | 20 to 30 min | NOT SET |

- Known waste: the full page test is voided by any commit made while it runs (it compares the page against the
  newest commit); two leads lost a gate to a full disk on 2026-12-27.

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
