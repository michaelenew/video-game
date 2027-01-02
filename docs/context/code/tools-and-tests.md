# Code: tools, tests and everything outside `sim`, `game`, `view`

Netcode, the bots, the testers' tool and its rig, the small crates, model-building scripts, agent
and publishing setup, and which test holds which rule. All BUILT unless said. Script commands are in
[operations](../operations.md) and are not repeated here. Back to the [code map](README.md).

## Deeper pages

| Page | One line |
| --- | --- |
| [net.md](net.md) | `crates/net`: GGRS rollback, rooms you come and go from, browser and desktop peers, groups and regions; bins `p2p_localhost`, `load`, `soak`. |
| [hunt.md](hunt.md) | `crates/hunt`: scripted hunter with a plan per creature, sparring bot, course runners, hand-limits audit, 11 bins (`fight`, `duel`, `targets`, `replay`...). |
| [play.md](play.md) | `crates/play`: the game as text for blind testers, with a bot that walks and climbs for them. |

## Small crates (paths under `crates/`)

| Where | What it holds | Main items and commands |
| --- | --- | --- |
| `eye/src/lib.rs`, `scene.rs`, `raster.rs` (210, 1,250, 630) | CPU-drawn picture from a fighter's camera. Not the game's renderer. | `draw`, `Canvas`. `cargo run --release -p eye --example shot -- --hunt ridgeback` (`--valley hearth`, `--list`). Examples `herd`, `roof`, `fall`. |
| `eye/src/words.rs`, [`eye/src/climb.rs`](../../../crates/eye/src/climb.rs) | Climb prose locates visible glows on both screen axes. Report stones separately within the five-light limit. Their distances are from the camera to stone centres, never jump lengths. | `describe` and [`the_stone_below_the_crosshair_and_the_one_to_the_right_are_distinct`](../../../crates/eye/tests/draws.rs). An observed Recruit walk on `c566e1a6c`, frame 13230, put one glow 97% down the picture in the crosshair’s column and another on the right. Repeating its first 67 commands preserved all 77 PNGs. This checks the words against the rig, not the native camera. |
| `eye/src/{ground,growth,climb,marks,spells,distant,waders,hunter,pods}.rs` | Each mirrors one thing the game draws; a new visible thing must be added here or testers cannot see it. | |
| `eye/tests/draws.rs` | A picture has the land, sky, bodies and marks it should, deterministically. | |
| `tell/src/stretch.rs`, `narrate.rs` | Champion Rush requires a charge spent as well as movement. Thousand Cuts and Heaven Piercer share its movement timer. When a target breaks beyond measured reach, report the gap and any known effect. Exclude the short move from spot-check answers. | `tell course champion 1 --skill good` and `--skill beginner`. Regression tests in `tell/tests/hooks.rs` and a real Rush in `tell/tests/sheet.rs`. |
| [`tell/src/journey.rs`](../../../crates/tell/src/journey.rs) | One tape from solo Recruit wake through optional rescue, victory, plate recovery and the first notch. Uses the play rig, teacher runner and hunt plan. Checks defeat and replay after text serialization. In `start underfall novice morph`, use `take` when the pink creature looks up. [The rig walk](../../../crates/play/tests/wake_morph.rs) reaches the first feeding through public commands. Later use `take` beside the plate, then (since 2027-01-02) walk to a Harrowgate camp hunter and `take` there; the summit hunters are pictures. This staged command check does not test the rendered prompt or save file. | `tell journey champion [--bank] [--skip-lesson] [--save FILE]` or another summit class. |
| `tell/src/narrate.rs`, `screen.rs`, `space.rs`, `reader.rs`, `main.rs` (1,000, 450, 150, 80, 170) | The game told in prose: `narrate` replays a tape and writes the scene; `screen` projects with the player's camera (`Camera`, `Projected`, `size_word`); `space` measures a blow's volume against a body; `reader` prints the reader's prompt; `Hooks` is where a verb sheet and the surroundings plug in. `body.rs` is the creature's sister (another worker). | `tell course champion 1 [--detail --no-screen --px N]`, `tell run FILE`, `tell reader-prompt`. Tests `tell/tests/`. `rig/reader-prompt.md`. [0047](../../design/exploration/0047_the_game_told_in_prose.md). |
| `tend/src/lib.rs`, `walk.rs` (800, 730) | The morph's words and kept state; where it stands and its moods. | `Mood`, `Walker`. Test `tend/tests/walk.rs`: comes close at peace, hides when hunted. |
| `regions/src/lib.rs` (890) | Region books kept on confirmed frames, including the distant herds; the sim never reads them. | `Ledger`, `Tape`. Spec [regions.md](../../design/regions.md). |
| `regions/src/session.rs`, `watch.rs` (180, 430) | The one-region peer experiment; a dev-mode watchdog on the region promises. | `Peer`, `Watch` |
| `regions/examples/defence_trace.rs` | When each Underfall creature is in sight of the spawn. | |
| `regions/tests/` | `session` (regions fed late agree with the truth), `crowd` (summaries are exact), `gate` and `restart` (a slow neighbour paces the game, never freezes it), `meadow` and `meadow_cost` (herds kept exactly, no allocation; cost), `stack` (books fit a browser stack), `watch` (watchdog quiet and biting), `common.rs` (shared driver). | |
| `manual/src/lib.rs` (1,700) | The single source of every key, flag and variable; the page's controls panel is generated from it. | `SECTIONS`, `render`. `cargo run -p manual [-- --html]`. Test `manual/tests/complete.rs`. |
| `web/build-game.sh [--quick]` | The whole game as a page in `target/web/`. | |
| `web/*.mjs` | Headless browser checks run by `web-smoke.sh`: `smoke`, `room-smoke`, `menu-smoke` (`menu-hand` presses menu entries), `diag-smoke`, `replay-smoke`, `front-smoke`, `course-smoke`; `drawing.mjs` skips drawing; `room-desktop.mjs` for `room-desktop.sh`. | |
| `web/zz-two.mjs` | A stray two-tab probe referenced by nothing. SCRAP. | |
| `web/src/lib.rs`, `sandbox/`, `build-sandbox.sh` | A one-file frame-data page over the sim (`target/sandbox/frame-lab.html`). State not verified since it was built. | |

