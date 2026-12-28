# Code map: `crates/anim`, `crates/look`, `crates/sound`, `crates/strokes`

The offline and engine-free crates beside [view.md](../view.md). All BUILT (2026-12-27). What each
is for and how it is used: [look-and-sound.md](../../look-and-sound.md). Numbers are lines.

## `crates/anim` (34,000): makes the animation tables; the game links it only for the F9 hub

Design: [animation.md](../../../design/animation.md). Paths under `crates/anim/src/`.

| Path | What it holds |
| --- | --- |
| `lib.rs`, `bake.rs` | `bake_all`; `Recipe`, `Key`, `Looseness`, sparse poses to 60 Hz frames (`as_drawn` mirrors them). |
| `ease.rs`, `spring.rs`, `chain.rs` | Curves between keys, damped springs, follow-through chains. |
| `track.rs` | The hit volume per attack frame, and hands put on it. |
| `source.rs` | Writes recipes back out as Rust (the hub's Save). |
| `sheet.rs`, `png.rs` | Contact sheets without the game. |
| `clips/` | One file per family: `champion` 4995, `elementalist`, `reaver`, `blood`, `dual`, `bulwark`, `dodge`, `reactions`, `turns`, `air`, `defence`, `ledge`, `locomotion`, `wall`; `recorded.rs` is GENERATED from motion capture. |
| `beast/` | Creature recipes, `<species>/{mod,clips}.rs` for ridgeback, galewing, mantis, pair, mireback, sandmaw, broodmother, siegeshell, veilstalker; `sheet.rs` draws them. Baked into `crates/sim/src/species/<species>/baked.rs`. |

| Tool (`cargo run -p anim --bin <name>`) | Does |
| --- | --- |
| `bake` | Re-bake class clips into `crates/view/src/baked.rs`. |
| `bake_beast [--species x]` | Re-bake creature pose tables (writes into `crates/sim`). |
| `preview -- <clip> [--feet\|--all]` | Contact sheet in `target/anim-preview`. |
| `preview_beast -- <clip> [--species x]` | Creature sheet in `target/beast-preview`. |
| `audit [--class x]` | Does the animation match the hit volume? `target/anim-audit`. |
| `export -- docs/preview/anim.json` | Skeletons and frames as JSON (the browser bench and `art/`). |
| `export_beast -- <species>` | Skeleton and boxes to `target/art/` for sculpting. |

Tests (`crates/anim/tests/`): `clips.rs` (standards every clip meets), `factory.rs` (springs, eases, solver), `source.rs` (saved recipes round-trip).

## `crates/look` (13,800): colour and ground cover as pure functions

The stack `sky`, `palette`, `edge`, `skies` is in [look-and-sound](../../look-and-sound.md) and
[CLAUDE.md](../../../../CLAUDE.md). Paths under `crates/look/src/`. Unit tests are inside the files (`cargo test -p look`).

| Files | What they hold |
| --- | --- |
| `sky`, `skies`, `palette`, `edge`, `tint`, `swatch` | Sky, one row per arena; surface colour (judge with `palette::lit`); accent edges; colour arithmetic; borrowed swatches. |
| `wash`, `strokes`, `sheet` | Painted-look numbers (`STYLES`); the brush stroke painter; contact-sheet drawing. |
| `cover` 1234, `bowl`, `camp`, `growth`, `fallen`, `summit`, `stone` | What grows and lies where and in what colour: ground cover, the bowl, the camp, Underfall lid, top of climb, jump stones. |
| `cave`, `lightwell`, `crystal`, `strew`, `climb`, `fall`, `river`, `beacon` | Underfall light: roofed light, sun through the holes, crystals, climb lights, falls, river, find-me column. |
| `brood` 1454 + `brood_coats.rs` (GENERATED), `hide`, `magic`, `morsel`, `waders`, `brackenmaw` | Creature colours from genes or species; school magic; what a morph wears of its meals. |
| `hit`, `marks`, `flash`, `targets`, `class`, `thread`, `hunter`, `introcast` | Hit picture numbers, Reaver marks, flash telegraph, course boards, class colours, trail, hunter, film. |
| `eyeview` | CPU picture of a map from an eye position, about a second. |

| Example (`cargo run -p look --example <name>`) | Draws |
| --- | --- |
| `skies`, `palettes` | Every arena's sky; every palette. |
| `brood` (`--release`) | Every bred kind's coat. `bake_coats` rewrites `brood_coats.rs`. |
| `valley`, `atlas` | The valley from above, place by place or as one map. |
| `eyeview` | A sightline sketch (not a substitute for a screenshot). |
| `cover -- [out.ppm] [x0 z0 x1 z1] [band]` | Where every tuft stands. |
| `sleeper` | Heights round the Sleeper, for `scripts/sleeper/sheet.py`. |

## `crates/sound` (4,500): every sound computed, nothing recorded

[sound.md](../../../design/sound.md) (its section 7 lists what no person has yet heard).

| File (`crates/sound/src/`) | What it holds |
| --- | --- |
| `cue.rs` 1918 | Diffs the world across one tick into `Cue`s (`cues`, `meal`, `balk`, `roar_bed`). |
| `patch.rs` 1542 | The instruments (`Patch`, `Material`, blows, steps, growls); `Patch::render`. |
| `synth.rs`, `spectrum.rs`, `wav.rs` | Noise, oscillators, filters; spectrograms; WAV writer. |

| Example | Does |
| --- | --- |
| `cargo run -p sound --example sheet` | All sounds to WAVs and spectrograms in `target/sound-sheet/`. |
| `cargo run -p sound --example splashcost` | What water sounds cost a tick. |

Tests are inside `cue.rs`, `patch.rs` and the small files (`cargo test -p sound`).

## `crates/strokes`

No code of its own: `Cargo.toml` compiles `crates/look/src/strokes.rs` again as a separate optimised
crate for `crates/game/build.rs`, which bakes the brush sheets.
