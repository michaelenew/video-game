# The intro: staging reference

What the cut film (`film1/cut1.mp4`) actually stages, with the numbers, for the
people who will make it real in the simulation. Read out of
`crates/game/src/introfilm.rs`, `introland.rs`, `introcast.rs` and
`introcut.rs` at commit 13303898. Numbers marked "computed" are those files'
formulas run over; nothing is estimated by eye. These are the stand-ins'
numbers, not a design: where the real thing is better, take the real thing and
keep the times and places.

## 1. The ground

**Axes (country metres).** `+x` is the way the cart travels, `+y` is up, `+z`
is the side. The cart sets out from `x = 0` along `z = 0`. In the film the cart
stands still and the country slides under it:

- country x = picture x + `run(t)` (section 5); y and z are the same;
- simulation position = picture position + (130, 0, 0), in the LAB arena.

| Thing | Where |
| --- | --- |
| The bowl | centre (175, 220), half sizes 525 (x) by 550 (z): about 1050 x 1100 m |
| Rim | ground climbs from 0.68 of the way out in three bands: 20% of the height over 0.68-0.86, 42% over 0.86-0.90, 38% over 0.93-0.975. Crest, computed every 5 degrees: 61 to 140 m, median 106. Past 1.03 it falls back to 55% |
| Flat strip | height exactly 0 within 45 m of the line z = 0, x from -80 to 420; full hills only past 130 m from it |
| Hills off the strip | noise: about -5 to +9 m on a 70 m wavelength, plus +-2 m on 27 m; flattened within 12 m of the river, full past 45 m |
| River line (x, z) | (-470,150) (-380,118) (-300,84) (-210,98) (-130,70) (-70,57) (-10,68) (55,57) (120,69) (185,58) (240,66) (282,58) (296,58) (309,58) |
| River | water 7 m half width (+-0.8), bed 2.2 m wider each side, 0.04 to 0.14 m above the ground. It enters through a notch in the rim at x < 0 |
| The standing hole (the Underfall's mouth) | centre (330, 58), radius 22.5 (lip varies 0.9-1.12 of it), throat to y -80, radius 0.8 of the lip at the bottom. The river falls into it |
| The cart's line | z = 0 from x = 0 to x = 323.3, where it stops |
| The ground that goes | patch 64 x 46 m centred (323.3, 0): x 291.3 to 355.3, z -23 to 23. Its +z edge is about 10 m from the standing hole's lip |

## 2. The clock

`t` is action seconds; the simulation runs at 60 Hz. The action lasts 36.2 s.

| t (s) | What happens | Where (country x, z) | How long |
| --- | --- | --- | --- |
| 0 | Column on the march, cart hauled at 6 m/s | x 0 to 13 | to 1.6 |
| 0.5-1.7 | A crack and a mound run in to the burst point | from (102,-19) to (54,-10) | 1.2 s |
| 1.6-2.8 | Cart slows and stops | x 13.2 | 1.2 s |
| 1.8 | The tail bursts out; the hole opens | (54,-10) | hole 0.45 s |
| 1.5-2.8 | Three cracks run from the burst | to (25,11), (26,19.5), (34,24) | 1.3 s |
| 2.3 / 3.2 / 3.9 | Tail burst out / sweep / reared | see section 3 | |
| 2.2-3.4 | Maren casts (the order) | | 1.2 s |
| 3.3-5.4 | Elementalist casts: earth off the ground, ridge, jaws | from (14.9, 7.3) to the plate | 2.1 s |
| 3.68 and 4.19 | Outriggers hit the ground (-z side, then +z) | cart, x 13.2 | 1.3 s fall each |
| 4.0-5.4 | Flukes fold down | cart | 1.4 s |
| 4.25 | Tail slams across the recruit's way | tip (21.2, 12.5) | |
| 4.52-5.4 | Stone jaws rise and close over the tail | at the plate, (34, -3) | |
| 4.75, 5.6, 6.4, 7.2, 8.2, 8.8 | The pinned tail bucks (one jerk each) | | each dies in about 0.5 s |
| 5.0-6.0 | Dace leaps and strikes | plate | 1 s |
| 5.14-7.8 | The two engines rise (one 5.1-6.5, the other 6.5-7.8) | cart, x +4.6 | |
| 5.24-6.17 | The bear over Dace; swing 5.47-5.63 | plate | 0.9 s |
| 5.58 | The plate cracks | plate | |
| 6.05-6.95 | The Reaver leaps on | plate | 0.9 s |
| 6.4-6.55, 6.7-6.84 | Her two blade cuts | plate | |
| 6.58-7.56 | The plate is levered up (+0.3 m, then +0.5 m) | plate | |
| 6.45-8.6 | Blood mage casts | from about (27.3, 4.9) to the plate | 2.15 s |
| 6.6-9.3 | Blood streams to her hand, rushes back (7.56-7.76), thorns (7.72-9.25) | plate | |
| 7.3-8.45 | Maren gathers | | 1.15 s |
| 8.08-8.92 | The lance | Maren to plate | 0.8 s |
| 8.7-9.32 | The plate comes off, soft red under it | plate | 0.6 s |
| 9.0-9.95 | The two irons fire (second 0.25 s after first) | cart to tail | 0.7 s flight |
| 9.0-9.9 | People leave the ground for the deck (per person, section 4) | cart | 0.6 s each |
| 9.2-10.9 | The tail tears free and stretches out ahead | | |
| 10.0-11.8 | The cart is dragged off, 0 to 20.6 m/s | from x 13.2 | 1.8 s |
| 10.1 on | Two furrows cut behind the runners | z = +-5.6, x 13.2 to run(t) - 9 | |
| 10.9-12.4 | Everyone ropes to the mast (per person, section 4) | | 0.8 s each |
| 13.2, 15.9, 18.6, 20.7 | The tail slams the ground on the run | tip (77,0.8) (133,-1.3) (189,0.4) (232,0) | |
| 14.2-15.2 | One outrigger lifts and slams down | cart | |
| 21-27 | The drag slows to 6.2 m/s; tail sinks by 25 | | |
| 22.5-30.0 | The long body comes up out of the ground, root outward | from (303,-1) round the bowl | 7.5 s |
| 29-31.6 | The tail rears to one side and comes down across the way | tip (346, 24) | |
| 29.5-31.5 | Cart comes to rest | x 323.3 | 2 s |
| 30.6-30.9 | The axe cuts the first line | cart, engine at -z | 0.3 s |
| 30.7-34.7 | Two more stone columns rise ahead | (340,5) and (344,-4) | |
| 30.9 | First line parts and whips back; the other bends its engine | cart | 0.5 s |
| 31.6 | The tail's last blow | (346, 24) | |
| 31.8-32.2 | Nine cracks run out from under the cart | from (323,0) | 0.4 s |
| 32.2-33.0 | The patch sags 1.45 m | | 0.8 s |
| 32.1-33.1 | The mast cracks | cart | 1 s |
| 32.55-32.75 | Cart drops 1 m and catches | | 0.2 s |
| 33.0-34.0 | The slabs tip in, middle first | patch | |
| 33.2-34.7 | Cart goes over, nose first | | 1.5 s |
| 33.6 on | The river pours in | far (+z) lip of the pit | |
| 35.7-36.0 | Fade to black, then 2 s of the pit (a still of the Underfall, novice) | | |

## 3. The stand-ins: size and motion

### The tail

- A cubic Bezier from a root to a tip. Curve length, computed: 38 to 47 m;
  28 to 41 m of it above ground.
- Radius `2.6 - 2.0 s^2` at fraction `s`: 2.6 m at the root, 0.6 m at the tip.
  1.3 times that while dragging (10.4 to 25). Fourteen segments; plates reach
  about 0.9 radius from the axis, spines 1.45; a 3 m spike past the tip.
- Buried until 1.2 s. Its root stays at (54,-10) until it tears free (9.4-10.9).
- Highest: the curve reaches y 13 m (burst 2.3 and rear 3.9); tip about 11 m
  at 3.9.
- Tip speed relative to the cart, computed: 1.2-4.8 s mean 35, peak 63 m/s;
  the rear-to-slam (3.9-4.25) mean 31, peak 46; pinned (4.8-9.4) mean 19 with
  a peak of 80 at a jerk; on the run (10.9-21) mean 7, peak 15, on top of the
  cart's 20.6. It is never still.
- On the run it whips side to side: amplitudes 2, 9, 8, 4 m at its four
  control points (root to tip), about 4 s a swing.
- Slams: tip lands at y 0 (table above). The furrow each leaves is 20 m long
  (the first 24 m).
- **The plate** is at fraction 0.6 of the tail, 1.88 m above its axis: country
  (34.1, y 4.5, -2.8) at 4.8 s. It is a slab 3.0 x 0.5 x 3.2 m with a second
  2.3 x 0.25 x 2.5 m on it.
- The last blow (29-31.6) is a second, separate tail 1.15 times as fat: control
  points at rest (picture x + 323, y, z) (353,-3,-30), (350,11,-14),
  (347,2,2), (346,0,24). It sinks away after 33.

### The long body

- One line, length computed 1415 m. Waypoints (x, z), smoothed: (303,-1)
  (311,-35) (261,-83) (185,-75) (133,-7) (165,87) (273,131) (403,169)
  (488,279) (473,429) (333,559) (283,699) (293,849). It goes out to -z, round
  behind the cart, along the far side and over the rim.
- Radius `2.6 + 31 (s/1415)^0.7` at s metres from the root: 3.6 at 10 m, 5.6
  at 50, 7.8 at 110, 11.8 at 250, 17.6 at 500, 23.4 at 800, 33.6 at the end.
  Plates to about 1.25 radius, spines to 1.75. 116 segments.
- The rise is a front that travels out from the root: `s = u^1.7 x 1585`,
  `u = (t - 22.5) / 7.5`. It is 103 m out at 24, 434 at 26, 935 at 28, and past
  the end at 29.5. At the end it is moving 359 m/s, which the real one should
  not copy.
- A segment rises over `25 + 3r` m behind the front, to an axis about 0.3 r
  above ground, heaving +-0.55 r and swaying +-(6 + 0.7 r) m sideways.
- What slides off: a turf sheet thrown to alternate sides at each segment past
  8 m, `(3 + 0.55 r)` x `(0.8 + 0.07 r)` x `(3 + 0.6 r)` m, tipped up 0.45-0.85
  rad. Five big plates of ground ride up on its back at 0.075, 0.12, 0.24, 0.40
  and 0.60 of its length (106, 170, 340, 566, 849 m): 20x14, 27x20, 30x24,
  30x26, 30x26 m, 1.5 to 4.5 m thick, each with 14 trees, rolling off to one
  side by up to 1.12 rad. Two humps of ground run 3 m and 16 m ahead of the
  front.

### The cart, shut

- Frame: x forward, y up, z side; its origin is on the ground under its middle.
- Two skids 14 x 0.36 x 0.5 m at z = +-2, noses turned up to x 8.2.
- Hull 13 x 0.5 x 4.6 m at y 1.05. Deck of 13 planks, 13 x 5 m, top at y 1.5.
  Iron rails at z = +-2.45; a low post-and-rail at the back, top y 2.5.
- Mast: foot (-1.5, 1.5, 0), three pieces of 3.2 m (top about 11 m), 0.6, 0.53,
  0.46 m across; yard on the top piece from z -1.1 to +2.4; two stays to
  (-6,1.5,-2.3) and (6,1.5,2.3).
- Two line drums at (1.6, 2.25, +-1.4), 1 m across, flanges 1.45 m.

### The cart, open

- Outriggers each side: two arms 3.3 m, hinged at (-4 and 3, 1.1, +-2.55),
  carrying a skid beam 10 x 0.4 x 0.7 m that lands at (-0.5, 0.2, +-5.8), its
  nose to x 6.2. Open width about 12.3 m. Slow to start, fast at the end, one
  small bounce; 1.3 s.
- Flukes: a 2 m arm each side from (-2, 1, +-2.6) with a blade 1.9 x 1.8 x 0.5,
  folding from upright to back, down and out. 1.2 s of its own clock (4.0-5.4).
- Engines: bases (4.6, 1.5, +-1.3), pivot rises to y 3.0; stock 3.1 m long;
  bow arms open to +-1.4 m. Muzzles (6.4, 3.25, +-1.3).
- Irons: a 2.2 m shaft with barbs, arcs 2 m high to the tail at fractions 0.72
  and 0.84. Lines: drawn 0.22-0.26 m thick (0.48 on the one that holds, after
  the other parts). The parted one whips back 13 m in 0.35 s, rising 4.2 m.
- Axe: haft 0.75 m, swung 0.62-0.9 of second 30 from (3.6, 3.45, -2.2) to
  (3.6, 2.8, -1.75) on the cart.

### The burst hole, cracks and furrows

- Approach: crack 0.35 to 1.65 m wide, a mound up to 1.9 m high, 3 to 5.5 m
  radius, 12 lengths, side branches every third.
- Burst hole: nine-sided, at (54,-10); radius 6.5 m (3.6 m toward +z) times
  0.6-1.3 a corner; opens in 0.45 s; a dark floor, no real depth.
- Three hinged sheets round it: 9.5x1.5x9, 12x1.3x8, 8x1.2x10.5 m, thrown up to
  60, 49, 43 degrees, resting at 41, 32, 22. Three thrown blocks 5.5x3.5,
  3x4.5, 4x2.6 m (1.1 thick), landing 9.5 to 15 m off, arcs 6-10 m.
- Three cracks: 9 pieces each, 4.05 m wide at the root tapering to 0.25, lips up
  to 1.2 m, slabs 1.5 x 0.35 m tipped 0.4-0.7 rad beside them.
- Slam furrows: dark trench 2.4 m wide; slabs 1.4-2.6 x 0.7 x 3.4-5.4 m each
  side, thrown up to about 0.85-1.25 rad, settling 0.35 rad over 0.55 s.
- Drag furrows: two trenches 2.4 m wide at z = +-5.6, banks 1-1.8 m wide, slabs
  1.5-2.9 x 0.8 x 5-8 m, in 5 m steps.
- Nothing is thrown within 2 m of anyone's running line (`RUN_LINES`, 174
  points).

