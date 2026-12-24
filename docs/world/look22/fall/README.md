# The Underfall's falls as water that falls (look22, 2026-12-24)

`crates/game/src/greatfall.rs` and `greatfall.wgsl`, numbers in `crates/look/src/fall.rs`. Both falls, one code: two sheets hung
down the stations of `sim::underfall::rent` (body and ropes) and a flat mesh of rings on the lake. What water is at a point is a
function of the place along the lip and of `now - T(d)` (the simulation's frame). The still sheet, the streaks, the mist and the
window that opened on a fall are gone; the outline pass draws nothing behind a fall.

Spots are `--underfall --novice`, 1280x760, software Vulkan. Free cameras are `SHOT_EYE` and no player's.

| picture | spot | what is still wrong |
| --- | --- | --- |
| `wake_ledge.jpg`, `wake_ledge_foot_4x.jpg` | the spawn | The bank at the foot is faint and small. The small fall is a thin line. |
| `rest0.jpg`, `film_rest.mp4`, `film_rest_sheet.jpg` | `SHOT_AT=-10,551,6 SHOT_YAW=0.45 SHOT_PITCH=0.2` | The strands at the right edge are one flat pale tone. |
| `film_foot.mp4`, `film_foot_sheet.jpg` | free, `SHOT_EYE=-42,22,528,2,6,586` | The small fall's boil is as big as the great one's and reads as a white patch that stays put (it churns in place). Rings are soft bars. Little is thrown up: the loose drops read as flakes and were taken out. |
| `film_ledge.mp4` | the spawn, cropped round the falls | As the first row. |
| `small_six_frames_apart.jpg` | free, `SHOT_EYE=59.5,45,520,59.5,45,574` | The streak moved 34 px in 6 frames (falling water: 34 to 37). |
| `s1_six_frames_apart.jpg` | free, the great fall | 22 px in 6 frames (21 to 25), an earlier body pattern, the same `T`. |
| `lip.jpg` | free, up the shaft | A camera no player has. The sheet's sides end where the rock's notch hides it. |
| `looking_out_from_behind.jpg` | free, behind the fall at 52 m | The way (stones, slabs, lit rest) reads. The threads near the eye are broad soft grey blades. Not a fighter's camera. |
| `inside_at_water.jpg` | `SHOT_AT=2,591,2 SHOT_YAW=3.14` | Washed cream over the top half: the camera at the water's surface. look15 recorded a pale wash there; not compared with the line today. |
| `s1_*` to `s4_*` | | History of the four steps. |

Never seen: from slab 1 on its way up with the fighter's own camera (the shot tried sat inside solid rock).

## Cost

- **Layers**: at most two over the face (body, ropes); the rings lie flat on the lake under the foot.
- **Share of the screen**, judged by eye from the pictures, not counted: about 1.5% from the ledge, about a fifth at rest 0,
  most of it from behind.
- **Triangles**, great fall: sheet 288, streaks 864, window ghost 288, mist about 3800 before; 1032 now. Small: about 2300
  before; 566 now.
- **Frame time**: not measured. The fragment shader works out its noise at every pixel (about a dozen lookups).

## Other places

`--arena deep` and the Waterfall (`--arena pinewood --open`, `SHOT_AT=772,-4`, frame 100) against a build of the line
(93e59c3c): the deep differs less than two runs of the line differ from each other. The Waterfall's pictures are not the same
from run to run on either build (it lands in one of several states); a run of this build matches a run of the line to the pixel
above the fighter.
