# Classes, moves and aim

Which file holds each class, and every function in `aim.rs`. What the kits are and their state is
[classes/kits.md](../../classes/kits.md). Back to [sim-combat](../sim-combat.md). Paths under
`crates/sim/src/`.

## Each class's code

Every class also has: its move module in `moves.rs`, its `<name>_move` in `state.rs`, a tutorial
hall in `tutorial/<name>.rs`, and a kit document in [kits](../../../design/kits).

| Class | `moves.rs` | Own modules | Elsewhere | Instrument |
| --- | --- | --- | --- | --- |
| Champion | `champion` ~774 | none | `state.rs` momentum and chains; `state/lasting/champion.rs`; `class.rs` | `--bin frametable` only |
| Shadow Reaver | `reaver` ~962 | `shadow.rs` (1,036: echo, order, throw, dash) | `class.rs` `Shadow`; `state.rs` tally; `state/lasting/reaver.rs` | `--bin tally`, example `reavercheck` |
| Elementalist | `elementalist` ~1540 | `stones.rs` (1,226: her solid structures), `bolt.rs` (beam and fire), `gust.rs` (air), `debris.rs` (Cataclysm shards), `vise.rs` | `state/lasting/elementalist.rs`; `class.rs` `Structure` | `--bin elemental` |
| Blood mage | `blood` ~1337 | `ground.rs` (patches she owns), `thorns.rs` (ability), `effects.rs` | `state/bleeds.rs`, `state/thorns.rs`, `state/lasting/blood.rs` | `--bin essence`, example `kitcheck` |
| Dual mage | `dual` ~1144 | `dual.rs` (867: the two bars, tiers, hops, wings) | `state/lasting/dual.rs` | `--bin goad` |
| Bulwark (not a mover; not a player class) | `bulwark` ~1078 | `bulwark.rs` (the shield's stored weight) | | `--bin weight` |

`effects.rs` (2,607): everything a move leaves behind for any class: `EffectKind` (101), `Effect`
(1137), `MAX_EFFECTS`, the Lever's phases, `Pillar`, fire-ball size and speed.

`moves.rs` shared items: `Move`, `Shape`, `Plane`, `SLOTS`, `clicks`, `key_click`, `ability`,
`slots`, `binding`, `shape`, `hand` (one-armed moves), `charge`, `lingers`, `reactivates`,
`puts_out`, `get`, `Move::aim` (367). Frame data: `cargo run -p sim --bin frametable`.

## `aim.rs`: the only place a target is decided

Enforced by `tests/one_aim.rs`; rules in [aiming.md](../../../design/aiming.md) and the CLAUDE.md
table. Line numbers in [`aim.rs`](../../../../crates/sim/src/aim.rs):

| Need | Functions (line) |
| --- | --- |
| The one raycast | `sight` 791, `sight_for_attack` 812, `terrain_sight` 2337 |
| Where a cast leaves the body | `origin` 278, `hand_origin` 725, `across` 706 |
| Six kinds of path | `grounded_path` 969 (`grounded_kept` 988), `skillshot_path` 1106, `swing_path` 1514, `behind_path` 1232, `mechanic_path` 2387, `racing_path` 2448 |
| What a path runs into | `first_along` 3439, `through` 3463, `every_along` 3485 |
| Height under the crosshair | `stands_at` 326, `standing_middle` 297, `swing_stands` 465, `stoop` 1624 |
| Ability-specific lines | `twin_lance_path` 1245, `thorns_mark` 1287, `vise_path` 1311, `chain_next` 1364, `overhead` 1206, `lotus_path` 2404, `bear_lands` 2511, `planted_ahead` 2488, `lever_*` 2771-3041, `rise_dir`/`rise_to` 3953-3980, `plunge_dir` 4039, `iron_path` 3768 |
| Where a body is sent | `blink_to` 1910, `flurry_dash_to` 1945, `hop_to` 1979, `shadowstep_to` 2667, `phase_to` 2555, `walk_toward` 3887, `standable` 3865, `settle` 4057, `kept_up`/`kept_along` 3105 |
| Is it there, can it be seen | `line_clear` 2100, `room_along` 2110, `sight_clear` 2129, `in_view*` 2160-2250, `on_screen` 2187, `off_look` 2233, `clear_between` 1877, `pointing_at` 1705, `pointing_at_disc` 1792, `column_on_sight` 1821 |
| Run backwards (bots, rehearsal) | `look_onto` 1742, `look_onto_closely` 1755 |
| Shadow copies | `shadow_faces` 3198, `copied_swing` 3249 |
| Water | `soaked` 1177, `swing_afloat` 1573 |

Never write `camera::eye`, `look_dir()` or a ray test outside `aim.rs` and `math.rs`.
