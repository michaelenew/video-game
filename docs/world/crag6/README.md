# The crag as slopes of fallen rock (crag6)

Built in `crates/sim/src/underfall/spray.rs`, held by `crates/sim/tests/fall_way.rs`. Pictures: `--underfall --novice`,
`DEMO=0`, Xvfb + lavapipe, release build, `SHOT_IDLE` with `SHOT_IDLE_EXTRA=200`, the fighter's own camera.

## What was wrong, and the call

crag5 read as stacked boxes. Two causes, both measured:

1. **A heap's block was a pillar from the floor** (its box went down to -10 m), so the Look lead's rubble drawing
   (`game::forms::rubble`, which draws a heap block from its own box's floor to its top) made each a dark column, up to
   90 m tall on the top tier. A `Ledge` is now only a *tread*; a heap's rock is `Heap::boxes`.
2. **The dressing had narrow tall pieces** (outcrops 3 m x 15 m, teeth 3 m x 25 m, standing from the floor).

**Options weighed.** *Land relief* (a height function in `valley::land`/`underfall::layout::land`): not done. The land is
the lowest of what is near it and its ways only cut ground down from the mountainside; the crag stands on the lake's flat
bed under a 135 m lid, so a raised relief would be a new kind of way in `valley/land.rs`, and every dive, pool exit and
no_traps result rests on the box heights today. *Boxes, every one wide and short, stacked as slopes*: done.

**Heaps are ramps of boxes nested one in the next** (`heap`, `HeapSpec`). The lowest box is the longest and stands furthest
out; each above it stands on it (100 cm into it), inside its footprint, a tread further along and a little less far out
(30-70 cm); the far end is flush (a margin of a few tens of centimetres there, beyond the next box, was a ledge a body
could drop onto and not climb from: `no_traps` found it). Every box is a rise (3.0-3.4 m) plus the 1 m it goes into the one
below: **thickest box 4.4 m, none taller than 1.5 x its least side** (`a_heap_is_a_wide_footed_slope`). A tread is the part of a
box's top the next does not cover: 3.3-3.7 m along the face, 5-9 m deep. So each heap is a diagonal line of ledges leading
up and along the face, wide at the foot and narrowing as it rises, and there is nothing under a box that is not rock (no
pocket: `no_traps` 0 cannot-get-back, 0 one-way drops).

**The faces' dressing** (`cladding`, `dress`): spans of 8-12 m, on each a stack of up to three broad blocks (skirt, shelf,
shoulder), each on the one under it and less far out, one skirt in four slumped (low, spilled 4.5-7.5 m out). Each block is
a step (18-30 % of the tier) plus 1 m: none thicker than 1.5 x its breadth (`nothing_of_the_dressing_is_a_column`). The
back has the skirt only.

## The routes (`routes`)

Three, each one heap a tier, bed to top, no block shared:

| route | tier 0 (from the bed) | tier 1 | tier 2 |
| --- | --- | --- | --- |
| the front way | 9 boxes up the front, west from x -52 | 7 up the front, east from x -91 | 7 up the front, west from x -56 |
| the west flank | 9 up the west side, north | 7 up the west side, north | 7 up the west side, north |
| the east flank | 9 up the east side, north | 7 up the east side, north | 7 up the east side, north |

The front way is a **switchback up the face a body at the wake spot sees** (west, east, west). The porch is no longer on
a route: **the den's way** (`den_way`: foot block 3.3 m, spill 6.6, porch 9.9) is a branch off the bed, walked up and back by
every mover (`every_mover_reaches_the_porch_and_gets_back`). Every hop is jumped up and back down by every `MOVERS` class,
every walk across a level walked; rises <= 3.4 m, gaps <= 4.5 m, treads >= 3 x 3 m.

The sides of the middle and top tiers are only 22 m deep, so their heaps are 7 boxes of 3.0 m of tread with no room to spare;
the exit is 3.0-3.3 m under the top.

## Camcheck

`cargo test --release -p sim --test fall_way -- --ignored --nocapture camcheck_stops` prints the stop lists (`landing` and
`mid`); `cargo run --release -p view --example camcheck -- underfall "<line>"`. **Where a stop is on a tread matters, and
this is the plain finding**: the camera's arm is about 4 m and a tread 3.3-3.7 m along, so a body turning round in the
*middle* of a tread has the next riser inside the arm's reach at one end and the drop at the other, and every turn pulls the
camera in and lets it out (about 4 frames a stop). Stops 15 % of the way along each tread from its low end, which is where a
person is who has just jumped up onto it, are clean; the middles fail the 1 % bar on two routes. (With 7 m treads there were
no snap-ins at all, which the 22 m sides cannot hold.)

