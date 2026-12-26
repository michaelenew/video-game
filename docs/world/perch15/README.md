# The view on the builder's hill (round 15)

Where the climb toward the roof ends: `crates/sim/src/underfall/perch.rs`, held by
`crates/sim/tests/underfall_perch.rs`.

## What the climb is

The ledges a blind tester climbed toward the hole in the roof are the treads of the builder's hill
(`underfall/spray.rs`, the front way, 21 treads). They end on the hill's bare summit, about (-152, 397), y 84; the
east and north ways end there too. The roof is 135 m up and the hole over the wreck is about 370 m off to the
south. The climb is a bonus branch and no way out.

## What is there

**The find is the view**: the whole fall, the climb up it and the lake in one sight. To stand for it there is a
flat rock on the north-east brow, at (-146.9, 398.3), top y 83.6, nearly two metres proud of the turf under it.
Two bare slabs break through the turf from the summit's middle to it (tops 84.1 and 83.85), each a walked step, so
the outcrop leads the eye and the feet there. From one of the two arrivals its edge shows on the skyline. The rock
cannot stand higher: the top of the north way up the hill would lose its sight into the hole in the roof
(`tests/fall_way.rs`). A pillar and crystals were tried before as a mark and taken out.

**The way up shows it.** The brow hides the standing rock from below, so four low slabs
(`perch::BREAK`) break through the turf on the near side of it, beside the walk and south of it,
from where the last tread arrives to the brow: no two alike in size, turn or spacing, their bare
downhill faces toward somebody arriving. Held by `bare_rock_shows_from_the_last_tread`. They are
walked past; nothing on the way needs a hop.

## Pictures (Novice's camera, `game --underfall --novice`, `DEMO=0 SHOT_IDLE`, 1280x760, lavapipe)

| Picture | `SHOT_AT` (x,z,y), `SHOT_YAW`, `SHOT_PITCH`, `SHOT_FACE` | What is still wrong |
| --- | --- | --- |
| `t_from_the_last_tread.jpg` | -162,398.7,79.5 / -0.3 / 0.15 / -17 | The nearest slab fills the lower right and reads as a boulder with flat sides. A dark clump that was there before stands in front of the far rock. |
| `d_arriving_from_the_treads.jpg` | -158,397,81.9 / -0.2 / 0.0 / -11 | The rock goes on over the brow. The far pieces are small and dim. |
| `c_arriving.jpg` | -158,397,81.9 / -0.73 / -0.05 / -42 | The best of them. The slabs' sides are steep and smooth. |
| `g_arriving_looking_right.jpg` | -158,397,81.9 / 0.15 / -0.05 / 9 | The near pieces at the foot of the frame look like blocks. |
| `f_from_the_middle.jpg` | -153,397,83.8 / 0.21 / -0.15 / 12 | The three slabs to the standing rock are smooth and near one colour, so they read as one long shape. |
| `e_from_the_rock.jpg` | -146.9,398.3,83.9 / 0.5 / -0.15 / 29 | The rock underfoot is a smooth slab, much like the turf beside it in this light. |
| `h_from_the_shore.jpg` | -40,330,1.5 / 2.65 / 0.55 / 152 | At most a small knob over the treads; it says little. |

`e_` and `h_` were taken before the slabs on the way up and not again. From the third tread from the
top (-161.3,405,76.6 / -0.55 / 0.2 / -32) the higher treads and the brow are in the way and the rock
says nothing; no picture of it is kept.

## For Look (`crates/game`, none fixed here)

- **Blades.** `forms/shore.rs`, `worn`, the loop `for i in 0..cuts`: `lim = reach - lean * y` goes below zero on a
  tall rock, and a vertex with `lim < proj < 0` is scaled by `lim / proj` above 1, far out. To see it: a
  `Shape::Round` of `Material::Rock` at x -157.8, z 393, y 77.5 to 85.2, radius 1.9 to 1.4, from
  `SHOT_AT=-158,397,81.9 SHOT_YAW=1.18`.
- **Tall rounds.** A round rock of 12 m or more is drawn as a stem of the lid (`forms::stem`), flared and carried
  16 m past its box.
- **Cups.** Stacked round rocks are each drawn as their own boulder, so a column of them reads as a stack of cups.

## Found by a blind walker (2026-12-23)

Walk 4 of `docs/world/playtests/2026-12-23_hill` (audit PASS), a Novice set down on the last tread, with the testers'
picture that draws rock through turf: "stones stepping up a dome in front of me", then on to them, over the brow and on
to the standing rock itself, (-146.3, 397.7) y 83.6, by frame 305. They stood there until frame 725 and looked at the
hole in the roof, the terraces and the pillar with stones spiralling up it. One walk. They then fell twice going down.
