# Look components: the Bevy program and the presentation logic (slice 2B, part 1)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### paint-material
- is: the one material everything standing still is drawn in: vertex colour, lit, with the accent carried in the vertices; `shapes` builds the rocks, rock columns, ground grids and cliffs that carry it
- aka: Paint, PaintKey, paint.wgsl, paint_prepass.wgsl, accent in the vertices, shapes.rs, rock columns
- kind: look
- state: BUILT (last touched 2026-12-31). A shader that fails to compile is silent (the thing vanishes, its outline stays): check a change by screenshot or `--features bevy/bevy_log`
- lives: `crates/game/src/paint.rs`; `crates/game/src/shapes.rs`; [render-side rules](../../../CLAUDE.md); [code map: surfaces](../code/game/world.md)
- needs: watercolour-wash (paint.rs hands wash::surface_defs to its shader)
- used by: forms-drawn, land-drawn, arenas-drawn, town-drawn, pass-breaker-drawn
- try: any game run; `python3 scripts/components.py why paint-material`; a shader change: screenshot via `./scripts/shot.sh`

### brush-splats
- is: the painted look's brush as a primitive: strokes placed once per tile (`look::strokes::place`) and drawn as quads with the stroke's inner loop as the fragment shader, anchored to the world but one size on screen; the per-pixel search (`--exact`) is only the reference; the governor lowers the brush's resolution when frames run long
- aka: --look, --exact, strokes_exact, the brush, splats.wgsl, governor, brush resolution share
- kind: look
- state: BUILT (last touched 2026-12-31), design exploration 0020; the baked sheets stay as fallback (`--exact 0`). Not verified: which looks ship on by default (`--pretty` turns the brushed look on)
- lives: `crates/game/src/splats.rs`; `crates/game/src/governor.rs`; [painting design](../../design/painting.md); [0020 brush splats](../../design/exploration/0020_brush_splats.md)
- needs: paint-material, watercolour-wash
- used by: pretty-switch (conceptual: pretty.rs is only the switch that turns the brush on), painted-cast (conceptual: same painted look)
- try: `./scripts/cargo.sh run --release -p game -- --look wash` ; `--exact` for the reference

### watercolour-wash
- is: the Bevy half of `look::wash`: the surface half is handed to paint.wgsl as shader defs, and the paper half is two passes over the finished picture (brush after tonemapping, paper after the line), with a smear pass at the share of resolution the governor affords
- aka: wash.wgsl, --look <name>, ?look=, paper pass, brush pass, smear, kuwahara
- kind: look
- state: BUILT (last touched 2026-12-31); the looks are tried with `--look`, and `--pretty` picks the best so far
- lives: `crates/game/src/wash.rs`; [painting design](../../design/painting.md)
- needs: brush-splats, pretty-switch (wash.rs reads pretty::on)
- used by: pretty-switch (conceptual: the look reads pretty::on, pretty.rs does not call it), painted-cast (conceptual: same painted look, brushwork.rs does not call wash), paint-material
- try: `./scripts/cargo.sh run --release -p game -- --look wash`

### painted-cast
- is: the classes drawn as painted strokes that ride the skin, in motion (`--painted-cast`): strokes anchored to the skinned body so they do not swim
- aka: --painted-cast, brushwork, cast painted, painted in motion, brushwork.wgsl
- kind: look
- state: BUILT (last touched 2026-12-31), exploration 0025; owner rules for a character are in cast-look. Not verified whether it is on in the ordinary run
- lives: `crates/game/src/brushwork.rs`; [0025 painted in motion](../../design/exploration/0025_painted_in_motion.md); [cast look](../../design/cast-look.md)
- needs: class-models-drawn, brush-splats (conceptual: same painted look, brushwork.rs does not call splats), pretty-switch (brushwork.rs reads pretty::on)
- used by: pretty-switch (conceptual: the look reads pretty::on, pretty.rs does not call it)
- try: `./scripts/cargo.sh run --release -p game -- --painted-cast`

### pretty-switch
- is: `--pretty`: one switch for a player that means every look step so far (the brushed world, the painted cast, the grown creature bodies); new best looks are added to its list, and `--look` / `--painted-cast` still win over it
- aka: --pretty, the pretty look, as pretty as it has yet been made
- kind: look
- state: BUILT (last touched 2026-12-31); the owner 2026-10-23 asked for one switch
- lives: `crates/game/src/pretty.rs`
- needs: brush-splats (conceptual: the switch stands for it, the look reads pretty::on, not the reverse), watercolour-wash (conceptual: the switch stands for it, the look reads pretty::on, not the reverse), painted-cast (conceptual: the switch stands for it, the look reads pretty::on, not the reverse), grown-body-parts
- used by: painted-cast, watercolour-wash
- try: `./scripts/cargo.sh run --release -p game -- --pretty`

