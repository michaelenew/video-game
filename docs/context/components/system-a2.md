# System components: the simulation's smaller modules (slice 2A, part 2)

Format: [README](README.md). Dates are `git log -1` dates of the main file.

### perception-filter
- is: what a creature's glance is allowed to sample: each species has a perception filter (`FightDecl::perceives`), so the Sandmaw hears and does not see bodies, cats do not see through walls, and the Veilstalker's fight is about what the hunter can see
- aka: sim::perception, bestiary P5, glance, creature senses, what a creature perceives, perceives, senses, P5, A5
- kind: system
- state: BUILT (last touched 2026-12-31); used in sim (8 files); `tests/senses.rs`, `veilstalker.rs`
- lives: `crates/sim/src/perception.rs`; `crates/sim/tests/senses.rs`; `crates/sim/tests/veilstalker.rs`; [hunt machinery (P5)](../../design/hazards.md)
- needs: aiming (`sight_clear`), noise-ring, floor-hazards
- used by: hand-built-monsters, bred-moves-and-brain
- try: `./scripts/test-all.py -p sim --only senses,veilstalker`

### defended-objectives
- is: something besides the hunters that can lose: a defended box with health and a place (the Siegeshell's town wall; the Hornback crossing's cart), that a creature's attacks can hit and whose fall loses the hunt
- aka: sim::objective, bestiary P7, the wall, the escorted cart, defended thing, P7, objectives
- kind: system
- state: BUILT (last touched 2026-12-31); used in sim (23 files), hunt, game; `tests/objectives.rs`
- lives: `crates/sim/src/objective.rs`; `crates/sim/tests/objectives.rs`; `crates/sim/tests/siegeshell.rs`; `crates/sim/tests/hornback.rs`; [hunt machinery (P7)](../../design/hazards.md)
- needs: hunt-lore-room, hit-resolution
- used by: hand-built-monsters, hunt-scripted-hunter
- try: `./scripts/test-all.py -p sim --only objectives,siegeshell,hornback`

### glide-pods
- is: a seed pod hung at the end of a high limb, taken by jumping into it with hands free, flown toward the look along the floor only, left by a jump or the ground, carrying whoever holds it a long way out and slowly down
- aka: sim::glide, seed pods, pod, trunks23, glide, the pods on the great trees
- kind: system
- state: BUILT (last touched 2026-12-31); `tests/glide.rs`; its look is `look-lights-and-pods`
- lives: `crates/sim/src/glide.rs`; `crates/sim/tests/glide.rs`; [trunks23](../../world/trunks23/README.md)
- needs: terrain-queries, world-snapshot
- used by: underfall-tree-root (conceptual: the same pod table laid on the trunk - root.rs does not call it), eye-quick-picture, look-lights-and-pods
- try: `./scripts/test-all.py -p sim --only glide`

### world-regions
- is: the overlapping hexagons the world keeps its books in (membership, checksum zones); run on every frame in every build, single player included, but nothing in `World::advance` reads it: the regions ledger and the net layer do
- aka: sim::region, regions grid, hexagons, membership radius, checksum zone, Grid
- kind: system
- state: BUILT (last touched 2026-12-31); used by net (10 files), regions (5); `tests/regions.rs`; the open-world session on top of it is PARTLY (see `regions-ledger-tool`)
- lives: `crates/sim/src/region.rs`; `crates/sim/tests/regions.rs`; [regions design](../../design/regions.md); [0005 open-world netcode](../../design/exploration/0005_open_world_netcode.md)
- needs: world-snapshot
- used by: regions-ledger-tool, regions-session-watch, net-region-session, crowd-field
- try: `./scripts/test-all.py -p sim --only regions`

### crowd-field
- is: what the world knows of players too far away to be bodies: once per epoch each region's confirmed state is summed into one fixed-size `Aggregate` (count, middle, drift, hurt, open doors), which travels to the next leader
- aka: sim::crowd, Aggregate, epoch, layer two, crowds 0018, cell leaders' summary, crowds
- kind: system
- state: PARTLY (last touched 2026-12-31): the field and its wire half exist with tests (`regions/tests/crowd.rs`); that an open world uses it live is not verified
- lives: `crates/sim/src/crowd.rs`; `crates/net/src/crowd.rs`; `crates/regions/tests/crowd.rs`; [0018 crowds](../../design/exploration/0018_crowds.md)
- needs: world-regions
- used by: net-cells-leaders, regions-ledger-tool
- try: `./scripts/test-all.py -p regions --only crowd`

### player-groups
- is: the players near enough to touch share a world; a group's world changes hands at two moments (a merge where two groups meet; a split needs nothing because each side carries on with a copy)
- aka: sim::group, net::group, groups 0029, G2, split and merge, a room's group
- kind: system
- state: BUILT (last touched 2026-12-31); wire half in `net::group`; `tests/groups.rs` (sim and net) and `net/tests/group_room.rs`
- lives: `crates/sim/src/group.rs`; `crates/net/src/group.rs`; `crates/sim/tests/groups.rs`; `crates/net/tests/groups.rs`; `crates/net/tests/group_room.rs`; [0029](../../design/exploration/0029_networking_at_scale.md)
- needs: world-snapshot, net-raw-bytes
- used by: net-lobby-drop-in, net-cells-leaders (conceptual: by design, cells.rs does not use groups)
- try: `./scripts/test-all.py -p net --only groups,group_room`

### tutorial-halls
- is: one long hall of rooms per class along +x: what the class is, a room for each click (floor, held, air, off a jump), a combining room, and advanced technique rooms; only the active rooms go into the hall and coach
- aka: sim::tutorial, tutorials 2026-10-23, LESSONS, ROOMS, the halls, class lessons, practice hall, the training yard lessons
- kind: system
- state: BUILT (last touched 2026-12-31); used by game (9), sim (9), play (4); `tests/tutorial.rs`, `halls_together.rs`; how they play in the first hour is `class-courses`
- lives: `crates/sim/src/tutorial`; `crates/sim/tests/tutorial.rs`; `crates/sim/tests/halls_together.rs`
- needs: terrain-queries, move-tables
- used by: class-courses, play-text-game
- try: `./scripts/test-all.py -p sim --only tutorial,halls_together`

### shaped-curves
- is: shaped time curves for the Oven: a number says how long, a curve says what the time is spent doing (a structure rising as a slide or a hold then an eruption)
- aka: sim::curve, spline curves, Oven curves, easing in the sim
- kind: system
- state: BUILT (last touched 2026-12-31); small (3 sim users); `tests/curve.rs`; not the animation `ease` module (that is `anim-bake-intent`)
- lives: `crates/sim/src/curve.rs`; `crates/sim/tests/curve.rs`
- needs: oven-baked-tuning
- used by: kit-elementalist, feel-properties-rule (conceptual: feel tests must survive curve tuning, feel.rs does not name the curves)
- try: `./scripts/test-all.py -p sim --only curve`

### keyed-bake
- is: baked values found by name at compile time: `tuned.rs` holds `("Key", raw)` lines and `keyed::table` turns them into the array the Oven indexes, so a knob with no line, a line with no knob or a duplicate stops the build
- aka: sim::keyed, tuned.rs table, baked by name, the compile-time table
- kind: system
- state: BUILT (last touched 2026-12-31); its one user is the Oven
- lives: `crates/sim/src/keyed.rs`; `crates/sim/tests/oven.rs`
- needs: (none)
- used by: oven-baked-tuning, bake-tuning-tool
- try: `./scripts/test-all.py -p sim --only oven`
