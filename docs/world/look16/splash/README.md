# Water answers a shot (Look, 2026-12-23)

A shot fired into or across water left no mark. Now:

| What | Picture | Sound |
| --- | --- | --- |
| A shot crosses the surface | a column, a ragged crown, drops, a broken ring; 50 frames | a slap, the gulp of the hole, drops coming back |
| A shot runs out under water | rising bubbles and a fainter ring over them; 46 frames | a handful of rising bubbles, duller the deeper |
| A swimmer dodges | crown, drops, ring, a two-sided wake; bubbles if well under | a broader, softer slap |

**How it works.** `sound::cues` asks `World::splashes` and `World::spent_in_water`; `game::sound` turns each splash cue into a
mark (`view::splash`) as well as a sound, so both take a frame once: a re-simulated frame is not observed again. A rewind drops
the marks after it, a clock wound back clears them, a crossing within 0.7 m and 10 frames of one of its kind is not repeated,
and marks are kept in map coordinates so a change of place does not move them. Sixteen slots, meshes and materials made at
startup. Off the valley's map the queries answer nothing and the drawing returns early.

**One size.** The queries answer a point, so every shot splashes alike.

**A swimmer's own shot starts under the surface** (the hand is at about -0.05 m), so it never crosses and never splashes; it
only bubbles where it ends. That is what the simulation answers, not something drawn around.

## Pictures

`--underfall`, `DEMO=1`, `SHOT_PRESS`, `SHOT_FRAME`. From the shore at `-81,420,3` facing +x, or swimming at `-30,548,3`. The
distance is from the fighter to the crossing; the camera is some metres further back. Nothing at 25 m was pictured: none of
the shots tried crossed the surface further than about 16 m from this shore.

| Picture | What it is | What is still wrong in it |
| --- | --- | --- |
| before_near_49 | Elementalist's bolt, 5 m, 10 frames after | No mark |
| after_near_42 / 49 / 59 | the same, 3 / 10 / 20 frames after | Flat pale cut shapes with no shading. At 20 frames the second ring (the shot run out, further on) sits on the first and reads as one stacked shape |
| before_mid_69 | Reaver's Shuriken, 12 m, 10 after | No mark |
| after_mid_62 / 69 / 79 | 3 / 10 / 20 after | Much dimmer and greyer than the near one; at 3 frames small and partly behind the crosshair |
| before_far_91 | Blood mage's shot, 16 m, 10 after | No mark |
| after_far_84 / 91 / 101 | 3 / 10 / 20 after | Small. It is found because it is under the crosshair; off to one side it would be easy to miss, above all late |
| before_spent_far, before_dive_41 | the swimmer's two shots, without the change | No mark |
| after_spent_far | a swimmer's bolt run out 22 m off, under water | **Nothing can be seen.** The mark is behind or above the swimmer, too small and faint |
| after_spent_fan_first | the Fan run out 8 m off, first strength | Barely visible specks |
| after_spent_fan | the same, strengthened | Visible if looked for, **still weak** against bright water; the rings are lost and the bubbles read as flecks |
| after_dive_34 / 41 / 51 | a swimming Champion's dodge, 3 / 10 / 20 after | The crown is regular and paper-like, and hides the body at the start. **The wake cannot be made out in any of them** |

There is no before picture for the Fan. The `after_near`, `mid`, `far`, `dive` and
`spent_far` pictures are from before the spent mark was strengthened, which changes only the spent mark.

## Cost

One splash against none, the same frozen frame (`near_49`, `--profile`, lavapipe, load average 14 on four cores, both run at
once): frame time about 637 ms before and 631 ms after over the last twelve readings, inside their 30 ms of spread; the
transparent pass rose about 2 ms in 90. **Several splashes at once were not measured**, nor the CPU cost of the two queries.
A splash is a few hundred triangles in seven entities, with at most sixteen splashes.

## Not seen or not checked

Nothing was heard: the sounds were judged from the spectrogram sheet only. No versus stage, waterfall or pinewood picture was
compared (versus is covered by a test that nothing is cued off the map). The bubbles of a dodge under water, the rewind key
and a crossing between places were not tried in the game.
