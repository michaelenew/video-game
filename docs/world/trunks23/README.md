# The five giant trunks (2026-12-24)

The owner: "a) have a visible mesh that is very [far] from their actual form, so I can walk in and my camera goes crazy, and b) aren't
climbable as I had asked, and c) offer no way to move quickly once scaled, as I had asked."

- **The solid**: five plain tapering cylinders in `underfall/layout.rs`, world y -5 to 135 (the roof's underside). Lake surface is y 0.
- **The drawing**: `stem()` in `crates/game/src/forms.rs`, numbers in `crates/look/src/growth.rs`.

## Part 1. Measured

How: `crates/game/src/trunk_gap.rs` builds the five meshes through the game's own `arenas::solid_mesh` (no window), cuts the triangles at
each height and compares the cut with the solid's radius there. `./scripts/cargo.sh test -p game trunk_gap -- --ignored --nocapture`.
"Out" is drawing outside the solid (you walk into it); "in" is solid outside the drawing (you stop short of bark you can see).

Worst gap all round, metres, **out / in**. Solid radius in brackets.

| up (y) | -250, 640 | -780, 1040 | 690, 1180 | 230, 1300 | -340, 1210 |
| --- | --- | --- | --- | --- | --- |
| 0.5 | 14.9 / 0 (93) | 6.0 / 0 (38) | 14.9 / 0 (81) | 8.8 / 0 (46) | 10.5 / 0 (63) |
| 10 | 10.9 / 0 (89) | 4.5 / 0 (37) | 8.6 / 0 (78) | 5.7 / 0 (45) | 8.0 / 0 (60) |
| 20 | 8.0 / 1.7 (85) | 3.4 / 0 (37) | 7.1 / 0.2 (75) | 4.3 / 0 (44) | 5.8 / 0.3 (58) |
| 30 | 6.8 / 0.7 (81) | 1.8 / 1.2 (37) | 5.1 / 0.1 (73) | 3.5 / 1.2 (43) | 4.2 / 0.7 (56) |
| 40 | 7.6 / 0.7 (77) | 2.5 / 0 (36) | 5.5 / 0 (70) | 3.2 / 1.3 (42) | 3.1 / 1.5 (53) |
| 50 | 5.7 / 2.1 (73) | 2.9 / 0.3 (36) | 4.2 / 2.2 (68) | 3.4 / 0.8 (41) | 3.9 / 1.4 (51) |
| 60 | 5.7 / 2.6 (69) | 2.8 / 0.7 (35) | 5.9 / 0.9 (65) | 4.1 / 0.3 (40) | 4.3 / 0.5 (48) |
| 70 | 9.8 / 0 (65) | 5.4 / 0 (35) | 9.5 / 0 (62) | 6.5 / 0 (39) | 7.2 / 0 (46) |
| 80 | 17.7 / 0 (61) | 8.8 / 0 (34) | 17.6 / 0 (60) | 10.1 / 0 (38) | 11.9 / 0 (43) |
| 90 | 26.1 / 0 (57) | 16.9 / 0 (34) | 27.4 / 0 (57) | 17.5 / 0 (37) | 18.6 / 0 (41) |
| 100 | 40.0 / 0 (53) | 24.2 / 0 (34) | 40.8 / 0 (54) | 26.0 / 0 (36) | 29.4 / 0 (39) |
| 110 | 53.0 / 0 (49) | 36.4 / 0 (33) | 53.9 / 0 (52) | 37.0 / 0 (35) | 40.5 / 0 (36) |
| 120 | 69.1 / 0 (45) | 48.9 / 0 (33) | 71.5 / 0 (49) | 51.0 / 0 (34) | 49.1 / 0 (34) |
| 130 | 84.2 / 0 (41) | 67.1 / 0 (32) | 93.9 / 0 (46) | 67.1 / 0 (33) | 61.6 / 0 (31) |
| 134.5 | 93.8 / 0 (39) | 75.5 / 0 (32) | 106.8 / 0 (45) | 75.8 / 0 (32) | 68.7 / 0 (30) |

Worst vertex of the whole mesh, and how high the gap goes past a limit (1 m steps, 0.5 to 134.5):

| trunk | worst out (y, bearing) | worst in (y, bearing) | out > 0.1 m and > 0.5 m | in > 0.1 m | in > 0.5 m |
| --- | --- | --- | --- | --- | --- |
| -250, 640 | 93.9 m (135, 240) | 2.9 m (57, 315) | every height | y 15 to 68 | y 16 to 68 |
| -780, 1040 | 73.5 m (134, 308) | 1.3 m (32, 52) | every height | y 17 to 62 | y 23 to 61 |
| 690, 1180 | 106.1 m (134, 30) | 2.3 m (57, 22) | every height | y 20 to 66 | y 23 to 65 |
| 230, 1300 | 75.9 m (135, 285) | 1.5 m (41, 180) | every height | y 15 to 64 | y 22 to 63 |
| -340, 1210 | 68.7 m (134, 165) | 1.7 m (39, 338) | every height | y 19 to 66 | y 21 to 64 |

Bearing: 0 is +x, 90 is +z (away from the Lip). The mesh goes on to y 151, inside the lid.

**Two of the five stand in the mountain** (land height 2 m out from the foot, read from the atlas, every 30 degrees). -780, 1040: land is
125 to 190 m on every side, so only its flare under the roof shows. 690, 1180: land 3 to 194 m; open only toward the lake's side.
-250, 640, 230, 1300 and -340, 1210 stand in flat shallows or bank (-3 to 2 m, one side of -250 rising to 68).

### How high a body gets today

Jumps (measured by `sim::fightspace`): full jump Champion 4.0 m, Blood mage 4.0, Elementalist 5.0, Reaver 5.1, Dual mage 6.0. There is
no ledge, root or box to stand on within 12 m of any trunk but -250, 640 (logs and rocks, tops 3 m or less).

Beam search of random inputs (up to 80 steps of 0.4 s) on the Underfall's own world, on the two bare trunks in flat shallows (ground y 2),
counting only feet within 3 m of the trunk's surface. Metres over the ground. A random search finds a floor, not the ceiling: the two
trunks' figures differ by chance as much as by the trunk.

| | feet reached, 230, 1300 / -340, 1210 | stood on something, 230, 1300 / -340, 1210 |
| --- | --- | --- |
| Novice (Champion body, Novice kit; one trunk) | 7 / - | - |
| Champion | 10 / 7 | ground |
| Shadow Reaver | 22 / 16 | 13 / 7 |
| Elementalist (her own stones) | 27 / 14 | 9 / 5 |
| Blood mage | 118 / 131 (airborne) | 5 / 4 |
| Dual mage | 57 / 45 (airborne) | ground |

So no class gets onto the trunk itself: there is nothing on it to stand on. What the Reaver "stood on" is not diagnosed.

**The Blood mage and the Dual mage gain height in open air**, away from any trunk: a wider search (within 25 m) reached 96 to 133 m for the
Dual mage and 81 to 120 m for the Blood mage, airborne, with repeated mid-air boosts. So a trunk's height stops neither of them. Found by
search, not diagnosed and not tried by hand in the game: for the Engine lead.

### How high a shot gets

Worked out, not fired: the longest pointed reach, aimed up at the 85 degree limit, from 1.4 m above the feet. From the ground (y 2):
Elementalist 32 m (about y 35), Champion 25 (28), Blood mage 22 (25), Dual mage 16 (19), Reaver 14 (17). From the top of a jump add the
jump. Nothing reaches the flare (y 75) from the ground.

### The pictures

![From inside, facing the trunk](inside.jpg)

`inside.jpg`, at 230, 1300, the body against the solid, facing it: **the screen is black but for grass blades**. Neither the body nor any
shape is visible. The camera is inside the drawing.

![From inside, facing along the trunk](inside_b.jpg)

`inside_b.jpg`, the same spot, facing along the bark: the body shows, but the lake, mountains and roof are gone behind a flat dark
field (the drawing's inside), and the ground runs under "bark" that is not there to touch.

![The foot of 230, 1300](foot.jpg)
![The foot of -340, 1210](foot_b.jpg)

`foot.jpg`, `foot_b.jpg`, from 75 to 120 m out: a near-black silhouette with no grain, light or scale readable on it; a smooth lumpy
cone that meets a flat floor with no root, mound or litter; the beds read as turned rings; the head runs out of the frame into a lid
that is one flat dark slab. Nothing in either picture says "tree" rather than "chimney".

![The trunk in the mountain](buried.jpg)

`buried.jpg`, toward -780, 1040: the trunk is not there to see; only a dark ragged patch where its flare meets the roof above the
mountain wall.
