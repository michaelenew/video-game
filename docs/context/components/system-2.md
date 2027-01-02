# Components: system (part 2)

Entries of kind `system`, continued from [system.md](system.md); format in [the catalogue](README.md).

### hit-resolution
- is: What a blow is and what it does: one shared description of an attack's volume, and the rules that decide whether it lands and what follows. Could support any new attack or damage source.
- aka: hitbox, state::hitbox, apply_hit, resolve_hit, take_hit, hit test, hit volume, strikes.rs, World::takes, pay_for_a_blow
- kind: system
- state: BUILT
- lives: `crates/sim/src/state.rs`; `crates/sim/src/state/strikes.rs`; `crates/sim/src/state/bred.rs`; `crates/sim/tests/combat.rs`; [combat kernel](../../design/combat-kernel.md)
- needs: ray-math, move-tables, world-snapshot
- try: `./scripts/test-all.py -p sim --only combat,feel`

### stun-knockback
- is: What happens to whoever is hit: both sides freeze briefly, the victim is interrupted and shoved, and the shove grows as health falls. Worth a look for tuning how hits feel.
- aka: stun, hitstun, impact freeze, knockback, shove, hitstop, stun.md
- kind: system
- state: BUILT; unplayed per the class page
- lives: `crates/sim/src/state/impact.rs`; `crates/sim/tests/knockback.rs`; `crates/sim/tests/impact.rs`; [stun design](../../design/stun.md)
- needs: hit-resolution, oven-baked-tuning
- try: `./scripts/test-all.py -p sim --only knockback,impact`

### knockdown-fall
- is: The heavy-hit recovery rule: a hard physical blow launches the victim, leaves them prone and a while rising, and now reaches animals by size. Could make big hits decisive against creatures.
- aka: knockdown, prone, fall, the fighter fall, recovery, heavy-hit recovery, ImpactRecovery, Phase::Floor, rising, the repeat-launch rule, thrown animals
- kind: system
- state: BUILT for fighters; PARTLY for animals, small Underfall kinds are the open next step
- lives: `crates/sim/src/state/impact.rs`; `crates/sim/tests/recovery.rs`; `crates/sim/tests/recovery_decisions.rs`; `crates/sim/tests/thrown_animals.rs`; [recovery intent](../intent/recovery.md); [first-hunt knockdown](../creatures/first-hunt-knockdown.md); [knockdown by kind](../creatures/knockdown-by-kind.md); [stun design](../../design/stun.md); [one fall rule (hazards section 4)](../../design/hazards.md)
- via: ImpactRecovery
- needs: stun-knockback, hit-resolution, oven-baked-tuning
- try: `./scripts/test-all.py -p sim --only recovery,thrown_animals`

### defence-guard-dodge
- is: The defensive layer: a guard arc, block and parry, a dodge with brief invulnerability, and guard breaks. Worth a look for any change to how defending feels.
- aka: guard, block, parry, dodge, guard break, defense.md, in_guard_arc, invulnerable frames, dodge window
- kind: system
- state: BUILT; its design page is marked proposed and may lag the code
- lives: `crates/sim/src/state.rs`; `crates/sim/src/bulwark.rs`; `crates/sim/tests/bulwark.rs`; [defense design](../../design/defense.md); [combat kernel](../../design/combat-kernel.md)
- needs: hit-resolution, move-tables
- try: `./scripts/test-all.py -p sim --only combat,bulwark`

