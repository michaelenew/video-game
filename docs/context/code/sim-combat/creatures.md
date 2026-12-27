# Creatures and what they sense (simulation code)

The shared machinery for monsters and packs and one row per hand-built species. Bred creatures
(`breed/`) are in [sim-world](../sim-world.md); overview and state in
[creatures.md](../../creatures.md) and [hand-built](../../creatures/hand-built.md). Back to
[sim-combat](../sim-combat.md). Paths under `crates/sim/src/`. Recipe: [species.md](../../../design/species.md).

## Shared machinery

| Module | Lines | What it holds; main names | Document |
| --- | --- | --- | --- |
| `monster.rs` | 3,741 | A creature you fight and stand on: `Monster`, `Brain`, `Attack`, `Telegraph`, `step_with` (~3064), `glance` 2363, `choose` 2586, `take_hit` 2094, `resolve`/`surface_under` (standing on it), mounting | [monsters](../../../design/monsters.md) |
| `beast.rs` | 689 | Skeleton machinery: `Bone`, `Part`, `Leg`, `Pose`, `Rig`, breakables | [animation](../../../design/animation.md) |
| `species/mod.rs` | 1,159 | A species as data: `Species` (832), `SpeciesId`, `lookup`, `named`, `shown`, `COUNT` = 17, `MoveDecl`, `FightDecl` (376) | [species](../../../design/species.md) |
| `species/common.rs` | 507 | The numbers every creature has (size, speed, glance, topple) | |
| `climb.rs` | 724 | Legged creatures getting up and down ledges, as timed moves | header |
| `perception.rs` | 142 | What a creature's glance may sample: cone, reach, blind arc, line of sight | [bestiary](../../../design/bestiary.md) |
| `noise.rs` | 293 | Ring of loud things a hearing creature perceives | bestiary P5 |
| `pursuit.rs` | 167 | How any chase ends: `Terms`, `Why`, `Pursuit` | header |
| `temper.rs` | 136 | A beaten creature fought again, cleverer: overrides on brain knobs | [world](../../../design/world.md) |
| `hazard.rs` | 989 | Floor hazards (tar, web, smoke, burning, pull, steam, slag): one list, drawn and hit-tested | [hazards](../../../design/hazards.md) |
| `sign.rs` | 151 | Floor markers beyond a body's telegraph (lanes, lee) | header |
| `lore.rs` | 353 | Per-hunt region of the snapshot each fight lays out differently | header |
| `objective.rs` | 461 | A defended thing with health that can lose (Siegeshell's wall, Hornback cart) | bestiary P7 |
| `critter.rs` | 891 | Small bodies: `Critter`, `Critters`, `CritterKind`, `CritterMove` | [critters](../../../design/critters.md) |
| `pack.rs` | 1,809 | One mind, many bodies: `Pack`, `PackDecl`, `step` (979), ring and attack tokens | [critters](../../../design/critters.md) |
| `critcheck.rs`, `reachcheck.rs` | 335, 281 | Can every move touch something short; can a fighter reach that part | headers |
| `morph_seat.rs`, `appetite.rs` | 868, 167 | The morph in the snapshot; when it eats and what a meal lends | `docs/world/systems/morph-z.md` |
| `keep.rs` | 550 | Eggs, trophies, what you carry | [0022](../../../design/exploration/0022_crossbreeding.md) |
| `meadow.rs` | 1,013 | Far animals as 32-byte records outside the snapshot | [0039](../../../design/exploration/0039_many_lives.md) |
| `family/` | ~1,100 | One skeleton and gait, many species by proportions (`hound`); not registered | `docs/world/decisions/0106_bodies_by_family.md` |

## Species (`species/<name>/`, knobs in its `tuned.rs`)

Files where present: `mod` (body and moves), `mind` (brain), `fight` (rules on fighters), `rules`,
`baked` (generated animation tables).

| Id | Name | Notes | Design |
| --- | --- | --- | --- |
| 0 | `ridgeback` | First species; pinned bit for bit by `tests/ridgeback_pin.rs` | [monsters](../../../design/monsters.md) |
| 1 | `gnawers` | Pack of six and a leader | [gnawers](../../../design/creatures/gnawers.md) |
| 2 | `hornback` | Herd of eight and a bull; `ride.rs`, `signs.rs` | [hornback](../../../design/creatures/hornback.md) |
| 3 | `mireback` | Toad; tar floor | [mireback](../../../design/creatures/mireback.md) |
| 4 | `sandmaw` | Worm that hears | [sandmaw](../../../design/creatures/sandmaw.md) |
| 5 | `pair` | Two bonded cats | [the-pair](../../../design/creatures/the-pair.md) |
| 6 | `broodmother` | Spider with sac clock; `legs.rs` | [broodmother](../../../design/creatures/broodmother.md) |
| 7 | `veilstalker` | Cloaked; `fight.rs` is 2,650 lines | [veilstalker](../../../design/creatures/veilstalker.md) |
| 8 | `mantis` | Duellist with guard and parry; `habit.rs`, `sight.rs` | [mantis](../../../design/creatures/mantis.md) |
| 9 | `galewing` | Flying raptor; `flight.rs` | [galewing](../../../design/creatures/galewing.md) |
| 10 | `siegeshell` | Walks to a town wall; `gait.rs` | [siegeshell](../../../design/creatures/siegeshell.md) |
| 11 | `gnats` | Dev pack | header |
| 12 | `sentinel` | Dev creature for senses, hazards, objectives | header |
| 13 | `warden` | The opening's creature; uses the Ridgeback's body for now | [opening](../../../design/opening.md) |
| 14 | `lakestilts` | Wading herd; `defence.rs` | `docs/world/creatures/lakestilts.md` |
| 16 | `brackenmaw` | Ambush hunter; `take.rs` | `docs/world/creatures/brackenmaw.md` |

Species arenas are `arena/<name>.rs` ([sim-world](../sim-world.md)). Measure a body with
`cargo run -p sim --bin beastcheck -- --species <name>`.
