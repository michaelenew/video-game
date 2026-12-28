# Explorations (`docs/design/exploration/`)

Working notes: the argument behind a decision, with measurements. They are not specifications;
where one and a specification differ, the specification wins. Their own index is
[SUMMARY.md](../../design/exploration/SUMMARY.md) (longer, and behind in two rows). Dates are
2026. "Built" means the note or its specification says so; no play by a person unless said.

| Note | Question | Conclusion | Built? |
| --- | --- | --- | --- |
| [0001](../../design/exploration/0001_control_budget.md) | How many abilities can the hands reach? (09-29) | Buy depth by context before breadth by keys. | Partly; overtaken by three clicks |
| [0002](../../design/exploration/0002_elementalist_full_kit.md) | A full Elementalist kit (09-29) | Every button a verb; a proposal to prune. | SUPERSEDED BY 0004 |
| [0003](../../design/exploration/0003_elementalist_what_it_looks_like.md) | What would those moves look like? | Prose feel targets. | HISTORY |
| [0004](../../design/exploration/0004_elementalist_space_into_damage.md) | What is her reward for spacing? (09-30) | Hold-to-charge: distance becomes damage. | Built (elementalist-v2) |
| [0005 net](../../design/exploration/0005_open_world_netcode.md) | Rollback in an open world without a server? | Overlapping checksum regions. | Built (regions.md) |
| [0005 sound](../../design/exploration/0005_sound.md) | How can the game have sound? | Derive it from numbers; record nothing. | Built 10-08 (sound.md) |
| [0006](../../design/exploration/0006_valley.md) | A wider world for two friends? | One climbing line from a town. | Built (valley.md); valley now scrap |
| [0007](../../design/exploration/0007_core_kits.md) | Can every class use the Champion's grid? | Button is identity, row is situation. | Proposals; taken up by 0008-0012 |
| [0008](../../design/exploration/0008_elementalist_on_three_clicks.md) | Elementalist on three clicks | Raise, fire pillar, air ball. | Built 10-09 |
| [0009](../../design/exploration/0009_blood_mage_on_three_clicks.md) | Blood mage on three clicks | My blood, your blood, utility. | Built 10-09; SUPERSEDED BY 0015 |
| [0010](../../design/exploration/0010_dual_mage_spells.md) | Dual mage spells | Spells on the clicks. | Built 10-09; SUPERSEDED BY the spellbook |
| [0011](../../design/exploration/0011_shadow_reaver_on_three_clicks.md) | Reaver on three clicks | First grid. | SUPERSEDED BY 0013 |
| [0012](../../design/exploration/0012_bulwark_on_three_clicks.md) | Bulwark on three clicks | Strike, weight, guard. | Built 10-10; class off roster |
| [0013](../../design/exploration/0013_shadow_reaver_dual_blades.md) | A dual-blade Reaver | Finishers, throws, shadow. | Built 10-10; 0014 wins where they differ |
| [0014](../../design/exploration/0014_shadow_reaver_marks_and_throws.md) | Marks and throws | Blades mark, only finishers cash. | Built 10-12 |
| [0015 blood](../../design/exploration/0015_blood_mage_blaster.md) | Blood mage as blaster | Held tiers paid in health; stains. | Built 10-12; SUPERSEDED BY 0016 |
| [0015 champion](../../design/exploration/0015_champion_momentum_and_the_charge.md) | Why did his third hit never land? | Braced Rush, the Beat, momentum. | Built 10-12/13 |
| [0015 dual](../../design/exploration/0015_dual_mage_spellbook.md) | An MMO spellbook at melee range | The click is what a spell is cast on. | Built 10-12; mostly SUPERSEDED BY 0037 |
| [0016 blood](../../design/exploration/0016_blood_mage_thralls_and_the_well.md) | The blaster snowballs: what instead? | Uniform stains, thralls, the Well. | Built 10-13; later layers 0021, 0038 |
| [0016 dual](../../design/exploration/0016_dual_mage_controls.md) | What is missing from her hands? | Ball autos, the hop, tap or hold. | Built 10-12/13; partly kept by 0037 |
| [0017](../../design/exploration/0017_dual_mage_imagery.md) | Where could she come from? | A sourcebook. | Nothing built from it |
| [0018](../../design/exploration/0018_crowds.md) | A world of any size with no server? | Cells, leaders, a slow aggregate. | Simulation half built 10-14 |
| [0019](../../design/exploration/0019_spire_wood_and_the_deep.md) | Make the valley a place to play in | Spire, Great Wood, Deep, ranges. | Built 10-15; valley scrap |
| [0020](../../design/exploration/0020_brush_splats.md) | A brushed look at little cost? | Strokes as screen-sized quads. | Built 10-16; opt-in |
| [0021](../../design/exploration/0021_blood_mage_territory.md) | Blood mage as territory | Her ground; stronger on it. | Built 10-18; 0038 on top |
| [0022](../../design/exploration/0022_crossbreeding.md) | A creature as a genome | A deterministic builder and crossing. | Built 10-18 (`sim::breed`); the base of the generator |
| [0023](../../design/exploration/0023_roaming.md) | Creatures that leave their range | Dens, chases, walking home. | Built 10-19 |
| [0024](../../design/exploration/0024_a_character_done_properly.md) | One character done properly | Built by script from a CC0 body. | Built 10-20 |
| [0025](../../design/exploration/0025_painted_in_motion.md) | A painted character that can turn | Stroke particles on the skin. | Built 10-21 behind `--painted-cast` |
| [0026](../../design/exploration/0026_gear_tiers.md) | Four gear tiers | Silhouette, then material, then light. | Art samples only |
| [0027](../../design/exploration/0027_contours.md) | Parts shaped like what they are | Contoured cylinders grown on bones. | Built (Ridgeback); owner not satisfied, see 0030 |
| [0028](../../design/exploration/0028_distant_detail.md) | Memory and cost of far things | Levels of detail from the skeleton. | Built |
| [0029](../../design/exploration/0029_networking_at_scale.md) | Networking for a world | Three tiers by distance; peer to peer only, eight to a fight. | Plan (10-25); the load harness is built, the rest not verified |
| [0030](../../design/exploration/0030_a_target_body.md) | What should the grown body aim at? | A hand-formed Ridgeback target. | Built as art (10-23) |
| [0031](../../design/exploration/0031_two_more_targets.md) | Two more targets | Galewing and Mantis; parts taught by rule. | Built 10-24 |
| [0032](../../design/exploration/0032_growing_crossbreeds.md) | Grow crossbred skeletons | How growing works and where it fails. | Built 10-24 |
| [0033](../../design/exploration/0033_hand_edited_crossbreeds.md) | Edit crossbreeds by hand, teach the breeder | Six kinds of edit. | Built; its results rejected, see 0034 |
| [0034](../../design/exploration/0034_bodies_that_can_move.md) | Can the bred bodies walk? | Judge walking, not stills; a stride test. | Built 10-26 |
| [0035](../../design/exploration/0035_bred_as_the_game_breeds.md) | Do randomly bred bodies move? | 53 of 240 failed; rules until all pass. | Built 10-27 |
| [0036](../../design/exploration/0036_spreading_people_out.md) | Why do people clump? | A moving hill, then beacons. | Owner chose the five-point Kilnworks (built 11-03); rest open |
| [0037](../../design/exploration/0037_dual_mage_the_razor_edge.md) | Dual mage's v1 | Her magic is aimed at her. | Built 11-04; see dated notes in dual-mage.md |
| [0038](../../design/exploration/0038_blood_mage_the_world_bleeds.md) | Blood mage's v1 | Whatever she cuts bleeds and grows. | Slice 1 built 11-04, reworked from play to 11-07 (kit); later slices not verified |
| [0039 advancement](../../design/exploration/0039_class_advancement.md) | Novice, then subclasses (12-15) | Ideas and the owner's first answers. | Not built |
| [0039 lives](../../design/exploration/0039_many_lives.md) | Far animals cheaply (12-07) | Two designs, a spike to choose. | The Meadow is built (decision 0007) |
| [0040](../../design/exploration/0040_reaver_setups_and_cash_ins.md) | Reaver as setup assassin (12-15) | Full tally bursts; the Sentence. | Built |
| [0041](../../design/exploration/0041_the_ability_layer.md) | Bigger abilities over the clicks (12-20) | Each priced in a currency. | Layer not built; one ability a class exists (12-26) |
| [0042](../../design/exploration/0042_ability_concepts/README.md) | Three abilities a class, with art (12-22) | Concepts; late means big. | Not built, nothing decided |
| [0043](../../design/exploration/0043_the_minecraft_problem.md) | Why does combat feel one-dimensional? (12-23) | Six possible causes and tests. | Untested |
| [0044](../../design/exploration/0044_inspirations_in_play.md) | What the references become (12-23) | A ladder of kinds; the moves are a direction. | Not built; its caravan premise is old |
| [0045](../../design/exploration/0045_rooms_you_come_and_go_from.md) | Walk in and out of rooms (12-23) | Five faults; an order to build. | Not built but one fix |
| [0046](../../design/exploration/0046_ground_that_breaks.md) | Ground broken by a burrower (12-26) | Fixed cracks; the path opens them. | Steps 1-4 in part, behind `--heave` |
| [0047](../../design/exploration/0047_the_game_told_in_prose.md) | The game told in prose (12-28) | A narrator, its body sister and a cheap reader; the first slice. | A plan; nothing built |