### kit-champion
- is: The Champion's moves: sword, hammer and spear on the three clicks, a three-hit string with finishers, momentum and a rush. The default class when none is named.
- aka: Champion, Dace (the Story's Champion, inferred from intro notes), sword hammer spear, Rush, the Bear, Bear paw, bear_lands
- kind: system
- state: BUILT; its bigger ability is unplayed and withheld from players
- lives: `crates/sim/src/moves.rs` (`mod champion`); `crates/sim/tests/champion_rework.rs`; [kits: champion](../classes/kits.md); [kit design](../../design/kits/champion.md); [0015](../../design/exploration/0015_champion_momentum_and_the_charge.md); [champion spec](../../design/champion.md)
- needs: move-tables, aiming, hit-resolution, stun-knockback (design: a finisher adds stagger and a full meter knocks a fighter down; docs/design/kits/champion.md (the Heated meter)), knockdown-fall (design: a body launched and floored is the Champion's payoff; docs/design/champion.md), ability-layer
- try: `cargo run -p sim --bin frametable`

### kit-reaver
- is: The Shadow Reaver's moves: blade finishers, three throws, and a shadow she sends and moves, with the ability to cross to a body and prise a plate. Worth a look for anything involving a second body.
- aka: Shadow Reaver, Reaver, shadow, Sentence, lotus, Lever, Gallows, Plunge, shadow.rs, the Reaver's second body
- kind: system
- state: BUILT; long shadow-dash crossings remain the owner's call
- lives: `crates/sim/src/moves.rs` (`mod reaver`); `crates/sim/src/shadow.rs`; `crates/sim/tests/reaver.rs`; `crates/sim/tests/reaver_setups.rs`; [kit design](../../design/kits/shadow-reaver.md); [0014](../../design/exploration/0014_shadow_reaver_marks_and_throws.md); [kits page](../classes/kits.md); [reaver v2](../../design/shadow-reaver-v2.md); [plan v2](../../design/plans/shadow-reaver-v2.md); [0011](../../design/exploration/0011_shadow_reaver_on_three_clicks.md); [0013 dual blades](../../design/exploration/0013_shadow_reaver_dual_blades.md); [0040 setups and cash-ins](../../design/exploration/0040_reaver_setups_and_cash_ins.md)
- needs: move-tables, aiming, hit-resolution, ability-layer
- try: `./scripts/test-all.py -p sim --only reaver,reaver_clicks`

### kit-elementalist
- is: The Elementalist's moves: earth stones, fire that lights them, and wind, plus a bolt and a big destroying blast. Her fire wins most creature fights from range, which is a known watch item.
- aka: Elementalist, stones, stones.rs, Raise, Fissure, Vise, Bolt, Cataclysm, fire pillar, air ball, `vise.rs`
- kind: system
- state: BUILT; her bigger ability is unplayed
- lives: `crates/sim/src/moves.rs` (`mod elementalist`); `crates/sim/src/stones.rs`; `crates/sim/src/vise.rs`; `crates/sim/src/bolt.rs`; `crates/sim/src/gust.rs`; `crates/sim/tests/stones.rs`; [kit design](../../design/kits/elementalist.md); [0008](../../design/exploration/0008_elementalist_on_three_clicks.md); [elementalist (v1 spec)](../../design/elementalist.md); [elementalist v2](../../design/elementalist-v2.md); [plan v2](../../design/plans/elementalist-v2.md); [0001 control budget](../../design/exploration/0001_control_budget.md); [0002](../../design/exploration/0002_elementalist_full_kit.md); [0003](../../design/exploration/0003_elementalist_what_it_looks_like.md); [0004](../../design/exploration/0004_elementalist_space_into_damage.md)
- needs: move-tables, aiming, terrain-queries, stun-knockback (design: air bolt and gale knock back; docs/design/kits/elementalist.md), bit-masks, lingering-effects, cataclysm-debris, ability-layer
- try: `./scripts/test-all.py -p sim --only stones,elementalist_clicks`

### kit-blood-mage
- is: The Blood mage's moves: everything she throws claims ground, on which she hits harder and can swim; thorns, spikes, a scythe and thralls. Worth a look for terrain-claiming ideas.
- aka: Blood mage, blood, territory, stains, ground.rs, thorns, Thorns, thralls, haemorrhage
- kind: system
- state: BUILT; largely unplayed, older v1 documents are not to be built from
- lives: `crates/sim/src/moves.rs` (`mod blood`); `crates/sim/src/ground.rs`; `crates/sim/src/thorns.rs`; `crates/sim/src/state/bleeds.rs`; `crates/sim/src/state/thorns.rs`; [kit design](../../design/kits/blood-mage.md); [0038](../../design/exploration/0038_blood_mage_the_world_bleeds.md); [blood mage spec](../../design/blood-mage.md); [plan v1](../../design/plans/blood-mage-v1.md); [0009](../../design/exploration/0009_blood_mage_on_three_clicks.md); [0015 blaster](../../design/exploration/0015_blood_mage_blaster.md); [0016 thralls and the Well](../../design/exploration/0016_blood_mage_thralls_and_the_well.md); [0021 territory](../../design/exploration/0021_blood_mage_territory.md)
- needs: move-tables, aiming, knockdown-fall (design: the spike launches; docs/design/blood-mage.md), lingering-effects, ability-layer
- try: `./scripts/test-all.py -p sim --only blood_mage,haemorrhage`

### kit-dual-mage
- is: The Dual mage's moves: two bars built by landing hits, magic aimed at herself so she dodges onto it, a held storm, lance and chain. Could inform any class built on a resource you earn by fighting.
- aka: Dual mage, dual, two bars, storm, lance, chain, Abyss, Judgement, twinlance, twin_lance_path
- kind: system
- state: BUILT; making her Q and E persistent is OWED
- lives: `crates/sim/src/moves.rs` (`mod dual`); `crates/sim/src/dual.rs`; `crates/sim/tests/dual_mage.rs`; `crates/sim/tests/dual_spells.rs`; [kit design](../../design/kits/dual-mage.md); [0037](../../design/exploration/0037_dual_mage_the_razor_edge.md); [dual mage spec](../../design/dual-mage.md); [dual mage v2](../../design/dual-mage-v2.md); [plan v2](../../design/plans/dual-mage-v2.md); [0010](../../design/exploration/0010_dual_mage_spells.md); [0015 spellbook](../../design/exploration/0015_dual_mage_spellbook.md); [0016 controls](../../design/exploration/0016_dual_mage_controls.md); [0017 imagery](../../design/exploration/0017_dual_mage_imagery.md)
- needs: move-tables, aiming, stun-knockback (design: knockback and pull are spell stats; docs/design/dual-mage.md), lingering-effects, ability-layer
- try: `./scripts/test-all.py -p sim --only dual_mage,dual_spells`

### kit-bulwark
- is: The shield-battery class, set aside by the owner as not a real class. Only worth touching if the owner asks.
- aka: Bulwark, shield battery, bulwark.rs, the set-aside class, Gatekeeper (the retired class it replaced)
- kind: system
- state: PAUSED; code and tests stay, no model, ability or picker, and never a mover
- lives: `crates/sim/src/bulwark.rs`; `crates/sim/tests/bulwark.rs`; [kit design](../../design/kits/bulwark.md); [bulwark v2](../../design/bulwark-v2.md); [bulwark spec](../../design/bulwark.md); [plan v2](../../design/plans/bulwark-v2.md); [0012](../../design/exploration/0012_bulwark_on_three_clicks.md); [gatekeeper retirement (what it replaced)](../../design/gatekeeper-retirement.md)
- needs: move-tables, defence-guard-dodge
- try: `cargo run -p sim --bin weight`

### kit-recruit
- is: The Recruit: the armed spear class a first-hour player starts as, with its own moves and jump, later advancing to a class at a camp hunter. Worth a look for anything about the opening hour.
- aka: Recruit, the novice (salvage's Novice), starter class, spear, recruit_kit
- kind: system
- state: BUILT; details of the current kit not verified beyond its tests
- lives: `crates/sim/src/moves.rs` (`mod recruit`); `crates/sim/tests/recruit_kit.rs`; `crates/sim/tests/recruit_jump.rs`; [classes page](../classes.md); [first job](../intent/first-job.md); [brief 01 novice and looting](../../world/systems/brief-01-novice-and-looting.md)
- needs: move-tables, aiming, novice-recruit-kit
- try: `./scripts/test-all.py -p sim --only recruit_kit,recruit_jump`

### terrain-queries
- is: The only way to ask the ground anything: what is near, underfoot, along a line or a ledge, for one place or the whole valley. Use it for every collision, placement or sight question.
- aka: Terrain, arena::Terrain, World::terrain(), arena, solids, ground_under, relief_at, floor_below, the ground, terrain questions
- kind: system
- state: BUILT
- lives: `crates/sim/src/arena/mod.rs`; `crates/sim/src/arena/relief.rs`; `crates/sim/tests/arena.rs`; `crates/sim/tests/relief.rs`; [maps, valley and arenas](../places/valley-and-arenas.md); [code map: map](../code/sim-world/map.md)
- needs: atlas-plan, ray-math, world-snapshot
- try: `./scripts/test-all.py -p sim --only arena,relief`

### atlas-plan
- is: The valley as one map of about forty places in a tile index, with the land between them and their roads; ground too steep is a wall. Worth a look for anything that crosses from one place to another.
- aka: atlas, Atlas, land, valley::land, height function, tiles, the valley, map, layout, the ground between places
- kind: system
- state: BUILT; every road and room is walked by a test
- lives: `crates/sim/src/atlas.rs`; `crates/sim/src/valley.rs`; `crates/sim/src/valley/land.rs`; `crates/sim/src/valley/layout.rs`; `crates/sim/tests/valley.rs`; `crates/sim/tests/atlas.rs`; [atlas design](../../design/atlas.md)
- needs: ray-math
- try: `./scripts/test-all.py -p sim --only valley,atlas`

### land-mound
- is: A smooth raised hump added to the land, so every ground question sees it automatically. Not the same as broken ground; the owner rejected a smooth crest for the pass breaker as looking like a wave.
- aka: mound, Mound, smooth swell, wave, the swell, raised land, tests/mound.rs, hill by height function, smooth swell, wave
- kind: system
- state: BUILT; for the pass breaker use the broken-plates entry instead
- lives: `crates/sim/src/valley/land.rs`; `crates/sim/tests/mound.rs`
- needs: atlas-plan
- try: `./scripts/test-all.py -p sim --only mound`

### arena-rim
- is: A fight's edge built as land too steep to climb rising outside its walls, rather than a hedge or tall box. Use it for the boundary of any new fight place.
- aka: rim, Arena::rim, arena::rim, rim.rs, edge of a fight, edge.rs (the small-map ring rule)
- kind: system
- state: BUILT
- lives: `crates/sim/src/arena/rim.rs`; `crates/sim/src/edge.rs`; `crates/sim/tests/rim.rs`; [fight spaces](../../design/fight-spaces.md)
- needs: terrain-queries, atlas-plan
- try: `./scripts/test-all.py -p sim --only rim`

### drifts
- is: Boxes that move, such as lifts, ferries and moving walls, whose position depends only on the frame number and which carry riders. Could make any level move without adding saved state.
- aka: drift, Drift, sim::drift, lift, ferry, moving box, carry_riders, Atlas::drifts
- kind: system
- state: BUILT
- lives: `crates/sim/src/drift.rs`; `crates/sim/tests/drifts.rs`; [atlas design](../../design/atlas.md)
- via: versus::drifts
- needs: terrain-queries, atlas-plan
- try: `./scripts/test-all.py -p sim --only drifts`

### fight-space-measure
- is: Measures a fight place in the classes' own units, reach and jump, rather than metres, asking how much is out of reach of the middle and how many levels it has. Worth running on any new fight place.
- aka: fightspace, fight spaces, reach and jump, the minimap of moves, koth levels
- kind: system
- state: BUILT; enforced for every versus stage
- lives: `crates/sim/src/fightspace.rs`; `crates/sim/src/bin/fightspace.rs`; `crates/sim/tests/fight_space.rs`; [fight spaces design](../../design/fight-spaces.md)
- needs: terrain-queries, move-tables
- try: `cargo run --release -p sim --bin fightspace`

### novice-recruit-kit
- is: What lies in the caravan's wreck and what the Novice carries: weapons that never break, armour that wears and salves. Not to be confused with the wagon's solids, which are a separate file of the same name.
- aka: wreck, salvage, the Novice, Carry, offer_line, the wagon, the hulk (the wagon's shape is `underfall/wreck.rs`: a different file), HULK
- kind: system
- state: BUILT
- lives: `crates/sim/src/salvage.rs`; `crates/sim/src/wreck.rs`; `crates/sim/tests/salvage.rs`; `crates/sim/tests/wreck.rs`; [cut C](../../world/systems/cut-c.md); [code map: creatures and things](../code/sim-world/creatures-and-things.md); [brief 01 novice and looting](../../world/systems/brief-01-novice-and-looting.md); [cut A](../../world/systems/cut-a.md); [cut B](../../world/systems/cut-b.md); [bytes plan](../../world/systems/bytes-plan-novice-kit.md)
- needs: world-snapshot, egg-and-trophies
- try: `./scripts/test-all.py -p sim --only salvage,wreck`

### camp-fire-rest
- is: At the camp a fighter can rest by the fire to refill health, which also makes the first hunt's animal whole at any distance. Could support rest spots and reset points elsewhere.
- aka: the fire's rest, the bonfire deal, rest at the fire, rest by the camp fire, the fire
- kind: system
- state: BUILT; not verified in play
- lives: `crates/sim/src/fire.rs`
- needs: first-hunt-animal, bred-creatures
- try: the camp fire at Harrowgate; the module's tests (not found by this catalogue).
