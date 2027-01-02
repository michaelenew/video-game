# System components: the rules and machinery of the simulation (slice 1, half A)

One entry per piece, each with its own state. Format and rules: [README](README.md). Written 2027-01-02 from the code's `//!` headers, the code map ([code/](../code/README.md)) and the context pages; dates are `git log -1` dates of the main file, which mark the last change, not the first build.

### heave-plates
- is: The ground breaks into plates along a path as a big burrower passes under it; plates lift, tilt and settle, whatever stands on one rides it, and a fighter can be thrown or find a plate's edge turned into a ledge. Could drive any moment where the land itself fights back.
- aka: sim::heave, ground that breaks, broken ground, plates of broken earth, plates of shattered earth, shattered earth, the plates, the heave, Heave, `--heave`, `?heave`, earth that breaks, the breaking ground, the ground break (NOT a smooth swell or wave: that is `land-mound`)
- kind: system
- state: BUILT; making the pass breaker's ground use it is OWED, it does not yet
- lives: `crates/sim/src/heave.rs`; `crates/sim/src/heave/pit.rs`; `crates/sim/tests/heave.rs`; `crates/sim/tests/heave_carry.rs`; `crates/sim/tests/heave_tail.rs`; [design 0046](../../design/exploration/0046_ground_that_breaks.md); [ground-break page](../first-hour/ground-break.md)
- needs: terrain-queries, world-snapshot, oven-baked-tuning, world-shift-rule (design: a field that holds a position goes into World::shift; CLAUDE.md), float-free-deterministic-rule, frame-budget-rule, atlas-plan
- try: `./scripts/cargo.sh run --release -p game -- --heave` (`?heave` in the browser); `./scripts/test-all.py -p sim --only heave,heave_carry,heave_tail`

### heave-scenery
- is: The clods of earth thrown up and the trees that topple when the ground breaks, placed the same way every time from the path and the place. Worth a look for any scene where the land erupts and needs debris to sell it.
- aka: heave::scenery, clods, thrown earth, thrown clods, felled trees, trees that go over, COPSE, debris of the ground break
- kind: system
- state: BUILT; debris is scenery only and holds nothing up
- lives: `crates/sim/src/heave/scenery.rs`; `crates/sim/tests/heave_clods.rs`; `crates/sim/tests/heave_trees.rs`; [design 0046](../../design/exploration/0046_ground_that_breaks.md)
- via: heave
- needs: heave-plates
- try: `./scripts/test-all.py -p sim --only heave_clods,heave_trees`; `--heave` in the game

### heave-bowl-failure
- is: When and where the ground over the Underfall's pit gives way under the opening fight, so the roof fails in a set order. Worth a look as a worked example of scripting a collapse from the ground-break system.
- aka: the live roof, bowl failure, the plug rows, the roof failing, BOWL_LINE, the bowl collapse, the opening (ground)
- kind: system
- state: BUILT; the drawn side is a separate entry
- lives: `crates/sim/src/underfall/bowl/failure.rs`; `crates/sim/src/underfall/bowl.rs`; `crates/sim/tests/bowl_intro.rs`; [ground-break page](../first-hour/ground-break.md)
- needs: heave-plates, heave-scenery, pass-breaker-monster, oven-baked-tuning, harpoon-cart, harpoon-irons
- try: `cargo test --release -p sim --test bowl_intro` (via `./scripts/cargo.sh`)

### burrow-surfacing
- is: A simple rule for when a burrowing creature's body has come up through the ground, so its buried parts cannot be hit while it is still underground. Could serve any creature that dives and resurfaces.
- aka: burrow, emerged, hidden pieces, surfacing phase, when the body meets the surface
- kind: system
- state: BUILT
- lives: `crates/sim/src/burrow.rs`; `crates/sim/tests/burrow.rs`; `crates/sim/tests/quarry_burrow.rs`
- needs: none
- try: `./scripts/test-all.py -p sim --only burrow,quarry_burrow`

### bred-creatures
- is: How the game keeps generated creatures alive in a fight: the eight nearest a fighter are awake, everything else is a tiny record, and swarms are one record drawn many times. Worth a look before adding any creature, since the record is almost out of room.
- aka: World::bred, Pool, Live, the pool, the eight awake, LIVE, the 1 KiB ceiling, bred world, Pool::tend, Pool::shift, the records
- kind: system
- state: BUILT; nearly at its size ceiling, every new field costs bytes
- lives: `crates/sim/src/breed/world.rs`; `crates/sim/src/breed/world/`; `crates/sim/src/state/bred.rs`; `crates/sim/tests/bred_world.rs`; [generator page, in the world](../creatures/generator.md); [into the world](../../world/creatures/generator/into-the-world.md)
- needs: creature-generator, bred-homes-ecology, world-snapshot, world-shift-rule (design: a field that holds a position goes into World::shift; CLAUDE.md), float-free-deterministic-rule, frame-budget-rule, bred-record-and-body-rule, bred-table, bred-moves-and-brain, oven-baked-tuning
- try: `./scripts/test-all.py -p sim --only bred_world`; net `ggrs_synctest`

