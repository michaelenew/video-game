# Places, and everything that makes places

There are three maps (the Underfall with the bowl over it, the hunters' camp, and the older valley) and a set of
stand-alone arenas (hunts, jump courses, versus stages, dev rooms). New work goes on the Underfall, the bowl and the
camp. Hearth and the valley are not to be built on. There is no general generator for places yet: it is owed, and the
rule-based pieces to build it from are listed below. State words: BUILT means on the working line. Dates are 2026.

## The deeper pages

| Page | Read it when |
| --- | --- |
| [places/underfall.md](places/underfall.md) | you touch the pit, the bowl on top of it, the climb up the fall, or the roof |
| [places/underfall-lessons.md](places/underfall-lessons.md) | you design or generate any place, or plan the place generator |
| [places/valley-and-arenas.md](places/valley-and-arenas.md) | you touch the map system, the valley, an arena, a versus stage or a course |
| [places/world-docs.md](places/world-docs.md) | you are looking inside `docs/world/` and want to know what is current |

## Owner's direction that governs places

- SCRAP (2026-12-26): "Nope. Hearth sucks ... not hearth, and not the valley. We will pick the valley apart for scrap to make a better world." Reuse its code and parts, not its ground or look. [direction.md](../world/first-hour/direction.md).
- New settled places are a camp under a city wall whose inside is not built; challenge courses stand there, never on a road (same file).
- OWED (2026-12-27): a generator for places, "leaning on the lessons of the underfall", as part of "build the thing that builds the thing" (also creatures). If a generated thing is not good enough, improve the generator; do not hand-build one instance. Source: the owner to the coordinator; not yet written into a design document. Lessons: [places/underfall-lessons.md](places/underfall-lessons.md).
- Fill places by rule with knobs, then tune by looking; hand-place only landmarks ([teeming-by-rule.md](../world/teeming-by-rule.md)).
- The draw is "what's up there / out there", resisted by challenges, paid at once ([lures-brief.md](../world/lures-brief.md), [world-engagement.md](../design/plans/world-engagement.md)). That plan's other sections predate the change of 2026-12-26; check dates.
- Start dense; natural terrain has natural shape; the ground is intricate; every ledge can be grabbed; nothing that is not asked for gets built (details in the lessons page).

## The places

| Place | State | How to start it | Where |
| --- | --- | --- | --- |
| Underfall: the roofed pit you wake in, with the climb up the great fall out of it | BUILT; stream idle (2026-12-27) | `--underfall`, `?underfall` (add `--novice`) | `crates/sim/src/underfall/` |
| The bowl: the land above the pit, on the same map, 190 m up | BUILT, merged 2026-12-26; faults open | walk out of the climb, or `SHOT_AT` | `underfall/bowl.rs`, [bowl33](../world/bowl33/README.md) |
| The Shelf: mountain, peg and stair, lures and nine animals on the pit's roof | PAUSED 2026-12-23; partly overtaken by the bowl | same map | `crates/sim/src/shelf/`, [status](../world/status/shelf.md) |
| The hunters' camp under Harrowgate's wall, with the training yard where courses run | BUILT. [Camp and western pasture](first-hour/pasture.md) | Graduate in Story for the free camp. Courses on the front screen opens training directly. | `crates/sim/src/harrow/`, `arena/yard.rs`, [plan](../world/first-hour/harrow/README.md); PLANNED, measured 2027-01-02: [the Span, a free-standing viaduct gap only the class moves cross (12.0 m at +2.0 m, measured: a directed Recruit crosses the plan's first 9.0), and the Recruit's courses](../design/plans/camp-shelf.md) (the wall cannot carry it: a Recruit already climbs it to 12-23 m); **BUILT 2027-01-02: the east arrival and the through road** (the rise at (86,-17) m, 45.5 s to the saddle; the Span, courses and trainees still PLANNED); the yard's mouth is open to the road and the captain stands in it, pointing a newcomer west ([picture](../world/first-hour/answers/captain_points.jpg)): [the walk THROUGH the camp, what is passed, the minutes](../design/plans/camp-before-the-hunt.md) |
| The valley: Hearth, reaches, Great Wood, Needle, High Plane, Deep, ranges | SCRAP (2026-12-26); still ships under "Explore" on the front screen | that menu | `crates/sim/src/valley/`, `arena/` |
| Hunt arenas, versus stages, jump courses, dev rooms | BUILT | `--arena <name>`, `--hunt <creature>` | `crates/sim/src/arena/` |

**Harrowgate pasture.** The cart tracks follow a [rounded saddle](../../crates/sim/src/harrow/land.rs) beyond camp. Extending the raised roadbed into the meadow makes a straight green bank steep enough to block the walk home.
Check [the walk from below the bend](../../crates/sim/tests/harrow.rs) with `--test harrow every_mover_can_walk_straight` and look across the feeding ground from both sides in daylight.

**Harrowgate boundary.** [The landing test](../../crates/sim/tests/harrow.rs) walks back from every edge return. From the northwest, walk through the gap between the two northern tents to the camp road. The forecourt wall cuts off the route north of the tents.

## Things that already make places (do not write these again)

| Thing | What it does, state | Where |
| --- | --- | --- |
| Growth table | BUILT. Trees, rocks, logs, bushes, reeds, bones and ferns placed by habit rules over the land's fields; one table, pinned by a hash | `underfall/growth.rs` (`HABITS`, `density_at`, `relax`, `table`) |
| Crystals and roof geology | BUILT. Ribs, cracks, folds and hollows as tables, crystals clustered on them | `underfall/geology.rs` (`CRACKS`, `GREAT`, `FOLDS`), `underfall/crystals.rs` (`table`) |
| Grown trees | BUILT. Grows a tree where it stands from the ground and its neighbours (pipe model, roots) | `valley/trees.rs` `grow`, `arena/wood.rs` |
| Forest scatter | BUILT (on scrap land). Jittered 6 m grid with a density per reach | `valley/layout.rs` `growth`, `WOODS`, `SPACING` |
| Land as a height function | BUILT. Ways, pads, mounds, ridges, crags, rims | `valley/land.rs`; second land over a first: `atlas.rs` `Upper` |
| Outlines as data | BUILT. One polygon that collision, drawing and light all follow | `underfall/{rent,lip,ledge,crag}.rs` |
| Stops by rule | BUILT. A small place every 40 m along a way, its kind chosen by the ground | `underfall/stops.rs` |
| Shelf kit | BUILT. Hash plus outline filled with rock | `shelf/kit.rs` |
| Bowl mounds | BUILT. 500-odd mounds from named parts, moved by editing one block | [bowl32](../world/bowl32/README.md), `docs/world/bowl32/mounds.py` |
| Ground that breaks into plates, thrown earth, felled trees | BUILT; it runs in the Underfall's wake (the west bank heaves twice: `heave/pit.rs`, `tests/underfall_pit.rs`) and behind `--heave`; the intro: the intro's art review is not this week (focus week); its scene plays in Story; not paused as a system (coordinator, 2027-01-02); the system is the one to use for any body under the ground, the pass breaker included ([ground break](first-hour/ground-break.md)); catalogue: `heave-plates` | `heave.rs`, `heave/scenery.rs`, [0046](../design/exploration/0046_ground_that_breaks.md) |
| Creature generator's picture of a place | Describes the Underfall and Great Wood to the generator | [generator/places.md](../world/creatures/generator/places.md) |

**Harrowgate ground impacts.** Outside the training yard the [atlas](../../crates/sim/src/atlas.rs) asks [the camp](../../crates/sim/src/harrow/land.rs) for the dry, walkable surface. Camp and wheel tracks take hits on earth, the pasture on grass. Water, steep rock and built surfaces keep their materials.
Check with `--test harrow the_meadow_is_grass`. The client paints from the same road line and varies the edges with grass and stones.

## Standards a place is handed over to

- [level-design.md](../design/level-design.md) L1-L13: the goal seen first, camera room, clear starts, scale against the whole kit, height reached with everyone's moves, a blocker commits.
- [delivery.md](../design/delivery.md) D1-D7: stages with checkpoints, play check, load it, report, name the principles followed.
- [fight-spaces.md](../design/fight-spaces.md) F1-F8: fight places measured in class moves. `cargo run --release -p sim --bin fightspace` (`sim/src/fightspace.rs`); enforced for versus stages by `sim/tests/fight_space.rs`.
- The Bulwark is never sized for in a movement section; tests loop over `class::MOVERS` (CLAUDE.md).
- A position stored in the snapshot goes into `World::shift`; ground questions go through `arena::Terrain` (CLAUDE.md).

## Tools for looking at a place

| Command | What it does |
| --- | --- |
| `cargo run -p view --example camcheck -- <arena> "x,z,from; ..."` | Walks a fighter along stops with the game camera and fails if the camera is cramped, snaps or cuts walls |
| `./scripts/places.sh target/p 'x,z[,y][@yaw,pitch];...' [args]` | Several places photographed in one game start; for looking only |
| `./scripts/screenshot.sh out.png [seconds]` with `SHOT_AT`, `SHOT_EYE`, `SHOT_YAW` | One headless picture; the one to hand over. Needs `./scripts/setup-tools.sh shot` |
| `./scripts/reel.sh`, `./scripts/profile.sh` | A film of frames; frame cost and heaviest meshes (`--profile`) |
| `cargo run --release -p sim --example growthmap -- x0 x1 z0 z1 ppm out.ppm` | Plan picture of the growth table; also `bowl_map`, `underfall_map`, `roof_table` in `crates/sim/examples/` |
| `cargo run -p look --example atlas` (or `skies`, `cover`) | The valley from above; every sky; the grass |
| `crates/eye` | Small plain processor-drawn picture from a fighter's camera, for agent testers |
| `crates/play` (+ `.claude/agents/blind-playtester-*`) | Text-command playtest rig; blind walks are logged under [playtests](../world/playtests/) |
| `crates/hunt` | Scripted hunter and fight report |
| `crates/regions` | Netcode ledger of checksums per map region; not a place-making tool |
| `crates/tend` | Reads the morph in the wreck for the rig and game; not a place-making tool |

`tests/spawns.rs` checks that starts are clear. F7 opens the Oven for feel numbers; level tables are not in it.

## How places are drawn

- `game/src/stream.rs`: distance loading of a map's pieces and far forms; anything remembered in world coordinates must move when the map origin does.
- `game/src/forms.rs` and `forms/`: what a box is drawn as (masonry, dyke, log, ledge, lid, bluff, cavern ...), always inside its box. [forms.md](../design/forms.md).
- `game/src/town.rs`: Hearth drawn from the same tables as its collision (`arena/hearth.rs` `BUILDINGS`, `PROPS`, `TREES`). Scrap ground, reusable code.
- `game/src/growth.rs` draws trees to 420 m and low growth to 130 m. Bowl and camp dressing: `bowl_ground.rs`, `bowl_grass.rs`, `bowl_trees.rs`, `camp_wall.rs`, `camp_things.rs`, `camp_grass.rs`.
- Skies, palettes and edges: `crates/look` (`skies.rs`). Lit judgement only (`palette::lit`).
