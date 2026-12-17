# Places for the creature generator: the Underfall and the Great Wood

Research, 2026-12-17. Read-only: no code or other docs changed. Scales are 0-100 as asked:
**light** 0 dark, 100 open sky. **water** 0 none, 100 open water. **cover** 0 bare, 100 dense.
**height** 0 flat, 100 sheer walls, ceilings or trunks. **food** 0 none, 100 rich. **footing** 0 hard
rock, 100 deep soft soil or mud (the burrower's end). Metres are map metres. "none stated" means the
docs and code say nothing.

**Conflicts, resolved 2026-12-17.** Two conflicts were open; the coordinator ruled on both.
1. **Light (resolved).** Ruling: the Underfall is roofed and gets no sunlight. Its light comes from two holes in
   the roof plus the roof crystals. The owner's 2026-12-16 ruling (`docs/world/roof/light-plan.md`,
   `crates/sim/src/underfall/roof.rs`) is the basis. `docs/world/creatures/web-underfall.md` assumed a sunlit Lip,
   Plunge and Fallfield with a moving shade; its Light section is corrected to the roof, and its sun-based
   districts, timeline and counts are marked as draft until the owner chooses their replacement. The numbers
   below follow the roof. Every web animal that needs sun or open sky is unsupported until the owner says otherwise.
2. **Carcass position (resolved).** Ruling: the code is right, at x 8-14, z 78 m. `docs/world/status/underfall.md`
   said (52, 70); corrected to match `crates/sim/src/underfall/layout.rs` `carcass()` (line 542, `(x0, z0) = (8, 78)`).

---

## 1. The Underfall (roofed, dark, wet pit under a waterfall)

