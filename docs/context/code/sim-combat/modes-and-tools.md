# Modes, courses, carried things, netcode-side modules, tools

Back to [sim-combat](../sim-combat.md). Paths under `crates/sim/src/`. All BUILT unless said.

## Modes and courses

| Module | Lines | What it holds; main names | Document |
| --- | --- | --- | --- |
| `versus.rs` | 588 | Versus stage rules: `Stage`, `Way`, `Hill`, `STAGES` (20), King of the Hill and five-point | [versus](../../../design/versus.md) |
| `fightspace.rs` | 282 | A fight place measured in reaches and jumps: `reach`, `jump`, `measure` | [fight-spaces](../../../design/fight-spaces.md) |
| `targets.rs` | 1,193 | Break-the-targets rules: `Course`, `Target`, `Medal`, hints (`Hint`, `Glyph`, `hints` ~574) | [first-hour plan](../../../world/first-hour/plan.md) |
| `targetcourses.rs` | 897 | The challenge course tables: `COURSES` (23, line 201), medal percentages | [dictionary](../../../world/first-hour/courses/dictionary.md) |
| `course.rs` | 289 | Jump courses (no creature): route of hops, tiers, gates | [courses](../../../design/courses.md) |
| `coursecheck.rs`, `search.rs` | 200, 1,153 | Can this class clear that hop, found by searching input programs | [courses](../../../design/courses.md) |
| `envelope.rs` | 750 | What each class can do with its feet, played in the lab | [courses](../../../design/courses.md) |
| `tutorial/` | ~2,600 | One hall per class; tables per class; `tutorial::of` | [tutorials](../../../design/tutorials.md) |

## Things in the world

| Module | Lines | What it holds | Document |
| --- | --- | --- | --- |
| `drift.rs` | 398 | Boxes that move, a function of the frame number: `Drift`, `carry`; never in the snapshot | CLAUDE.md, `tests/drifts.rs` |
| `glide.rs` | 147 | Seed pods that carry you on a glide; two are hung (`PODS`, `LAID` = true; the header of `tests/glide.rs` still says they are not on the map) | `docs/world/trunks23/README.md` |
| `catch.rs` | 697 | Slabs that rise when ridden; lit rests that draw a faller back | `docs/world/climb22/README.md` |
| `water.rs` | 718 | Wading, swimming, diving, shots through water | [water-bodies](../../../world/water-bodies/README.md) |
| `edge.rs` | 83 | Closing a small map with a ring that sets you down inside | header |
| `cart.rs`, `cart_shape.rs`, `irons.rs` | 703, 97, 595 | The war sledge, its solid shape, its two harpoons. Intro work, PAUSED 2026-12-26 | `docs/world/intro/briefs/cart.md` |
| `heave.rs`, `heave/` | 2,520 | Ground that breaks under a burrower, clods and trees. PAUSED; see [open-work](../../engine/open-work.md) | [0046](../../../design/exploration/0046_ground_that_breaks.md) |
| `salvage.rs`, `wreck.rs` | 627, 254 | The Novice's kit and the caravan's wreck | `docs/world/systems/cut-c.md` |

## Netcode-side modules in `sim` (nothing here changes a fight's rules)

| Module | Lines | What it holds | Document |
| --- | --- | --- | --- |
| `region.rs` | 252 | Overlapping hexagon book-keeping; `advance` never reads it | [regions](../../../design/regions.md) |
| `crowd.rs` | 341 | Aggregates of far players, fed to `advance_with` | [0018](../../../design/exploration/0018_crowds.md) |
| `group.rs` | 193 | Two groups' worlds merging and splitting | [0029](../../../design/exploration/0029_networking_at_scale.md) |

## Binaries (`cargo run -p sim --bin <name>`, add `--release` where noted)

| Name | What it prints |
| --- | --- |
| `frametable` | Every move's frame data, on-block and on-hit advantage, aim kind |
| `bake_tuning` | Writes `tuned.rs` and each species' `tuned.rs`; `-- --set id=value` to set first |
| `beastcheck` | What a creature measures against jumps; `-- --species <name>` |
| `critcheck` | Where each move touches a small body at 1-5 m; `-- --species gnats --kind queen` |
| `envelope` (release) | What each class can do with its feet; `-- jump gaps flat search`, `--class Name` |
| `courses` (release) | Every hop of every jump course per class; `-- climb drift --budget 1500` |
| `fightspace` (release) | One line a place, in reaches and jumps; `-- --plan <name> > x.svg` |
| `breedcheck` | What the builder makes of the cast and lineage drift (`feathers`, `mantis`, `drift`) |
| `generate` (release) | Runs the creature search, writes `breed/bred.rs`; `--dry`, `--print`, `--rounds`, `--seed` |
| `ecology` (release) | Where each bred kind lives, writes `breed/ecology_baked.rs` and docs data; `--dry` |
| `essence` | Blood mage pools, drinks, grey and reach |
| `elemental` | Elementalist holds, costs and crack distances |
| `goad` | Dual mage bars under scripts; `-- alternate` for one, frame by frame |
| `tally` | Reaver mark scripts; `-- pattern` for one |
| `weight` | Bulwark shield weight scripts |

`cargo run -p sim --example <name>`: `blow_trace` (every class against every body, as numbers),
`who_it_hits`, `kitcheck` (Blood), `reavercheck`, `shotplan` (which frame to film a `SHOT_PRESS`
script), and map or cost tools for places (`bowl_map`, `bowl_escape`, `bowlcost`, `underfall_map`,
`growthmap`, `roof_table`, `coursedump`, `family`).
