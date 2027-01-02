# Look components: the Bevy program and the presentation logic (slice 2B, part 3)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### blade-and-dash-trails
- is: the arc a blade leaves and the streak behind a dash: a ribbon (engine-free `view::trail`) painted by its own shader
- aka: swing.rs, trail.rs, swing.wgsl, emit_champions, emit_scythes, ribbons
- kind: look
- state: BUILT (last touched 2026-12-31); not to be confused with `view::swim` or the wade poses
- lives: `crates/game/src/swing.rs`; `crates/view/src/trail.rs`
- needs: move-tables
- used by: reaver-blades-and-marks, champion-weapon-drawn
- try: any melee in game

### champion-weapon-drawn
- is: the Champion's weapon as a thing you can see, drawn where the hit test is (liquid shapes, engine-free in `view::arms`)
- aka: arms.rs, liquid weapon, sword hammer spear drawn
- kind: look
- state: BUILT (last touched 2026-12-31); the weapon fade near a wall is OWED for the model classes (camera.md)
- lives: `crates/view/src/arms.rs`; `crates/view/tests/arms.rs`
- needs: kit-champion, overlay-hitbox-rule
- used by: class-models-drawn (conceptual: a part of the Champion look drawn from swing.rs)
- try: `cargo test -p view --test arms`

### blood-mage-scythe-drawn
- is: the Blood mage's scythe and the essence around it that is the reach
- aka: scythe.rs, essence, reach drawn
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/view/src/scythe.rs`
- needs: kit-blood-mage
- used by: class-models-drawn (conceptual: placed by main.rs and swing.rs not by models.rs)
- try: Blood mage in game

### dual-mage-wings-drawn
- is: the wings on the Dual mage's back: her two bars drawn as six wings
- aka: wings.rs, six wings, bars as wings
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/view/src/wings.rs`; `crates/view/tests/wings.rs`
- needs: kit-dual-mage
- used by: class-models-drawn (conceptual: drawn from main.rs beside the model)
- try: `cargo test -p view --test wings`

### champion-bear-drawn
- is: the Champion's Bear: a bear of pale light rearing over him while he winds up, swinging one great paw with him
- aka: bear.rs, bear.wgsl, the Bear, Rush bear
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/bear.rs`; `crates/game/src/bear.wgsl`
- needs: kit-champion
- used by: 
- try: Champion's ability in game

### twin-lance-drawn
- is: the Dual mage's Twin lance drawn
- aka: twinlance.rs, lance drawn
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/twinlance.rs`
- needs: kit-dual-mage
- used by: 
- try: Dual mage ability in game

### vise-drawn
- is: the Elementalist's Vise drawn
- aka: vise.rs, Vise
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/vise.rs`
- needs: kit-elementalist
- used by: 
- try: Elementalist ability in game

### thorns-and-claimed-ground-drawn
- is: the Blood mage's Thorns, and her claimed ground drawn as one surface
- aka: thorns.rs, claimed.rs, claimed ground, pools
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/thorns.rs`; `crates/game/src/claimed.rs`
- needs: kit-blood-mage
- used by: 
- try: Blood mage in game

### lever-drawn
- is: the Shadow Reaver's Lever drawn
- aka: lever.rs, Lever
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/lever.rs`
- needs: kit-reaver
- used by: 
- try: Reaver ability in game

### element-effects
- is: the elements as things rather than primitives (flame, rubble, wind, thorns, droplets and their textures) in each class's own style (owner 2026-10-21: effects "in the correct style")
- aka: fx.rs, effect pieces, elemental effects, exploration 0024 section 10
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/fx.rs`; [0024](../../design/exploration/0024_a_character_done_properly.md)
- needs: kit-elementalist (conceptual: draws her elements - reads no kit module), kit-blood-mage (conceptual: draws her elements - reads no kit module)
- used by: none
- try: Elementalist in game

### glide-pods-stopgap
- is: the three glide seed pods drawn as lantern-seeds with a fringe of petals in the game's own paint
- aka: pod_stopgap.rs, seed pods, lantern-seed, sim::glide
- kind: look
- state: PARTLY: a STOPGAP by its own code map ("to be thrown away whole"); last touched 2026-12-31
- lives: `crates/game/src/pod_stopgap.rs`
- needs: glide-pods, paint-material
- used by: 
- try: not verified

