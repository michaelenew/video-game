# System components: the rules and machinery of the simulation (slice 1, half A)

One entry per piece, each with its own state. Format and rules: [README](README.md). Written 2027-01-02 from the code's `//!` headers, the code map ([code/](../code/README.md)) and the context pages; dates are `git log -1` dates of the main file, which mark the last change, not the first build.

### heave-plates
- is: ground that breaks into plates along a path as a burrower passes: plates lift, tilt and settle; what stands on a plate rides it, a braking plate throws a fighter, a plate's edge is a ledge; only `Heave` (which line, how far the head has come, when it passed the last sixteen 6 m steps) is in the snapshot
- aka: sim::heave, ground that breaks, broken ground, plates of broken earth, plates of shattered earth, shattered earth, the plates, the heave, Heave, `--heave`, `?heave`, earth that breaks, the breaking ground, the ground break (NOT a smooth swell or wave: that is `land-mound`)
- kind: system
- state: BUILT (main file last changed 2026-12-31; 0046 steps 1 to 4 built). Its own state, not the intro's: the intro scene that first used it is paused, the plates are not. Used live by the bowl's roof failure and by the `--ambush` and `--heave` trial lines; the owner's ask (2027-01-02) that the pass breaker's ground use it is OWED (ground-break.md says it was not yet used by the pass breaker in the Underfall)
- lives: `crates/sim/src/heave.rs`; `crates/sim/src/heave/pit.rs`; `crates/sim/tests/heave.rs`; `crates/sim/tests/heave_carry.rs`; `crates/sim/tests/heave_tail.rs`; [design 0046](../../design/exploration/0046_ground_that_breaks.md); [ground-break page](../first-hour/ground-break.md)
- needs: terrain-queries, world-snapshot, oven-baked-tuning
- used by: pass-breaker-monster, heave-scenery, heave-bowl-failure, heave-plates-drawn, heave-dust-drawn, intro-crew-script, intro-cutscene (conceptual: the recorded fight it replays breaks the ground), drawn-soil-mesh, pass-breaker-ground (OWED), pass-breaker-gameplay (OWED), underfall-threat (OWED)
- try: `./scripts/cargo.sh run --release -p game -- --heave` (`?heave` in the browser); `./scripts/test-all.py -p sim --only heave,heave_carry,heave_tail`

