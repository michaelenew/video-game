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

1. **What water does to a shot** is decided and built:
   [shots-proposal.md](shots-proposal.md). A blow in hand goes through the
   surface as air; a fighter fights while swimming (`fighting-in-water.md`).
2. **What shows above the surface.** `height` is the trunk's, so a long crest
   or neck can stand out of deep water (up to 1.7 m on row 4).

## Left, and whose

- The water that stopped short of its banks is fixed: see "The water's edge".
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

## Looked at

Pictures from the game's renderer (software, `--underfall`, the fighter's own
camera, set up with `SHOT_AT`, `SHOT_PRESS`, `SHOT_FRAME`). The Underfall is
dark there; the zoomed strip is brightened.

- [Row 20 swimming](swimmer-row20.jpg). It sits **in** the water: the hind half
  under the surface and tinted, the front reared out with the head clear, and
  it undulates between frames. It reads as swimming. Faults: the body's
  segments are visibly apart, so it reads as a string of blocks, and a brown
  post stands up out of its middle. No wake or ripple.
- [Row 4, left, with row 20](swimmer-row4.jpg). Row 4 (1.46 m) in 0.72 m of
  water stands on the bed with most of itself out. It is in its swim gait by
  the rule, and looks like a walker standing in a pond.
- [A land kind stopped, row 17](stopped-row17.jpg) (small, middle distance;
  zoomed below at frames 426 and 433). **It runs on the spot**: it has not
  moved since frame 362 and its legs are still cycling. It is also **wholly
  under the drawn water**: it stopped where the simulation's water column
  begins (x 26 to 27, z 111.7), and east of that the floor is 0.8 m down with
  no column, though water is drawn there. The simulation calls it dry ground.
  The same strip is at x -40.5, z 132.
- [A land kind stopped at a true edge, row 30](stopped-row30.jpg) (dark, among
  the reeds, centre). Frame 480. It stands at the waterline; in the simulation
  its gait also plays in place from frame 453 to the end of the run at 900. It
  is very hard to see.

## Is the lake a refuge

`crates/sim/tests/water_refuge.rs` (ignored; prints one line a case). The 29
land kinds of the Underfall, a Novice and a Champion, sixty seconds each, at
the nearest water the kind will not wade (**edge**), with 4 m of that all
round (**4 m**) and with 10 m (**10 m**). Twice: **from home** on the shipped
pursuit, and **from the shore** with leash and stamina lifted, which leaves
only the water. The fighter stands still, or swings at whatever comes near; it
never dodges. "Hurts" is at least once in the minute.

**No, not at the edge or a few metres in.** It is some shelter ten metres out,
where the fighter struck nothing either.

From the shore, share 0.6 unless said (3.0 is "walks in"):

| | edge | 4 m | 10 m |
| --- | --- | --- | --- |
| Kinds that hurt the fighter, 3.0 | 10 | 12 | 9 |
| 0.6 | 15 | 13 | 6 |
| 0.8 | 15 | 12 | 6 |
| 1.0 | 12 | 12 | 7 |
| Kinds the fighter struck, 0.6 | 12 | 7 | 0 |

Kind by kind at 0.6 (edge / 4 m / 10 m; "s" the fighter also struck it):

| Row, height | From the shore | From home |
| --- | --- | --- |
| 19 0.29, 21 0.48, 30 0.86 | hurts / hurts / hurts (s near the edge) | reaches all three |
| 2 0.34, 3 0.44 | hurts / hurts s / hurts (2 struck at the edge too) | gives up before the lake |
| 14 2.31 | hurts s / hurts / hurts | falls behind and rests (the deep water is 300 m from home) |
| 17 0.33 | hurts s / hurts / **no** | reaches all three |
| 22 0.56 (only when struck) | hurts s / hurts s / **no** | reaches edge and 4 m; gives up at 10 m |
| 23 1.00, 31 0.94 (31 only when struck) | hurts s / hurts s / **no** | gives up |
| 24 1.30 | hurts s / hurts / no | gives up or falls behind |
| 27 0.19 | hurts s / hurts / no | gives up |
| 26 0.31 | hurts s / **no** / no | reaches edge and 4 m; gives up at 10 m |
| 29 2.68, 32 3.62 | 29: hurts, no, no. 32: hurts, hurts, no | falls behind and rests (250 to 500 m) |
| 8 1.88, 11 2.90, 13 0.38 | never reached it, at 3.0 either: **not measured** | gives up or falls behind |
| 0, 1, 6, 7, 9, 10, 12, 16, 18, 25, 28 | never struck anybody here, wet or dry | the same |

- **Which can no longer hurt somebody in the water:** none at the edge or 4 m.
  At 10 m, rows 17, 22, 23 and 31 hurt at 3.0 and not at 0.6.
