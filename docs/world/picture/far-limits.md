# What limits how far the game draws (2026-12-06)

A researcher's inventory, read from the code at the line's head that day; not run. `cg` = `crates/game/src`. It is the brief every far-view worker starts from.

## The limits, nearest first

| Limit | Value | Where | What it does |
| --- | --- | --- | --- |
| Shadows | Bevy's 4 cascades to 150 m (1 on the browser); the valley's baked still-world map is 400 m square, desktop only | default; `cg/still.rs:57` | Past ~200 m nothing casts a sun shadow -- so the Shelf's shade on the basin cannot come from shadows as they are |
| Painted looks' sky test | `lens.w = 450` | `cg/wash.rs:189,227`; `cg/wash.wgsl:305-309` | Any pixel past 450 m is "sky": the wash paints sky strokes over far land and skips its haze, shading and edges. The least obvious blocker |
| Sky dome | radius 480 m, rides the camera, unfogged | `cg/sky.rs:24` | Must stay inside the far plane |
| Stream | places/boxes/giants `REACH = (160, 600)`, land `LAND_REACH = (300, 700)`, `SLACK = 60` | `cg/stream.rs:42,47,830,878` | Nothing exists past it; the sky reach is clamped to 600 even where the arena's fog reaches 1200 |
| Build throttle | 3 ms a frame, 48 boxes, 24 tiles, restream every 6 m | `cg/stream.rs:50,55,67,826` | How fast a far edge fills in |
| Land detail | 1 m cells to 90 m, 2 to 200, 4 to 380, then 8; past 200 m, 4x4 tiles merge into 64 m blocks | `cg/land.rs:27-37`, `cg/stream.rs:837,846` | No tier coarser than 8 m cells or bigger than 64 m |
| Giant trees | levels at 100/250/450 m, last level still 65k-300k triangles each | `cg/grove.rs:129` | Too heavy to draw at kilometres |
| Fog | Bevy linear `DistanceFog`, start = 0.22 x reach, end = reach, colour = the sky's horizon; reach per arena 110-1200 m, default 900 | `look/src/sky.rs:47,173-175`, `look/src/skies.rs`, `cg/sky.rs:142-155` | A flat fade to one colour; everything past the end is that colour |
| Outlines | fade with the same fog | `cg/outline.rs:149-152` | |
| Far plane | Bevy default 1000 m (reversed, infinite depth -- `far` only culls) | `cg/main.rs:2678` | Past 1 km everything is culled. Depth precision is not a problem at 3 km |

## Haze

Two stacked: Bevy's flat linear fog on everything painted (`paint.wgsl:576`), and on the desktop's painted looks a real aerial perspective in the wash (`cg/wash.wgsl:497-510`, `look/src/wash.rs`) -- exponential, thinning with height, tinted -- but only on pixels nearer than 450 m. **The browser has no wash, outlines, prepass, splats or baked shadow**: only the flat fog.

## Building blocks

No impostors, billboards or far layer exist. There are: land blocks, merged far boxes, giant tree levels, flat masonry (`forms::build(near)`), splat stroke levels down to 64 m strokes (any distance). The waterfall (`cg/falls.rs`) is 22 m, table-driven from `sim::arena::waterfall`, translucent streaks, no levels. Creatures are procedural (`beast.rs`), not streamed: drawn wherever the simulation puts them, subject only to the far plane and fog. Sleeping valley creatures (`sighted.rs`) are a pool of 10 bodies.

## Measuring

`--profile` (`cg/profile.rs`): frame time, entities, visible meshes, GPU mesh MB, streamed counts, memory, per-pass GPU times where supported, every pipeline as asked; switches `--cascades`, `--shadow-reach`, `--no-wash` and so on. Headless frame time under lavapipe is ~150 ms and says nothing about speed; counts are dependable. Camera: `SHOT_EYE=x,y,z,tx,ty,tz` anywhere; `SHOT_AT`, `SHOT_YAW`, `SHOT_PITCH` for the fighter's own camera; `SHOT_BARE=1` hides the HUD.

## The target view (the Underfall lead, rough, 2026-12-06; corrections due in 2-3 days)

Eye on the Lip ~120 m above the lake, looking level across the basin toward the great fall. Shelf edge ~900 m off horizontally, underside ~330 m above the lake (~210 m above the eye): looking level it fills the top third of the frame. The fall: off that edge, ~330 m tall, landing 700-800 m away, mist at its foot. Lake from ~250 m out and below to the fall. Waders 3-4 m tall at 250-350 m. Strider 40 m at the shoulder, 85 m to the raised head, 110 m long (corrected the same day; ferns 25-30 m), walking 600 m to 1.5 km away; first screenshot ~1 km off, side-on. Far rim ~1.5 km. Bright day, with the shade -- a band a few hundred metres wide -- across part of the far basin, so lit and shaded ground both show.