| route | stops | snapped in | cramped | result |
| --- | --- | --- | --- | --- |
| the front way | landing end of every tread (33 stops) | 0.9 % | 4.5 % | PASS |
| the west flank | landing | 0.8 % | 0.9 % | PASS |
| the east flank | landing | 0.7 % | 0.8 % | PASS |
| the front way | middle of every tread | 1.5 % | 4.0 % | FAIL (snapped) |
| the west flank | middle | 1.8 % | 1.8 % | FAIL (snapped) |
| the east flank | middle | 0.9 % | 1.8 % | PASS |
| standard route (`-21,23.8,100; ...; -8,100,100`) | | 0.5 % | 3.1 % | PASS |

The cramped frames are legs: a straight line between two tread stops runs through the riser between them (frames inside a
solid are skipped, the ones on either side are close to it). The front way's 4.5 % is close to the 5 % line.

## Dive

`a_dive_off_the_upper_tiers_lands_on_rock`: every edge over 44 m (every third metre-cell with a 6 m drop beside it, now
including the heaps' own boxes over 44 m), every mover, 8 directions, jump held, no dodge / dodge at 5 / dodge at 25
frames: **7,905 dives, 0 reach the lake.** What catches them is the heaps, the dressing, the talus behind the crag (extended 9 m east, to
`x` -10, for a leap north-east off the east flank) and **two aprons** (`aprons`, 4 boxes): a low broad shelf of fallen rock
11 m wide, 1.2 m over the water, run out from under each flank's lowest box along the side and back, which replaces the
spurs (the spurs stood where the flank heaps now climb). Fall rules unchanged.

## Boxes and cost

234 before (mass 34, cladding 63, blocks 82, cairns 3, rim 2, stones 15, talus 35), **194 after** (mass 28, cladding 30,
aprons 4, blocks 76, cairns 2, rim 0, stones 15, talus 39); `fall_way -- --ignored --nocapture the_boxes` prints them. Fewer because a heap is 7-9 boxes where it was 8-10 and the spurs are
gone; the dressing is only where no heap is. The middle tier has no cairn (its top is a yard the three ways
cross), and the top's parapet (`rim`) is gone: the front strips left are all the heap's gully.

## Pictures

1. `1_wake_spot_toward_the_fall.png`: from the spawn (`SHOT_YAW=1.49 SHOT_PITCH=0.1`, turned 5 degrees so the crag is
   clear of the fighter's body), 576 m off. The crag is the small stepped mass left of the dark stem, the great fall at its
   left: three tiers with a ramp of brown rubble on each face in a zigzag, which reads as a way up even at this range.
2. `2_from_the_lake_shore.png`: the same spot as `docs/world/roof/light3_crag_merged.png` (`SHOT_AT=-70,470,40 SHOT_YAW=1.57
   SHOT_PITCH=0.3`). The three tiers, the front way's ramp on each face in a zigzag from the lake to the top, the flanks'
   ramps up the sides, the den's mouth and porch lower left. Where light3 had dark columns and chimneys, there are none.
3. `3_a_heap_close_up.png`: the front way's lowest heap from the lake (`SHOT_AT=-72,583,-1 SHOT_YAW=1.2 SHOT_PITCH=0.35`).
4. `4_mid_climb.png`: the fighter on the front way's fourth tread (`SHOT_AT=-62,597,8 SHOT_YAW=3.2 SHOT_PITCH=0.1`),
   the next treads rising ahead, the lake to the right.

## Known faults

- **A heap close up reads as smooth, wide, dark steps, not as rubble** (picture 3). The rubble drawing sizes a box's loose
  stones by its *least* half-side and gives the body 0.9-1.0 of its outline, which suits a 4 m block; on a box 30 m long it
  makes a long smooth layer with a few stones. This is the drawing's (`crates/game/src/forms/rubble.rs`, not touched here):
  it wants stones and lumps placed per 4 m of a long wall, or a box longer than about 8 m drawn as several. Splitting the
  collision into shorter boxes was not done: a box held up by half of the one under it is a pocket under it that a body can
  walk into.
- Seen from the wake spot or the lake, the whole is still a three-tier ziggurat with a staircase on each face; the flat
  blue faces between the ramps (the mass's strips and the dressing) are still flat plates.
- The tier faces beside the ramps are mostly bare: the heaps take most of each face's width, so the dressing is only at the
  corners and the front's ends (the north ends of the flank heaps are flush, a flat face 30 m long).
- The stop positions that pass camcheck are the landing ends of the treads (above); the middles fail on two routes.
- The den's porch is off the three routes (a branch, `den_way`); the old "porch way" is the front way.
- `docs/world/crag5/README.md` still describes the old crag; this replaces it.
