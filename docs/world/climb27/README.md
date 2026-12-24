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

## Later the same day: the turns

Three more walks, lights drawn (`claude/world-rig`, `playtests/2026-12-24_climb3`): **one got to the top by their own
hands** (172 s, 42 jumps, "the best part") and understood the lift and the light that catches. All three took the first
stone. The two that stopped were lost where the way turned: at the second step (80 degrees, rest 0 off to the right) and
on the ledge past the first lift, where B3 was 70 to 90 degrees to the left. One jumped from the top of the lift straight
past rest 1, so each miss sent them back under the lift.

`lands.jpg` is the view from where one lands, facing as one arrives, with a level look.

- **The row.** A1 (0.8, 546.6), 2.9 m across its half; A2 (-2.75, 550.45); rest 0 as it was, its crystal to the side.
  The first lift to (-16.6, 557.0). Rest 1 a 9 m disc at (-18.1, 565.0), and four stones curve round from it to rest 2
  (one more than before). C1 to C3 closer together and C1 lower.
- **Turns**, degrees, at each stand from A1 to rest 4: 24, 23, 2, 53 (lift's top), 56, 55, 55, 1, 6, 55, 49 (lift's
  foot), 44, 43, 45, 30. The most anywhere was 129. Under 50 would need a second new stone or rest 2 moved.
- **A lift ridden to its top lights the rest it goes to** (`catch.rs`); touching it as it passes counts, being drawn
  back past it does not. The last lift goes to no rest.
- **The field's blocks.** Taking the boulders out had let `spray.rs`'s field put square blocks where they stood; it
  keeps off those places again, and has nothing that reads out of the water within 32 m of rest 0.
- **`seam::leaving(k)`** says where one goes on from each rest (point and yaw), for the drawing's lights.
- A scripted body takes 52.8 to 55.9 s to the top, 25 to 26 s of it on the lifts; no way off costs health.

## The first step's welcome

Two walkers came at the first stone along the shore or from the water west of it and could not get on. It stands on the
bed now, a boulder with a low lip on the bank side (1.30 m, 6.4 m across) and four in the water round it and west of the
second step (0.50 m: a swimmer is lifted on). A Novice holding toward it gets on with one jump from ten places along the
shore and six in the water (`underfall_seam::the_first_step_is_met_from_the_shore_and_the_water`). `shore_539.jpg` is from
(-5, 539). A reed by it stands elsewhere.

## The films

Real speed, six pictures a second, a level-fixed look.

| file | what |
| --- | --- |
| `lift.gif` | from rest 0 on to the first lift, up, and the hop to rest 1 |
| `catch_b2.gif` | from rest 1 to B1 and B2, a step off B2, drawn back as light |
| `catch_r6.gif` | a step off rest 6 |

## Still wrong

- **`play`'s `rig_faults::a_bot_in_deep_water_swims_out_first` fails** since the climb's places moved: the walking bot
  stops 29 m short of rest 0 from behind the fall. The lips do not change it.
- `view`'s `ledge` test hung only 27 times before these stones moved (it asks 32): fewer stones to hang from.
- From B1 and B2 the next stone is at the left edge of the picture, from C1 and C2 at the right. At the first lift's top
  rest 1 is in the left third and the giant tree fills the middle.
- Nobody has walked these places yet.
- The Dual mage's window on to the first step is the narrowest.
- From rest 2 to the second lift the way turns 55, and from the lift 49: they cannot move without rest 3.
- On the way back of the light a shoulder goes through rock on some frames (rest 6 the worst; measured before these
  places moved). Not mended.
- `climb25`'s `catch.gif` shows the old way back.
