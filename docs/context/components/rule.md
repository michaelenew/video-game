# Components: standing rules with tests

Each rule is enforced by a test named in its `lives`. Source of all of them: the load-bearing sections of `CLAUDE.md`.

### one-aim-rule
- is: Everything that decides where an ability goes lives in one aiming file, and every ray-against-shape test in one maths file. Read it before writing any ability or sight check.
- aka: one aim model, crosshair raycast, the six lines of effect, aim.rs, skillshot path, do not take a ray from the chest
- kind: rule
- state: BUILT
- lives: `crates/sim/src/aim.rs`; `crates/sim/src/math.rs`; `crates/sim/tests/one_aim.rs`; [aiming design](../../design/aiming.md)
- needs: none
- try: `./scripts/test-all.py -p sim --only one_aim`; `cargo run -p sim --bin frametable`

### terrain-asks-rule
- is: Any question about the ground goes through the terrain queries, never by walking a place's solids, and a fight's edge is a rim of land rather than a tall box. Read it before any collision or placement code.
- aka: the valley is one map, ask the terrain, Terrain, rims, `Arena::rim`, MAX_SOLIDS, on_land, hangs
- kind: rule
- state: BUILT
- lives: `crates/sim/src/arena/mod.rs`; `crates/sim/src/arena/rim.rs`; `crates/sim/tests/valley.rs`; `crates/sim/tests/rim.rs`; `crates/sim/tests/arena.rs`; [atlas design](../../design/atlas.md); [arenas design](../../design/arenas.md)
- needs: atlas-plan, terrain-queries
- try: `./scripts/test-all.py -p sim --only valley,rim,arena`

### world-shift-rule
- is: The world runs in the coordinates of the place it is in and moves into the next place's when fighters cross, so any new field holding a position must be shifted too. Read it before adding saved positions.
- aka: frame change, shift, map origin, open, valley::open, CameraRig::shift
- kind: rule
- state: BUILT
- lives: `crates/sim/src/valley/open.rs`; `crates/sim/tests/valley.rs`; [atlas design](../../design/atlas.md)
- needs: atlas-plan
- try: `./scripts/test-all.py -p sim --only valley`

### drifts-rule
- is: A moving box such as a lift, ferry or wall is a function of the frame number only, never saved state. Read it before making anything in a level move.
- aka: drift, moving platform, lift, ferry, moving wall
- kind: rule
- state: BUILT
- lives: `crates/sim/src/drift.rs`; `crates/sim/tests/drifts.rs`
- needs: terrain-asks-rule, drifts
- try: `./scripts/test-all.py -p sim --only drifts`

### float-free-deterministic-rule
- is: The simulation uses no floats, no outside libraries, no input or output and no allocation in a frame, so two machines agree bit for bit. Read it before writing any simulation code.
- aka: no floats, determinism, fixed point, Fx, rollback, snapshot, GGRS synctest
- kind: rule
- state: BUILT
- lives: `crates/sim/src/fixed.rs`; `crates/sim/tests/no_floats.rs`; `crates/sim/tests/determinism.rs`; `crates/sim/tests/budget.rs` (no allocation); [architecture](../../design/architecture.md)
- needs: none
- try: `./scripts/test-all.py -p sim --only no_floats,determinism`

### frame-budget-rule
- is: Every frame has a time budget because rollback re-runs frames several times, and nothing may allocate; a lazily built table is a frozen frame. Read it before adding anything per-frame.
- aka: budgets, frame cost, no allocation, cold start, lazy table, 26 KiB World cap
- kind: rule
- state: BUILT; timing tests only catch a change of kind
- lives: `crates/sim/src/lazy.rs`; `crates/sim/tests/budget.rs`; `crates/view/tests/budget.rs`; `crates/net/tests/budget.rs`; `crates/sim/tests/cold_start.rs`; [architecture](../../design/architecture.md); [frame and cold-start budgets](../../world/budgets/frame.md); [page budgets](../../world/budgets/page.md)
- needs: float-free-deterministic-rule (design: no allocation and the budgets are the same frame discipline as no floats; CLAUDE.md)
- try: `./scripts/test-all.py -p sim --only budget,cold_start`

### oven-knobs-rule
- is: Every feel magnitude is a tuning knob edited live and baked, and a number written straight into code cannot be tuned. Read it before adding any gameplay number.
- aka: the Oven, knobs, tuning, F7, bake_tuning, tuned.rs
- kind: rule
- state: BUILT
- lives: `crates/sim/src/oven.rs`; `crates/sim/tests/knobs.rs`; `crates/sim/tests/oven.rs`
- needs: oven-baked-tuning, tuning-palette-f7 (design: F7 is the way knobs are edited; CLAUDE.md "Tuning: every magnitude is a knob"; docs/design/feel-and-engagement.md), bake-tuning-tool
- try: `./scripts/test-all.py -p sim --only knobs,oven`

