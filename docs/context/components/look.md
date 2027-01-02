# Look components: how the simulation's pieces are drawn (slice 1, half A)

Format and rules: [README](README.md). Rule of the house: the drawn side decides nothing; each piece draws the simulation's own numbers (the box you see is the box a blow is tested against). Naming trap: **"the quarry, drawn" is `game::quarry`** (the burrowing tail); the first hunt's animal is drawn by `game::bredskin` / `game::wild`.

### heave-plates-drawn
- is: Shows the broken ground as separate slabs of earth with visible edges, sides and tops at the heights the simulation says. Could drive any scene where land splits and shifts; worth a look before drawing moving terrain another way.
- aka: view::heave, game::heave, Broken, ground_mesh, plates drawn, drawn plates, the plates' tops and sides, `cut_earth`, `--heave` drawing
- kind: look
- state: BUILT; moving ground needs a fresh mesh published whenever it is replaced, or the first frame freezes
- lives: `crates/view/src/heave.rs`; `crates/game/src/heave.rs`; `crates/game/src/earth.rs`; `crates/game/src/stream.rs`; `crates/view/tests/rock.rs`; [design 0046](../../design/exploration/0046_ground_that_breaks.md); [ground-break page](../first-hour/ground-break.md)
- needs: heave-plates, heave-scenery, terrain-queries, bowl-ground-colour
- try: `./scripts/cargo.sh run --release -p game -- --heave` (`?heave`; `--ride` to ride a plate)

### heave-dust-drawn
- is: Puffs soft dust where the ground breaks, thinned out where it meets the floor. Could dress any crumbling or impact moment with dust that needs no stored state.
- aka: dust, heavedust, view::dust, puffs, MAX_PUFFS, the plates' dust, dust of the break
- kind: look
- state: BUILT
- lives: `crates/view/src/dust.rs`; `crates/game/src/heavedust.rs`; `crates/game/tests/warm.rs`
- needs: heave-plates, heave-plates-drawn
- try: `--heave` in the game

