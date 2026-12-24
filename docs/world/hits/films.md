# The numbers in the game (`--hits stream`)

The mockup the motion follows is `7_ro_hop.jpg`. Left, the mockup; right, a
frame of the game: [beside_the_mockup](beside_the_mockup.jpg). Look's half
(`--hits body`) is not in these pictures.

**The motion.** A number starts big at the struck body, hops about the body's
height (held between 90 and 150 px at 760 tall), drifts to the camera's right
and shrinks to nothing as it falls, about 0.9 s; a heavy one is orange, hangs
at the top and lasts 1.1 s. So that fast hits do not lie on one another, three
in turn start 8, 36 and -20 px from the middle and drift 1.2, 1.8 and 0.6 of
a hop. From the second hit a yellow total stands over the bar (under it when
the bar is at the screen's top). Every knob is at the top of
`crates/view/src/hits.rs`.

Films are every third simulated frame, played at half speed (`SHOT_FILM`).

| Film | What | What is wrong |
| --- | --- | --- |
| [nine](nine.gif), [sheet](nine_sheet.jpg) | fast blows of 14 on the Ridgeback, the Elementalist, about one every 12 frames | on a body this tall the numbers cross its own head and legs; a light 14 shrinks to a speck before it goes |
| [before](before.gif), [sheet](before_sheet.jpg) | the same presses, `--hits off` | |
| [heavy](heavy.gif), [sheet](heavy_sheet.jpg) | a heavy blow (311) among light ones, gnawers | the body struck is at the screen's right edge, so the number is held in and the total crowds it |
| [kill](kill.gif), [sheet](kill_sheet.jpg) | the Champion's hammer into the pack, two die | numbers from the nearest bodies are drawn over the button tiles; a pack's nine 80s are nine equal numbers, and a kill looks like any other blow |
| [miss](miss.gif), [sheet](miss_sheet.jpg) | three swings at nothing | **the miss's opening is all but invisible on pale ground** |

**The crosshair.** The tick for a hit reads well and is not too much, though
in a fast string it is on more than off. The opening for a miss is too little,
not too much: thin grey on grey.

Not filmed: the recruit against the Underfall's small animals (gnawers stand
in for small bodies), `--hits rise`, a swarm.
