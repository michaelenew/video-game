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
