# The top of the climb, as rock (round 14)

Replaces round 13's placeholder (`../top13`): a ledge, a cairn, two pillars
and a box tower. Level data only, `crates/sim/src/underfall/summit.rs`.

## What is there (map metres; the lid's top is 190 m)

| What | Solids | Where |
| --- | --- | --- |
| The spur: turned slabs from the hole's west rim out over the fall's hole, hooked north-east at the tip, stepping up to 191.55 m | 6 | x -35.6 to -11, z 532 to 542 |
| Broken rim rocks along the edge | 3 | x -33 to -25, z 548 to 567 |
| Boulders rising north-west of the exit, up to 197 m | 4 | x -53 to -28, z 559 to 593 |
| The mountain: a leaning tall horn (to about 273 m) and a short one, sky between | 12 | about x -380, z 504 to 612 |

The walk from the exit (-24, 574): south-west round the first rock, south
along the rim, east out on to the spur. About 50 m.

**The lid's top stays flat.** The land is one height under each map point, and
under the lid that point is the cave floor, so no land can go over it. The
ground between the rocks is the lid's own mesh (`game/src/forms/lid.rs`).

## Pictures (Novice, Xvfb 1280x760, lavapipe, release)

`DEMO=0 SHOT_IDLE=<png> SHOT_IDLE_EXTRA=200 SHOT_AT=x,z,y SHOT_FACE=deg
SHOT_YAW=radians SHOT_PITCH=p game --underfall --novice`. `SHOT_FACE` turns
only the body; the camera's bearing is `SHOT_YAW`, which round 13's pictures
did not set.

- `a_stepping_off.png`: stood on the exit, -24,574,190.2, 196 degrees, -0.12.
- `b_look_down.png`: the spur's tip, -11.2,536.2,191.6, 85 degrees, -0.95.
- `c_mountain.png`: the rim by the exit, -33.5,572,190.2, 184 degrees, 0.03.

## Known faults

- The ground is a pale, almost featureless plate between the rocks.
- The mountain is stacked courses, and reads as layered, a little like a pile.
- The lid's drawn trees (no collision) stand along the west rim: the walk goes
  among their crowns, and they hide the mountain from the spur.
- The lid's drawn edge reaches about 7 m past where it is solid: a body that
  steps on to the turf there falls.
- Inside the rent but outside the fall's hole, the lid's top is solid but not
  drawn (the roof's infill draws only its underside and a cap far below).
- The course's lit crystal by the exit (`course::lip_crystals`) is a pale flat
  column at the left edge of `a`.