### The ground going

- 14 x 10 cells of about 4.6 x 4.6 m; 89 cells (computed) inside a ragged
  ellipse fall, in 13 groups by nearest of 13 seed points. Slabs 1.5 to 3 m
  thick, with rock hanging under the broken edges.
- A group starts at `t = 33.0 + 0.85 x (its distance from the middle, 0-1)` plus
  up to 0.15 s. It hinges at the outer edge, tips up to 1.0-1.5 rad, slides up
  to 8 m inward and drops `8 x seconds^2`, at most 78 m. Middle groups start
  dropping 0.1 s after tipping, outer ones 0.65 s after.
- Cracks: nine, from the middle to the patch's edge, up to 1.3 m wide.
- Pit: walls to y -80, widening to 1.42 times the patch at -60; a lake at -74;
  30 glowing crystals (cyan and violet) 1.2-3.4 m.
- Waterfall: from the far lip, about 6.4 m wide, reaching `16 x seconds^2` m
  from t 33.6, at most 74 m; mist at the lip and foot. Nine threads cross the
  grass from the river first (from t 32.6).

### The Elementalist's stone (ridge and columns)

- Planted t 3.4, gone 10.05-10.6. Columns are six-sided, start 0.8 m under
  ground.
- Turf: 24 clods 0.22-1.3 m across ring her at 1.1-2.7 m, 0.35-1.65 m up, and
  drop at 4.75.
