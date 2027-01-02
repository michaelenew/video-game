# Look components: the Bevy program and the presentation logic (slice 2B, part 2)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### plants-drawn
- is: what grows on the ground drawn by distance: grass, sedge, reeds and flowers (cover, from `look::cover`), the Underfall's growth table (trees, bushes, stones by chunk), the grown giant trees, and the camp's grass
- aka: cover.rs, growth.rs, grove.rs, camp_grass.rs, ground cover, grass, giants, tree skeleton tubes
- kind: look
- state: BUILT (last touched 2026-12-31); cover budget: world/ground/cover-budget.md
- lives: `crates/game/src/cover.rs`; `crates/game/src/growth.rs`; `crates/game/src/grove.rs`; `crates/game/src/camp_grass.rs`; [cover budget](../../world/ground/cover-budget.md)
- needs: underfall-growth-table, valley, paint-material
- used by: underfall-bowl (conceptual: the bowl's growth is drawn by it, the sim place does not read it), harrowgate-camp (conceptual: the camp's grass is drawn by camp_grass.rs, the sim place does not read it), great-wood
- try: any bowl or valley start

### forms-drawn
- is: what a box is drawn as: masonry in courses, dry-stone dyke, cordwood, a log, a column, a floating island, chosen from its material and shape and built inside its box; the Underfall's own forms (great trunk, Lip, cavern, roof and its holes, lid, fall wall, stones) are sub-files
- aka: forms::form_of, Kit, forms/, masonry, cavern, pitroof, bluff, bark, a box is drawn as what it is
- kind: look
- state: BUILT (last touched 2026-12-31); one of the standing rules (CLAUDE.md "A box is drawn as what it is")
- lives: `crates/game/src/forms.rs`; [forms design](../../design/forms.md)
- needs: paint-material, terrain-queries
- used by: arenas-drawn, town-drawn, underfall-pit-roof, jump-courses (conceptual: forms.rs draws the course arenas boxes - the course table does not call it)
- try: `cargo test -p game forms`

### arenas-drawn
- is: how each arena is drawn: floor, solids and dressing, the sun and skylight, and one file a creature's arena (climb, stages, broodmother, sandmaw, veilstalker, mireback, pair, hornback, mantis, galewing, warden, siegeshell, gnawers, range, proving ground); nothing in them collides
- aka: arenas/, dress, Sun, Skylight, move_drifts, arena dressing
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/arenas/`; [arenas design](../../design/arenas.md)
- needs: forms-drawn, arenas-and-dev-rooms, drifts, sky-and-fog, versus-stages
- used by: first-hunt
- try: the arena picker (`arena-picker`)

### town-drawn
- is: Hearth's houses of plaster and timber under tiled roofs, the inn, hall, armoury, barn, bell tower, stalls and props, built from the same tables the town's collision is made from
- aka: town.rs, Hearth drawn, hearth tables, inn, bell tower
- kind: look
- state: BUILT (last touched 2026-12-31); Hearth as a place is SCRAP per valley (owner 2026-12-26 "not hearth")
- lives: `crates/game/src/town.rs`
- needs: valley, forms-drawn
- used by: valley
- try: not verified

### camp-drawn
- is: the hunters' camp at Harrowgate drawn as what it is: the city wall over it (towers, batter, buttresses, battlements, shut gate, plain roofs behind), and what stands in the camp and its yard, from `sim::harrow::camp` and the yard tables
- aka: camp_wall, camp_things, camp wall, the yard drawn, Harrowgate wall drawn
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/camp_wall.rs`; `crates/game/src/camp_things.rs`
- needs: harrowgate-camp, harrowgate-training-yard, forms-drawn, look-camp-and-party (camp_wall.rs and camp_things.rs use look::camp), harrowgate
- used by: camp-before-the-hunt
- try: `./scripts/cargo.sh run --release -p game -- --novice` then walk to the camp (not verified)

