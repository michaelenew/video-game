# The bowl, made into ground (2026-12-26)

The numbers are `crates/sim/src/underfall/bowl.rs`. The pictures are drawn
from the land itself by a script, not by the game: standing eye 1.7 m, 60
degrees wide, trees as cones, rocks as stacked discs, the Shelf's solids as
their bounding boxes (so they look far bigger and squarer than in the game).

| Picture | What it shows | What is still wrong |
| --- | --- | --- |
| `land.png` | From above. The floor falls to the fall's hole from the east; broad swells; the ring broken, with the scree apron and two terraces in the south-west; the river's two bends; groves, great rocks | The west half is nearly flat (the animals' grounds, 2 m at most); the apron reads as a rounded shelf; the west wall is still the evenest stretch |
| `eye_climb_out.jpg` | West from the climb-out | All Shelf and summit stone; the right half is the boulder `summit::RISE[2]`. No fold of ground in front of the tower |
| `eye_camp_river.jpg` | From the camp to the river | No tree in view beyond the water; the far bank is one smooth rise |
| `eye_halfway.jpg` | Halfway to the mountain, along the worn way | Flat underfoot: the way's strip is level and the swells beside it low |
| `eye_tail_drag.jpg` | From the tail's place, along the drag | The foreground is still a level green: the fold between drag and body is off to the right and only 2 to 5 m |
| `eye_new_hole.jpg` | North from the new hole's rim | The barest view: holes, tail's place and animals' ground hold it level |
| `eye_saddle.jpg` | In from the saddle, over a shoulder of ground; the climb is 24 degrees at its steepest | The near slopes are smooth and bare |
| `eye_fall.jpg` | From the river's upper bend to the fall | The face above the water is one smooth dark sheet in this drawing |
| `eye_south_spur.jpg` | From the south spur | Trees are all one kind of cone here, so groves look alike |

**The fall in the notch** follows the rock, 0.5 to 2 m deep from the foot to
19 m up. The rock was brought out under it (small mounds), since a water way
alone cannot hold a cliff. It comes out of the foot of a tall face: the ridge
stands whole behind it, 70 m over the floor (there was a dry cut through it,
and everybody could walk and jump out that way).

## Moving a swell

The bowl's 500-odd mounds are not typed by hand. `mound_parts.txt` holds the
pieces somebody chose, one block each, in metres:

    part swell-041  0 0  1 1              name, dx dz (move), tall wide (scale)
      -140 145 -160 205 70 59.5 2.5 2     x0 z0 x1 z1 radius0 radius1 height0 height1

`ring-*` and `mass-*` are on the ridges, `bowl-*` make the floor fall to the
fall's hole, `swell-*` are the swells, `fall-*` are the rock under the fall.
To move or reshape one, edit its `dx dz tall wide` (or its lines), then:

    ./scripts/cargo.sh build --release -p sim --example bowl_map
    python3 docs/world/bowl32/mounds.py
    ./scripts/test-all.py -p sim --only bowl,bowl_join,bowl_walk,shelf,shelf_run

`mounds.py` (needs numpy) adds the small hollows that keep what stands on the
grass level, and writes `MOUNDS` in `bowl.rs`. **Do not edit `MOUNDS` by hand:
the next run overwrites it.** The script does not check lanes, holes or
crests; the tests do. `land.png` and the eye pictures are not remade by it.

**Not judged in the game.** No game build was made.