### outline-pass
- is: the line round everything: a screen pass over the finished picture (not on WebGL2); it inks every depth step, which is why blended (no-depth) meshes get no outline
- aka: outline.wgsl, the line, ink line, edge line
- kind: look
- state: BUILT (last touched 2026-12-31); not available on WebGL2 per the code map
- lives: `crates/game/src/outline.rs`; [code map: passes](../code/game/world.md)
- needs: paint-material (conceptual: the pass inks what paint-material meshes leave in depth, no code link)
- used by: first-hunt
- try: any desktop game run

### see-through-window
- is: what the camera passes through drawn see-through round the line from the eye to the fighter (a cut shader), with the engine-free rule for how much a long body (the quarry tail) is seen through
- aka: window.rs, cut.wgsl, through.rs, a window through, see-through tail, lets_the_arm_through
- kind: look
- state: BUILT (last touched 2026-12-31); weapon fade for the model classes is OWED (engine/camera.md)
- lives: `crates/game/src/window.rs`; `crates/view/src/through.rs`; [camera](../engine/camera.md)
- needs: camera-rig (conceptual: window.rs reads the main camera's transform, not the rig)
- used by: pass-breaker-drawn, class-models-drawn (conceptual: the window is cut round the fighters it draws, models.rs does not call it)
- try: `cargo test -p view through` (not verified as the test name)

### pipeline-warm-up
- is: every mesh-and-material combination asked for as the mesh is made so no pipeline compiles mid-fight; with it, textures squeezed into GPU formats and a guard that no empty mesh is ever sent (WebGL stops on one)
- aka: warm.rs, WarmPlugin, prime, --sync-pipelines, squeeze, empties, mend, no mesh of nothing
- kind: look
- state: BUILT (last touched 2026-12-31); a new material type goes on its list
- lives: `crates/game/src/warm.rs`; `crates/game/src/squeeze.rs`; `crates/game/src/empties.rs`; `crates/game/tests/warm.rs`
- needs: paint-material
- used by: pipelines-warm-rule
- try: `./scripts/test-all.py -p game --only warm`; `--sync-pipelines` on any machine

### still-shadow
- is: the still world's sun shadow drawn once into one map square to the sun and redrawn only when it has to be, so the valley's thousands of unmoving casters are not drawn into four shadow maps a frame
- aka: still.rs, still.wgsl, skin.wgsl, shadow drawn once, SIZE
- kind: look
- state: BUILT (last touched 2027-01-02); reason and figures in architecture.md (the software renderer)
- lives: `crates/game/src/still.rs`; [architecture](../../design/architecture.md)
- needs: paint-material, distance-streaming
- used by: valley (conceptual: the game draws the valley's casters into it, the sim place does not read it), first-hunt
- try: not verified; `--profile` reads frame cost

### one-lamp-lighting
- is: the outdoors lit by one lamp for a page that draws only one distant light (WebGL): the sun or the sky fill is left out by visibility and the other's share lent to the ambient
- aka: onelight, platform::draws_two_suns, one sun, WebGL light
- kind: look
- state: BUILT (last touched 2026-12-31); fixed the town 0.16 against 0.44 brightness on 2026-12-26
- lives: `crates/game/src/onelight.rs`; [web design](../../design/web.md)
- needs: one-platform-rule, cave-and-pit-lights
- used by: 
- try: `./scripts/web-smoke.sh`

### cave-and-pit-lights
- is: the light of the Underfall's roofed pit put on the lights: the sun off under the roof, the crystals drawn and lighting the pit, the daylight down the two holes, and the lights of the one-minute climb (slabs, rests, stones)
- aka: cave.rs, crystal, lightwell, climblight, light.wgsl, roof light, light-plan, climb lights
- kind: look
- state: BUILT (last touched 2026-12-31); `look::cave` says what the light is, these only place it
- lives: `crates/game/src/cave.rs`; `crates/game/src/crystal.rs`; `crates/game/src/lightwell.rs`; `crates/game/src/climblight.rs`; [light plan](../../world/roof/light-plan.md)
- needs: underfall-pit-roof, underfall, underfall-climb
- used by: none
- try: `./scripts/cargo.sh run --release -p game -- --novice` (the Underfall in the real game)

### first-frame-scale
- is: things of known size and air for the Underfall's first frame: soft mist cards instead of opaque puffs, and cues that tell the eye how big the Lip's lid, trees and spray are
- aka: scale.rs, mist, haze, things of known size, the Lip's first view
- kind: look
- state: BUILT (last touched 2026-12-31), from a cold-viewer misreading of the Lip
- lives: `crates/game/src/scale.rs`; [lip views](../../world/lip/brief.md)
- needs: underfall-bowl
- used by: none
- try: first Underfall frame, any `--novice` start

### river-drawn
- is: the bowl's river as water that flows: course, width and fords from the tables, drawn by a shader (`look::river`)
- aka: river.rs, river.wgsl, the bowl's river, ford
- kind: look
- state: BUILT (last touched 2026-12-31); "the river" is named in engine/open-work.md as an OWED load saving
- lives: `crates/game/src/river.rs`; `crates/game/src/river.wgsl`
- needs: underfall-bowl
- used by: underfall-bowl (conceptual: the river is drawn where the bowl is, the sim place does not read it)
- try: any bowl start: `./scripts/cargo.sh run --release -p game -- --novice`

### falls-drawn
- is: the waterfalls as water that falls: the Underfall's two falls (two sheets of quads hung down stations, greatfall.wgsl) and the valley waterfall arena's curtain, streaks and foam
- aka: greatfall, falls.rs, greatfall.wgsl, curtain, waterfall, the two falls
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/greatfall.rs`; `crates/game/src/falls.rs`; [fall-view round](../../world/fall-view/README.md); [fallgoal round](../../world/fallgoal/README.md)
- needs: arenas-and-dev-rooms, underfall-pit-roof, underfall
- used by: none
- try: not verified

### splash-drawn
- is: something going into water, seen: a crown of ragged tongues round a jet, drops and a ring, plus the engine-free marks that remember where a shot entered for about a second
- aka: splash, water_shots, crown, bubbles, swimmer's spray, view::splash
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/splash.rs`; `crates/view/src/splash.rs`
- needs: hit-resolution
- used by: underfall-lake-crossing (conceptual: the splashes are drawn at the lake, the sim place does not read it)
- try: not verified

### distance-streaming
- is: the valley drawn by distance: only what is near the camera is built, a few pieces a frame under the opening's cover, off one root at minus the map's origin
- aka: stream.rs, Stream, load.rs, opening cover, Hold, map_origin, a few pieces a frame, distant detail, far terrain
- kind: look
- state: BUILT (last touched 2026-12-31); page cover lifts in 70 s on a machine with no graphics card (engine.md, 2026-12-27)
- lives: `crates/game/src/stream.rs`; `crates/game/src/load.rs`; `crates/game/src/opening.rs`; [atlas](../../design/atlas.md); [engine](../engine.md); [0028 distant detail](../../design/exploration/0028_distant_detail.md)
- needs: atlas-plan, terrain-queries, world-shift-rule, land-drawn, valley
- used by: intro-scene-opening
- try: `./scripts/cargo.sh run --release -p game -- --profile`

### land-drawn
- is: the valley's ground as one mesh per map tile plus its trees, and a land drawn the bowl's way face by face (the bowl over the pit and the hunters' camp), with the storey switch that says whether the pit or the bowl is drawn from the eye's height
- aka: land.rs, tile_mesh, ground_at, country.rs, storey.rs, Storey, bowl ground, faces
- kind: look
- state: BUILT (last touched 2027-01-02; country 2027-01-02)
- lives: `crates/game/src/land.rs`; `crates/game/src/country.rs`; `crates/game/src/storey.rs`; [atlas](../../design/atlas.md)
- needs: atlas-plan, paint-material, bowl-ground-colour
- used by: valley, underfall-bowl, harrowgate
- try: `./scripts/cargo.sh run --release -p game --` the ordinary start

### valley-marks-drawn
- is: what the simulation's seams, waystones and updrafts look like
- aka: valley.rs drawn, waystones, updrafts, seams
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/valley.rs`; [valley design](../../design/valley.md)
- needs: valley, paint-material
- used by: valley
- try: walk the valley in a normal game
