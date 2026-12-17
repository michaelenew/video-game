# The Underfall's roof (2026-12-16)

Pictures from branch `roof`: `--underfall`, champion, `DEMO=0`, Xvfb and lavapipe,
`SHOT_IDLE` with `SHOT_IDLE_EXTRA=200`. 1 is the default start view; 2 is
`SHOT_PITCH=1.1` from the spawn; 3 is `SHOT_AT=0,470,100 SHOT_FACE=90 SHOT_PITCH=0.8`;
4 is `SHOT_AT=0,330,100 SHOT_FACE=90 SHOT_PITCH=0.25`; 5 is the same spot with
`SHOT_YAW=4.7124`. (Pictures 1-5 were taken with the back wall at z 1010; it is now
at 1150, which these views do not see.) The roof is drawn, for now, as plain rock
boxes (dark, blocky); the lid's own mesh is unchanged.

## Light, step 1 (Look developer, 2026-12-16)

Pictures `light1_*_before.png` / `_after.png`, from `--novice` (Xvfb, lavapipe, `DEMO=0`):
`open` is `SHOT_OPEN` from the Novice's start; `fight` is
`SHOT_AT=-20,100,100 SHOT_BRACKEN=-20,122,270 SHOT_YAW=1.57 SHOT_FRAME=60 SHOT_IDLE_EXTRA=100`
(the bank, the fighter and the Brackenmaw in frame); `newhole` is `SHOT_PITCH=1.1` from the
spawn; `fall` is `SHOT_AT=0,470,100 SHOT_FACE=90 SHOT_PITCH=0.8`; `middle` is
`SHOT_AT=0,330,100 SHOT_FACE=90 SHOT_PITCH=0.25`; `terrace` is
`SHOT_AT=-40,78,100 SHOT_YAW=1.0 SHOT_PITCH=-0.2` (the wreck's plain).
`light1_walk_*` are two frames 7 m apart walking toward grass and trees
(`SHOT_AT=-20,92,100` and `-20,99,100`, `SHOT_YAW=1.0 SHOT_PITCH=-0.12`).

What the code does: `game::cave` turns the sun off (no illuminance, no shadow map)
while the simulation is in a roofed place (`look::cave::roofed`), dims the sky's fill
and the ambient to the cave's, and lends bodies a fill of their own colour; the
fog and clear colour are the cave's (`look::cave::air`) and the dome keeps the sky
for the holes. `game::lightwell` draws, for each of the roof's two holes
(`look::lightwell::holes`, from `sim::underfall::rent`), a pool of light on
the ground and water, a shaft of haze, and one spot light for what moves.
`cover.wgsl` no longer shrinks plants: a tuft or a plant is drawn whole or not
at all, by a hashed distance of its own (`look::cover::SHRINK` brings the old
sinking back).

## Light, step 2 (Look developer, 2026-12-16)

Pictures `light2_*_after.png`, same stops and settings as step 1 (`light1_*_after.png` is the
before): `open` is `SHOT_OPEN=<out>`; `fight` is `SHOT_IDLE=<out> SHOT_AT=-20,100,100
SHOT_BRACKEN=-20,122,270 SHOT_YAW=1.57 SHOT_FRAME=60 SHOT_IDLE_EXTRA=100`; `newhole` is
`SHOT_IDLE=<out> SHOT_PITCH=1.1 SHOT_IDLE_EXTRA=200`; `fall` is `SHOT_AT=0,470,100 SHOT_FACE=90
SHOT_PITCH=0.8`; `middle` is `SHOT_AT=0,330,100 SHOT_FACE=90 SHOT_PITCH=0.25`; `terrace` is
`SHOT_AT=-40,78,100 SHOT_YAW=1.0 SHOT_PITCH=-0.2` (all the last three with `SHOT_IDLE=<out>
SHOT_IDLE_EXTRA=200`). Every one is `game --novice` with `WGPU_BACKEND=vulkan DEMO=0` under Xvfb
(1280x760) and lavapipe, the fight camera, never `SHOT_EYE`. Extras:
`light2_fall_close.png` is a 4x crop of the fall in `light2_open_after.png`;
`light2_crystal_ground.png` is `SHOT_AT=-230,300,100 SHOT_YAW=2.0 SHOT_PITCH=-0.1` (a
hillside far from both holes, crystals overhead); `light2_lake_far.png` is
`SHOT_AT=-150,380,100 SHOT_YAW=1.3 SHOT_PITCH=-0.1` (the fighter in the lake, 380 m from the new
hole and 150 m from the fall's). A `SHOT_AT` of two numbers stands on the highest thing, which
here is the roof's top: give the third (a height to fall from).

What the code does, beyond step 1:

- **The fall** (`forms::skyfall`, `scale::streaks`, `scale::mist`): in the Underfall the sheet is
  lit by its own hole (`look::cave::FALL_GAIN` on the ambient term, in the vertex alpha, as
  `Palette::bounce` is carried) and the white ropes standing off it are gone (they were a depth
  step the outline pass inked as black dashes); in their place 72 streaks of white water (20 on
  the small fall) run down it, blended, on the simulation's frame (`scale::run`). The mist is
  smaller, lower and a little more than half as strong; the fall's shaft of haze is a fifth.
- **The crystals** (`look::crystal`, `game::crystal`): drawn as emissive shards a chunk at a time,
  near form (hexagonal shards, within 190 m) and far form (two spikes, to 1.3 km); their light is
  one 256 x 256 texture baked at start (a sum of every cluster's falloff, `look::crystal::bake`)
  that `paint.wgsl` adds to a surface's own colour where `Paint::glow` says the place has
  crystals (a flat add, not the vertex-alpha ambient gain: the gain needs every mesh builder to
  carry it, the texture lights the land, rock, growth and roof alike and costs a read a pixel);
  and a pool of 8 shadowless point lights given to the clusters nearest the camera, fading as they
  change hands (`crystal::lights`), for the fighters and creatures, which the paint's field does
  not reach. The lake is a standard material: it takes the field's colour as an emissive.
- **The holes' throats** (`forms::throat`): each roof slab near a hole is drawn as its underside
  (glowing toward the opening) and four sides in bands, brightest at the sky end.
- **The sky** (`scale::clouds`, `look::skies`): soft blended cloud cards over each hole, no lit
  mesh, no birds (they were dark specks), the Underfall's zenith a little paler; what stands above
  the roof (the lid's top, its trees) is lit by day (`paint.wgsl` `DAY_Y`, `DAY_LUX`).

Dev flags for the cost split: `--no-crystals` (not drawn), `--no-glow` (the field and the
daylight above the roof), `--no-crystal-lights` (the pool).

Cost: see `docs/world/roof/light-plan.md`, step 2, "As built".

## Trees in the way (Look developer, 2026-12-17, branch `look/tree-window`)

The Underfall's grown trees and low growth (`game::growth`) are now windows like the
boxes and the great wood: each chunk is drawn with `Paint::window` (cut along the line
from the eye to the fighter, `window::WIDTH`) and a `Ghost` child drawn over the cut
while that line is near the chunk. Only the Underfall builds growth, so no other place
changes (`--arena pinewood`, render frame 30: 0 pixels differ from f15228da).

Pictures `window_{a,b,c}_{before,after}.png`, all `game --novice` (`WGPU_BACKEND=vulkan
DEMO=0`, Xvfb, lavapipe), `SHOT_OPEN` with the spot's `SHOT_AT`, `SHOT_YAW`:

- a: `SHOT_AT=-72.8,100,100 SHOT_YAW=4.7124` (a trunk stands in front of the fighter)
- b: `SHOT_AT=-95.6,100,100 SHOT_YAW=4.7124` (a crown fills the picture; the fighter is behind it)
- c: `SHOT_AT=-91.4,100,100 SHOT_YAW=1.5708` (a tree hides the fighter)

With `SHOT_AT` z above 100 the fighter stood at z 100 (the rig's focus, measured), and
the eye 8.1 m from it: with a yaw of 4.7124 the eye is at z 108.1, with 1.5708 at z 91.9.
A tree is in the way when its z lies between the fighter's and the eye's.
