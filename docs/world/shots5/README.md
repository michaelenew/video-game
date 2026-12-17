# Round-4 pictures retaken under the cave light (shots5, 2026-12-17)

Branch `wt/shots5`. Every picture: `--underfall --novice` (the Novice's camera, a Champion
body), release build, `DEMO=0`, `SHOT_IDLE=<file>` with `SHOT_IDLE_EXTRA=200`, Xvfb and lavapipe
(`WGPU_BACKEND=vulkan`). The HUD is in every frame (the game's own screen capture). Ground
coordinates are metres in the game's own place; `SHOT_AT=x,z` stands the Novice on the ground
there, `SHOT_FACE` turns the body (degrees from +x toward +z), `SHOT_YAW` turns the camera
(radians), `SHOT_PITCH` tilts it (negative looks down).

Picture list:

1. `teem_1_bones_round_carcass_close.png`
   `SHOT_AT=6,78.5 SHOT_FACE=0 SHOT_YAW=0 SHOT_PITCH=-0.9`
   The carcass lies at about (11, 78.5) m (`growth.rs` CARCASS). Looking down from 5 m: the dark
   elongated carcass in the middle, pale bone-like sticks fanned out round it, the bank grass
   round them.
   Faults: the bones are drawn by the scree form, so they read as pale sticks or grey slabs
   rather than bones. The carcass is a plain dark shape. The bank is flat grass. The HUD covers
   the bottom left.

2. `teem_1b_bones_round_carcass_from_further.png`
   `SHOT_AT=8,78.5 SHOT_FACE=0 SHOT_YAW=0 SHOT_PITCH=-0.6`
   The same ring from about 3 m back: the carcass and its bones with more ground round it.
   Faults: the same as picture 1. The bones are small against the grass.

3. `teem_2_ferns_under_crystals_pitch_down.png`
   `SHOT_AT=108,150 SHOT_FACE=0 SHOT_YAW=0 SHOT_PITCH=-0.9`
   The ground under the rich crystal patch (glow peak near (110, 160)), looking down from about
   3 m: dense sedge grass, dark leafy bushes, a bush at the foot of the frame.
   Faults: the ferns are not visible as ferns. They are drawn by the sedge form, which is a
   grass tussock, so the picture is only grass. The crystals hang overhead and are not in the
   frame. Earlier positions (104,146) and (112,152) were under the lake's mint-coloured
   water surface and were not used.

4. `wall_2_pit_middle_facing_fall.png`
   `SHOT_AT=0,330,100 SHOT_FACE=270 SHOT_YAW=-1.5708 SHOT_PITCH=0.25`
   The middle of the pit facing the fall: the great fall with its spray and lit pool, the
   stepped lid above it with the new hole's light, hanging crystals and drifting spray, and the
   lake in the foreground.
   Faults: the back wall is not in the frame. The tan
   stepped rock block in the centre is a plain box mass. The lake's dark-blue surface fills the
   bottom third.

5. `up4_3_den_mouth_from_the_lake.png`
   `SHOT_AT=-40,490 SHOT_FACE=90 SHOT_YAW=1.5708 SHOT_PITCH=0.3`
   The crag beside the great fall from the lake, looking up: the fall on the left with its spray,
   the crag's pale stepped mass in the centre and right, the lake in front and the dark lid
   above. The den's mouth is a small dark notch in the upper part of the stepped face, in the
   centre of the frame.
   Faults: the den's mouth is NOT clearly readable. It is a few metres of notch in a plain box
   mass 83 m tall, and the picture does not show the way up to it. This is not the old porch
   view (see below): the viewpoint was changed. The crag is a plain stepped box with no strata
   and no wet streaks; the ledges are plain boxes.

Not obtained:

- Back wall, picture 1 (the view of the wall from the far bank, old `SHOT_AT=0,870,4`): from
  `SHOT_AT=0,870,4 SHOT_FACE=90 SHOT_YAW=1.5708` the grove of trees fills the frame at pitch 0.2,
  0.35 and 0.6, with the wall only as a dark blue band through the trunks. From `SHOT_AT=60,880,4`
  (pitch 0.1) a tree trunk fills the frame and the Novice is drawn through it. No wall picture
  was kept; the old one at `docs/world/wall/1_beyond_pool_looking_at_wall.png` still stands.
- Den mouth, the old porch view (`SHOT_AT=-40,593`, from the porch looking out over the lake,
  `SHOT_YAW=-1.5708`, pitch -0.15 and -0.05): the frame is a pale flat plain with the far bank
  and tree line, and no crag or mouth. From `SHOT_AT=-41,606` and `-41,612` / `-41,616` (inside
  the tunnel's line, pitch 0.02 to -0.05): the same pale plain and tree line, no mouth. Turned
  back to the face (`SHOT_YAW=1.5708`, pitch 0.1 and 0.3 from the porch): the crag face does not
  draw from that side, and the frame is sky. The porch is not a usable view of the mouth.
- Ferns as a separate form: not in any picture, because the Look lead's fern form is not built
  (see `docs/world/teem/README.md`).

## Back wall (wall_1)

5. `wall_1_back_wall.png`
   `SHOT_AT=400,900,0 SHOT_FACE=90 SHOT_YAW=0 SHOT_PITCH=0.15` (`--underfall --novice`, `DEMO=0`,
   `SHOT_IDLE=<file> SHOT_IDLE_EXTRA=200`, `WGPU_BACKEND=vulkan`, Xvfb `:99`).
   The Novice stands on the grass plain behind the pool (x 400, z 900, ground y 0), 60 m short
   of the wall's near face (`roof::WALL_Z` 960, which runs x -800..800), and looks +z. The
   wall's lit, mottled blue-grey face fills the centre and left, and the dark roof underside
   and the wall's upright edge are on the right and across the top. No trees in the frame.
   Faults: the wall is fog-darkened and reads as a flat rock face, not stone; its top is cut
   off by the frame, so the height is not in the picture. Grass fills the bottom third. A
   tan shape at the bottom right edge is not identified. The HUD covers the left and bottom.
   Tries that did not work, all at pitch and height as above unless noted: `SHOT_AT=0,840`
   (no height: on the lid, sky only); `-400,870` pitch 0.25 (bushes across the foot, wall
   only at the right edge) and 0.5 (wall upper right, bushes at the foot); `-150,880`
   pitch 0.4 and `-600,850` pitch 0.3 (a grove of trees fills the frame); `250,900` pitch 0.3
   (wall right, a few trees at the left edge); `300,870` (the picture was not written
   correctly and was not kept). Picture 5 was the eighth try.
