# The great fall as falling water

Read /home/user/video-game/target/look22-common.md first. Pictures docs/world/look22/fall/. Worktree /home/user/video-game/.claude/worktrees/fall, branch look22/fall, cut from the line.
Then read docs/world/look20/briefs/look20-fall-brief.md (the job: the idea, the shape, the order), docs/world/look19/fall/PLAN.md (the lead's plan), docs/world/look21/briefs/look21-window-brief.md and docs/world/look21/PARKED.md (the threads near the eye: a patch that is not right yet; take from it what serves).
The owner: "very very clearly a rigid thing shaped to look a bit like a waterfall. It has curves that just stay in one spot. And when you get close, it's just a tall solid wall thing." The coordinator, now: a flat sheet with ruled rows and a ruled, straight foot, the worst thing at the start of the climb.
SINCE those were written: the mist (`scale::mist`) already gives way to the eye and stays; `game::window`'s fall part (`Fall`, `fall_open`, `Ghost::over_a_fall`) is yours to remove once your water thins near the eye by itself; a changed MeshTag must be sent with `lightwell::send`; the caustic pool, beams and glints (lightwell.rs) stay; the climb's stones, slabs and lights (climblight.rs) stand in front of and inside the fall and must stay readable against it.
ORDER, each a commit and a picture to the lead before the next:
 1. The body: broken water falling, nothing that stays in one spot, no row, no ruled line, its outline torn by the pattern. From rest 0 (SHOT_AT as in docs/world/look21/small/mist_rest0_after.jpg's README) and the wake ledge, as stills six frames apart and a film. The old sheet and `scale::streaks` go, in the Underfall only.
 2. The foot: it breaks into spray and boil before it meets the water, and the water it meets moves outward in rings; no line. The lip bends over its notch.
 3. Near the eye: threads and gaps with the world behind in its own colours; from inside it a player still sees where to go.
 4. The small fall by the same code.
COST: at most what the old sheet, streaks and window cost in triangles, and at most two layers of blending over the whole face; say share of screen and layers at the ledge, rest 0 and close by. One new material, on game::warm. Every other place's falls pixel for pixel as they are.
Tests: that a pattern's place moves by the fall's speed between two frames; no empty mesh; WGSL compiles (a broken shader is silent on the desktop: look, and load the page).
