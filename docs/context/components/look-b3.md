# Look components: the Bevy program and the presentation logic (slice 2B, part 3)

Format and rules: [README](README.md). The drawn side decides nothing; each piece draws the simulation's own numbers.

### blade-and-dash-trails
- is: Draws the arc a blade leaves and the streak behind a dash as a painted ribbon. Could add trails to any fast move.
- aka: swing.rs, trail.rs, swing.wgsl, emit_champions, emit_scythes, ribbons
- kind: look
- state: BUILT; not the same as the swim or wade poses
- lives: `crates/game/src/swing.rs`; `crates/view/src/trail.rs`
- needs: move-tables
- try: any melee in game

### champion-weapon-drawn
- is: Draws the Champion's weapon where the hit test really is. Could show any weapon's true reach.
- aka: arms.rs, liquid weapon, sword hammer spear drawn
- kind: look
- state: BUILT; weapon fade near a wall is OWED for model classes
- lives: `crates/view/src/arms.rs`; `crates/view/tests/arms.rs`
- needs: kit-champion, overlay-hitbox-rule, blade-and-dash-trails
- try: `cargo test -p view --test arms`

### blood-mage-scythe-drawn
- is: Draws the Blood mage's scythe and the essence around it that is its reach. Could show reach as a visible thing.
- aka: scythe.rs, essence, reach drawn
- kind: look
- state: BUILT
- lives: `crates/view/src/scythe.rs`
- needs: kit-blood-mage
- try: Blood mage in game

### dual-mage-wings-drawn
- is: Draws six wings on the Dual mage's back for her two bars. Could turn any meter into a body feature.
- aka: wings.rs, six wings, bars as wings
- kind: look
- state: BUILT
- lives: `crates/view/src/wings.rs`; `crates/view/tests/wings.rs`
- needs: kit-dual-mage
- try: `cargo test -p view --test wings`

### champion-bear-drawn
- is: Draws a bear of pale light rearing over the Champion during a wind-up and swinging a great paw. Could show any summoned spirit.
- aka: bear.rs, bear.wgsl, the Bear, Rush bear
- kind: look
- state: BUILT
- lives: `crates/game/src/bear.rs`; `crates/game/src/bear.wgsl`
- needs: kit-champion
- try: Champion's ability in game

### twin-lance-drawn
- is: Draws the Dual mage's Twin lance. Could reuse its look for similar piercing shots.
- aka: twinlance.rs, lance drawn
- kind: look
- state: BUILT
- lives: `crates/game/src/twinlance.rs`
- needs: kit-dual-mage
- try: Dual mage ability in game

### vise-drawn
- is: Draws the Elementalist's Vise. Could reuse its look for squeezing ground effects.
- aka: vise.rs, Vise
- kind: look
- state: BUILT
- lives: `crates/game/src/vise.rs`
- needs: kit-elementalist
- try: Elementalist ability in game

### thorns-and-claimed-ground-drawn
- is: Draws the Blood mage's Thorns and her claimed ground as one surface. Could show any area a player has taken over.
- aka: thorns.rs, claimed.rs, claimed ground, pools
- kind: look
- state: BUILT
- lives: `crates/game/src/thorns.rs`; `crates/game/src/claimed.rs`
- needs: kit-blood-mage
- try: Blood mage in game

### lever-drawn
- is: Draws the Shadow Reaver's Lever. Could reuse its look for grabbing moves.
- aka: lever.rs, Lever
- kind: look
- state: BUILT
- lives: `crates/game/src/lever.rs`
- needs: kit-reaver
- try: Reaver ability in game

### element-effects
- is: Makes flame, rubble, wind, thorns and droplets as real things, each in a class's own style. Worth a look for any elemental effect.
- aka: fx.rs, effect pieces, elemental effects, exploration 0024 section 10
- kind: look
- state: BUILT
- lives: `crates/game/src/fx.rs`; [0024](../../design/exploration/0024_a_character_done_properly.md)
- needs: none
- try: Elementalist in game

