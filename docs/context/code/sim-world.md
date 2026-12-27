# Code map: the world half of `crates/sim`

The simulation crate holds everything that is true of the world: the three maps, the ground, every arena, the creature
generator and the things lying about. It is all BUILT (on the working line) unless a row says otherwise (checked
2026-12-27). Classes, moves, aiming, the tuning store (the Oven) and versus rules are in
[sim-combat.md](sim-combat.md). Back to the [index](../README.md).

Paths below and on the deeper pages are under `crates/sim/src/` unless they start with `crates/`, `docs/` or `scripts/`.
Sizes are lines, rounded.

## The pages

| Page | One line |
| --- | --- |
| [sim-world/map.md](sim-world/map.md) | The atlas, `arena::Terrain`, land, rims, water, drifts, vents, the valley, growing trees. |
| [sim-world/places.md](sim-world/places.md) | Every place module: the Underfall and bowl, camp, Shelf, every arena, courses, tutorials, the intro's broken ground and cart. |
| [sim-world/breed.md](sim-world/breed.md) | The creature generator, file by file, with its bins. |
| [sim-world/creatures-and-things.md](sim-world/creatures-and-things.md) | Hand-built species tables, monsters, packs, herds, the morph, eggs and drops, the wreck and salvage. |
| [sim-world/tests-places.md](sim-world/tests-places.md) | Which test holds what for maps, places and water. |
| [sim-world/tests-creatures.md](sim-world/tests-creatures.md) | The same for creatures, drops, broken ground and the cart. |

Written already, not repeated here: [places](../places.md), [creatures](../creatures.md),
[Underfall](../places/underfall.md), [maps, valley and arenas](../places/valley-and-arenas.md),
[generator](../creatures/generator.md), [drawing](../creatures/drawing.md), [hand-built](../creatures/hand-built.md),
[intro scene](../first-hour/intro-scene.md). Drawing lives in `crates/game`, not here.

## Where to go for a targeted change

| To change | Go to |
| --- | --- |
| What is solid, or what the ground is at a point | `arena/mod.rs` `Terrain` ([map](sim-world/map.md)) |
| Which places are on a map and where | `valley/layout.rs` `plan`, `underfall/mod.rs` `plan`, `harrow/mod.rs` `plan` |
| Something in the pit, the bowl or on the lid | `underfall/`, `shelf/` ([places](sim-world/places.md)) |
| What grows on the Underfall | `underfall/growth.rs` (`HABITS`, `density`, `table`) |
| The camp or the training yard | `harrow/`, `arena/yard.rs` |
| A moving box or an updraft | the place's own `Drift` or `Vent` table ([map](sim-world/map.md#drifts-and-vents)) |
| What a bred creature's body looks like | `breed/build.rs`, `breed/build/flesh.rs`, `breed/posture.rs` ([breed](sim-world/breed.md)) |
| Where bred creatures live, and which wake | `breed/homes.rs`, `breed/ecology_baked.rs` (generated), `breed/world.rs` |
| A hand-built monster's numbers | `species/<name>/tuned.rs`, edited through the Oven (F7) |

## Traps that cost time

- `underfall/mod.rs` `plan` is the one list of everything on the Underfall's map, the Shelf and the bowl included. A
  part whose `put` is not called there does not exist in the game.
- `arena.solids` is one place's own table. On a map, ask `arena::Terrain` (CLAUDE.md, "The valley is one map").
- A new position in the snapshot goes into `World::shift`; a new one in the creature pool into `Pool::shift`.
- `breed/bred.rs` and `breed/ecology_baked.rs` are generated files; the first is out of date with its generator and
  must not be re-baked in passing (see [creatures](../creatures.md), "Known faults").
- `arena/shelves.rs` (a valley reach) is not the Shelf (`shelf/`). `underfall/wreck.rs` (the wagon's shape) is not
  `wreck.rs` (what lies there and is carried).
- `crates/sim/tests/deep.rs` tests the valley's caves, not the Underfall.
