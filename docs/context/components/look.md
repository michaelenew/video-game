# Look components: how the simulation's pieces are drawn (slice 1, half A)

Format and rules: [README](README.md). Rule of the house: the drawn side decides nothing; each piece draws the simulation's own numbers (the box you see is the box a blow is tested against). Naming trap: **"the quarry, drawn" is `game::quarry`** (the burrowing tail); the first hunt's animal is drawn by `game::bredskin` / `game::wild`.

### heave-plates-drawn
- is: the broken ground as shapes and meshes: plate outlines, tops at the simulation's own heights, earth down the sides, the land cut once a tile so only cells that never move are in the ground mesh; the shapes are engine-free (`view::heave`), the Bevy half builds a mesh a stretch of line
- aka: view::heave, game::heave, Broken, ground_mesh, plates drawn, drawn plates, the plates' tops and sides, `cut_earth`, `--heave` drawing
- kind: look
- state: BUILT (last changed 2026-12-31); 0046 step 4 drawn. The colours are the land's and `look::Palette::cut_earth`. A trap shared with `drawn-soil-mesh`: a new mesh handle must be published when moving ground is replaced, or the first frame freezes
- lives: `crates/view/src/heave.rs`; `crates/game/src/heave.rs`; `crates/game/src/earth.rs`; `crates/game/src/stream.rs`; `crates/view/tests/rock.rs`; [design 0046](../../design/exploration/0046_ground_that_breaks.md); [ground-break page](../first-hour/ground-break.md)
- needs: heave-plates, heave-scenery, terrain-queries
- used by: heave-dust-drawn, pass-breaker-ground (OWED), intro-cutscene
- try: `./scripts/cargo.sh run --release -p game -- --heave` (`?heave`; `--ride` to ride a plate)