### windup-glint
- is: a short bar at the screen edge nearest a creature that is off screen while it winds up a move at you (and gone the frame the hit is out); read from `Monster::telegraph`
- aka: glint.rs, edge glint, windup bar, The Pair section 6
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/glint.rs`
- needs: floor-signs-telegraphs (conceptual: both read Monster::telegraph, glint.rs does not call the signs)
- used by: 
- try: a hunt with a creature circling out of view (not verified)

### recovery-cue-drawn
- is: "you can act now", on the body: a ring that starts wide and closes onto the body until the window ends, and a lit rim on a body that is thrown or down; read from snapshot fields so no clock pops on a rollback
- aka: recovery_cue.rs, view::cue, recovery ring, act-again cue
- kind: look
- state: BUILT (last touched 2027-01-02); owner's rule: no words (recovery.md)
- lives: `crates/game/src/recovery_cue.rs`; `crates/view/src/cue.rs`; [recovery intent](../intent/recovery.md)
- needs: knockdown-recovery, knockdown-fall
- used by: knockdown-recovery (conceptual: a stream part)
- try: a knockdown in the first hunt (not verified)

### camp-rest-drawn
- is: a rest at the camp fire seen: the fire flares, a ring of warm light runs along the ground and a warm glow wraps the fighter for about a second; read from `World::rested`, no text
- aka: rest.rs, bonfire deal, fire flare
- kind: look
- state: BUILT (last touched 2027-01-02); the sound is owed from the same cue per its header
- lives: `crates/game/src/rest.rs`
- needs: camp-fire-rest
- used by: camp-before-the-hunt
- try: not verified

### morph-meal-seen
- is: a morph's meal seen and heard, and made hard to miss: a magenta ring and column of light, with the local camera pulled in for a 72-tick close-up on a nearby companion; no text
- aka: meal.rs, morph_pop.rs, meal_camera, pull_in_request, the owner 2026-12-19 and 2026-12-28
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/meal.rs`; `crates/game/src/morph_pop.rs`; `crates/view/src/meal_camera.rs`
- needs: morph-creature, camera-rig (conceptual: meal_camera::focus works along the rig's boom arm, passed in by main.rs)
- used by: morph-companion
- try: feed a morph a trophy in game (not verified)

### dying-hunter-drawn
- is: the dying hunter on the Underfall's wake ledge: Maren in the Dual mage coat with a stain, half lying on one hip propped on an elbow, head turned; the pose is engine-free in `view::hunter`
- aka: hunter.rs, Maren, wake ledge figure
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/game/src/hunter.rs`; `crates/view/src/hunter.rs`; [open20 round](../../world/open20/README.md)
- needs: underfall-wake-ledge, skeleton-and-ik
- used by: intro-cutscene
- try: `./scripts/cargo.sh run --release -p game -- --novice`

### skeleton-and-ik
- is: the game's twenty-one joints with bones, limits and forward kinematics, a pose as joint angles, two-bone inverse kinematics and the small vector and quaternion maths to pose a skeleton
- aka: skeleton.rs, Joint, build_for, pose.rs, ik.rs, math.rs, 21 joints
- kind: look
- state: BUILT (last touched 2026-12-31); a change to the skeleton is a model rebuild (tests/model.rs)
- lives: `crates/view/src/skeleton.rs`; `crates/view/src/pose.rs`; `crates/view/src/ik.rs`; `crates/view/src/math.rs`; `crates/view/tests/kinematics.rs`
- needs: 
- used by: class-models-drawn, clip-playing, class-motion-poses, wader-poses, dying-hunter-drawn
- try: `cargo test -p view --test kinematics`

### clip-playing
- is: which animation plays and the blend between them (`pose_for`, crossfades, shadow poses), the list of clips and lengths that is a contract with `anim`, and render interpolation that blends two snapshots for the display
- aka: play.rs, clips.rs, interp.rs, pose_for, Crossfade, PlayerView, interpolate
- kind: look
- state: BUILT (last touched 2027-01-02 for play; interp and clips 2026-12-31)
- lives: `crates/view/src/play.rs`; `crates/view/src/clips.rs`; `crates/view/src/interp.rs`
- needs: baked-animation-tables, skeleton-and-ik, world-snapshot
- used by: class-models-drawn, recovery-cue-drawn
- try: `cargo test -p view`