### creature-generator
- is: Turns a genome into a whole creature: body, gait, moves, brain and hit boxes, and can search for the best creature of each kind for a place. Could populate new places with believable animals without hand-building each one.
- aka: breed, breeding, genome, Genome, the builder, bred creatures, generated creatures, procedural creatures, "build the thing that builds the thing", Oven of bodies (no), sim::breed, crossbreeding, breeder
- kind: system
- state: BUILT; the committed table lags the search; extra tools are ON BRANCH claude/world-first-hunt, unverified
- lives: `crates/sim/src/breed/mod.rs`; `crates/sim/src/breed/build.rs`; `crates/sim/src/breed/posture.rs`; `crates/sim/src/breed/plan.rs`; `crates/sim/src/breed/cross.rs`; `crates/sim/src/breed/organ.rs`; [generator page](../creatures/generator.md); [code map: breed](../code/sim-world/breed.md); [0022 crossbreeding](../../design/exploration/0022_crossbreeding.md); [0034 bodies that can move](../../design/exploration/0034_bodies_that_can_move.md); [0035 bred as the game breeds](../../design/exploration/0035_bred_as_the_game_breeds.md)
- needs: oven-baked-tuning, ray-math (inferred)
- try: `cargo run -p sim --bin breedcheck`; `cargo run -p sim --bin surface` (branch)

### bred-table
- is: The saved result of the creature search: the baked list of every bred kind in the Underfall and Great Wood plus where they are placed. Worth knowing because it is generated and drifted from the search.
- aka: bred::TABLE, TABLE, bred.rs, the baked table, ecology_baked, PLACED, the 66 rows, generate, baked creatures
- kind: system
- state: PARTLY; out of date with the search, and re-baking is the owner's call
- lives: `crates/sim/src/breed/bred.rs`; `crates/sim/src/breed/search.rs`; `crates/sim/src/breed/ecology_baked.rs`; `crates/sim/tests/generate.rs`; [creatures page](../creatures.md)
- via: bred, ecology_baked
- needs: creature-generator
- try: `cargo run --release -p sim --bin generate` (do not run casually)

### bred-homes-ecology
- is: Where each bred creature kind sleeps, wakes and is led back to, plus who eats whom, how many there are and how they die off. Could shape how alive a place feels without scripting each animal.
- aka: homes, breed::homes, Haunt, den, dens, knots, KNOTS, ecology, food web, SETTLED, FORD_GUARD, marks, den marks, den rule, animals leave marks
- kind: system
- state: BUILT; grouped den knots are ON BRANCH wt/clusters, re-choosing members by body plan OWED
- lives: `crates/sim/src/breed/homes.rs`; `crates/sim/src/breed/ecology.rs`; `crates/sim/src/breed/ecology_place.rs`; `crates/sim/src/breed/marks.rs`; [ecology](../../world/creatures/generator/ecology.md); `crates/sim/tests/ecology.rs`; `crates/sim/tests/marks.rs`; [den rule](../../world/creatures/den-rule.md); [marks](../../world/creatures/marks.md); [web of the Underfall (superseded)](../../world/creatures/web-underfall.md)
- needs: bred-table, terrain-queries
- try: `cargo run -p sim --bin ecology` (re-bakes: do not run casually); `./scripts/test-all.py -p sim --only ecology,marks`

### bred-moves-and-brain
- is: Every creature attack as windup, strike and recovery read off its swinging parts, with a small brain that picks what to do and reacts a beat late, and a check that a move can be read and answered. Worth a look for making fights fair by construction.
- aka: strike.rs, Actor, Brain, MoveSpec, verdict, bestiary contract, attack lanes, creature AI (bred), brain.rs
- kind: system
- state: BUILT
- lives: `crates/sim/src/breed/strike.rs`; `crates/sim/src/breed/brain.rs`; `crates/sim/src/breed/actor.rs`; `crates/sim/src/breed/verdict.rs`; `crates/sim/src/breed/senses.rs`; `crates/sim/src/breed/mind.rs`; [design: bestiary](../../design/bestiary.md)
- needs: creature-generator, ray-math, perception-filter, aiming
- try: `cargo run -p sim --bin breedcheck` (move sheets); `crates/sim/tests/bred_contact.rs`

