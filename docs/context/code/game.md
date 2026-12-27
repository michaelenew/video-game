# Code map: `crates/game` (the Bevy program)

The playable program, about 119,000 lines in 182 Rust source files and 18 shaders. It owns no gameplay:
each frame it steps the simulation (`crates/sim`), and draws, sounds and shows what it finds there.
One source builds the desktop window and the browser page. All of it is BUILT on the working line
unless a row says otherwise (checked 2026-12-27, `d592391bb`). Line numbers are approximate: search
for the named item. Higher up: [engine.md](../engine.md), [look-and-sound.md](../look-and-sound.md),
[creatures/drawing.md](../creatures/drawing.md). The engine-free logic it draws is [view.md](view.md).

## Where to go

| I want to change... | Page |
| --- | --- |
| Startup, the frame loop, keyboard and mouse, camera, class effects, screenshot hooks (`main.rs`) | [game/main-rs.md](game/main-rs.md) |
| A command-line flag, a `SHOT_*` variable, a developer key | [game/switches.md](game/switches.md) |
| Ground, boxes, arenas, the town, the Underfall, water, sky, paint, loading, frame cost | [game/world.md](game/world.md) |
| Characters, creatures, bred animals, class abilities, hit and weapon effects | [game/bodies.md](game/bodies.md) |
| HUD, bars, numbers, tiles, hints, menus, front door, online, settings, sound, intro film, tools (F6, F7, F9) | [game/screen.md](game/screen.md) |

## Rules that bind any change here

- **Ask `crates/view` or `crates/look` first.** A decision that is a pure function (where, what colour, how long) goes there, not here ([CLAUDE.md](../../../CLAUDE.md)).
- **Only `platform.rs`, `online.rs`, `bake.rs`, `hub.rs` may touch the host** (files, environment, network): `tests/one_platform.rs`.
- **A new material type goes on `warm.rs`'s list** or it hitches mid-fight: `tests/warm.rs`.
- **A class model is built by `art/<class>/build.py`, never edited**; its joints must match `view::skeleton`: `tests/model.rs`.
- **A position remembered between frames must move when the map's origin does** (`CameraRig::shift`).
- **A shader that fails to compile is silent**; check by screenshot, or run with `--features bevy/bevy_log`.

## Other files of the crate

| Path | What it is |
| --- | --- |
| `crates/game/build.rs` | Stamps the build with the commit (`ARENA_BUILD`, which online peers must share) and bakes the brush sheets with `crates/strokes`. |
| `crates/game/assets/` | Models (`champion`, `reaver`, `elementalist`, `blood_mage`, `dual_mage`, `ridgeback`, `galewing`, `mantis` `.glb`), `bred/NN.bred` (9 grown skins), `fonts/`. |
| `crates/manual` | The one list of keys, flags and variables (`cargo run -p manual`, or `./scripts/help.sh`); `tests/complete.rs` checks the game answers nothing it omits (keys and flags). |

## Tests

| Where | What it holds |
| --- | --- |
| `tests/one_platform.rs` | The browser and desktop differ only in the four host files (run with `-p manual`, so the game is not built). |
| `tests/warm.rs` | Every material type is on the warm-up list. |
| `tests/model.rs` | Every class model is skinned to the game's skeleton, by joint name and order. |
| `src/main.rs` `mod tests` (about 10852) | A menu opens what a link opens; effects are drawn where they hit (spikes, lotus, pools, the Reaping's five copies); mouse capture and the Oven. |
| `src/main.rs` `mod rehearsing` (about 11367) | The `G` rehearsal performs the double jump and hands control back. |
| `src/empties.rs` | No empty mesh where a player starts (an empty buffer stops WebGL). |
| `src/trunk_gap.rs` | A measurement, ignored by default: the five great trunks drawn against stood on (`cargo test -p game trunk_gap -- --ignored --nocapture`). |
| `#[cfg(test)]` in `grown.rs`, `bred.rs`, `touch.rs` | Ignored, variable-driven mesh dumps for judging grown bodies (see [switches](game/switches.md)). |
| Unit tests inside most modules | `hud`, `picker`, `platform`, `settings`, `front`, `forms/*` and others carry their own. |
