# Light, and water on a body (Look developer, 2026-12-20)

All `game --underfall --novice`, `WGPU_BACKEND=vulkan`, Xvfb 1280x760, lavapipe, release. `*_before` is the
tree at 4c4e62f1, `*_after` the branch `look/fall-light-air`. Prefix every command with
`DISPLAY=:N WGPU_BACKEND=vulkan` and `game --underfall --novice`.

| Picture | Environment |
| --- | --- |
| a_open: the course from the wake spot | `DEMO=0 SHOT_OPEN=a.png` |
| b_apron: the apron looking north at the foot | `DEMO=0 SHOT_IDLE=b.png SHOT_IDLE_EXTRA=200 SHOT_AT=1.2,533.5 SHOT_FACE=90 SHOT_PITCH=0.1` |
| c_swim: swimming east from the west | `DEMO=1 SHOT_PRESS=W:5000 SHOT_RENDER=80 SHOT_OUT=c SHOT_FRAME=180 SHOT_AT=-60,548,3 SHOT_FACE=0 SHOT_PITCH=-0.1` (saves `c_0080.png`; the `,3` puts the body in the lake, not on the lid over it) |
| d_foot: the foot among its boulders, from the water | `DEMO=0 SHOT_IDLE=d.png SHOT_IDLE_EXTRA=200 SHOT_AT=-14,545,3 SHOT_FACE=90 SHOT_PITCH=0.02` (nearest I could get to round11/6; its exact spot is not recorded) |
| e_wade: a wading body, 0.65 m | `DEMO=0 SHOT_IDLE=e.png SHOT_IDLE_EXTRA=200 SHOT_AT=0,380 SHOT_FACE=90 SHOT_PITCH=0.02` |
| f_wade_side: the same body side on | `DEMO=0 SHOT_IDLE=f.png SHOT_IDLE_EXTRA=200 SHOT_AT=0,380 SHOT_FACE=90 SHOT_PORTRAIT=0,90,4,0.8` (not the fighter's camera) |

## What changed

- The shaft is a material (`light.wgsl`, `game::lightwell::Light`): faded by how squarely its shell faces the
  eye (nothing edge-on, so no panel sides), broken into beams by three waves round the outline that drift on
  the simulation's frame (the mesh tag), nothing at its foot.
- The glint is 240 flecks, not seven ribbons: each a speck drawn on the screen (a flat dash has no height at a
  low angle), flashing on its own beat on the simulation's frame.
- A body over its head in water is drawn swimming (`view::play::swim`, `PlayerView::afloat` from
  `sim::water::afloat`): treading when still, a crawl lying forward when it goes.
- A tile of water that is not level is a mesh at the simulation's surface (`land::sloped_water`); it was one
  plane at the tile's highest point.

## Still wrong

- The pale zigzag slab behind the boulders in b and d is the roof's lit throat (`forms::cavern`), not the
  shaft; unchanged.
- The wading waterline in the Underfall's lake was already right (f: the line is at 0.65 m). The fix is for
  sloped rivers, which none of these pictures shows.
