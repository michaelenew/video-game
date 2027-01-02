# Components: places

Each entry has its own state. A place is listed here whoever first needed it; a paused scene that was filmed in it says nothing about the place.

### underfall
- is: the whole Underfall map: a roofed pit (old tunnels of something enormous) with two holes to the sky, a lake, the great fall to climb, and the bowl 190 m up on its roof; its own second atlas chosen by arena id.
- aka: the pit, the roofed pit, the basin, the Lip map, the fall, Underfall map, `--underfall`
- kind: place
- state: BUILT (last touched 2026-12-31); stream idle since 2026-12-27 per places.md; blind walkers mostly do not get up the newest climb layout, and no person's timed climb of it is recorded (state not verified)
- lives: `crates/sim/src/underfall/mod.rs`; `crates/sim/src/underfall/layout.rs`; [underfall page](../places/underfall.md); [underfall lessons](../places/underfall-lessons.md); [status log](../../world/status/underfall.md); [underfall sections](../../world/underfall-sections.md); [underfall story proposals (never chosen)](../../world/underfall-story.md); [world backlog](../../world/backlog.md)
- needs: atlas-plan, terrain-asks-rule, underfall-growth-table
- used by: underfall-climb-out, underfall-threat, intro-scene-opening, pass-breaker-gameplay
- try: `cargo run --release -p game -- --underfall --novice`; tests `crates/sim/tests/underfall.rs`, `no_traps.rs`

### underfall-wake-ledge
- is: the Lip: the block of rock the player wakes on, 45 m over the plain, its broken edge, the landing and three terraces of the way down, and the heaps that are the way back up.
- aka: the Lip, the balcony, the wake ledge, the wake spur, the spur, the landing, the terraces, the start
- kind: place
- state: BUILT (last touched 2026-12-31); a fighter who falls and is woken here stands up and can move (test underfall_wake)
- lives: `crates/sim/src/underfall/lip.rs`; `crates/sim/src/underfall/ledge.rs`; `crates/sim/src/underfall/debris.rs`; `crates/sim/src/underfall/scramble.rs`; `crates/sim/tests/underfall_wake.rs`; [underfall page](../places/underfall.md); [lip round](../../world/lip/brief.md); [stem round](../../world/stem/collar.md); [col6 round](../../world/col6/README.md)
- needs: underfall (conceptual: a module inside it, so by structure), terrain-asks-rule
- used by: underfall-wreck-site, underfall-climb-out
- try: `./scripts/test-all.py -p sim --only lip,underfall_wake`

