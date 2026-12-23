# Shelf round 4: lures for the open ground

## What is possible (found before designing)

**Creatures on the roof, no new World bytes.** The bred pool is the way: four
`Live` records already in the snapshot, homes a table. A home with a height
(190 m) is all it needs, plus a floor for a roof creature that is the roof
(`Terrain` answers the cavern's floor for an (x, z) under the lid). Both are a
few lines in `breed/world.rs`. A kind has one home, so a kind moved up leaves
the cavern. The wake radius is 45 m (Oven), so an animal would pop into view:
roof kinds wake at twice that. The pack slot is the herd's (one pack in the
world) and the second monster slot brings a hunt's health bar and rules:
neither used.

**What shows.** On the roof there is no land, so neither picture draws grass
or a trodden way there by itself.

| wanted | eye (testers) | game |
| --- | --- | --- |
| ferns, bushes, reeds, sedge, deadwood | from `underfall::growth::table()` (bushes to 110 m, reeds 60, the rest 32) | from the same table |
| water | a water-material solid, teal | a water-material box |
| bones, dung, marks, logs | solids in their material's colour | forms chosen by material and shape |

The table has its own tests (alike, in a row, reeds by water), so the roof's
plants are not put in it: `growth::drawn()` is the table and the Shelf's, and
the two drawers read that.

**A window west of x -36: no.** The lid's collision is slices of
`rent::OUTLINE` (`layout::lid`, `roof::infill`) and the game draws the whole
lid as one mesh from that outline: a new hole means changing the Underfall's
outline, its roof and the Look lead's mesh, and a fall through it is 190 m.
The rent itself already is that window: its west side runs x -101..-135 from
z 200 to 500, all west of x -36. A lure can end at its rim.

**The sinkhole** (`play`'s "lid hole") is the hole over the wreck, z -22..89,
x -84..16: some 500 m south of the climb-out. The way there is west of the
rent.

## The lure map

```
   z
 640   [R] ring (-148,632)
 600  [T] thicket (-188,602)     (tower)       [f] flitter (-66,598)
 575  mountain  <---- the worn way ------------------------- EXIT (-24,574)
 556      [B] great bones (-204,556) + guard (-212,540)
 525                            [G] tall grazer (-92,522)   [L] lookout (-44,520)
 508                        [D] drag's end + swarm (-116,508)
 462                        [S] seep (-112,462)
 372                 [g] southern grazer (-172,372)
 335                 snag rocks (-173,335)     spoor runs south from the seep
 246                    skeleton (-164,246)
 168                   snag rocks (-161,168)
 146                     wallow (-142,146)
  80                          [H] bones by the hole + its keeper (-112,80)
        x -200        -150        -100         -50
```

## The lures as built

| id | cue | where | pull | what you do | what pays | next pull | cut by |
| --- | --- | --- | --- | --- | --- | --- | --- |
| G | the tall grazer; the green | (-92,522), (-90,528) | a six-metre neck over the ridge, from the climb-out; bushes under it | walk to it | a great animal walking its ring; it minds you up close | the ribs and swarm beyond | `open/green.rs`, a `HOMES` row |
| f | the flitter | (-66,598) | a small thing moving, toward the tower | follow | it starts off | the ring, the tower | a `HOMES` row |
| D | the drag's end; the feeders | (-42,561) to (-116,508) | a broad furrow from beside the way | follow it | a ribbed carcass with dozens of small things crawling over it | the seep's reeds | `open/drag.rs`, a `HOMES` row |
| L | the lookout on the drop | (-44,520) | a fallen trunk and split rocks, a trodden patch from the way down | walk to the rim | the country under the roof, the water far below | the grazer's side | `open/rim.rs` |
| B | the great bones; the bone guard | (-204,556) | pale ribs against the mountain | walk between them | ribs over head height; a five-metre crawler that comes for you | the mountain, the thicket | `open/bones.rs`, a `HOMES` row |
| T | the thicket; the thing in the reeds | (-188,602) | reeds over head height | push in | something hears you and comes out | the ring | `open/thicket.rs`, a `HOMES` row |
| R | the ring; the nest's swarm | (-148,632) | a rim of heaped rock by the tower | go in by a gap | pale round things on a bed of sticks; a swarm | the tower | `open/nest.rs`, a `HOMES` row |
| S | the seep | (-112,462) | tall reeds and blue water, the only ones | walk in | pools, ragged | the spoor starts here | `open/seep.rs` |
| g | the southern grazer | (-172,372) | a long dark beast on the flat | walk to it | a flocking six-legged grazer | the snag rocks | a `HOMES` row |
| H | the spoor's end; the thing by the hole | (-117,452) to (-112,80) | big three-part prints, droppings; a snag, a skeleton, a wallow about every 70 m | follow south 400 m | a heap of bones at the sinkhole's edge and what lies by them, which charges | the hole itself | `open/spoor.rs`, a `HOMES` row |

Kinds used (rows of `breed::bred::TABLE`): 28, 11, 8, 7, 17, 19, 25, 30.

**The animals** are kinds of the Underfall's bred pool with a second home on
the lid (`open/fauna.rs`). Up there they wake at twice the Oven's distance
(90 m, so they are not seen to appear), walk a ring round their home while no
fighter is within 18 m, and otherwise behave as they do below. Four are awake
at once (the pool's four records).

**Nothing pays in the hand**: `World::loose` is full. What pays is a sight, a
scene or a scare.
