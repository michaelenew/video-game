# Creature components: the animals and monsters (slice 1, half A)

Format and rules: [README](README.md). Naming traps first: **"quarry" means two different animals** (the burrowing tail of the intro and the Underfall, `breed/quarry.rs`; and "the first quarry", the plated animal of the first hunt, `homes::is_first_quarry`, kind 65). **"Bred" creatures are not the eleven hand-built monsters.** **`quarry` is also a versus hill stage** (`arena/hills/`).

### pass-breaker-monster
- is: The huge burrowing tail monster: it stalks underground, fishes with a twitching tip, commits to a patch that breaks, then the whole forty-metre tail comes out fighting, with cracking plates. Worth a look for any boss that hides and ambushes.
- aka: the quarry, quarry tail, the tail, the burrower, the pass breaker, the predator, the big burrower, the root (its buried body), the tip, the lure, the bait, false quarry, the tail lure, `--quarry`, `--ambush`, `breed::quarry`, Tail
- kind: creature
- state: BUILT; live on the High Plane test field; the intro film is paused, not the creature. Its ground effect is OWED
- lives: `crates/sim/src/breed/quarry.rs`; `crates/sim/src/burrow.rs`; `crates/game/src/quarry.rs`; `crates/game/src/quarry/tip.rs`; `crates/hunt/src/quarry.rs`; `crates/sim/tests/quarry.rs`; `crates/sim/tests/quarry_ambush.rs`; [design](../../world/creatures/quarry/design.md); [live hunt page](../first-hour/quarry.md); [ground page](../first-hour/ground-break.md)
- needs: creature-generator, bred-creatures, burrow-surfacing, heave-plates, bred-moves-and-brain, hit-resolution, knockdown-fall, kit-reaver, replay-tape, hunt-bred-fights
- try: `./scripts/cargo.sh run --release -p game -- --ambush 24` (or `?ambush=24`; 1 to 40 m); `--quarry` for the lab; `./scripts/test-all.py -p sim --only quarry,quarry_ambush,quarry_burrow`

### first-hunt-animal
- is: The plated, frilled four-legged animal of the first hunt, with seven moves and one big charge. Worth a look as the model for a first real fight.
- aka: the first quarry, first quarry, kind 65, 33:5, FIRST_HUNT, `breed::first_hunt`, the plated quarry, the frilled animal, "somewhere between a dinosaur and a mantis" (the owner, 2026-12-27), the club tail animal, is_first_quarry (NOT the burrowing tail `pass-breaker-monster`)
- kind: creature
- state: BUILT; its skin is the only current one; other committed skins are stale
- lives: `crates/sim/src/breed/first_hunt.rs`; `crates/sim/src/breed/homes.rs`; `crates/sim/src/breed/world/contact.rs`; `crates/game/assets/bred/65.bred`; `crates/sim/tests/first_hunt.rs`; [first hunt page](../creatures/first-hunt.md); [calibration](../../world/creatures/generator/calibration.md)
- needs: creature-generator, bred-table, bred-moves-and-brain, bred-creatures, brood-coats, bred-homes-ecology
- try: `./scripts/cargo.sh run --release -p game -- --harrowgate --p1 reaver`; `./scripts/bake-bred.sh 65` (re-bakes its skin)

### first-hunt-young
- is: Three small grazers beside the first hunt's animal that part at its charge warning and scatter on a blow or nearby death, leaving no trophy. Could make any fight area feel alive.
- aka: the three small ones, grazers, FIRST_SMALL, the herd of the first hunt, the small ones, young
- kind: creature
- state: BUILT; a grazer falls to two sword chains
- lives: `crates/sim/src/breed/homes.rs`; `crates/sim/src/breed/world/flight.rs`; `crates/sim/tests/first_hunt.rs`; [first hunt page](../creatures/first-hunt.md)
- needs: first-hunt-animal, teacher-animal, bred-creatures
- try: `./scripts/test-all.py -p sim --only first_hunt`

