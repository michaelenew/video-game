# Look components: the Bevy program and the presentation logic (slice 2B, part 1)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### paint-material
- is: The one material every still object is drawn in: vertex colour, lit, with accents carried in the corners; also builds the rocks, columns, ground grids and cliffs. Worth a look before adding any new surface.
- aka: Paint, PaintKey, paint.wgsl, paint_prepass.wgsl, accent in the vertices, shapes.rs, rock columns
- kind: look
- state: BUILT; a shader that fails to compile is silent, so check changes by screenshot or the logging build
- lives: `crates/game/src/paint.rs`; `crates/game/src/shapes.rs`; [render-side rules](../../../CLAUDE.md); [code map: surfaces](../code/game/world.md)
- needs: watercolour-wash (paint.rs hands wash::surface_defs to its shader)
- try: any game run; `python3 scripts/components.py why paint-material`; a shader change: screenshot via `./scripts/shot.sh`

### brush-splats
- is: Draws the painted brush as many quads placed once per tile, fixed to the world but one size on screen, lowering quality if frames run long. Could give any surface a painted feel cheaply.
- aka: --look, --exact, strokes_exact, the brush, splats.wgsl, governor, brush resolution share
- kind: look
- state: BUILT; baked sheets stay as fallback; which looks are on by default is unverified
- lives: `crates/game/src/splats.rs`; `crates/game/src/governor.rs`; [painting design](../../design/painting.md); [0020 brush splats](../../design/exploration/0020_brush_splats.md)
- needs: paint-material, watercolour-wash
- try: `./scripts/cargo.sh run --release -p game -- --look wash` ; `--exact` for the reference

### watercolour-wash
- is: Applies the watercolour look to the finished picture: paper texture, brush after tone mapping and a smear pass sized to what the machine affords. Could restyle the whole screen.
- aka: wash.wgsl, --look <name>, ?look=, paper pass, brush pass, smear, kuwahara
- kind: look
- state: BUILT; try looks with the look flag, and the pretty switch picks the best so far
- lives: `crates/game/src/wash.rs`; [painting design](../../design/painting.md)
- needs: brush-splats, pretty-switch (wash.rs reads pretty::on)
- try: `./scripts/cargo.sh run --release -p game -- --look wash`

### painted-cast
- is: Draws the classes as painted strokes that ride their skinned bodies so they do not swim in motion. Could give any animated character a painted look.
- aka: --painted-cast, brushwork, cast painted, painted in motion, brushwork.wgsl
- kind: look
- state: BUILT; unverified whether it is on in the ordinary run
- lives: `crates/game/src/brushwork.rs`; [0025 painted in motion](../../design/exploration/0025_painted_in_motion.md); [cast look](../../design/cast-look.md)
- needs: class-models-drawn, pretty-switch (brushwork.rs reads pretty::on)
- try: `./scripts/cargo.sh run --release -p game -- --painted-cast`

