# Look components: the Bevy program and the presentation logic (slice 2B, part 2)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### plants-drawn
- is: Draws what grows on the ground by distance: grass, sedge, reeds, flowers, the Underfall's trees and bushes, giant trees and the camp's grass. Could plant any new place.
- aka: cover.rs, growth.rs, grove.rs, camp_grass.rs, ground cover, grass, giants, tree skeleton tubes
- kind: look
- state: BUILT; cover budget is in world/ground/cover-budget.md
- lives: `crates/game/src/cover.rs`; `crates/game/src/growth.rs`; `crates/game/src/grove.rs`; `crates/game/src/camp_grass.rs`; [cover budget](../../world/ground/cover-budget.md)
- via: game::grove
- needs: underfall-growth-table, valley, paint-material
- try: any bowl or valley start

### forms-drawn
- is: Decides what a box looks like from its material and shape: masonry, dry-stone dyke, cordwood, a log, a column, a floating island. Could make any level's collision boxes read as real things.
- aka: forms::form_of, Kit, forms/, masonry, cavern, pitroof, bluff, bark, a box is drawn as what it is
- kind: look
- state: BUILT; a standing rule that a box is drawn as what it is
- lives: `crates/game/src/forms.rs`; [forms design](../../design/forms.md)
- needs: paint-material, terrain-queries
- try: `cargo test -p game forms`

### arenas-drawn
- is: Draws each arena's floor, solids, dressing and light, with a file per creature arena; nothing in them collides. Worth a look for dressing a new fight space.
- aka: arenas/, dress, Sun, Skylight, move_drifts, arena dressing
- kind: look
- state: BUILT
- lives: `crates/game/src/arenas/`; [arenas design](../../design/arenas.md)
- via: arenas
- needs: forms-drawn, arenas-and-dev-rooms, drifts, sky-and-fog, versus-stages, paint-material
- try: the arena picker (`arena-picker`)

### town-drawn
- is: Draws Hearth's plaster and timber houses, inn, hall, armoury, barn, bell tower and stalls from the same tables as collision. Could supply building looks for any village.
- aka: town.rs, Hearth drawn, hearth tables, inn, bell tower
- kind: look
- state: BUILT; Hearth as a place is scrapped
- lives: `crates/game/src/town.rs`
- via: game::town
- needs: valley, forms-drawn, paint-material
- try: not verified

### camp-drawn
- is: Draws the hunters' camp: the city wall with towers and shut gate over it, and what stands in the camp and yard. Could draw any walled settlement edge.
- aka: camp_wall, camp_things, camp wall, the yard drawn, Harrowgate wall drawn
- kind: look
- state: BUILT
- lives: `crates/game/src/camp_wall.rs`; `crates/game/src/camp_things.rs`
- needs: harrowgate-camp, harrowgate-training-yard, forms-drawn, look-camp-and-party (camp_wall.rs and camp_things.rs use look::camp), harrowgate
- try: `./scripts/cargo.sh run --release -p game -- --novice` then walk to the camp (not verified)

### capture-discs-drawn
- is: Draws the capture points of King of the Hill maps as floor discs. Could mark any contested zone.
- aka: hill.rs, KOTH discs, capture points drawn
- kind: look
- state: BUILT
- lives: `crates/game/src/hill.rs`; [versus design](../../design/versus.md)
- needs: versus-stages
- try: a versus map from the front door

### floor-hazards-drawn
- is: Draws what a fight leaves on the ground, for any species, from the simulation's own lists. Could show any new lingering danger.
- aka: ground.rs, floor hazards, fight marks, signs.rs
- kind: look
- state: BUILT; species floor signs are in floor-signs-telegraphs
- lives: `crates/game/src/ground.rs`; [bestiary](../../design/bestiary.md)
- needs: floor-hazards
- try: not verified

### creature-contact-traces
- is: Leaves footprints, skids, cracks, shockwaves and quill flights where a generated animal touches the world, plus the Veilstalker's tracks and wall-slide dust. Could make any creature feel physically present.
- aka: spoor, view::spoor, veil.rs, scrape.rs, footprints, skids, quills, shockwave, wall scrape dust
- kind: look
- state: BUILT; details in look-and-sound.md
- lives: `crates/game/src/spoor.rs`; `crates/view/src/spoor.rs`; `crates/game/src/veil.rs`; `crates/game/src/scrape.rs`; [contact page](../look-and-sound.md)
- needs: bred-creatures
- try: `cargo test -p view --test spoor`

### den-marks-drawn
- is: Draws what the Underfall's creatures leave where they live: den mouths and marks of their habits. Could hint at hidden creatures.
- aka: dens.rs, den mouths, creature marks
- kind: look
- state: BUILT
- lives: `crates/game/src/dens.rs`; [marks](../../world/creatures/marks.md)
- needs: bred-homes-ecology
- try: not verified

