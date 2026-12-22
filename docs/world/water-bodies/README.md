# Water for creatures

What the lake did to a bred body in the water, what was changed, and what is
left to decide. The tests are `crates/sim/tests/water_bodies.rs`.

## What was measured

Each water-going kind of the Underfall (rows 4, 5, 15 and 20, all of both
land and water), woken in the real world for 3600 frames with a fighter on
the shore or wading; and the same bodies, as baked and as water-only copies,
stepped by hand on the real ground, deep water included. No water-only kind
is baked; the Paddler stands for one.

| | before | after |
| --- | --- | --- |
| Depth a creature was told of | 3 m wherever the floor is water | the land's surface over its bed or a stone, as a fighter is told |
| Lake at the homes | 0.72 to 0.85 m | |
| Frames with feet over the surface, homes' shallows | all of them, 1.50 m over the bed | none for the big; a small swarm kind a few as it crosses the edge (15 of 3600) |
| Water-only body at the edge | turned a quarter round on every refused step | cut short or slid, turned at its own rate |
| A stone standing out of the lake | swum through | stops a swimmer if higher than a climb (`water_climb_out`) |
| A swarm's members in the lake | on the bed | at the depth the swarm is at |
| Cost of a step, after (land copy of the same body, then in water) | 0.6 to 0.9 us | 1.0 to 1.3 us |

No snapshot bytes: everything is worked out from where the body is.

## The rules now

- `water::column(ground, x, z)`: surface and the top of what is under it.
- `water::depths(surface, bed, height)`: where a swimmer's feet may be (see
  Diving, below), eased to at `water_buoy` (5 m/s).
- `water::draught(height)`: the water a body needs to swim: its height, up to
  `water_knee`.
- `Place::deep_enough(x, z, height)`: **is a point deep enough for a body of
  this size** (`Actor::height()`): what a home for one should be asked.
- `Place::deep_room(from, dir, reach, need)`: how far along a way the water
  stays that deep, asked every metre or less.
- A body of the water only never goes shallower than its draught. A body of
  both changes gait at the edge (swims from its draught, walks again under
  half of it).

Waking and resting are by distance to the home and to the body. A body deep
in the lake is further down than it was, up to 0.7 of the column: against
reaches of tens of metres, nothing about "near" changes.

## To decide (nothing was decided here)

1. **Under the surface there is no rule.** A blow or a shot goes through the
   surface as air. A fighter cannot attack while swimming, so in deep water a
   creature is only reached from the shore, a stone, or above. Should water
   slow or stop a shot?
2. **What shows above the surface.** `height` is the trunk's, so a long crest
   or neck can stand out of deep water (up to 1.7 m on row 4).

## Left, and whose

- **Where the land's water stops short** over ground still under its surface
  (seen at x 30.7, z 115: 0.87 m deep on one side, dry on the other), a
  swimmer drops the height it was held at, about 0.4 m (more than a climb, it
  sinks: see below). It is the map's water
  that ends there, and a fighter's ends there too.
- Before diving: in deep water, with ambush and scavenging switched off for the measure, rows
  4, 5 and 20 reach a swimmer with their blows. Row 15 did not move or strike
  in 30 seconds; why was not looked into (its brain was left alone).
- A body steering at somebody on land waits at the edge facing them, and
  wobbles by a few degrees there.
- Rocks on dry land are still walked through (row 5, 4% of frames at the
  shore): not water, and as before.
- The pool's snapshot is as it was: nothing added to `Live`.
- Arenas fought on alone hold no depth of water, so no creature swims in one.

## Land bodies wade by their height

A `Medium::Land` body steps only where the water (over a stone's top, where
one is under it) is no deeper than `breed_wade_share` (0.6) of
`Actor::height()`; `Actor::wade_depth()` is the number. A step to somewhere no
deeper than where it stands is always open, so one woken or knocked in walks
about and out. Clingers on a wall or roof are not asked. A body under the
floor, and a curled ball rolling, are held to it too. A stone in the lake it
can climb onto it stands on; one higher stops it.

**What the step does, for the brain:** nothing but refuse. The body keeps its
`Act::Go` and its gait plays; its position slides along whichever of x or z is
open, or does not change; a whole move's travel (a charge's end) is cut short
along its own line, in eighths. Its facing is left alone, and `velocity` is
what it really moved. Turning away, walking the bank or giving up is
`brain.rs`'s: a hunter after a fighter in water too deep for it stands at the
edge facing them (554 of 594 such hunts stood still in the last 10 s of 30;
none reversed more than once).