### first-hunt-rules
- is: The rules of the first hunt: a quarry animal and its three young in the pasture, a herd that wakes and sleeps by distance, a committed charge with a warning, a recovery window, and a full reset at the camp fire. Could serve as the model for any other set-piece hunt.
- aka: first hunt, harrow hunt, begin_harrow_hunt, FirstHunt, HarrowLaid, HarrowWon, the small hunt, the first quarry's rules, the charge, the spent cue, the frill drops, first-job hunt, the hunt at the saddle
- kind: system
- state: BUILT; tuned to the first-job damage targets, campaign return unverified
- lives: `crates/sim/src/state/bred.rs`; `crates/sim/src/breed/world.rs`; `crates/sim/src/breed/world/contact.rs`; `crates/sim/src/breed/homes.rs`; `crates/sim/tests/first_hunt.rs`; `crates/hunt/tests/first_hunt_caster.rs`; [first hunt page](../creatures/first-hunt.md); [tuning](../creatures/first-hunt-tuning.md); [fight sheet](../creatures/fight-sheet.md)
- needs: bred-creatures, first-hunt-animal, first-hunt-young, bred-homes-ecology, knockdown-fall, oven-baked-tuning, critters-and-packs, floor-signs-telegraphs, hit-resolution, defence-guard-dodge, kit-recruit
- try: `./scripts/cargo.sh run --release -p game -- --harrowgate --p1 reaver`; `./scripts/test-all.py -p sim --only first_hunt`; the older `--first-hunt` opens the valley encounter

### fight-sheet
- is: A one-row summary that puts numbers on a fight: dodges and hits needed, safe windows, hits you can take and length. Worth copying for any new fight to check it is fair and learnable.
- aka: the sheet, fight sheet, Dark Souls numbers, dodge windows, safe hit window, `sheet` example, bredfight --novice
- kind: system
- state: BUILT for one fight; other fights have no row yet (OWED)
- lives: `crates/hunt/examples/sheet.rs`; [fight sheet](../creatures/fight-sheet.md); [first-hunt tuning](../creatures/first-hunt-tuning.md)
- needs: first-hunt-rules, move-tables, first-hunt-animal, defence-guard-dodge, kit-recruit
- try: `target/release/examples/sheet` after building `-p hunt --example sheet`

### harpoon-cart
- is: The hunters' war sledge: a hauled, lashed vehicle with a deck, mast and engines that responds to the pull of lines. Could carry a set-piece chase, or any scene built around a big machine the players ride or haul.
- aka: the cart, cart.rs, war sledge, sledge, Cart, cart_shape, the deck, the convoy, the hauled cart, World::cart
- kind: system
- state: BUILT; used by the recorded opening only, the live ambush seats no cart
- lives: `crates/sim/src/cart.rs`; `crates/sim/src/cart_shape.rs`; `crates/sim/tests/cart.rs`; [cart brief](../../world/intro/briefs/cart.md); [trail7 round](../../world/trail7/README.md)
- needs: terrain-queries, world-snapshot, harpoon-irons, drifts
- try: `cargo test --release -p sim --test cart` (via `./scripts/cargo.sh`)

### harpoon-irons
- is: The cart's two harpoons: fired along the crosshair, they hold in ground, walls or a creature big enough to pull, and the line pays out, bends and can be cut. Could support any grapple, tow or tether mechanic.
- aka: irons, irons.rs, Iron, harpoons, the lines, the cable, the surviving cable, the drum, the last attempt, aim::iron_path
- kind: system
- state: BUILT
- lives: `crates/sim/src/irons.rs`; `crates/sim/tests/irons.rs`; `crates/sim/tests/bowl_intro.rs`; [cart brief](../../world/intro/briefs/cart.md); [ground-break page, surviving cable](../first-hour/ground-break.md)
- needs: harpoon-cart, aiming, pass-breaker-monster, heave-bowl-failure
- try: `./scripts/test-all.py -p sim --only irons,bowl_intro`

