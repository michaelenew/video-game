# The crag as a hill (mound6)

Built in `crates/sim/src/underfall/layout.rs` (`mounds`, the land) and `crates/sim/src/underfall/spray.rs` (the ways, the den), held
by `crates/sim/tests/fall_way.rs`. Pictures: `--underfall --novice`, `DEMO=0`, Xvfb + lavapipe, release build, `SHOT_IDLE` with
`SHOT_IDLE_EXTRA=200`, the fighter's own camera (`shots/shot.sh`, untracked).

## What was wrong, and the call

The crag of crag4, crag5 and crag6 was boxes on the lake's flat bed: a stepped pyramid, then slopes of boxes. A blind tester called it
"a golden shrine with pillars" (the gold was the den's corbels, drawn in the sandstone material, and the pillars were its walls). The
owner's rule is that natural terrain has a natural shape. A box has ruled edges, however many are stacked, so the hill is now **the
land**: `valley::land::Mound`, a height function (a centre, a radius, a height, a smoothstep), summed into the height sample, so the
collision, the renderer's mesh, the growth and the camera all have it with no code of their own. Boxes are kept for exactly three
things: the treads of the ways up, the den, and a few fallen blocks at the foot of the den's way.

## The shape (`layout::mounds`, centimetres on the map)

Four mounds. **h/r is the height over the radius; the steepest a mound is is 1.5 h/r, half way up it** (`Mound::steepest`). Under the
land's `terrain_steepest` of 1.05 a body walks it; over it, it is a wall.

| mound | centre (m) | r (m) | h (m) | h / r | steepest | a body... |
| --- | --- | --- | --- | --- | --- | --- |
| the dome | -105, 604 | 62 | 34 | 0.55 | 0.82 | walks it, all round |
| the crag, on the dome | -96, 626 | 46 | 58 | 1.26 | 1.89 | cannot walk its flank: a wall |
| the west shoulder | -132, 618 | 30 | 16.5 | 0.55 | 0.83 | walks it |
| the knuckle, east | -66, 640 | 32 | 17.5 | 0.55 | 0.82 | walks it |

None is at 1.0 to 1.5 (`the_hill_is_a_walk_below_and_a_wall_above` fails one that is). The sums: the summit is 79.5 m over the bed
(at -98, 622), the dome's walkable ring ends at about 22 m, and above it the wall is **a gradient of about 1.9 to 2.4, and to 3.3
at the crag's join with the knuckle on the east flank (-64, 630)**, measured over the whole hill (a gradient sample a metre: 1,777 between 0.5 and 1, 1,291 to 1.5, 1,631 to 2, 1,274 to 2.5,
133 to 3, 27 from 3 to 3.5, none steeper). The summit is a rounded cap, 0.1 to 0.7 steep, the one place a body walks round the top. The den is at the hill's
east foot, not under it: a heightfield has no ceiling, so the land over the tunnel stays under its floor (5.1 m at the most over the
den, porch and bunker against a floor slab at 6.9, `nothing_stands_in_the_tunnel`), and the hill rises to the west of it.