**Swarms:** the swarm's middle is what wades. Its members are not asked: each
stands on whatever is under it, the bed too, so a land swarm at the edge has
members in water deeper than the middle may go. Only a swimming swarm's
members float.

| | |
| --- | --- |
| Land kinds (both places), walked at the lake 14 ways each | 60, none deeper than its share, none held fast, none reversing |
| Deepest, shortest to tallest | 0.04 m (0.07 m tall) to 2.39 m (3.98 m tall) |
| Kinds that ford a way ten metres in | 25 |
| Of them, strike on the dry from ten metres; also in the water | 12; 11 (row 49 comes to 2.1 m, curls and stands) |
| Dry ground, 64 kinds, 900 frames each, before and after | 62 identical; rows 22 and 24 differ, both having gone into the lake before |
| Cost of a land body's step, before and after | dry 0.8 us, 0.9 us; in the shallows 0.9 us, 1.5 us (a loaded machine) |

The lake round the homes is 0.72 to 0.85 m: kinds under about 1.2 m tall now
stop at its edge.

## Diving

`Actor::depth_wanted` says how deep a swimmer (both, or water only) wants to
be. It is a function of what is already stored (age, health, the move and its
frame, the brain's glances and chase); no bytes were added.

| What it is about | Where its back is |
| --- | --- |
| Resting or roaming | dived: `breed_swim_hold` (0.7) of the real column under the surface, off the bed by `breed_dive_cover` (0.2 m) |
| Chasing | just under: 0.2 m |
| Its quarry within its longest move and two lengths | feet at the quarry's height, no higher than 0.2 m of back out (a quarry above water), no lower than the bed |
| The windup and the blow | held where the move began |
| Hurt (under `breed_dive_hurt`, half its health), or wary of somebody and not chasing | dived; up once in `breed_up_every` (360 frames) for `breed_up_for` (90, at least 39: a reaction, 15, and a slow swing, 24), the rise not counted |
| Water too shallow to cover it (less than its height and 0.2 m) | on the bed: fight it there |

A blow asked for at the wrong depth is not begun; the body goes there first.
The brain has by then taken its rest for the move, so it waits that long
before asking again: **for whoever owns `brain.rs`**, asking
`Actor::depth_wanted` first would save it. Hurts-nobody moves, eruptions and
drops are not asked. `Actor::back_under(place)` and
`world::back_under(record, place)` are the one query, for the picture, the play
tool and tests.

**What a fighter can reach.** A real sword swing lands on a low body level with
the fighter's feet or a hand below, so from a bank or stone at the water's
level a back more than 0.1 m under is out of reach. Measured over the Paddler,
the four kinds and their water-only copies, at 1, 2, 4 and 8 m and a home, 30
seconds each:

| Hunting | Longest out of a sword's reach |
| --- | --- |
| somebody on the bank | 202 frames (3.4 s) |
| a swimmer, or a wader in deeper water | the whole hunt: it strikes at their depth |
| hurt or fleeing | 263 frames (4.4 s) |
| not provoked (row 15 would not stir at a still quarry) | for as long as that lasts |

So from the shore a diver is not always reachable while its prey is in the
water: the one it hunts is. A swimming fighter cannot attack today.

## Legs on a stopped body

A step the place refuses, wholly or in part, carries the walk's phase on by
only the share of it really moved (`Actor::pace_legs`): stopped, the body
stands mid-stride with its legs still, and goes on from that pose. A step
nothing touched is bit for bit as before. The phase drives the pose, and the
pose is what a blow strikes; the brain does not read it.

**Also:** a swimmer that leaves the map's water more than a climb above dry
ground sinks to it at `water_buoy` instead of being there in one frame (seen
at x 112, z 755, 6.5 m). A clinger that comes off a wall into water lets
go where it is, not on the bed.

| | |
| --- | --- |
| Dry ground, 64 kinds, 900 frames each, `state_checksum` | 59 identical; the five that differ are the four that dive and rows 22 and 24, stopped at the water with their legs now still |
| Cost of a step | 0.8 to 2.3 us for the same build from run to run on a loaded machine; before and after are inside that noise |