Test files of `game`: `crates/game/tests/` holds three that never build the game. `one_platform` and
`warm` run as `-p manual --test ...`; `model` runs as `-p view --test model`.

## `art/` (models are built by script, never edited)

Read [art/README.md](../../../art/README.md) and [cast-look.md](../../design/cast-look.md). Run `art/blender.sh <script>`
after `./scripts/setup-tools.sh art`. Output: `crates/game/assets/*.glb`.

| Path | What it is |
| --- | --- |
| `art/<class>/{build,recipe,outfit}.py` | One class: `champion`, `elementalist`, `blood_mage`, `dual_mage`, `reaver` (`reaver_recipe.py`, `body_check.py`). |
| `art/lib/` | The shared builder: `character`, `mh` (MakeHuman body), `fit`, `garment`, `wardrobe` (the tailor), `forge` (blades), `paint`, `glb`, `stage`; `creature` and `beast` for animals. |
| `art/{ridgeback,galewing,mantis}/build.py` | Hand-sculpted creature models. Skeleton first: `cargo run -p anim --bin export_beast -- <species>`. |
| `art/lineage.py`, `art/gait.py` | Sheets of crossbreed lines and of a bred body's gaits. |
| `art/samples/gear_tiers.py` | Champion in four gear tiers, a look sample that overwrites `champion.glb`: rebuild after. |
| `art/parked/facets.py` | The faceted look. PAUSED by the owner 2026-10-20. |

## `rig/` (blind playtests)

