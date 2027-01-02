# Components: places

Each entry has its own state. A place is listed here whoever first needed it; a paused scene that was filmed in it says nothing about the place.

### underfall
- is: The whole Underfall map: a roofed pit with two holes to the sky, a lake, the great fall to climb and the bowl 190 m up on its roof. Worth a look as the model for a vertical level.
- aka: the pit, the roofed pit, the basin, the Lip map, the fall, Underfall map, `--underfall`
- kind: place
- state: BUILT; the newest climb layout is unverified for blind walkers
- lives: `crates/sim/src/underfall/mod.rs`; `crates/sim/src/underfall/layout.rs`; [underfall page](../places/underfall.md); [underfall lessons](../places/underfall-lessons.md); [status log](../../world/status/underfall.md); [underfall sections](../../world/underfall-sections.md); [underfall story proposals (never chosen)](../../world/underfall-story.md); [world backlog](../../world/backlog.md)
- needs: atlas-plan, terrain-asks-rule, underfall-growth-table, brackenmaw, lakestilts (design: puts the Lakestilts on the rim; docs/world/creatures/notes/lakestilts-underfall.md), look-underfall-ground, bred-creatures, bred-homes-ecology
- try: `cargo run --release -p game -- --underfall --novice`; tests `crates/sim/tests/underfall.rs`, `no_traps.rs`

### underfall-wake-ledge
- is: The Lip: the rock block the player wakes on 45 m over the plain, with its broken edge, terraces and the heaps back up. Could open any game.
- aka: the Lip, the balcony, the wake ledge, the wake spur, the spur, the landing, the terraces, the start
- kind: place
- state: BUILT
- lives: `crates/sim/src/underfall/lip.rs`; `crates/sim/src/underfall/ledge.rs`; `crates/sim/src/underfall/debris.rs`; `crates/sim/src/underfall/scramble.rs`; `crates/sim/tests/underfall_wake.rs`; [underfall page](../places/underfall.md); [lip round](../../world/lip/brief.md); [stem round](../../world/stem/collar.md); [col6 round](../../world/col6/README.md)
- needs: none
- try: `./scripts/test-all.py -p sim --only lip,underfall_wake`

