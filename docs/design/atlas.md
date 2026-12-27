# The atlas — one map, read a tile at a time

*Built 2026-10-09. The code is `crates/sim/src/atlas.rs` (the map and its
tiles), `crates/sim/src/valley/layout.rs` (where the valley's places go),
`crates/sim/src/valley/open.rs` (the rules that make it play as one piece),
`crates/sim/src/arena/mod.rs` (`Terrain`, which every query goes through) and
`crates/game/src/stream.rs` (distance loading). Tests: `sim/tests/atlas.rs`,
`sim/tests/valley.rs`, `net/tests/ggrs_synctest.rs`.*

![The valley as one map, from above](gallery/atlas.png)

*`cargo run -p look --example atlas`: every place where the layout put it,
doorways outlined (gold open, grey behind a waystone).*

## Why

An arena is one table of boxes, and every query walked the whole table:
collision, the floor under a point, the aiming ray, a creature's sight. That is
why an arena was capped at sixty-four boxes, and why the valley was a string of
separate rooms joined by teleports ("seams"). The ask was the opposite: **the
whole valley, its fights and Hearth as one contiguous map**, built so that it
can grow to millions of boxes, and it has to work with two players over
rollback netcode.

So there are two problems, and they are separate:

1. **A frame must cost what is near the bodies, not what is in the world.**
   That is a *spatial index*: the map is cut into square tiles, and a question
   reads only the tiles near it.
2. **The screen must hold only what is near the camera.** That is *distance
   loading*: pieces are drawn when the camera comes within reach and dropped
   when it goes away again.

## The map (`sim::atlas`)

- **Places on one map.** Each place is still an arena, drawn in its own
  coordinates exactly as before. The map puts each one at an offset, cuts the
  doorways where two places meet, and adds the few boxes that belong to no
  place (a cliff round a room, a door's sill). The valley's map is 41 places
  (five of them the class halls) and 16 doorways, and about 12,000 boxes since the Great Wood, the Needle, the
  ranges, the Deep and the High Plane -- ten thousand of them the Wood's grown
  trees.
- **Hidden boxes, and the trees.** A box of no place can be marked hidden
  (`Plan::hidden`, `Atlas::hidden`): stood on and run into, but not drawn,
  because something else draws what it is. The Wood's grown trees
  (`sim::valley::trees`) are the one case: the map keeps each tree's skeleton
  (`Atlas::trees`), the renderer draws the skeleton (`game::grove`), and the
  boxes built from it are hidden. The camera does not keep out of a hidden
  box (`Terrain::seen_around`), nor of any box too small to hold it off
  (`Atlas::holds_the_camera`, valley.md "What holds the camera off"); the
  renderer cuts it away round the line to the fighter instead.
- **Tiles.** The map is cut into 16 m squares. Each tile lists the boxes that
  touch it, in map order, and the places whose footprint does. A query over a
  box reads the tiles under it and merges their lists in map order, each box
  once. The busiest tile held 18 boxes until 2026-10-15; a tower and a tree
  two hundred metres tall stack theirs into the tiles under them -- the
  Needle's column about eighty, a grown giant's about two hundred, an Elder's
  crown the most at about two hundred and thirty -- nearly all of which a
  query turns away at its first comparison of heights (`tests/budget.rs`
  stands at the foot of both).
  However large the map grows, a body reads what is near it. `tests/atlas.rs` checks
  that a query never misses a box (against walking every box, 2,000 random
  queries over a thousand scattered boxes), and that a map a hundred times
  bigger costs a body-sized query no more.
- **Order is kept**, because the collision resolve pushes a body out of one
  box at a time and the order is part of the answer. Map order is the same on
  every machine and does not depend on where a question is asked from.
- **Built once, never in a frame.** The map is composed the first time it is
  asked for, which is when a valley world is built, and never changes after.
  It is not in the snapshot: both peers build the same map from the same
  tables, the same way they read the same arena tables. A frame that reads it
  allocates nothing (`tests/budget.rs` has two valley scenarios).
- **The 64 cap now means something narrower.** `arena::MAX_SOLIDS` holds for
  an arena that is fought on *alone* (a creature's own arena, a course),
  because alone it is still one table walked end to end. A place that only
  ever lives on a map — the town and the reaches — is not held to it.

## Round and turned solids (2026-10-15)

Every solid was an upright box until the Great Wood and the Needle
([exploration/0019](exploration/0019_spire_wood_and_the_deep.md) VALE-7:
"I'd prefer we have more shapes to work with unless that's going to cause
performance hits"). `arena::Shape` is what a solid is inside its box:

- **`Box`** -- the whole box, and still almost every solid. Every question
  answers for it exactly as it always did, bit for bit: every pinned fight
  hashes as before.
- **`Round { bottom, top, hollow }`** -- upright and round in plan, `bottom`
  across at its foot and `top` at its top (a cylinder, a tapering trunk, a
  dome's slab widening), with a hole `hollow` across down its middle when
  that is above nothing: a ring, a tube, a chimney, a cistern.
- **`Turned { half, half_wide, cos, sin }`** -- a box turned about the upright
  to any bearing: a branch.

A solid's `min` and `max` stay the box that holds all of it, so the tiles, a
query's broad phase and whether it hangs read every shape alike; only the
narrow questions ask the shape -- is a body in it and which way out
(`Solid::side_push`), does its top or underside cover a point (`over`,
`under`), how far a point is outside it (`outside_at`), and where a ray meets
it (`math::ray_hits_solid`, the one place, by the one-aim rule). The round
rays work in 128-bit integers: a dome ninety metres across seen from two
hundred metres away squares numbers 16.16 cannot hold. A body pushed out of a
round or turned side keeps the part of its velocity along the face, so it
slides round a trunk; a box still takes the whole axis off, as it did.

Nothing angled up or down: a slope is still the land's, and a staircase of
boxes. `tests/shapes.rs` holds the shapes; `game::forms::round` and
`forms::turn` draw them as exactly what the simulation collides against.

## The land (`sim::valley::land`) — since the second pass, 2026-10-09

The first pass laid the old rooms end to end: a valley of vertical walls and
right angles, every reach a corridor of boxes, every room behind a notch.
It worked and it read as rooms. **The second pass replaced the reaches with
land**: the ground between places is a height function, and the valley is
shaped by it rather than walled by boxes. The aim was the field of a Guild
Wars or Final Fantasy map — a road winding along a valley floor, foothills
you can wander up, mountains as the edge of the world, a river, a tarn,
woods, rocks, and the fights in clearings off the road.

![The Pinewood](gallery/valley-pinewood.png)

- **A way** is a line of points, each with a floor height and a half-width:
  the floor is level across its width and eases from point to point. The
  road is each reach's `WAY` in turn, wide in the meadows (fifty metres) and
  narrow at the passes; a room off the town has a road to it. Off a floor's edge
  the land rises: **foothills** first, a third as steep as they are long for
  sixteen metres, and then the **mountainside**, turning to a slope of 1.4.
- **A pad** is a place that keeps its own floor: the town, the Ring, every
  room. Inside it the floor is the place's own relief, exactly as tuned;
  outside, the land rises off its edge the way it does off a way -- or, for
  a room with a **rim** ([arenas.md](arenas.md) §1a, since the third pass),
  as its rim's bank, straight off its walls: held up over the valley round
  it for the bank and four metres past its crest, then falling away three in
  one to whatever is round it; cut only by a trodden way within twenty
  metres of the room's own door (`land::Pad::door`), so a clearing has an
  edge and one way in (`tests/rim.rs`).
- **The ground is the lowest any way or pad would make it, and the highest any
  trodden way or pad holds it up to.** The first carves valleys: two meet as
  a saddle, a side path is a notch in a hillside. The second is an
  embankment: a path that climbs above the valley it leaves (to the
  Highlands, to the Shrine) holds the ground up under it, falling away off
  its edge.
- **Water** is a way with a surface over its floor: the Mouth's river, the
  Shelves' tarn.
- **Noise** over all of it: a hand's breadth on a floor, metres up a
  mountainside, and ridged crests on the high faces. Fixed point and hashed
  integers, so both machines raise the same mountains.

**Steep ground is a wall.** Ground steeper than `terrain_steepest` (the Oven,
1.05 since 2026-10-13, measured across a metre: `Terrain::downhill`) is no
footing: a body standing on it slides down (`terrain_slide`) and cannot jump
off it, and a step on to it may cross it or come down it but never go up it --
the part of the step up the slope is taken off and the rest kept, so a body
walked at a mountainside slants along it rather than stopping. That is what
makes a mountainside the edge of the world without a box in sight
(`tests/valley.rs`, `a_mountainside_is_a_wall`). Only on land: a place's own
floor answers as it always did.

**One rule for walking and for standing** (2026-10-13, from play: "any kind
of slope or tiny step has crazy and frustrating effects on movement"). The
wall used to be the height one frame's step gained, against the steepest
slope plus two centimetres of slack. The slack let a walk up ground too steep
to stand on -- so a bank was a stutter of steps up and slides down -- and in
practice made the walkable limit about 1.02 at a walk, which the roads were
then laid against: an embankment is a slope of exactly one. So the limit is
1.05 now, stated rather than leaked, and the footing is the one test for both.

**A seam is a step.** Where one shape of ground meets another the land can
rise a hand or more in a centimetre: the noise switching off at a rim, a room's
own floor meeting the land at its edge. Up to `step_over` (0.45 m) over what
the steepest slope would rise in the same step is walked up, as a box that
low is (`arena::resolve_among`); higher is a ledge, slid along. A scan of the
map on 2026-10-13 found about 2,400 seams, 1,900 of them at a room's edge
(mostly its rim, meant as a wall) and 500 in the land; the land itself is not
yet smoothed of them.

**Feet follow the ground down** by `step_down` plus the steepest slope over
the ground the frame covered, so a run, a dodge or a Rush down any walkable
slope stays on it; and **a body the floor lifts while it is rising has not
landed**, as with a box's top (`tests/corner.rs`), so a jump up a slope takes
off once. `tests/slopes.rs` holds all of it, at places on the map -- two of
them off the replay the report came with.

**What hangs** is relative to the land now: a box hangs (is a ceiling) if its
bottom is above the floor under it, not above zero. A tree or a crag stands
on ground metres up and is not a ceiling for being there.

### A second land over the first (`atlas::Upper`)

A map may carry a second land over the same x and z (`Plan::upper`; no map
has one yet): its own `Land`, a dividing height `above`, and rectangles where
it is absent. Every question about the ground is asked from a point, height
and all: from `above` or higher, outside a hole, the upper land answers, and
otherwise the lower, as before. A hole's rim is boxes standing inside it with
their tops level with the land; they reach down to `above`, which lies in
solid rock between the two. A slope measured across a hole's edge takes the
hole as level with the ground it is measured from, and a ray asks from no
higher than it began, so one from below never meets the upper land. A caller
with no height of its own (planning, tests, map tools) asks from
`atlas::lower_land`. The renderer draws only the lower land, and the bred
creatures' homes are on it. Held by `tests/two_lands.rs`. The upper land
is written near zero and put up by `Upper::at`.

## Where things go (`sim::valley::layout`)

- **The town and the reaches share the map's coordinates**: a reach's origin
  is the map's, so its road, seams and crags are written where they are, and
  walking from one reach to the next moves nothing.
- **A room** -- the Ring, the Long Valley -- sits in a clearing off the
  town, at the end of a road from it to the middle of its near side. Its
  rim's bank rises straight off its walls (a room without one has six metres
  of level ground round it) and its doorway is cut through its wall where
  the road arrives (`Plan::carves`).
- **A station** (since 2026-10-22, [valley.md](valley.md) §1f) is a
  creature's room raised over the land beside the road, reached by a route
  of stones, not a side path: its pad has **a ledge** (`land::Pad::ledge`)
  -- no embankment off it, so its rim's cliff falls to the land all round,
  and its rim cut away at its floor's height round its door, out past the
  crest's fall (`land::ledge_reach`), so the ledge's edge is a drop. Where
  the land round one would be higher than its ledge, a pocket of meadow is
  cut round it (`stations::MEADOWS`). The Cliffs sit sunk as they were,
  their plateau at the road's height, reached across the ravine by stones
  where the bridge was.
- **A waystone's door** is a box across a pass, shut while the stone is dark.
- **Crags, cairns, trees and boulders** are made by the layout, standing on
  the land wherever it is under them: a crag is a pillar of rock with ledges
  up one face a catch apart and a cairn on top; a tree's
  trunk is a box you cannot walk through, which the renderer draws as a tree.

Three things changed in the places themselves on the first pass and stay:
the Bank's den is off the north of the road (it was a cave in a bank face);
the Shrine is not on a spire; the Long Valley is reached from Hearth's west
gate only.

## Playing it as one piece (`sim::valley::open`)

- **The world runs in the coordinates of the place it is in** (`World::arena`).
  Every position in the snapshot is in that place's coordinates, so a
  creature's fight is exactly the fight it was tuned in, floor at zero and
  all. The rest of the map is around it, solid, through `Terrain`: a query
  moves its box onto the map, reads the tiles, and moves each box it finds
  back into the place's coordinates.
- **The frame follows the fighters.** When the first fighter on their feet
  walks into another place, the world moves into that place's coordinates:
  every position it keeps shifts by the difference between the two places'
  origins, a whole number of fixed-point units, on the same frame on both
  machines. `tests/valley.rs` (`a_change_of_frame_changes_nothing`) moves a
  world of every class, with every mechanic out, into another place's
  coordinates and checks it plays on and comes back identical; a field the
  shift forgot would show up there.
- **Walking into a room starts its hunt.** The creature is put on its marks,
  noticing you as it always has. A hunt holds the world in its room while
  anybody on their feet is in it **or within `Hunt, held this far outside its
  room` (15 m) of its edge**; when nobody is, the hunt is over, unwon, and the
  creature is gone. The margin is since 2026-10-12, from play: stepping back
  out of the door mid-fight ended the hunt, and stepping in again met a fresh
  creature at full health while the fighters kept their wounds. Since 2026-10-19 a
  creature after somebody follows them out (exploration 0023), and the world
  moves with the hunt in it -- into the nearest place with an origin of its
  own, so the hunt's points stay small. The margin is less
  than any room's distance to its road junction (`tests/valley.rs`), so back
  on the road is out of the hunt. Won, the room goes quiet; lost, you wake outside
  its door, as before.
- **A dark waystone's door is a wall**: a box the shape of the doorway, raised
  on the ground the way a slag mound is, unless somebody already stands on
  its far side (so starting further up with `--arena` never strands you).
- **Cairns** are counted by their index on the map, so a checkpoint is one
  box of the map wherever the world's frame is.

## Two players

Both peers simulate the whole snapshot, and the snapshot holds only what is
near the party: the two fighters, what they have thrown, and the one live
hunt. The map itself is static data both peers already have, so nothing about
it goes on the wire. `net/tests/ggrs_synctest.rs` walks two fighters out of
Hearth's gate and into the Highlands under SyncTest's forced rollbacks with
random buttons pressed, which re-simulates the frame the world changes place
over and over; neither desyncs.

**What this does not do yet** is let the two players be far apart *and* both
be in fights: there is one live hunt at a time, in the room the world is in.
That, and more than two players, is the overlapping-region design on the
unmerged branch `claude/brave-cray-d08zzb` (`regions.md` there,
[exploration/0005](exploration/0005_open_world_netcode.md) when it lands):
hexagonal regions with their own checksums, so peers only exchange inputs
with peers near them. The map's tiles are not those regions and do not need
to be — tiles are how a query finds boxes; regions are who must agree about
a frame — but a region layer would sit on top of this map unchanged.

## Distance loading (`game::stream`, `game::land`)

**The land is drawn a tile at a time**: each 16 m tile of the map is a mesh at
the simulation's own heights, a metre a vertex near the camera and coarser
further off (two, four and eight metres), with a skirt hanging from its edges
so two tiles drawn at different fineness never show a crack. Its colour is
`look::Palette::land` for what the ground is there — rock as it steepens,
snow high up a mountain — with the road worn in (`Palette::trodden`), and
patches across a meadow. Water is a surface over the tiles under it. A tile
is built, rebuilt finer or coarser, or dropped as the camera moves, nearest
first, up to 24 a frame and no more than 3 ms of it; the land is drawn out to 300–700 m (the sky's reach, a
fifth more). **Past 200 m the land is drawn a block at a time** (`BLOCK`,
4×4 tiles): one mesh at the fineness its nearest point asks, built in place
of its tiles -- or back into its tiles, all sixteen in one frame -- so the
far land is a few hundred pieces rather than four thousand. Each tile of a
block keeps its water and, where the brush is laid as splats, its strokes.
Trees are three shared meshes — a trunk, a pine's cone, a
broadleaf's crown — and a few materials, so a wood of a thousand trees costs
little.

**The grown giants are drawn at four levels** (`grove::LEVELS`, 100, 250 and
450 m to the nearest of the tree's box): past each, nothing finer than
`grove::detail_at` that distance shows is drawn -- a pixel at 1080 lines in
the plain look, the paint's brush in a painted one. A branch thinner is left
to its parent, which the pipe model makes as thick as all it bears; a run of
a limb bent less than that is one tube; rounds and rings get fewer faces;
leaf clumps closer than four times it are one clump of the same area. The
switch is hard, a little further out going coarser than coming finer. The
far levels are kept while the tree is in reach; the full one only while it
is drawn. The fourteen giants are about 916,000 triangles up close and
300,000 past 450 m in the plain look, 65,000--180,000 in the painted ones
(`grove::tests::every_level_is_a_saving`).


In the valley, the renderer draws two kinds of piece, each loaded when the
camera comes within reach and dropped when it goes further than that by
another 60 m (so the edge never flickers):

- **A place**: its floor, the patches on it, its props, what is scattered on
  its floor, its seams, under one entity.
- **A box**: each box of the map on its own, found through the tiles round
  the camera, so loading reads the tiles near the camera and not the map --
  **until its block is 160 m off** (`MERGED_FROM`): then every box of the
  block is drawn as one of a few meshes, one for each paint, shadow and
  vertex layout, built in place of the boxes and split back into them in one
  frame. A box wider than a block, a tree's trunk and a giant's box are never
  merged.

Building is spread over frames: the nearest place and the 48 nearest boxes
still wanted, each frame, until everything in reach is drawn -- and boxes and
tiles stop for the frame once 3 ms has gone on building (`BUILD_BUDGET_MS`),
at least one of each, because a tile in full detail is half a millisecond and
twenty-four of them was a dropped frame every few steps.

**A wall of dressed stone is drawn in two fineness** (`forms::build`'s
`near`): in full relief, every block standing proud of the core, when the
nearest edge of its box is within 60 m of the camera; past that (and 12 m
more before a near wall goes back), the same courses in the same colours with
each block only its face -- two triangles a block instead of ten, and a
relief of five centimetres that is under a pixel there anyway. Either way
**the blocks cast no shadow**; the core does, which is the same shadow
(`forms::build_parts`). See `architecture.md` §"The valley's frame" for what
it cost before.

The reach is the current sky's own (`look::Sky::reach`, clamped to 160–600 m):
past it the fog is the horizon's colour, so a piece loading there cannot be
seen arriving. Everything hangs off one root at the map's origin as seen from
the current place, so when the world moves into another place's coordinates
only the root moves; the interpolator's previous frame and the camera's
smoothed focus are moved with it (`same_frame`, `CameraRig::shift`). `--dev`
shows how much is loaded under the place's name.

## Toward millions of boxes

What is built scales; what will need doing when the content arrives:

- **Fixed-point range.** Positions are 16.16, so about ±32 km from the place
  the world is in, and the map is refused past 16 km each way
  (`atlas::MAX_SPAN_M`) so every place can still see every other. The valley
  is 1.4 km. A bigger world needs map coordinates in 64 bits, with only the
  tiles near the current place converted into its 16.16 frame.
- **Where the boxes come from.** The valley's map is composed from Rust
  tables at start-up. A million boxes wants a baked file loaded once (the
  simulation does no I/O, so the game hands it over), with the same tiles;
  nothing in a query would change.
- **Streaming the map's data**, not just its meshes, is only needed if the
  map stops fitting in memory, which at 28 bytes a box is far past a million.
- **Mesh building on the main thread.** Loading is spread over frames,
  nearest first; with very dense content a task pool would take it off the
  main thread altogether.

## Open

1. **Nobody has walked it.** Every doorway is walked by a test; nobody has
   looked at how the joins read, in particular the rooms' aprons and cliffs.
2. **The Long Valley's loop** (above): whether a return trail from the Saddle
   to Hearth's west is worth building.
3. **One live hunt at a time**, and two players: both are the region layer's
   (above, §Two players), not this map's.

## Fixed, 2026-10-09 (the same day)

- **The sky changed in one jump at a doorway.** Each place still has its own
  sky, but the air now blends between the two over 24 m either side of the
  nearest doorway, half-way at the doorway itself, so nothing jumps as the
  camera crosses and nothing jumps when the world moves into the next
  place's coordinates: dome, fog, clear colour, the sky's light and the
  sun's bearing (`look::Sky::toward`, `game::sky::weather`).
- **A fall into a place lower than the world's was free.** The fall rule
  measured a drop down to zero, the floor of every arena alone; on the map a
  place below the current one has floors under zero. It now measures down to
  the map's void (`Terrain::lowest`), and an arena alone still uses zero, so
  every pinned fight is unchanged (`tests/valley.rs`,
  `a_fall_into_a_lower_place_costs_the_same`).
- **`seam_hold`** left the Oven: nothing has read it since seams stopped
  being teleports. Pinned fights hash without the tuning, so none moved.
- **A map too wide for 16.16 is refused as it is built** (`MAX_SPAN_M`,
  16 km), instead of a sum saturating mid-frame and a wall turning up
  somewhere else.
- **Loading built everything in reach on one frame.** It builds nearest
  first, one place and 48 boxes a frame, and comes back next frame for the
  rest.