| Field | Score | Reason | Source |
| --- | --- | --- | --- |
| light | 10 | Roof closes the sky except two holes: the great fall's (`rent::FALL_HOLE`) and the new one over the wreck. Light comes only through those, plus about 1265 crystal clusters on the roof (497 over water). | `crates/sim/src/underfall/roof.rs`, `rent.rs`, `crystals.rs`; `docs/world/roof/light-plan.md` |
| water | 75 | 0.7 m knee-deep shallows in a bowl about 70 m across at the herd's home, a 3 m lake, a 30 m deep pool under the great fall. Spray (`damp`) feeds the whole rim. Falls: great fall x -18..18 m, small fall x 56..64 m, both through rent notches. | `crates/sim/src/underfall/layout.rs` `land()` (about lines 205-245); `rent.rs` `FALLS`; `growth.rs` `damp` |
| cover | 45 | Bank cover at z 93-101 m: boulders in round layers, leaning rock pairs, reed beds, logs. The shallows and the basin floor are open. The roof is cover from above. | `crates/sim/src/underfall/cover.rs` `PROPS`, `SPOTS` |
| height | 85 | Lip face a sheer 45 m over the plain. Three 9 m ledges and a chimney, the only way back up (12 m). Roof underside 135 m, top 190 m (`SHELF_UNDER` = `LIP_Y` + 90). Back wall floor to roof at z 1150. Pool banks about 27 m at slope 1.3 or more. | `layout.rs` (`LIP_Y`, `SHELF_UNDER`, `ledges`, `CHIMNEY`); `roof.rs` `WALL_Z`; `lip.rs` |
| food | 35 | Lakestilts grazers on the lake mat. Carcass (ribs, a spine box) at about x 8-14, z 78 m, radius 8 m. Food arrives through the falls (what the fall throws down, the spill) and through the two holes, the only way in from the Shelf. Light-fed food (spore, midge) is now unsupported. | `layout.rs` `carcass()`; `growth.rs` `CARCASS`; `web-underfall.md` |
| footing | 25 | Rock and stone: the arena floor is `Stone`, the terraces are rock, boulders and scree lie on bare stone. Soft ground only in the shallows and reed beds. No loose soil is built; the Sinks (karst, loose soil) are design only. | `mod.rs` `ARENA` (`floor: Stone`); `growth.rs` `rock`; `web-underfall.md` (Sinks) |
| magic | none stated | No lore or magic element in the docs. Crystals are light, not a magic source. The owner's "magic place later" (`look/cover` `SHRINK`) is a different place. | `docs/world/roof/light-plan.md` |
| size | about 1100 x 1060 m | Pit x ±560 m, z -60..1000 m (crystals' `PIT_X`, `PIT_Z`), back wall at z 1150. Lip 260 m wide. The herd's bowl is 70 m across. | `crystals.rs` `PIT_X`, `PIT_Z`; `roof.rs` `WALL_Z`; `layout.rs` |
| edges and dens | | The Lip face and ledges, the lake's pool banks, the back wall, the mountainside. Brackenmaw den on the dry bank at herd home + (-44, -40) = about (-44, 85) m, above the fern edge (`DEN`, `mod.rs`). Chimney (0,12) is the one way up. Sinks and Stem are design only. | `mod.rs` `DEN`, `HERD_HOME`; `layout.rs` `CHIMNEY` |

**Creatures already living there (in the sim)**

| Species | Size | Diet and role | Source |
| --- | --- | --- | --- |
| Lakestilts (id 14, one pack, two kinds) | adult body 1.4 m, crown 3.6 m; young 1.8 m crown, 0.7 m body | grazer: lake mat, what the fall throws down. Herd home (0, 125) m | `docs/world/creatures/lakestilts.md`; `species` id 14; `mod.rs` `HERD_HOME` |
| Brackenmaw (id 16, hunter) | 5.5 m long | big-prey hunter for young Lakestilts. Ambush from the fern edge, one side-strike, slow feeding, den at the lake's edge | `docs/world/creatures/brackenmaw.md`; `mod.rs` `DEN`, `LOOP` |

**Creatures designed but not built** (`web-underfall.md`, not adopted): Motes 0.12 m (bell lights), Gloamgrub 0.1, Bellfrog 0.2, Pebblepup 0.3, Slingpods 0.4, Ribweaver 0.6 span, Basin toad 1.0, Swallowhog 1.0, Ledge-goat 1.0, Ringhounds 1.1 (pack of six, encircle), Frondgoat 1.2, Dimwing 1.5 span (ceiling-adjacent, light-driven), Drumbird 1.6, Ledge-lynx 2.2, Hookwing 2.4 span, Boneplough 3 (herds), Trapjaw 4, Husk 5, Dredger 5 (eel), Hangvine 8 (ceiling-hung snake), Quarrymother 8, Plungemaw 16 (deep pool), Sailwing 14 span (from the Shelf), Strider 40. Motes and Dimwing live off light; under the roof they need a new reason.

---

## 2. The Great Wood (beside Hearth, north-east of the Needle)

| Field | Score | Reason | Source |
| --- | --- | --- | --- |
| light | 70 | Open sky in the 400 m clearing (sky reach 760 m, warm glow). Under the crowns the light is patchy: an Elder's crown is 45% of its height (about 63 m radius at 140 m), a Strangler's 85% (about 85-94 m). The rim is open. | `crates/look/src/skies.rs` (`ArenaId::WOOD`); `crates/sim/src/arena/wood.rs` `GIANTS`, `crown()` |
| water | 0 | No water regions in the arena (`regions: &[]`, floor `Grass`). The river is crossed by the footbridge on the road, north of the clearing (x 65-77 m, z -6..-29 m, `BRIDGE`). No wet ground stated. | `wood.rs` `ARENA`, `BRIDGE`, `CLEARING` |
| cover | 65 | Fourteen giants: seven Sentinels, four Elders, three Stranglers, trunks 13-20 m across (radius 650-1000 cm). Prop roots, cairns, bridges (limbs meeting). The bare clearing floor has no boulders, reeds or logs in the sim. **There is no forest grid here:** `valley::layout` `WOODS` lists only Mouth, Bank, Shelves, Pinewood, Saddle. Whatever `teeming-by-rule.md` says of "the Wood's forest" does not apply to this arena. | `wood.rs` `GIANTS`; `valley/layout.rs` `WOODS` (lines 258-264) |
| height | 95 | Trunks 100-200 m tall (`height` 10000-20000 cm), a stepped branch spiral, bridges, a landing 36 m up, ladders, hoists on most Sentinels. Vertical surface everywhere: trunks, branches, crowns. | `wood.rs` (`ways_up`, `LANDING_UP`); `docs/design/valley.md` §1a |
| food | 30 | A Hornback herd grazes the clearing grass at the Wood's Edge (`WOODS_EDGE_WALK`, one body in the range table). No carrion, fruit, falls or other food is stated for the Wood. Food arrival: none stated. | `valley/ranges.rs` `RANGES[0]`, `WOODS_EDGE_WALK`; `docs/design/creatures/hornback.md` |
| footing | 60 | Grass floor (`Material::Grass`); "a floor of moss and roots" in the design; roots follow the land, half buried, further downhill than up. Soft enough for a burrower near the trunks, roots underfoot elsewhere. | `wood.rs` `ARENA` (`floor`); `docs/design/exploration/0019_spire_wood_and_the_deep.md` §2b; `trees::roots` |
| magic | none stated | None in the docs. The trees are grown by a procedural generator (pipe model, space colonisation), not lore. | `docs/design/valley.md` §1a; `crates/sim/src/valley/trees.rs` |
| size | 460 x 430 m (clearing about 400 m) | Place bounds x ±230 m, z -570..-140 m. Clearing radius 90-210 m (`CLEARING`). The road enters from the north-east. | `wood.rs` `ARENA.bounds`, `CLEARING`, `WAY` |
| edges and dens | | The clearing rim, where the giants stop and their crowns overhang. The herd's walk is at the entrance (about x -90..-20 m, z -165..-205 m). Dens: none stated. | `wood.rs` `WAY`; `ranges.rs` `WOODS_EDGE_WALK` |

**Creatures already living there (in the sim)**

| Species | Size | Diet and role | Source |
| --- | --- | --- | --- |
| Hornback herd (id 2), range "Wood's Edge" | a cow about 1.5 m/s grazer; the bull 3.2 m at the shoulder, 4.5 m long | grazer; runs if you start something; the bull defends the herd | `ranges.rs` `RANGES[0]` (bodies 1); `docs/design/creatures/hornback.md` |

No other creature is roamed in the Wood. The valley's other ranges (Gnawers, Pair, Ridgeback, Galewing, Mantis) are in other places.

---

## 3. Grid proposal for the generator

**Size bands** (body length or height, metres):
- tiny: under 0.3 m
- small: 0.3 to 1 m
- medium: 1 to 3 m
- large: 3 to 6 m
- huge: over 6 m (Quarrymother 8, Plungemaw 16, Strider 40 are the existing examples)

**Diets:** plant (grazer or browser), scavenger, small-prey hunter, big-prey hunter, filter/grazer (feeds from water).

**Fighting:** flees, ambush, charge, ranged, swarm, armour/turtle.

That is 5 x 5 x 6 = 150 cells. Each place fills the cells below. The place with the most gaps is the Underfall, because it has no open sky and no sunlit food.

**Underfall: fill these (the roof makes the demand)**

| Cell | Creature idea | Why this place |
| --- | --- | --- |
| tiny, scavenger, swarm | Carcass-fed mite swarm, in the carcass's lee | Carcass at x 8-14, z 78 m; the only food source that is not light-fed |
| small, scavenger, flees | Blind floor scavenger that works by touch and water | Dark pit; the carcass and the shallows; a flee from the Brackenmaw's side |
| small, small-prey hunter, ambush (wall clinger) | Clings to the Lip face, the ledges and the chimney, drops on a passer-by | 45 m face, 9 m ledges, 12 m chimney: the vertical surfaces clingers need |
| medium, small-prey hunter, ambush (ceiling ambusher) | Hangs from the roof's crystal clusters and drops onto a body | Roof underside 135 m, crystals as cover; fills the "crystals as light and ambush" niche |
| large, big-prey hunter, ambush (water) | Deep-pool ambusher: pulls a body off the bank, the way Dredgers do | 3 m lake, 30 m pool under the fall; only the Dredger and the Plungemaw are built or designed here, so check overlap before adding a fourth |
| small, filter/grazer, swarm | Shallow-water filter feeder in the spray | Damp and spray field; the shallows; fills the filter/grazer gap |

**Great Wood: fill these (the trees and the clearing make the demand)**

| Cell | Creature idea | Why this place |
| --- | --- | --- |
| large, plant, flees | Fast grazer of the clearing grass, bolts to the trunks | Clearing grass; Hornback already fills medium-large charge, so this is the flee cell |
| huge, plant, armour | Slow browser on the root-buttresses, turtle-shelled | Giant trunks and roots; the only huge body the Wood's scale can hold |
| small, small-prey hunter, ranged | Branch-dwelling spitter that hits a body on a limb from above | Trunks 100-200 m, branch spirals, bridges: height is the main feature |
| small, scavenger, swarm | Leaf-litter and deadwood swarm feeding on fallen crown debris | Moss and roots floor; no carrion is built, so this is the cheap food cell |
| large, big-prey hunter, ambush | Stalks from a trunk or a Strangler's prop roots, drops on a body in the open | Stranglers' prop roots; fills the ambush cell the Wood lacks |

**Shared cells, do not fill twice:** the Hornback herd already covers large/medium, plant, charge for the Wood. A new Wood grazer should be a flee (above), not another charge.

---

## 4. Open points for the owner

1. **Resolved 2026-12-17: the roof rule wins.** Ruling: the Underfall is roofed and gets no sunlight; its light is the two holes plus the roof crystals. The sunlit districts (Lip, Plunge, Fallfield) in `web-underfall.md` are withdrawn as draft. Light-driven food items stay unsupported until the owner names replacements.
2. **Resolved 2026-12-17: the code is right.** Ruling: the carcass is at x 8-14, z 78 m, per `crates/sim/src/underfall/layout.rs` `carcass()` (line 542). `growth.rs` `CARCASS` (line 254) at (11, 78.5) with radius 8 m agrees. The (52, 70) in `status/underfall.md` was wrong and is corrected.
3. Wood fauna: the Wood's Edge range has one Hornback body in the table, but the herd in the low-meadow arena is 8 cows and a bull. Confirm which count the Wood should have.
4. Owner, 2026-12-15 (`status/underfall.md`): "the columns are trees whose top branches canopy the Underfall." Not found in the sim; treat as unbuilt.