### pretty-switch
- is: One switch that turns on every painted look step so far: brushed world, painted cast and grown creatures. Could be where each new best look gets added.
- aka: --pretty, the pretty look, as pretty as it has yet been made
- kind: look
- state: BUILT
- lives: `crates/game/src/pretty.rs`
- needs: brush-splats (design: --pretty is the brushed look with the painted cast; docs/design/painting.md (Picking it back up)), watercolour-wash (design: --pretty is the brushed look, drawn by the wash's brush pass, with the painted cast; docs/design/painting.md (Picking it back up)), painted-cast (design: --pretty is the brushed look with the painted cast; docs/design/painting.md (Picking it back up))
- try: `./scripts/cargo.sh run --release -p game -- --pretty`

### outline-pass
- is: Inks a line round everything by reading depth steps on the finished picture. Could give any new object its outline for free.
- aka: outline.wgsl, the line, ink line, edge line
- kind: look
- state: BUILT; not on the browser's basic graphics mode, and blended meshes get no outline
- lives: `crates/game/src/outline.rs`; [code map: passes](../code/game/world.md)
- needs: none
- try: any desktop game run

### see-through-window
- is: Makes whatever the camera passes through see-through around the line from eye to fighter, with a rule for how much of a long body is seen through. Could keep any fight readable behind scenery.
- aka: window.rs, cut.wgsl, through.rs, a window through, see-through tail, lets_the_arm_through
- kind: look
- state: BUILT; weapon fade for model classes is OWED
- lives: `crates/game/src/window.rs`; `crates/view/src/through.rs`; [camera](../engine/camera.md)
- needs: none
- try: `cargo test -p view through` (not verified as the test name)

### pipeline-warm-up
- is: Asks for every mesh and material combination up front so nothing compiles mid-fight, and squeezes textures and blocks empty meshes. Worth a look whenever adding a new material or effect.
- aka: warm.rs, WarmPlugin, prime, --sync-pipelines, squeeze, empties, mend, no mesh of nothing
- kind: look
- state: BUILT; a new material type must be added to its list
- lives: `crates/game/src/warm.rs`; `crates/game/src/squeeze.rs`; `crates/game/src/empties.rs`; `crates/game/tests/warm.rs`
- needs: paint-material
- try: `./scripts/test-all.py -p game --only warm`; `--sync-pipelines` on any machine

### still-shadow
- is: Draws the unmoving world's sun shadow once and redraws it only when needed, so thousands of still casters are not redrawn each frame. Could keep shadows cheap in any big scene.
- aka: still.rs, still.wgsl, skin.wgsl, shadow drawn once, SIZE
- kind: look
- state: BUILT
- lives: `crates/game/src/still.rs`; [architecture](../../design/architecture.md)
- needs: paint-material, distance-streaming
- try: not verified; `--profile` reads frame cost

### one-lamp-lighting
- is: Lights outdoors with one lamp for pages that can draw only one distant light, lending the other light's share to the ambient. Could keep browser scenes from going dark.
- aka: onelight, platform::draws_two_suns, one sun, WebGL light
- kind: look
- state: BUILT
- lives: `crates/game/src/onelight.rs`; [web design](../../design/web.md)
- needs: one-platform-rule, cave-and-pit-lights
- try: `./scripts/web-smoke.sh`

### cave-and-pit-lights
- is: Places the Underfall's lights: sun off under the roof, crystals lighting the pit, daylight down the holes and the climb's lights. Could light any roofed place from a light description.
- aka: cave.rs, crystal, lightwell, climblight, light.wgsl, roof light, light-plan, climb lights
- kind: look
- state: BUILT
- lives: `crates/game/src/cave.rs`; `crates/game/src/crystal.rs`; `crates/game/src/lightwell.rs`; `crates/game/src/climblight.rs`; [light plan](../../world/roof/light-plan.md)
- needs: underfall-pit-roof, underfall, underfall-climb
- try: `./scripts/cargo.sh run --release -p game -- --novice` (the Underfall in the real game)

### first-frame-scale
- is: Adds things of known size and soft mist so a first glance at the Underfall's Lip shows how big everything is. Worth a look for conveying scale to a new viewer.
- aka: scale.rs, mist, haze, things of known size, the Lip's first view
- kind: look
- state: BUILT; came from a cold viewer misreading the Lip
- lives: `crates/game/src/scale.rs`; [lip views](../../world/lip/brief.md)
- needs: underfall-bowl
- try: first Underfall frame, any `--novice` start

### river-drawn
- is: Draws the bowl's river as flowing water from its course, width and fords. Could draw any river on a map.
- aka: river.rs, river.wgsl, the bowl's river, ford
- kind: look
- state: BUILT; the river is named as an owed saving in engine open work
- lives: `crates/game/src/river.rs`; `crates/game/src/river.wgsl`
- needs: underfall-bowl, land-drawn, cave-and-pit-lights
- try: any bowl start: `./scripts/cargo.sh run --release -p game -- --novice`

### falls-drawn
- is: Draws waterfalls as falling water: the Underfall's two falls and the valley waterfall's curtain, streaks and foam. Could draw any cascade.
- aka: greatfall, falls.rs, greatfall.wgsl, curtain, waterfall, the two falls
- kind: look
- state: BUILT
- lives: `crates/game/src/greatfall.rs`; `crates/game/src/falls.rs`; [fall-view round](../../world/fall-view/README.md); [fallgoal round](../../world/fallgoal/README.md)
- needs: arenas-and-dev-rooms, underfall-pit-roof, underfall
- try: not verified

### splash-drawn
- is: Shows something entering water: a crown of tongues round a jet, drops and a ring, and a memory of where a shot entered for about a second. Could add feedback to anything thrown into water.
- aka: splash, water_shots, crown, bubbles, swimmer's spray, view::splash
- kind: look
- state: BUILT
- lives: `crates/game/src/splash.rs`; `crates/view/src/splash.rs`
- needs: hit-resolution
- try: not verified

### distance-streaming
- is: Draws the valley by distance: only what is near the camera is built, a few pieces a frame. Could let any large map be drawn without loading all of it.
- aka: stream.rs, Stream, load.rs, opening cover, Hold, map_origin, a few pieces a frame, distant detail, far terrain
- kind: look
- state: BUILT; the page cover takes about 70 seconds to lift on a machine with no graphics card
- lives: `crates/game/src/stream.rs`; `crates/game/src/load.rs`; `crates/game/src/opening.rs`; [atlas](../../design/atlas.md); [engine](../engine.md); [0028 distant detail](../../design/exploration/0028_distant_detail.md)
- needs: atlas-plan, terrain-queries, world-shift-rule, land-drawn, valley
- try: `./scripts/cargo.sh run --release -p game -- --profile`

### land-drawn
- is: Draws the valley's ground as one mesh per map tile with trees, and draws the bowl face by face with a switch for whether pit or bowl shows from eye height. Could draw any new stretch of land.
- aka: land.rs, tile_mesh, ground_at, country.rs, storey.rs, Storey, bowl ground, faces
- kind: look
- state: BUILT
- lives: `crates/game/src/land.rs`; `crates/game/src/country.rs`; `crates/game/src/storey.rs`; [atlas](../../design/atlas.md)
- needs: atlas-plan, paint-material, bowl-ground-colour
- try: `./scripts/cargo.sh run --release -p game --` the ordinary start

### valley-marks-drawn
- is: Shows what seams, waystones and updrafts look like in the world. Could mark other map features.
- aka: valley.rs drawn, waystones, updrafts, seams
- kind: look
- state: BUILT
- lives: `crates/game/src/valley.rs`; [valley design](../../design/valley.md)
- needs: valley, paint-material
- try: walk the valley in a normal game
