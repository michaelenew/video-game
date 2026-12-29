# The accepted world plan: what it promises that is not built

Back to [roadmap](../roadmap.md). Source: [world-engagement.md](../../design/plans/world-engagement.md)
(accepted 2026-12-06), with the owner's dated rulings. Where its premise, order of work or seat rules
differ from newer words, take [intent.md](../intent.md) and
[direction.md](../../world/first-hour/direction.md). The plan's phases (§8) were never formally
closed; treat their exit tests as not run.

## The stack of floors (§5)

- "A level is a floor": caves under the ground, the Shelf as a floor over the Underfall. PARTLY BUILT:
  a second land over the first, with holes you fall through (merged 2026-12-26, `atlas.rs` `Upper`,
  used by the bowl over the pit). Any number of floors, and the planned proof (a shaft and tunnel
  under ground you can walk on, in the valley's Sinks), are not built; the valley is now scrap.

## Many lives (§3d)

- Animals simulated differently by distance. PARTLY BUILT as the pool of four awake bred creatures
  (`crates/sim/src/breed/world.rs`) and `crates/sim/src/meadow.rs`. Design note:
  [0039 many lives](../../design/exploration/0039_many_lives.md). How far the note was followed is not
  verified.

## The phases (§8)

| Phase | What it promised | State |
| --- | --- | --- |
| 0 · The rig | Play tool, exam, report, the owner's first 20-minute calibration | Play tool BUILT ([operations.md](../operations.md)); a calibration against the owner is not recorded (state not verified). |
| 1 · First ten minutes of the Underfall | A far, middle and near question; a hunt to watch | BUILT, as a roofed pit, a climb and a recruit. |
| 2 · Many lives and floors | See above | PARTLY. |
| S0, S1 · The Shelf's premise, the ride up | "The Moorings" chosen; the Strider ridden to the Stem | S0 done; the ride and the Strider are not built; the Shelf is PAUSED. |
| 3 · Underfall's first hour | A camp, a whole district, about ten species, a skyfall | Not built; the order in roadmap §2 stands instead. |
| 4, S2 · Both tiers whole | About thirty animals a tier, three great ones | OWED in the plan; not scheduled. |
| 5 · Polish pass | Both tiers start to end | OWED in the plan. |
| 6 · The next tier and the way down | Designed from scratch | Not to be begun before phase 5. |

- Owner checks in §8 ("half an hour a week, recorded"): no record of them was found (not verified).

## Rulings in the plan that still promise something

| Ruling | Date | State |
| --- | --- | --- |
| "An opening cutscene" | 2026-12-15 | [Live fight rehearsal](../first-hour/intro-scene.md). The film and transition are open. |
| Columns are giant trees seen from the floor above; canopies lit by crystals | 2026-12-15 | Crystals and trees built; the view from above, state not verified. |
| Rubble that can later be cleared so the player explores more of the tunnels | 2026-12-16 | OWED, "leave room". |
| Several stops the player can take in any order, some of which come find them | 2026-12-16 | Partly (stops by rule, `underfall/stops.rs`). |
| Visible climbs the player cannot make yet, with something on top | 2026-12-19 | Principle for every early place; [places.md](../places.md). |
| Each place has a dominant magic school that its nature and animals share | 2026-12-19 | Genes and place themes built; only stone attacks. |
| One sign of something with intent in the Underfall (the spiral) with a maker | 2026-12-19 | Maker not built. |
| Later, a town with contracts, a colosseum, rewards for hunting | 2026-12-15 | Not planned in detail. |
| Kingdom as contrast; monsters that replenish; regions joined as in story MMOs | 2026-12-23 | Direction only. |

## Older "for later" lists

- [world.md](../../design/world.md) §7-8 (the valley's plan, 2026-09): no open terrain, no story, no
  economy, creatures not meeting. The world plan above wins where they differ.
- [regions.md](../../design/regions.md): region netcode is built and tested, but the game's session is
  still GGRS. Carrying creatures and effects in outcomes is the next step it names.
