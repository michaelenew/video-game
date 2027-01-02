# Creature components: the animals and monsters (slice 1, half A)

Format and rules: [README](README.md). Naming traps first: **"quarry" means two different animals** (the burrowing tail of the intro and the Underfall, `breed/quarry.rs`; and "the first quarry", the plated animal of the first hunt, `homes::is_first_quarry`, kind 65). **"Bred" creatures are not the eleven hand-built monsters.** **`quarry` is also a versus hill stage** (`arena/hills/`).

### pass-breaker-monster
- is: the burrowing tail: the last forty metres of one huge burrower, up out of the ground and fighting; a body of the generator's (limbless, plated) lying along a curve, with its hide as fourteen plates that crack, open and come off; stalks underground, fishes with a twitching tip, commits to a patch of ground that breaks, then the whole tail comes out; one record in the bred pool
- aka: the quarry, quarry tail, the tail, the burrower, the pass breaker, the predator, the big burrower, the root (its buried body), the tip, the lure, the bait, false quarry, the tail lure, `--quarry`, `--ambush`, `breed::quarry`, Tail
- kind: creature
- state: BUILT (last changed 2026-12-31): a live ambush on the High Plane test field (`--ambush 24`) and recorded fights (the intro). The creature page's own phrase "PAUSED with the intro" (code map, breed.md) is stale for the live hunt; the intro film is paused, not the creature. What it does to the ground there is OWED: the drawn swell is the wrong thing, plates are the owner's ask (2027-01-02). The campaign's return encounter is open (creatures.md)
- lives: `crates/sim/src/breed/quarry.rs`; `crates/sim/src/burrow.rs`; `crates/game/src/quarry.rs`; `crates/game/src/quarry/tip.rs`; `crates/hunt/src/quarry.rs`; `crates/sim/tests/quarry.rs`; `crates/sim/tests/quarry_ambush.rs`; [design](../../world/creatures/quarry/design.md); [live hunt page](../first-hour/quarry.md); [ground page](../first-hour/ground-break.md)
- needs: creature-generator, bred-creatures, burrow-surfacing, heave-plates, bred-moves-and-brain
- used by: intro-crew-script, intro-cutscene (conceptual: the film stages its own version, it does not read this), harpoon-irons, heave-bowl-failure, pass-breaker-drawn, pass-breaker-gameplay, underfall-threat
- try: `./scripts/cargo.sh run --release -p game -- --ambush 24` (or `?ambush=24`; 1 to 40 m); `--quarry` for the lab; `./scripts/test-all.py -p sim --only quarry,quarry_ambush,quarry_burrow`

### first-hunt-animal
- is: the plated, frilled, four-legged animal of the first hunt: kind 65, generator seed 33:5 at 5 m with the flesh gene on, with its genes' seven moves plus one big committed charge, its own baked grown skin
- aka: the first quarry, first quarry, kind 65, 33:5, FIRST_HUNT, `breed::first_hunt`, the plated quarry, the frilled animal, "somewhere between a dinosaur and a mantis" (the owner, 2026-12-27), the club tail animal, is_first_quarry (NOT the burrowing tail `pass-breaker-monster`)
- kind: creature
- state: BUILT (last changed 2026-12-31 for the genome file; rules 2027-01-02). Eyes made not dark so it sees a fighter in daylight. Its grown skin is `crates/game/assets/bred/65.bred`; the other nine committed skins are stale and left alone
- lives: `crates/sim/src/breed/first_hunt.rs`; `crates/sim/src/breed/homes.rs`; `crates/sim/src/breed/world/contact.rs`; `crates/game/assets/bred/65.bred`; `crates/sim/tests/first_hunt.rs`; [first hunt page](../creatures/first-hunt.md); [calibration](../../world/creatures/generator/calibration.md)
- needs: creature-generator, bred-table, bred-moves-and-brain, bred-creatures
- used by: first-hunt-rules, first-hunt-young, creature-skins, first-hunt-pose, fight-sheet
- try: `./scripts/cargo.sh run --release -p game -- --harrowgate --p1 reaver`; `./scripts/bake-bred.sh 65` (re-bakes its skin)

### first-hunt-young
- is: the three small grazers beside the first hunt's animal (kinds 66 to 68, `FIRST_SMALL`): the cavern teacher's body without its attacks; they part at the charge warning and scatter at a blow, a nearby death or a hunter in reach, watch from safety, leave no plate or trophy
- aka: the three small ones, grazers, FIRST_SMALL, the herd of the first hunt, the small ones, young
- kind: creature
- state: BUILT (homes.rs last changed 2026-12-31); a grazer falls to two sword chains
- lives: `crates/sim/src/breed/homes.rs`; `crates/sim/src/breed/world/flight.rs`; `crates/sim/tests/first_hunt.rs`; [first hunt page](../creatures/first-hunt.md)
- needs: first-hunt-animal, teacher-animal, bred-creatures
- used by: first-hunt-rules
- try: `./scripts/test-all.py -p sim --only first_hunt`