### drawn-soil-mesh
- is: Draws the upper bowl's ground as moving soil: torn hole edges, grass carried across gaps, breakage spreading from the impact, a wake behind a burrower, falling slabs and loose earth. Worth a look for any scene where the ground tears open and reacts.
- aka: bowl_holes, breakage, shelves, wake, wake sampling, the soil, the drawn roof, show_roof, the holes, plug rows drawn, soil in flight
- kind: look
- state: BUILT; publish a new mesh when the moving soil is replaced, or the first mound freezes. Its smooth swell is wrong for the pass breaker (see pass-breaker-ground)
- lives: `crates/game/src/bowl_holes.rs`; `crates/game/src/bowl_holes/breakage.rs`; `crates/game/src/bowl_holes/breakage/wake.rs`; `crates/game/src/bowl_holes/breakage/shelves.rs`; `crates/game/src/bowl_grass.rs`; `crates/game/src/bowl_trees.rs`; [ground-break page](../first-hour/ground-break.md)
- needs: heave-bowl-failure, heave-plates, heave-scenery, intro-cutscene (bowl_holes uses introland::segment and girth for the tail's body), bowl-ground-colour
- try: `cargo test -p game bowl_holes::breakage`; `--ambush 40` for a long trail

### pass-breaker-ground
- is: Should show plates of shattered earth heaving under the burrowing monster in the live hunt, instead of a smooth wave. Could reuse the broken-ground plates already built elsewhere.
- aka: the crest, the wave sim, the swell, pressed-up mound, the wake ground, the ground under the burrower, plates under the pass breaker
- kind: look
- state: OWED; the owner asked for plates; the smooth swell that exists now is the wrong thing
- lives: `crates/game/src/bowl_holes/breakage/wake.rs`; `crates/game/src/quarry/tip.rs`; [ground-break page](../first-hour/ground-break.md); [design 0046](../../design/exploration/0046_ground_that_breaks.md)
- needs: heave-plates, heave-plates-drawn, pass-breaker-monster, heave-scenery
- try: `--ambush 24` shows the current smooth swell; `--heave` shows the plates

### pass-breaker-drawn
- is: Draws the burrowing monster's tail from its real hit boxes: scaled back and flank plates, pale when cracked, raw red where a plate is off, and a false quarry grown at the tip. Worth a look for any long segmented creature.
- aka: game::quarry, quarry drawn, the tail drawn, scutes, tip.rs, the false quarry, the tip drawn, hide of the tail
- kind: look
- state: BUILT; reading the tip from the player's camera is still an open review item
- lives: `crates/game/src/quarry.rs`; `crates/game/src/quarry/tip.rs`; `crates/look/src/hide.rs`; `crates/look/src/swatch.rs`; [quarry design](../../world/creatures/quarry/design.md); [live hunt page](../first-hour/quarry.md)
- needs: pass-breaker-monster, creature-boxes-drawn, see-through-window (quarry.rs uses view::through), paint-material
- try: `--ambush 24`; `--quarry`

### creature-boxes-drawn
- is: Draws every generated creature as its hit boxes, posed from the game state and coloured from its genes; swarms become a pool of small boxes. Could be the default look for any new kind before it has a finished skin.
- aka: game::wild, view::wild, boxes, painted boxes, mites, MAX_MITES, swarm drawn, the box you see is the box a blow is tested against
- kind: look
- state: BUILT; the fallback for any kind with no grown skin
- lives: `crates/game/src/wild.rs`; `crates/view/src/wild.rs`; `crates/look/src/brood.rs`; [drawing page](../creatures/drawing.md)
- needs: bred-creatures, creature-generator, bred-kinds, brood-coats
- try: `./scripts/cargo.sh run --release -p game -- --underfall`

### creature-skins
- is: Grows one smooth skinned body for a creature over the same boxes a blow is tested against, made ahead of time from its genes. Worth a look for getting any new creature out of the box look.
- aka: grown skin, bredskin, bred skins, assets/bred, `.bred` files, bake-bred, BAKED, grown.rs, anatomy_of, skins, the owner's rule to judge animals by grown skin, stand-line-up
- kind: look
- state: PARTLY; ten kinds have skins and the rest draw as boxes; nine of the ten are stale against the builder. Stand-and-view tool ON BRANCH claude/world-first-hunt
- lives: `crates/game/src/bredskin.rs`; `crates/game/src/bredskin/contact.rs`; `crates/game/src/bred.rs`; `crates/game/src/grown.rs`; `crates/view/src/bred.rs`; `crates/game/assets/bred/65.bred`; [drawing page](../creatures/drawing.md)
- needs: creature-generator, bred-creatures, first-hunt-animal, look-creature-colours, creature-boxes-drawn, brood-coats
- try: `./scripts/bake-bred.sh 65`

### brood-coats
- is: Gives each generated creature a colour from its genes: its own body colour, its school's colour, darker above and paler below, weapons in bone. Could colour any newly bred kind so neighbours look different.
- aka: brood, look::brood, coats, coat_of_genome, taper, brood_coats, bake_coats, body colour from genes
- kind: look
- state: BUILT; the colour table must be re-baked after home changes, and its test compares exact decimals so a bake on another machine can fail
- lives: `crates/look/src/brood.rs`; `crates/look/src/brood_coats.rs`; `crates/look/src/hide.rs`; [drawing page](../creatures/drawing.md)
- needs: bred-homes-ecology, creature-generator
- try: `cargo run -p look --example bake_coats`

### floor-signs-telegraphs
- is: Paints warning marks on the ground, such as lanes, discs and fans, that show where an attack is about to land, visible over anything. Could telegraph any new creature move with no new drawing code.
- aka: telegraphs, floor markers, floor marks, lane, disc, fan, MarkMaterial, charge lane, charge_cue, sign.rs, signs.rs, the violet lane, warning marks
- kind: look
- state: BUILT; the first hunt's rear slam mark is only partly readable
- lives: `crates/sim/src/sign.rs`; `crates/game/src/signs.rs`; `crates/game/src/beast.rs`; `crates/sim/src/breed/stone.rs`; `crates/sim/tests/charge_lane.rs`; [first-hunt tuning 2](../creatures/first-hunt-tuning-2.md)
- needs: first-hunt-rules (for the charge lane), hand-built-monsters, look-creature-colours
- try: `./scripts/test-all.py -p sim --only charge_lane`; `./scripts/cargo.sh run --release -p game -- --harrowgate --p1 reaver`

### health-bars
- is: Shows each creature's health bar above it, the pale slice a hit just took and a slow mend, one bar for a whole swarm, hidden behind walls. Could serve any new creature with a health pool.
- aka: bars, creature bars, vitals, the mend, a left animal's mending, view::bars, game::bars, health bar, creature health bars
- kind: look
- state: BUILT; a mend is drawn only as the bar, nothing else
- lives: `crates/view/src/bars.rs`; `crates/game/src/bars.rs`; `crates/game/src/vitals.rs`; [first-hunt tuning 2](../creatures/first-hunt-tuning-2.md); [bars README](../../world/bars/README.md); [offer 09](../../world/systems/offer-09.md)
- needs: bred-creatures, first-hunt-rules, hand-built-monsters
- try: `./scripts/cargo.sh test -p view --test bars`

### first-hunt-pose
- is: Shows the first hunt's animal tiring, with a low hold and lowered head, and rocking when a blow lands in its opening. Worth a look for conveying a creature's state through body language alone.
- aka: spent, the frill drops, slump, opening rock, Stricken::bred, hit recoil, recovering (open), the drawn slump
- kind: look
- state: BUILT; whether a fresh player learns to save a swing for the drop is an open review item
- lives: `crates/view/src/hits.rs`; `crates/view/src/wild.rs`; `crates/game/src/hitfx.rs`; `crates/game/src/flash.rs`; `crates/view/tests/rock.rs`; `crates/view/tests/first_hunt_spent.rs`; [first hunt page](../creatures/first-hunt.md)
- needs: first-hunt-rules, first-hunt-animal, hit-body-fx, creature-skins
- try: `./scripts/test-all.py -p view --only rock,first_hunt_spent`

### hit-body-fx
- is: Shows a landed blow on the body struck: it goes pale and rocks away, for creatures and fighters alike. Could make every hit readable without extra effects.
- aka: hitfx, hits body, stricken, impact look, hit flash, recoil, damage numbers, the "!" number, special hits
- kind: look
- state: PARTLY; offered as an on-trial option, not verified whether it is now the default
- lives: `crates/game/src/hitfx.rs`; `crates/game/src/hits.rs`; `crates/view/src/hits.rs`; `crates/game/src/impact.rs`; [juice, failure and calibration research](../../design/juice-failure-calibration.md); [hits README](../../world/hits/README.md); [hit films](../../world/hits/films.md); ["!" numbers](../../world/numbers/special-hits.md); [offer 14](../../world/systems/offer-14.md)
- needs: hit-resolution, look-creature-colours, lingering-effects
- try: `--hits body`

### cart-drawn
- is: Draws the war sledge from the film: its hull, open or shut state, ropes, who hauls it and the crew at the mast. Could draw any sledge or cart the simulation tracks.
- aka: game::cart, cart crew, crew.rs, the sledge drawn, drawn cart, the cart's lines drawn
- kind: look
- state: BUILT; outriggers and flukes are drawn but not solid
- lives: `crates/game/src/cart.rs`; `crates/game/src/cart/crew.rs`; [cart brief](../../world/intro/briefs/cart.md)
- needs: harpoon-cart, harpoon-irons
- try: `--cart` in the game (`--scene` for the whole)

### sky-and-fog
- is: Gives every scene a sky and a distance haze that fades far things to the horizon colour. Could set the mood of any new place by naming one colour.
- aka: sky, dome, skies, fog, haze, horizon, look::sky, skies sheet
- kind: look
- state: BUILT
- lives: `crates/game/src/sky.rs`; `crates/look/src/sky.rs`; `crates/look/src/skies.rs`; `crates/look/src/palette.rs`
- needs: (nothing here), look-wash-strokes, look-cave-light
- try: `cargo run -p look --example skies`

### bowl-ground-colour
- is: Colours the bowl's land by what it is: meadow, trodden trail, river gravel, banks, ledged rock where steep, scree at the foot. Could colour any new stretch of land from a few numbers.
- aka: look::bowl, bowl_ground, the bowl's colours, meadow palette, the normal ground material
- kind: look
- state: BUILT; the opening's ground must stay in the surrounding meadow's colours right up to the break
- lives: `crates/look/src/bowl.rs`; `crates/game/src/bowl_ground.rs`; `crates/look/src/palette.rs`
- needs: atlas-plan, look-cave-light
- try: `cargo run -p look --example skies` (bowl sky); the bowl in `--ambush`

### advancement-flash
- is: Plays a column of light, rays and drifting motes round a seat that is becoming a class, in the class's colour. Reserved for class advancement only.
- aka: the ascend flash, class advancement flash, the level-up flash, "a flash thing a bit like MS level up" (owner), becoming flash
- kind: look
- state: BUILT; how it looks in a picture is unchecked
- lives: `crates/game/src/ascend.rs`
- needs: class-advance-table, look-class-colours (ascend.rs uses look::class::colour), reaver-blades-and-marks, pipelines-warm-rule (design: new materials go on the warm list; CLAUDE.md "A pipeline compiled mid-fight is a hitch")
- try: take the plate to a camp hunter in the game; `--sight screen` tells the tester the advancement in words, not the flash.

### lit-way-look
- is: Marks the road to the first hunt with hunters' stakes, amber lanterns and a banner on the crest, or with lozenges, or with nothing. Worth a look for guiding a player without text.
- aka: the lit way, the way, lit stakes, stakes and banner, lozenges, way-back marks, the markers, "the way to the hunt"
- kind: look
- state: BUILT; the owner is choosing between stakes, lozenges and no markers
- lives: `crates/game/src/camp/guidance.rs`; `crates/sim/src/harrow/way.rs`; `crates/eye/src/marks.rs`
- needs: harrowgate-camp, look-underfall-ground, look-lights-and-pods
- try: `cargo run -p game -- --way stakes|lozenges|none`; the tester's picture draws the stakes (`eye::marks::lit_way`), none with `play --way none`.