### hunter-thread-drawn
- is: Draws the wounded hunter's trail: a wet patch of blood and a furrow from the dragged leg. Could lay a story trail for a player to follow.
- aka: thread.rs, trail of blood, drag trail, the thread
- kind: look
- state: BUILT
- lives: `crates/game/src/thread.rs`; `crates/view/src/thread.rs`
- needs: underfall-lake-crossing
- try: `cargo test -p view thread`

### distant-creatures-drawn
- is: Draws sleeping valley creatures and the Meadow's far Lakestilts as one cheap shape each. Could show life on any horizon cheaply.
- aka: sighted.rs, far_waders.rs, far herds, valley::sight
- kind: look
- state: BUILT
- lives: `crates/game/src/sighted.rs`; `crates/game/src/far_waders.rs`
- needs: lakestilts, valley, critters-and-packs
- try: not verified

### critters-drawn
- is: Draws small creatures of any species from their table, matching the box the hit test uses. Could add ambient wildlife.
- aka: critters.rs, small bodies, critter boxes
- kind: look
- state: BUILT
- lives: `crates/game/src/critters.rs`
- needs: critters-and-packs
- try: not verified

### grown-body-parts
- is: Works out a creature's body parts by rule from its species: shapes, horns, spines, claws, quills, armour, and the Galewing and Mantis parts. Worth a look for producing new anatomy.
- aka: contour, horns, carapace, anatomy, exploration 0027 0030 0031, grown bodies, sculpted Ridgeback armour
- kind: look
- state: BUILT; the growing itself is in creature-skins
- lives: `crates/game/src/contour.rs`; `crates/game/src/horns.rs`; `crates/game/src/carapace.rs`; `crates/game/src/anatomy.rs`; [0030 target body](../../design/exploration/0030_a_target_body.md); [0027 contours](../../design/exploration/0027_contours.md); [0031 two more targets](../../design/exploration/0031_two_more_targets.md)
- needs: creature-skins
- try: variable-driven ignored mesh dumps in `grown.rs`, `bred.rs` (code map: switches)

### crossbreed-hand-edits
- is: Lets a crossbreed be touched by hand: each intermediate step edited as the owner asked. Could guide hybrids toward a designed look.
- aka: touch.rs, hand-edited crossbreeds, 0033
- kind: look
- state: BUILT; the mesh dump is ignored by default
- lives: `crates/game/src/touch.rs`; [0033](../../design/exploration/0033_hand_edited_crossbreeds.md); [0032 growing crossbreeds](../../design/exploration/0032_growing_crossbreeds.md)
- needs: grown-body-parts
- try: the ignored test in `touch.rs` (see switches)

### species-looks
- is: Gives each hand-built species its own paint and decorations in one table. Could hold the look of any new species.
- aka: species/, Look, beast.rs looks
- kind: look
- state: BUILT
- lives: `crates/game/src/species/`
- needs: hand-built-monsters
- try: arenas of hand-built monsters via `arena-picker`

### class-models-drawn
- is: Draws classes as skinned characters instead of mannequins, with a close-inspection view. Could show any new class in a real body.
- aka: models.rs, ModelsPlugin, glb, inspect.rs, F6, SHOT_PORTRAIT, a character is a script
- kind: look
- state: BUILT; the Bulwark still has no model
- lives: `crates/game/src/models.rs`; `crates/game/src/inspect.rs`; [cast look](../../design/cast-look.md); [0024](../../design/exploration/0024_a_character_done_properly.md)
- needs: skeleton-and-ik, character-builder (design: models are built never edited; CLAUDE.md "A character is a script"; docs/design/cast-look.md)
- try: `tests/model.rs`; F6 in a game

### reaver-coat-and-ink
- is: Gives the Reaver a coat whose tails swing on springs and a shadow drawn in ink. Could add secondary motion to any cloth.
- aka: coat.rs, ink.rs, ink*.wgsl, ink shadow
- kind: look
- state: BUILT
- lives: `crates/game/src/coat.rs`; `crates/game/src/ink.rs`
- needs: none
- try: F6 or a Reaver in game

### reaver-blades-and-marks
- is: Draws the Reaver's thrown blades and shuriken, the arc her blades cut and her marks on a body. Could show any setup-and-cash-in mechanic.
- aka: blades.rs, slash.rs, marks.rs, shadow blades, exploration 0040
- kind: look
- state: BUILT
- lives: `crates/game/src/blades.rs`; `crates/game/src/slash.rs`; `crates/game/src/marks.rs`; [0040](../../design/exploration/0040_reaver_setups_and_cash_ins.md)
- needs: kit-reaver, blade-and-dash-trails
- try: Reaver in game