### teacher-animal
- is: the cavern teacher (row 30): the animal that teaches dodging, one flash only; its body is the grazers' and its Recruit-scale is used only for it
- aka: the teacher, row 30, TEACHER, the dodge-teaching animal, teacher course, cavern teacher
- kind: creature
- state: BUILT 2026-12-24 (creatures.md); its earlier "first hunt" branch (`claude/world-creatures`) is parked (2026-12-26)
- lives: `crates/sim/src/breed/homes.rs`; `crates/sim/tests/teacher.rs`; `crates/sim/tests/teacher_course.rs`; [first hunt page](../creatures/first-hunt.md); [dodge teacher proposal](../../world/creatures/dodge-teacher-proposal.md)
- needs: bred-table, bred-creatures
- used by: first-hunt-young
- try: `./scripts/test-all.py -p sim --only teacher,teacher_course`

### bred-kinds
- is: the stocked kinds of generated animals: the Underfall's 33, the Great Wood's 31, with flesh on 24 rows, grown skins for ten (rows 3, 4, 7, 17, 24, 25, 26, 29, 31 and 65), swarms, a scavenging swarm and the Shelf herds
- aka: the 33 kinds, U07, the Underfall's animals, the Wood's animals, swarms, swarm_flow, herds on the Shelf, the run, bred animals, kinds, Motes, the Motes, B7 swarm, harmless eight, Strider (not built)
- kind: creature
- state: BUILT (ecology rates are guesses); the committed table is out of date with the search (see `bred-table`)
- lives: `crates/sim/src/breed/bred.rs`; `crates/sim/src/breed/swarm.rs`; `crates/sim/src/breed/herd.rs`; `crates/sim/tests/swarm_flow.rs`; `crates/sim/tests/herd.rs`; [creatures page](../creatures.md); [motes page (no species; genome only)](../../world/creatures/motes.md); [the run](../../world/creatures/the-run.md); [harmless eight proposal](../../world/creatures/harmless-eight-proposal.md); [fuller bodies proposal](../../world/creatures/fuller-bodies-proposal.md); [opening density](../../world/creatures/opening.md); [species ids](../../world/creatures/ids.md); [web of the Underfall (never adopted)](../../world/creatures/web-underfall.md)
- needs: bred-table, bred-homes-ecology, bred-creatures
- used by: underfall, creature-skins, creature-boxes-drawn, health-bars
- try: `cargo run -p sim --bin breedcheck`

### morph-creature
- is: the companion that becomes what it is fed: unformed in the wreck, its first meal gives it form and each part changes it; kept in the snapshot a seat each; appetite says when it eats and what a meal lends
- aka: morph, the unformed morph, Morph, the pet, the follower, the companion, morph_seat, appetite, the Recruit's creature, tend (the reader crate)
- kind: creature
- state: BUILT (morph.rs last changed 2026-12-31); the Story leaves an unformed creature at the wreck until the Recruit offers a hand (owner, 2026-12-29). Older "starting follower" descriptions are superseded
- lives: `crates/sim/src/breed/morph.rs`; `crates/sim/src/morph_seat.rs`; `crates/sim/src/appetite.rs`; `crates/sim/tests/morph.rs`; `crates/sim/tests/morph_seat.rs`; `crates/sim/tests/morph_meal.rs`; [exploration 0022](../../design/exploration/0022_crossbreeding.md); [morph-z](../../world/systems/morph-z.md); [brief 02 morph evolution](../../world/systems/brief-02-morph-evolution.md); [cut X](../../world/systems/morph-x.md); [cut Y](../../world/systems/morph-y.md); [cut H](../../world/systems/morph-h.md); [cut M](../../world/systems/morph-m.md); [cut N (--morph)](../../world/systems/morph-n.md); [bytes plan](../../world/systems/bytes-plan-morph.md)
- needs: creature-generator, world-snapshot, novice-recruit-kit
- used by: class-advancement
- try: `./scripts/cargo.sh run --release -p game -- --morph`