- Ridge: 17 steps of 3 columns from her front foot to 3.6 m short of the plate,
  bowed 3.6 m sideways; erupts 3.8 to 4.65 s, each in 0.2 s; heights from 0.5 m
  up to about 3.4 m at the far end (side columns 0.6 of that), 0.4-1.4 m thick.
- Jaws: two rows of 6 main columns at 3.5 m either side of the plate, 1.65 m
  apart along the tail; up from 4.52-4.75 s, 0.24 s each; 8.8 to 12 m tall (the
  two middle ones on her side cut to about 2.5 m), 1.75-2.35 m thick; they lean
  in and meet over 0.4 s (the second and sixth lean most). Between each pair
  one more, 62% as high, 1.6 m thick, and two bits of rubble.

### The thorns (Blood mage)

- 16 streams from a 2.8 m length of the plate's lip to her hand and forearm,
  6.6-7.56, thread thin (under 0.05 m radius), with drips.
- Nine thorns from the plate, each 2.0-3.9 m long, 0.17-0.26 m radius at the
  foot, curling, five barbs each; grow in 0.38 s from 7.72, gone 8.8-9.25. A red
  light, 16 m range.

### The lance (Maren)

- From 2.6 m above her to the plate, reaching in 0.14 s at 8.08; 1.0 m thick,
  sixteen dark streaks 2.9 m long winding round it, a 2.6 m ball where it
  strikes; thins out by 8.92.

