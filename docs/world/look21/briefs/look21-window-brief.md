# The great fall near the eye: threads of water, never a grey sheet

Read /home/user/video-game/target/look21-common.md first. The coordinator, on docs/world/look21/climb/slab_from_rest0_9m.jpg, "worst thing in" it: "where the great fall opens round the camera (game::window on the fall, within 24 m) the left half of the screen is a flat pale grey wash with ghost outlines of the trees and rock behind; it reads as a broken picture, not as spray. From the first rest the player stands in it for the whole start of the climb. Wanted: the fall thins to moving mist/threads near the eye, the world behind at its own colours, never a grey sheet."
The owner, earlier: "when you get close, it's just a tall solid wall thing."

What is there: crates/game/src/window.rs (`Fall`, `fall_open`, FALL_FROM 24 m to FALL_OPEN 8 m; `Ghost::over_a_fall`), the still sheet (`forms::skyfall`, the Underfall's part under `height_tone`), `scale::streaks` and `scale::mist` in front of it, the air's own fog in crates/look, and the shafts of daylight (lightwell.rs). FIND FIRST which of them makes the grey: take them away one at a time and look. The same grey with a hard level top edge covers half the screen at SHOT_AT=-20,590,8 SHOT_YAW=2.93 SHOT_PITCH=0.22: probably the same cause.

Then, for the Underfall's two falls only (every other place's falls pixel for pixel as they are):
1. Where the window is open, nothing of the sheet and no ghost of it: the world behind in its own colours.
2. In its place, threads: 20 to 40 narrow blended strips standing at the sheet's plane, 0.1 to 0.6 m wide, unequal, broken along their length, falling at about 15 to 25 m/s by the simulation's frame (light.wgsl draws lines and motes by a mesh's tag, `lightwell::send`; crates/game/src/climblight.rs shows how), each fading out within about 3 m of the eye. With a little fine spray low down. Together they cover no more than about a fifth of the picture and add no more than about a tenth to its mean brightness.
3. The edge where the whole fall begins again is torn threads and never a straight line.
4. Water, trees and rock behind have no ghost outlines.
Judge from rest 0 (as in the coordinator's picture), from slab 1 on its way up, from rests 1 and 2, and from the water in front of the fall. Before and after of each, and a film at real speed riding slab 1. No empty mesh; new materials on game::warm.
This is a stopgap done well, not the new great fall (docs/world/look20/briefs/look20-fall-brief.md), but build the threads so that it can use them.