### underfall-wreck-site
- is: the caravan's wagon on its side on the landing 16 m from the wake spot (loot, a bed to hop on), the cart's trail of broken crates toward the fall, and a dying hunter who gives the waking orders.
- aka: the wreck, the wagon, the caravan, the hulk, the cart trail, Maren's line, waking orders, the wreck site
- kind: place
- state: BUILT (last touched 2026-12-31); whether the gold light on the maul catches the eye unprompted is owed a fresh rendered walk (first-hour.md)
- lives: `crates/sim/src/underfall/wreck.rs`; `crates/sim/src/underfall/cart_trail.rs`; `crates/sim/src/underfall/orders.rs`; `crates/sim/src/wreck.rs`; `crates/sim/tests/underfall_orders.rs`; [waking orders](../first-hour.md#waking-orders); [wreck8 round](../../world/wreck8/README.md)
- needs: underfall-wake-ledge
- used by: underfall-climb-out, morph-companion
- try: `./scripts/test-all.py -p sim --only underfall_orders`; `cargo run --release -p game -- --underfall --novice`

### underfall-lake-crossing
- is: the basin's lake and its shores on the main way to the fall's foot: land bridges, floating islands, wading and swimming water, shore cover, the herd's signs and the crossing fights' ground.
- aka: the lake, the water, the crossing, the basin, the plain, the east bank, the shore, the ford, the den
- kind: place
- state: PARTLY (last touched 2026-12-31): land and water BUILT; the owner's 2027-01-02 ask for creatures in the water and a tough guard at the tree root is OWED (see underfall-threat)
- lives: `crates/sim/src/underfall/crossing.rs`; `crates/sim/src/underfall/cover.rs`; `crates/sim/src/underfall/signs.rs`; `crates/sim/src/underfall/trail.rs`; `crates/sim/src/water.rs`; `crates/sim/tests/underfall_water.rs`; [crossing fights](../places/underfall-exchange.md); [land9 round](../../world/land9/README.md); [water10 round](../../world/water10/README.md); [climbout24 round](../../world/climbout24/README.md); [swimeye24 round](../../world/swimeye24/README.md)
- needs: underfall, terrain-asks-rule
- used by: underfall-climb-out, underfall-threat, underfall-crossing-fights
- try: `cargo run --release -p hunt --example underfall_exchange -- 7 step den.replay`; `./scripts/test-all.py -p sim --only underfall_water`

### underfall-west-bank
- is: the dry land on the west side of the basin, on the line a walker takes from the landing to the fall, where the pit's ground heaves twice and splits under the recruit (inferred from streams.md and the test headers).
- aka: the west way, the west bank, the bank, the back below the basin
- kind: place
- state: PARTLY (last touched 2026-12-31): land BUILT; what a player sees and hears on a normal climb that misses the second heave is unchecked (streams.md)
- lives: `crates/sim/tests/underfall_west.rs`; `crates/sim/tests/underfall_pit.rs`; `crates/sim/src/heave/pit.rs`
- needs: underfall-lake-crossing, heave-plates
- used by: underfall-threat, pass-breaker-gameplay
- try: `./scripts/test-all.py -p sim --only underfall_west,underfall_pit`

### underfall-pit-roof
- is: the pit's roof and light: two holes (the fall's and the one the player fell through), the torn rent outline, ribs, cracks and folds, and the crystals that light the rest.
- aka: the roof, the lid, the rent, crystals, the two holes, geology, the roof table
- kind: place
- state: BUILT (last touched 2026-12-31); the owner's judgement of the new roof is not recorded
- lives: `crates/sim/src/underfall/roof.rs`; `crates/sim/src/underfall/rent.rs`; `crates/sim/src/underfall/geology.rs`; `crates/sim/src/underfall/crystals.rs`; `crates/sim/tests/roof.rs`; [underfall page](../places/underfall.md); [roof round](../../world/roof/README.md); [roof21 round](../../world/roof21/README.md); [wall round](../../world/wall/README.md); [light12 round](../../world/light12/README.md); [col6 round](../../world/col6/README.md)
- needs: underfall
- used by: underfall-climb, underfall-bowl
- try: `cargo run --release -p sim --example roof_table`; `./scripts/test-all.py -p sim --only roof,rent`

### underfall-climb
- is: the way up the great fall: magicked round stones by rule, then the one-minute stone-to-light version with rests, rising slabs and catch lights; plus the spray way, den and the builder's hill view.
- aka: the climb, the fall, the waterfall climb, the seam, the course (underfall/course.rs, not the jump courses), the stones, rests and slabs, the great fall, spray, perch, crag
- kind: place
- state: PARTLY (last touched 2026-12-31): built; the owner (2027-01-02): "the climb is trivial, I never missed a jump"; blind walkers mostly do not get up the long version (places/underfall.md)
- lives: `crates/sim/src/underfall/course.rs`; `crates/sim/src/underfall/seam.rs`; `crates/sim/src/catch.rs`; `crates/sim/src/underfall/spray.rs`; `crates/sim/src/underfall/perch.rs`; `crates/sim/src/underfall/crag.rs`; `crates/sim/tests/underfall_way.rs`; [first-hour length](../intent/first-hour-length.md); [climb22 round](../../world/climb22/README.md); [climb24 round](../../world/climb24/README.md); [climb25 round](../../world/climb25/README.md); [climb26 round](../../world/climb26/README.md); [climb27 round](../../world/climb27/README.md); [climb28 round](../../world/climb28/README.md); [climb29 round](../../world/climb29/README.md); [offer29 round](../../world/offer29/README.md); [offer30 round](../../world/offer30/README.md); [coil14 round](../../world/coil14/README.md); [ledges21 round](../../world/ledges21/README.md); [line11 round](../../world/line11/README.md); [line13 round](../../world/line13/README.md); [sides12 round](../../world/sides12/README.md); [foot10 round](../../world/foot10/README.md); [foot11 round](../../world/foot11/README.md); [course8 round](../../world/course8/README.md); [course9 round](../../world/course9/README.md); [crag4 round](../../world/crag4/README.md); [crag5 round](../../world/crag5/README.md); [crag6 round](../../world/crag6/README.md); [up4 round](../../world/up4/README.md); [mound6 round](../../world/mound6/README.md); [perch15 round](../../world/perch15/README.md); [stops6 round](../../world/stops6/README.md); [stops7 round](../../world/stops7/README.md); [stones12 round](../../world/stones12/README.md); [hill27 round](../../world/hill27/README.md); [hill18 round](../../world/hill18/README.md); [hill20 round](../../world/hill20/README.md); [upper16 round](../../world/upper16/foot.md)
- needs: underfall-lake-crossing, underfall-pit-roof
- used by: underfall-climb-out, underfall-threat
- try: `./scripts/test-all.py -p sim --only underfall_way,underfall_seam,underfall_course`; `cargo run -p view --example camcheck -- underfall "x,z,from; ..."`