### capture-discs-drawn
- is: the capture points of a King of the Hill map (or each of a five-point map's five) as a disc on the floor
- aka: hill.rs, KOTH discs, capture points drawn
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/hill.rs`; [versus design](../../design/versus.md)
- needs: versus-stages
- used by: none
- try: a versus map from the front door

### floor-hazards-drawn
- is: what a fight puts on the ground, any species, from the simulation's own lists (bestiary P4, P7); the species' floor signs sit in `signs`
- aka: ground.rs, floor hazards, fight marks, signs.rs
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/ground.rs`; [bestiary](../../design/bestiary.md)
- needs: floor-hazards
- used by: first-hunt, underfall-crossing-fights
- try: not verified

### creature-contact-traces
- is: a generated animal's contact with the world: footprints, skids, fractures, shockwaves and a flight of quills, sampled on simulation ticks (so a late-drawn frame loses no one-frame contact) and drawn in a shared mesh; with the Veilstalker's tracks, paint, breath and ripples and the dust a wall slide or jump scrapes off
- aka: spoor, view::spoor, veil.rs, scrape.rs, footprints, skids, quills, shockwave, wall scrape dust
- kind: look
- state: BUILT (last touched 2027-01-02; spoor 2027-01-02); details in look-and-sound.md#generated-creatures-in-contact
- lives: `crates/game/src/spoor.rs`; `crates/view/src/spoor.rs`; `crates/game/src/veil.rs`; `crates/game/src/scrape.rs`; [contact page](../look-and-sound.md)
- needs: bred-creatures, bred-kinds
- used by: first-hunt
- try: `cargo test -p view --test spoor`

### den-marks-drawn
- is: what the Underfall's kinds leave where they live, drawn: a den mouth and the marks of a kind's habits
- aka: dens.rs, den mouths, creature marks
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/dens.rs`; [marks](../../world/creatures/marks.md)
- needs: bred-homes-ecology
- used by: none
- try: not verified

### hunter-thread-drawn
- is: the wounded hunter's thread: a wet patch for blood and a furrow for the dragged leg, lying on the land; the marks are worked out without an engine in `view::thread` and the Bevy half draws them
- aka: thread.rs, trail of blood, drag trail, the thread
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/thread.rs`; `crates/view/src/thread.rs`
- needs: underfall-wake-ledge
- used by: underfall-climb-out, intro-cutscene
- try: `cargo test -p view thread`

### distant-creatures-drawn
- is: the valley's sleeping creatures seen from afar (every herd where its wander has it) and the Meadow's Lakestilts a long way off, one cheap shape each
- aka: sighted.rs, far_waders.rs, far herds, valley::sight
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/sighted.rs`; `crates/game/src/far_waders.rs`
- needs: lakestilts, valley, critters-and-packs
- used by: none
- try: not verified

### critters-drawn
- is: the small bodies (`sim::critter`) drawn of any species from their table, the box as the hit test sees it
- aka: critters.rs, small bodies, critter boxes
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/critters.rs`
- needs: critters-and-packs
- used by: first-hunt, class-courses
- try: not verified

### grown-body-parts
- is: a grown creature body's parts worked out by rule from the species table: the shapes each part is grown in (contours), horns, spines, claws and quills, armour (carapace), and the Galewing and Mantis parts (anatomy)
- aka: contour, horns, carapace, anatomy, exploration 0027 0030 0031, grown bodies, sculpted Ridgeback armour
- kind: look
- state: BUILT (last touched 2026-12-31); the grow step itself is in creature-skins
- lives: `crates/game/src/contour.rs`; `crates/game/src/horns.rs`; `crates/game/src/carapace.rs`; `crates/game/src/anatomy.rs`; [0030 target body](../../design/exploration/0030_a_target_body.md); [0027 contours](../../design/exploration/0027_contours.md); [0031 two more targets](../../design/exploration/0031_two_more_targets.md)
- needs: creature-skins
- used by: pretty-switch (conceptual: pretty.rs is only the switch), crossbreed-hand-edits
- try: variable-driven ignored mesh dumps in `grown.rs`, `bred.rs` (code map: switches)

### crossbreed-hand-edits
- is: a crossbreed touched by hand: each intermediate step hand-edited as the owner asked (exploration 0033)
- aka: touch.rs, hand-edited crossbreeds, 0033
- kind: look
- state: BUILT (last touched 2026-12-31); mesh dump is ignored by default, variable-driven
- lives: `crates/game/src/touch.rs`; [0033](../../design/exploration/0033_hand_edited_crossbreeds.md); [0032 growing crossbreeds](../../design/exploration/0032_growing_crossbreeds.md)
- needs: grown-body-parts, bred-kinds
- used by: 
- try: the ignored test in `touch.rs` (see switches)

### species-looks
- is: what each creature looks like: one `Look` per species (ridgeback, galewing, mantis, pair, hornback, mireback, sandmaw, broodmother, veilstalker, siegeshell, gnawers, gnats) with its own paint and decorations, and the table that holds them
- aka: species/, Look, beast.rs looks
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/species/`
- needs: hand-built-monsters, paint-material (conceptual: its Paint is its own colour struct, drawn in the paint material by others)
- used by: first-hunt
- try: arenas of hand-built monsters via `arena-picker`

### class-models-drawn
- is: the classes drawn as skinned characters rather than mannequins (built by `art/<class>/build.py`, joints the game's twenty-one), with F6 close inspection; the Bulwark is still the mannequin
- aka: models.rs, ModelsPlugin, glb, inspect.rs, F6, SHOT_PORTRAIT, a character is a script
- kind: look
- state: BUILT (last touched 2026-12-31); Bulwark has no model (PAUSED, kit-bulwark)
- lives: `crates/game/src/models.rs`; `crates/game/src/inspect.rs`; [cast look](../../design/cast-look.md); [0024](../../design/exploration/0024_a_character_done_properly.md)
- needs: skeleton-and-ik, clip-playing, kit-champion (conceptual: one drawn model per class - no kit module is called), kit-reaver (conceptual: one drawn model per class - no kit module is called), kit-elementalist (conceptual: one drawn model per class - no kit module is called), kit-blood-mage, kit-dual-mage (conceptual: one drawn model per class - no kit module is called)
- used by: painted-cast, class-advancement
- try: `tests/model.rs`; F6 in a game

### reaver-coat-and-ink
- is: the Reaver's coat tails on springs and her shadow drawn in ink
- aka: coat.rs, ink.rs, ink*.wgsl, ink shadow
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/coat.rs`; `crates/game/src/ink.rs`
- needs: class-models-drawn (conceptual: swings joints of that model through the skeleton, no call into models.rs), kit-reaver (conceptual: drawn for the Reaver class, reads no kit code)
- used by: 
- try: F6 or a Reaver in game

### reaver-blades-and-marks
- is: the Reaver's drawing: the meshes her thrown blades and shuriken use, the arc her blades cut, and her marks on a body (setups and cash-ins)
- aka: blades.rs, slash.rs, marks.rs, shadow blades, exploration 0040
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/blades.rs`; `crates/game/src/slash.rs`; `crates/game/src/marks.rs`; [0040](../../design/exploration/0040_reaver_setups_and_cash_ins.md)
- needs: kit-reaver, blade-and-dash-trails
- used by: 
- try: Reaver in game
