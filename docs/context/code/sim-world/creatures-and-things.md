# Code map: hand-built creatures, packs, the morph, drops and salvage

The creatures written by hand as tables, the shared machinery that runs them, and what lies on the floor. All BUILT.
Back to [sim-world](../sim-world.md). The cast and its documents: [hand-built](../../creatures/hand-built.md).

## Species (`species/`)

`species/mod.rs` (1,160) defines `Species`, `SpeciesId` (`COUNT` 17; 15 is unregistered) and the lookup.
`species/common.rs` (510) is the numbers every creature has. Most folders hold `mod.rs` (skeleton and parts),
`fight.rs` or `rules.rs`, `mind.rs`, `tuned.rs` (GENERATED knob values) and some `baked.rs` (GENERATED baked poses).
Specification: [species.md](../../../design/species.md), one page each in `docs/design/creatures/`.

| Folder | Note |
| --- | --- |
| `ridgeback`, `gnawers`, `hornback`, `mireback`, `sandmaw`, `pair`, `broodmother`, `veilstalker`, `mantis`, `galewing`, `siegeshell` | The eleven hunts (valley content: proof of mechanics, not the new world's) |
| `brackenmaw` | The Underfall's ambush hunter; `take.rs` is its taking of a Lakestilt |
| `lakestilts` | The wading herd on the Underfall's lake |
| `gnats`, `sentinel`, `warden` | Dev pack, dev creature for hazards and senses, the old opening's keeper |

## Shared creature machinery

| Module | Lines | What it holds | Specified by |
| --- | --- | --- | --- |
| `monster.rs`, `beast.rs` | 3,740 / 690 | The body, moves, mind and riding; bones and parts | [monsters.md](../../../design/monsters.md) |
| `climb.rs` | 720 | Creatures getting up and down ledges as a move | module header |
| `critter.rs`, `pack.rs` | 890 / 1,810 | Small bodies (48 bytes, `MAX_CRITTERS`) and one brain for a pack | [critters.md](../../../design/critters.md) |
| `family/` | 1,100 | One hand-made skeleton, many species by a table of proportions. IN USE: the Brackenmaw is a cut of `family/hound.rs` and the Lakestilts are drawn from the wader cut | [decision 0106](../../../world/decisions/0106_bodies_by_family.md) |
| `meadow.rs` | 1,010 | Far animals as 32-byte records outside the snapshot; `UNDERFALL` herds | [exploration 0039](../../../design/exploration/0039_many_lives.md) |
| `perception.rs`, `noise.rs` | 140 / 290 | What a glance may see and hear | [bestiary.md](../../../design/bestiary.md) |
| `pursuit.rs` | 170 | How a chase ends, for every creature | module header |
| `temper.rs` | 140 | A beaten creature fought again, cleverer | [world.md](../../../design/world.md) §4 |
| `hazard.rs`, `sign.rs`, `objective.rs`, `lore.rs` | 990 / 150 / 460 / 350 | Floor hazards; floor warnings; a defended thing that can lose; the hunt's room in the snapshot | [hazards.md](../../../design/hazards.md), [arenas.md](../../../design/arenas.md) |
| `reachcheck.rs`, `critcheck.rs` | 280 / 340 | Can a floor fighter hit that part; can every move hit something short | `--bin beastcheck`, `--bin critcheck` |

## Drops, eggs, the morph

| Thing | Where | What it does |
| --- | --- | --- |
| Eggs and trophies on the floor | `keep.rs` (550): `Item`, `Loose` (8 slots), `Keep`, `PART`, `part_of` | An egg rouses its creature onto the carrier; a kill leaves one part per species. `PART` is marked a placeholder in the code. |
| Drops by genome | `breed/archetypes.rs` `drops` | What a genome's body would give. The animal drop design waits for the owner ([drops-proposal](../../../world/creatures/drops-proposal.md)). |
| The morph | `breed/morph.rs`, `morph_seat.rs` (870, in the snapshot, a seat each), `appetite.rs` (when it eats, what a meal lends) | `--morph`; [morph-z](../../../world/systems/morph-z.md), [bytes-plan-morph](../../../world/systems/bytes-plan-morph.md) |
| Breeding a morph in | `breed/cross.rs` `feed` | A trophy is a generation |

## The wreck and what you carry

| Module | Lines | What it holds | Specified by |
| --- | --- | --- | --- |
| `underfall/wreck.rs` | 170 | The wagon's solids on the landing (`HULK`) | [wreck8](../../../world/wreck8/README.md) |
| `salvage.rs` | 630 | The Novice and its kit: `Piece`, `Weapon`, `Armour`, `Carry`, `WRECK` (8 pieces); weapons never break (owner, 2027-01-02), armour wears, salves | [cut-c](../../../world/systems/cut-c.md) |
| `wreck.rs` | 250 | Read-only view of it for the game: `Camp`, `offer_line` | same |
| `underfall/orders.rs` | 90 | The dying hunter's lines | [open20](../../../world/open20/README.md) |
