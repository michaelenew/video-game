# Code map: where things are

One line per crate and per top-level directory. Sizes are lines of Rust (and shader) code, counted
2026-12-27, to say how big a thing is, not to be exact. All BUILT unless said. What each crate is
*for* is in [engine](../engine.md); this is where to go to change it.

## Crates (`crates/`, one Cargo workspace)

| Crate | Lines | What it is | Map |
| --- | --- | --- | --- |
| `sim` | 369,000 | The whole game's rules: fixed point, no dependencies, no I/O. | [combat](sim-combat.md), [world](sim-world.md) |
| `game` | 124,000 | The Bevy app: renderer, screen, menus, online driver, desktop and browser. | [game](game.md) |
| `view` | 37,000 | Presentation logic with no engine: camera, posing, what a hit shows. | [view](view.md) |
| `hunt` | 35,000 | Scripted players (hunter, sparring bot, course runners) and fight reports. | [hunt](hunt.md) |
| `anim` | 34,000 | Makes motion offline and bakes tables the game reads; the live animation editor re-runs it. | [look and sound](../look-and-sound.md) |
| `play` | 24,000 | The game as lines of text, for blind testers. | [play](play.md) |
| `net` | 17,000 | Rollback sessions, rooms, peers in a browser and on a desktop. | [net](net.md) |
| `look` | 14,000 | Colour, sky, palettes, brush strokes. No engine. | [look and sound](../look-and-sound.md) |
| `tell` | 1,900 | The game told in prose: a narrator that replays a run and writes it as a scene with measured distances, screen placements and times; the reader's prompt. | [tools and tests](tools-and-tests.md) |
| `eye` | 6,000 | Software-drawn picture from a fighter's camera, for testers. Not the game's picture. | [tools and tests](tools-and-tests.md) |
| `sound` | 4,500 | Every sound made from numbers. No engine. | [look and sound](../look-and-sound.md) |
| `regions` | 3,000 | The per-region books kept on confirmed frames. | [tools and tests](tools-and-tests.md) |
| `manual` | 2,000 | The one list of every key, flag and variable; also hosts two `game` tests. | [tools and tests](tools-and-tests.md) |
| `tend` | 1,900 | The morph (the creature in the wreck) as `play` and `game` both read it. | [tools and tests](tools-and-tests.md) |
| `web` | 200 (+ JS) | Page build scripts, browser smoke checks, and a small frame-data sandbox. | [tools and tests](tools-and-tests.md) |
| `strokes` | 0 of its own | Builds `look/src/strokes.rs` as its own crate so the build script can use it optimised. | [look and sound](../look-and-sound.md) |

## Top-level directories and files

| Path | What it is |
| --- | --- |
| [`art/`](../../../art/README.md) | Blender scripts that build the character and hand-made creature models. |
| `crates/` | The code, above. |
| [`docs/`](../../README.md) | `design/` specifications, `world/` the world build's documents, logs and pictures (most of the 800 MB), `context/` this index, `preview/`, `archive/` the original export. |
| [`rig/`](../../../rig/README.md) | The blind-playtest rig: MCP server, tester brief, audit, `ops/` readouts. |
| `scripts/` | Every build, check, screenshot and launch command; listed in [operations](../operations.md). |
| `target/` | Build output, not committed. |
| `.claude/` | Session hook, settings, three tester agents. See [tools and tests](tools-and-tests.md). |
| `.github/` | Two publishing workflows; neither tests anything. |
| `.vscode/` | Editor settings. |
| `CLAUDE.md` | The load-bearing rules. Which test holds which: [tools and tests](tools-and-tests.md). |
| `Cargo.toml` | Workspace and build profiles. |
| `.mcp.json` | The three `play1..3` tester servers. |
| `rust-toolchain.toml` | Stable Rust, 1.85 or newer, with the wasm target. |

## Workspace profiles (`Cargo.toml`)

| Profile | Use | Note |
| --- | --- | --- |
| `dev` | debug | `opt-level = 1`. |
| `release` | tests, pins, `play`: what everyone builds | No link-time optimisation, on purpose (build time). |
| `ship` | what a player runs | Thin LTO, one codegen unit. Slow to build. |
| `wasm-release` | the published page | Size-leaning (`opt-level = "s"`). |
| `wasm-quick` | a local check of the page | About half speed: never time anything on it. |

Every key, command-line flag and environment variable: `cargo run -p manual` (also `./scripts/help.sh`).

To keep true: a new crate or top-level directory gets a row here; a new file in a mapped crate gets
a row in its page.
