# Hands on the edge

`crates/view/src/ledge.rs`. All on the Underfall, taken with `DEMO=0`,
`SHOT_FALL=1` and `SHOT_IDLE`; "before" is the branch without the change,
same command. The body is drawn see-through in the `SHOT_EYE` pictures.

Commands: boulder `SHOT_AT=3.70,563.13,5.50 SHOT_FACE=180 SHOT_FRAME=60
SHOT_YAW=3.14159 SHOT_PITCH=-0.1 --underfall --p1 champion`; side adds
`SHOT_EYE=3.9,7.1,566.3,3.3,6.6,563.1`; turned box `SHOT_AT=-0.73,552.00,22.10
SHOT_FACE=29 SHOT_YAW=0.506 --p1 reaver`. Frames: grab from height 6.30 at
frame 13; shuffle `DEMO=1 SHOT_PRESS=_:30,D:40` at 50; climb
`SHOT_PRESS=_:30,W:60` at 58 (both with `SHOT_EYE=3.9,7.4,566.3,3.3,6.8,562.8`).

| Picture | What is still wrong in it |
| --- | --- |
| `side_boulder_before` | The fault: arms stop a metre out from a rim they never touch. |
| `side_boulder_after` | Hands are on the lip. Legs hang stiff and close together; the feet do not touch the rock, which is out of reach here. Fingers are hard to read against the lip. |
| `cam_boulder_before` | The fault, small: from behind it reads as almost right. |
| `cam_boulder_after` | Little change to the eye from behind at this distance; the right arm's gold coil hides its hand. |
| `cam_turned_before` | The fault, small at this distance. |
| `cam_turned_after` | Too small to judge the palms; the legs are lost against the dark rock under the box. No closer view was taken. |
| `frame_grab_after` | Caught and on the lip. One frame: the three-frame ease was not watched in motion. |
| `frame_shuffle_after` | Reads like the still hang; one frame does not show the hands going over. No film was taken. |
| `frame_climb_after` | Late in the climb the hands have left the lip (let go by design as the body passes it) and the authored clip climbs the air a little out from the rock. |

## Not pictured

- **A versus stage and the Lip's face.** The Ziggurat captures saved no
  picture with these commands (`SHOT_IDLE` did not fire before the time
  limit). The Ziggurat is in the test; the Lip's face is not.
- The Elementalist, Blood mage, Dual mage and Bulwark: tested (not the
  Bulwark), not looked at.
- The land's own edge: the simulation holds only a solid's top
  (`Terrain::ledge_near`), so there is no hang from land to draw.

## Limits of the pose

- The lip is asked of the collision shapes; a drawn form inset from its box
  would leave the hand floating by that much.
- A rock bulging at shoulder height further than an arm's reach is clipped:
  the hands are kept on the edge first.

## Cost, per hanging fighter per picture

Release, one machine, 2000 calls: the pose 20 us (1.3 us for the clip
alone); `interpolate` of the whole frame 51 us while one fighter hangs on the
Ziggurat (builds the terrain and asks for the edge; its cost without a hang
was not timed). No heap type is used in the new code. The frame budget tests
of `view` pass, though none of them holds a hang.

`crates/view/tests/ledge.rs`: 138 hangs (132 on the climb's stones, 6 on the
Ziggurat; 13 leaned out from the rock), five classes, every palm within
0.037 m of the edge and none in rock; one palm on the edge at every frame of
a shuffle.