### underfall-tree-root
- is: the one giant trunk and its roots, the tree columns with spiral branches, and the coral pods that let a Recruit glide: the optional high route to the fall's foot.
- aka: the trunk, the giant root, the pods, coral pod, the living shaft, tree columns, the root route, trunk25
- kind: place
- state: BUILT (last touched 2026-12-31); faults: root walls look climbable and are not; letting go of pod A over the trunk's side can kill (places/underfall.md)
- lives: `crates/sim/src/underfall/root.rs`; `crates/sim/src/underfall/columns.rs`; `crates/sim/tests/underfall_root.rs`; `crates/sim/tests/underfall_trunks.rs`; [trunk25](../../world/trunk25/README.md); [trunk26 round](../../world/trunk26/README.md); [root24 round](../../world/root24/README.md); [steps15 round](../../world/steps15/README.md); [trees4 round](../../world/trees4/README.md); [trees5 round](../../world/trees5/README.md)
- needs: underfall-lake-crossing
- used by: underfall-climb-out, underfall-threat
- try: `./scripts/test-all.py -p sim --only underfall_root,underfall_trunks`; `crates/sim/tests/glide.rs`

### underfall-summit
- is: the top of the climb: the lid by the fall's hole, of rounded and turned rock (no boxes), where the line up the fall comes out onto the bowl's grass.
- aka: the top of the climb, the summit, the lid's top, the exit, the climb-out
- kind: place
- state: BUILT (last touched 2026-12-31)
- lives: `crates/sim/src/underfall/summit.rs`; `crates/sim/tests/underfall_summit.rs`; [what the top of the climb gives](../../world/systems/top-reward.md); [top13 round](../../world/top13/README.md); [top14 round](../../world/top14/README.md)
- needs: underfall-climb, underfall-bowl
- used by: underfall-summit-camp, underfall-climb-out
- try: `./scripts/test-all.py -p sim --only underfall_summit`

