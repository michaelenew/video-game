# The first class at the top (Look, 2026-12-23)

Before is b60eeafc, after is this branch. Headless, `--underfall --novice`. Exit: `SHOT_AT=-33.5,572,190`,
4 m: `-30.7,569.1,190`, `SHOT_YAW=-0.807`. The flare: `-29.9,568.2,190` with `SHOT_NOVICE=TAKE@40:<n>` (new, a picture's
hook) and `SHOT_FRAME` 41, 49, 61, 82: about 0, 8, 20 and 41 frames into its 66.

The rock (`forms/summit.rs`, `offer_rock`): the first broken rock only, split from the crown, worn smooth toward the
way out, five old marks, left to right in the order of keys 1-5, colours in `look::class`. Its solid is unchanged.
The flare (`game::ascend`): a shell round the body, a ring along the ground, a few motes, a sound.

| Picture | What is still wrong in it |
| --- | --- |
| before_exit | One rock of three alike |
| after_exit | The marks read well, perhaps too cleanly: more like fresh paint than old. The split is a thin dark line |
| before_4m | The same rock, nothing to stop for |
| after_4m | The rock's side faces are very regular, a drum more than a boulder. The crown is a plain fan |
| flare_reaver_f00 | The shell is see-through to the outline pass: the new body's line shows through, so the swap is softened, not hidden |
| flare_reaver_f08 | The dark body shows over the shell already |
| flare_reaver_f20 | A plain capsule and ring: simple shapes, little of the class but its colour |
| flare_reaver_f41 | Ring still strong; the motes are barely seen |
| flare_blood_f00 | As Reaver's; her staff stands out above the shell |
| flare_blood_f08 | The same |
| flare_blood_f20 | Red goes to salmon against the bright ground |
| flare_blood_f41 | The ring reads pale orange rather than blood red |

Not done: only two classes pictured; the sound was tested as a cue, not listened to; in a fight against another
player the take was not tried (the rock is offline only here); no frame-time measurement.

Waterfall and pinewood (`SHOT_FRAME=30 SHOT_RENDER=60`), before twice and after: 0 pixels differ either way.