**Ways (roads) the mounds cover**, for the engine lead's condition: the lake's shallows and the deep water inside them (all four lie
over both), and the edges of two pool-bank slumps, the one that starts at (-44, 680) (under the knuckle's rim) and the one that starts
at (-26, 632) (under the rims of the dome, the crag and the knuckle), where a mound is a few centimetres to about 3 m high. No mound
reaches a rim band or a room's door: the Underfall has no room pads, and `Land::raised` now refuses a mound that would
(`tests/mound.rs`). Every pool exit is still walked (`tests/no_traps.rs`: 0 traps, 0 cannot-get-back, all five movers).

## The ways up (`spray::WAYS`)

Three, from the foot of the hill to the summit, **each a line of treads laid by walking the real land**: a tread is a box whose top
is 0.4 m over the ground at its middle, the part of its top that the next tread does not cover and the land does not rise over is its
**stand**, 3 by 3 m at the least. On a wall of 2 or more a way that rises 2 to 3.3 m a tread cannot go straight up: each is a
spiral round the hill, 80 to 100 m of it. The tool (`shots/tools/treads.rs`, not committed: floats, a bilinear grid of the land, a
search by seed) wrote the table once; **the table is level data, integers in centimetres, in `spray.rs`**, and the tests walk it.

| way | from | treads | to | what it does |
| --- | --- | --- | --- | --- |
| the front way | (-93, 580), 17.5 m up the dome, in view of the wake spot | 21 | the summit's ground, 78 m | climbs the south-east side to the east, crosses the north and comes up the west |
| the east way | (-55, 607), at the east foot | 27 | the summit, 77 m | north up the east flank, west along the north, south down the west |
| the north way | (-118, 661), the north-west shallows | 28 | the summit, 78 m | up the west side, then round the south |

They share no tread and begin 20 m apart or more. Each rise is 2.0 to 3.3 m (a Novice's held jump rises 4.0), each gap 4.5 m or
less, each stand 3 by 3 m. A third *way* that is honest was found (the search left the west flank "no solution" with the
bearings that gave the first two, and found it from the north): this is three, not two and a feeder. **Every hop is jumped up and
back by every mover** (`every_mover_climbs_every_route`, `every_mover_gets_back_down_every_route`); the last, onto the summit's
ground, is a jump where it climbs more than 0.8 m (the east and front ways) and a walk where it does not.

## Boxes

**107: 76 treads, 9 for the den's shell and tunnel, 7 at the foot of the den's way
(the block, the two spills, the porch, three fallen blocks) and 15 stones in the spray field** (`the_boxes`). It was 194. The target
was about 90 to 100: this is the cost of three ways of 21 to 28 treads; two ways and a feeder would be about 85.

What was taken out of `spray.rs`: the three tiers' strips, the cladding, the talus, the aprons, the cairns, the rim, the heaps'
nesting rule and the 9 `HeapSpec`s.

## What a fall lands on

There are no edges now to dive off: a fall off a tread lands on the hill. `a_dive_off_the_hill_is_survived`: from the middle and the two lowest
corners of every stand of every way (76 treads), every mover, eight directions (outward only), jump held, no dodge / a dodge at 5 / at
25 frames, left to settle for up to 600 frames: **20,760 dives, 0 die**; the least health left was **1 of 1000** (a Blood mage off a
41 m stand of the north way, north-east: a knife edge, below). The leap lands on the wall (a fall of about 7.2 m squared of the slope's gradient before the first contact,
41 m at 2.4, fall_free 9 m and 25 a metre past), and the lake: a body that ends on the bed or in the pool (the knuckle's north
flank falls to the plunge pool) is alive and gets out by the pool's slumped banks. 1,004 of the dives end on the bed or in the pool. **A plain fault: that
Blood mage dive keeps 1 health, and the hill's north face is one drop toward the pool; the check is "alive", with no margin. A
steeper-than-2.4 patch (3.3 at the crag's join with the knuckle, the east flank) is under no way's tread but the east way's 5th to 8th,
which survive.**

## Camcheck

`cargo test --release -p sim --test fall_way -- --ignored --nocapture camcheck_stops`, then
`cargo run --release -p view --example camcheck -- underfall "<line>"` (`shots/cc.sh`):

| route | stops | snapped in | cramped | result |
| --- | --- | --- | --- | --- |
| the front way | landing end of every stand | 0.3 % | 2.9 % | PASS |
| the east way | landing | 0.1 % | 0.8 % | PASS |
| the north way | landing | 0.0 % | 0.8 % | PASS |
| the front way | middle of every stand | 0.5 % | 2.9 % | PASS |
| the east way | middle | 0.2 % | 0.8 % | PASS |
| the north way | middle | 0.2 % | 0.8 % | PASS |
| standard route (`-21,23.8,100; ...; -8,100,100`) | | 0.5 % | 3.1 % | PASS |

## Costs

Release, alternating before/after runs of one binary pair (before: `mounds()` empty), 7 best-of runs x 3:

| | before | after |
| --- | --- | --- |
| a land sample at the Lip's end (x -100..99, z 0..398, uncached) | 160-167 ns | 161-166 ns |
| a land sample over the hill (x -170..-40, z 540..670) | 332-340 ns | 370-377 ns |
| `World::advance`, idle at the Lip | 13.26-13.35 us | 13.66-13.71 us |

The land sample over the hill costs a tenth more (four mounds, each a square root and a smoothstep, in the cells they reach); at the
Lip it is the same. The Lip's step is 0.4 us (3 %) dearer in all three pairs, which this does not explain: nothing at the Lip is near a
mound; the growth table is 1,066 plants longer (which does not move a step either: it is queried by body). It is far inside the
budget (one `advance` is a forty-eighth of a frame, 347 us).

## Pictures

1. `1_wake_spot_toward_the_fall.png`: the wake spot toward the fall. **Fault: the hill is 580 m off, pale and hazy; it is the
   grey wedge to the right of the fall, readable as a hill and no more.** Fixing it is the sky's and the fog's, not the land's.
2. `2_from_the_lake_shore.png` (`SHOT_AT=-70,470,40 SHOT_YAW=1.57 SHOT_PITCH=0.3`): the hill from the shore, against `crag6/2_...`.
   A smooth dome and a wall, the three ways as a spiral of dark treads. **Fault: the treads read as a chain of flat brown cards, a
   path of stepping stones; and the den at its foot is a grey block with a doorway.**
3. `3_from_the_east_shore.png` (`SHOT_AT=200,620,3 SHOT_YAW=3.2 SHOT_PITCH=0.08`; at (274,621) the camera is on the lid, in daylight,
   and 160,618 likewise: a y must be given): the view where a tester saw the "shrine": a hill, with a trail up it. The den is a
   small box at its foot, left of the fall.
4. `4_a_way_up_close.png`: the front way's first treads from the dome's grass. `4b_on_a_tread_below_the_wall.png`: on the east way's
   third tread, the wall to the right (smooth: the land has no rock detail on it) and the treads rising along it to the left: dark
   brown slabs 7 m across with clean edges. **Fault: they read as stairs cut for the purpose, not as fallen rock. Several earlier
   attempts at this picture (stood on a higher tread facing the next) came out filled by the tread ahead, a dark plane the camera
   is close to: the camera sits against a 7 m box when the next tread is a riser's distance away.**
5. `5_from_the_top.png`: the summit (-98, 620), grass and trees, the fall ahead and the hole in the lid over it: the top says
   "next is there" (`the_top_of_the_hill_looks_into_the_hole_in_the_lid`, from every way's summit pad).
6. `6_the_den_and_the_foot_of_the_hill.png`: the den's block from the bed. **Fault: the front is flat, a gatehouse; the corbels are no
   longer gold (rock now), but the shell is boxes. A knoll beside it (a mound whose rim stays off the den) would soften it.**

## Faults, plainly

- The treads are boxes on a slope, 7 m square and up to 6 m thick, **hanging by their downhill edge** (a tread's bottom is its top less
  6 m, or the lowest ground under it less half a metre, whichever is higher; on a wall of 2.4 the ground falls 17 m under 7 m): each
  is a ledge standing out of the slope with air under its lip, not a slab sunk into it. Nothing can get under one (a wall is a wall), so
  `no_traps` is clean, and the picture shows them as shelves.
- 107 boxes against a target of 90 to 100 (three ways).
- The den is a block. The tunnel (8 x 7 x 18 m, 6.9 m floor) cannot be inside the hill.
- The hill's wall has no detail of its own: the land is a smooth surface and the growth stands on the gentle part of it.
- A cave's dome is not there to see from under the lid: the hill is 80 m, the lid is 135 m over the bed.

## Knobs

`layout::mounds()` (four lines: centre, radius, height); the tool's table in `spray.rs` (`FRONT`, `EAST`, `NORTH`) is level data to be
regenerated by the tool when a mound moves (every stand must stay over the ground: `every_stand_is_over_the_land_and_every_tread_is_a_ledge`
says which); `SHELL_SIDE` and `SHELL_TOP` for the den's shell; `WALK_UP` for the summit hop.
