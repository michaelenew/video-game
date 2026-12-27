# The map system, the valley, arenas, versus stages and courses

The map system (tiles, land, streaming) is shared by all three maps and is current. The valley's own ground and look are
SCRAP as a base for new work (owner, 2026-12-26); its code is the parts bin. Stand-alone arenas are tables of boxes and
are current. None of this needs rebuilding.

## The map system (current, used by every map)

| Thing | State | Where |
| --- | --- | --- |
| Atlas: places on one map, 16 m tiles, hidden boxes, second land | BUILT | [atlas.md](../../design/atlas.md), `sim/src/atlas.rs` (`Plan`, `Atlas::compose`, `valley()`, `underfall()`, `harrow()`, `of`) |
| `arena::Terrain`: every question about the ground (`near`, `around`, `along`, `resolve`, `ground_under`, `hangs`, `on_land`) | BUILT | `sim/src/arena/mod.rs` |
| Land: a height function; ground steeper than `terrain_steepest` is a wall | BUILT | `sim/src/valley/land.rs` |
| Rims: a fight's edge is a bank of land, not a tall box | BUILT | [arenas.md](../../design/arenas.md) 1a, `arena/rim.rs`, `tests/rim.rs` |
| Drifts: moving boxes (lifts, ferries), a function of the frame number | BUILT | `sim/src/drift.rs`, `tests/drifts.rs` |
| Relief bumps on an arena floor; round and turned solids | BUILT | `arena/relief.rs`, `arena/mod.rs` `Shape` |
| Edge ring that sets you back inside a small map | BUILT | `sim/src/edge.rs` |
| Playing the map as one world (frame shifts between places) | BUILT | `sim/src/valley/open.rs`, `tests/valley.rs` |

`MAX_SOLIDS` (64) holds only for an arena fought alone. The valley's map is 41 places (five of them
the class halls) and 16 doorways (`sim/src/valley/layout.rs` `plan`).

## The valley (SCRAP as a base, still shipped under "Explore")

[valley.md](../../design/valley.md) is its specification. It is finished content with tests (`tests/valley.rs` walks every
road). Parts worth taking: grown trees (`valley/trees.rs`, `arena/wood.rs`), roaming and ranged creatures
(`valley/roam.rs`, `ranges.rs`), far sightings (`sight.rs`), the Sleeper mountain (`dragon.rs`), updraft vents, the town
drawing code (`game/src/town.rs`), class halls ([tutorials.md](../../design/tutorials.md), `arena/hall.rs`).

| Area | File |
| --- | --- |
| Where places sit, what grows | `valley/layout.rs` |
| Hearth, the Ring (PvP yard) | `arena/hearth.rs`, `arena/ring.rs` |
| Reaches | `arena/{mouth,bank,shelves,pinewood,saddle,highlands}.rs` |
| Great Wood, Needle, High Plane, Deep (caves) | `arena/{wood,spire,heights,deep}.rs` |
| Stations (odd-ground creatures as jump-section midpoints), waterfall climb, gully | `arena/{stations,waterfall,gully}.rs` |

`arena/shelves.rs` (a valley reach) is not the Underfall's Shelf (`sim/src/shelf/`).

## Stand-alone arenas (BUILT)

- Start any with `--arena <name>` (names are the arena's name, lower case, spaces as underscores). Recipe for a new one: [arenas.md](../../design/arenas.md) section 4.
- Hunt arenas: one per built creature, in `arena/<creature>.rs`; also `proving_ground.rs` and `warden.rs` (the older opening, a floating island).
- Dev rooms: `range.rs` (one of everything), `lab.rs` (movement measuring, `cargo run -p sim --bin envelope`), `bench.rs` (single hops).

## Jump courses (BUILT, older than the challenge courses)

- Ten: stair, causeway, spiral, falls, slalom, fork, waterfall, spire, gulf, reach. `arena/climb.rs`, `course.rs`, [courses.md](../../design/courses.md).
- Do not confuse with the challenge courses (timed target breaking, BUILT 2026-12-27): `targets.rs`, `targetcourses.rs`, run in `arena/yard.rs` inside the camp. Plan: [first-hour/plan.md](../../world/first-hour/plan.md).

## Versus stages (BUILT)

- Twenty entries in `sim/src/versus.rs` `STAGES`: four floating duel stages (`arena/stages.rs`), five King of the Hill maps in three sizes each (`arena/hills/`), one five-point map (`arena/kilnworks.rs`). Spec: [versus.md](../../design/versus.md).
- Each names its pit, hill, vents, drifts and promised `ways`; every way is walked by every mover (`tests/versus.rs`) and held to fight-space rules (`tests/fight_space.rs`, `cargo run --release -p sim --bin fightspace`).
- `scripts/versus-check.sh` is the pinned check.