### feel-properties-rule
- is: Relationships that must survive tuning, such as every attack being punishable on block and risk scaling with reward; a failure is a bug or a design change. Read it before tuning combat.
- aka: feel tests, feel.rs, feel log, punishable on block, frame advantage
- kind: rule
- state: BUILT
- lives: `crates/sim/tests/feel.rs`; [feel log](../../design/feel-log.md)
- needs: move-tables
- try: `./scripts/test-all.py -p sim --only feel,combat`

### one-platform-rule
- is: The window and browser builds differ in exactly five things, each kept in its own file, and direct file, network or process access elsewhere in the game fails. Read it before adding anything that touches the outside.
- aka: browser build, wasm, web, platform.rs, one program
- kind: rule
- state: BUILT
- lives: `crates/game/src/platform.rs`; `crates/game/tests/one_platform.rs`; [web design](../../design/web.md)
- needs: none
- try: `./scripts/cargo.sh test -p manual --test one_platform` (CLAUDE.md says built and run with `-p manual`)

### overlay-hitbox-rule
- is: One shared description of an attack's volume is read by the debug overlay, the browser sandbox and the creature exchange, so an overlay cannot drift from the rule. Read it before drawing any hit volume.
- aka: hitbox, debug overlay, DEBUG_OVERLAY, hit volume
- kind: rule
- state: BUILT; no single enforcing test found
- lives: `crates/sim/src/state.rs`; [combat kernel](../../design/combat-kernel.md)
- needs: none
- try: `DEBUG_OVERLAY=1 ./scripts/screenshot.sh out.png`

### bulwark-not-a-mover-rule
- is: The Bulwark is never considered for movement sections, so traversal tests use the five mobility classes only. Read it before sizing any jump or course.
- aka: MOVERS, the Bulwark, five movers, mobility section
- kind: rule
- state: BUILT; the owner's ruling
- lives: `crates/sim/src/class.rs`; `crates/sim/tests/valley.rs`; `crates/sim/tests/heights.rs`; `crates/sim/tests/underfall_way.rs`
- needs: none
- try: `./scripts/test-all.py -p sim --only valley,heights,underfall_way`

### fight-space-rule
- is: A fight place is sized in the classes' own units, reach and jump, not metres: how much is out of reach of the middle, how many levels, what moves you. Read it before building any arena.
- aka: fight spaces, fightspace, KOTH sizing, F1-F8, reach and jump, spreading people out, koth size
- kind: rule
- state: BUILT
- lives: `crates/sim/src/fightspace.rs`; `crates/sim/tests/fight_space.rs`; [fight spaces](../../design/fight-spaces.md); [0036 spreading people out](../../design/exploration/0036_spreading_people_out.md)
- needs: bulwark-not-a-mover-rule, fight-space-measure, versus-stage-table
- try: `cargo run --release -p sim --bin fightspace`

### bred-record-and-body-rule
- is: Bred creatures are a small saved record plus a derived body that every step rebuilds from it, and any new position in the record must be shifted. Read it before adding to a bred creature.
- aka: Live records, the pool, Pool::tend, warm, swarm, eight awake
- kind: rule
- state: BUILT; nearly at its size ceiling
- lives: `crates/sim/src/breed/world.rs`; `crates/sim/tests/bred_world.rs`; [into the world](../../world/creatures/generator/into-the-world.md)
- needs: float-free-deterministic-rule, world-shift-rule (design: a field that holds a position goes into World::shift; CLAUDE.md)
- try: `./scripts/test-all.py -p sim --only bred_world`

### pipelines-warm-rule
- is: Every mesh-and-material combination is requested as it is made so no graphics pipeline compiles mid-fight, and a new material goes on the warm list. Read it before adding a visual effect.
- aka: warm, pipeline hitch, sync pipelines, `game::warm`
- kind: rule
- state: BUILT
- lives: `crates/game/tests/warm.rs`
- needs: pipeline-warm-up
- try: `./scripts/test-all.py -p game --only warm`

### place-standards-rule
- is: Anything new a person will load, a place or creature, meets the level, monster and delivery standards: plan, play check and a report naming the principles followed. Read it before building one.
- aka: level-design, L1-L13, D1-D7, M1-M6, delivery, handover standards, the report that says "I followed these principles"
- kind: rule
- state: BUILT; as documents, checks are spread across several tools
- lives: `crates/sim/tests/spawns.rs`; [level design](../../design/level-design.md); [monster design](../../design/monster-design.md); [delivery](../../design/delivery.md)
- needs: camera-rig (design: the standard asks a camcheck play check which runs the rig; docs/design/delivery.md), camcheck-tool (design: the standard asks a camcheck play check; docs/design/delivery.md)
- try: `cargo run -p view --example camcheck -- <arena> "x,z,from; ..."`; `./scripts/test-all.py -p sim --only spawns`
