# Small things seen from the first ledge (2026-12-24)

## The opening cover waits for the characters

The cover (`game::opening`) lifts only when the view is built, the model of every fighter present and of the lying hunter is in,
and the pipelines are idle, or after 20 s (`view::opening`, tested there). `opening_first_picture.jpg` is `SHOT_OPEN`.

Still wrong: a desktop picture only shows the desktop's order of loading; that a browser's network-loaded models are behind the
cover is shown by the rule's test, not by a film of a browser. On a connection slower than the 20 s the hunter's lantern can
still be seen alone. The pale columns at the right of this picture are not this job's.

## The grey wash near the great fall

It was `game::scale::mist`, the spray cards at the fall's foot standing round the eye: found by leaving out one thing at a time
(the sheet's window and ghost, the streaks and the daylight made no difference). In the Underfall each puff now fades as the eye
comes to it (`look::lightwell::veil`: gone at 15 m, whole at 50), stands on the water and not through it, and is 0.6 as bright.
Every other place's mist is built as it was.

`mist_rest0_before/after.jpg` (`SHOT_AT=-30,551.5,8 SHOT_YAW=1.40 SHOT_PITCH=0.2`), `mist_lake_before/after.jpg`
(`SHOT_AT=-20,590,8 SHOT_YAW=2.93 SHOT_PITCH=0.22`), `mist_from_the_ledge_before_after.jpg` (the first view).

Still wrong: at rest 0 what is left is the sheet itself, a flat pale wall with a ruled foot and ruled rows, and the streaks on it
are soft bars; the fighter is not drawn in this shot (the camera is inside the rest's pose). From the ledge the foot's mist is a
little dimmer than it was. Frame cost not measured (25 more draws at most, in the Underfall).

## The climb out of the water (WORK IN PROGRESS: never seen in the game)

`view::ledge::haul`: hands on the lip, chest up, a knee over, stand, over the simulation's own `Ledge::out_frames`. The stroke:
three kicks, a long glide and a quick pull, so the pulling hand stays where it is in the water (`view::swim`). Tests pass
(`view` swim 23, ledge 3); no picture or film was taken, so nothing here is judged by eye.

Still wrong or missing: the films; water running off; the climb lasts only 8 to 26 frames (0.13 to 0.43 s; `water_out_quick`,
`water_out_slow` in the simulation's Oven), which may be too short to read however it is drawn.

## Kit's columns of light (WORK IN PROGRESS: never seen in the game)

`look::beacon`: none within 25 m, whole by 40, thin far off, in `novice.rs` and `tended.rs`. No picture was taken. The valley's
loose eggs and trophies (`keep.rs`) still have their own columns, unchanged.