### underfall-wreck-site
- is: The caravan's wagon on its side, a trail of broken crates toward the fall and a dying hunter who gives the waking orders. Could teach through a found scene.
- aka: the wreck, the wagon, the caravan, the hulk, the cart trail, Maren's line, waking orders, the wreck site
- kind: place
- state: BUILT; whether the gold maul catches the eye unprompted is owed a walk
- lives: `crates/sim/src/underfall/wreck.rs`; `crates/sim/src/underfall/cart_trail.rs`; `crates/sim/src/underfall/orders.rs`; `crates/sim/src/wreck.rs`; `crates/sim/tests/underfall_orders.rs`; [waking orders](../first-hour.md#waking-orders); [wreck8 round](../../world/wreck8/README.md)
- needs: underfall-wake-ledge
- try: `./scripts/test-all.py -p sim --only underfall_orders`; `cargo run --release -p game -- --underfall --novice`

### underfall-lake-crossing
- is: The basin's lake and shores on the main way to the fall: land bridges, floating islands, wading and swimming water and the herd's signs. Could host water fights.
- aka: the lake, the water, the crossing, the basin, the plain, the east bank, the shore, the ford, the den
- kind: place
- state: PARTLY; land and water built; creatures in the water and a tough root guard are OWED
- lives: `crates/sim/src/underfall/crossing.rs`; `crates/sim/src/underfall/cover.rs`; `crates/sim/src/underfall/signs.rs`; `crates/sim/src/underfall/trail.rs`; `crates/sim/src/water.rs`; `crates/sim/tests/underfall_water.rs`; [crossing fights](../places/underfall-exchange.md); [land9 round](../../world/land9/README.md); [water10 round](../../world/water10/README.md); [climbout24 round](../../world/climbout24/README.md); [swimeye24 round](../../world/swimeye24/README.md)
- needs: underfall, terrain-asks-rule, water-rules
- try: `cargo run --release -p hunt --example underfall_exchange -- 7 step den.replay`; `./scripts/test-all.py -p sim --only underfall_water`

### underfall-west-bank
- is: The dry west side of the basin where the pit's ground heaves twice and splits under the recruit. Could stage a ground-breaking set piece.
- aka: the west way, the west bank, the bank, the back below the basin
- kind: place
- state: PARTLY; land built; what a normal climb that misses the second heave sees is unchecked
- lives: `crates/sim/tests/underfall_west.rs`; `crates/sim/tests/underfall_pit.rs`; `crates/sim/src/heave/pit.rs`
- needs: underfall-lake-crossing, heave-plates
- try: `./scripts/test-all.py -p sim --only underfall_west,underfall_pit`

### underfall-pit-roof
- is: The pit's roof and light: two holes, a torn rent, ribs, cracks, folds and crystals that light the rest. Could shape any cave ceiling.
- aka: the roof, the lid, the rent, crystals, the two holes, geology, the roof table
- kind: place
- state: BUILT; the owner's view of the new roof is unrecorded
- lives: `crates/sim/src/underfall/roof.rs`; `crates/sim/src/underfall/rent.rs`; `crates/sim/src/underfall/geology.rs`; `crates/sim/src/underfall/crystals.rs`; `crates/sim/tests/roof.rs`; [underfall page](../places/underfall.md); [roof round](../../world/roof/README.md); [roof21 round](../../world/roof21/README.md); [wall round](../../world/wall/README.md); [light12 round](../../world/light12/README.md); [col6 round](../../world/col6/README.md)
- via: crystals, rent, roof
- needs: underfall, forms-drawn
- try: `cargo run --release -p sim --example roof_table`; `./scripts/test-all.py -p sim --only roof,rent`

### underfall-climb
- is: The way up the great fall: magicked stones by rule, then a one-minute stone-to-light version with rests, rising slabs and catch lights. Worth a look for a timed climb.
- aka: the climb, the fall, the waterfall climb, the seam, the course (underfall/course.rs, not the jump courses), the stones, rests and slabs, the great fall, spray, perch, crag
- kind: place
- state: PARTLY; built but the owner found it trivial and blind walkers mostly cannot do the long version
- lives: `crates/sim/src/underfall/course.rs`; `crates/sim/src/underfall/seam.rs`; `crates/sim/src/catch.rs`; `crates/sim/src/underfall/spray.rs`; `crates/sim/src/underfall/perch.rs`; `crates/sim/src/underfall/crag.rs`; `crates/sim/tests/underfall_way.rs`; [first-hour length](../intent/first-hour-length.md); [climb22 round](../../world/climb22/README.md); [climb24 round](../../world/climb24/README.md); [climb25 round](../../world/climb25/README.md); [climb26 round](../../world/climb26/README.md); [climb27 round](../../world/climb27/README.md); [climb28 round](../../world/climb28/README.md); [climb29 round](../../world/climb29/README.md); [offer29 round](../../world/offer29/README.md); [offer30 round](../../world/offer30/README.md); [coil14 round](../../world/coil14/README.md); [ledges21 round](../../world/ledges21/README.md); [line11 round](../../world/line11/README.md); [line13 round](../../world/line13/README.md); [sides12 round](../../world/sides12/README.md); [foot10 round](../../world/foot10/README.md); [foot11 round](../../world/foot11/README.md); [course8 round](../../world/course8/README.md); [course9 round](../../world/course9/README.md); [crag4 round](../../world/crag4/README.md); [crag5 round](../../world/crag5/README.md); [crag6 round](../../world/crag6/README.md); [up4 round](../../world/up4/README.md); [mound6 round](../../world/mound6/README.md); [perch15 round](../../world/perch15/README.md); [stops6 round](../../world/stops6/README.md); [stops7 round](../../world/stops7/README.md); [stones12 round](../../world/stones12/README.md); [hill27 round](../../world/hill27/README.md); [hill18 round](../../world/hill18/README.md); [hill20 round](../../world/hill20/README.md); [upper16 round](../../world/upper16/foot.md)
- needs: underfall-pit-roof
- try: `./scripts/test-all.py -p sim --only underfall_way,underfall_seam,underfall_course`; `cargo run -p view --example camcheck -- underfall "x,z,from; ..."`

### underfall-tree-root
- is: The giant trunk and roots, spiral-branch trees and coral pods that let a Recruit glide: an optional high route to the fall's foot. Could be a risk-reward route.
- aka: the trunk, the giant root, the pods, coral pod, the living shaft, tree columns, the root route, trunk25
- kind: place
- state: BUILT; root walls look climbable but are not, and letting go of pod A over the trunk's side can kill
- lives: `crates/sim/src/underfall/root.rs`; `crates/sim/src/underfall/columns.rs`; `crates/sim/tests/underfall_root.rs`; `crates/sim/tests/underfall_trunks.rs`; [trunk25](../../world/trunk25/README.md); [trunk26 round](../../world/trunk26/README.md); [root24 round](../../world/root24/README.md); [steps15 round](../../world/steps15/README.md); [trees4 round](../../world/trees4/README.md); [trees5 round](../../world/trees5/README.md)
- needs: 
- try: `./scripts/test-all.py -p sim --only underfall_root,underfall_trunks`; `crates/sim/tests/glide.rs`

### underfall-summit
- is: The top of the climb: a lid of rounded rock by the fall's hole where the way up reaches the bowl's grass. Could mark arrival.
- aka: the top of the climb, the summit, the lid's top, the exit, the climb-out
- kind: place
- state: BUILT
- lives: `crates/sim/src/underfall/summit.rs`; `crates/sim/tests/underfall_summit.rs`; [what the top of the climb gives](../../world/systems/top-reward.md); [top13 round](../../world/top13/README.md); [top14 round](../../world/top14/README.md)
- via: summit
- needs: underfall-climb
- try: `./scripts/test-all.py -p sim --only underfall_summit`

### underfall-summit-camp
- is: The relief party's camp at the top: a captain and five hunters round a fire; X at the captain takes the Recruit to Harrowgate. Could stage a handover.
- aka: the captain, the five hunters, the summit exchange, the class choice (superseded), the column (the hunters' column), relief party, the summit camp
- kind: place
- state: BUILT; the old class choice here is superseded by the first hunt earning the class
- lives: `crates/sim/src/underfall/camp.rs`; `crates/sim/src/wreck.rs`; `crates/sim/tests/underfall_camp.rs`; [finding training](../first-hour.md#finding-training-and-returning-proof)
- via: underfall::camp
- needs: underfall-summit
- try: `./scripts/test-all.py -p sim --only underfall_camp`; `cargo run --release -p tell -- first-hour`

### underfall-bowl
- is: The walled bowl on the Underfall's roof 190 m up: ridges, river, saddle, the cart's lane and camp point, where the opening attack and ambush happen. Could host any open-air fight.
- aka: the upper bowl, the bowl over the pit, bowl30, bowl32, bowl33, the High Plane rehearsal (older, different), past_the_edge ring, the bowl
- kind: place
- state: BUILT; open faults are a flat west floor, a black south-west underside and bones reading as grey posts
- lives: `crates/sim/src/underfall/bowl.rs`; `crates/sim/src/underfall/bowl/failure.rs`; `crates/sim/src/edge.rs`; `crates/sim/tests/bowl.rs`; [bowl33](../../world/bowl33/README.md); [underfall page](../places/underfall.md); [bowl30 round](../../world/bowl30/README.md); [bowl32 round](../../world/bowl32/README.md)
- needs: underfall, atlas-plan, land-drawn, underfall-pit-roof
- try: `cargo run --release -p game -- --ambush 24`; `./scripts/test-all.py -p sim --only bowl,bowl_edge,bowl_walk`

### shelf
- is: The tier on the Underfall's lid west and north of the climb's exit: mountain, peg and stair, lures and nine animals. A parked side area.
- aka: the Shelf, the lid's stuff, shelf-r1, shelf-r2, the peg; NOT `arena/shelves.rs` (a valley reach)
- kind: place
- state: PAUSED; partly overtaken by the bowl, and a later plan reuses the name
- lives: `crates/sim/src/shelf/mod.rs`; `crates/sim/tests/shelf.rs`; [status](../../world/status/shelf.md); [camp-shelf plan](../../design/plans/camp-shelf.md); [shelf-s0 round](../../world/shelf-s0/README.md); [shelf-r1 round](../../world/shelf-r1/brief.md); [shelf-r2 round](../../world/shelf-r2/brief.md); [shelf-r3 round](../../world/shelf-r3/results.md); [shelf-r4 round](../../world/shelf-r4/brief.md)
- needs: underfall, atlas-plan
- try: `./scripts/test-all.py -p sim --only shelf,shelf_run`

### harrowgate
- is: The hunters' camp under Harrowgate's huge wall as its own map: shut gate, camp, training yard, stream, wooded ridges and the road west to the hunt. Could be the game's home base.
- aka: the camp, the hunters' camp, Harrowgate, harrow, the camp under the wall, the city wall, the forecourt, `--harrowgate`
- kind: place
- state: BUILT; the Span, shelf courses and trainees are not built
- lives: `crates/sim/src/harrow/mod.rs`; `crates/sim/src/harrow/wall.rs`; `crates/sim/src/harrow/fence.rs`; `crates/sim/src/harrow/trees.rs`; `crates/sim/tests/harrow.rs`; [plan](../../world/first-hour/harrow/README.md); [camp before the hunt](../../design/plans/camp-before-the-hunt.md)
- needs: atlas-plan, terrain-asks-rule, land-drawn, place-standards-rule (design: a new place meets L1-L13 M1-M6 D1-D7; docs/design/delivery.md)
- try: `cargo run --release -p game -- --harrowgate --p1 reaver`; `./scripts/test-all.py -p sim --only harrow`

### harrowgate-camp
- is: The camp's fire, tents and five hunters in a ring where the first hunt's plate is handed over and the class is earned. Could stage any rite of passage.
- aka: the camp fire, the hunters, camp hunters, the five hunters, the proof, the plate, the notch spot, the bonfire
- kind: place
- state: BUILT; a human walk of the camp is owed
- lives: `crates/sim/src/harrow/camp.rs`; `crates/sim/src/harrow/proof.rs`; `crates/sim/src/harrow/start.rs`; `crates/sim/src/fire.rs`; `crates/sim/tests/harrow_proof.rs`; `crates/sim/tests/camp_fire.rs`
- via: camp
- needs: harrowgate
- try: `./scripts/test-all.py -p sim --only harrow_proof,camp_fire`; `cargo run --release -p tell -- journey champion`

### harrowgate-training-yard
- is: The 60 by 30 m yard at the camp's middle where timed challenge courses run, with teacher, board, fence and markers. Could host any training.
- aka: the yard, the teacher, the training captain, the board, the course yard, `arena/yard.rs`, the ring (NOT `arena/ring.rs`, Hearth's PvP yard)
- kind: place
- state: BUILT; the teacher offers lessons only to classes with courses
- lives: `crates/sim/src/arena/yard.rs`; `crates/sim/src/harrow/fence.rs`; `crates/sim/tests/teacher_course.rs`; [courses](../first-hour/courses.md)
- needs: harrowgate, challenge-course-tables, look-targets, look-camp-and-party
- try: `./scripts/test-all.py -p sim --only teacher_course`; `cargo run --release -p game -- --course trial`

### harrowgate-west-road
- is: The road from the camp's bend west over the saddle to the first hunt's meadow, with pasture, stream and fall, where the lit way runs. Could be any guided route.
- aka: the road out of Harrowgate, the hunt road, the saddle, the meadow, the pasture, the western pasture, the west road
- kind: place
- state: BUILT; a steep bank once blocked the walk home and is fixed
- lives: `crates/sim/src/harrow/land.rs`; `crates/sim/src/harrow/way.rs`; `crates/sim/tests/harrow_way.rs`; [pasture](../first-hour/pasture.md)
- via: land
- needs: harrowgate, first-hunt-rules
- try: `./scripts/test-all.py -p sim --only harrow,harrow_way`

### harrowgate-east-rise
- is: The arrival point: the Recruit comes onto the eastern rise facing west and walks a through road past the camp to the hunt road. Could open a hub by showing what is not yet possible.
- aka: the east arrival, east rise, the through road, `land::EAST`, ARRIVAL, the first crossing's view
- kind: place
- state: BUILT; trees are kept off its sight line
- lives: `crates/sim/src/harrow/land.rs`; `crates/sim/src/harrow/mod.rs`; [plan section 7](../../design/plans/camp-before-the-hunt.md)
- needs: harrowgate
- try: `cargo run --release -p sim --example camp_plan -- walk` (inferred from the plan's text)

### valley
- is: Hearth, the reaches, Great Wood, Needle, High Plane, Deep and ranges: about 41 places and 16 doorways on one map. Worth a look only to pick parts from.
- aka: the valley, Hearth, the town, Explore (front-screen menu), the reaches, the Sleeper mountain, the ring (PvP yard), the older opening
- kind: place
- state: SCRAP; still ships under Explore; the owner said pick it apart for parts
- lives: `crates/sim/src/valley.rs`; `crates/sim/src/valley/layout.rs`; `crates/sim/src/arena/hearth.rs`; `crates/sim/tests/valley.rs`; [valley design](../../design/valley.md); [valley and arenas](../places/valley-and-arenas.md); [0006 valley exploration](../../design/exploration/0006_valley.md)
- needs: atlas-plan, land-drawn, valley-marks-drawn, town-drawn, terrain-asks-rule
- try: `cargo run --release -p game` then Explore; `./scripts/test-all.py -p sim --only valley`

### great-wood
- is: A grove of giant trees south of Hearth, the valley's playground. Its tree growing is reusable elsewhere.
- aka: the Wood, wood arena, grown trees, the valley's wood
- kind: place
- state: SCRAP as a base; the tree growing is BUILT and reusable
- lives: `crates/sim/src/arena/wood.rs`; `crates/sim/src/valley/trees.rs`; [0019](../../design/exploration/0019_spire_wood_and_the_deep.md)
- needs: valley, plants-drawn
- try: `cargo run --release -p game -- --arena great_wood` (name inferred); `./scripts/test-all.py -p sim --only wood`
