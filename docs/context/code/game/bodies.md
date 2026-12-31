# Code map: `crates/game`, bodies and effects

Fighters, creatures and what their blows look like. Paths are under `crates/game/src/`; the number
is lines. Back to [game.md](../game.md). Subject pages: [creatures](../../creatures.md),
[drawing and grown skins](../../creatures/drawing.md), [classes](../../classes.md),
[look and sound](../../look-and-sound.md) (characters, hits). All BUILT unless said.

## Fighters

| File | What it holds (main items) |
| --- | --- |
| `models.rs` 369 | The five classes as skinned glb models (`ModelsPlugin`, `spawn`, `pose`); the Bulwark is still the mannequin. [0024](../../../design/exploration/0024_a_character_done_properly.md). |
| `coat.rs` 217 | The Reaver's coat tails on springs. |
| `ink.rs` 127 + `ink*.wgsl` | Her shadow drawn in ink. |
| `brushwork.rs` 924 + `.wgsl` | `--painted-cast` strokes riding the skin ([0025](../../../design/exploration/0025_painted_in_motion.md)). |
| `hunter.rs` 521 | The dying hunter on the Underfall wake ledge (drawn only). |
| `inspect.rs` 182 | F6 close look. |
| `ascend.rs` 241 | The moment a Novice takes a class ([top-reward](../../../world/systems/top-reward.md)). |
| `pod_stopgap.rs` 147 | STOPGAP for the three glide pods; to be thrown away whole. |

## Class abilities and weapons (the rest of the effects are in [main-rs.md](main-rs.md))

| File | What it holds |
| --- | --- |
| `bear.rs` 970 + `bear.wgsl` | Champion's Bear. |
| `twinlance.rs` 630 | Dual mage's Twin lance. |
| `vise.rs` 569 | Elementalist's Vise. |
| `thorns.rs` 664 | Blood mage's Thorns. |
| `lever.rs` 738 | Reaver's Lever. |
| `marks.rs` 980 | Reaver's marks on a body ([0040](../../../design/exploration/0040_reaver_setups_and_cash_ins.md)). |
| `claimed.rs` 330 | Blood mage's ground as one surface. |
| `fx.rs` 1231 | Effect piece shapes and skins: flame, rubble, wind, thorns, droplets, textures. |
| `blades.rs` 305 | Meshes for the Reaver's shadow blades and shuriken. |
| `swing.rs` 591 + `swing.wgsl`, `slash.rs` 320 | Trails behind blades and dashes (`emit_champions`, `emit_scythes`). |

## Hits

| File | What it holds |
| --- | --- |
| `hitfx.rs` 1320 | The struck body shows the blow: cut line, rings, tint, shove (`HitFxPlugin`); same for fighter and creature. [hits](../../../world/hits/README.md). |
| `hitfx/thrust.rs` | Contact point for a hand thrust on a generated body. [Den comparison](../../places/underfall-exchange.md#seeing-the-spear-land). |
| `hits.rs` 349 | Damage numbers and crosshair answer (`--hits`), painted by egui. |
| `impact.rs` 371 | The Reaver's blow landing: flash, ring, ink spray. |
| `scrape.rs` 288 | Dust off a wall slide or wall jump. |
| `flash.rs` 435 | An animal of light's flash telegraph. |
| `glint.rs` 170 | Screen-edge bar when an off-screen creature winds up. |

## Creatures

| File | What it holds |
| --- | --- |
| `beast.rs` 1717 | Any species drawn from its table (boxes on the rig, marks, overlay, floor signs, veil, installs glb models). |
| `species/` | One `Look` per species (paint and its own decorations): `ridgeback`, `galewing`, `mantis`, `pair`, `hornback`, `mireback`, `sandmaw`, `broodmother`, `veilstalker`, `siegeshell`, `gnawers`, `gnats`; `mod.rs` is the table. |
| `critters.rs` 662 | Small pack bodies, any species, boxes as the hit test sees them. |
| `waders.rs` 537, `far_waders.rs` 565 | The Lakestilts as skinned birds; the far herds as one shape each. |
| `brackenmaw.rs` 1057 | The Brackenmaw's grown body ([doc](../../../world/creatures/brackenmaw.md)). |
| `sighted.rs` 155 | Sleeping valley creatures seen from afar. |
| `quarry.rs` 679 | The quarry's tail ([design](../../../world/creatures/quarry/design.md)). |
| `veil.rs` 301 | What the Veilstalker touches: tracks, paint, breath, quills. |
| `cart.rs` 1177 | The war sledge ([staging](../../../world/intro/staging.md)). |
| `targets.rs` 967, `course_signs.rs` 60 | Challenge-course targets and their running-out bars. |

## Grown bodies and bred creatures

Details and states: [creatures/drawing.md](../../creatures/drawing.md).

| File | What it holds |
| --- | --- |
| `wild.rs` 1223 | The Underfall's bred creatures as boxes, coats from genes, swarm mites (`place`, `place_mites`, `place_slabs`). |
| `bredskin.rs` 1492 | Baked grown skins: `BAKED` rows (3, 4, 7, 17, 24, 25, 26, 29, 31), bake, load, joints (`BredSkinPlugin`). |
| `bred.rs` 1235 | Genome to anatomy for growing (`anatomy_of`), extra detail `fleshed`, crossbreed stage `lines`. |
| `grown.rs` 2205 | Grows a smooth body over a species table (`grow`, `Anatomy`, sinew, colour). |
| `contour.rs` 634 | The shape each part is grown in. |
| `horns.rs` 748, `carapace.rs` 276, `anatomy.rs` 751 | Horns and claws, armour, and the Galewing and Mantis parts, by rule ([0030](../../../design/exploration/0030_a_target_body.md), exploration 0031). |
| `touch.rs` 310 | Hand edits to a crossbreed stage ([0033](../../../design/exploration/0033_hand_edited_crossbreeds.md)). |

## The morph, the wreck, what you carry

| File | What it holds |
| --- | --- |
| `keep.rs` 1383 | Eggs, trophies, the morph at heel, the bag screen (`B`). |
| `bag.rs` 341 | Carried items and each seat's morph: this game's own, not in the shared world. |
| `heel.rs` 238 | Where each morph walks. |
| `meal.rs` 526 | A morph's meal, seen and heard. |
| `novice.rs` 464 | `--novice`: wreck salvage ([cut-c](../../../world/systems/cut-c.md)). |
| `tended.rs` | `--morph` (on in Play): the parts lying about and the text; no cage and no ball since 2026-12-28, the body is `keep::place_morphs` ([morph-in-play](../../../world/systems/morph-in-play.md)). |
| `morph_pop.rs` | A meal you cannot miss: a magenta ring and column of light, no text. The local camera uses `meal::pull_in_request` and `view::meal_camera::focus` for a 72-tick close-up on a nearby companion. The new eye passes a separate check against low walls, nearby trunks and ground (`view::camera::clear_eye`). Camera motion leaves player aim alone. Changing character clears old bursts. Check framing in dusk. |
| `thread.rs` 338 | The wounded hunter's blood and drag trail (shapes in `view::thread`). |