### The bear (Dace)

- Pale translucent, about 5 m tall, body 2.5 x 3.1 x 2.2 m, 1.2 m behind him,
  facing the plate; arms raised overhead then swung down and 2.3 m forward.

## 4. The people

Seats in order. The simulation runs them (its own walk, 7 m/s, its own jumps
and moves); the film gives each a goal that changes at set times.

| Seat | Who | Class | Boards at | Roped by | Mast spot (cart x, z) | Moves and jumps (t) |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | the recruit | Champion with the novice's carry | 9.55 | 12.4 | (-2.2, 1.0), looks ahead | jumps 3.95, 9.55 |
| 1 | Elementalist | Elementalist | 9.1 | 12.0 | (-0.6, -0.8) | casts 3.3-5.4 |
| 2 | Dace | Champion | 9.0 | 11.4 | (-1.3, 1.2) | jumps 5.0 (+2.2 m), strikes 5.35 |
| 3 | the Reaver | Shadow Reaver | 9.5 | 12.2 | (-1.4, -1.2), looks back 19-21.5 | jumps 6.05 (+1.9 m), cuts 6.3, 8.0 |
| 4 | Blood mage | Blood mage | 9.9 | 11.9 | (-2.3, -0.9) | jumps 4.25, casts 6.45-8.6 |
| 5 | Maren | Dual mage | 9.65 | 10.9 | (-0.5, 0.7) | casts 2.2-3.4, 7.3-8.45 |
| 6 | axe hand A | Champion | 9.2 | 11.5 | (-0.3, 0.0) | swings 4.8; cuts the line 30.62 |
| 7 | axe hand B | Blood mage | 9.35 | 11.1 | (-2.7, -0.1) | jumps 4.2, swings 6.5 |

