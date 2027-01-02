# Tool components: what the blind testers' picture shows, `eye`, and the morph stance, `tend` (slice 2A, part 5)

Parts of [eye-quick-picture](tool.md#eye-quick-picture) and [tend-morph-reader](tool-2.md#tend-morph-reader). Format: [README](README.md). Dates are `git log -1` dates of the main file.

### eye-raster-scene
- is: The quick picture's core: a plain flat-shaded picture drawn from the triangles the world is turned into (land, solids, bodies). Could support any fast headless look at geometry, but it cannot show how the game looks lit.
- aka: eye::raster, eye::scene, software rasteriser, quick eye, flat shading, eye shot, z-buffer triangle rasteriser
- kind: tool
- state: BUILT; not the game's renderer
- lives: `crates/eye/src/raster.rs`; `crates/eye/src/scene.rs`; `crates/eye/tests/draws.rs`; `crates/eye/examples/shot.rs`
- needs: terrain-queries, camera-eye
- try: `./scripts/test-all.py -p eye --only draws`; `cargo run --release -p eye --example shot`

### eye-draws-things
- is: Draws what has been thrown and what is standing in the quick picture as plain bright shapes: bolts, gusts, flying stone, effects, the swing in progress, the dying hunter, the wading herd, the climb's lights and far meadow animals. Could let testers see a fight's threats.
- aka: eye::spells, eye::hunter, eye::waders, eye::climb, eye::distant, what the picture shows of effects
- kind: tool
- state: BUILT; each copies a game file, and drift from the game is not automatically detected
- lives: `crates/eye/src/spells.rs`; `crates/eye/src/hunter.rs`; `crates/eye/src/waders.rs`; `crates/eye/src/pods.rs`; `crates/eye/src/climb.rs`; `crates/eye/src/distant.rs`; `crates/eye/examples/herd.rs`; `crates/eye/examples/fall.rs`
- needs: eye-raster-scene, lingering-effects, lakestilts, underfall-wake-ledge, underfall-climb, critters-and-packs, look-class-colours, look-lights-and-pods
- try: `cargo run --release -p eye --example herd`

### eye-draws-ground
- is: Draws open ground in the quick picture: turf, bare rock where it steepens, the trodden way, drifts, and den earth, plus the Underfall's trees, bushes and reeds. Could help testers read terrain.
- aka: eye::ground, eye::growth, turf, trodden way, growth table drawn
- kind: tool
- state: BUILT
- lives: `crates/eye/src/ground.rs`; `crates/eye/src/growth.rs`; `crates/eye/examples/roof.rs`
- needs: eye-raster-scene, underfall-growth-table, look-underfall-ground
- try: `cargo run --release -p eye --example roof`

### eye-words
- is: Says in words what fills the view, as the picture would say it to somebody never told what anything is called. Could drive text-only players.
- aka: eye::words, picture in words, unnamed things, naming what is seen
- kind: tool
- state: BUILT; a test holds that nothing is named early
- lives: `crates/eye/src/words.rs`; `crates/play/tests/eye_unnamed.rs`
- needs: eye-quick-picture, eye-draws-things
- try: `./scripts/test-all.py -p play --only eye_unnamed`

### tend-morph-stance
- is: Decides where the companion morph stands and how it feels about where you are, after the owner found it stood far away. Could guide how any follower keeps its distance.
- aka: tend::walk, morph distance, morph stands far, companion position
- kind: tool
- state: BUILT
- lives: `crates/tend/src/walk.rs`; `crates/tend/tests/walk.rs`; `crates/tend/tests/camp.rs`; [morph in play](../../world/systems/morph-in-play.md)
- needs: morph-creature, terrain-queries, critters-and-packs, brackenmaw
- try: `./scripts/test-all.py -p tend`