### hand-built-monsters
- is: the eleven hunted monsters written by hand as species tables (Ridgeback, Gnawers, Hornback, Mireback, Sandmaw, Pair, Broodmother, Veilstalker, Mantis, Galewing, Siegeshell), plus the dev pack, sentinel and the old opening's Warden, with the shared machinery (body, moves, mind, riding, climb)
- aka: species, the eleven hunts, the valley's creatures, Ridgeback, the cast, monsters, monster.rs, sim::species, hand-made monsters, the old hunts, bestiary, the ten creatures after the Ridgeback, broodmother, siegeshell, veilstalker, mireback, sandmaw, hornback, species ids, SpeciesId
- kind: creature
- state: BUILT; the owner's rule: valley content, proof of mechanics, not the new world's content (lead brief). Each is built to monster-design M1 to M6
- lives: `crates/sim/src/species/mod.rs`; `crates/sim/src/monster.rs`; `crates/sim/src/beast.rs`; `crates/sim/src/pursuit.rs`; `crates/sim/src/temper.rs`; [hand-built page](../creatures/hand-built.md); [monster design](../../design/monster-design.md); [monsters](../../design/monsters.md); [species](../../design/species.md); [bestiary](../../design/bestiary.md); [review guide](../../design/review.md); [broodmother](../../design/creatures/broodmother.md); [galewing](../../design/creatures/galewing.md); [gnawers](../../design/creatures/gnawers.md); [hornback](../../design/creatures/hornback.md); [mantis](../../design/creatures/mantis.md); [mireback](../../design/creatures/mireback.md); [sandmaw](../../design/creatures/sandmaw.md); [siegeshell](../../design/creatures/siegeshell.md); [the pair](../../design/creatures/the-pair.md); [veilstalker](../../design/creatures/veilstalker.md); [plan broodmother](../../design/plans/broodmother.md); [plan galewing](../../design/plans/galewing.md); [plan gnawers](../../design/plans/gnawers.md); [plan hornback](../../design/plans/hornback.md); [plan mantis](../../design/plans/mantis.md); [plan mireback](../../design/plans/mireback.md); [plan sandmaw](../../design/plans/sandmaw.md); [plan siegeshell](../../design/plans/siegeshell.md); [plan the pair](../../design/plans/the-pair.md); [plan veilstalker](../../design/plans/veilstalker.md); [plan polish fights](../../design/plans/polish-fights.md); [opening blockout (old, the Warden)](../../design/opening.md); [species ids](../../world/creatures/ids.md)
- needs: move-tables, hit-resolution, terrain-queries
- used by: brackenmaw (shares machinery), lakestilts, arenas-and-dev-rooms
- try: `cargo run -p sim --bin beastcheck`; `--hunt <name>` in the game

### brackenmaw
- is: the Underfall's ambush hunter (a cut of the hound family skeleton), with its taking of a Lakestilt and its hurt trail
- aka: Brackenmaw, hound family, take.rs, the hurt Brackenmaw's trail
- kind: creature
- state: BUILT (code map); its place in the new first hour: state not verified
- lives: `crates/sim/src/species/brackenmaw/`; `crates/sim/src/family/`; `crates/sim/tests/brackenmaw.rs`; `crates/game/src/brackenmaw.rs`; [hand-built page](../creatures/hand-built.md); [page](../../world/creatures/brackenmaw.md); [after the hunt (proposal)](../../world/creatures/after-the-hunt.md)
- needs: hand-built-monsters, lakestilts
- used by: underfall
- try: `./scripts/test-all.py -p sim --only brackenmaw`

### lakestilts
- is: the wading herd on the Underfall's lake, drawn from the wader cut of the family skeleton
- aka: Lakestilts, waders, the wading herd, the lake herd
- kind: creature
- state: BUILT (code map); state in play not verified
- lives: `crates/sim/src/species/lakestilts/`; `crates/sim/src/family/`; `crates/sim/tests/lakestilts.rs`; `crates/game/src/waders.rs`; [page](../../world/creatures/lakestilts.md); [the lake scene (history)](../../world/creatures/scene-lake.md); [animal look and motion standard](../../world/playbook/animal-look-and-motion.md)
- needs: hand-built-monsters
- used by: brackenmaw, underfall
- try: `./scripts/test-all.py -p sim --only lakestilts`

### critters-and-packs
- is: small bodies (48 bytes each, `MAX_CRITTERS`) and one brain for a pack, plus the meadow's far animals kept as small records outside the snapshot
- aka: critters, critter.rs, pack.rs, packs, the Meadow, meadow.rs, gnawers, far animals, mites
- kind: creature
- state: BUILT (code map; critters.md design)
- lives: `crates/sim/src/critter.rs`; `crates/sim/src/pack.rs`; `crates/sim/src/meadow.rs`; `crates/sim/tests/critters.rs`; `crates/sim/tests/meadow.rs`; [critters design](../../design/critters.md); [exploration 0039](../../design/exploration/0039_many_lives.md)
- needs: terrain-queries, world-snapshot
- used by: hand-built-monsters (Gnawers), first-hunt-rules (aim reaches critters / inferred), eye-draws-things
- try: `cargo run -p sim --bin critcheck`

### water-beast
- is: a beast in the Underfall's water (with fins, not the virus look) to make the crossing threatening; asked for by the first-hour threat stream and not built
- aka: the fin beast, armoured swimmer, beast in the lake, the water threat, lake beast (`maw_swims.rs` tests the Brackenmaw swimming: that is not this)
- kind: creature
- state: OWED (named in underfall-threat; no creature exists for it as far as I found; the crossing's "armoured swimmer" kind is listed in `underfall-crossing-fights`, so one may be a tuned bred kind: state not verified)
- lives: OWED: none yet; nearest code is the water rules `crates/sim/src/water.rs` and the bred pool `crates/sim/src/breed/world.rs`
- needs: bred-creatures, creature-generator
- used by: underfall-threat (OWED), underfall-crossing-fights (OWED)
- try: (nothing yet)
