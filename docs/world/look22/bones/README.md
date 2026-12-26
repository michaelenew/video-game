# The great bones and the faults in the valley (look22/bones)

Each pair is `before_*` / `after_*`, taken with the same settings, the fighter's
own camera (`SHOT_AT`, `SHOT_YAW`, `SHOT_PITCH`, `--underfall --novice`).
"Before" is the build at b206c587.

| Picture | SHOT_AT, yaw, pitch | What is still wrong |
| --- | --- | --- |
| bones6 | -206.7,550.2  1.29  -0.12 | The ribs are thinner than their boxes high up; the boxes' outer corners there are met and not seen. The spine reads as a knobbed rail. |
| bones20 | -221,544  0.64  -0.12 | The splinters and broken rock round it are small and hard to see. |
| bones60 | -163,513  2.35  -0.08 | The ribs are thin lines at this range; the skull is lost in the ground's clutter. |
| bonesin | -204.3,555.6  2.86  -0.05 | The camera stands behind the fighter, so only the tops of the ribs are in frame. |
| skel6 | -103.5,11.5  2.33  -0.25 | The far skeleton, seen side on, is still close to a row of posts: its boxes flare outward and only curl 25 cm back. |
| nest8, nest20 | -155,636.3 / -165,643 | The eggs are a few pixels at 20 m. |
| shadow, sun | -120,575 3.55 -0.15 / -156,562 0.96 0.35 | Unchanged on purpose: the shade is the tower's own, and its darkness is the bowl's. The flat wedges by the tower in `before_sun` were the two needles' boxes: gone with the line merged, where the needles are cut. |
| saddle | 475,321  3.14  -0.05 | The black slab and the flat olive block are gone; thin dark strips remain along the ridge's edge. |
| terr_n, terr_far | -200,-180 -1.57 / -200,-120 -1.57 | No black undersides or flaps in these two; the walls below 50 degrees are smoother than they were. |
| hill | -200,-120  -1.57  0.05 | Gone: from the bowl no pit land is drawn above the divide (160 m). Before is the merged build without the rule. |
| pit | the Underfall's start, no SHOT_AT | Before and after the rule, from the pit: no difference seen. |
| sideN, sideS, sideW, sideE | -34,-60 1.57 / -34,125 -1.57 / -125,33 0 / 55,33 3.14, pitch -0.3 | After only, taken before the rule replaced a tile filter: the new hole from four sides, with none of the pit's land in the grass. |
| hole9, holeN | -34,92 -1.57 -0.75 / -38,-24 1.57 -0.95 | The deepest walls are still very dark; the pool's edge is the hole's share of sky, so soft and not a shaft's shape. |

The before picture of `saddle` and the terraces also shows what was wrong: the
bowl's beds stood metres out from slopes of fifty degrees, as sheets with
nothing under them, and two tiles drawn at different finenesses stood their
shared edge out differently.
