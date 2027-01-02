# Components: system (part c, design-document sweep)

Entries of kind `system` that a design document describes and no other entry had; format in [the catalogue](README.md).

### ability-layer
- is: The owner's bigger abilities over the three clicks, each priced in a currency and bound to keys one to three; one ability per class exists but is withheld from players. Could drive class depth once the layer is built.
- aka: abilities, the ability layer, an MMO shell on a fighting-game core, the three abilities a class, early mid late abilities, ability concepts, AB-7, Minecraft problem, inspirations in play
- kind: system
- state: PARTLY; one ability a class exists, the pricing layer is PROPOSED and abilities are withheld
- lives: `crates/sim/src/moves.rs`; `crates/sim/src/input.rs`; [0041 the ability layer](../../design/exploration/0041_the_ability_layer.md); [0042 concepts](../../design/exploration/0042_ability_concepts/README.md); [0042 brief](../../design/exploration/0042_ability_concepts/BRIEF.md); [0042 elementalist](../../design/exploration/0042_ability_concepts/elementalist.md); [0042 blood mage](../../design/exploration/0042_ability_concepts/blood_mage.md); [0042 dual mage](../../design/exploration/0042_ability_concepts/dual_mage.md); [0042 shadow reaver](../../design/exploration/0042_ability_concepts/shadow_reaver.md); [0042 champion](../../design/exploration/0042_ability_concepts/champion.md); [0043 the Minecraft problem](../../design/exploration/0043_the_minecraft_problem.md); [0044 inspirations in play](../../design/exploration/0044_inspirations_in_play.md); [ability spec](../../design/ability-spec.md)
- needs: move-tables, aiming, input-controls
- try: `cargo run -p sim --bin frametable` (the `aimed` column lists each class's ability)

### valley-roaming
- is: A valley creature can leave its range and cross the map but prefers its own ground; a roused creature follows a walker, and one pursues whoever carries its egg. Could make hunts travel across the valley.
- aka: roam, roaming, Den, Journey::den, creatures that leave their range, the egg chase, roam_engage, roam_pace
- kind: system
- state: BUILT; unplayed, and whether bred creatures use it is not verified
- lives: `crates/sim/src/valley/roam.rs`; `crates/sim/tests/roam.rs`; [0023 roaming](../../design/exploration/0023_roaming.md)
- needs: atlas-plan, world-shift-rule, hand-built-monsters
- try: `./scripts/test-all.py -p sim --only roam`

### meadow-middle-tier
- is: A cheap middle tier for animals far from any fighter, kept as small records stepped only on confirmed frames, so distant herds move without rollback cost. Could make the valley feel populated.
- aka: the Meadow, middle tier, many lives, 0039 many lives, far herds, confirmed-frame stepping, Meadow::confirm, far-tier animals
- kind: system
- state: BUILT; animals fighting each other are out of its scope
- lives: `crates/sim/src/meadow.rs`; `crates/sim/tests/meadow.rs`; `crates/net/tests/meadow.rs`; [0039 many lives](../../design/exploration/0039_many_lives.md); [decision 0007](../../world/decisions/0007_the_middle_tier_is_the_meadow.md)
- needs: world-snapshot, critters-and-packs
- try: `./scripts/test-all.py -p sim --only meadow`

### water-rules
- is: Water you wade and swim in: walking to the knee, slowing to the waist, swimming deeper, with shots slowed and fire weakened, and fighting while swimming allowed. Could support lakes and crossings.
- aka: swimming, wading, a shot through water, water_depth_at, fighting in water, the plunge pool, keeping it off, the lake bed walk
- kind: system
- state: BUILT; how it plays is not verified
- lives: `crates/sim/src/water.rs`; `crates/sim/tests/water.rs`; `crates/sim/tests/water_bodies.rs`; `crates/sim/tests/water_shots.rs`; `crates/sim/tests/water_fight.rs`; [water for creatures](../../world/water-bodies/README.md); [fighting in water](../../world/water-bodies/fighting-in-water.md); [what water does to a shot](../../world/water-bodies/shots-proposal.md); [a swimmer who fights](../../world/water-bodies/swim-attack-pose.md); [keeping it off](../../world/water-bodies/keeping-it-off.md)
- needs: terrain-queries
- try: `./scripts/test-all.py -p sim --only water,water_bodies,water_shots`

### day-and-night-cycle
- is: A day and night for the world and a nocturnal or daytime side in an animal's genes, so a hunt can be planned for one. Today the simulation has no time of day.
- aka: nocturnal, diurnal, time of day, night hunts, day and night for the animals
- kind: system
- state: PROPOSED; a reading of cost and a cheap first step, no code
- lives: [day and night for the animals](../../world/creatures/day-and-night.md)
- needs: world-snapshot, creature-generator
- try: (nothing yet)

### animal-drops
- is: What an animal leaves when killed: the part the player noticed, chosen by rule, made into a weapon, armour or morph food. Could tie hunting to gear progression.
- aka: drops, kill drops, loot from animals, the part it leaves, drops proposal
- kind: system
- state: PROPOSED; waits for the owner's yes, morph kill drops exist separately
- lives: [drops proposal](../../world/creatures/drops-proposal.md)
- needs: creature-generator, egg-and-trophies
- try: (nothing yet)

### hunt-aftermath
- is: What happens once the Brackenmaw is down: the herd lifts its heads and returns to the water and the place is taken. Could give fights a clear ending.
- aka: after the hunt, after the kill, taking the shore, the herd comes back
- kind: system
- state: PROPOSED; nothing built
- lives: [after the hunt](../../world/creatures/after-the-hunt.md)
- needs: brackenmaw, lakestilts
- try: (nothing yet)

### lost-fight-outro
- is: What happens when a fight is lost: today the fight just ends, and three other ways are proposed for the owner to choose from. Worth a look when deciding failure feel.
- aka: losing a fight, a lost hunt, the brackenmaw stands, defeat screen
- kind: system
- state: PROPOSED; none chosen yet
- lives: [losing a fight](../../world/lost-fight/README.md)
- needs: fight-hud
- try: (nothing yet)

### load-at-build-time
- is: Moving the Underfall's building from game start to game build, so it loads in a second or two instead of about sixteen seconds of our own work. Worth a look for any slow start.
- aka: load time, build at compile time, ship as data, a second or two load, engine lead's load proposal
- kind: system
- state: PROPOSED; one page awaiting the owner's decision, no code
- lives: [the proposal](../../world/engine-wip/load-at-build-time.md)
- needs: keyed-bake, frame-budget-rule
- try: (nothing yet)
