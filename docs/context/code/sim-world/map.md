# Code map: the maps, the ground, and what moves on it

Three maps share one system: a plan of places is composed once into an atlas of 16 m tiles, and every ground question
goes through `arena::Terrain`. All BUILT. The valley's content is SCRAP as a base for new work (owner, 2026-12-26) but
its code is in use. Back to [sim-world](../sim-world.md). Specification: [atlas.md](../../../design/atlas.md),
[arenas.md](../../../design/arenas.md).

## The map system

| Module | Lines | What it holds | Main items |
| --- | --- | --- | --- |
| `atlas.rs` | 1,140 | Places laid on one map, sorted into tiles; doorways; a second land over the first | `Plan`, `PlanPlace`, `Atlas`, `Upper`, `Hole`, `Near`; `valley()`, `underfall()`, `harrow()`, `of(ArenaId)`; `TILE_M` |
| `arena/mod.rs` | 3,840 | What an arena is (a table of solids, floor, starts) and every ground query | `Arena`, `ArenaId` (`COUNT` 96), `Solid`, `Shape` (box, round, turned), `Material`, `Terrain` (`near`, `around`, `along`, `resolve`, `ground_under`, `relief_at`, `hangs`, `on_land`, `water_depth_at`, `solids`), `lookup`, `named`, `for_species`, `MAX_SOLIDS` 64, `MAX_SOLIDS_FRONT` 160 |
| `arena/rim.rs` | 210 | The bank of land outside a fight's walls that keeps everyone in | `Rim`, `Grain` |
| `arena/relief.rs` | 230 | Smooth bumps on an arena's flat floor, one short table per arena that has them | `Bump`, `of`, `height_at` |
| `edge.rs` | 80 | Ring round a small map that sets you back inside (bowl and camp) | `Stretch`, `past`, `hold` |
| `water.rs` | 720 | Wading and swimming by depth, from the one depth question | `water::too_steep`; spec is the module header |
| `lazy.rs` | 40 | Every table built on first use, so a test can see none is built mid-frame | `table`, `note`, `built` |
| `region.rs` | 250 | Hexagon regions for netcode bookkeeping; `advance` reads none of it | `Regions`, `Grid`; [regions.md](../../../design/regions.md) |

## Drifts and vents

A drift is a box whose place is a function of the frame number. A vent is an updraft.

| Thing | Where | Notes |
| --- | --- | --- |
| Drift rules | `drift.rs` (400 lines): `Drift`, `Kind` (includes `Ridden`), `attached`, `carry` | Not in the snapshot, not in `shift`. `tests/drifts.rs`. |
| Drift tables | `arena/{wood,spire,heights,stages,kilnworks}.rs`, `arena/hills/`, `underfall/{course,seam}.rs`, `shelf/kit.rs` | Put on a map through `Atlas::drifts`; a versus stage's through `versus::drifts`. |
| Vent type and lookup | `valley.rs`: `Vent`, `vents`, `vent_at`, `vent_on`, `vent_middle` | A place lists its vents in `valley::Place::vents`; a stage in `versus::Stage::vents`. |
| Ridden slabs and light that catches a faller | `catch.rs` (700 lines) | [climb22](../../../world/climb22/README.md) |
| Glide pods | `glide.rs` (150 lines) | Three pods hang (two on great trunk limbs, one low over the long root) (`PODS`, `LAID` = true); drawn by a stopgap (`game/src/pod_stopgap.rs`). [trunks23](../../../world/trunks23/README.md) |

## The valley (`valley.rs`, `valley/`)

| Module | Lines | What it holds | Main items |
| --- | --- | --- | --- |
| `valley.rs` | 670 | What a place is: kind, seams between places, vents, waystone gates, cairns, the journey | `Place`, `Seam`, `Vent`, `Crag`, `Journey`, `rooms`, `START`; [valley.md](../../../design/valley.md) |
| `valley/layout.rs` | 1,030 | Where every place sits, the roads, and what grows (forest scatter) | `Room`, `ROOMS`, `PASSES`, `plan`, `road`, `growth`, `WOODS`, `crag`, `cairn`, `hall_at` |
| `valley/land.rs` | 1,680 | The ground between places as a height function (used by the other two maps as well) | `Land`, `Way`, `Pad`, `Mound`, `ridge`, `rise`, `Sample` |
| `valley/open.rs` | 820 | Playing the map as one world: the frame of reference follows the fighters | module header; `World::shift` |
| `valley/trees.rs` | 1,250 | **Tree generator**: grows a tree where it stands from the ground and its neighbours | `grow`, `Kind` (Sentinel, Elder, Strangler), `Site`, `Tree`; [exploration 0019](../../../design/exploration/0019_spire_wood_and_the_deep.md) |
| `valley/ranges.rs` | 700 | Creatures out on the open land, each range a place with no walls | `Range`, `RANGES` (17), `Temperament`, `FIRST` 40, `MORE` 64 |
| `valley/roam.rs` | 530 | Creatures leaving home to follow somebody; steering round obstacles; swimming after them | `way_toward`, `detour`, `ground_step_as`, `Swim`; [exploration 0023](../../../design/exploration/0023_roaming.md) |
| `valley/sight.rs` | 320 | Where sleeping creatures are seen from far off, from the frame number alone | `Sight`, `herd`, `wander`, `roam`, `stand` |
| `valley/dragon.rs` | 230 | The Sleeper: a mountain shaped like a sleeping beast, added to the land's height | `lift`, `here`, `arches`; data `valley/sleeper.bin`, made by `scripts/sleeper/` |

Fight-space measuring (how many moves a distance is) is `fightspace.rs` (280 lines), run by
`cargo run --release -p sim --bin fightspace`; specification [fight-spaces.md](../../../design/fight-spaces.md).
