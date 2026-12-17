# The crag rebuilt as broken rock (crag5)

Built in `crates/sim/src/underfall/spray.rs`, held by `crates/sim/tests/fall_way.rs`
(16 tests, plus `camcheck_stops`, ignored, which prints the stop lists below).
Pictures: `--underfall --novice`, `DEMO=0`, Xvfb + lavapipe, release build, `SHOT_IDLE` with
`SHOT_IDLE_EXTRA=200`, the fighter's own camera, `SHOT_YAW`/`SHOT_PITCH` for the camera
(yaw 0 looks +x, pi/2 looks +z; `SHOT_FACE` turns only the body).

## The rule

Nothing is a flat face or one straight stair any more. All integer, seeded, in cm.

- **Mass** (`mass`): each tier's top is cut into strips round a core: a ring `RING` 6 m deep round the
  front and both sides, strips `STRIP_W` 7-15 m wide, each front set back 0-`RECESS` 3.2 m. The lip is a
  notched line; every strip top is the tier top, so the top is one level to walk (31, 57, 83 m over the floor, unchanged).
- **Dressing** (`cladding`): two rows of blocks in front of the strips on all four sides (front, west,
  east, back): a skirt (`SKIRT_W` 5-9.5 m, out 1-3.5 m, up 18-48 %), with leaning outcrops (3-4.2 m wide,
  out 4.5-8 m, high) and slumps (wide, low, spilled) one in five each; and a middle row (`MIDDLE_*`) with
  teeth (`TOOTH_*`). Their tops are the shelves, none the same depth or width as the next.
- **Heaps** (`heap`, `HeapSpec`, `specs`): the ways up. A slide of rubble in a gully (strips set back
  `GULLY` 2.6-3.2 m, dressing absent) in 2 or 3 treads, each tread a run of 3.2-4.8 m blocks going the
  other way from the one below. Rises 2.4-3.4 m (`RISE_JITTER` 25), last block `LAST_UNDER` ~2 m under the lip.
  Heaps on the lake bed are laid touching (a slot between pillars there strands `no_traps`); on a tier's top they
  stand `TREAD_GAP`/`BLOCK_GAP` apart (<1.4 m).
- **Spurs** (`SPURS`): the lowest tier's back stretch built out 7.5-10 m (west) and 10.5-14 m (east) in pieces,
  a shelf for a body that dives off the tier above.
- Kept: porch (9.9 m over the floor, `PORCH_TOP`), spill (3.3 m under it), den mouth 8 x 7 x 18 m, stones in the
  spray, the three cairns (moved), a parapet rim on the top's lip (now on the strips, `RIM`), the top's view gap.
- **Talus** (`talus`, `TALUS_ROWS`): four rows of slumped blocks behind the crag, `x` -128..-19, from the back's foot (`z` 640)
  to about 690, tops 19, 15, 8 and 4.5 m over the floor (7-8 m apart, not a stair: nobody climbs the back from the lake), blocks
  8-16 m wide each its own depth and a few cm of height, standing on the bank to the pool's floor (`TALUS_FOOT`). 35 boxes.
  The pool's north-west chute (`layout::land`, third slump) now starts on the talus's lowest row instead of at the shelf
  (`a_player_in_the_pool_can_get_out_of_it`).
