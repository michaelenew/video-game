# The great crystal on the builder's hill (round 15)

A small find where the climb toward the roof ends: `crates/sim/src/underfall/perch.rs`, held by
`crates/sim/tests/underfall_perch.rs`.

## What the climb is

The ledges a blind tester climbed toward the hole in the roof are the treads of the builder's hill
(`underfall/spray.rs`, the front way, 21 treads). They end on the hill's bare summit, about (-152, 397), y 84; the
east and north ways end there too. The roof is 135 m up and the hole over the wreck is about 370 m off to the
south. The climb is a bonus branch and no way out.

## What is there

**One spire of blue crystal** on the summit's southern brow, at (-148.5, 388.5), from y 72 to y 100, with two small
ones at its side and three low rocks round its foot. It stands on the brow, not the top, so that it shows from the
foot of the climb past the treads overhead. Its shaft is over two metres broad where it shows, its top is 35 m
under the roof, and it cannot be climbed to anything. All `Shape::Round`, no box. The way down is the way up.

An earlier pass had a horn, a notch, a knot of crystal and a tongue of rock over the lake; they competed, and all
but the crystal went. The view from the summit needs nothing built.

## Pictures (Novice's camera, `game --underfall --novice`, `DEMO=0 SHOT_IDLE`, 1280x760, lavapipe)

| Picture | `SHOT_AT` (x,z,y), `SHOT_YAW`, `SHOT_PITCH` | What is still wrong |
| --- | --- | --- |
| `a_from_the_first_tread.jpg` | -152,354.5,26.4 / 1.48 / 0.75 | The shaft stands over the treads, readable but small and the same blue as the roof's crystals. Looking level, a player would not see it: it is well up the view. |
| `b_from_the_dome.jpg` | -148,346,14.2 / 1.59 / 0.75 | The same. Only its upper part shows; nothing says there is a summit round it. |
| `c_arriving.jpg` | -158,397,81.9 / -0.73 / -0.05 | The top is out of frame. The crystal is flat blue with no facets or glow. The seat rocks are hidden by the brow. |
| `d_at_its_foot.jpg` | -153,392,81.8 / -0.66 / 0.3 | Close to, it is a plain pale cone filling the view. (Taken before the shaft was broadened.) |
| `e_the_view.jpg` | -152,397.5,84 / 0.5 / -0.15 | The view over the lake and the fall from the summit; the crystal is behind the camera. Grass and nothing else underfoot. |

No light of its own: the simulation has none to give, and the drawing is `crates/game`'s.

## A renderer fault found on the way (`crates/game`, not fixed here)

`crates/game/src/forms/shore.rs`, `worn`, the loop `for i in 0..cuts`: `lim = reach - lean * y` goes below zero on a
tall rock; a vertex with `lim < proj < 0` then has `lim / proj` above 1, `.max(0.6)` lets it through, and it is
thrown far out: long flat blades, tens of metres.

To see it, on the Underfall put a single `Shape::Round` of `Material::Rock` under 12 m tall (so it is drawn as a
boulder), radius 1.9 m at the foot and 1.4 m at the top, at map x -157.8, z 393, from y 77.5 to 85.2 (a second:
x -157.1, z 403, y 76.5 to 85.6, radius 2.1 to 1.2), and look with `SHOT_AT=-158,397,81.9 SHOT_YAW=1.18`. The
find's own rocks are squat (no taller than twice their radius) and do not show it.
