# Code map: `crates/game`, places and the picture

Everything that draws where the fight is. Paths are under `crates/game/src/`; the number is lines.
Back to [game.md](../game.md). Design: [forms](../../../design/forms.md),
[atlas](../../../design/atlas.md), [painting](../../../design/painting.md). Subject pages:
[places](../../places.md), [look and sound](../../look-and-sound.md). All BUILT unless said.

## Loading, land, boxes

| File | What it holds (main items) |
| --- | --- |
| `stream.rs` 2363 | Distance loading: only what is near the camera is drawn (`Stream`, `stream`, per-frame budgets). [atlas.md](../../../design/atlas.md). |
| `land.rs` 1257 | The valley ground as one mesh per map tile, and its trees (`tile_mesh`, `ground_at`). |
| `country.rs` 245 | A land drawn the bowl's way, face by face (the bowl and the hunters' camp). |
| `storey.rs` 292 | Which Underfall storey (pit or bowl) is drawn, from the eye's height (`Storey`, `write`). |
| `load.rs` 286 | Builds the dear things a few per frame under the opening's cover. |
| `opening.rs` 262 | The cover a new player sees until the world is assembled (`Hold`). |
| `forms.rs` 2775 | **What a box is drawn as**: `form_of` (material and shape to Form), masonry, dyke, logs, columns, islands (`Kit`). |
| `shapes.rs` 1365 | Meshes carrying the accent in vertex colours: rocks, rock columns, ground grids, cliffs. |
| `forms/` | The Underfall's own forms, one file each: `bark` (great trunk), `bluff` (the Lip), `cavern` and `pitroof` and `pitcrack` and `throat` (the roof and its holes), `lid`, `fallwall`, `ledge`, `climb`, `stone` (jump course), `field`, `summit`, `rubble` (broken stone heaps), `shore`, `trail` (what lies on the dry bank), `limb`, `growth.rs` with `growth/{trees,shapes}`. |
| `growth.rs` 462 | Underfall plants and stones built by chunk, near and far forms. |
| `grove.rs` 548 | The valley's grown giant trees as wood and leaf meshes. |
| `empties.rs` 212 | Mends any empty mesh (WebGL stops on one). |

## Arenas and set pieces

| File | What it holds |
| --- | --- |
| `arenas/mod.rs` 1615 | How each arena is drawn from the simulation's boxes: `dress` (floor, solids, dressing), `Sun`, `Skylight`, moving drifts (`move_drifts`). |
| `arenas/{climb,stages,broodmother,sandmaw,veilstalker,mireback,pair,hornback,mantis,galewing,warden,siegeshell,gnawers,range,proving_ground}.rs` | One arena's dressing each; nothing in them collides. |
| `town.rs` 1064 | Hearth: houses, inn, bell tower, stalls, props, from `sim::arena::hearth`. |
| `camp_wall.rs` 643, `camp_things.rs` 650, `camp_grass.rs` 155 | The hunters' camp: city wall, what stands in the yard, grass. |
| `bowl_ground.rs` 651, `bowl_grass.rs` 319, `bowl_trees.rs` 248, `bowl_holes.rs` 944 | The bowl over the Underfall pit: ground, grass, trees, the two torn holes. |
| `dens.rs` 240 | Den mouths of bred kinds ([marks.md](../../../world/creatures/marks.md)). |
| `valley.rs` 445 | Seams, waystones, updrafts. [valley.md](../../../design/valley.md). |
| `scale.rs` 327 | Things of known size and haze for the Underfall's first view. |
| `falls.rs` 236 | The valley waterfall (curtain, streaks, foam). |

## Water, light, sky

| File | What it holds |
| --- | --- |
| `river.rs` 1309 + `river.wgsl` | The bowl's flowing river. |
| `greatfall.rs` 401 + `greatfall.wgsl` | The Underfall's two falls. |
| `splash.rs` 547 | Splashes, bubbles, swimmer's spray. |
| `sky.rs` 284 | Puts `look::sky` on screen: dome, haze, `weather`, `follow`. |
| `cave.rs` 112 | Turns the sun off under the Underfall roof ([light-plan](../../../world/roof/light-plan.md)). |
| `crystal.rs` 1264 | The roof's crystals: shards, halos, the lights they cast. |
| `lightwell.rs` 668 + `light.wgsl` | Daylight shafts down the two holes. |
| `climblight.rs` 1711 | The lights of the one-minute climb (slabs, rests, stones). |
| `onelight.rs` 269 | One-lamp lighting for the browser. |
| `still.rs` 718 + `still.wgsl`, `skin.wgsl` | The still world's sun shadow, drawn once; the fighters' skin reads it. |

## Surfaces and passes

| File | What it holds |
| --- | --- |
| `paint.rs` 551 + `paint.wgsl`, `paint_prepass.wgsl` | The one material for standing things (vertex colour, lit): `Paint`, `PaintKey`. |
| `splats.rs` 720 + `splats.wgsl` | Brush strokes placed per tile, drawn as quads ([0020](../../../design/exploration/0020_brush_splats.md)). |
| `wash.rs` 612 + `wash.wgsl` | The painted looks' screen passes (`--look`). |
| `governor.rs` 204 | Lowers the brush's resolution when frames run long. |
| `outline.rs` 397 + `outline.wgsl` | The line round everything, a screen pass (not on WebGL2). |
| `window.rs` 192 + `cut.wgsl` | See-through window on things the camera passes through. |
| `cover.rs` 1042 + `cover.wgsl` | Grass, sedge, reeds, flowers, drawn only ([budget](../../../world/ground/cover-budget.md)). |
| `warm.rs` 318 | Compiles every pipeline at start (`WarmPlugin`, `prime::<M>`). |
| `squeeze.rs` 162 | Compresses character textures. |
| `profile.rs` 436 | `--profile` readout and the measuring switches. |

## What fights put on the ground

| File | What it holds |
| --- | --- |
| `ground.rs` 584 | Floor hazards, any species, from the simulation's list. |
| `spoor.rs` | [Footprints, skids, fractures and spray](../../look-and-sound.md#generated-creatures-in-contact) in a shared mesh with quills and thrown strikes. |
| `signs.rs` 204 | A species' own floor signs (charge lane, guard's no). |
| `hill.rs` 169 | King of the Hill capture discs ([versus](../../../design/versus.md)). |
| `heave.rs` 423, `earth.rs` 290, `heavedust.rs` 298 | Broken ground: plates, thrown earth and trees, dust ([0046](../../../design/exploration/0046_ground_that_breaks.md)). |
