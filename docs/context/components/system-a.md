# System components: the simulation's smaller modules (slice 2A, part 1)

One entry per piece, each with its own state. Format: [README](README.md). Written 2027-01-02 from each module's `//!` header and who imports it; "last touched" is the `git log -1` date of the main file. States marked "not verified" were not run.

### bit-masks
- is: Small sets of indices sized from the capacity they count, so a mask cannot fall behind the thing it tracks. Worth a look before hand-rolling flags for fighters, stones or effects.
- aka: sim::bits, Bits, slot masks, stone mask, seat mask, the u8 mask bug
- kind: system
- state: BUILT
- lives: `crates/sim/src/bits.rs`
- needs: (none)
- try: `grep -rn "bits::" crates/sim/src | head`; `./scripts/test-all.py -p sim --only snapshot_fields`

### camera-eye
- is: Where the eye and camera are in the simulation, which matters because the crosshair is the aim and the aim starts at the eye; it holds the eye down under a cave's roof. Use it rather than computing an eye position anywhere else.
- aka: sim::camera, eye, eye_under, the camera in the sim, the eye held under a vault, air camera, camera bubble
- kind: system
- state: BUILT
- lives: `crates/sim/src/camera.rs`; `crates/sim/tests/air_camera.rs`; `crates/sim/tests/eye_bubble.rs`; [camera page](../engine/camera.md)
- needs: terrain-queries
- try: `cargo run -p view --example camcheck`; `./scripts/test-all.py -p sim --only air_camera,eye_bubble`

### creature-climb
- is: How a legged creature goes up or down a ledge as a move that takes time and throws nothing, giving the hunter a window. Could serve any new creature needing to cross height. A fighter's own climbing is a different entry.
- aka: sim::climb, get up, get down, getting up and getting down, ridgeback on the box, ledge climb (creature)
- kind: system
- state: BUILT
- lives: `crates/sim/src/climb.rs`; `crates/sim/tests/ledge.rs`; `crates/sim/tests/ledge_fall.rs`; `crates/sim/tests/ledges.rs`
- needs: none
- try: `./scripts/test-all.py -p sim --only ledge,ledge_fall,ledges`

### floor-hazards
- is: Hazards on the floor such as tar, web, smoke, burning ground, sinkhole pulls, steam and slag, as one small list that is drawn and hit-tested alike. Could drive any terrain-based fight mechanic.
- aka: sim::hazard, Floor, bestiary P4, tar pools, smoke (blocks sight), slag, sinkhole pull, hunt machinery, P4
- kind: system
- state: BUILT
- lives: `crates/sim/src/hazard.rs`; `crates/sim/tests/hazards.rs`; [hunt machinery (P4)](../../design/hazards.md)
- needs: hunt-lore-room, terrain-queries
- try: `./scripts/test-all.py -p sim --only hazards`

### lingering-effects
- is: What a move leaves behind after it ends, such as a growing fire pillar or a drain field that punishes standing still. Could support any ability with a lasting area.
- aka: sim::effects, Effect, fire pillar, drain field, things a move leaves behind
- kind: system
- state: BUILT; the Elementalist's stones are deliberately separate
- lives: `crates/sim/src/effects.rs`; `crates/sim/tests/effects.rs`; `crates/hunt/tests/effects_headroom.rs`
- needs: world-snapshot, bit-masks, move-tables, terrain-queries
- try: `./scripts/test-all.py -p sim --only effects`; `./scripts/test-all.py -p hunt --only effects_headroom`

### cataclysm-debris
- is: The pieces a structure breaks into when the Elementalist's big blast destroys it, flung in a cone like a shotgun. Worth a look for any destructible scenery.
- aka: sim::debris, Cataclysm debris, structure shrapnel, stone pieces
- kind: system
- state: BUILT
- lives: `crates/sim/src/debris.rs`; `crates/sim/tests/debris.rs`; `crates/sim/tests/cataclysm.rs`
- needs: kit-elementalist, world-snapshot, lingering-effects (inferred from its header)
- try: `./scripts/test-all.py -p sim --only debris,cataclysm`

### input-controls
- is: One tick of player input: click attacks, WASD move, jump and dodge, one key per verb. Worth checking before adding any new control.
- aka: sim::input, Input, controls, buttons, the input word, shift is dodge, control budget
- kind: system
- state: BUILT
- lives: `crates/sim/src/input.rs`; [controls](../../design/controls.md); [0001 control budget](../../design/exploration/0001_control_budget.md); [0007 core kits](../../design/exploration/0007_core_kits.md)
- needs: (none)
- try: `grep -n "pub struct Input" crates/sim/src/input.rs`

### egg-and-trophies
- is: What a hunter carries: each creature's egg lies near it and the creature hunts whoever takes it until beaten; a beaten creature drops trophies picked up the same way. Could support any carry-and-chase or collection loop.
- aka: sim::keep, Keep, the egg, trophy, carry, what you carry, the morph's first use of breeding (0022 section 12)
- kind: system
- state: BUILT; the morph's own state is a separate entry
- lives: `crates/sim/src/keep.rs`; `crates/sim/tests/keep.rs`; `crates/sim/tests/morph_meal.rs`; [0022](../../design/exploration/0022_crossbreeding.md)
- needs: world-snapshot
- try: `./scripts/test-all.py -p sim --only keep,morph,morph_meal`

### hunt-lore-room
- is: A small fixed region of saved state that each fight lays out its own way, such as tar pools or a noise ring, since only one fight is loaded at a time. Could hold the special state of any new fight.
- aka: sim::lore, Lore, per-fight scratch in the snapshot, the lore cell list
- kind: system
- state: BUILT
- lives: `crates/sim/src/lore.rs`; `crates/sim/tests/lore.rs`; [hunt machinery (lore)](../../design/hazards.md)
- needs: world-snapshot
- try: `./scripts/test-all.py -p sim --only lore,snapshot_fields`

### noise-ring
- is: Noise as a simulated and drawn thing: footfalls, landings, hits and quakes create loud events that a creature which hears can react to. Could support stealth and sound-driven creatures.
- aka: sim::noise, bestiary P5, noises, what creatures hear, the ring of noises
- kind: system
- state: BUILT; its header wrongly says the game has no sound, which is stale
- lives: `crates/sim/src/noise.rs`; `crates/sim/tests/senses.rs`
- needs: hunt-lore-room
- try: `./scripts/test-all.py -p sim --only senses`
