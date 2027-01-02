# Code map: the creature generator (`breed/`)

A genome becomes a body, gaits, moves and a brain; a search breeds the best for each place into a committed table; the
table's kinds are stocked in the world. All BUILT. Start at [the generator page](../../creatures/generator.md)
(commands, habitat, documents). Back to [sim-world](../sim-world.md). Paths are under `crates/sim/src/breed/`.

## Genome and body

| File | Lines | What it holds | Main items |
| --- | --- | --- | --- |
| `mod.rs` | 950 | The genome and its genes | `Genome` (stance, head, segments, limbs, minors, sliders, `form`, `mind`, `organ`), `Stance`, `HeadKind`, `Tail`, `Station` |
| `build.rs` | 2,890 | Genome to bones, part boxes, legs and a move set | `Body`, `Proportions`, `body`, `body_driven`, `body_flying`, `plan_body` (no flesh), `fleshed_body` |
| `build/flesh.rs` | 730 | Muscle, haunches, belly, neck, muzzle on those boxes | `worn_by` (gate), `FLESHED` (24 row numbers), `MUZZLE` |
| `build/organs.rs`, `build/trunk.rs` | 220 / 340 | Lamps and glands on a finished body; many-legged trunks | module headers |
| `posture.rs` | 1,500 | Balances the plan over its feet | `Posture`, `posture`, `bare` |
| `plan.rs` | 1,110 | Settles sliders to the plan, repairs what cannot stand, assesses | `Want`, `TORSO_SAY` |
| `shape.rs` | 690 | A body's shape as numbers, for telling kinds apart | `Shape`, `Plan`, `Silhouette`, `silhouette_distance`, `Figure` (trial) |
| `girth.rs` | 1,070 | Keeps the whole body out of rock, not only its middle | `Girth`, `Disc`, `way_round` |
| `archetypes.rs` | 1,260 | Hand-written genomes and what each drops | `CAST`, `EXAMPLES`, `vary`, `drops` |
| `cross.rs` | 1,140 | Breeding two, grafting a trophy, feeding, mutation | `breed`, `graft`, `feed`, `mutate`, `Rates`, `Trophy` |

## Motion, fighting and mind

| File | Lines | What it holds | Main items |
| --- | --- | --- | --- |
| `drive.rs` | 230 | One frame's pose as the builder reads it | `Drive` |
| `locomotion.rs` | 730 | Gait from speed and leg length (Froude number), footfalls | `at`, `drive`, `flight`, `repertoire`, `walking` |
| `strike.rs` | 2,400 | Every move as windup, strike and recovery, with its hit read off the swinging parts | `MoveSpec`, `Motion` |
| `actor.rs` | 1,250 | A creature stepped through time | `Actor` |
| `climb.rs` | 160 | Getting up and down ledges, from `crate::climb::profile` | `advance` |
| `place.rs` | 480 | The few questions a body asks of the ground (water, roof, wall) | `Place`, `Ground` |
| `verdict.rs` | 520 | Whether each move can be read and answered (bestiary contract) | `judge`, `read`, `Verdict` |
| `brain.rs` | 1,420 | Which move when; glances a reaction late; kept small as `Lean` | `Brain` (`new`, `glance`, `notice`, `think`, `act`, `keep`, `resume`) |
| `senses.rs` | 260 | What it can perceive | [cut-round-1](../../../world/creatures/generator/cut-round-1.md) |
| `mind.rs` | 200 | Seven behaviour genes (ambush and so on) | `Mind`, `Senses` |

## Magic, and special bodies

| File | Lines | What it holds | Specified by |
| --- | --- | --- | --- |
| `organ.rs` | 1,360 | Glow, spit, the eight magic schools on bodies and the look each wears. `School`, `Magic`, `Schools`, `Look`, `choose_look`, `indicators`, `grow` | [magic design](../../../world/creatures/magic/design.md) |
| `stone.rs` | 480 | The only school with its own attacks: stamp, crack, hurl | [stone.md](../../../world/creatures/magic/stone.md) |
| [`swarm.rs`](../../../../crates/sim/src/breed/swarm.rs) | 410 | Swarms fan out past a trunk as the cloud turns (`BreedSwarmFan`). A herd holds its heading (`HerdFan`). Check [`swarm_flow`](../../../../crates/sim/tests/swarm_flow.rs) on the floor and the lid. | [afford.md](../../../world/creatures/generator/afford.md) |
| `herd.rs` | 300 | Shelf herds part over a body length as a walker turns and scatter when struck. | `crates/sim/tests/herd.rs` |
| `quarry.rs` | 1,990 | A 40 m burrowing tail with 14 plates, one pool record (`--quarry`, and the live `--ambush` hunt, BUILT; only the intro film that first used it is paused; catalogue: `pass-breaker-monster`) | [quarry](../../../world/creatures/quarry/design.md) |
| `morph.rs` | 310 | The companion that becomes what it is fed: `Morph`, `changes` | [exploration 0022](../../../design/exploration/0022_crossbreeding.md) §12 |
| `rear.rs` | 200 | Egg, hatchling, rebellion, taming. Pure functions; nothing calls it | module header |

## Places, search, table and world

| File | Lines | What it holds | Main items |
| --- | --- | --- | --- |
| `habitat.rs` | 1,740 | A place as numbers, and the score of a genome in it | `Habitat`, `UNDERFALL`, `GREAT_WOOD`, `PLACES` (2), `Cell` (150 cells), `fit`, `RULES` (15), `terms` |
| `search.rs` | 2,040 | Breeds the best of each kind for each place and writes the table | `CONFIG`, `run`, `search`, `choose`, `Bred` |
| `bred.rs` | 1,670 | **GENERATED**: `TABLE`, 66 rows. Out of date with `search.rs` (the owner's call to re-bake) | `cargo run --release -p sim --bin generate` |
| `homes.rs` | 650 | `home` sets the wake point and leash. U07 guards the ford from a post near its `den`. | `Haunt`, `home`, `den`, `SETTLED`, `FORD_GUARD`, `TEACHER`, `perch` |
| `ecology.rs`, `ecology_place.rs`, `ecology_bake.rs` | 1,350 / 1,170 / 190 | Who eats whom, head counts, die-offs; dens and feeding grounds; the bake | [ecology.md](../../../world/creatures/generator/ecology.md) |
| `ecology_baked.rs` | 370 | **GENERATED**: `PLACED`, read by `homes` | `cargo run --release -p sim --bin ecology` |
| `marks.rs` | 130 | Genes place den mouths. [Stops](../../places/underfall-exchange.md#the-guards-post) leave the ford entrance clear. | `marks_of`; [marks.md](../../../world/creatures/marks.md) |
| `world.rs` | 3,540 | Eight live records, wounds, carcasses, wake and rest. On the Shelf, `balls_in` uses `swarm_members` for each target’s position on the live ground. A straggler can stand metres above the herd centre. | `LIVE`, `KINDS`, `WOOD_KINDS`, `Live`, `Pool` (`tend`, `hurt`, `shift`, `stirring`), `warm` |
| `../state/bred.rs` | 700 | How a bred creature's blows and a fighter's meet | module header |

## Programs

`cargo run -p sim --bin <name>`: `breedcheck` (rebuild the cast, lineages, move and gait sheets; modes in its header),
`generate` and `ecology` (re-bake the two generated files; do not run casually). Sheet scripts and pictures:
[drawing](../../creatures/drawing.md#sheet-and-picture-tools).