Jumps are held 0.06 to 0.3 s. After boarding, the simulation's buttons are
ignored: what people do on deck is posed by the film. Elementalist and Reaver
are the two who go on hauling while the others brace.

In the cut only: Dace and the recruit are placed by hand at cart (-2.6, 1.55)
and (-2.6, 2.75) from 9.75 to 10.65 (the pull aboard), and axe hand A is moved
to cart (3.6, -2.15), unroped, after 30.2 to make the cut.

**Goals on the ground**, `from t: (country x, z)`. A goal is where they head
from then on, not where they are at that instant.

| Who | Goals |
| --- | --- |
| Recruit | 0: (12,8); 2: (11.8,10); 3.1: (21.2,9.5); 4: (23.2,14); 5: (30.2,11); 6.3: (26.2,6.5); 7.2: (16.2,9); 8.4: (6.2,8); 9.3: (10.2,8.2) |
| Elementalist | 0: (14,5); 1.8: (15.8,7.5); 5.4: (27.2,4.5); 6.6: (26.2,4); 8: (14.2,7.8); 9: (13.2,1.6) |
| Dace | 0: (16,5); 1.8: (20.8,8.8); 3.2: (29.2,6.8); 4.7: (28.8,3); 5.1: (34.2,-2.5); 6.2: (29.2,-6); 7.4: (20.2,-7); 8.6: (16.2,-7.8) |
| Reaver | 0: (10,-5); 1.8: (18.8,-8); 3.4: (32.2,-9); 5.2: (36.2,-6); 6.1: (32.2,1); 6.9: (27.2,-7); 8.2: (15.2,-7) |
| Blood mage | 0: (8,5); 1.8: (16.8,12.5); 3.6: (28.2,8); 5.8: (26.2,3.5); 8.6: (19.2,5); 9.3: (11.2,7.8) |
| Maren | 0: (12,-5); 1.8: (20.8,-5); 3.4: (24.2,2); 5.8: (26.2,6); 7.4: (23.2,3); 8.8: (15.2,7.8) |
| Axe A | 0: (4,6); 1.8: (6.8,13); 3.8: (19.2,13); 5.6: (14.2,8.5); 7.2: (22.2,7); 8.6: (19.2,7.6) |
| Axe B | 0: (4,-5); 1.8: (6.8,-12); 3.8: (21.2,-10); 5.8: (15.2,-7); 7.6: (22.2,-6); 8.8: (19.2,-7.6) |

