# The place above the pit: the plan (2026-12-26)

Built once, for the attack in the intro and for where the player climbs out. **The numbers are now `crates/sim/src/underfall/bowl.rs`** (the land as data, `tests/bowl.rs`); `plan.py` draws that table over `land.png` (`examples/bowl_map.rs`), and `eye.py` the views from a standing eye. Where the text below and the table differ (the tail comes up at (-111, 297), crests 60 to 180 m, a bowl with skirts and not a flat floor), the table is what was asked for since.

![From above, and cut through](plan.png)

**In one line.** The trail of torn ground, the tail, the cart's run, the hole the cart falls down and the body beyond it are **one line**, because they are one animal: it came in from the east, and the tail is its last part. The cart is pulled along the way the body went. So the script's "that is its small end" is true on the map.

| What | Size and place (map metres, the pit's own x and z) |
| --- | --- |
| The pit below | 1,100 m long, 280 m wide at the start, 1,480 at the back; 0.87 km2 |
| **The bowl** | 1,245 by 1,035 m crest to crest, 1.05 km2; its floor 0.70 km2, 190 m over the lake at the holes and rising to about 200 at the ridges' feet |
| Its floor's thickness | 55 m of rock over the pit (y 135 to 190), as today |
| **The fall's hole** | there now, (0, 540), 68 by 86 m. The river goes over its north lip at (0, 584), where the great fall starts today. The climb comes out at its west rim, (-24, 574) |
| **The new hole** | there now in the pit's roof, (-34, 30), 100 by 108 m, right over the wreck you wake beside. Whole ground until the attack opens it |
| **The river** | 549 m, in over a notch in the north-west ridge, all of it down the hole: the bowl has no other way out for water, so its middle is its lowest place |
| **The trail** | 483 m, in over the east saddle, down to where the tail comes up at (90, 385). The same saddle is where the road leaves at the end: the towers are seen through it |
| **The cart's run** | 549 m to the new hole, no turn tighter than 135 m. **The first 300 m clear, 40 m wide** (Systems asked for 250 to 300); after that, trees near enough to be thrown down |
| **The body** | rises from the hole on, 970 m round the south and west, 155 m or more outside the cart's line, so it closes a ring round them. Its head end is still under the two-horned mountain when it stops |
| **Ridges** | 44 to 80 m over the floor, no two alike, too steep to climb: they are the edge (L4). Two breaks: the notch, a gorge with the river in it, and the saddle |

**What the player sees at the end.** Out of the hole, the river at their right hand, the camp thirty metres on, the mountain straight ahead, and the scar of the body leading to its foot. Then the trail through the saddle, and the towers.

**Not an empty plain (start dense).** Something to walk to every 40 to 60 m: 15 groves, 7 knolls, outcrops, the river's banks, the Shelf's things where they stand. The open lanes are the ones the fight needs, and the fight fills them with broken ground.

**On the map.** I want it to be **the same map as the pit**: a second land that is used by whoever asks from above y 160, in the middle of the rock. Then the river, the cart and the climber really go through the hole. That is Engine's to say; asked today. Failing that, a map of its own in the same x and z, changed over at the holes. The table is the same either way.

**What it gives the others.**
- **Engine, breaking ground:** it breaks along named lines only (trail, run, body) and in the new hole; 25 m either side, floor under 5 degrees there, 55 m of rock under it, so up to 10 m deep is safe anywhere and all 55 go at the hole. Trees there are a table, each with a number, so each can fall. **Asked back:** the climber sees the ground as the fight left it, so the broken state must be something the same rule can give again from a table.
- **Creature, the burrower:** the line as points, no turn tighter than 60 m (the body) and 135 (the tail's run). Room for a body to 12 m thick, its back 2 m under the grass when hidden. No solid rock across the line. The head never needs to be seen.
- **Systems:** the run, the place the ground breaks, and flat open ground 60 m across at the tail's root for the five moves.
- **Shelf:** nothing of theirs moves but the bones by the hole at (-112, 80), 6 m off the cart's line, and the carpet at (-192, 246), whose room the line's edge may touch. Their flat ground stays at 190.

**Not sure.** (1) 1 km of ground is ten times what a player crosses at the end; the near third (hole, camp, mountain) is built dense first. (2) The body crosses 45 m from the southern ridge's foot: the ridge may need to stand back. (3) What a second land costs a frame: not known.

**Order.** 1. This page. 2. Block-out: floor, ridges, river, both holes, the lines marked, groves as plain trees; walked by the recruit and every mover from the climb-out to the saddle, the mountain and round the run; pictures from a fighter's camera. 3. Dense and natural, near third first. 4. The attack's version and the climber's version of the same ground, on Engine's rule.

## Block-out 1 (2026-12-26, 02:15Z): walked on its own

`underfall::bowl`, with `BOWL_ALONE` true (committed false: nothing in the game changes). Pictures: `game_sheet.jpg`, the recruit's camera.

- **Walked** by the recruit and all five movers: climb-out to camp 4 s, to the tail's place 42 s, to the new hole 69 s; camp to the mountain 38 s; the
  body's line 127 s; out by the saddle about 115 s; both fords. Nobody got over the crest on foot from 32 directions (class moves not tried).
- **Good:** the skyline, the climb-out's view (tower, broken rock, mountain), the saddle.
- **Wrong, the land's:** the climb-out stands on 200 m of flat green; swells are round bumps of one size; the ring is one wall; the bowl barely falls to the
  middle (median 0.7 m over the floor, 194 asked halfway); ridges to 183 m (asked 135); the saddle has steps near 45 degrees; the river comes down its notch over dry rock.
- **Wrong, the drawing's:** the pit's dark light, crystals in the sky, the pit's trees and grass at the pit's places, the climb's lights, the hunter's voice.
- **Not there yet:** the two holes (the engine's second land cuts them).

## Joined (2026-12-26): one map

The bowl is the Underfall map's upper land (`bowl::put`, called from
`underfall::plan`): 190 m up, answering from 160. `BOWL_ALONE` is gone. The
roof's boxes top out at 180 (`layout::ROOF_TOP`); round the holes the grass is
carried by `bowl::cover`, on the pit's own outline. The new hole is open. The
river's surface is the floor's height from the notch's foot to the lip, so it
goes over at the top of the great fall. `tests/bowl_join.rs`, `bowl_walk.rs`.
