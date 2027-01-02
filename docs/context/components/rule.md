# Components: standing rules with tests

Each rule is enforced by a test named in its `lives`. Source of all of them: the load-bearing sections of `CLAUDE.md`.

### one-aim-rule
- is: everything that decides where an ability goes lives in `sim/src/aim.rs`, and every ray-against-shape lives in `sim/src/math.rs`; nothing else in the simulation may do either.
- aka: one aim model, crosshair raycast, the six lines of effect, aim.rs, skillshot path, do not take a ray from the chest
- kind: rule
- state: BUILT (last touched 2026-12-31); enforced by `one_aim.rs`
- lives: `crates/sim/src/aim.rs`; `crates/sim/src/math.rs`; `crates/sim/tests/one_aim.rs`; [aiming design](../../design/aiming.md)
- needs: none, aiming
- used by: aiming, first-hunt
- try: `./scripts/test-all.py -p sim --only one_aim`; `cargo run -p sim --bin frametable`

### terrain-asks-rule
- is: any question about the ground goes through `arena::Terrain` (near, around, along, resolve, ground_under, relief_at); never walk `arena.solids`; a fight's edge is a rim of land, not a tall box.
- aka: the valley is one map, ask the terrain, Terrain, rims, `Arena::rim`, MAX_SOLIDS, on_land, hangs
- kind: rule
- state: BUILT (last touched 2026-12-31); enforced by `valley.rs`, `rim.rs`, `arena.rs`
- lives: `crates/sim/src/arena/mod.rs`; `crates/sim/src/arena/rim.rs`; `crates/sim/tests/valley.rs`; `crates/sim/tests/rim.rs`; `crates/sim/tests/arena.rs`; [atlas design](../../design/atlas.md); [arenas design](../../design/arenas.md)
- needs: atlas-plan, terrain-queries
- used by: underfall, harrowgate, valley, versus-stages, arenas-and-dev-rooms
- try: `./scripts/test-all.py -p sim --only valley,rim,arena`

### world-shift-rule
- is: the world runs in the coordinates of the place it is in and moves into the next place's when fighters cross; a new field that holds a position goes into `World::shift`.
- aka: frame change, shift, map origin, open, valley::open, CameraRig::shift
- kind: rule
- state: BUILT (last touched 2026-12-31); caught by test `a_change_of_frame_changes_nothing` in `valley.rs`
- lives: `crates/sim/src/valley/open.rs`; `crates/sim/tests/valley.rs`; [atlas design](../../design/atlas.md)
- needs: atlas-plan
- used by: heave-plates, bred-creatures
- try: `./scripts/test-all.py -p sim --only valley`

### drifts-rule
- is: a box that moves (lift, ferry, moving wall) is a drift: a function of the frame number only, never in the snapshot or in `shift`; carried riders via `World::carry_riders`.
- aka: drift, moving platform, lift, ferry, moving wall
- kind: rule
- state: BUILT 2026-10-22 (module doc); enforced by `drifts.rs`
- lives: `crates/sim/src/drift.rs`; `crates/sim/tests/drifts.rs`
- needs: terrain-asks-rule, drifts
- used by: versus-stages
- try: `./scripts/test-all.py -p sim --only drifts`

### float-free-deterministic-rule
- is: `crates/sim` has no floats, no dependencies, no I/O and no allocation in a frame; fixed point `Fx` 16.16; animation clocks are in the snapshot, so rollback agrees bit for bit.
- aka: no floats, determinism, fixed point, Fx, rollback, snapshot, GGRS synctest
- kind: rule
- state: BUILT (last touched 2026-12-31); enforced by `no_floats.rs` and `determinism.rs`
- lives: `crates/sim/src/fixed.rs`; `crates/sim/tests/no_floats.rs`; `crates/sim/tests/determinism.rs`; `crates/sim/tests/budget.rs` (no allocation); [architecture](../../design/architecture.md)
- needs: none
- used by: heave-plates, bred-creatures, aiming
- try: `./scripts/test-all.py -p sim --only no_floats,determinism`

