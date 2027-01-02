# Look components: the Underfall's light and water, `look` (slice 2A, part 2)

Format: [README](README.md). Dates are `git log -1` dates of the main file.

### look-cave-light
- is: Works out the light in a roofed place where the sky's light does not reach, and where sun falls through a hole in the roof. Could light any cave or covered space.
- aka: look::cave, look::lightwell, roofed light, sun through the roof, rent outline, light well
- kind: look
- state: BUILT
- lives: `crates/look/src/cave.rs`; `crates/look/src/lightwell.rs`; `crates/sim/tests/rent.rs`; [roof light plan](../../world/roof/light-plan.md)
- needs: underfall-pit-roof
- try: `cargo run -p look --example roof` (if absent, `cargo run -p eye --example roof`)

### look-crystals
- is: Colours and lights the crystals on the pit's roof and the smaller ones along the faults. Could add glowing rock anywhere.
- aka: look::crystal, look::strew, roof crystals, lesser crystals, the strew
- kind: look
- state: BUILT
- lives: `crates/look/src/crystal.rs`; `crates/look/src/strew.rs`; [roof light plan](../../world/roof/light-plan.md)
- needs: underfall-pit-roof, look-cave-light
- try: `cargo run -p look --example cover`

### look-lights-and-pods
- is: Gives light columns over dropped things, the lights of the one-minute climb and the seed pods' colour and motion. Could mark any item worth finding across a big space.
- aka: look::beacon, look::climb, look::pod, beacon, climb lights, pod glow, column of light, loot beacons, one gold light, loot light
- kind: look
- state: BUILT
- lives: `crates/look/src/beacon.rs`; `crates/look/src/climb.rs`; `crates/look/src/pod.rs`; [loot beacons (one gold)](../../world/loot/README.md)
- needs: glide-pods, underfall-climb
- try: `cargo run -p look --example cover`

### look-water
- is: Defines the Underfall's falling water and the bowl river's flowing water: colours and numbers, unlit and fogged. Worth a look before drawing any new water.
- aka: look::fall, look::river, waterfall look, great fall, river colours
- kind: look
- state: BUILT; water rules are in water-beast and the water bodies docs
- lives: `crates/look/src/fall.rs`; `crates/look/src/river.rs`; `crates/eye/examples/fall.rs`
- needs: (nothing: base)
- try: `cargo run --release -p eye --example fall`