### heave-scenery
- is: thrown clods and felled trees that go with the plates: where a clod flies, lies, and when a tree goes over are functions of the line, the knobs and a hash of the place (nothing in the snapshot)
- aka: heave::scenery, clods, thrown earth, thrown clods, felled trees, trees that go over, COPSE, debris of the ground break
- kind: system
- state: BUILT (last changed 2027-01-02); 0046 step 3 built and drawn. Heights are over the still ground; the falling debris is scenery and restores no platform
- lives: `crates/sim/src/heave/scenery.rs`; `crates/sim/tests/heave_clods.rs`; `crates/sim/tests/heave_trees.rs`; [design 0046](../../design/exploration/0046_ground_that_breaks.md)
- needs: heave-plates
- used by: heave-bowl-failure (the bowl's `COPSE` of 21 trees), drawn-soil-mesh, intro-crew-script, pass-breaker-ground (OWED)
- try: `./scripts/test-all.py -p sim --only heave_clods,heave_trees`; `--heave` in the game

### heave-bowl-failure
- is: the live roof of the upper bowl: where and when the ground over the Underfall's pit fails, read from the heave record (`failure_delay`, lead, fault half-width, shelf and scarp delays)
- aka: the live roof, bowl failure, the plug rows, the roof failing, BOWL_LINE, the bowl collapse, the opening (ground)
- kind: system
- state: BUILT (last changed 2026-12-31); its knobs are Oven entries (`HeaveBowlLead`, `HeaveFaultHalf`, `HeaveShelfDelay`, `HeaveScarpDelay`, `CartTowTransfer` for the cable). Held by `bowl_intro`; the drawn side is `drawn-soil-mesh`
- lives: `crates/sim/src/underfall/bowl/failure.rs`; `crates/sim/src/underfall/bowl.rs`; `crates/sim/tests/bowl_intro.rs`; [ground-break page](../first-hour/ground-break.md)
- needs: heave-plates, heave-scenery, pass-breaker-monster, oven-baked-tuning
- used by: intro-cutscene, drawn-soil-mesh, harpoon-irons
- try: `cargo test --release -p sim --test bowl_intro` (via `./scripts/cargo.sh`)

### burrow-surfacing
- is: the one small rule for when a burrower's body ball has come up through the surface, so that hidden pieces do not meet a fighter's attack
- aka: burrow, emerged, hidden pieces, surfacing phase, when the body meets the surface
- kind: system
- state: BUILT (last changed 2026-12-31); held by `tests/burrow.rs` and `quarry_burrow.rs`
- lives: `crates/sim/src/burrow.rs`; `crates/sim/tests/burrow.rs`; `crates/sim/tests/quarry_burrow.rs`
- needs: none
- used by: pass-breaker-monster
- try: `./scripts/test-all.py -p sim --only burrow,quarry_burrow`

### bred-creatures
- is: bred creatures in the world as eight `Live` records in the snapshot (a bit per kind that has died, their wounds, two carcasses) with the derived body and brain kept outside it as scratch rebuilt from the record; the eight awake are the eight nearest a fighter; a swarm is one record drawn as many
- aka: World::bred, Pool, Live, the pool, the eight awake, LIVE, the 1 KiB ceiling, bred world, Pool::tend, Pool::shift, the records
- kind: system
- state: BUILT (last changed 2027-01-02). About 1,008 B of its 1 KiB ceiling used; every new field in a `Live` costs bytes and a new position goes into `Pool::shift`. Trap: the header of `breed/quarry.rs` still says "one of the pool's four records" (stale, it is eight)
- lives: `crates/sim/src/breed/world.rs`; `crates/sim/src/breed/world/`; `crates/sim/src/state/bred.rs`; `crates/sim/tests/bred_world.rs`; [generator page, in the world](../creatures/generator.md); [into the world](../../world/creatures/generator/into-the-world.md)
- needs: creature-generator, bred-homes-ecology, world-snapshot
- used by: pass-breaker-monster, first-hunt-animal, first-hunt-rules, creature-skins, creature-boxes-drawn, health-bars, underfall
- try: `./scripts/test-all.py -p sim --only bred_world`; net `ggrs_synctest`

### creature-generator
- is: genome in, body, gaits, moves, brain and hit boxes out: a genome's bones and part boxes (`build`), posture, flesh, girth, locomotion, and a search that breeds the best of each kind for a place
- aka: breed, breeding, genome, Genome, the builder, bred creatures, generated creatures, procedural creatures, "build the thing that builds the thing", Oven of bodies (no), sim::breed, crossbreeding, breeder
- kind: system
- state: BUILT (last changed 2026-12-31); committed table out of date with the search, see `bred-table` (the owner's call to re-bake). Unmerged extras (menace genes, stand tool, surface table) are ON BRANCH `claude/world-first-hunt` per creatures.md, state not verified here
- lives: `crates/sim/src/breed/mod.rs`; `crates/sim/src/breed/build.rs`; `crates/sim/src/breed/posture.rs`; `crates/sim/src/breed/plan.rs`; `crates/sim/src/breed/cross.rs`; `crates/sim/src/breed/organ.rs`; [generator page](../creatures/generator.md); [code map: breed](../code/sim-world/breed.md); [0022 crossbreeding](../../design/exploration/0022_crossbreeding.md); [0034 bodies that can move](../../design/exploration/0034_bodies_that_can_move.md); [0035 bred as the game breeds](../../design/exploration/0035_bred_as_the_game_breeds.md)
- needs: oven-baked-tuning, ray-math (inferred)
- used by: bred-creatures, bred-table, bred-moves-and-brain, first-hunt-animal, pass-breaker-monster, creature-skins, morph-creature
- try: `cargo run -p sim --bin breedcheck`; `cargo run -p sim --bin surface` (branch)

### bred-table
- is: the committed result of the search: 66 baked rows (33 Underfall kinds, 31 Great Wood, 2 stand-ins) plus the ecology's placed dens
- aka: bred::TABLE, TABLE, bred.rs, the baked table, ecology_baked, PLACED, the 66 rows, generate
- kind: system
- state: PARTLY: the file is GENERATED and out of date with `search.rs` (creatures.md "Known faults"); the test `the_committed_table_is_what_the_search_writes` is `#[ignore]`d. Re-baking is the owner's call; do not run `generate` or `bake-bred.sh` in passing
- lives: `crates/sim/src/breed/bred.rs`; `crates/sim/src/breed/search.rs`; `crates/sim/src/breed/ecology_baked.rs`; `crates/sim/tests/generate.rs`; [creatures page](../creatures.md)
- needs: creature-generator
- used by: bred-creatures, bred-homes-ecology, first-hunt-animal (kind 65 sits after the table's rows)
- try: `cargo run --release -p sim --bin generate` (do not run casually)

### bred-homes-ecology
- is: where each bred kind sleeps, wakes and is led back to (home point and leash), plus who eats whom, head counts and die-offs; dens as marks
- aka: homes, breed::homes, Haunt, den, dens, knots, KNOTS, ecology, food web, SETTLED, FORD_GUARD, marks, den marks, den rule, animals leave marks
- kind: system
- state: BUILT (homes last changed 2026-12-31). The "knots" (6 knots of one role in the Underfall) are ON BRANCH `wt/clusters` 2026-12-28 per creatures.md; re-choosing members by body plan is OWED
- lives: `crates/sim/src/breed/homes.rs`; `crates/sim/src/breed/ecology.rs`; `crates/sim/src/breed/ecology_place.rs`; `crates/sim/src/breed/marks.rs`; [ecology](../../world/creatures/generator/ecology.md); `crates/sim/tests/ecology.rs`; `crates/sim/tests/marks.rs`; [den rule](../../world/creatures/den-rule.md); [marks](../../world/creatures/marks.md); [web of the Underfall (superseded)](../../world/creatures/web-underfall.md)
- needs: bred-table, terrain-queries
- used by: bred-creatures, first-hunt-animal, first-hunt-rules, underfall
- try: `cargo run -p sim --bin ecology` (re-bakes: do not run casually); `./scripts/test-all.py -p sim --only ecology,marks`

### bred-moves-and-brain
- is: every creature move as windup, strike and recovery with its hit read off the swinging parts, the brain that picks which move when (glances a reaction late, kept small as `Lean`), senses, and the verdict on whether a move can be read and answered
- aka: strike.rs, Actor, Brain, MoveSpec, verdict, bestiary contract, attack lanes, creature AI (bred), brain.rs
- kind: system
- state: BUILT (strike last changed 2026-12-31)
- lives: `crates/sim/src/breed/strike.rs`; `crates/sim/src/breed/brain.rs`; `crates/sim/src/breed/actor.rs`; `crates/sim/src/breed/verdict.rs`; `crates/sim/src/breed/senses.rs`; `crates/sim/src/breed/mind.rs`; [design: bestiary](../../design/bestiary.md)
- needs: creature-generator, ray-math
- used by: pass-breaker-monster (its own moves / inferred), first-hunt-animal, bred-creatures
- try: `cargo run -p sim --bin breedcheck` (move sheets); `crates/sim/tests/bred_contact.rs`

### first-hunt-rules
- is: the first hunt as a piece of simulation: `World::begin_harrow_hunt` lays the quarry and its three young in the pasture beyond the camp; the herd wakes within 84 m and sleeps beyond 104 m; the animal's committed charge (warning, lane, leash, rouse), its frill-down recovery (`spent_cue`, guard and brace shares), its not-healed-while-a-fighter-is-near rule and the camp fire's full reset; `FirstHunt` keeps the stage
- aka: first hunt, harrow hunt, begin_harrow_hunt, FirstHunt, HarrowLaid, HarrowWon, the small hunt, the first quarry's rules, the charge, the spent cue, the frill drops, first-job hunt, the hunt at the saddle
- kind: system
- state: BUILT (state/bred.rs and world.rs last changed 2027-01-02). Tuned to the first-job damage targets; every number an Oven knob (`FirstCharge*`, `FirstHuntLeash`, `FirstRouseShare`, `FirstGuardShare` 55 percent, `FirstBraceShare` 30 percent, `FirstRecoveryScale`). Knockdown's effect on it is measured in first-hunt-knockdown.md; campaign return encounter and what the owner thinks of it: state not verified
- lives: `crates/sim/src/state/bred.rs`; `crates/sim/src/breed/world.rs`; `crates/sim/src/breed/world/contact.rs`; `crates/sim/src/breed/homes.rs`; `crates/sim/tests/first_hunt.rs`; `crates/hunt/tests/first_hunt_caster.rs`; [first hunt page](../creatures/first-hunt.md); [tuning](../creatures/first-hunt-tuning.md); [fight sheet](../creatures/fight-sheet.md)
- needs: bred-creatures, first-hunt-animal, first-hunt-young, bred-homes-ecology, knockdown-fall, oven-baked-tuning
- used by: first-hunt, class-advancement, harrowgate-west-road, fight-sheet, first-hunt-pose, floor-signs-telegraphs, health-bars
- try: `./scripts/cargo.sh run --release -p game -- --harrowgate --p1 reaver`; `./scripts/test-all.py -p sim --only first_hunt`; the older `--first-hunt` opens the valley encounter

### fight-sheet
- is: the one row per fight that quantifies it: dodges needed, dodge windows (warning after a 15-frame reaction; invulnerable-frame window), hits needed, safe hit windows, hits you can take, length; copy its definition for another fight
- aka: the sheet, fight sheet, Dark Souls numbers, dodge windows, safe hit window, `sheet` example, bredfight --novice
- kind: system
- state: BUILT for one fight (the first hunt's animal against the armed Recruit, 2027-01-02 values); other fights have no row (OWED)
- lives: `crates/hunt/examples/sheet.rs`; [fight sheet](../creatures/fight-sheet.md); [first-hunt tuning](../creatures/first-hunt-tuning.md)
- needs: first-hunt-rules, move-tables
- used by: first-hunt-rules, pass-breaker-gameplay (OWED: the pass breaker has no row)
- try: `target/release/examples/sheet` after building `-p hunt --example sheet`

### harpoon-cart
- is: the hunters' war sledge on two skids: what is kept (`Cart`: where, heading, speed, openness, who hauls and who is lashed) in the snapshot, the deck as a height (not boxes), the mast, engines and drums as small boxes, and a line's pull with a sledge's response
- aka: the cart, cart.rs, war sledge, sledge, Cart, cart_shape, the deck, the convoy, the hauled cart, World::cart
- kind: system
- state: BUILT (cart last changed 2026-12-31; irons 2027-01-02). Used by the recorded intro; the live `--ambush` hunt seats no cart; the opening's film is PAUSED per places.md (2026-12-26)
- lives: `crates/sim/src/cart.rs`; `crates/sim/src/cart_shape.rs`; `crates/sim/tests/cart.rs`; [cart brief](../../world/intro/briefs/cart.md); [trail7 round](../../world/trail7/README.md)
- needs: terrain-queries, world-snapshot, harpoon-irons
- used by: intro-crew-script, intro-cutscene (conceptual: the recorded fight it replays uses the cart), cart-drawn, heave-bowl-failure (the cable falls over the lip)
- try: `cargo test --release -p sim --test cart` (via `./scripts/cargo.sh`)

### harpoon-irons
- is: the cart's two harpoons: fired from an engine along the aimer's crosshair, they hold in a socket of the quarry, ground, wall or a creature big enough to pull; lines, payout, the pull, the bend over the last supported edge, cutting when fast or taut; all of it in the iron's record so a rollback agrees
- aka: irons, irons.rs, Iron, harpoons, the lines, the cable, the surviving cable, the drum, the last attempt, aim::iron_path
- kind: system
- state: BUILT (last changed 2027-01-02); held by `irons.rs` and `bowl_intro.rs`
- lives: `crates/sim/src/irons.rs`; `crates/sim/tests/irons.rs`; `crates/sim/tests/bowl_intro.rs`; [cart brief](../../world/intro/briefs/cart.md); [ground-break page, surviving cable](../first-hour/ground-break.md)
- needs: harpoon-cart, aiming, pass-breaker-monster
- used by: intro-crew-script, intro-cutscene (conceptual: the recorded fight it replays uses the irons), cart-drawn, heave-bowl-failure
- try: `./scripts/test-all.py -p sim --only irons,bowl_intro`

### aiming
- is: the one place that decides where an ability goes: a raycast from the camera through the crosshair that ignores bodies, six kinds of line of effect (Grounded, Skillshot, Swing, Behind, At the mechanic, Racing), each a function in `aim.rs`
- aka: aim.rs, aiming, crosshair ray, the six kinds, Move::aim, skillshot path, grounded_path, swing_path, line of effect, look_onto, one_aim
- kind: system
- state: BUILT (last changed 2026-12-31), enforced by `tests/one_aim.rs`; new abilities change `aim.rs` rather than work around it. The Bulwark is not a mover (irrelevant here)
- lives: `crates/sim/src/aim.rs`; `crates/sim/tests/one_aim.rs`; `crates/sim/tests/aiming.rs`; [aiming design](../../design/aiming.md); [classes and aim code map](../code/sim-combat/classes-and-aim.md)
- needs: ray-math, terrain-queries, move-tables
- used by: kit-champion, kit-reaver, kit-elementalist, kit-blood-mage, kit-dual-mage, kit-recruit, harpoon-irons, bred-moves-and-brain (inferred)
- try: `cargo run -p sim --bin frametable` (the `aimed` column); `./scripts/test-all.py -p sim --only one_aim,aiming`

### ray-math
- is: the fixed-point vector type and every ray-against-shape function (`ray_hits_solid`, `segment_box`, `atan2_turns`); nothing else in the simulation may intersect a ray with a shape
- aka: math.rs, V3, vector math, ray_hits_solid, segment_box, intersection, fixed.rs Fx (16.16 fixed point, the sibling file)
- kind: system
- state: BUILT (math last changed 2026-12-31); floats are banned in `crates/sim` by `tests/no_floats.rs`
- lives: `crates/sim/src/math.rs`; `crates/sim/src/fixed.rs`; `crates/sim/tests/no_floats.rs`; [architecture](../../design/architecture.md)
- needs: (nothing: the base)
- used by: aiming, terrain-queries, bred-moves-and-brain, hit-resolution
- try: `./scripts/test-all.py -p sim --only no_floats,sqrt`

### world-snapshot
- is: the `World` state and its tick (`advance`), with the rollback contract: no floats, no allocation, every saved field listed, a position goes into `World::shift`, anything that affects gameplay (animation clocks too) is in the snapshot, the Oven's hash is in the checksum
- aka: World, World::advance, snapshot, rollback, shift, World::shift, state.rs, fields.rs, determinism, checksum, the 26 KiB cap (now 27 KiB, SNAPSHOT_CAP), savestate
- kind: system
- state: BUILT (state.rs last changed 2027-01-02). Trap: CLAUDE.md still says a 26 KiB cap; engine.md says it moved to 27 KiB on 2026-12-28 (`SNAPSHOT_CAP` in `tests/budget.rs`)
- lives: `crates/sim/src/state.rs`; `crates/sim/src/state/fields.rs`; `crates/sim/tests/determinism.rs`; `crates/sim/tests/snapshot_fields.rs`; `crates/sim/tests/budget.rs`; [code map: state](../code/sim-combat/state.md); [architecture](../../design/architecture.md); [engine page](../engine.md)
- needs: ray-math, oven-baked-tuning
- used by: heave-plates, bred-creatures, harpoon-cart, replay-tape, terrain-queries
- try: `./scripts/test-all.py -p sim --only determinism,snapshot_fields,budget`

### replay-tape
- is: a fight as a start plus every frame's inputs, so it can be played again bit for bit (the version is 4); the intro's recordings and the `--ambush` start are stored as replays
- aka: replay.rs, Tape, Scene (in replay.rs; NOT sim::scene), Start, recordings, bowl.replay, column.replay, `scene=ambush-...`
- kind: system
- state: BUILT (last changed 2026-12-31); [replays design](../../design/replays.md)
- lives: `crates/sim/src/replay.rs`; `crates/sim/tests/replay_dev.rs`; [replays design](../../design/replays.md)
- needs: world-snapshot
- used by: opening-tapes, intro-cutscene (conceptual: the film plays the recorded fight through opening-tapes, its own files do not name the tape), pass-breaker-monster (ambush distance is stored in the start)
- try: `cargo run --release -p sim --example bowl_film -- docs/world/intro/scene/bowl.replay /tmp/bowl`

### oven-baked-tuning
- is: the Oven: every tuned feel number as a live knob (F7 in game), baked to `tuned.rs`; the named, documented reading of each is `tuning.rs`; `knobs.rs` refuses a number written straight into code
- aka: Oven, oven.rs, knobs, F7, tuned.rs, tuning.rs, bake_tuning, Scalar, MoveField, Edits, feel numbers
- kind: system
- state: BUILT (oven last changed 2027-01-02). After changing the Oven's shape run `cargo run -p sim --bin bake_tuning` (`tests/oven.rs` fails otherwise); after a merge conflict in `tuned.rs` keep both sides and bake
- lives: `crates/sim/src/oven.rs`; `crates/sim/src/tuned.rs`; `crates/sim/src/tuning.rs`; `crates/sim/tests/oven.rs`; `crates/sim/tests/knobs.rs`; [feel log](../../design/feel-log.md)
- needs: (nothing: base)
- used by: heave-plates, first-hunt-rules, move-tables, world-snapshot (the hash)
- try: `cargo run -p sim --bin bake_tuning`; `./scripts/test-all.py -p sim --only oven,knobs`

### move-tables
- is: the move tables (`Move`, `Shape`, one module per class: frames, damage, hitstun, which button is which), classes and their mechanics (`Class`, `MOVERS`, `ROTATION`), and the frame table printout
- aka: moves.rs, class.rs, Move, MOVERS, ALL_CLASSES, ROTATION, frametable, ability-spec, click, ability, kit table
- kind: system
- state: BUILT (last changed 2026-12-31). `MOVERS` is the five mobility classes (never the Bulwark); `ROTATION` has five, `ALL_CLASSES` six. Which abilities a first-hour player has is the first-job list, which withholds key abilities
- lives: `crates/sim/src/moves.rs`; `crates/sim/src/class.rs`; `crates/sim/src/advance.rs`; [ability-spec](../../design/ability-spec.md); [classes page](../classes.md); [kits page](../classes/kits.md)
- needs: oven-baked-tuning, aiming
- used by: kit-champion, kit-reaver, kit-elementalist, kit-blood-mage, kit-dual-mage, kit-bulwark, kit-recruit, fight-sheet
- try: `cargo run -p sim --bin frametable`
