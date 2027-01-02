# Look components: the Underfall's light and water, `look` (slice 2A, part 2)

Format: [README](README.md). Dates are `git log -1` dates of the main file.

### look-cave-light
- is: the light of a roofed place as data: the Underfall is a pit under a roof with two holes (owner 2026-12-16), so the sky's light is not the light under it; and where the sun gets through a hole in a roof (`lightwell`: a pure function from the rent's outline to a lit patch)
- aka: look::cave, look::lightwell, roofed light, sun through the roof, rent outline, light well
- kind: look
- state: BUILT (last touched 2026-12-31); the outline is `sim::underfall::rent::OUTLINE`; `tests/rent.rs`, `roof.rs`
- lives: `crates/look/src/cave.rs`; `crates/look/src/lightwell.rs`; `crates/sim/tests/rent.rs`; [roof light plan](../../world/roof/light-plan.md)
- needs: underfall-pit-roof
- used by: sky-and-fog, underfall-bowl (conceptual: the bowl's roof light is drawn from it by the game, the sim place does not read it), bowl-ground-colour
- try: `cargo run -p look --example roof` (if absent, `cargo run -p eye --example roof`)

### look-crystals
- is: the crystals of the pit's roof as colour and light (a table, step 2 of the light plan), and the lesser crystals strewn along the faults (owner 2026-12-25: "roof is pretty sparse of crystals")
- aka: look::crystal, look::strew, roof crystals, lesser crystals, the strew
- kind: look
- state: BUILT (last touched 2026-12-31); drawn by the game's roof modules (worker B)
- lives: `crates/look/src/crystal.rs`; `crates/look/src/strew.rs`; [roof light plan](../../world/roof/light-plan.md)
- needs: underfall-pit-roof, look-cave-light
- used by: underfall-pit-roof (conceptual: the roof's crystals get their colour from here, the sim roof does not read it), underfall-climb (conceptual: the climb's lit stones are drawn with them, the sim course does not read them)
- try: `cargo run -p look --example cover`

### look-lights-and-pods
- is: the column of light over a thing lying about (the recruit's kit and the morph's parts, to find it across the basin), the lights of the one-minute climb (the slabs that rise, the rests' crystals dark until reached), and the seed pods as colour, light and motion
- aka: look::beacon, look::climb, look::pod, beacon, climb lights, pod glow, column of light, loot beacons, one gold light, loot light
- kind: look
- state: BUILT (last touched 2026-12-31); drawn by `game::climblight` and its `light.wgsl`
- lives: `crates/look/src/beacon.rs`; `crates/look/src/climb.rs`; `crates/look/src/pod.rs`; [loot beacons (one gold)](../../world/loot/README.md)
- needs: glide-pods, underfall-climb, novice-recruit-kit (conceptual: the beacon lights a kit lying about, no code read)
- used by: underfall-climb (conceptual: the climb's lights are drawn from it by the game, the sim climb does not read it), lit-way-look, eye-draws-things
- try: `cargo run -p look --example cover`

### look-water
- is: the Underfall's falls as water that falls, and the bowl's river as water that flows: the colours and numbers `game::river`, `river.wgsl` and the fall draw, sRGB unlit and fogged (the owner 2026-12-23: not a rigid thing shaped like a waterfall)
- aka: look::fall, look::river, waterfall look, great fall, river colours
- kind: look
- state: BUILT (last touched 2026-12-31); the water's rules are `water-beast` and the water bodies docs
- lives: `crates/look/src/fall.rs`; `crates/look/src/river.rs`; `crates/eye/examples/fall.rs`
- needs: (nothing: base)
- used by: underfall-lake-crossing (conceptual: drawn by game::river, the sim place does not read it), underfall-bowl (conceptual: drawn by game::river, the sim place does not read it)
- try: `cargo run --release -p eye --example fall`