### frame-budget-rule
- is: a rollback burst gets a quarter of the frame, one `advance` a forty-eighth, one view frame an eighth; a frame never allocates; a lazily built table is a frozen frame and goes through `sim::lazy`.
- aka: budgets, frame cost, no allocation, cold start, lazy table, 26 KiB World cap
- kind: rule
- state: BUILT (last touched 2026-12-31); timing tests run at 5 to 40 times the measured cost and catch only a change of kind
- lives: `crates/sim/src/lazy.rs`; `crates/sim/tests/budget.rs`; `crates/view/tests/budget.rs`; `crates/net/tests/budget.rs`; `crates/sim/tests/cold_start.rs`; [architecture](../../design/architecture.md); [frame and cold-start budgets](../../world/budgets/frame.md); [page budgets](../../world/budgets/page.md)
- needs: float-free-deterministic-rule (conceptual: both are the sim frame discipline - budget test is listed under it)
- used by: bred-creatures, heave-plates
- try: `./scripts/test-all.py -p sim --only budget,cold_start`

### oven-knobs-rule
- is: every feel magnitude is a knob in the Oven (`oven.rs`), edited live with F7 and baked to `tuned.rs`; a number written straight into code cannot be tuned.
- aka: the Oven, knobs, tuning, F7, bake_tuning, tuned.rs
- kind: rule
- state: BUILT (last touched 2026-12-31); enforced by `knobs.rs` (lists exemptions with reasons) and `oven.rs` (committed bake matches)
- lives: `crates/sim/src/oven.rs`; `crates/sim/tests/knobs.rs`; `crates/sim/tests/oven.rs`
- needs: oven-baked-tuning, tuning-palette-f7 (conceptual: the rule names F7 as the way to edit)
- used by: knockdown-recovery (conceptual: impact numbers are Oven knobs, the stream does not cite the rule), first-hunt, class-advancement
- try: `./scripts/test-all.py -p sim --only knobs,oven`

### feel-properties-rule
- is: relationships that must survive tuning (every attack punishable on block, risk scaling with reward); a failing one is a bug or a design change, and then the feel log and kit document change too.
- aka: feel tests, feel.rs, feel log, punishable on block, frame advantage
- kind: rule
- state: BUILT (last touched 2026-12-31); enforced by `feel.rs`
- lives: `crates/sim/tests/feel.rs`; [feel log](../../design/feel-log.md)
- needs: move-tables
- used by: knockdown-recovery
- try: `./scripts/test-all.py -p sim --only feel,combat`

### one-platform-rule
- is: the window and the browser differ in exactly five things, each in a file made to hold it (`platform.rs`, `online.rs`, `bake.rs`, `hub.rs`); `std::env/fs/net/process/thread` or `web_sys` anywhere else in `game` fails.
- aka: browser build, wasm, web, platform.rs, one program
- kind: rule
- state: BUILT (last touched 2026-12-31); enforced by `one_platform.rs`
- lives: `crates/game/src/platform.rs`; `crates/game/tests/one_platform.rs`; [web design](../../design/web.md)
- needs: none
- used by: lit-way-decision (the `?way=` query), web-smoke-tool
- try: `./scripts/cargo.sh test -p manual --test one_platform` (CLAUDE.md says built and run with `-p manual`)

### overlay-hitbox-rule
- is: `state::hitbox` is the one description of an attack's volume; the debug overlay, browser sandbox and creature exchange read it.
- aka: hitbox, debug overlay, DEBUG_OVERLAY, hit volume
- kind: rule
- state: BUILT (last touched 2026-12-31); the enforcing test is not named in CLAUDE.md and I did not find it (state not verified)
- lives: `crates/sim/src/state.rs`; [combat kernel](../../design/combat-kernel.md)
- needs: none
- used by: frame-table-tool, anim-attack-track
- try: `DEBUG_OVERLAY=1 ./scripts/screenshot.sh out.png`

