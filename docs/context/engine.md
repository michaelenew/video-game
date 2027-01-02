# Context: the machinery (engine, camera, aiming, tuning, browser, performance)

The game is one Rust workspace: a simulation with no floating point and no dependencies, and
presentation layers on top of it. Rollback netcode, replays, the browser build, the camera and a
running-game tuning editor are all **built**. The load-bearing rules are in
[CLAUDE.md](../../CLAUDE.md); the specification is [docs/design](../design/README.md). The engine
seat's own dated log is [status/engine.md](../world/status/engine.md).

Deeper pages: [camera](engine/camera.md) · [open, owed and parked engine work](engine/open-work.md).
Unless dated otherwise, states are as of 2026-12-27.

## The crates (`crates/`)

| Crate | What it is |
| --- | --- |
| `sim` | The deterministic simulation: `state` (the `World`), classes, creatures, terrain, valley, Underfall, aim, the Oven. |
| `view` | Presentation logic with no engine: camera, interpolation, posing, effects geometry. Unit-testable. |
| `game` | The Bevy app: renderer, HUD, menus, online driver. Desktop and browser from one source. |
| `net` | Rollback sessions (GGRS), rooms and lobbies, meeting peers, groups and regions. It knows no gameplay. |
| `look` | Colour, skies, palettes and brush strokes, with no engine. `cargo run -p look --example skies`. |
| `sound` | Every sound derived from simulation numbers, nothing recorded. `cargo run -p sound --example sheet`. |
| `anim` | Offline animation factory: solves motion and bakes tables the game reads. See [animation.md](../design/animation.md). |
| `hunt` | Scripted players and the report on a fight or course; also judges replays. |
| `play` | The game as lines of text on stdin and stdout, for agent testers. See [operations](operations.md). |
| `tell` | The game told in prose: replays a run and narrates it as verbs, picture and world, a beat told in a few short sentences whose opening is chosen from the facts (a gap led with, "a moment later"/"then", "after N s with no blow landed", a verb's first use as its own sentence; `--detail` keeps the one long sentence and EVERY measurement, while the default tells only what falls outside a normal band ([crates/tell/src/bands.rs](../../crates/tell/src/bands.rs): off-centre, small/speck, seen under a quarter second, struck from outside, covered over a third, a wait over the course's median pause; 2026-12-28, the owner: "very mechanical"; champion 2 went from 1,931 to about 1,140 tokens); 2026-12-28) (`cargo run --release -p tell -- course champion 1`; short by default -- the longest course, 14.5 s, is 26 lines and about 2,200 tokens, and the last line counts both -- `--detail` for every figure; a long poor run folds repeats: help counted by kind, four or more walk/stand stretches in a row told once with the totals, first and last gap and extremes, and a line over 700 characters cuts a repeated clause as "and N more like it"); `verbs <class>`, `body <name\|seed>`, `reader-prompt` (`--profile`, `--compare`; `spotcheck prepare/score`: three fresh readers, one narration, questions whose answers come from the simulation, agreement and correctness, [rig/spotcheck.md](../../rig/spotcheck.md), BUILT; correct = names an accepted answer as whole words, agree = same accepted answer; two real runs scored 2026-12-28); `prepare-pair A B` puts two courses and `A1..`/`B1..` questions in one prompt with numbered account lines, split questions also ask `cites:` lines that `score` compares, and the lean `prose-reader` agent runs it: rig/spotcheck.md THE ONE MEASUREMENT. Vocabulary in `crates/tell/data/feel.txt` (a hypothesis; revised 2026-12-28 from the revised research page: figures the page could not read removed, seven named measures for the owner's numbers, none computed yet) and `data/checklists.txt` (six kinds, `between` for the moments between actions); every reader prompt asks for one plain right answer where there is one. `tell walk underfall | --tape FILE` (`crates/tell/src/walk.rs`, BUILT on the branch 2026-12-28, no pass marks) narrates a walk, the moments between action, **told by selection** (the owner's "very mechanical"): the default tells only what changed in a way a walker notices -- a landmark first seen, gone for good or twice as near, a creature that turned to face her or ran, something new within 40 m, something solid in her way (found with `Terrain::along`), a change to water or a slope, a creature big or hunting-kind said from facts (size against her height, the genome's `Mind` role, whether it has moved or faced her: "nothing shows whether it is a threat", never "dangerous"), a stretch over 10 s with nothing new called a long empty stretch -- and every other beat is "She walked on, 34 m in 5 s"; **new is counted by the world only**, the look's swings are a separate counter (`Numbers::look_swings`) that is never told; bands in one table, [bands.rs](../../crates/tell/src/bands.rs); the Underfall walk went from 41 lines and 2,433 tokens to 25 and about 1,385 (`--detail` keeps the old full form; the new telling: [walk-underfall-selected](../world/ops/walk-underfall-selected.md), the old: [walk-underfall-2026-12-28](../world/ops/walk-underfall-2026-12-28.md)); it reads `play`'s landmark table, so `tell` depends on `play`. `tell sheet --out FILE` (`crates/tell/src/sheet.rs`, BUILT 2026-12-28) writes the owner's rating sheet: ten stretches under 300 words (five courses, three walk cuts, two stand-ins because no First-hunt tape exists and `tell` cannot narrate a creature as the opponent), each with a 1-to-5 line; generated: [owner-rating-sheet-2026-12-28](../world/ops/owner-rating-sheet-2026-12-28.md), WAITING ON THE OWNER's ratings. `tell why <class|slug> [n] | --tape FILE` says why a course run failed (too early, too late, too short, wrong way or out of time, from the simulation's facts) and the smallest one-press change that would have fixed it, by replay (`crates/tell/src/why.rs`, no pass marks). `tell fair <class|slug> [--skill good|beginner] | --all-mechanic` (`crates/tell/src/fair.rs`, BUILT 2026-12-28, no pass marks) computes the fair (share of failures with cause and fix named) and punishing (redo seconds mean/median/worst, failures, narrowest window) numbers for the six mechanic courses from `tell why`; the table and what it cannot measure: [fair-and-punishing-2026-12-28](../world/ops/fair-and-punishing-2026-12-28.md). What it prints against section B: [narration-vs-section-b](../world/ops/narration-vs-section-b.md). ON BRANCH `claude/world-rig`. Nothing depends on it. |
| `eye` | A small software renderer from a fighter's camera, for `play`'s pictures. It is not the game's picture. |
| `tend` | Reader of the morph (the creature in the wreck) shared by `play` and `game`. |
| `regions` | Books of confirmed frames for an open world; the sim never reads them. [regions.md](../design/regions.md). |
| `strokes` | `look/src/strokes.rs` compiled again as a build-time crate, to keep builds fast. |
| `manual` | The one list of keys, flags and environment variables: `cargo run -p manual` (or `./scripts/help.sh`). |
| `web` | Raw WebAssembly bindings for the sandbox, plus the page build and page test scripts. |

