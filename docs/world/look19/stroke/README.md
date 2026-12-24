# The swimming stroke

A head-up crawl under way, treading when still (`view/src/swim.rs`). The phase
is `Player::stride`, one stroke of both arms a cycle. Champion unless said, the
Underfall's lake, every second simulation frame at 30 pictures a second (so
real speed).

## Why the swimmer "left the frame"

Two faults and a misreading, none of them the reel's clock or a rock.

- **The sheets were crops round the crosshair.** The swimmer moved out of the
  crop, not out of the frame.
- **It moved because the camera follows the depth of the bed** (simulation,
  not changed here). A swimmer is not grounded, so `step_aloft` gives it the
  airborne framing by its height over the bed (full at 3 m). Measured at pitch
  -0.45 (surface height as a share of the screen from the bottom; land 0.28):

  | water | aloft | eye over feet | surface on screen |
  |---|---|---|---|
  | 2.1 m | 0.15 | 6.2 m | 0.31 |
  | 3.0 m | 0.60 | 4.9 m | 0.44 |
  | 11 m and more | 1.00 | 3.7 m | 0.60, over the crosshair |

  So the swimmer slides up and down the screen as the bed shelves. **For
  Engine:** in `sim::state::step_aloft`, count a swimmer (`water::afloat`) as
  height nought, and `clear` likewise.
- **The body was a ghost** (renderer, mended). The deep-water framing puts the
  head on the reticle, which dims the body to four tenths, and a faded body was
  drawn *under* the water whenever its tile's middle was nearer the eye: only
  hair and coil were left. Water now sorts under everything see-through, and a
  swimmer is not dimmed for the reticle.

## Pictures

- `before_behind.mp4`, `before_side.mp4`: the line as it was. Upright, legs
  marching, arms to and fro under the body, ghosting.
- `after_behind.mp4`: a crawl. Wrong: about 1.7 strokes a second, which is
  frantic; from behind and above, the level body under clear water reads as a
  figure standing on its own outline; part way through she is pushed up onto a
  floating stone and drops off again with no motion for it (the simulation's
  climb-out).
- `after_side.mp4`: wrong -- the same climb; the legs under water are seen
  only as outline; the camera turns with the facing, not with the way swum.
- `forward.jpg`: wrong -- hips and legs are a glassy outline, more like a
  diagram than a body; the splash is small flat spikes.
- `turning.jpg`: wrong -- only from behind; no picture part way through the
  turn (it is eased over 0.15 s).
- `stopping.jpg`, `starting.jpg`: wrong -- a second apart shows the two ends,
  not the change; watch the mp4s.
- `still.jpg`: the weakest. Wrong -- the sculling hands are under water and
  move little, the legs' egg-beater is hardly seen, the head barely bobs: from
  behind it is near to a person standing in clear water.

- `blood-mage.jpg` (behind, then side): the scythe slung on her back. Wrong --
  from behind the haft lies over her head and back and its blade stands on the
  reticle; under water the robe flares in stiff points and reads as fins. In
  deep water the robed classes are very dark (the Elementalist was watched
  there and not filed).
- `waterfall-before-after.jpg`: the valley's water with the new sort. Wrong --
  the two builds also differ by the day's other merges (health bar, a HUD
  offset, the creature's pose); the water itself has no changed pixel.

## Not done, and still wrong

- The wade-out and walking in are not begun.
- A stroke is one cycle of the stride: 36 frames at 3.85 m/s. A swimming
  stride of about 4 m (Engine) would make it 62 frames, a natural rate, with no
  change to the pose but three kicks a cycle again. No sheet of it was made:
  the simulation owns the stride.
- The dodge and attacks were watched from a Champion and a Blood mage, forward
  and sideways from a Novice; no pop. Being hit was not watched, only tested.
  The Reaver, Dual mage and Bulwark were not watched.
- A swimmer's pose costs about 50 us of CPU (two arm solves) where a run
  costs 1 us.