Where the casters actually stand: Elementalist (14.9, 7.3) (the film hard-codes
it); Blood mage about (27.3, 4.9) at 7.2 (from the film's own check run).

## 5. The cart's speed, distance and jolts

| t | Speed (m/s) | Country x |
| --- | --- | --- |
| 0 | 6.0 | 0 |
| 1.6 | 6.0, easing off | 9.6 |
| 2.8 to 10.0 | 0 | 13.2 |
| 11.0 | 12.0 | 17.7 |
| 11.8 | 20.6 | 31.6 |
| 21.0 | 20.6, easing | 221.1 |
| 27.0 | 6.2 | 301.6 |
| 29.5 | 6.2, easing | 317.0 |
| 31.5 on | 0 | 323.3 |

All ramps are smoothstep. Jolts and motion:

- Swing while dragged: the whole cart turns about its own middle up to 0.24 rad
  to either side (with the tail's whip, 11 to 24 s).
- Roll and pitch: a few hundredths of a radian, continuous; small height buzz
  of 0.1 m.
- Knocks (deck jumps 0.16 m, dies in about 0.3 s): 10.2, 11.3, 12.4, 13.6,
  15.2, 16.5, 17.4, 18.9, 20.1, 21.6, 23.3, 25.0, 27.0, 29.4, 30.6. Those at
  10.2 and 15.2 are 2.6 times the others.
- The yank: 1.6 m forward at 9.9-10.15, back by 11.0.
- The lurch: 14.2-15.05 one side up (0.17 rad, 0.5 m), down in 0.17 s.
- The end: drop 1 m at 32.55; over between 33.2 and 34.7: nose down 56 degrees,
  8 degrees of roll, 2.5 m forward, 5 m to +z, then falling `4.2 x seconds^2`.
- Bodies sway as springs (period 1.2 s, lean at most 0.44 rad, each delayed
  0.05 to 0.27 s) and dip at the knees on knocks; the mast leans with them.

## 6. The cameras

`introcut.rs` holds 34 shots in a list, `SHOTS`. Each is: a name, the action
second it starts at (`from`), the rate the action runs (`rate`), seconds on
screen, and a function `eye(look, t, k) -> (eye, look-at point, vertical fov)`,
with `t` the action second and `k` 0 to 1 through the shot. `at(film_second)`
finds the shot and returns `t = from + rate x into`. Shots may step back in
time: the film keeps every simulated frame and draws whichever one is asked for.

A real scene must give it:

- **A clock**: one action time, and the world drawable at any earlier time (a
  kept history of snapshots, or a pure function of the frame).
- **Bones**, per seat, as shown this picture: head, chest, hips (root joint),
  right hand, the root's position, and which way the chest faces (taken level,
  across the two upper arms). The thorns also need `hand.r` and `forearm.r` of
  the Blood mage.
- **Places**: a point on the tail at (t, fraction) and the way it lies there;
  the plate; a point in the cart's frame at t (and the mast foot); the tail tip;
  fixed country points (bowl, root, pit).
- **The recruit's own view** (two shots use it, and one starts from it).
- Visibility of the fighters (one shot hides them all).

Extra film light: two point lights, range 14 m, on any shot whose eye is within
6.5 m of its target (Maren: gold one side, dim violet the other). The eye shakes
at 5.65, 8.75, 15.9 and 32.8.

| # | Shot | Film seconds | Action seconds | Rate |
| --- | --- | --- | --- | --- |
| 1 | bowl | 0.0-3.0 | 0-3.00 | 1 |
| 2 | cast | 3.0-7.0 | 0.2-3.40 | 0.8 |
| 3 | recruit | 7.0-8.0 | 0.9-1.90 | 1 |
| 4 | burst | 8.0-10.4 | 1.5-3.42 | 0.8 |
| 5 | order | 10.4-11.4 | 2.3-3.30 | 1 |
| 6 | cart opens | 11.4-13.0 | 3.0-4.60 | 1 |
| 7 | elementalist | 13.0-14.5 | 3.4-4.45 | 0.7 |
| 8 | the pin | 14.5-16.5 | 3.6-4.80 | 0.6 |
| 9 | it is held | 16.5-17.4 | 4.7-5.60 | 1 |
| 10 | dace runs | 17.4-18.8 | 4.75-5.87 | 0.8 |
| 11 | dace strikes | 18.8-20.6 | 5.2-6.01 | 0.45 |
| 12 | plate cracks | 20.6-21.3 | 5.6-5.95 | 0.5 |
| 13 | reaver | 21.3-22.7 | 5.7-6.68 | 0.7 |
| 14 | reaver levers | 22.7-24.0 | 6.4-7.18 | 0.6 |
| 15 | blood mage | 24.0-25.6 | 6.7-7.82 | 0.7 |
| 16 | thorns | 25.6-27.3 | 7.1-7.95 | 0.5 |
| 17 | maren | 27.3-28.9 | 7.5-8.46 | 0.6 |
| 18 | the lance | 28.9-30.6 | 8.2-9.05 | 0.5 |
| 19 | irons | 30.6-32.0 | 8.9-10.30 | 1 |
| 20 | climb on | 32.0-33.6 | 9.85-10.65 | 0.5 |
| 21 | ropes | 33.6-35.1 | 10.4-11.90 | 1 |
| 22 | under way | 35.1-38.1 | 11.8-14.80 | 1 |
| 23 | dace laughs | 38.1-39.4 | 14.6-15.90 | 1 |
| 24 | slam | 39.4-41.0 | 15.4-16.68 | 0.8 |
| 25 | the ride | 41.0-45.0 | 17.0-21.00 | 1 |
| 26 | clerk | 45.0-46.0 | 21.2-22.20 | 1 |
| 27 | the rest of it | 46.0-52.5 | 22.2-28.70 | 1 |
| 28 | how big | 52.5-55.5 | 27.6-30.00 | 0.8 |
| 29 | maren knows | 55.5-56.8 | 29.8-31.10 | 1 |
| 30 | axes | 56.8-57.8 | 30.45-31.45 | 1 |
| 31 | it comes down | 57.8-59.2 | 30.4-31.24 | 0.6 |
| 32 | the ground goes | 59.2-61.2 | 31.8-33.40 | 0.8 |
| 33 | the fall | 61.2-64.0 | 33.0-35.80 | 1 |
| 34 | the hole | 64.0-65.4 | 34.9-36.02 | 0.8 |

After shot 34, 2 s of the pit still: 67.4 s in all.

## 7. What only the film has

| Faked | How | What the simulation needs |
| --- | --- | --- |
| The country going by | cart still, everything else slid by `run(t)` | a cart that really travels |
| The tail, long body, slabs, pit, water | meshes made as functions of time; nothing collides | real bodies and breaking ground |
| Where people go | goals steering the real controller; steps eased by tapping forward; hitstun from each other cancelled, health refilled | a scripted or AI crew that does not hit itself |
| Height on the two leaps | +2.2 m (Dace) and +1.9 m (Reaver) added to the drawn body | a jump or launch that reaches a plate about 4 m up |
| Running up a stone to the plate | a ramp drawn under Dace in one shot | stone that can be stood on |
| Casting poses | Elementalist and Blood mage bones set with two-bone IK | casts that hold those shapes |
| Maren's order (2.2-3.5, and again on deck 14.5-16.8) and lance gather, Dace pulling the recruit aboard | arms reached to points | the gestures, and a climb-aboard |
| Boarding | position blended from ground to deck over 0.6 s; the recruit lifted 0.9 m | getting onto a moving deck |
| Riding | bodies placed round the mast and swayed by springs; rope drawn | standing on a moving body, and a lashing |
| Dace's and the Reaver's strikes | blade cuts, shadow disc, a hammer head, drawn only for the camera | the moves themselves showing |
| The bear, lance, blood, thorns | film-only meshes | the abilities |
| The axe | a haft and a block, moved on the cart; axe hand moved to the engine after 30.2 | a thing held and swung |
| Costume | recruit, Dace and the axe hands recoloured | their own looks |
| Light | two close-up lights, a lantern in the pit | lighting of the real scene |
| The hole under ground | a painted still of the Underfall | the real pit |
| Sound | none | all of it |

Not there at all: fingers that close, a hand in shot 34, a clerk (the "clerk"
shot shows the Reaver and the Blood mage).

## 8. Shots in cut1 that do not work

Judged from the sheet and a few frames; I have not watched the film in motion.

| # | Shot | Why |
| --- | --- | --- |
| 6 | cart opens | The skid and outriggers are behind the Elementalist's flying turf and ridge from about 12.2 s. The fighters are hidden by code in this shot and I saw no Reaver in the frames I took; if she shows in motion, the hiding is not holding |
| 8 | the pin | The caster is a few pixels; you cannot tell she is doing it |
| 9, 10 | it is held, dace runs | A jaw column fills much of the frame; the tail under it barely reads |
| 11 | dace strikes | Dace is tiny against the bear and columns |
| 12 | plate cracks | Almost all dark stone; no plate, no crack |
| 13, 14 | reaver | She is on or behind a column, not on the beast |
| 16 | thorns | Looks into the dark between the columns; the thorns are a red smear |
| 17 | maren | The gathering lance reads as a ball with two darts |
| 19 | irons | Reads as timber; the iron leaving is hard to see |
| 20 | climb on | Reads as two people running on the deck, not one pulling the other up |
| 21 | ropes | So close that bodies and rope cross each other |
| 30 | axes | The axe and the cut cannot be made out |
| 34 | the hole | Deck, rock and sky; no subject, no hand |

The cause for 9 to 16 is one: the jaws are 9 to 12 m tall, up to 2.35 m thick
and closed over the plate, and the eyes are set a few metres from the plate or
the body, so a column is between. In the real scene either the stone should
grip lower than the camera's line, or those shots need eyes chosen against the
real stone (from the open ends of the jaws, or above).
