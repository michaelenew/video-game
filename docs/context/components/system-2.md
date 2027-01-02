# Components: system (part 2)

Entries of kind `system`, continued from [system.md](system.md); format in [the catalogue](README.md).

### hit-resolution
- is: what a blow is and what it does: `state::hitbox` is the one description of an attack's volume (the overlay and the creature's exchange read it), `resolve_hit` and `apply_hit` decide what happens, `strikes.rs` is the shared "a blow lands"
- aka: hitbox, state::hitbox, apply_hit, resolve_hit, take_hit, hit test, hit volume, strikes.rs, World::takes, pay_for_a_blow
- kind: system
- state: BUILT (state.rs last changed 2027-01-02); the debug overlay and the browser sandbox read the same `hitbox`
- lives: `crates/sim/src/state.rs`; `crates/sim/src/state/strikes.rs`; `crates/sim/src/state/bred.rs`; `crates/sim/tests/combat.rs`; [combat kernel](../../design/combat-kernel.md)
- needs: ray-math, move-tables, world-snapshot
- used by: stun-knockback, defence-guard-dodge, first-hunt-rules, pass-breaker-monster
- try: `./scripts/test-all.py -p sim --only combat,feel`

### stun-knockback
- is: what happens to whoever got hit: both freeze (impact freeze), the victim is interrupted and shoved, and the shove swells as health falls; weight, string decay and steering a launch
- aka: stun, hitstun, impact freeze, knockback, shove, hitstop, stun.md
- kind: system
- state: BUILT 2026-10-21 per the design's front matter (`status: built`); classes.md calls it unplayed; the first hunt's animal has its own measured knockdown rule (`knockdown-fall`)
- lives: `crates/sim/src/state/impact.rs`; `crates/sim/tests/knockback.rs`; `crates/sim/tests/impact.rs`; [stun design](../../design/stun.md)
- needs: hit-resolution, oven-baked-tuning
- used by: knockdown-fall, kit-champion, kit-reaver, kit-elementalist, kit-blood-mage, kit-dual-mage
- try: `./scripts/test-all.py -p sim --only knockback,impact`