### teacher-animal
- is: The cavern's teaching animal that trains dodging with one flash attack. Could teach any single skill.
- aka: the teacher, row 30, TEACHER, the dodge-teaching animal, teacher course, cavern teacher
- kind: creature
- state: BUILT; an earlier first-hunt branch is parked
- lives: `crates/sim/src/breed/homes.rs`; `crates/sim/tests/teacher.rs`; `crates/sim/tests/teacher_course.rs`; [first hunt page](../creatures/first-hunt.md); [dodge teacher proposal](../../world/creatures/dodge-teacher-proposal.md)
- needs: bred-table, bred-creatures
- try: `./scripts/test-all.py -p sim --only teacher,teacher_course`

### bred-kinds
- is: The stocked generated animals: the Underfall's 33 and the Great Wood's 31, with flesh on some, swarms and shelf herds. Worth a look for populating any place.
- aka: the 33 kinds, U07, the Underfall's animals, the Wood's animals, swarms, swarm_flow, herds on the Shelf, the run, bred animals, kinds, Motes, the Motes, B7 swarm, harmless eight, Strider (not built)
- kind: creature
- state: BUILT; ecology rates are guesses and the committed table is out of date with the search
- lives: `crates/sim/src/breed/bred.rs`; `crates/sim/src/breed/swarm.rs`; `crates/sim/src/breed/herd.rs`; `crates/sim/tests/swarm_flow.rs`; `crates/sim/tests/herd.rs`; [creatures page](../creatures.md); [motes page (no species; genome only)](../../world/creatures/motes.md); [the run](../../world/creatures/the-run.md); [harmless eight proposal](../../world/creatures/harmless-eight-proposal.md); [fuller bodies proposal](../../world/creatures/fuller-bodies-proposal.md); [opening density](../../world/creatures/opening.md); [species ids](../../world/creatures/ids.md); [web of the Underfall (never adopted)](../../world/creatures/web-underfall.md)
- needs: bred-table, bred-creatures
- try: `cargo run -p sim --bin breedcheck`

### morph-creature
- is: The companion that becomes what it is fed: unformed at first, each meal gives it form and changes it. Could support any pet or follower that grows.
- aka: morph, the unformed morph, Morph, the pet, the follower, the companion, morph_seat, appetite, the Recruit's creature, tend (the reader crate)
- kind: creature
- state: BUILT; the story leaves it unformed at the wreck until the Recruit offers a hand
- lives: `crates/sim/src/breed/morph.rs`; `crates/sim/src/morph_seat.rs`; `crates/sim/src/appetite.rs`; `crates/sim/tests/morph.rs`; `crates/sim/tests/morph_seat.rs`; `crates/sim/tests/morph_meal.rs`; [exploration 0022](../../design/exploration/0022_crossbreeding.md); [morph-z](../../world/systems/morph-z.md); [brief 02 morph evolution](../../world/systems/brief-02-morph-evolution.md); [cut X](../../world/systems/morph-x.md); [cut Y](../../world/systems/morph-y.md); [cut H](../../world/systems/morph-h.md); [cut M](../../world/systems/morph-m.md); [cut N (--morph)](../../world/systems/morph-n.md); [bytes plan](../../world/systems/bytes-plan-morph.md)
- needs: creature-generator, world-snapshot, novice-recruit-kit, egg-and-trophies
- try: `./scripts/cargo.sh run --release -p game -- --morph`

