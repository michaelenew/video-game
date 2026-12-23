# The swimmer: the back dodge, the splash, the hit and the stagger

The causes are in `../../look17/motion/README.md`. Pictures: the Underfall's
lake at `-30,548,3`, a Champion, `SHOT_SLOW=1`, one simulation frame each, the
number being frames from the first frame of the state. "Behind" is the
fighter's own camera, "side" is `SHOT_PORTRAIT=0,90,4,1.1`. Before is the
game as it was, after is this branch, with the same commands. Blows are
`SHOT_STRUCK` (the state only: no knockback, freeze, sound or effect);
dodges are `SHOT_PRESS`.

## What changed

- **Back dodge.** No yaw past 112.5 degrees off the facing (the keys give a
  side at 90 and a back diagonal at 135, so nothing sits on the line): the
  body leans back, legs kicking in front, arms ahead. The facing is locked for
  a dodge and the velocity set once; a test checks a real dodge keeps one
  shape on every frame for S, S+A, S+D, A, D and W.
- **Drifting backward** no longer lies into the front crawl: the eased speed
  goes to nought, so the body sculls upright. This also changes a swimmer
  holding S, who used to crawl face down while going backward.
- **Splash.** See the table. Nobody has heard any of it.
- **Hit and stagger** fade in over 2 frames with half on the first, not 6 with
  nothing on the first. Water entry mid-hit keeps the 6.
- **Stagger.** One arm thrown up as the other drops, elbows bent, legs kicking
  out of step, counted from the frame it began.

## Levels (of the WAVs, full scale 1)

| Sound | Peak before / after | Loudest 50 ms | Length |
| --- | --- | --- | --- |
| Shot into water | 0.75 / 0.45 | 0.22 / 0.13 | 0.45 / 0.30 s |
| Swimmer's dodge | 0.60 / 0.55 | 0.19 / 0.18 | 0.60 / 0.75 s |
| Blow on flesh, 0.5 | 0.67 | 0.11 | 0.30 s |
| Blow on flesh, 0.9 | 0.90 | 0.26 | 0.40 s |

Both splashes started on a step (first sample -0.31, -0.21) and now start at
nought. Three at once, by calculation (a near source reaches the mix at about
0.6 of the WAV, identical ones add in step): three shots 0.81, three dodges
0.99; before 1.35 and 1.08.

## The pictures, and what is still wrong in each

- `dodge-back-side.jpg`: the throw is one shape and one direction. The legs
  alternate only a little, the arms are still for the whole dodge, and it
  goes back to upright quickly (+27..+33).
- `dodge-back-behind.jpg`: no spin. Still hard to read from here: the body is
  small, the weapon coil covers the trunk and the legs are faint under water,
  so it says "upright in a splash" more than "shoving back".
- `dodge-back-left-side.jpg`: the same shove. Nothing in the body says left.
- `dodge-back-left-behind.jpg`: the same as straight back; only the camera
  and the wake show the diagonal.
- `light-hit-side.jpg`: shows at +0. The arm flies up at +1 and most of it is
  gone by +4; it is brief.
- `light-hit-behind.jpg`: shows at +0, but it is small and under water.
- `heavy-hit-side.jpg`: immediate. The frozen backbend
  after it is as it was (not part of this job).
- `heavy-hit-behind.jpg`: immediate; the head and arch are hidden behind the
  arm and coil.
- `stagger-side.jpg`: floundering, not balancing. From the side the legs
  still read partly as running on the spot, and the weapon coil swings with
  the raised arm, in front of the face at times.
- `stagger-behind.jpg`: no T-pose. The arms are small on screen and the legs
  barely show through the water.
- `sound-splash.jpg`: spectrograms, before over after. The shot is now a thin
  short chirp, the dodge a long low wash. A picture of a sound, not a hearing;
  the dodge's cell is clipped, it runs longer than the sheet's width.

## Not done

- Forward dodge from behind, the wake, the heavy hit's frozen arch, attacks
  and Held are as the motion report has them.
- A back-diagonal dodge that slides along a wall could lose one half of its
  velocity and change shape; not tried.
- Frame cost not measured: a few comparisons and a pose's channels, for a
  swimmer only.
- No waterfall or pinewood pictures: nothing outside deep water changed, which
  `view/tests/swim.rs` checks for dodges, attacks and states on dry land.
