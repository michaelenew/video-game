# Code map: every place module

Level data as tables, in centimetres, plus a few rules that fill places. All BUILT unless marked. Back to
[sim-world](../sim-world.md). State and owner direction: [places](../../places.md).

## The Underfall and the bowl (`underfall/`)

The per-part table is on [the Underfall page](../../places/underfall.md#code-map-cratessimsrcunderfall-map-plan-in-modrs-plan-and-stock).
What it does not say:

| Module | Lines | Main items |
| --- | --- | --- |
| `underfall/mod.rs` | 300 | `plan` (calls every part's `put`), `stock`, `stock_whole` (herd only, for tests), `HERD_HOME`, `DEN`, `LOOP` |
| `underfall/growth.rs` | 2,530 | Rule-filled plant table: `KINDS`, `Plant`, `density`, fields (`height`, `glow`, `damp`, `lee`, `trodden`, `rock`), `keep_clear`, `vantages`, `table`, `solids`, `drawn` |
| `underfall/course.rs`, `seam.rs` | 2,400 / 390 | The climb up the fall; [course8](../../../world/course8/README.md), [climb25](../../../world/climb25/README.md) |
| `underfall/bowl.rs` | 2,170 | The bowl's land and ring; [bowl30](../../../world/bowl30/README.md) (the code holds the numbers) |
| `underfall/stops.rs` | 1,200 | [Stops along the way](../../../world/stops7/README.md) leave the [guard’s path](../../places/underfall-exchange.md#the-guards-post) clear |
| `underfall/trail.rs`, `signs.rs` | 190 / 110 | The hurt Brackenmaw's trail (in the snapshot); drawn-only herd prints |

Specification: [underfall-sections.md](../../../world/underfall-sections.md), [atlas.md](../../../design/atlas.md).

## The camp and the Shelf

| Module | Lines | What it holds | Specified by |
| --- | --- | --- | --- |
| `harrow/mod.rs` | 170 | The hunters' camp map: `plan`, `Spot` (`ARRIVAL`, `TEACHER`, `BY_FIRE`), edge ring | [harrow](../../../world/first-hour/harrow/README.md) |
| `harrow/{land,wall,camp,fence,trees}.rs` | 170 / 410 / 220 / 60 / 200 | Land; the city wall with its shut gate; tents and fire; yard fence; tree groves | same |
| `shelf/mod.rs` | 70 | The list of parts on the Underfall's lid: `parts`, `put` | [shelf-r1](../../../world/shelf-r1/) |
| `shelf/{mat,tumble,peg,peak,way,kit}.rs` | 180 / 210 / 190 / 290 / 160 / 460 | Tussock mat, rock ridge, the 44 m stump, mountain and stair, worn path; `kit` is hash plus outline filled with rock | same, and [status](../../../world/status/shelf.md) |
| `shelf/open/` | about 700 | Throwaway lures, one file each (bones, thicket, seep, nest, hole), `fauna` homes and the `run` (hunter chasing two quarry). PAUSED with the Shelf (2026-12-23) | [shelf-r4](../../../world/shelf-r4/), [the-run](../../../world/creatures/the-run.md) |

## Arenas (`arena/`)

Each file is one table. Start one with `--arena <name>`. Recipe: [arenas.md](../../../design/arenas.md).

| Group | Files (lines) | What they are | Specified by |
| --- | --- | --- | --- |
| Hunt arenas | `proving_ground` 60 (Ridgeback, versus, dummy), `gnawers` 90, `hornback` 140, `mireback` 110, `sandmaw` 100, `pair` 80, `broodmother` 150, `veilstalker` 150, `mantis` 90, `galewing` 170, `siegeshell` 140 | One fight each | `docs/design/creatures/<name>.md` §11 |
| The older opening | `warden` 260 | A floating island from cell to keep (`--hunt warden`) | [opening.md](../../../design/opening.md) |
| Training yard | `yard` 70 | The camp's own floor, where challenge courses run | module header |
| Valley town | `hearth` 680, `ring` 90 | The town (`BUILDINGS`, `PROPS`, `TREES` tables) and its fighting yard | [valley.md](../../../design/valley.md) |
| Valley reaches | `mouth` 130, `bank` 90, `shelves` 140, `pinewood` 120, `saddle` 120, `highlands` 50 | Stretches of the road; `highlands` is the Ridgeback's room | same |
| Valley sights | `wood` 760, `spire` 1,020, `heights` 1,120, `deep` 500, `stations` 550, `waterfall` 290, `gully` 90 | Great Wood, the Needle tower, High Plane, caves, raised creature rooms, jump pieces | [exploration 0019](../../../design/exploration/0019_spire_wood_and_the_deep.md) |
| Jump courses | `climb` 1,420 | Ten: `COURSES` (stair, causeway, spiral, falls, slalom, fork, waterfall, spire, gulf, reach) | [courses.md](../../../design/courses.md) |
| Tutorial halls | `hall` 250 | One hall per class, built from the tutorial's table | [tutorials.md](../../../design/tutorials.md) |
| Versus | `stages` 540 (four duel stages), `hills/` (delta, glacier, gorge, henge, quarry; `sizes` makes three sizes of each), `kilnworks` 550 (five points) | Rules are `versus.rs` (`STAGES`, 20) | [versus.md](../../../design/versus.md) |
| Dev rooms | `range` 160, `lab` 100, `bench` 170 | One of everything; movement measuring; single hops | module headers |

## Courses, targets and tutorials

| Module | Lines | What it holds |
| --- | --- | --- |
| `course.rs` | 290 | Jump course rules: route, checkpoints, clock, fall reset |
| `coursecheck.rs` | 200 | Searches inputs to ask whether a class can clear a hop: `cargo run --release -p sim --bin courses` |
| `targets.rs`, `targetcourses.rs` | 1,190 / 900 | The timed break-the-targets challenge courses: rules, then tables. [plan](../../../world/first-hour/plan.md) |
| `tutorial/` | about 2,350 | Room-by-room tutorials, `mod.rs` and one file per class |

## The intro's scene parts (behind developer flags; the intro's art review is not this week (focus week); its scene plays in Story; not paused as a system)

See [intro scene](../../first-hour/intro-scene.md) for flags and films.

| Module | Lines | What it holds | Specified by |
| --- | --- | --- | --- |
| `heave.rs` | 1,500 | Ground breaking into plates along a `Line` as a burrower passes; only `Heave` is in the snapshot | [exploration 0046](../../../design/exploration/0046_ground_that_breaks.md) |
| `heave/scenery.rs` | 1,020 | Thrown clods and toppled trees, a function of the line | same |
| `cart.rs`, `cart_shape.rs` | 700 / 100 | The harpoon sledge: what is kept (`Cart`, `Iron`) and its sizes | [cart brief](../../../world/intro/briefs/cart.md) |
| `irons.rs` | 600 | Two harpoons, their lines and the pull | same |
| `breed/quarry.rs` | 1,990 | The burrowing tail ([breed](breed.md)) | [quarry design](../../../world/creatures/quarry/design.md) |

### Opening Oven settings

For the opening, `CartTowTransfer` shifts the cable from bank to prow over
6 m. The [fairlead](../../../../crates/sim/src/cart_shape.rs) sits 2 m above the
cart origin. In the [bowl](../../../../crates/sim/src/underfall/bowl/failure.rs),
`HeaveBowlLead` starts the rise 150 m before the run ends. The first 4 m
on each side of the fault break immediately (`HeaveFaultHalf`). Beyond
that, `HeaveShelfDelay` and `HeaveScarpDelay` add 1.75 and 1.25 frames per
metre on the overhang and steep bank respectively. The copse probes select
the upper land. Formation marks only steer the recorded approach.