## Determinism, snapshot, netcode

Physical hits on fighters share [heavy-hit recovery](../design/stun.md#recovering-from-a-heavy-hit). The saved phase and ordinary hitstun clock drive the airborne, prone and rising readouts. The Oven exposes their force threshold and timings.

- **No floats, dependencies, I/O or allocation in `sim`** (BUILT). Fixed point is `Fx` (16.16). `crates/sim/tests/{no_floats,determinism,budget}.rs`; why: [architecture.md](../design/architecture.md).
- **The `World` snapshot is capped at 27 KiB (27,648 bytes)** (`SNAPSHOT_CAP`, `crates/sim/tests/budget.rs`); 26 KiB until 2026-12-28, when eight live bred animals (`breed::world::LIVE` 8, Pool 976 B) needed it. Why the cap can move: a save is a clone of 1 us at 26 KB (checksum 5 us, an advance 26 to 60 us), so size is cheap; **sparse saving is not worth it** (measured 2026-12-28: it cuts a rollback burst by only 10 to 20% and re-runs from the last confirmed frame; `what_a_save_costs` in `budget.rs`). Backlog line only: checksum every 4th frame. Sizes: test `zz_sizes`.
- **Every saved field must be listed** as compared, moved, both or neither (`crates/sim/src/state/fields.rs`, held by `tests/snapshot_fields.rs`). A new position goes into `shift`.
- **One shared "a blow lands" and "what a ray meets"** (`crates/sim/src/state/strikes.rs`: `World::takes`, `pay_for_a_blow`, `World::scene`). Lingering effects: one method per class under `state/lasting/`.
- **Rollback netcode** (BUILT): `crates/net` (`ggrs_glue.rs`, `lobby.rs` rooms you come and go from, `drop_in.rs`, `meet.rs`/`mqtt.rs`/`seal.rs` browser rooms, `direct.rs` UDP, `group.rs`, `region.rs`). Two local clients: `./scripts/p2p-localhost.sh [--headless]`.
- **Rooms rework** (NOT BUILT, exploration 2026-12-23): [0045](../design/exploration/0045_rooms_you_come_and_go_from.md); it says two friends in an Underfall room never meet. Whether that still holds is not verified.
- **Meadow**, far herds kept outside the snapshot and stepped on confirmed frames (BUILT, `crates/sim/src/meadow.rs`; group and region sessions refuse it). Design [0039](../design/exploration/0039_many_lives.md).

## Frame budgets and performance

- **A sim frame must fit 347 µs** (a 48th of 16.7 ms), one rollback burst a quarter of a frame, and no allocation. `{sim,net,view}/tests/budget.rs`. A missed clock test is reported as TIMING and fails nothing ([decision 0004](../world/decisions/0004_an_honest_timing_gate.md)).
- **Tables built on first use go through `sim::lazy`** and are asked for while loading; `crates/sim/tests/cold_start.rs` counts what a frame builds.
- **Every new material type must be on the warm-up list** or it hitches mid-fight (BUILT: `crates/game/src/warm.rs`, `tests/warm.rs`; see it with `--sync-pipelines`).
- **Profile a frame:** `./scripts/profile.sh [log] [seconds] [game args]` (needs `setup-tools.sh shot`), or `--profile` in the game, with flags listed in `crates/manual`. Never read speed off a quick build.
- **Measured budgets and past costs:** [frame.md](../world/budgets/frame.md) (sim), [page.md](../world/budgets/page.md) (size and load), [build.md](../world/budgets/build.md) (compile and test time). Renderer costs: [architecture.md §The frame budget](../design/architecture.md).
- **Load time:** page cover lifts in 70 s on a machine with no graphics card (2026-12-27); no time on a real card exists. Proposal for the owner, not built: [load-at-build-time.md](../world/engine-wip/load-at-build-time.md).

## Camera (BUILT) -- details in [engine/camera.md](engine/camera.md)

- `crates/view/src/camera.rs` (boom camera; `unobstructed_fraction`, `inside_geometry`, `lets_the_arm_through`); the simulation's eye is `crates/sim/src/camera.rs` (`eye`, `eye_under`).
- 2026-12-27: the arm goes through a nearby creature, and one's own Champion weapon thins near the lens. An arm floor was tried and reverted the same day; a low top beside the fighter is looked over, and looking up on the ground keeps a third-person arm (both ON BRANCH, offered).

## Aiming (BUILT, one model)

- All aiming is in `crates/sim/src/aim.rs`, all ray-against-shape work in `crates/sim/src/math.rs`; `tests/one_aim.rs` enforces it. Do not write a second one. [aiming.md](../design/aiming.md), and the table in CLAUDE.md.
- Which kind each move uses: `Move::aim()`, shown by `cargo run -p sim --bin frametable`.

## Tuning: the Oven (BUILT)

- Every feel number is a knob (`crates/sim/src/oven.rs`), edited live with F7, baked into `crates/sim/src/tuned.rs` and species files with `cargo run -p sim --bin bake_tuning`. `tests/{knobs,oven}.rs`.
- What is known about feel and engagement (the schools, a vocabulary of feel words with causes, checklists; revised 2026-12-28 after the designers' own pages were read: corrections applied, each claim tagged read, excerpt or recalled; with sections on the eight kinds of fun and on creature states): [feel-and-engagement.md](../design/feel-and-engagement.md), 2026-12-28. Its last section lists findings wider than the rig; none is adopted until the owner says.
- Feel relationships: `crates/sim/tests/feel.rs`; record what was tried in [feel-log.md](../design/feel-log.md).

## Measuring tools that already exist (`cargo run -p sim --bin <name>`)

| Name | Measures |
| --- | --- |
| `frametable` | Every move's frame data and aim kind. |
| `envelope` | What each class can do with its feet. |
| `fightspace` | Whether a fight space is sized in the classes' moves. |
| `courses` | Every hop of every jump course, per class. |
| `critcheck`, `beastcheck` | Can every move touch something short; what a creature measures. |
| `breedcheck`, `generate`, `ecology` | The creature builder, the generator's search, where each kind lives. |
| `essence`, `goad`, `tally`, `weight`, `elemental` | One instrument per class kit. |

Also: examples `blow_trace`, `who_it_hits`, `kitcheck` (`crates/sim/examples`); `camcheck`, `slopescan`, `stepcost` (`crates/view/examples`); `fight`, `duel`, `hand`, `replay` (`cargo run -p hunt --bin ...`).

## Browser build (BUILT and published)

- `./crates/web/build-game.sh` (`--quick` for a fast unpublished build); test with `./scripts/web-smoke.sh [--full]`; reasoning [web.md](../design/web.md). Pages publishes `main`.
- The browser differs from the desktop only in `crates/game/src/{platform,online,bake,hub}.rs` (`tests/one_platform.rs`).
- Known limits, per [web.md](../design/web.md): some networks cannot connect (no relay server), and a hidden tab drops the match.
- Frame-data sandbox, a single HTML file: `./crates/web/build-sandbox.sh`. Both seats pass through `Input::player_controls` at the WebAssembly boundary. U and M are middle click for players one and two.

## Replays (BUILT, 2026-10-08)

- The last fight's inputs are always taped; `Y` or the Esc menu saves, `--record` saves every round. Judge one with `cargo run -p hunt --bin replay -- <file> [--trace]`.
- Code `crates/sim/src/replay.rs`; spec [replays.md](../design/replays.md). Limits: a replay needs the same build tuning; the broken-ground scene did not play back (2026-12-26, not re-checked).
