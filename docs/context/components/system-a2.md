# System components: the simulation's smaller modules (slice 2A, part 2)

Format: [README](README.md). Dates are `git log -1` dates of the main file.

### perception-filter
- is: What a creature is allowed to notice: some hear but cannot see, cats cannot see through walls, and one fight is about what the hunter can see. Could give new creatures distinct senses.
- aka: sim::perception, bestiary P5, glance, creature senses, what a creature perceives, perceives, senses, P5, A5
- kind: system
- state: BUILT
- lives: `crates/sim/src/perception.rs`; `crates/sim/tests/senses.rs`; `crates/sim/tests/veilstalker.rs`; [hunt machinery (P5)](../../design/hazards.md)
- needs: aiming (`sight_clear`), noise-ring, floor-hazards
- try: `./scripts/test-all.py -p sim --only senses,veilstalker`

### defended-objectives
- is: Something besides the hunters that can lose: a defended wall or cart with health that creatures attack and whose fall loses the hunt. Could support escort and defence fights.
- aka: sim::objective, bestiary P7, the wall, the escorted cart, defended thing, P7, objectives
- kind: system
- state: BUILT
- lives: `crates/sim/src/objective.rs`; `crates/sim/tests/objectives.rs`; `crates/sim/tests/siegeshell.rs`; `crates/sim/tests/hornback.rs`; [hunt machinery (P7)](../../design/hazards.md)
- needs: hunt-lore-room, hit-resolution
- try: `./scripts/test-all.py -p sim --only objectives,siegeshell,hornback`

### glide-pods
- is: A seed pod hung on a high limb that you jump into and fly, carrying you a long way out and slowly down. Could support traversal across gaps in any place with tall trees.
- aka: sim::glide, seed pods, pod, trunks23, glide, the pods on the great trees
- kind: system
- state: BUILT
- lives: `crates/sim/src/glide.rs`; `crates/sim/tests/glide.rs`; [trunks23](../../world/trunks23/README.md)
- needs: terrain-queries, world-snapshot
- try: `./scripts/test-all.py -p sim --only glide`

### world-regions
- is: The overlapping hexagons the world keeps its books in for membership and checksums. Runs every frame but the simulation itself does not read it; the networking does. Could underpin an open world.
- aka: sim::region, regions grid, hexagons, membership radius, checksum zone, Grid
- kind: system
- state: BUILT; the open world on top is PARTLY, see the regions ledger entry
- lives: `crates/sim/src/region.rs`; `crates/sim/tests/regions.rs`; [regions design](../../design/regions.md); [0005 open-world netcode](../../design/exploration/0005_open_world_netcode.md)
- needs: world-snapshot
- try: `./scripts/test-all.py -p sim --only regions`

### crowd-field
- is: What the world knows of players too far away to be bodies: each region's state summed into a fixed-size summary passed to the next leader. Could let a big crowd feel present without simulating everyone.
- aka: sim::crowd, Aggregate, epoch, layer two, crowds 0018, cell leaders' summary, crowds
- kind: system
- state: PARTLY; exists with tests, live use in an open world unverified
- lives: `crates/sim/src/crowd.rs`; `crates/net/src/crowd.rs`; `crates/regions/tests/crowd.rs`; [0018 crowds](../../design/exploration/0018_crowds.md)
- needs: world-regions
- try: `./scripts/test-all.py -p regions --only crowd`

### player-groups
- is: Players near enough to touch share a world; groups merge when they meet and split without fuss. Could support drop-in co-op in a shared valley.
- aka: sim::group, net::group, groups 0029, G2, split and merge, a room's group
- kind: system
- state: BUILT
- lives: `crates/sim/src/group.rs`; `crates/net/src/group.rs`; `crates/sim/tests/groups.rs`; `crates/net/tests/groups.rs`; `crates/net/tests/group_room.rs`; [0029](../../design/exploration/0029_networking_at_scale.md)
- needs: world-snapshot, net-raw-bytes
- try: `./scripts/test-all.py -p net --only groups,group_room`

### tutorial-halls
- is: One long hall of rooms per class teaching what the class is and each click, then combining and advanced technique. Could serve as a tutorial or practice space for any new class.
- aka: sim::tutorial, tutorials 2026-10-23, LESSONS, ROOMS, the halls, class lessons, practice hall, the training yard lessons
- kind: system
- state: BUILT; the first-hour course entry covers how they play early on
- lives: `crates/sim/src/tutorial`; `crates/sim/tests/tutorial.rs`; `crates/sim/tests/halls_together.rs`
- needs: terrain-queries, move-tables
- try: `./scripts/test-all.py -p sim --only tutorial,halls_together`

### shaped-curves
- is: Shaped time curves for tuning: a number says how long, a curve says what the time is spent doing, such as a structure sliding up then erupting. Could shape any timed effect.
- aka: sim::curve, spline curves, Oven curves, easing in the sim
- kind: system
- state: BUILT; not the animation easing module
- lives: `crates/sim/src/curve.rs`; `crates/sim/tests/curve.rs`
- needs: oven-baked-tuning
- try: `./scripts/test-all.py -p sim --only curve`

### keyed-bake
- is: Baked values found by name when the game is built, so a tuning knob with no value, a value with no knob or a duplicate stops the build. Only the tuning system uses it today.
- aka: sim::keyed, tuned.rs table, baked by name, the compile-time table
- kind: system
- state: BUILT
- lives: `crates/sim/src/keyed.rs`; `crates/sim/tests/oven.rs`
- needs: (none)
- try: `./scripts/test-all.py -p sim --only oven`
