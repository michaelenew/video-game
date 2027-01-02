# Code map: the engine of play in `crates/sim`

`crates/sim` is the deterministic simulation (about 368,000 lines with tests): no floats, no
dependencies, no I/O, no allocation in a frame. This page maps the half that plays a fight: the
snapshot and its step, numbers, input, moves, classes, aiming, creatures, tuning, modes and tools.
Places and terrain (`arena/`, `atlas.rs`, `valley`, `underfall`, `harrow`, `shelf`) and the creature
generator (`breed/`) are in [sim-world.md](sim-world.md). All BUILT unless said; line numbers are
as of 2026-12-27 and drift, so search for the name. Paths below are under `crates/sim/src/`.

Deeper pages:
[the World and its step](sim-combat/state.md) ·
[classes, moves and aim](sim-combat/classes-and-aim.md) ·
[creatures and what they sense](sim-combat/creatures.md) ·
[modes, courses, carried things, tools](sim-combat/modes-and-tools.md) ·
[tests: combat, classes, engine](sim-combat/tests.md)
(tests for places and creatures are listed under [sim-world](sim-world.md))

See also [engine.md](../engine.md) (crates, budgets, netcode) and [classes.md](../classes.md)
(what the kits are and their state). Not repeated here.

## I need to change X

| Change | Go to |
| --- | --- |
| A move's frames, damage, shape or hitstun | Oven knob (`oven.rs` `MoveField`, value in `tuned.rs` `MOVES`); declaration in [`moves.rs`](../../../crates/sim/src/moves.rs) per-class module; check with `--bin frametable` |
| Which button throws which move | `moves.rs` `clicks`, `key_click`, `ability`, `binding` (1654-1880) and `state.rs` `<class>_move` |
| Where an ability goes | [`aim.rs`](../../../crates/sim/src/aim.rs) only; which kind a move is: `Move::aim` (`moves.rs:367`) |
| What an attack's volume is | `state::hitbox` (`state.rs:6029`), the one description |
| What a hit does to a fighter | `state::apply_hit` (`state.rs:6882`), `resolve_hit` (6505) |
| What a hit does to a creature | `monster.rs` `take_hit` (2094); heavy blows `state/strikes.rs` |
| Something left on the field (pillar, pool, field) | `effects.rs` `EffectKind`; its per-frame behaviour in `state/lasting/<class>.rs` |
| Walking, jumping, ledges, walls | `state.rs` `step_player` (8745), `catch_a_ledge` (10201), `cling_to_the_wall` (10048) |
| Any feel number | [`oven.rs`](../../../crates/sim/src/oven.rs) knob, F7 in game, `cargo run -p sim --bin bake_tuning`; reasons in `tuning.rs` |
| A new field in the snapshot | `state.rs` + `state/fields.rs`; a position also into `World::shift`; size cap 27 KiB (`SNAPSHOT_CAP`, `tests/budget.rs`) |
| A creature's body, moves or brain | `species/<name>/` ([creatures](sim-combat/creatures.md)) |
| A versus stage, a course, a tutorial hall | [modes](sim-combat/modes-and-tools.md) |

## Core modules

| Module | Lines | What it holds; main names | Specified by |
| --- | --- | --- | --- |
| `lib.rs` | 101 | Module list; `TICK_HZ` = 60, `DT` | [architecture](../../design/architecture.md) |
| `state.rs` | 22,870 | The snapshot and the tick: `World`, `Player`, `Action`, `advance`, hit resolution, movement. [map](sim-combat/state.md) | [architecture](../../design/architecture.md), [controls](../../design/controls.md) |
| `state/` | ~4,600 | Children of `state`: bleeds, bred-creature exchange, `fields.rs` (snapshot field table), `lasting/`, `strikes`, thorns, water shots | [state](sim-combat/state.md) |
| `fixed.rs` | 292 | `Fx`, 16.16 fixed point; saturates; `sin_turns`, `cos_turns`, `floor_sqrt` | [architecture](../../design/architecture.md) |
| `math.rs` | 1,467 | `V3` and every ray-against-shape function (`ray_hits_solid`, `segment_box`, `atan2_turns`). Nothing else may intersect | [aiming](../../design/aiming.md) |
| `bits.rs` | 109 | `Bits`: a set of small indices (fighters, stones, critters) | module header |
| `curve.rs` | 94 | `Curve`: cubic Bezier easing from four knobs | module header |
| `keyed.rs` | 187 | Baked values found by name at compile time (`table`); why `tuned.rs` line order means nothing | module header |
| `lazy.rs` | 39 | Everything built on first use; `load_valley`, `built` | CLAUDE.md, `tests/cold_start.rs` |
| `input.rs` | 805 | `Input` for one tick: buttons in a `u16` plus aim; `Travel`, `Destination` (menu and dev words on the wire), `Tune` | [controls](../../design/controls.md) |
| `camera.rs` | 908 | The simulation's eye: `eye`, `eye_under`, `ball`, air and water camera. Drawn camera is `view` | [camera](../engine/camera.md) |
| `aim.rs` | 4,160 | Every decision about where an ability goes. [list](sim-combat/classes-and-aim.md) | [aiming](../../design/aiming.md), CLAUDE.md |
| `moves.rs` | 2,703 | Move tables: `Move`, `Shape`, one module per class | [ability-spec](../../design/ability-spec.md), [kits](../../design/kits) |
| `class.rs` | 1,316 | `Class`, `ALL_CLASSES`, `ROTATION`, `MOVERS`, `Mechanic`, `Shadow`, `Structure`, `Mobility` | [ability-spec](../../design/ability-spec.md) |
| `oven.rs` | 3,798 | Every knob, live: `Scalar`, `MoveField`, `AirField`, `MonsterField`, `Edits`, `adopt`, `hash`, `emit`, `baked_files` | header; [architecture](../../design/architecture.md) |
| `tuning.rs` | 8,014 | The named, documented reading of each number, with why; sections by subject (movement, defence, per class, riding, water) | [feel-log](../../design/feel-log.md) |
| `tuned.rs` | 4,321 | GENERATED values: `SCALARS`, `AIR`, `MOVES`, `VIEW`. After a merge conflict keep both sides and bake | header |
| `replay.rs` | 1,181 | A fight as start plus inputs: `Start`, `Scene`, `Tape`, `VERSION` = 4 | [replays](../../design/replays.md) |

## Traps

- Peers must run the same knobs: the Oven's hash is in `World::checksum`.
- `state.rs` is too big to read whole. Grep for the function.
- `World::new()` seats two Bulwarks (`state.rs:2037`); a test or tool that means a mover must say so.
- Anything gameplay-affecting, animation clocks included, lives in `World` or it pops on rollback.