### heave-dust-drawn
- is: the dust where the ground breaks: which puffs there are on a frame (`view::dust`, a function of the heave's record and the frame, no memory) and one mesh written over each frame by the Bevy half (`MAX_PUFFS` soft ragged discs, thinned where they meet the ground)
- aka: dust, heavedust, view::dust, puffs, MAX_PUFFS, the plates' dust, dust of the break
- kind: look
- state: BUILT (last changed 2026-12-31); the standard blended material is primed by `game::warm` as the mesh is made
- lives: `crates/view/src/dust.rs`; `crates/game/src/heavedust.rs`; `crates/game/tests/warm.rs`
- needs: heave-plates, heave-plates-drawn
- used by: pass-breaker-ground (conceptual: owed, its files do not call the dust yet), intro-cutscene
- try: `--heave` in the game

### drawn-soil-mesh
- is: the upper bowl's ground drawn as moving soil: the two holes' torn edges, shelves carrying grass across the spans the ground renderer cuts out, breakage that reads the simulation's breach tick and impact point (footing samples `failure_delay`), the wake (`wake.rs`: one contact history per local simulation step), the fresh rim, falling slabs and loose earth
- aka: bowl_holes, breakage, shelves, wake, wake sampling, the soil, the drawn roof, show_roof, the holes, plug rows drawn, soil in flight
- kind: look
- state: BUILT (last changed 2026-12-31). Its own check: publish a new mesh handle when the moving soil is replaced (an overhead replay once showed a frozen first mound). The wake and crease marks carry no collision. The smooth pressed-up crest the wake sometimes reads as is the wrong thing for the pass breaker: plates are owed (owner 2027-01-02, see `pass-breaker-ground`)
- lives: `crates/game/src/bowl_holes.rs`; `crates/game/src/bowl_holes/breakage.rs`; `crates/game/src/bowl_holes/breakage/wake.rs`; `crates/game/src/bowl_holes/breakage/shelves.rs`; `crates/game/src/bowl_grass.rs`; `crates/game/src/bowl_trees.rs`; [ground-break page](../first-hour/ground-break.md)
- needs: heave-bowl-failure, heave-plates, heave-scenery, intro-cutscene (bowl_holes uses introland::segment and girth for the tail's body)
- used by: pass-breaker-ground (conceptual: shares wake.rs, the same breakage drawn)
- try: `cargo test -p game bowl_holes::breakage`; `--ambush 40` for a long trail

### pass-breaker-ground
- is: what the ground should look like under the burrowing monster in the live hunt: plates of shattered earth from `sim::heave`, not a smooth swell
- aka: the crest, the wave sim, the swell, pressed-up mound, the wake ground, the ground under the burrower, plates under the pass breaker
- kind: look
- state: OWED. The owner (2027-01-02): "The pass breaker crest looks like a wave sim ... there is work elsewhere to produce plates of shattered earth ... Use that"; what is BUILT is the smooth swell, which is the wrong thing
- lives: `crates/game/src/bowl_holes/breakage/wake.rs`; `crates/game/src/quarry/tip.rs`; [ground-break page](../first-hour/ground-break.md); [design 0046](../../design/exploration/0046_ground_that_breaks.md)
- needs: heave-plates, heave-plates-drawn, heave-dust-drawn (conceptual: owed, its files do not call the dust yet), drawn-soil-mesh (conceptual: shares wake.rs, the same breakage drawn), pass-breaker-monster
- used by: pass-breaker-gameplay
- try: `--ambush 24` shows the current smooth swell; `--heave` shows the plates

### pass-breaker-drawn
- is: the burrowing tail drawn from the simulation's own boxes moved each frame: a back plate and a plate down each flank of every piece (flat-cut scutes), pale underneath; a cracked piece's plates split wide with broad pale lips ("pale means cracked"), raw red where a plate is off; the false quarry grown from the terminal scute
- aka: game::quarry, quarry drawn, the tail drawn, scutes, tip.rs, the false quarry, the tip drawn, hide of the tail
- kind: look
- state: BUILT (last changed 2026-12-31); the tip's aftermath is in map coordinates so a camera change cannot erase it. Reading the tip from the player's camera is a live review item (quarry.md, 34 m)
- lives: `crates/game/src/quarry.rs`; `crates/game/src/quarry/tip.rs`; `crates/look/src/hide.rs`; `crates/look/src/swatch.rs`; [quarry design](../../world/creatures/quarry/design.md); [live hunt page](../first-hour/quarry.md)
- needs: pass-breaker-monster, creature-boxes-drawn, see-through-window (quarry.rs uses view::through)
- used by: intro-cutscene, pass-breaker-gameplay
- try: `--ambush 24`; `--quarry`

### creature-boxes-drawn
- is: every bred creature drawn as its simulation boxes posed from the snapshot record by the creature's own drive, each box carrying vertex colours worked out from its genes; swarms as a fixed pool of `MAX_MITES` boxes moved to what `view::wild::mites` writes
- aka: game::wild, view::wild, boxes, painted boxes, mites, MAX_MITES, swarm drawn, the box you see is the box a blow is tested against
- kind: look
- state: BUILT (last changed 2026-12-31); the fallback for any kind with no baked skin
- lives: `crates/game/src/wild.rs`; `crates/view/src/wild.rs`; `crates/look/src/brood.rs`; [drawing page](../creatures/drawing.md)
- needs: bred-creatures, creature-generator
- used by: creature-skins (fallback), pass-breaker-drawn, health-bars (conceptual: the bar hangs over the drawn body but reads the snapshot)
- try: `./scripts/cargo.sh run --release -p game -- --underfall`

### creature-skins
- is: the grown skin: one smooth skinned body per baked kind in place of a box a part, grown offline from the genome over the very boxes a blow is tested against and kept as `assets/bred/<kind>.bred`; a joint a part is moved from the part's box at rest to its box now
- aka: grown skin, bredskin, bred skins, assets/bred, `.bred` files, bake-bred, BAKED, grown.rs, anatomy_of, skins, the owner's rule to judge animals by grown skin, stand-line-up
- kind: look
- state: PARTLY: baked for ten kinds (rows 3, 4, 7, 17, 24, 25, 26, 29, 31 and 65); any other body draws as painted boxes; the nine committed files other than 65 are stale against the builder and left alone. The stand tool (any body in daylight with its grown skin) is ON BRANCH `claude/world-first-hunt`
- lives: `crates/game/src/bredskin.rs`; `crates/game/src/bredskin/contact.rs`; `crates/game/src/bred.rs`; `crates/game/src/grown.rs`; `crates/view/src/bred.rs`; `crates/game/assets/bred/65.bred`; [drawing page](../creatures/drawing.md)
- needs: creature-generator, bred-creatures, first-hunt-animal
- used by: first-hunt-pose, underfall (conceptual: skins are drawn for the kinds the Underfall stocks)
- try: `./scripts/bake-bred.sh 65`

### brood-coats
- is: a bred creature's colour from its genes: a body colour of its own shared out over the roster so neighbours differ, the school's colour, darker above and pale below, weapons in bone; per-genome coats; the committed coat table
- aka: brood, look::brood, coats, coat_of_genome, taper, brood_coats, bake_coats, body colour from genes
- kind: look
- state: BUILT; the committed coat table is refreshed after home changes with `cargo run -p look --example bake_coats`. TRAP: its test compares floats exactly, and a bake from another machine can differ in the last digit and fail (main failed on this 2027-01-02, re-baked)
- lives: `crates/look/src/brood.rs`; `crates/look/src/brood_coats.rs`; `crates/look/src/hide.rs`; [drawing page](../creatures/drawing.md)
- needs: bred-table, bred-homes-ecology
- used by: creature-boxes-drawn, creature-skins, first-hunt-animal
- try: `cargo run -p look --example bake_coats`

### floor-signs-telegraphs
- is: the floor marks that tell a player what is coming: telegraph lanes, discs and fans projected onto whatever you stand on, drawn over everything in the mark material; a fight's own signs (stampede lane, charge-stop ring, a cow's rear wedge) from `World::signs`; the first hunt's charge lane (`stone::charge_cue`) is one of them
- aka: telegraphs, floor markers, floor marks, lane, disc, fan, MarkMaterial, charge lane, charge_cue, sign.rs, signs.rs, the violet lane, warning marks
- kind: look
- state: BUILT (last changed 2026-12-31); the first hunt's marks (Stomp disc, Charge lane, Rear slam) were checked head-on 2027-01-02 (first-hunt-tuning-2.md) with the rear slam only partly readable
- lives: `crates/sim/src/sign.rs`; `crates/game/src/signs.rs`; `crates/game/src/beast.rs`; `crates/sim/src/breed/stone.rs`; `crates/sim/tests/charge_lane.rs`; [first-hunt tuning 2](../creatures/first-hunt-tuning-2.md)
- needs: first-hunt-rules (for the charge lane), hand-built-monsters
- used by: first-hunt-rules, hand-built-monsters
- try: `./scripts/test-all.py -p sim --only charge_lane`; `./scripts/cargo.sh run --release -p game -- --harrowgate --p1 reaver`

### health-bars
- is: every creature's health bar: which creatures have one, where it hangs, how much is left, the pale slice a hit just took, and a mend (a slow rise in small steps is drawn from where the mend began, with a pulse); one bar over the middle of a swarm; hidden by a wall or hill; painted in screen space with egui
- aka: bars, creature bars, vitals, the mend, a left animal's mending, view::bars, game::bars, health bar, creature health bars
- kind: look
- state: BUILT (both last changed 2027-01-02); the mend is drawn in the game only as the bar (2027-01-02, the coordinator's (b) in first-hunt-tuning-2.md)
- lives: `crates/view/src/bars.rs`; `crates/game/src/bars.rs`; `crates/game/src/vitals.rs`; [first-hunt tuning 2](../creatures/first-hunt-tuning-2.md); [bars README](../../world/bars/README.md); [offer 09](../../world/systems/offer-09.md)
- needs: bred-creatures, first-hunt-rules, hand-built-monsters
- used by: none
- try: `./scripts/cargo.sh test -p view --test bars`

### first-hunt-pose
- is: how the first hunt's animal reads in motion: the low hold and the lowered head and frill when it is spent (`spent_cue`, `view::wild::slackness`), and the body rock (14 frames, about 5 to 16 degrees by the blow's weight) when a blow lands in the opening (`view::hits::opening_rock`); view only
- aka: spent, the frill drops, slump, opening rock, Stricken::bred, hit recoil, recovering (open), the drawn slump
- kind: look
- state: BUILT (rock added 2027-01-02, view only); follow up in motion from sword reach: whether a fresh player starts reserving a swing for the drop is an open review item
- lives: `crates/view/src/hits.rs`; `crates/view/src/wild.rs`; `crates/game/src/hitfx.rs`; `crates/game/src/flash.rs`; `crates/view/tests/rock.rs`; `crates/view/tests/first_hunt_spent.rs`; [first hunt page](../creatures/first-hunt.md)
- needs: first-hunt-rules, first-hunt-animal, hit-body-fx
- used by: none
- try: `./scripts/test-all.py -p view --only rock,first_hunt_spent`

### hit-body-fx
- is: a blow that lands shown by the body it lands on (`--hits body`, on trial): the struck body goes pale and rocks away, for every blow that takes health off a creature or a fighter
- aka: hitfx, hits body, stricken, impact look, hit flash, recoil, damage numbers, the "!" number, special hits
- kind: look
- state: PARTLY (on trial per the header, 2026-12-24 owner: "I can feel the impact of that image without motion"); whether it is now the default: state not verified
- lives: `crates/game/src/hitfx.rs`; `crates/game/src/hits.rs`; `crates/view/src/hits.rs`; `crates/game/src/impact.rs`; [juice, failure and calibration research](../../design/juice-failure-calibration.md); [hits README](../../world/hits/README.md); [hit films](../../world/hits/films.md); ["!" numbers](../../world/numbers/special-hits.md); [offer 14](../../world/systems/offer-14.md)
- needs: hit-resolution
- used by: first-hunt-pose
- try: `--hits body`

### cart-drawn
- is: the war sledge drawn from the film's shapes: meshes built once at startup and posed each frame from the cart record (where it stands, how it lies, how open, who hauls a line, who is lashed); outriggers and flukes drawn but not solid; the crew's stroke at the mast
- aka: game::cart, cart crew, crew.rs, the sledge drawn, drawn cart, the cart's lines drawn
- kind: look
- state: BUILT (last changed 2026-12-31)
- lives: `crates/game/src/cart.rs`; `crates/game/src/cart/crew.rs`; [cart brief](../../world/intro/briefs/cart.md)
- needs: harpoon-cart, harpoon-irons
- used by: intro-cutscene (conceptual: the film stages its own version, it does not read this)
- try: `--cart` in the game (`--scene` for the whole)

### sky-and-fog
- is: a sky on the screen: the dome (a sphere turned inside out, per-vertex colour, unlit, riding the camera) and the haze on the camera that fades distant geometry to the dome's horizon colour; what a sky is comes from `look::sky` and `look::skies`, which need no engine
- aka: sky, dome, skies, fog, haze, horizon, look::sky, skies sheet
- kind: look
- state: BUILT (sky.rs present; the look crate is the art direction, CLAUDE.md "The art direction is a crate with no engine"); last changed not checked
- lives: `crates/game/src/sky.rs`; `crates/look/src/sky.rs`; `crates/look/src/skies.rs`; `crates/look/src/palette.rs`
- needs: (nothing here)
- used by: 
- try: `cargo run -p look --example skies`

### bowl-ground-colour
- is: the bowl's land coloured by what it is at each point (meadow, trodden trail, river gravel and banks, ledged rock where steep, scree at its foot), a pure function from a few numbers the land and the bowl's tables have
- aka: look::bowl, bowl_ground, the bowl's colours, meadow palette, the normal ground material
- kind: look
- state: BUILT (last changed 2026-12-31); the opening's ground must use "the surrounding meadow's palette and the normal ground material right up to rupture" (ground-break.md)
- lives: `crates/look/src/bowl.rs`; `crates/game/src/bowl_ground.rs`; `crates/look/src/palette.rs`
- needs: atlas-plan
- used by: drawn-soil-mesh, intro-cutscene, heave-plates-drawn (colours shared / inferred)
- try: `cargo run -p look --example skies` (bowl sky); the bowl in `--ambush`

### advancement-flash
- is: the one effect for a class taken: an open column of light, rays, a burst at the peak and lingering motes round the body of the seat that is becoming it, in the class's colour and a warm white; used for nothing else.
- aka: the ascend flash, class advancement flash, the level-up flash, "a flash thing a bit like MS level up" (owner), becoming flash
- kind: look
- state: BUILT (last touched 2027-01-02); the owner asked for it on 2027-01-02; state of the look not verified in a picture by this catalogue.
- lives: `crates/game/src/ascend.rs`
- needs: class-advance-table, sound-cues (conceptual: the flash pairs with the Ascend cue - it calls no sound), look-class-colours (ascend.rs uses look::class::colour)
- used by: class-advancement
- try: take the plate to a camp hunter in the game; `--sight screen` tells the tester the advancement in words, not the flash.

### lit-way-look
- is: the lit way to the first hunt drawn as world objects: hunters' stakes with amber lanterns along the road and a banner on the crest (and back to the camp's hunters with the plate held), or the lozenge look, or none (`--way none`); chosen by `WAY_LOOK` and `--way`.
- aka: the lit way, the way, lit stakes, stakes and banner, lozenges, way-back marks, the markers, "the way to the hunt"
- kind: look
- state: BUILT (last touched 2027-01-02); `WayLook` has three looks (Stakes, the default; Lozenges; None), the way back with the plate ends at the camp's five hunters; the owner is choosing between them ("If blind playtesters find the hunt without them, then no markers").
- lives: `crates/game/src/camp/guidance.rs`; `crates/sim/src/harrow/way.rs`; `crates/eye/src/marks.rs`
- needs: harrowgate-camp
- used by: lit-way-decision, first-hunt
- try: `cargo run -p game -- --way stakes|lozenges|none`; the tester's picture draws the stakes (`eye::marks::lit_way`), none with `play --way none`.
