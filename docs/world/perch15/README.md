# The pillar and the view on the builder's hill (round 15)

A small find where the climb toward the roof ends: `crates/sim/src/underfall/perch.rs`, held by
`crates/sim/tests/underfall_perch.rs`.

## What the climb is

The ledges a blind tester climbed toward the hole in the roof are the treads of the builder's hill
(`underfall/spray.rs`, the front way, 21 treads). They end on the hill's bare summit, about (-152, 397), y 84; the
east and north ways end there too. The roof is 135 m up and the hole over the wreck is about 370 m off to the
south. The climb is a bonus branch and no way out.

## What is there

- **The find is the view**: the whole fall, the climb up it and the lake in one sight (`e`).
- **A flat rock on the north-east brow**, at (-146.9, 398.3), top y 82.6, a walk on from the summit: the place to
  stand for it.
- **One weathered pillar on the southern brow**, (-148.2, 388.5), up to y 96: the mark seen from below, behind the
  look to the fall. Two fallen lumps under it. Nine round beds of rock, the widest under 4 m above the turf (at 4.9 m
  it failed the camera check beside it, so it is narrower than the 3 m radius asked).

An earlier pass had a horn, a notch, crystals and a tongue of rock; all are gone. No box; the way down is the way up.

## Pictures (Novice's camera, `game --underfall --novice`, `DEMO=0 SHOT_IDLE`, 1280x760, lavapipe)

| Picture | `SHOT_AT` (x,z,y), `SHOT_YAW`, `SHOT_PITCH` | What is still wrong |
| --- | --- | --- |
| `a_from_the_first_tread.jpg` | -152,354.5,26.4 / 1.48 / 0.75 | The pillar stands over the treads and reads as rock, but small, and only when looking up. |
| `b_from_the_dome.jpg` | -148,346,14.2 / 1.59 / 0.75 | The same. |
| `c_arriving.jpg` | -158,397,81.9 / -0.73 / -0.05 | Reads as rock, but banded: a stack of beds more than one worn column. The top is out of frame. |
| `d_at_its_foot.jpg` | -153,392,81.8 / -0.66 / 0.3 | The worst: close to, each bed is a skirt with a flat dark underside, plainly stacked. The renderer draws each round as its own boulder. |
| `e_from_the_rock.jpg` | -146.9,398.3,82.9 / 0.5 / -0.15 | The view. The rock underfoot is a smooth slab, much like the turf beside it in this light. |
| `h_from_the_shore.jpg` | -40,330,1.5 / 2.65 / 0.55 | The pillar reads clearly on the summit with the climb leading to it. It is thin at this distance. |

## A renderer fault found on the way (`crates/game`, not fixed here)

`crates/game/src/forms/shore.rs`, `worn`, the loop `for i in 0..cuts`: `lim = reach - lean * y` goes below zero on a
tall rock; a vertex with `lim < proj < 0` then has `lim / proj` above 1, `.max(0.6)` lets it through, and it is
thrown far out: long flat blades, tens of metres.

To see it, on the Underfall put a single `Shape::Round` of `Material::Rock` under 12 m tall (so it is drawn as a
boulder), radius 1.9 m at the foot and 1.4 m at the top, at map x -157.8, z 393, from y 77.5 to 85.2 (a second:
x -157.1, z 403, y 76.5 to 85.6, radius 2.1 to 1.2), and look with `SHOT_AT=-158,397,81.9 SHOT_YAW=1.18`. Also: a
round rock of 12 m or more is drawn as a stem of the lid (`forms::stem`), flared and carried 16 m past its box.