### bulwark-not-a-mover-rule
- is: the Bulwark is not considered for any movement section; traversal tests loop over `class::MOVERS`, never `ALL_CLASSES`.
- aka: MOVERS, the Bulwark, five movers, mobility section
- kind: rule
- state: BUILT; the owner's ruling 2026-10-20; enforced by the traversal tests
- lives: `crates/sim/src/class.rs`; `crates/sim/tests/valley.rs`; `crates/sim/tests/heights.rs`; `crates/sim/tests/underfall_way.rs`
- needs: none
- used by: fight-space-rule, underfall-climb
- try: `./scripts/test-all.py -p sim --only valley,heights,underfall_way`

### fight-space-rule
- is: a place to fight is sized in the classes' own units (reach 25 m, jump 3.9 m), not metres: how much is out of reach of the middle, how many levels a jump and a half apart, what moves you.
- aka: fight spaces, fightspace, KOTH sizing, F1-F8, reach and jump, spreading people out, koth size
- kind: rule
- state: BUILT 2026-11-02 (module doc); enforced for every versus stage by `fight_space.rs`
- lives: `crates/sim/src/fightspace.rs`; `crates/sim/tests/fight_space.rs`; [fight spaces](../../design/fight-spaces.md); [0036 spreading people out](../../design/exploration/0036_spreading_people_out.md)
- needs: bulwark-not-a-mover-rule, fight-space-measure
- used by: versus-stages (conceptual: stages are sized to it and a test holds them to it), place-generator, play-jump-measure
- try: `cargo run --release -p sim --bin fightspace`

### bred-record-and-body-rule
- is: bred creatures are a small record in the snapshot (eight `Live`, at most 1 KiB) and a derived body outside it that every step overwrites from the record; a new position in a `Live` goes into `Pool::shift`.
- aka: Live records, the pool, Pool::tend, warm, swarm, eight awake
- kind: rule
- state: BUILT (about 1,008 B used of 1 KiB, 2026-12-28 per CLAUDE.md); enforced by `bred_world.rs` and net's `ggrs_synctest`
- lives: `crates/sim/src/breed/world.rs`; `crates/sim/tests/bred_world.rs`; [into the world](../../world/creatures/generator/into-the-world.md)
- needs: float-free-deterministic-rule, world-shift-rule
- used by: bred-creatures, refilling-animal-pool
- try: `./scripts/test-all.py -p sim --only bred_world`

### pipelines-warm-rule
- is: every mesh-and-material combination is requested as the mesh is made so no GPU pipeline compiles mid-fight; a new material type goes on the warm list.
- aka: warm, pipeline hitch, sync pipelines, `game::warm`
- kind: rule
- state: BUILT (last touched 2026-12-31); enforced by `warm.rs`
- lives: `crates/game/tests/warm.rs`
- needs: none
- used by: advancement-flash (new materials), lit-way-look
- try: `./scripts/test-all.py -p game --only warm`

### place-standards-rule
- is: anything new a person will load (a place, a creature) meets level design L1-L13, monster design M1-M6 and delivery D1-D7: plan before building, a play check, and a report naming the principles followed.
- aka: level-design, L1-L13, D1-D7, M1-M6, delivery, handover standards, the report that says "I followed these principles"
- kind: rule
- state: BUILT as documents; tests are `spawns.rs`, camcheck and the hunter (parts of the check, not a single gate)
- lives: `crates/sim/tests/spawns.rs`; [level design](../../design/level-design.md); [monster design](../../design/monster-design.md); [delivery](../../design/delivery.md)
- needs: none
- used by: harrowgate, underfall-bowl, place-generator
- try: `cargo run -p view --example camcheck -- <arena> "x,z,from; ..."`; `./scripts/test-all.py -p sim --only spawns`
