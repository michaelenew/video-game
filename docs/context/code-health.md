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

NOT YET MEASURED. Owed: a table of the largest files, the files changed most often, and the engine files changed
most often, with what each would take to split. Known without measuring: `crates/game/src/main.rs` (about 7,000
lines, every system registered in one function), `crates/sim/src/aim.rs` (grows by a function per ability),
`crates/sim/src/tuned.rs` and the Oven (every knob in one table).

- A new challenge course is declared in two places: its table entry in `crates/sim/src/targetcourses.rs` and its
  script in `crates/hunt/src/course_plans/<class>.rs` (a const and a match arm). Different crates by design, so the
  script can drive the simulation without the simulation holding it. STATE OWED: one place.
