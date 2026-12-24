# The dying hunter on the wake ledge

The senior hunter of `sim::underfall::orders`, drawn only (nothing in the
simulation, no collision, no seat colour or bar): the Reaver's model with her
blades cut away, half lying on one hip, propped on an elbow, legs trailing
back, face turned toward the recruit's camera, the other arm up and out along
the line to `POINTS_AT`. Underfall only; `models` loads nothing new elsewhere.

- Pose: `view::hunter`, a function of the sim frame. A breath every 250
  frames with a catch, the pointing arm sinking and lifted every 410. Nothing
  else moves. The upper arm is lifted and the forearm laid along the line:
  a straight arm hid behind the hood from the wake camera.
- Dye: in `skin.wgsl`, off for every other skin. Violet cloth goes to buff by
  its own brightness, red-brown leather to saddle brown; vertex colour
  darkens legs and hood and greys the mask; vertex alpha is the stain.
  Colours in `look::hunter`.
- Lantern: a small built mesh, **one real point light without shadows** on
  the figure, and a drawn additive disc for its pool (the ground's paint
  takes no point light).
- `SHOT_HUNTER=deg,metres,height` orbits the camera round it;
  `SHOT_NO_HUNTER=1` leaves it out.

All pictures are lavapipe, 1280x760, `--underfall --novice`.

| picture | what is still wrong in it |
| --- | --- |
| `first_frame.jpg`, `first_frame_crop.jpg` (the first presented frame) | The figure is small (about 110 px) beside a lit waterfall; it is warm and by the lantern but it is not the brightest thing on screen. Its feet reach into the bottom fifth (clear of the words). The face is a few pixels. The player's own body is not between, but the green sign beams stand just behind it. |
| `near3.jpg` | Pointing arm crosses above the face and the elbow bend reads a little like shading the eyes. Coat tails are flat stiff sheets. The stain reads as red leather more than blood. No grey hair: the model has none; the mask is greyed and hardly shows. |
| `side.jpg` | The legs look posed rather than slack; the lantern's pool is an even disc. |
| `front.jpg` | From in front the hood hides the face and the pointing arm is end-on; this side only reads as someone lying down. The ledge's edge is close beyond the hand. |
| `far10.jpg` | Reads as a warm shape and a lamp; the arm is about three pixels wide. |
| `breath_f2_f58_f200.jpg` (frames 2, 58, 200) | The breath is very slight in stills; not judged as motion in a moving capture. |

**A better place** (not done, sim is not Look's): the wake camera looks almost
down the pointing arm. A hunter further to the player's right, about
`(-2450, 4500, 2450)`, would show the arm more side on and the figure clear of
the bottom fifth. Untried.

**Loading:** the figure is ready before the first presented frame (the
opening's cover), on this machine; not checked in a browser.

**Cost** at the wake spot: not measurable here (another game shared the four
cores; frame times 400 to 590 ms moved more than any difference, and in the
first pair the run without was slower). It adds one skinned model of the
Reaver's size less the blades' 3,500 triangles, one shadowless point light and
a handful of small meshes.

**Pipelines:** every one the figure and lantern add is asked for in the first
four seconds, before the opening lifts (`--profile`).

**Not done:** waterfall and pinewood before/after pictures (the only change
they could see is a skin shader branch that is off for them); a moving capture
of the breath; a browser run (its type-check passes).
