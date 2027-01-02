# System components: the simulation's smaller modules (slice 2A, part 1)

One entry per piece, each with its own state. Format: [README](README.md). Written 2027-01-02 from each module's `//!` header and who imports it; "last touched" is the `git log -1` date of the main file. States marked "not verified" were not run.

### bit-masks
- is: a set of small indices (one bit per fighter, stone, critter or effect slot) sized from the capacity it counts, so a mask cannot fall behind the thing it counts
- aka: sim::bits, Bits, slot masks, stone mask, seat mask, the u8 mask bug
- kind: system
- state: BUILT (last touched 2026-12-31); used in sim (8 files) and hunt; state not verified beyond that
- lives: `crates/sim/src/bits.rs`
- needs: (none)
- used by: world-snapshot, kit-elementalist, lingering-effects
- try: `grep -rn "bits::" crates/sim/src | head`; `./scripts/test-all.py -p sim --only snapshot_fields`

### camera-eye
- is: where the eye is, in the simulation: the camera's position and what it points at, because the crosshair is the aim and the aim ray starts at the eye (`camera::eye`, `camera::eye_under` held under a cave's vault)
- aka: sim::camera, eye, eye_under, the camera in the sim, the eye held under a vault, air camera, camera bubble
- kind: system
- state: BUILT (last touched 2026-12-31); used by sim (13 files), view (9), eye, hunt, play, regions, sound; `tests/air_camera.rs` and `eye_bubble.rs` hold it
- lives: `crates/sim/src/camera.rs`; `crates/sim/tests/air_camera.rs`; `crates/sim/tests/eye_bubble.rs`; [camera page](../engine/camera.md)
- needs: terrain-queries
- used by: aiming, camcheck-tool, eye-quick-picture, play-sight-modes, camera-rig
- try: `cargo run -p view --example camcheck`; `./scripts/test-all.py -p sim --only air_camera,eye_bubble`

### creature-climb
- is: how a creature with legs goes up a ledge or down off one, as a move that takes frames and throws nothing (the owner 2026-10-21: every monster needs a get-up and get-down move, so that the hunter gets a window)
- aka: sim::climb, get up, get down, getting up and getting down, ridgeback on the box, ledge climb (creature)
- kind: system
- state: BUILT (last touched 2026-12-31); used by sim (15 files), game, eye, hunt; a fighter's own climbing (ledges, wall-jump) is NOT this, see `jump-courses`
- lives: `crates/sim/src/climb.rs`; `crates/sim/tests/ledge.rs`; `crates/sim/tests/ledge_fall.rs`; `crates/sim/tests/ledges.rs`
- needs: terrain-queries, world-snapshot
- used by: bred-moves-and-brain, hand-built-monsters, creature-boxes-drawn
- try: `./scripts/test-all.py -p sim --only ledge,ledge_fall,ledges`

### floor-hazards
- is: floor hazards as one small fixed list in the hunt's `Lore`: tar, web, smoke, burning ground, a sinkhole's pull, vented steam, slag; the same list is drawn and hit-tested, and feet, creatures, the aiming ray, perception and the renderer all read it
- aka: sim::hazard, Floor, bestiary P4, tar pools, smoke (blocks sight), slag, sinkhole pull, hunt machinery, P4
- kind: system
- state: BUILT (last touched 2026-12-31); used by sim (25 files), hunt (5), game, eye; `tests/hazards.rs`
- lives: `crates/sim/src/hazard.rs`; `crates/sim/tests/hazards.rs`; [hunt machinery (P4)](../../design/hazards.md)
- needs: hunt-lore-room, terrain-queries
- used by: aiming (`sight_clear` reads smoke), perception-filter, hand-built-monsters, eye-draws-things
- try: `./scripts/test-all.py -p sim --only hazards`

### lingering-effects
- is: what a move leaves behind after it ends (a fire pillar that grows where you put it, a drain field that punishes standing still), as records that outlive the move; the Elementalist's stones are deliberately NOT here
- aka: sim::effects, Effect, fire pillar, drain field, things a move leaves behind
- kind: system
- state: BUILT (last touched 2026-12-31); the most imported module of the list (59 sim files, 9 game, 6 view, 4 hunt); `tests/effects.rs`
- lives: `crates/sim/src/effects.rs`; `crates/sim/tests/effects.rs`; `crates/hunt/tests/effects_headroom.rs`
- needs: world-snapshot, hit-resolution
- used by: kit-elementalist, kit-blood-mage, kit-dual-mage, cataclysm-debris, hit-body-fx
- try: `./scripts/test-all.py -p sim --only effects`; `./scripts/test-all.py -p hunt --only effects_headroom`

