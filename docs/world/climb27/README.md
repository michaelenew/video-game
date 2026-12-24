# The climb's start: one stone ahead, and nothing else to go to (2026-12-24)

Two blind walks of the one-minute climb got nobody up. Both saw the hole and the stones under it, and both ended on the
great boulder behind the first step (map (-0.8, 563.1), 7.4 m, 13 m wide): the highest thing there, 2 m over rest 0, with
nothing going on from it. One climbed to it by the old foot's boulders from the east (0.69, 3.2, 5.9, 7.4 m: a finished
stair to a dead end); the other hopped to it from rest 0. (Their picture drew no lights, a fault of the play tool, so the
walks say nothing about the lights.)

## Pictures

| file | what |
| --- | --- |
| `before_540.jpg` | (3, 540) looking at the fall, before, with the drawing's lights in |
| `arrive_540.jpg` | the same after: the first stone, its light, the next light behind it |
| `in_520.jpg` | from (0, 520) |
| `rest0_round.jpg` | from rest 0, four ways: the slab to the north, nothing else to go to |

The pictures were taken before the sunk west boulder was taken out altogether (it could not be seen).

## What went, and why

All only while `seam::LAID`; with it false the old foot is as it was.

| what (map) | top | why |
| --- | --- | --- |
| boulder (-0.8, 563.1) | 7.4 | the great one both walkers ended on |
| boulder (8.6, 563.7) | 5.9 | the stair under it |
| boulder (18.0, 564.9) | 3.2 | the stair under it |
| boulder (-7.9, 537.2) | 2.45 | as high as the first step, leads nowhere |
| boulder (-8.1, 547.4) | 2.45 | the same. Sunk at first; a hand let go of its edge into the rock, and `water_exits` passes without it |
| ten flat plates of the shore | 0.35 to 0.62 | looked like stepping stones round the first one |
| two trees of the far meadow, near (0, 510) | | on the line of sight from (0, 480); moved aside, not taken |
| the second piece of A2 | 3.95 | 1 m further off the line, 25 degrees from straight ahead |

**Kept:** the low plate at (16.6, 554.4), 0.69 m, below the grass: `water_exits` wades up to it. Four more low plates far
out to the left and one to the right (20 to 38 m, 0.37 to 0.69 m): nothing to go to from any of them.

## Numbers (measured, `crates/sim/tests/underfall_seam.rs`)

- From (3, 540), holding forward and jumping once: a rise of 1.20 m. Of the first 90 frames to jump in, it lands for the
  first 30 (Novice, Champion), 29 (Blood mage), 20 (Reaver), 18 (Elementalist) and **10 (Dual mage)**.
- From (0, 480) to (3, 540), nothing knee high to a jump high within 20 m is within 25 degrees of straight ahead but the
  first step (the climb's own later stones, seen behind it from further back, apart).
- From A1, A2, rest 0 and the first slab nothing a Novice can jump to is anything but the climb; within 40 m of rest 0
  nothing but the climb stands over 1.5 m.
- `every_edge`: 411 rims, 377 caught (it asks over 350).

## Tests changed

- **The owner's grabs.** Three of the seven were made on the boulders that went. They are asked of a round flared stone on
  the lid at (-98, 550), 3.8 m across the top and 4.8 at the foot (theirs: 3.97 and 6.51, 3.79 and 5.02), at the same gap
  off the rim, depth under the top and speed. With the old rule put back (no hanging out from rock under a rim; not
  committed) none of the three holds there.
- `water_bodies`: the boulders were the only tall stones in the lake. Its `tall_stone` takes a root's wall of the giant
  tree as well (Engine's ruling).
- `underfall_course::no_side_of_the_foot_is_a_wall_to_somebody_arriving` asks for the old foot's arms; off while laid,
  like its siblings.
- `underfall_table` re-pinned for the two moved trees (length and solids unchanged).

## Still wrong

- **`play`'s `water_stuck::a_climb_on_a_sunk_stone_swims_off_to_the_steps` fails.** `climb course` asked from the sunk
  stone got out of the water by the old stair; now it stops afloat. The play bot needs to swim for the dry land by the
  first step.
- Nobody has walked the new start, blind or by hand.
- The Dual mage's window on to the first step is a sixth of a second.
- Since the move of the trees, no picture from (0, 480).
- On the way back of the light a shoulder goes through rock on some frames, at rests 0, 4 and 6 (97 frames of the test's
  falls, rest 6 the worst). Not mended.
- `catch.gif` of `climb25` still shows the old way back.
