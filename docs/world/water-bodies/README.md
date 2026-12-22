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
- `water::held(surface, bed, height)`: a swimmer's feet. `breed_swim_hold`'s
  share of the depth under the surface, reckoned on no more than
  `breed_water_depth` (3 m), at least its own height under, never below the
  bed. It eases there at `water_buoy`.
- `water::draught(height)`: the water a body needs to swim: its height, up to
  `water_knee`.
- `Place::deep_enough(x, z, height)`: **is a point deep enough for a body of
  this size** (`Actor::height()`): what a home for one should be asked.
- `Place::deep_room(from, dir, reach, need)`: how far along a way the water
  stays that deep, asked every metre or less.
- A body of the water only never goes shallower than its draught. A body of
  both changes gait at the edge (swims from its draught, walks again under
  half of it).

Waking and resting are by distance to the home and to the body. A body now
rides up to 1.5 m lower than it did, against reaches of tens of metres:
nothing about "near" changes.

## To decide (nothing was decided here)

1. **Under the surface there is no rule.** A blow or a shot goes through the
   surface as air. A fighter cannot attack while swimming, so in deep water a
   creature is only reached from the shore, a stone, or above. Should water
   slow or stop a shot?
2. **Land creatures walk the bed of deep water.** The wild species stop at
   `water_roam_deep`; bred land kinds do not. Should they?
3. **What shows above the surface.** `height` is the trunk's, so a long crest
   or neck can stand out of deep water (up to 1.7 m on row 4).

## Left, and whose

- **Where the land's water stops short** over ground still under its surface
  (seen at x 30.7, z 115: 0.87 m deep on one side, dry on the other), a
  swimmer drops the height it was held at, about 0.4 m. It is the map's water
  that ends there, and a fighter's ends there too.
- In deep water, with ambush and scavenging switched off for the measure, rows
  4, 5 and 20 reach a swimmer with their blows. Row 15 did not move or strike
  in 30 seconds; why was not looked into (its brain was left alone).
- A body steering at somebody on land waits at the edge facing them, and
  wobbles by a few degrees there.
- Rocks on dry land are still walked through (row 5, 4% of frames at the
  shore): not water, and as before.
- Arenas fought on alone hold no depth of water, so no creature swims in one.