### cataclysm-debris
- is: what a structure breaks into when the Elementalist's Cataclysm destroys it: several pieces each with a real velocity fanned out in a cone along the aimed line (a shotgun, not a bomb), stepped frame by frame
- aka: sim::debris, Cataclysm debris, structure shrapnel, stone pieces
- kind: system
- state: BUILT (last touched 2027-01-02); `tests/debris.rs` and `tests/cataclysm.rs`; the owner-facing look is in the game crate
- lives: `crates/sim/src/debris.rs`; `crates/sim/tests/debris.rs`; `crates/sim/tests/cataclysm.rs`
- needs: kit-elementalist, world-snapshot, lingering-effects (inferred from its header)
- used by: kit-elementalist, sound-cues
- try: `./scripts/test-all.py -p sim --only debris,cataclysm`

### input-controls
- is: one tick of player input (`Input`): click attacks, WASD move, space jump, shift dodge and nothing else (one key, one verb), mirroring `docs/design/controls.md`
- aka: sim::input, Input, controls, buttons, the input word, shift is dodge, control budget
- kind: system
- state: BUILT (last touched 2026-12-31); imported by every crate that plays (67 sim files, hunt 17, net 17, game 13, tell 13)
- lives: `crates/sim/src/input.rs`; [controls](../../design/controls.md); [0001 control budget](../../design/exploration/0001_control_budget.md); [0007 core kits](../../design/exploration/0007_core_kits.md)
- needs: (none)
- used by: world-snapshot, replay-tape, net-rollback-session, play-text-game, hunt-scripted-hunter, tell-prose-rig
- try: `grep -n "pub struct Input" crates/sim/src/input.rs`

### egg-and-trophies
- is: what a hunter carries and the morph's food chain: every creature has an egg that lies near it; walking into it picks it up and the creature hunts the carrier until it is beaten or the carrier falls and drops the egg; a beaten creature drops trophies picked up the same way
- aka: sim::keep, Keep, the egg, trophy, carry, what you carry, the morph's first use of breeding (0022 section 12)
- kind: system
- state: BUILT (last touched 2026-12-31); used by sim (21), game (6), play (5), tend; `tests/keep.rs`, `morph.rs`, `morph_meal.rs`; the morph's state is `morph-creature`
- lives: `crates/sim/src/keep.rs`; `crates/sim/tests/keep.rs`; `crates/sim/tests/morph_meal.rs`; [0022](../../design/exploration/0022_crossbreeding.md)
- needs: world-snapshot, bred-creatures
- used by: morph-creature, morph-companion, novice-recruit-kit, tend-morph-reader
- try: `./scripts/test-all.py -p sim --only keep,morph,morph_meal`

### hunt-lore-room
- is: the hunt's own fixed room in the snapshot: one small region each fight lays out differently (the Mireback's tar pools, the Sandmaw's noise ring, the Veilstalker's footfalls, the Siegeshell's vents), because only one fight is loaded at a time
- aka: sim::lore, Lore, per-fight scratch in the snapshot, the lore cell list
- kind: system
- state: BUILT (last touched 2026-12-31); used by sim (38 files); `tests/lore.rs`
- lives: `crates/sim/src/lore.rs`; `crates/sim/tests/lore.rs`; [hunt machinery (lore)](../../design/hazards.md)
- needs: world-snapshot
- used by: floor-hazards, noise-ring, defended-objectives, hand-built-monsters
- try: `./scripts/test-all.py -p sim --only lore,snapshot_fields`

### noise-ring
- is: noise as a simulated and drawn thing: a fixed ring of loud events in the hunt's `Lore` (footfall, landing, dodge, hit, Rush, stone, shield, quake) that a creature which hears can perceive
- aka: sim::noise, bestiary P5, noises, what creatures hear, the ring of noises
- kind: system
- state: STALE header, code BUILT (last touched 2026-12-31): its `//!` still says "the game has no sound", which has not been true since `crates/sound` (it means the game did not *play* sound when it was written); the sim ring is unaffected
- lives: `crates/sim/src/noise.rs`; `crates/sim/tests/senses.rs`
- needs: hunt-lore-room, perception-filter
- used by: hand-built-monsters, perception-filter
- try: `./scripts/test-all.py -p sim --only senses`