### glide-pods-stopgap
- is: Draws the three glide seed pods as lantern-seeds with a fringe of petals. A placeholder to be thrown away whole.
- aka: pod_stopgap.rs, seed pods, lantern-seed, sim::glide
- kind: look
- state: PARTLY; a stopgap by its own description
- lives: `crates/game/src/pod_stopgap.rs`
- needs: glide-pods, paint-material
- try: not verified

### windup-glint
- is: Shows a short bar at the screen edge nearest an off-screen creature winding up a move at you, gone when the hit is out. Could warn of any unseen threat.
- aka: glint.rs, edge glint, windup bar, The Pair section 6
- kind: look
- state: BUILT
- lives: `crates/game/src/glint.rs`
- needs: none
- try: a hunt with a creature circling out of view (not verified)

### recovery-cue-drawn
- is: Shows when you can act again: a ring closing onto the body, and a lit rim on a body thrown or down. Could signal vulnerability windows without words.
- aka: recovery_cue.rs, view::cue, recovery ring, act-again cue
- kind: look
- state: BUILT; the owner's rule is no words
- lives: `crates/game/src/recovery_cue.rs`; `crates/view/src/cue.rs`; [recovery intent](../intent/recovery.md)
- needs: knockdown-recovery (design: draws the get-up window this stream builds, the owner's no-words rule; docs/context/intent/recovery.md), knockdown-fall, clip-playing
- try: a knockdown in the first hunt (not verified)

### camp-rest-drawn
- is: Shows resting at the camp fire: the fire flares, a warm ring runs along the ground and a glow wraps the fighter for a second. Could mark any safe-place healing.
- aka: rest.rs, bonfire deal, fire flare
- kind: look
- state: BUILT; the sound for it is owed
- lives: `crates/game/src/rest.rs`
- needs: camp-fire-rest, reaver-blades-and-marks
- try: not verified

### morph-meal-seen
- is: Makes a morph's meal hard to miss: a magenta ring and column of light, with the camera pulled in for a close-up on a nearby companion. Could stage any key event.
- aka: meal.rs, morph_pop.rs, meal_camera, pull_in_request, the owner 2026-12-19 and 2026-12-28
- kind: look
- state: BUILT
- lives: `crates/game/src/meal.rs`; `crates/game/src/morph_pop.rs`; `crates/view/src/meal_camera.rs`
- needs: morph-creature
- try: feed a morph a trophy in game (not verified)

### dying-hunter-drawn
- is: Draws the dying hunter on the wake ledge, half lying propped on an elbow with a stain on her coat. Could pose any figure with no engine.
- aka: hunter.rs, Maren, wake ledge figure
- kind: look
- state: BUILT
- lives: `crates/game/src/hunter.rs`; `crates/view/src/hunter.rs`; [open20 round](../../world/open20/README.md)
- needs: underfall-wake-ledge, skeleton-and-ik, look-class-colours
- try: `./scripts/cargo.sh run --release -p game -- --novice`

### skeleton-and-ik
- is: Holds the game's twenty-one joints with limits, poses as joint angles and two-bone reaching. Worth a look before any animation work.
- aka: skeleton.rs, Joint, build_for, pose.rs, ik.rs, math.rs, 21 joints
- kind: look
- state: BUILT; changing the skeleton means rebuilding every model
- lives: `crates/view/src/skeleton.rs`; `crates/view/src/pose.rs`; `crates/view/src/ik.rs`; `crates/view/src/math.rs`; `crates/view/tests/kinematics.rs`
- needs: move-tables, world-snapshot
- try: `cargo test -p view --test kinematics`

### clip-playing
- is: Chooses which animation plays, blends between clips and smooths motion between two simulation states for display. Could drive any new character's animation.
- aka: play.rs, clips.rs, interp.rs, pose_for, Crossfade, PlayerView, interpolate
- kind: look
- state: BUILT
- lives: `crates/view/src/play.rs`; `crates/view/src/clips.rs`; `crates/view/src/interp.rs`
- needs: baked-animation-tables, skeleton-and-ik, world-snapshot
- try: `cargo test -p view`
