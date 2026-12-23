# The pale zigzag panel beside the great fall (Look, round 15)

Two things made it, found by switching one thing off at a time (`zig_without_the_sheet.jpg`
is the same spot with the fall's sheet not drawn).

- **The pale-blue zigzag region was the fall's own sheet** (`forms::skyfall`): a new random
  half-width at every one of 24 rows, up to a third of the width, inked by the outline pass.
  In the Underfall it now has 72 rows and its edge and tone follow two smooth swells
  (`look::cave::fall_wander`). Other arenas' skyfalls are unchanged.
- **The panel right of it was the beam's shell** (`lightwell::shaft`): the torn hole's outline
  extruded, with flat-facet normals that ignored the lean, so it had corners and sides. The shell
  is now built round the outline with its teeth taken off (`look::lightwell::rounded`), its
  normals are square to the leaning surface, its edge falloff is wider (`BEAM_EDGE` 1.5 to 2.6),
  it fades out in front of rock (`BEAM_SOFT`, read from the depth prepass), near the eye, and just
  under the lid. The core's strength is the same number as before.

Spots are `SHOT_AT=x,z,y` with `SHOT_FACE` and `SHOT_PITCH`, `--underfall --novice`, 1280x760,
software Vulkan. Each pair is the same command before and after.

| Picture | Spot | What is still wrong |
| --- | --- | --- |
| `zig` | -20,520,40 / 90 / 0.3 | Before: both faults. After: the sheet is still one flat pale plane with an inked edge, seen from 60 m; the spray at its foot is a large soft white blob to the right of it; reeds cover the lower third. |
| `lookout` | 3.5,552,24.2 / 60 / 0.45 | After: close to, the sheet is a flat pale curtain with only its streaks for texture; the floating stones are flat discs; the rock at the left is smeared grey. |
| `climb` | -14,569.1,45.5 / 100 / 0.2 | After: the sheet fills half the view as flat blue with an inked edge: it reads as water only by its streaks. |
| `near` | -20,470 / 90 / 0.6 | After: the two sheets still read as flat ribbons; the beam over the great fall is faint at its left side. |
| `far` | -10,300 / 90 / 0.25 | After: the beam's two sides are still visible as soft vertical warm bands; the lid's torn edge above is a stair of flat slabs. |
| `wake` | the spawn | Much the same as before, which was wanted. The sheet's edge at 500 m is slightly less broken. |
| `under` | -11.5,573.5,-1.3 / 90 / 0.9 | The camera is at the water's surface and the whole view is washed pale, before and after: that is not fixed here. The zigzags are gone; the inked outlines remain. |

## `docs/world/look14/throat-beds.patch`: tried, not kept

Looking up at the hole (-45,40 / face 0 / pitch 1.0, top 300 rows), before and with the patch.
The patch turns the throat's side faces into a tight comb of thin dark ridges, seen edge-on
from below: it reads as corrugation, not as beds of rock round a hole. A second spot
(-60,20 / 160 / 0.85) showed the same. The patch stays where it was, unapplied.

| Picture | What is still wrong |
| --- | --- |
| `throat_before` | The throat's side faces are flat pale slabs with a few dark slivers; the far wall below them is a smooth ribbed band; the stones in the sky are tiny flat polygons. |
| `throat_with_patch` | All of the above but the slabs, which are now the comb of ridges. |

## The fallen rubble's harsh breaks

The boulders of `layout::RUBBLE_STONES` are drawn by `fn broken` in `forms/stone.rs`, not by
`forms/rubble.rs`. Every quad was two triangles of opposite tones (one "freshly broken", the
other not), and each ring was turned off the one below: a harlequin of slivers. Now each corner
keeps its bearing from foot to crown, the tone is a mottle shared between the faces at a vertex,
and one face of each stone is a paler break. `forms/rubble.rs` (the hill's treads and the fallen
flights) took a random tone per wall quad; it takes one per corner now. It has no picture of
its own: not verified by eye.

Spots: `rub2` -100,572,3 / 90 / 0.05; `rub3` -97,589,6 / 80 / -0.15; `rub4` -84,604,7 / 190 / -0.15.
The camera is at or under the water in all three, which dims them.

| Picture | What is still wrong |
| --- | --- |
| `rub2` | The harsh breaks are gone, but the stones now read as smooth pale blocks, more dressed than broken; they stand in a loose row; the water washes the lower half flat. |
| `rub3` | The same, close: broad rounded-off boxes with flat tops and hardly any difference between faces in this light; no scree between them reads; trees grow through one. |
| `rub4` | One stone's faces are now believable planes, but it is very plain: no crack, chip or grain. |