### hand-built-monsters
- is: The eleven hunted monsters written by hand, with shared body, moves, mind, riding and climbing machinery. Worth a look for monster patterns.
- aka: species, the eleven hunts, the valley's creatures, Ridgeback, the cast, monsters, monster.rs, sim::species, hand-made monsters, the old hunts, bestiary, the ten creatures after the Ridgeback, broodmother, siegeshell, veilstalker, mireback, sandmaw, hornback, species ids, SpeciesId
- kind: creature
- state: BUILT; valley content, proof of mechanics, not new-world content
- lives: `crates/sim/src/species/mod.rs`; `crates/sim/src/monster.rs`; `crates/sim/src/beast.rs`; `crates/sim/src/pursuit.rs`; `crates/sim/src/temper.rs`; [hand-built page](../creatures/hand-built.md); [monster design](../../design/monster-design.md); [monsters](../../design/monsters.md); [species](../../design/species.md); [bestiary](../../design/bestiary.md); [review guide](../../design/review.md); [broodmother](../../design/creatures/broodmother.md); [galewing](../../design/creatures/galewing.md); [gnawers](../../design/creatures/gnawers.md); [hornback](../../design/creatures/hornback.md); [mantis](../../design/creatures/mantis.md); [mireback](../../design/creatures/mireback.md); [sandmaw](../../design/creatures/sandmaw.md); [siegeshell](../../design/creatures/siegeshell.md); [the pair](../../design/creatures/the-pair.md); [veilstalker](../../design/creatures/veilstalker.md); [plan broodmother](../../design/plans/broodmother.md); [plan galewing](../../design/plans/galewing.md); [plan gnawers](../../design/plans/gnawers.md); [plan hornback](../../design/plans/hornback.md); [plan mantis](../../design/plans/mantis.md); [plan mireback](../../design/plans/mireback.md); [plan sandmaw](../../design/plans/sandmaw.md); [plan siegeshell](../../design/plans/siegeshell.md); [plan the pair](../../design/plans/the-pair.md); [plan veilstalker](../../design/plans/veilstalker.md); [plan polish fights](../../design/plans/polish-fights.md); [opening blockout (old, the Warden)](../../design/opening.md); [species ids](../../world/creatures/ids.md)
- needs: hit-resolution, terrain-queries, critters-and-packs, floor-signs-telegraphs, creature-climb, floor-hazards, hunt-lore-room, noise-ring, perception-filter, defended-objectives
- try: `cargo run -p sim --bin beastcheck`; `--hunt <name>` in the game

### brackenmaw
- is: The Underfall's ambush hunter: it takes a Lakestilt and leaves a hurt trail. Could anchor an ambush encounter.
- aka: Brackenmaw, hound family, take.rs, the hurt Brackenmaw's trail
- kind: creature
- state: BUILT; place in the new first hour unverified
- lives: `crates/sim/src/species/brackenmaw/`; `crates/sim/src/family/`; `crates/sim/tests/brackenmaw.rs`; `crates/game/src/brackenmaw.rs`; [hand-built page](../creatures/hand-built.md); [page](../../world/creatures/brackenmaw.md); [after the hunt (proposal)](../../world/creatures/after-the-hunt.md)
- needs: hand-built-monsters, lakestilts, wader-poses
- try: `./scripts/test-all.py -p sim --only brackenmaw`

### lakestilts
- is: The wading herd on the Underfall's lake. Could populate any shallow water.
- aka: Lakestilts, waders, the wading herd, the lake herd
- kind: creature
- state: BUILT; in play unverified
- lives: `crates/sim/src/species/lakestilts/`; `crates/sim/src/family/`; `crates/sim/tests/lakestilts.rs`; `crates/game/src/waders.rs`; [page](../../world/creatures/lakestilts.md); [the lake scene (history)](../../world/creatures/scene-lake.md); [animal look and motion standard](../../world/playbook/animal-look-and-motion.md)
- needs: hand-built-monsters, wader-poses, critters-and-packs, brackenmaw, aiming
- try: `./scripts/test-all.py -p sim --only lakestilts`

### critters-and-packs
- is: Tiny creatures and one shared brain for a pack, plus far animals kept outside the game state. Could fill any world with cheap wildlife.
- aka: critters, critter.rs, pack.rs, packs, the Meadow, meadow.rs, gnawers, far animals, mites
- kind: creature
- state: BUILT
- lives: `crates/sim/src/critter.rs`; `crates/sim/src/pack.rs`; `crates/sim/src/meadow.rs`; `crates/sim/tests/critters.rs`; `crates/sim/tests/meadow.rs`; [critters design](../../design/critters.md); [exploration 0039](../../design/exploration/0039_many_lives.md)
- needs: terrain-queries, world-snapshot
- try: `cargo run -p sim --bin critcheck`

### water-beast
- is: A finned beast in the Underfall's water meant to make the crossing threatening. Not built; perhaps a tuned generated kind.
- aka: the fin beast, armoured swimmer, beast in the lake, the water threat, lake beast (`maw_swims.rs` tests the Brackenmaw swimming: that is not this)
- kind: creature
- state: OWED; asked for by the first-hour threat work
- lives: OWED: none yet; nearest code is the water rules `crates/sim/src/water.rs` and the bred pool `crates/sim/src/breed/world.rs`
- needs: bred-creatures, creature-generator, water-rules (design: the fin beast is to swim and be shot by the water rules; docs/world/water-bodies/README.md)
- try: (nothing yet)