### underfall-summit-camp
- is: the relief party's camp at the top: a captain in the player's way and five hunters round a fire, pictures only, nobody is chosen; X at the captain once he is done takes the Recruit to Harrowgate as a Recruit.
- aka: the captain, the five hunters, the summit exchange, the class choice (superseded), the column (the hunters' column), relief party, the summit camp
- kind: place
- state: BUILT 2027-01-02 (sim and game); the old "class choice at the summit" is superseded by the first hunt earning the class (owner 2027-01-02); tell, play and rig read the old choice per streams.md on 2027-01-02 (state not verified since)
- lives: `crates/sim/src/underfall/camp.rs`; `crates/sim/src/wreck.rs`; `crates/sim/tests/underfall_camp.rs`; [finding training](../first-hour.md#finding-training-and-returning-proof)
- needs: underfall-summit
- used by: class-advancement, underfall-climb-out
- try: `./scripts/test-all.py -p sim --only underfall_camp`; `cargo run --release -p tell -- first-hour`

### underfall-bowl
- is: the walled bowl of land on the Underfall's roof, 190 m up (an upper land over the pit): ridges, river, saddle, the cart's lane, the camp point and the ring that sets you back inside; where the opening attack and the live ambush happen.
- aka: the upper bowl, the bowl over the pit, bowl30, bowl32, bowl33, the High Plane rehearsal (older, different), past_the_edge ring, the bowl
- kind: place
- state: BUILT, merged 2026-12-26; faults open (west floor nearly flat, south-west underside black, bones read as grey posts; nobody new has walked it) per places/underfall.md
- lives: `crates/sim/src/underfall/bowl.rs`; `crates/sim/src/underfall/bowl/failure.rs`; `crates/sim/src/edge.rs`; `crates/sim/tests/bowl.rs`; [bowl33](../../world/bowl33/README.md); [underfall page](../places/underfall.md); [bowl30 round](../../world/bowl30/README.md); [bowl32 round](../../world/bowl32/README.md)
- needs: underfall, atlas-plan, look-cave-light (conceptual: the bowl's roof light)
- used by: intro-scene-opening, pass-breaker-gameplay, underfall-summit
- try: `cargo run --release -p game -- --ambush 24`; `./scripts/test-all.py -p sim --only bowl,bowl_edge,bowl_walk`

### shelf
- is: the tier on the Underfall's lid west and north of the climb's exit: mountain, peg and stair, lures and nine animals.
- aka: the Shelf, the lid's stuff, shelf-r1, shelf-r2, the peg; NOT `arena/shelves.rs` (a valley reach)
- kind: place
- state: PAUSED 2026-12-23 (places.md); partly overtaken by the bowl; camp-shelf.md plans a Recruit's course "above camp" that reuses the name (state not verified)
- lives: `crates/sim/src/shelf/mod.rs`; `crates/sim/tests/shelf.rs`; [status](../../world/status/shelf.md); [camp-shelf plan](../../design/plans/camp-shelf.md); [shelf-s0 round](../../world/shelf-s0/README.md); [shelf-r1 round](../../world/shelf-r1/brief.md); [shelf-r2 round](../../world/shelf-r2/brief.md); [shelf-r3 round](../../world/shelf-r3/results.md); [shelf-r4 round](../../world/shelf-r4/brief.md)
- needs: underfall, atlas-plan
- used by: camp-before-the-hunt (OWED: the Span idea)
- try: `./scripts/test-all.py -p sim --only shelf,shelf_run`

### harrowgate
- is: the hunters' camp under Harrowgate's huge wall as its own map (a third atlas): wall with a shut gate, camp, training yard, stream, steep wooded ridges as the edge, and the road west to the hunt.
- aka: the camp, the hunters' camp, Harrowgate, harrow, the camp under the wall, the city wall, the forecourt, `--harrowgate`
- kind: place
- state: BUILT (last touched 2027-01-02); east arrival and through road built 2027-01-02 (plan step 1); the Span, shelf courses and trainees not built (camp-before-the-hunt.md)
- lives: `crates/sim/src/harrow/mod.rs`; `crates/sim/src/harrow/wall.rs`; `crates/sim/src/harrow/fence.rs`; `crates/sim/src/harrow/trees.rs`; `crates/sim/tests/harrow.rs`; [plan](../../world/first-hour/harrow/README.md); [camp before the hunt](../../design/plans/camp-before-the-hunt.md)
- needs: atlas-plan, terrain-asks-rule
- used by: first-hunt, class-advancement, camp-before-the-hunt, class-courses
- try: `cargo run --release -p game -- --harrowgate --p1 reaver`; `./scripts/test-all.py -p sim --only harrow`

### harrowgate-camp
- is: the camp's fire at (-46, 0), tents, the five hunters in a ring (`HUNTERS`), the loose-plate proof rule and the resting fire: where the first hunt's plate is handed over and the class is earned.
- aka: the camp fire, the hunters, camp hunters, the five hunters, the proof, the plate, the notch spot, the bonfire
- kind: place
- state: BUILT 2027-01-02 (hunters drawn, X Hand over, rest at the fire); the human walk of the camp is owed (streams.md)
- lives: `crates/sim/src/harrow/camp.rs`; `crates/sim/src/harrow/proof.rs`; `crates/sim/src/harrow/start.rs`; `crates/sim/src/fire.rs`; `crates/sim/tests/harrow_proof.rs`; `crates/sim/tests/camp_fire.rs`
- needs: harrowgate
- used by: class-advancement, first-hunt, look-camp-and-party (conceptual: colours for the camp's ground, named by place not by code)
- try: `./scripts/test-all.py -p sim --only harrow_proof,camp_fire`; `cargo run --release -p tell -- journey champion`

### harrowgate-training-yard
- is: the 60 m by 30 m yard in the middle of the camp where the timed challenge courses run, with the teacher/captain and board, fence and markers.
- aka: the yard, the teacher, the training captain, the board, the course yard, `arena/yard.rs`, the ring (NOT `arena/ring.rs`, Hearth's PvP yard)
- kind: place
- state: BUILT (last touched 2026-12-31); the teacher's lesson is offered only to a class with courses (a Recruit has none)
- lives: `crates/sim/src/arena/yard.rs`; `crates/sim/src/harrow/fence.rs`; `crates/sim/tests/teacher_course.rs`; [courses](../first-hour/courses.md)
- needs: harrowgate, challenge-course-tables
- used by: class-courses, camp-before-the-hunt
- try: `./scripts/test-all.py -p sim --only teacher_course`; `cargo run --release -p game -- --course trial`

### harrowgate-west-road
- is: the road from the camp's bend west over the saddle to the first hunt's meadow (the hunt road, the pasture, the stream and its fall), where the lit way runs.
- aka: the road out of Harrowgate, the hunt road, the saddle, the meadow, the pasture, the western pasture, the west road
- kind: place
- state: BUILT (last touched 2027-01-02); a steep green bank once blocked the walk home, fixed and tested (`every_mover_can_walk_straight`)
- lives: `crates/sim/src/harrow/land.rs`; `crates/sim/src/harrow/way.rs`; `crates/sim/tests/harrow_way.rs`; [pasture](../first-hour/pasture.md)
- needs: harrowgate
- used by: first-hunt, lit-way-decision
- try: `./scripts/test-all.py -p sim --only harrow,harrow_way`

### harrowgate-east-rise
- is: the east arrival: the Recruit arrives on the eastern rise facing west and walks a through road past the camp, yard and things he cannot yet do, to the bend, before the hunt road.
- aka: the east arrival, east rise, the through road, `land::EAST`, ARRIVAL, the first crossing's view
- kind: place
- state: BUILT 2027-01-02 (step 1 of the camp-before-the-hunt plan); trees kept off its sight line (`harrow/trees.rs`)
- lives: `crates/sim/src/harrow/land.rs`; `crates/sim/src/harrow/mod.rs`; [plan section 7](../../design/plans/camp-before-the-hunt.md)
- needs: harrowgate
- used by: camp-before-the-hunt, first-hunt
- try: `cargo run --release -p sim --example camp_plan -- walk` (inferred from the plan's text)

### valley
- is: Hearth, the reaches, Great Wood, Needle, High Plane, Deep and ranges: about 41 places and 16 doorways on one atlas map; finished content with tests, ruled SCRAP as a base for new work.
- aka: the valley, Hearth, the town, Explore (front-screen menu), the reaches, the Sleeper mountain, the ring (PvP yard), the older opening
- kind: place
- state: SCRAP 2026-12-26 (owner: "not hearth, and not the valley"; pick it apart for parts); still ships under Explore
- lives: `crates/sim/src/valley.rs`; `crates/sim/src/valley/layout.rs`; `crates/sim/src/arena/hearth.rs`; `crates/sim/tests/valley.rs`; [valley design](../../design/valley.md); [valley and arenas](../places/valley-and-arenas.md); [0006 valley exploration](../../design/exploration/0006_valley.md)
- needs: atlas-plan
- used by: great-wood, arenas-and-dev-rooms
- try: `cargo run --release -p game` then Explore; `./scripts/test-all.py -p sim --only valley`

### great-wood
- is: a grove of giant trees south of Hearth, the valley's playground, with grown trees (`valley/trees.rs`, `arena/wood.rs`) reusable elsewhere.
- aka: the Wood, wood arena, grown trees, the valley's wood
- kind: place
- state: SCRAP as a base (valley); its tree-growing code is BUILT and reusable (last touched 2026-12-31)
- lives: `crates/sim/src/arena/wood.rs`; `crates/sim/src/valley/trees.rs`; [0019](../../design/exploration/0019_spire_wood_and_the_deep.md)
- needs: valley
- used by: none
- try: `cargo run --release -p game -- --arena great_wood` (name inferred); `./scripts/test-all.py -p sim --only wood`