- **Is standing in the shallows the best answer:** no. A creature that fights
  stands at the edge and goes on striking; most reach 4 m. Wading far out
  stops more of them and also ends the fighter's own chance to hit back.
  (Waist water also slows a fighter; a still fighter does not measure that.)
- **Stops, gives up:** from home, the chase ends by its own rules (stamina,
  memory, leash), mostly before the water matters. With those lifted, it stays.
- **Running on the spot** (mended since: "Legs on a stopped
  body", below): with the fighter out of reach, rows 17, 21, 23 and
  27 play their walk without moving for most of the minute (3200 to 3400 of
  3600 frames), rows 22, 24 and 30 for about half.
- **Share to keep: 0.6.** The refuge is set by how far a kind's blows reach,
  and hardly by the share: 0.6, 0.8 and 1.0 give nearly the same table. A
  higher share only walks the middle kinds in deeper, up to their own height
  and so under the surface. What is worth fixing is the two faults under
  "Looked at".

Limits: the fighter is carried to its spot along a straight line; spots for
the tall kinds are in other water than the homes', and past 327 m from home a
creature's glances are clipped (rows 7 and 32); one run a case.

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
water: the one it hunts is, and a swimmer can fight
([fighting-in-water.md](fighting-in-water.md)).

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

## The water's edge

Fixed 2026-12-22. A way's water was given only within its half-width, while
the bank past it starts at the floor and climbs, so ground under the surface
was drawn wet and simulated dry. Now it reaches as far as that way's own
profile is under its surface (`valley/land.rs`, `wet_rise`, with the noise's
depth allowed for), and it is let into a trodden cut that runs down into it
(`flood`: the deep pool's slumped banks, which are lower than the bank they go
through).

A metre apart, ground drawn under water and dry in the simulation (the near
view's drawing rule, reproduced):

| | before | after |
| --- | --- | --- |
| Underfall | 9,357 m2: 6,313 under 1 m, 104 to 2 m, 2,940 deeper (to 18.8 m, the pool's banks) | 0 |
| Valley | 1,549 m2, to 1.55 m | 574 m2, under 0.5 m: the drawing's flat plane a tile |
| Water in the simulation, Underfall / valley | 196,447 / 2,870 m2 | 218,254 / 5,880 m2 |
| Steps in depth over 0.2 m that the ground does not make | 2,258 in the Underfall, to 17.6 m | 0 on both maps |

(The valley's far, coarse view still draws 666 m2 wet and dry: below.)

[Row 17 again, after](stopped-row17-after.jpg) (the same camera; zoomed and
brightened below). The simulation now stops it at x 31.8 in 0.2 m, its wading
depth, where it stood at x 27 in 0.8 m. In the picture it stands at the
water's edge with its legs in the water. It is small and dark there, and the
drawn water still has a hard straight line across it, as before.

**Nothing moved.** The land's height, rise and path on a metre grid over both
maps, every box, tree, plant, stop, crystal, home and the course are the same
before and after. What the map is *laid out* by (the Underfall's growth, the
valley's trees, the drawn cover) asks `Sample::channel`, the water as it was.

**For the Underfall's lead.** Two land animals' homes are under water, as they
always were in the picture: kind 6 (0.41 m tall) at -42,132 in 0.58 m and kind
18 at 12,102 in 0.91 m. They were not moved (`bred_world.rs` names them).

**The other walkers.** A roaming herd's loop now crosses the edge of water in
two places (South Bank near 58,-32, 0.42 m; the Moor near 780,3, 0.10 m):
the herds wade there; `ranges.rs` allows that up to `water_roam_deep`. A body
of water-and-land stepping off a stone at the edge drops to the ground (0.18 m).

**For the rig's lead.** `play/tests/intents.rs`
(`hurt_kicks_out_with_what_it_cost`): with the water up to its banks the
walker comes within 3 m of the Brackenmaw before a blow lands, and a `go` that
has arrived takes no frames, so none ever did. The test now waits by it until
the windup and then goes on; its start is the old one. Of eighteen starts
round it 8 pass, where 2 did without the wait: the others end in `slow`,
`cannot` or `unseen`, which is `go` finding its way to a creature through the
shallows, and is still weak.

**The valley's far view** still draws 666 m2 wet that is dry, to 1.62 m, most
of it near 160,-32 and 96,-32. That is the drawing's (`game/src/land.rs`,
`stream.rs`): far off, a tile's water is one level plane at its highest
surface, and the simulation's water there has no step. Left.

Cost of a land sample, worked out fresh: about 4% more instructions (callgrind,
sampling both maps 2 m apart); timing is within the machine's noise. `Sample`
is one field larger.