### knockdown-fall
- is: the heavy-hit recovery rule: a hard physical blow launches, leaves the victim prone on the floor and a time rising, and the same rule is extended to bred animals by size (the first hunt's animal is exempt as the large quarry)
- aka: knockdown, prone, fall, the fighter fall, recovery, heavy-hit recovery, ImpactRecovery, Phase::Floor, rising, the repeat-launch rule, thrown animals
- kind: system
- state: BUILT for fighters; PARTLY for animals: the combat lead's order (2027-01-02) to throw and floor the Underfall's small bred kinds by the same rule is the open next step (streams.md), state of that not verified
- lives: `crates/sim/src/state/impact.rs`; `crates/sim/tests/recovery.rs`; `crates/sim/tests/recovery_decisions.rs`; `crates/sim/tests/thrown_animals.rs`; [recovery intent](../intent/recovery.md); [first-hunt knockdown](../creatures/first-hunt-knockdown.md); [knockdown by kind](../creatures/knockdown-by-kind.md); [stun design](../../design/stun.md); [one fall rule (hazards section 4)](../../design/hazards.md)
- needs: stun-knockback, hit-resolution, oven-baked-tuning
- used by: first-hunt-rules, kit-champion, kit-reaver, kit-elementalist, kit-blood-mage, kit-dual-mage, pass-breaker-monster (OWED: what a knockdown does to the tail is not specified)
- try: `./scripts/test-all.py -p sim --only recovery,thrown_animals`

### defence-guard-dodge
- is: the defensive layer: the guard arc (`guard_against`, `in_guard_arc`), block and parry, the dodge with its invulnerable frames (26 frames, the first 12 invulnerable), guard breaks
- aka: guard, block, parry, dodge, guard break, defense.md, in_guard_arc, invulnerable frames, dodge window
- kind: system
- state: BUILT for guard and dodge (the code has them; `docs/design/defense.md` carries `status: proposed; audited against the build 2026-09-15`, so that document may be behind or ahead: state not verified beyond the code)
- lives: `crates/sim/src/state.rs`; `crates/sim/src/bulwark.rs`; `crates/sim/tests/bulwark.rs`; [defense design](../../design/defense.md); [combat kernel](../../design/combat-kernel.md)
- needs: hit-resolution, move-tables
- used by: fight-sheet (dodge windows), first-hunt-rules, kit-bulwark
- try: `./scripts/test-all.py -p sim --only combat,bulwark`

### kit-champion
- is: the Champion's kit: left, middle and right clicks are sword, hammer, spear; three-hit string; hold a link for that weapon's finisher; momentum; Rush (braced, pole vault); the ability is the Bear
- aka: Champion, Dace (the Story's Champion, inferred from intro notes), sword hammer spear, Rush, the Bear, Bear paw, bear_lands
- kind: system
- state: BUILT (reworked 2026-10-12, 10-13, 10-20; Bear 2026-12-26, unplayed); the class you are when none is named. Key abilities are withheld from players by the first job
- lives: `crates/sim/src/moves.rs` (`mod champion`); `crates/sim/tests/champion_rework.rs`; [kits: champion](../classes/kits.md); [kit design](../../design/kits/champion.md); [0015](../../design/exploration/0015_champion_momentum_and_the_charge.md); [champion spec](../../design/champion.md)
- needs: move-tables, aiming, hit-resolution
- used by: class-advancement, intro-crew-script
- try: `cargo run -p sim --bin frametable`

### kit-reaver
- is: the Shadow Reaver's kit: left finishers (Reave, Plunge, Gallows), middle three throws, right the shadow (send, move, Whirl); shadow blades mark and finishers cash; the ability is the Lever (cross to a body and prise; opens a cracked plate on the quarry's tail)
- aka: Shadow Reaver, Reaver, shadow, Sentence, lotus, Lever, Gallows, Plunge, shadow.rs, the Reaver's second body
- kind: system
- state: BUILT (third pass 2026-10-12, tweaks 10-18; Lever 2026-12-26, unplayed). Known gap REAVER-5 (dash, whirl and dodge still cross 50 to 75 m gaps) is the owner's to rule
- lives: `crates/sim/src/moves.rs` (`mod reaver`); `crates/sim/src/shadow.rs`; `crates/sim/tests/reaver.rs`; `crates/sim/tests/reaver_setups.rs`; [kit design](../../design/kits/shadow-reaver.md); [0014](../../design/exploration/0014_shadow_reaver_marks_and_throws.md); [kits page](../classes/kits.md); [reaver v2](../../design/shadow-reaver-v2.md); [plan v2](../../design/plans/shadow-reaver-v2.md); [0011](../../design/exploration/0011_shadow_reaver_on_three_clicks.md); [0013 dual blades](../../design/exploration/0013_shadow_reaver_dual_blades.md); [0040 setups and cash-ins](../../design/exploration/0040_reaver_setups_and_cash_ins.md)
- needs: move-tables, aiming, hit-resolution
- used by: intro-crew-script, pass-breaker-monster (the Lever opens its cracked plates), class-advancement
- try: `./scripts/test-all.py -p sim --only reaver,reaver_clicks`

### kit-elementalist
- is: the Elementalist's kit: clicks earth, fire, wind (tap, hold, air move, takeoff), up to three stones and fire lights them; Q Bolt, E Cataclysm; the ability is the Vise
- aka: Elementalist, stones, stones.rs, Raise, Fissure, Vise, Bolt, Cataclysm, fire pillar, air ball, `vise.rs`
- kind: system
- state: BUILT (2026-10-09; quality pass 10-18; Vise 2026-12-26, unplayed); her fire pillar wins most creature fights from range (`CLASS-1` watch item)
- lives: `crates/sim/src/moves.rs` (`mod elementalist`); `crates/sim/src/stones.rs`; `crates/sim/src/vise.rs`; `crates/sim/src/bolt.rs`; `crates/sim/src/gust.rs`; `crates/sim/tests/stones.rs`; [kit design](../../design/kits/elementalist.md); [0008](../../design/exploration/0008_elementalist_on_three_clicks.md); [elementalist (v1 spec)](../../design/elementalist.md); [elementalist v2](../../design/elementalist-v2.md); [plan v2](../../design/plans/elementalist-v2.md); [0001 control budget](../../design/exploration/0001_control_budget.md); [0002](../../design/exploration/0002_elementalist_full_kit.md); [0003](../../design/exploration/0003_elementalist_what_it_looks_like.md); [0004](../../design/exploration/0004_elementalist_space_into_damage.md)
- needs: move-tables, aiming, terrain-queries
- used by: intro-crew-script, class-advancement
- try: `./scripts/test-all.py -p sim --only stones,elementalist_clicks`

### kit-blood-mage
- is: the Blood mage's kit: everything she throws claims ground; on her ground she hits harder and can swim; clicks thorns, spikes, scythe; E sends thralls; the ability is the Thorns
- aka: Blood mage, blood, territory, stains, ground.rs, thorns, Thorns, thralls, haemorrhage
- kind: system
- state: BUILT (round three 2026-11-07; Thorns 2026-12-26); played once and largely unplayed since. v1 documents are not to be built from
- lives: `crates/sim/src/moves.rs` (`mod blood`); `crates/sim/src/ground.rs`; `crates/sim/src/thorns.rs`; `crates/sim/src/state/bleeds.rs`; `crates/sim/src/state/thorns.rs`; [kit design](../../design/kits/blood-mage.md); [0038](../../design/exploration/0038_blood_mage_the_world_bleeds.md); [blood mage spec](../../design/blood-mage.md); [plan v1](../../design/plans/blood-mage-v1.md); [0009](../../design/exploration/0009_blood_mage_on_three_clicks.md); [0015 blaster](../../design/exploration/0015_blood_mage_blaster.md); [0016 thralls and the Well](../../design/exploration/0016_blood_mage_thralls_and_the_well.md); [0021 territory](../../design/exploration/0021_blood_mage_territory.md)
- needs: move-tables, aiming
- used by: intro-crew-script, class-advancement
- try: `./scripts/test-all.py -p sim --only blood_mage,haemorrhage`

### kit-dual-mage
- is: the Dual mage's kit: two bars built by landing hits, her magic aimed at herself so she dodges onto it; L/R strikes with a hop, held storm and lance, chain, annihilation; the ability is the Twin lance (30 m thrust)
- aka: Dual mage, dual, two bars, storm, lance, chain, Abyss, Judgement, twinlance, twin_lance_path
- kind: system
- state: BUILT (2026-11-04, adjusted 11-06 and 11-08; Twin lance 2026-12-26, unplayed); Q and E becoming persistent is OWED (the owner; not built as far as documents say)
- lives: `crates/sim/src/moves.rs` (`mod dual`); `crates/sim/src/dual.rs`; `crates/sim/tests/dual_mage.rs`; `crates/sim/tests/dual_spells.rs`; [kit design](../../design/kits/dual-mage.md); [0037](../../design/exploration/0037_dual_mage_the_razor_edge.md); [dual mage spec](../../design/dual-mage.md); [dual mage v2](../../design/dual-mage-v2.md); [plan v2](../../design/plans/dual-mage-v2.md); [0010](../../design/exploration/0010_dual_mage_spells.md); [0015 spellbook](../../design/exploration/0015_dual_mage_spellbook.md); [0016 controls](../../design/exploration/0016_dual_mage_controls.md); [0017 imagery](../../design/exploration/0017_dual_mage_imagery.md)
- needs: move-tables, aiming
- used by: class-advancement
- try: `./scripts/test-all.py -p sim --only dual_mage,dual_spells`

### kit-bulwark
- is: the Bulwark: the shield as a battery; set aside by the owner (2026-12-25 "not a real class"): code, fights and tests stay, no model, no ability, no picker
- aka: Bulwark, shield battery, bulwark.rs, the set-aside class, Gatekeeper (the retired class it replaced)
- kind: system
- state: PAUSED (set aside by the owner; never offered or designed for unless the owner asks; never part of a movement section or test)
- lives: `crates/sim/src/bulwark.rs`; `crates/sim/tests/bulwark.rs`; [kit design](../../design/kits/bulwark.md); [bulwark v2](../../design/bulwark-v2.md); [bulwark spec](../../design/bulwark.md); [plan v2](../../design/plans/bulwark-v2.md); [0012](../../design/exploration/0012_bulwark_on_three_clicks.md); [gatekeeper retirement (what it replaced)](../../design/gatekeeper-retirement.md)
- needs: move-tables, defence-guard-dodge
- used by: (nothing player-facing: only `ALL_CLASSES` in sim tests)
- try: `cargo run -p sim --bin weight`

### kit-recruit
- is: the Recruit, the class a first-hour player starts as (an armed spear kit with its own moves and jump), advancing by explicit transitions to a class at a camp hunter
- aka: Recruit, the novice (salvage's Novice), starter class, spear, recruit_kit
- kind: system
- state: BUILT (the module `moves::recruit` exists; details of the current kit: state not verified beyond tests `recruit_kit.rs`, `recruit_jump.rs`)
- lives: `crates/sim/src/moves.rs` (`mod recruit`); `crates/sim/tests/recruit_kit.rs`; `crates/sim/tests/recruit_jump.rs`; [classes page](../classes.md); [first job](../intent/first-job.md); [brief 01 novice and looting](../../world/systems/brief-01-novice-and-looting.md)
- needs: move-tables, aiming, novice-recruit-kit
- used by: first-hunt-rules, class-advancement, fight-sheet
- try: `./scripts/test-all.py -p sim --only recruit_kit,recruit_jump`

### terrain-queries
- is: the only way to ask the ground anything: `arena::Terrain` (`near`, `around`, `along`, `resolve`, `ground_under`, `relief_at`, `ledge_near`, `hangs`), over one place or the whole valley map; a place's own `arena.solids` is never walked
- aka: Terrain, arena::Terrain, World::terrain(), arena, solids, ground_under, relief_at, floor_below, the ground, terrain questions
- kind: system
- state: BUILT (last changed 2026-12-31); `MAX_SOLIDS` 64 holds only for an arena fought on alone
- lives: `crates/sim/src/arena/mod.rs`; `crates/sim/src/arena/relief.rs`; `crates/sim/tests/arena.rs`; `crates/sim/tests/relief.rs`; [maps, valley and arenas](../places/valley-and-arenas.md); [code map: map](../code/sim-world/map.md)
- needs: atlas-plan, ray-math
- used by: heave-plates, aiming, harpoon-cart, burrow-surfacing (conceptual: the caller passes it a ground height read from here), arena-rim, drifts
- try: `./scripts/test-all.py -p sim --only arena,relief`

### atlas-plan
- is: the valley as one map of about forty places indexed in 16 m tiles (`atlas.rs`), the height function of the ground between places (`valley::land`, with steepness rules: steeper than `terrain_steepest` is a wall), the valley's layout and roads
- aka: atlas, Atlas, land, valley::land, height function, tiles, the valley, map, layout, the ground between places
- kind: system
- state: BUILT (atlas last changed 2026-12-31); every road and room is walked end to end by `tests/valley.rs`
- lives: `crates/sim/src/atlas.rs`; `crates/sim/src/valley.rs`; `crates/sim/src/valley/land.rs`; `crates/sim/src/valley/layout.rs`; `crates/sim/tests/valley.rs`; `crates/sim/tests/atlas.rs`; [atlas design](../../design/atlas.md)
- needs: ray-math
- used by: terrain-queries, land-mound, heave-plates (map-fixed pattern), arena-rim, underfall
- try: `./scripts/test-all.py -p sim --only valley,atlas`

### land-mound
- is: raised land from the height function (`valley::land::Mound`): ground added to whatever the land would be, a smoothstep hump, so every ground question has it with no change of its own. This is the smooth swell, NOT broken plates
- aka: mound, Mound, smooth swell, wave, the swell, raised land, tests/mound.rs, hill by height function
- kind: system
- state: BUILT (2026-12-18 per the test header). Trap: the owner (2027-01-02) rejected a smooth pressed-up crest for the pass breaker ("looks like a wave sim"): plates (`heave-plates`) are the thing to use there, not this
- lives: `crates/sim/src/valley/land.rs`; `crates/sim/tests/mound.rs`
- needs: atlas-plan
- used by: none yet
- try: `./scripts/test-all.py -p sim --only mound`

### arena-rim
- is: a fight's edge as land too steep to climb, rising off the outside of its walls (not a hedge or a tall box); on the map the land holds a room's rim up except at its own door
- aka: rim, Arena::rim, arena::rim, rim.rs, edge of a fight, edge.rs (the small-map ring rule)
- kind: system
- state: BUILT (rim.rs present; held by `tests/rim.rs`); last changed date not checked
- lives: `crates/sim/src/arena/rim.rs`; `crates/sim/src/edge.rs`; `crates/sim/tests/rim.rs`; [fight spaces](../../design/fight-spaces.md)
- needs: terrain-queries, atlas-plan
- used by: first-hunt-rules (the leash disc must be free of fence and wall / inferred)
- try: `./scripts/test-all.py -p sim --only rim`

### drifts
- is: boxes that move (a lift, a ferry, a moving wall) as a function of the frame number and nothing else: never in the snapshot or `shift`, raised into `Terrain` near fighters each frame, carrying their riders
- aka: drift, Drift, sim::drift, lift, ferry, moving box, carry_riders, Atlas::drifts
- kind: system
- state: BUILT (last changed 2026-12-31), held by `tests/drifts.rs`
- lives: `crates/sim/src/drift.rs`; `crates/sim/tests/drifts.rs`; [atlas design](../../design/atlas.md)
- needs: terrain-queries, atlas-plan
- used by: harpoon-cart (the same deck-carry idea / inferred)
- try: `./scripts/test-all.py -p sim --only drifts`

### fight-space-measure
- is: a fight space measured in the classes' own units (a reach of 25 m, a jump of 3.9 m, levels, structure, what moves you) rather than in metres; enforced for every versus stage
- aka: fightspace, fight spaces, reach and jump, the minimap of moves, koth levels
- kind: system
- state: BUILT (last changed 2026-12-31), enforced by `tests/fight_space.rs`
- lives: `crates/sim/src/fightspace.rs`; `crates/sim/src/bin/fightspace.rs`; `crates/sim/tests/fight_space.rs`; [fight spaces design](../../design/fight-spaces.md)
- needs: terrain-queries, move-tables
- used by: 
- try: `cargo run --release -p sim --bin fightspace`

### novice-recruit-kit
- is: what lies in the caravan's wreck and what the Novice carries: `Piece`, `Weapon`, `Armour`, `Carry`, the eight wreck pieces (weapons never break, armour wears, salves); `wreck.rs` is the read-only view the game uses (`Camp`, `offer_line`)
- aka: wreck, salvage, the Novice, Carry, offer_line, the wagon, the hulk (the wagon's shape is `underfall/wreck.rs`: a different file), HULK
- kind: system
- state: BUILT (both last changed 2027-01-02); weapons never break (owner, 2027-01-02). Trap: `crates/sim/src/underfall/wreck.rs` is only the wagon's solids, not this
- lives: `crates/sim/src/salvage.rs`; `crates/sim/src/wreck.rs`; `crates/sim/tests/salvage.rs`; `crates/sim/tests/wreck.rs`; [cut C](../../world/systems/cut-c.md); [code map: creatures and things](../code/sim-world/creatures-and-things.md); [brief 01 novice and looting](../../world/systems/brief-01-novice-and-looting.md); [cut A](../../world/systems/cut-a.md); [cut B](../../world/systems/cut-b.md); [bytes plan](../../world/systems/bytes-plan-novice-kit.md)
- needs: world-snapshot
- used by: kit-recruit, morph-creature, class-advancement, look-lights-and-pods (conceptual: the beacon lights a kit lying about, no code read)
- try: `./scripts/test-all.py -p sim --only salvage,wreck`

### camp-fire-rest
- is: at Harrowgate's camp a fighter may rest by the fire (on the ground, within reach, still, for a dwell): health filled, and the first hunt's animal is made whole at the same moment at any distance; not while fighting.
- aka: the fire's rest, the bonfire deal, rest at the fire, rest by the camp fire, the fire
- kind: system
- state: BUILT 2027-01-02 (the only full reset of the first hunt's animal besides a defeat); held by `crates/sim/tests/camp_fire.rs`; only while the hunt is laid, won or the plate is held, never in a course or mid-flash.
- lives: `crates/sim/src/fire.rs`
- needs: first-hunt-animal, bred-creatures
- used by: class-advancement, first-hunt
- try: the camp fire at Harrowgate; `./scripts/test-all.py -p sim --only camp_fire`.
