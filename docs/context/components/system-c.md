# Components: system (part c, design-document sweep)

Entries of kind `system` that a design document describes and no other entry had; format in [the catalogue](README.md).

### ability-layer
- is: the owner's bigger abilities over the three clicks, each priced in a declared currency (cooldowns among them), keys 1 to 3, with three concepts a class early, mid and late; what exists is one ability a class (Twin lance, Vise, Bear, Lever and Thorns), withheld from players by the owner
- aka: abilities, the ability layer, an MMO shell on a fighting-game core, the three abilities a class, early mid late abilities, ability concepts, AB-7, Minecraft problem, inspirations in play
- kind: system
- state: PARTLY: one ability a class BUILT 2026-12-26 (`moves::ability`, `Input` ability press); the layer itself (currencies, cooldowns, keys 1 to 3, early/mid/late tiers) is PROPOSED and not built; ability commands are withheld from players at the owner's direction (classes.md)
- lives: `crates/sim/src/moves.rs`; `crates/sim/src/input.rs`; [0041 the ability layer](../../design/exploration/0041_the_ability_layer.md); [0042 concepts](../../design/exploration/0042_ability_concepts/README.md); [0042 brief](../../design/exploration/0042_ability_concepts/BRIEF.md); [0042 elementalist](../../design/exploration/0042_ability_concepts/elementalist.md); [0042 blood mage](../../design/exploration/0042_ability_concepts/blood_mage.md); [0042 dual mage](../../design/exploration/0042_ability_concepts/dual_mage.md); [0042 shadow reaver](../../design/exploration/0042_ability_concepts/shadow_reaver.md); [0042 champion](../../design/exploration/0042_ability_concepts/champion.md); [0043 the Minecraft problem](../../design/exploration/0043_the_minecraft_problem.md); [0044 inspirations in play](../../design/exploration/0044_inspirations_in_play.md); [ability spec](../../design/ability-spec.md)
- needs: move-tables, aiming, input-controls
- used by: class-advancement (OWED: unlocks), kit-champion, kit-reaver, kit-elementalist, kit-blood-mage, kit-dual-mage
- try: `cargo run -p sim --bin frametable` (the `aimed` column lists each class's ability)

### valley-roaming
- is: a valley creature can leave its range and cross the whole map without limit but prefers its own ground: a hunt remembers its den; a player carrying its egg is pursued across the valley until the creature is beaten or the egg dropped; a roused creature follows whoever walks off, for a while
- aka: roam, roaming, Den, Journey::den, creatures that leave their range, the egg chase, roam_engage, roam_pace
- kind: system
- state: BUILT 2026-10-19 (exploration 0023's own header; `sim::valley::roam`, `tests/roam.rs`); unplayed; whether the Underfall's bred creatures use it is not verified (it serves the hand-built valley hunts)
- lives: `crates/sim/src/valley/roam.rs`; `crates/sim/tests/roam.rs`; [0023 roaming](../../design/exploration/0023_roaming.md)
- needs: atlas-plan, world-shift-rule, hand-built-monsters
- used by: (nothing listed)
- try: `./scripts/test-all.py -p sim --only roam`

### meadow-middle-tier
- is: the middle tier of animals: one further than `meadow_near_cm` from every fighter is a 32-byte record in a Meadow outside the snapshot (one 16-byte link inside it), stepped only on confirmed frames, with its reports due 14 frames later, so far herds move without costing a rollback
- aka: the Meadow, middle tier, many lives, 0039 many lives, far herds, confirmed-frame stepping, Meadow::confirm, far-tier animals
- kind: system
- state: BUILT (last touched 2026-12-31; `crates/sim/src/meadow.rs`, `tests/meadow.rs`); exploration 0039's header says how closely it follows the note is not verified; animals fighting each other and more than one hunt at once are out of its scope
- lives: `crates/sim/src/meadow.rs`; `crates/sim/tests/meadow.rs`; `crates/net/tests/meadow.rs`; [0039 many lives](../../design/exploration/0039_many_lives.md); [decision 0007](../../world/decisions/0007_the_middle_tier_is_the_meadow.md)
- needs: world-snapshot, regions-ledger-tool (conceptual: held beside the ledger per its comments, no call), bred-creatures
- used by: refilling-animal-pool (OWED)
- try: `./scripts/test-all.py -p sim --only meadow`

### water-rules
- is: water a body wades and swims in: by depth over the ground it stands on, walks to the knee, slows to the waist, swims over; a shot through water is slowed (fire burns less, not nothing); fighting while swimming is on; with exits, refuge and dive tests
- aka: swimming, wading, a shot through water, water_depth_at, fighting in water, the plunge pool, keeping it off, the lake bed walk
- kind: system
- state: BUILT (sim::water, owner 2026-12-20 and 2026-12-22); the drawing of a swimmer who fights is unchanged (swim-attack-pose page says so); how it plays is not verified
- lives: `crates/sim/src/water.rs`; `crates/sim/tests/water.rs`; `crates/sim/tests/water_bodies.rs`; `crates/sim/tests/water_shots.rs`; `crates/sim/tests/water_fight.rs`; [water for creatures](../../world/water-bodies/README.md); [fighting in water](../../world/water-bodies/fighting-in-water.md); [what water does to a shot](../../world/water-bodies/shots-proposal.md); [a swimmer who fights](../../world/water-bodies/swim-attack-pose.md); [keeping it off](../../world/water-bodies/keeping-it-off.md)
- needs: terrain-queries
- used by: underfall-lake-crossing, hunt-water-fights, water-beast (conceptual: owed, the beast is not built)
- try: `./scripts/test-all.py -p sim --only water,water_bodies,water_shots`

### day-and-night-cycle
- is: a day and a night for the world and a nocturnal or diurnal side in an animal's genome, so a hunt can be planned for one or the other (the owner's backlog item 10, 2026-12-19); today there is no time of day anywhere in the simulation
- aka: nocturnal, diurnal, time of day, night hunts, day and night for the animals
- kind: system
- state: PROPOSED (the page of 2026-12-22 is a reading: what exists, what a clock costs and the cheapest first step; no code changed)
- lives: [day and night for the animals](../../world/creatures/day-and-night.md)
- needs: world-snapshot, creature-generator
- used by: (nothing)
- try: (nothing yet)

### animal-drops
- is: what an animal leaves when killed: the part of it the player noticed, chosen by rule from its parts (magic organ, horn or blade, plate or hide, else a fang or tuft), made into weapon, armour or morph food
- aka: drops, kill drops, loot from animals, the part it leaves, drops proposal
- kind: system
- state: PROPOSED (the page says "nothing here is built; it waits for the owner's yes", 2026-12-24); kill drops for the morph exist as a separate small thing (see egg-and-trophies)
- lives: [drops proposal](../../world/creatures/drops-proposal.md)
- needs: creature-generator, egg-and-trophies
- used by: (nothing)
- try: (nothing yet)

### hunt-aftermath
- is: what the player does once the Brackenmaw is down: the herd lifts its heads and comes back to the water, the place is taken; asked for by a blind walker who wanted the end of a fight said plainly
- aka: after the hunt, after the kill, taking the shore, the herd comes back
- kind: system
- state: PROPOSED (page 2026-12-09: "nothing here is built"; the morph eating after the hunt is a separate built piece)
- lives: [after the hunt](../../world/creatures/after-the-hunt.md)
- needs: brackenmaw, lakestilts
- used by: (nothing)
- try: (nothing yet)

### lost-fight-outro
- is: what happens when a fight is lost: today the Brackenmaw "stands" and the fight just ends; three other ways are proposed for the owner to choose from
- aka: losing a fight, a lost hunt, the brackenmaw stands, defeat screen
- kind: system
- state: PROPOSED (2026-12-23: a proposal, the owner chooses; none chosen as far as the page says)
- lives: [losing a fight](../../world/lost-fight/README.md)
- needs: fight-hud
- used by: (nothing)
- try: (nothing yet)

### load-at-build-time
- is: moving the Underfall's building (ground heights, plants, bark, animals' bodies) from game start to game build, so it loads in "a second or two"; the page measures the 16 s of our own work and what could ship as data
- aka: load time, build at compile time, ship as data, a second or two load, engine lead's load proposal
- kind: system
- state: PROPOSED (2026-12-27: one page for the owner to decide on; no code written)
- lives: [the proposal](../../world/engine-wip/load-at-build-time.md)
- needs: keyed-bake, frame-budget-rule
- used by: (nothing)
- try: (nothing yet)
