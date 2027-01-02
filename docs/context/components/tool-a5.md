# Tool components: what the blind testers' picture shows, `eye`, and the morph stance, `tend` (slice 2A, part 5)

Parts of [eye-quick-picture](tool.md#eye-quick-picture) and [tend-morph-reader](tool-2.md#tend-morph-reader). Format: [README](README.md). Dates are `git log -1` dates of the main file.

### eye-raster-scene
- is: the quick picture's core: a z-buffer triangle rasteriser, flat shaded and nothing else, and the reader that turns the world into triangles (the land, the solids, the bodies)
- aka: eye::raster, eye::scene, software rasteriser, quick eye, flat shading, eye shot
- kind: tool
- state: BUILT (last touched 2027-01-02); `tests/draws.rs`; `examples/shot.rs` writes a picture; NOT the game's renderer (it cannot tell how the game looks lit)
- lives: `crates/eye/src/raster.rs`; `crates/eye/src/scene.rs`; `crates/eye/tests/draws.rs`; `crates/eye/examples/shot.rs`
- needs: terrain-queries, camera-eye
- used by: eye-quick-picture, look-eyeview (conceptual: same idea in look - its own code)
- try: `./scripts/test-all.py -p eye --only draws`; `cargo run --release -p eye --example shot`

### eye-draws-things
- is: what has been thrown and what is standing, drawn as plain bright shapes (bolts, gusts, flying stone, every effect, the swing that is out this frame), plus the dying hunter on the wake ledge, the wading herd whole, the Underfall climb's lights, and the meadow's far animals
- aka: eye::spells, eye::hunter, eye::waders, eye::climb, eye::distant, what the picture shows of effects
- kind: tool
- state: BUILT (last touched 2027-01-02); each mirrors a game file (`game::climblight`, `game::hunter`, `view::waders`); drift from the game's version is not automatically detected (state not verified)
- lives: `crates/eye/src/spells.rs`; `crates/eye/src/hunter.rs`; `crates/eye/src/waders.rs`; `crates/eye/src/climb.rs`; `crates/eye/src/distant.rs`; `crates/eye/examples/herd.rs`; `crates/eye/examples/fall.rs`
- needs: eye-raster-scene, lingering-effects, floor-hazards, lakestilts, underfall-wake-ledge, underfall-climb
- used by: eye-quick-picture, play-sight-modes
- try: `cargo run --release -p eye --example herd`

### eye-draws-ground
- is: what the open ground and its growth look like in the quick picture: turf, bare rock where it steepens, the trodden way, drifts, damp and worn earth of a den; and the Underfall's trees with crowns, bushes, reeds and sedge from the growth table
- aka: eye::ground, eye::growth, turf, trodden way, growth table drawn
- kind: tool
- state: BUILT (last touched 2026-12-31)
- lives: `crates/eye/src/ground.rs`; `crates/eye/src/growth.rs`; `crates/eye/examples/roof.rs`
- needs: eye-raster-scene, underfall-growth-table, look-underfall-ground
- used by: eye-quick-picture
- try: `cargo run --release -p eye --example roof`

### eye-words
- is: the picture in words: what fills the view, said as the picture would say it to somebody never told what anything is called (what `--sight screen` and `text` read)
- aka: eye::words, picture in words, unnamed things, naming what is seen
- kind: tool
- state: BUILT (last touched 2026-12-31); `play/tests/eye_unnamed.rs` holds the rule that nothing is named early
- lives: `crates/eye/src/words.rs`; `crates/play/tests/eye_unnamed.rs`
- needs: eye-quick-picture, eye-draws-things
- used by: play-sight-modes, play-text-game
- try: `./scripts/test-all.py -p play --only eye_unnamed`

### tend-morph-stance
- is: where a morph stands, and how it feels about where you are (the owner 2026-12-22, from play: "the morph stands quite far away from me almost always")
- aka: tend::walk, morph distance, morph stands far, companion position
- kind: tool
- state: BUILT (last touched 2026-12-31); `tests/walk.rs`, `camp.rs`, `offer.rs`
- lives: `crates/tend/src/walk.rs`; `crates/tend/tests/walk.rs`; `crates/tend/tests/camp.rs`; [morph in play](../../world/systems/morph-in-play.md)
- needs: morph-creature, egg-and-trophies (conceptual: the walk code does not read sim::keep, the eggs are why the morph exists)
- used by: tend-morph-reader, morph-companion, play-start-scenarios
- try: `./scripts/test-all.py -p tend`
