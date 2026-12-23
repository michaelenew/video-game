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

## The fallen rubble: tried twice, reverted

The boulders of `layout::RUBBLE_STONES` are drawn by `fn broken` in `forms/stone.rs`, not by
`forms/rubble.rs`. **Both files are back as they were**: neither try reads more like broken
rock than the original, harsh as it is.

- `a23c38cd` (`*_a23c38cd`): tones shared between faces. Poured concrete.
- One pass after that (`*_cleaved`, not committed as code): flat faces each in one tone from a
  third of the old range, a slanting crack plane across each stone, the crown chipped. The cuts
  show, but the planes hardly part in this light, so the stones read as dressed blocks with
  chamfers; the original's many facets still say "broken" better.

Spots (`SHOT_AT=x,z,y`, `SHOT_PITCH=-0.48`, camera above the water; `SHOT_FACE` turns the fighter
only, the Underfall camera looks +z unless `SHOT_YAW` is set): `rub2` -100,578,8; `rub3` -97,589,8;
`rub4` -101,608,8. `hill` -70,330,6 with `SHOT_YAW=2.63 SHOT_PITCH=0.25`.

| Picture | What is still wrong |
| --- | --- |
| `rub2_old`, `rub3_old`, `rub4_old` | As shipped: every face split into a pale and a dark triangle, a harlequin; stones in a loose row; flat tops. |
| `rub2_a23c38cd`, `rub3_a23c38cd`, `rub4_a23c38cd` | Smooth pale blocks, no break visible. |
| `rub2_cleaved`, `rub3_cleaved`, `rub4_cleaved` | Blocks with chamfered shoulders; faces barely differ; in `rub4` hardly any stone is in frame but the right-hand one. |
| `hill` | `forms/rubble.rs`'s treads on the hill, seen for the first time: a spiral of near-identical dark blocks, evenly spaced, which reads as a built stair and not as fallen rock; a trunk and leaves cover the right third. |

## The web build

`WEB_ROOM=0 WEB_QUERY='underfall&novice' ./scripts/web-smoke.sh` (WebGL2 on SwiftShader): the page
starts with no console error or failed request, the replay it saves reproduces bit for bit, and the
beam and the sheet are drawn (`web.jpg`), so `light.wgsl`'s depth read compiles there. The room,
menu and diagnosis checks were skipped. **Still wrong in `web.jpg`**: the Oven panel `?dev` opens
covers the left third; the beam is small and faint from the spawn, as on the desktop.

## Cost

`--profile`, software Vulkan, 110 s a run, before and after alternating, two runs each, medians of
the readings after 40 s. Frame time is this machine's software rasteriser and varies 15 % run to
run; the counts do not. The profiler reports no draw-call count; meshes in view stands in for it.

| | far (-10,300) | climb (-14,569.1,45.5) |
| --- | --- | --- |
| frame time, ms (before / after) | 371, 315 / 358, 325 | 278, 262 / 272, 266 |
| vertex shader invocations | 1,012,891 / 1,014,624 | 770,872 / 772,222 |
| triangles out of the clipper | 368,950 / 370,830 | 314,698 / 314,810 |
| meshes in view | 1801 / 1801 | 850 / 849 |
| mesh memory, MB | 156.1 / 156.3 | 141.4 / 141.6 |

## Other places

Same frame (`SHOT_FRAME=60 SHOT_RENDER=150`), two before runs and one after. `--arena waterfall`:
all three identical to the pixel. `--arena pinewood --open`: the two befores identical; after differs
in 1092 pixels, all on the bobbing pink egg and its shadow, which moves on the renderer's clock.
No registered arena has a tall water solid, so no arena outside the Underfall has a skyfall to
check. For `close == false` the code is what it was: 24 rows, `last = 24 / 8 = 3`, so the foot is
`(j + 4 - 24) / 3` as before, and the same per-row hashes for edge and tone.

The camera in the Underfall looks +z whatever `SHOT_FACE` says (it turns the fighter); the spots
above that give a face were all seen along +z.