### aiming
- is: The single place that decides where an ability goes: a ray from the camera through the crosshair picks the spot, and six kinds of line of effect turn that into a shot, swing or placement. Read it before writing any new ability.
- aka: aim.rs, aiming, crosshair ray, the six kinds, Move::aim, skillshot path, grounded_path, swing_path, line of effect, look_onto, one_aim
- kind: system
- state: BUILT; new abilities change it rather than work around it
- lives: `crates/sim/src/aim.rs`; `crates/sim/tests/one_aim.rs`; `crates/sim/tests/aiming.rs`; [aiming design](../../design/aiming.md); [classes and aim code map](../code/sim-combat/classes-and-aim.md)
- via: sim::aim
- needs: ray-math, terrain-queries, move-tables, one-aim-rule, float-free-deterministic-rule, camera-eye
- try: `cargo run -p sim --bin frametable` (the `aimed` column); `./scripts/test-all.py -p sim --only one_aim,aiming`

### ray-math
- is: The fixed-point vector type and every ray-against-shape test the simulation uses. Worth a look before writing any line-of-sight, hit or range check, since nothing else may do this.
- aka: math.rs, V3, vector math, ray_hits_solid, segment_box, intersection, fixed.rs Fx (16.16 fixed point, the sibling file)
- kind: system
- state: BUILT
- lives: `crates/sim/src/math.rs`; `crates/sim/src/fixed.rs`; `crates/sim/tests/no_floats.rs`; [architecture](../../design/architecture.md)
- needs: (nothing: the base)
- try: `./scripts/test-all.py -p sim --only no_floats,sqrt`

### world-snapshot
- is: The complete game state and its one-frame step, built so it can be saved, rolled back and replayed bit for bit. Worth reading first if you are adding anything that affects gameplay, since it must live here.
- aka: World, World::advance, snapshot, rollback, shift, World::shift, state.rs, fields.rs, determinism, checksum, the 26 KiB cap (now 27 KiB, SNAPSHOT_CAP), savestate
- kind: system
- state: BUILT; the size cap is 27 KiB though the top-level page still says 26
- lives: `crates/sim/src/state.rs`; `crates/sim/src/state/fields.rs`; `crates/sim/tests/determinism.rs`; `crates/sim/tests/snapshot_fields.rs`; `crates/sim/tests/budget.rs`; [code map: state](../code/sim-combat/state.md); [architecture](../../design/architecture.md); [engine page](../engine.md)
- needs: ray-math, oven-baked-tuning, bit-masks, input-controls
- try: `./scripts/test-all.py -p sim --only determinism,snapshot_fields,budget`

### replay-tape
- is: A fight recorded as a start plus every frame's inputs, so it plays again exactly. Could support replays, recorded cutscenes and scripted demos.
- aka: replay.rs, Tape, Scene (in replay.rs; NOT sim::scene), Start, recordings, bowl.replay, column.replay, `scene=ambush-...`
- kind: system
- state: BUILT
- lives: `crates/sim/src/replay.rs`; `crates/sim/tests/replay_dev.rs`; [replays design](../../design/replays.md)
- needs: world-snapshot, input-controls
- try: `cargo run --release -p sim --example bowl_film -- docs/world/intro/scene/bowl.replay /tmp/bowl`

### oven-baked-tuning
- is: Every feel number lives as a knob you can turn live in the running game, then bake into the code. Worth a look before adding any magnitude, since a number written directly cannot be tuned.
- aka: Oven, oven.rs, knobs, F7, tuned.rs, tuning.rs, bake_tuning, Scalar, MoveField, Edits, feel numbers, Oven, knobs, tuning
- kind: system
- state: BUILT; rebake after changing the knob list, keep both sides on a merge conflict
- lives: `crates/sim/src/oven.rs`; `crates/sim/src/tuned.rs`; `crates/sim/src/tuning.rs`; `crates/sim/tests/oven.rs`; `crates/sim/tests/knobs.rs`; [feel log](../../design/feel-log.md)
- needs: (nothing: base), keyed-bake
- try: `cargo run -p sim --bin bake_tuning`; `./scripts/test-all.py -p sim --only oven,knobs`

### move-tables
- is: The table of every class's moves: frame timings, damage, hitstun and which button does what, plus the list of classes and which of them count as movers. Could drive balance reviews and any feature that needs to know what a class can do.
- aka: moves.rs, class.rs, Move, MOVERS, ALL_CLASSES, ROTATION, frametable, ability-spec, click, ability, kit table
- kind: system
- state: BUILT; the mover list never includes the Bulwark
- lives: `crates/sim/src/moves.rs`; `crates/sim/src/class.rs`; `crates/sim/src/advance.rs`; [ability-spec](../../design/ability-spec.md); [classes page](../classes.md); [kits page](../classes/kits.md)
- needs: oven-baked-tuning, aiming
- try: `cargo run -p sim --bin frametable`
