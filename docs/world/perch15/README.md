# The view on the builder's hill (round 15)

Where the climb toward the roof ends: `crates/sim/src/underfall/perch.rs`, held by
`crates/sim/tests/underfall_perch.rs`.

## What the climb is

The ledges a blind tester climbed toward the hole in the roof are the treads of the builder's hill
(`underfall/spray.rs`, the front way, 21 treads). They end on the hill's bare summit, about (-152, 397), y 84; the
east and north ways end there too. The roof is 135 m up and the hole over the wreck is about 370 m off to the
south. The climb is a bonus branch and no way out.

## What is there

**The find is the view**: the whole fall, the climb up it and the lake in one sight. To stand for it there is one
flat rock on the north-east brow, at (-146.9, 398.3), top y 82.6, a walk on from the summit. Nothing else is built;
a pillar and crystals were tried as a mark seen from below and taken out.

## Pictures (Novice's camera, `game --underfall --novice`, `DEMO=0 SHOT_IDLE`, 1280x760, lavapipe)

| Picture | `SHOT_AT` (x,z,y), `SHOT_YAW`, `SHOT_PITCH` | What is still wrong |
| --- | --- | --- |
| `e_from_the_rock.jpg` | -146.9,398.3,82.9 / 0.5 / -0.15 | The rock underfoot is a smooth slab, much like the turf beside it in this light. |
| `c_arriving.jpg` | -158,397,81.9 / -0.73 / -0.05 | Nothing here says to walk on to the rock; it is behind the camera's look. |
| `h_from_the_shore.jpg` | -40,330,1.5 / 2.65 / 0.55 | The summit is bare: nothing seen from below says there is something up there. |

## For Look (`crates/game`, none fixed here)

- **Blades.** `forms/shore.rs`, `worn`, the loop `for i in 0..cuts`: `lim = reach - lean * y` goes below zero on a
  tall rock, and a vertex with `lim < proj < 0` is scaled by `lim / proj` above 1, far out. To see it: a
  `Shape::Round` of `Material::Rock` at x -157.8, z 393, y 77.5 to 85.2, radius 1.9 to 1.4, from
  `SHOT_AT=-158,397,81.9 SHOT_YAW=1.18`.
- **Tall rounds.** A round rock of 12 m or more is drawn as a stem of the lid (`forms::stem`), flared and carried
  16 m past its box.
- **Cups.** Stacked round rocks are each drawn as their own boulder, so a column of them reads as a stack of cups.
