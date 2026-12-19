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

## Light, step 3 (Look developer, 2026-12-17)

Pictures `light3_*_after.png`, the same stops and commands as step 2 (`light2_*_after.png` is the
before), `game --novice`, fight camera. Extras: `light3_roof_up_after.png` is the pit's middle
looking up (`SHOT_AT=0,330,100 SHOT_FACE=90 SHOT_PITCH=1.0`); `light3_wall_after.png` is the same
spot turned to the west wall (`SHOT_YAW=3.14 SHOT_PITCH=0.1`).

What the code does:

- **The roof, the throats and the end wall are cave rock** (`game::forms::cavern`, colours
  `look::cave::rock` and `wall`). Every roof slab (`sim::underfall::roof`) is drawn with its
  underside lifted into the box by a noise of the *world* point (so neighbours agree): domes and
  hollows, pendants at the low points, fins along creases, a few stalactites of their own, none of it
  below the box, and brought back to the box's plane within 16 m of the lid's seam or a hole. A dark cap
  above the relief means a hairline between slabs is rock, not sky. A slab face on a hole is the
  hole's wall, in 5 m by 7 m cells, lit from the sky end down (the old gain, vertex alpha); a *short*
  face (12 m or less) is also cut back into the slab in beds, the long ones are flat (see "still
  wrong"). The end wall is stacked beds each cut back a different amount with a tread between.
  `forms::throat` now holds only the distance to a hole.
- **The sides of the pit** (`land::cave_wall`): in the Underfall the land is coloured without snow, and
  what is steep or high is `look::cave::wall`, beds of slate by height.
- **Rock shows its shape** (`paint.wgsl`, the glow term): the crystals' add is no longer flat. A face
  turned up takes all of it, one turned down a fifth, and a face turned toward the bright side of the
  field takes more than one turned from it (the field's slope, read 12 m either way). One texture read,
  as before: the grid's four channels are the crystals' level, the sky's share and the crystal light's
  slope (baked from the crystals alone, not the sky), so the shader fetches colour and direction at once.
- **Crystal heads** (`look::crystal::shard`, `game::crystal::halo`): shards stay a saturated aqua or
  blue-violet to the tip (the white tips were what read as snow), and each cluster has a halo: three
  soft discs through its middle (one across its axis, two along it), 12-sided, in light added to the
  picture (`AlphaMode::Add`, unlit, no fog), a bell from the cluster's colour at the middle to nothing at
  the rim, 4.6 to 11 m across by size. **A layer of its own** (`Layer::Halo`, 96 m chunks, 0 to 1.3 km),
  so each cluster has exactly one, whichever form its shards are in, and none doubles or pops as the
  shards' layers hand over. No bloom pass.
- **The sky through a hole lights the ground** (`look::crystal::sky_at`, baked into the same grid):
  the whole of a cell inside a hole's outline, falling off as `exp(-d/42 m)` outside the new hole and
  `/60 m` outside the fall's, at 0.8 of the grid's light, in the sky's own colour.

Cost, lavapipe release `--profile --novice`, three runs alternating before (f15228da) and after, median of the
later half of each run's frame times, then the median of the three, ms a frame. The machine was shared and
noisy (runs of one binary differ by 20 % or more), so nothing here is a result but "not slower":

| view | before | after |
| --- | --- | --- |
| open | 426 | 343 |
| the bank | 425 | 390 |
| the wreck's plain | 372 | 377 |

Other arenas: `--arena waterfall` at render frame 400 is pixel-identical (0 pixels); `--arena pinewood` differs in
109 pixels in a 17 x 10 patch, where two runs of the *same* binary differ by 173 to 264 (a moving creature).

Still wrong: the throat's long faces are flat (a face cut back opens a gap to the void where it meets a
neighbour's shorter face, so only faces of 12 m or less are cut back); the lid's own torn face round the new hole
and the fall is still its soil-and-strata colouring; the end wall and the far roof go to fog colour; the halos are
three crossed discs and show as faint rays at a grazing angle; the side walls are coloured, not shaped (they are
the land, whose relief is the simulation's).

### Review fixes (2026-12-17)

Halos in one layer; the pit's cave rock only under the roof (the land above the lid, seen through a
hole, is as it was) and over the cover's tint, not under it; the end wall's chunks closed to the back
of their boxes, with a cap at the lid (`light3_end_wall_along_after.png` looks along it, no crack);
`near` honoured (`forms::cavern::roof`, a 16 m lattice and no stalactites for far blocks; the stream
rebuilds a roof slab at 60 m flat, as it does masonry); the dead parameters gone.
`light3_crag_from_the_lake_after.png` is the crag from the lake
(`SHOT_AT=-70,470,40 SHOT_YAW=1.57 SHOT_PITCH=0.3`): the faces turned up and toward the roof's glow are
lighter and the stair and the hollows darker; it is still a blue rock.

The bake (`look::crystal::bake`, 65 536 texels) takes 24 ms (`cargo test --release -p look
the_bake_takes -- --ignored --nocapture`), once, on first entering the Underfall.

Cost at `SHOT_OPEN` (the Novice's start), lavapipe release `--profile --novice`, 3 runs alternating before
(f15228da) and after, median of each run's later-half frame times: before 453 ms (382, 453, 512 ms), after 360
ms (315, 360, 419 ms): no slower, within a noisy shared machine. Triangles in view at the same stop: 2.02 M
before, 1.22 M after (the old throat bands and boxes were heavier than the roof drawn on a 16 m lattice far off).
Stream cost per frame: mean 0.009 / max 0.060 ms before, 0.008 / 0.029 ms after. Crystal vertices resident:
18 900 near, 22 338 far, 94 875 halo. Pixel diffs against f15228da at render frame 400: `--arena waterfall` 0
pixels; `--arena pinewood` 150 pixels (a moving creature; two runs of one binary differ by 173 to 264).

`light3_crag_merged.png` (Look lead, 2026-12-17): the crag from the lake on
claude/world-picture after round 5 and step 3 were both merged (`--underfall
--novice`, `DEMO=0`, `SHOT_IDLE_EXTRA=200`, `SHOT_AT=-70,470,40 SHOT_YAW=1.57
SHOT_PITCH=0.3`). The rebuilt crag's blocks read in light and shade; still
blocky, and the fall beside it shows dark horizontal dashes.

## The fall's dashes, and the holes' long faces (Look developer, 2026-12-17, branch `look/fall-throat`)

**The dashes.** The fall (`forms::skyfall`) is a sheet of 24 rows, and every row was
emitted twice, front and back, in exactly the same place. Bevy's depth prepass draws
both faces of a material (only the colour pass culls the back), so the two coplanar
copies fought for the depth buffer row by row; the outline pass reads the depth alone
and inked the fight as short dark dashes across the water (`light3_crag_merged.png`).
The streaks and the haze were not in it (they are blended and write no depth). Fix at
the cause: the back face now stands 5 cm *behind* the front one
(`BACK_OF_THE_SHEET`), so it can never win from the front. In the Underfall the rows'
tones also differ by a third of what they did (`row_spread`), so the steps between
rows no longer read as slats. Pictures: `fall_{close,lake,open}_{before,after}.png`
(`close` is a 4x crop of `open`; `lake` is `SHOT_AT=-70,470,40 SHOT_YAW=1.57
SHOT_PITCH=0.3`; all `--underfall --novice`, `DEMO=0`, lavapipe). `--arena waterfall`
at render frame 400 is pixel-identical (the dashes are not seen there: its fall is a
sliver at the top of the picture, and the back-face move changes no pixel of it).

**The throats' long faces** (`forms::cavern::throat`). Every face on a hole is now cut
back into its slab in beds, not only faces of 12 m or less. The cut is exactly
nothing at the face's two ends and along every stretch where another slab stands
against it (`covered_by_neighbours`, from the roof's own table, `sim::underfall::roof`)
and ramps in over 4 m, so it meets each neighbour's face with no gap to the void; it
is inward only, so it stays in the box. The triangles of a bed take the sky's light by
how far they face up (`THROAT_SKY`): treads light, undersides dark, so the beds show
as light and shade and the long walls are no longer a pale wash; and a larger share of
their own tilt goes into their lighting (`THROAT_FACET`). Pictures
`throat_{newhole,below}_{before,after}.png` (`newhole` is `SHOT_PITCH=1.1` from the
spawn, `below` the same at `SHOT_PITCH=1.35`, both `SHOT_IDLE_EXTRA=200`).

## The throats' seams and the ropes (Look developer, 2026-12-17, branch `look/throat-seam`)

The throat cut now treats the lid (`layout::lid`) and the back wall (`roof::wall`) as neighbours
too, with any vertical overlap counting (`covered_in`, tested in `forms/cavern.rs`). Pictures
`seam_a.png` (the new hole's front, `SHOT_AT=-60,30,100 SHOT_YAW=1.57 SHOT_PITCH=0.85`) and
`seam_b.png` (the fall hole's far end, `SHOT_AT=0,520,100 SHOT_YAW=1.57 SHOT_PITCH=0.9`), both
`--underfall --novice`: no gap to the void; a few hundred pixels of thin lines along the lid
seam differ from before. The fall's ropes' back faces now stand 5 cm behind (as the sheet's):
`--arena waterfall` with the fall in frame (`SHOT_PITCH=0.3`, render frame 400) is
pixel-identical before and after (`ropes_{before,after}.png`): no dashes were there.

## Step 3, merged (Look lead, 2026-12-17)

`step3_{open,fight,newhole,middle}.png`: claude/world-picture after look/roof-rock,
look/tree-window, look/round5-forms, look/fall-throat and look/throat-seam were
all merged, with the same stops and settings as `light2_*_after.png` (the before).
