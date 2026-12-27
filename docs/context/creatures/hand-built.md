# Hand-built creatures: species tables, monsters, packs

These are not made by the generator. The valley's monsters prove the mechanics and are **not** the new world's content
([lead-brief](../../world/lead-brief.md)). Back to [creatures](../creatures.md).

## The monsters (BUILT)

- A creature is a table: `Species` in `crates/sim/src/species/<name>/`; drawn from `crates/game/src/species/<name>.rs`.
  Recipe: [species.md](../../design/species.md).
- Ridgeback, Gnawers, Hornback (and its escort), Mireback, Sandmaw, the Pair, Broodmother, Veilstalker, Mantis,
  Galewing, Siegeshell. Plus Lakestilts and Brackenmaw below, and dev species (gnats, sentinel, warden).
- Start a fight: `cargo run --release -p game -- --hunt <creature>`. [review.md](../../design/review.md) is the way
  through them all, with numbers and open questions.
- The contract and cast: [bestiary.md](../../design/bestiary.md). The standard: [monster-design.md](../../design/monster-design.md).
  The Ridgeback in depth: [monsters.md](../../design/monsters.md).
- One design each in `docs/design/creatures/`; build plans (history) in `docs/design/plans/`.
- Small bodies and pack brain: [critters.md](../../design/critters.md) (`crates/sim/src/critter.rs`, `pack.rs`).
- Shared machinery: `monster.rs` (brain), `beast.rs` (skeleton), `perception.rs` (what a glance may see), `temper.rs`,
  `lore.rs`, [hazards.md](../../design/hazards.md); creatures that leave their range,
  [exploration 0023](../../design/exploration/0023_roaming.md).

## The Underfall's two (BUILT)

- **Brackenmaw** (ambush hunter): `crates/sim/src/species/brackenmaw/`, drawn grown at runtime by
  `crates/game/src/brackenmaw.rs`. [page](../../world/creatures/brackenmaw.md), [shore hunt](../../world/creatures/shore-hunt.md)
  (`fight --shore`). Re-tuned 2026-12-23; how hard it should be is the owner's question.
- **Lakestilts** (wading herd): `crates/sim/src/species/lakestilts/`, drawn by `waders.rs`, far herds `far_waders.rs`,
  far-away simulation is the Meadow (`crates/sim/src/meadow.rs`). [page](../../world/creatures/lakestilts.md).
- Body families (one skeleton, many species): `crates/sim/src/family/`,
  [decision 0106](../../world/decisions/0106_bodies_by_family.md).
- Designed, not built: [Motes](../../world/creatures/motes.md), [Strider](../../world/creatures/strider.md), and the rest of
  [web-underfall.md](../../world/creatures/web-underfall.md) (not adopted by the owner).

## Sculpted and grown models for the cast (BUILT)

- Ridgeback, Galewing and Mantis have models: `crates/game/assets/{ridgeback,galewing,mantis}.glb`, built by
  `art/<name>/build.py` on `art/lib/creature.py` ([art/README](../../../art/README.md)). Never edit the file.
- The rule-based growing learnt from them: explorations [0025](../../design/exploration/0025_painted_in_motion.md) §14,
  [0030](../../design/exploration/0030_a_target_body.md), [0031](../../design/exploration/0031_two_more_targets.md)
  (`game/src/{grown,anatomy,carapace,horns}.rs`).
- Measuring tools: `cargo run -p sim --bin beastcheck` (climb geometry), `--bin critcheck` (hitting small bodies),
  `cargo run -p hunt --bin fight` (the scripted hunter's report).