| Path | What it is |
| --- | --- |
| `walks.py`, `play-mcp.py` | The lead's one command; the MCP server giving a tester one tool. |
| `audit-transcript.py`, `walk-report.py`, `walk-status.py` | Prove the run was blind; report it; did it reach 10 minutes. |
| `blind-playtester.body.md`, `make-testers.py`, `report-form.md` | Source of the tester brief and agents. |
| `test_*.py` | `python3 -m unittest discover -s rig -p 'test_*.py'`. Not run by `gate.sh`. |
| `ops/times.py`, `ops/behind.sh` | Where build time went; which lead branches are behind. |

## `.claude/` and `.github/`

| Path | What it is |
| --- | --- |
| `.claude/settings.json` | Only registers the session start hook. |
| `.claude/hooks/session-start.sh` | Cloud sessions: installs ALSA headers, starts `scripts/warm.sh` in the background. |
| `.claude/agents/blind-playtester-{1,2,3}.md` | Generated, never edit. A first-time player on slot N; only tool `mcp__playN__command`; no `CLAUDE.md`; prompt is only `start <scenario> <class>`. These are the only agent definitions. |
| `.github/workflows/pages.yml` | Push to `main` publishes the browser build to GitHub Pages. |
| `.github/workflows/launcher.yml` | Push to `main` touching a launcher refreshes the `launcher` release. |

## Which test enforces which rule in `CLAUDE.md`

Every file below was checked to exist (2026-12-27). Paths under `crates/`; `sim:` means `sim/tests/`.

| Rule | Held by | Note |
| --- | --- | --- |
| One aiming model; only `aim.rs` aims, every move names its line | `sim:one_aim.rs` | |
| A moved frame moves every stored position | `sim:valley.rs` (`a_change_of_frame_changes_nothing`, and `_in_a_hunt`) | |
| Drifting boxes are a function of the frame | `sim:drifts.rs` | |
| 64 solid cap only for a lone arena | `sim:arena.rs` | |
| A fight's edge is its rim; rooms closed but for the door | `sim:rim.rs` | |
| Every road and room on the map walks | `sim:valley.rs` | |
| Bulwark out of movement tests (`MOVERS`) | `sim:waterfall.rs`, `heights.rs`, `spire.rs`, `deep.rs`, `wood.rs`, `valley.rs` | Convention in those loops; nothing checks a new test. |
| Fight spaces measured in moves | `sim:fight_space.rs`; promised ways walked in `sim:versus.rs` | Tool: `cargo run --release -p sim --bin fightspace`. |
| Bred creatures: record and body, 512 B, warm or cold the same | `sim:bred_world.rs`, `net/tests/ggrs_synctest.rs` | |
| Every magnitude is an Oven knob | `sim:knobs.rs` | |
| Committed `tuned.rs` matches the Oven | `sim:oven.rs` | Fix with `cargo run -p sim --bin bake_tuning`. |
| No floats; deterministic | `sim:no_floats.rs`, `determinism.rs` | No dependencies is only a note in `sim/Cargo.toml`. |
| Frame budgets, no allocation, 26 KiB `World` | `sim:budget.rs`, `view/tests/budget.rs`, `net/tests/budget.rs` | A missed timing is reported and fails nothing ([engine](../engine.md)). |
| No table built inside a frame | `sim:cold_start.rs` | |
| Every material warmed | `game/tests/warm.rs` | |
| Feel relationships | `sim:feel.rs` | A failure may mean the design changed: update the feel log too. |
| Only five host differences between desktop and browser | `game/tests/one_platform.rs` | |
| Character models keep the game's joints | `game/tests/model.rs` | "Never hand-edit the `.glb`" has no test. |
| Every key, flag and variable is documented | `manual/tests/complete.rs` | |
| Play check before handing over | `sim:spawns.rs`; `view/tests/camcheck.rs` tests the checker | Run by hand: `cargo run -p view --example camcheck -- <arena> "x,z,from; ..."`. |
| Tests and game build the same libraries | `scripts/one-build.sh` | In the gate. |
| Overlay draws what the hit test uses (`state::hitbox`) | no dedicated test found | |
| Art direction in `look`, sound in `sound` | no test; crate dependencies only | A shader that fails is caught for some modules by the `naga` check in `game/src/still.rs`. |