- Boxes: 234 (was ~90): mass 34, cladding 63, blocks 82, cairns 3, rim 2, stones 15, talus 35. Test cap raised 130 -> 240.
  `footprint()` widened to x -128..5, z 530..700 (heaps stand 8 m out of the lowest tier's sides; the talus reaches z 690).

## The three routes (`routes`)

Each is one heap a tier, lake bed to the top, 26 blocks, 31 hops (jump or walk), no block shared.

1. **Porch way**: bed pad, foot block (0.3 m up), spill slab (3.6), porch (6.9), heap west of the porch up the
   lowest face (7 blocks), walk 24 m west along the lowest top, heap up the middle tier's front (8), walk 10 m,
   heap up the top's front (8), arriving in the view gap.
2. **West flank**: from the bed up the lowest tier's west side (10 blocks, 3 treads), then the middle's west side
   (8), then the top's west side (8), arriving at the top's north-west corner.
3. **East flank**: the same on the east.

Every hop is jumped up and down by every `MOVERS` class (`every_mover_climbs_every_route`, `..._gets_back_down_...`),
every walk across a level is walked, paper limits: rise <= 3.4 m, gap <= 4.5 m, blocks >= 3 x 3 m.

## Camcheck (`view --example camcheck`, camera unchanged)

Stops are the stands' middles (`camcheck_stops`): "all" is every stand, "alt" every other stand and every pad.
Bar: snapped < 1 %, cramped < 5 %, no jumps, none in the land.

| route | stops | frames | snapped in | cramped | result |
| --- | --- | --- | --- | --- | --- |
| porch way | all (32) | 7203 | 0.9 % | 1.6 % | PASS |
| porch way | alt (19) | 4606 | 0.8 % | 2.3 % | PASS |
| west flank | all (32) | 6953 | 0.8 % | 0.6 % | PASS |
| west flank | alt | 4449 | 0.6 % | 1.3 % | PASS |
| east flank | all (32) | 6979 | 0.9 % | 0.7 % | PASS |
| east flank | alt | 4466 | 0.8 % | 1.4 % | PASS |

The standard route (`-21,23.8,100; ... -8,100,100`) is unchanged: 0.5 % snapped, 3.1 % cramped, PASS. All the snap-ins are
the 3 s turns on the spot beside a taller block; the porch way's 0.9 % is close to the line. With the first draft
(every heap touching everywhere) routes failed at 1.3-1.4 %, which is why tier-top heaps keep small gaps.

Stop lists (`all`):

```
ROUTE 0 all (the porch way): -42.0,574.0,-1.0; -41.8,579.8,2.3; -43.4,588.0,5.6; -41.0,595.5,8.9; -50.8,593.8,11.6; -54.8,593.9,14.2; -59.3,593.9,16.7; -58.4,597.6,19.5; -54.3,597.6,22.1; -55.7,601.6,24.9; -59.8,601.3,27.5; -59.8,604.5,30.0; -84.1,603.4,30.0; -84.1,608.3,33.1; -79.7,608.5,36.0; -74.2,608.6,39.0; -75.6,613.4,42.0; -80.8,613.3,44.9; -85.1,613.3,47.9; -84.2,618.9,50.9; -79.3,619.0,53.6; -79.3,622.5,56.0; -68.2,620.1,56.0; -68.2,625.3,58.9; -64.6,624.9,61.7; -61.0,625.1,65.0; -56.8,625.0,67.9; -58.0,629.4,70.6; -62.1,629.6,73.9; -67.0,629.5,76.5; -71.7,629.7,79.7; -71.7,632.5,82.0
ROUTE 1 all (the west flank): -122.2,604.2,-1.0; -117.1,604.2,2.3; -117.2,608.5,5.2; -117.3,612.8,8.1; -117.0,617.0,11.0; -113.1,616.2,13.7; -113.3,611.7,16.5; -113.2,607.5,19.1; -109.0,608.1,22.0; -109.0,612.1,24.9; -109.1,616.1,27.7; -105.7,616.1,30.0; -107.1,625.5,30.0; -102.0,625.5,32.8; -102.1,630.0,36.1; -102.2,634.4,38.8; -102.0,638.0,42.1; -97.3,637.8,45.0; -97.2,633.8,48.2; -97.1,629.3,50.9; -97.1,624.9,54.0; -93.9,624.9,56.0; -94.7,637.2,56.0; -89.7,637.2,59.2; -89.8,633.1,61.9; -89.9,628.3,65.1; -89.8,623.8,67.9; -84.7,624.0,70.8; -84.7,627.6,73.8; -84.7,632.1,76.8; -84.8,635.7,79.8; -81.7,635.7,82.0
ROUTE 2 all (the east flank): -15.0,600.6,-1.0; -19.8,600.6,2.3; -20.1,604.8,5.4; -19.9,609.1,8.0; -19.9,613.3,10.5; -23.9,613.2,13.4; -23.8,609.0,16.4; -23.7,604.4,19.1; -27.8,605.2,22.3; -27.9,609.5,24.7; -27.6,613.5,27.7; -30.6,613.5,30.0; -30.6,635.2,30.0; -35.3,635.2,32.9; -35.2,631.3,35.7; -35.3,626.8,38.8; -35.2,622.9,42.1; -39.3,623.0,45.1; -39.5,627.2,48.1; -39.3,631.9,51.0; -39.5,636.8,54.0; -42.3,636.8,56.0; -41.7,635.3,56.0; -46.6,635.3,58.8; -46.6,630.8,61.8; -46.5,626.7,64.9; -46.6,622.2,67.7; -51.7,623.7,70.7; -51.8,628.3,74.0; -51.5,633.1,76.5; -51.6,637.6,79.7; -54.7,637.6,82.0
```

## Dive and the fall

`a_dive_off_the_upper_tiers_lands_on_rock`: from every third edge cell over 44 m (a fall into the lake from there is
death: `fall_free` 9 m, 25 a metre past, health 1000), every mover, 8 directions, jump held, no dodge / dodge at 5 / dodge
at 25 frames: **7,170 dives (every edge, the back too), 0 reach the lake.** The lowest tier's lip may be over water (31 m, about 550 of 1000).
Measured on the old crag with the same harness (Champion, no height filter): 116 lake landings in ~2,660 dives, from
the middle tier's east edge and the old climb's west ledges, so the old "a 6 m jump cannot clear them" was not true.
Honest limits: a body falling 55 m carries ~20-25 m of run (a leap north off the back, up to 34 m), so a 12 m shelf cannot hold it;
what holds is the heaps, dressing, spurs and, at the back, the talus. **The back's hole is closed** (it was: a leap north off the
last 10 m of the back landed in the lake behind the crag, from 54 or 80 m, and the test left it out): the first draft of the
talus (a stair of 2-3 m steps from the lowest tier's lip down to the bank) made the back a climb for the Novice and failed
`the_novice_can_get_back...`; one with the top row at 23 m gave the Dual mage a landing it could not leave
(`nothing_traps`); tall rows 7-8 m apart with the top at 19 m do neither. Landing on the talus from 80 m is still a fall of
over 49 m in damage terms (fall rules unchanged): it is rock, the same as the spurs.
`no_traps` (`the_novice_can_get_back_to_where_it_came_to`): 0 cannot get back, 0 one-way drops (height reading).

## Pictures

Taken with the game built before the last cairn move (the lowest tier's and the top's cairns moved 2-4 m, off the ways;
none is in a frame).

1. `1_from_the_lake_up_the_crag.png`: on the spill (3.6 m, over the water), looking up at the lowest face. The den's mouth with its
   olive corbels top left, the face above it in slabs, a heap's pillars at right. Dark; the cave light is dim.
2. `2_mid_climb_front_of_the_middle_tier.png`: the fighter on a block of the porch way's middle heap (37 m), looking east along its
   tread: the next block ahead and higher, the face to the right, the fall's water at left.
3. `3_top_gap_toward_the_fall_hole.png`: on the top (80 m), back from the lip, looking south-east and up: the lake far below, the
   fall rising into the lid, the lid's edge and roots. The hole does not read as an opening (unlit, as in crag4). The fighter is
   hidden by the lip but for a hand.
4. `4_from_the_wake_spot_toward_the_fall.png`: from the spawn at 546 m. The fall in the middle, the pale tiered crag to its right
   (west), small but a tiered mass; its heaps do not read at this range.

## Known faults

- **Heap blocks and the back's dressing are pillars from the floor** (-10 m) and `forms` draws a tall rock box as a spire, so a
  heap reads as a cluster of rounded columns, not rubble. `spray::which_heap(&Solid)` is provided (as `debris::heap`) for the Look lead to
  draw them as fallen rock; I did not touch drawing.
- The fall's water is drawn with the glitched triangle strips seen in picture 3 (not from this change).
- Pictures 1 and 3 are murky; 1 and 2 are close (the camera is pulled in by blocks); the subject of 4 is small.
- The talus's blocks are pillars to the pool's floor (`TALUS_FOOT`), and `forms` draws them as spires, like the heaps' (not
  drawn by me, not looked at from the lake: the talus is behind the crag, out of sight from the wake spot).
- Spurs are level slabs (pieces differ in depth and by a few cm in height only).
- A fighter put on the top's lip *in front of* a gully (inside it) has the camera against the strips' face: stand on the top proper.
- Camcheck porch way 0.9 % snapped is inside the bar by little.
