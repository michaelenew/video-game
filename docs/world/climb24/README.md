# Light catches, stone carries: the proof (2026-12-24)

The plan is `docs/world/climb22/README.md`. This is its first item on today's climb, ugly on purpose. No stone was moved or removed.
**Nothing here goes to the main line without the Engine lead's yes**, and the owner has not yet played it. No screenshot was taken and
nobody has walked it by hand: everything below is from tests and the tool's bot.

## What was built

- **The lit rest**: line stone 23 (stand 55), top 77.55 m. Standing on it lights it for that fighter. A dim crystal post stands on its
  west end. It does not change when lit: that is drawing, and not done.
- **The catch**: a lit fighter in the air over the climb's ground, falling, more than 9 m under their last footing, is drawn back to the
  rest, eased at both ends, through whatever is between: 2 s, or longer where that would pass 25 m/s (past about 33 m). Buttons are not heard, nothing hits them, they push nobody,
  and no fall is counted. Holding crouch lets them fall. A second body on the rest's middle: set down 1.2 m aside. `CATCH_COST` is 0;
  50 hp was tried (the same table, everybody 50 lighter, nobody dies of it: it never takes the last point).
- **The slab**: 3.4 m square, 0.6 thick, at (-38.07, 553.13), 1.2 m or less from the rest and level with it. It rises 36.65 m while
  ridden, waits at the top while ridden, and goes back at twice the speed. It holds still while a body is under it. From the top it is a
  level hop to line stone 41 (114.2 m), so riding it skips stones 24 to 40, the rests at 95 and 110 m among them.
- All of it is in `crates/sim/src/underfall/proof.rs` (constants, listed in `tests/knobs.rs`), with small edits to `drift.rs`, `state.rs`,
  `course.rs` and one line of `crates/game/src/stream.rs` so the slab is drawn where it is.

## On a real body (`crates/sim/tests/underfall_proof.rs`)

The Novice and the five movers, 16 directions, six ways of starting. `Walk` and `Leap` leave the rest with the stick held. `Air(out, up)`
starts in the air `out` cm from the rest's middle and `up` cm over or under it, footing there. "own" came down on something before it had
fallen far enough to be caught. "s" is from leaving the ground to standing on the rest; "fall s" the part before the light takes hold;
"far" the longest draw; "m/s" the peak speed of it. Nobody died, stuck, hit the lake uncaught, was set down off the rest or lost health.

```
body         | from           | caught | own | lake | dead | stuck | astray | hurt | s mean/max | fall s | far m | m/s
Novice       | Walk           |     14 |   2 |    0 |    0 |     0 |      0 |    0 |  2.8 /  3.3 |  0.8 |    18 |  14
Novice       | Leap           |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  3.0 /  3.1 |  1.0 |    13 |  10
Novice       | Air(500, 0)    |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  2.7 /  2.7 |  0.7 |    10 |   8
Novice       | Air(500, 3000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.7 /  2.7 |  0.7 |    21 |  16
Novice       | Air(500, 8000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  9.0 /  9.1 |  6.1 |    49 |  25
Novice       | Air(500, -2500) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.8 /  2.8 |  0.7 |    35 |  25
Champion     | Walk           |     14 |   2 |    0 |    0 |     0 |      0 |    0 |  2.8 /  3.3 |  0.8 |    18 |  14
Champion     | Leap           |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  3.0 /  3.1 |  1.0 |    13 |  10
Champion     | Air(500, 0)    |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  2.7 /  2.7 |  0.7 |    10 |   8
Champion     | Air(500, 3000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.7 /  2.7 |  0.7 |    21 |  16
Champion     | Air(500, 8000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  9.0 /  9.1 |  6.1 |    49 |  25
Champion     | Air(500, -2500) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.8 /  2.8 |  0.7 |    35 |  25
ShadowReaver | Walk           |     14 |   2 |    0 |    0 |     0 |      0 |    0 |  2.8 /  3.3 |  0.8 |    19 |  14
ShadowReaver | Leap           |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  3.0 /  3.2 |  1.0 |    15 |  11
ShadowReaver | Air(500, 0)    |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  2.7 /  2.7 |  0.8 |    10 |   8
ShadowReaver | Air(500, 3000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.7 /  2.7 |  0.8 |    21 |  16
ShadowReaver | Air(500, 8000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  9.4 /  9.4 |  6.5 |    49 |  25
ShadowReaver | Air(500, -2500) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.8 /  2.8 |  0.8 |    35 |  25
Elementalist | Walk           |     14 |   2 |    0 |    0 |     0 |      0 |    0 |  2.8 /  3.5 |  0.8 |    19 |  15
Elementalist | Leap           |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  3.1 /  3.4 |  1.1 |    15 |  11
Elementalist | Air(500, 0)    |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  2.8 /  2.8 |  0.8 |    10 |   8
Elementalist | Air(500, 3000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.8 /  2.8 |  0.8 |    22 |  16
Elementalist | Air(500, 8000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  9.9 /  9.9 |  6.9 |    49 |  25
Elementalist | Air(500, -2500) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.9 /  2.9 |  0.8 |    34 |  25
BloodMage    | Walk           |     14 |   2 |    0 |    0 |     0 |      0 |    0 |  2.8 /  3.3 |  0.8 |    18 |  14
BloodMage    | Leap           |      9 |   7 |    0 |    0 |     0 |      0 |    0 |  3.0 /  3.2 |  1.0 |    13 |  10
BloodMage    | Air(500, 0)    |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  2.7 /  2.7 |  0.7 |    10 |   8
BloodMage    | Air(500, 3000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.7 /  2.7 |  0.7 |    21 |  16
BloodMage    | Air(500, 8000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  9.1 /  9.1 |  6.1 |    49 |  25
BloodMage    | Air(500, -2500) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.8 /  2.8 |  0.7 |    34 |  25
DualMage     | Walk           |     14 |   2 |    0 |    0 |     0 |      0 |    0 |  2.9 /  3.5 |  0.9 |    20 |  15
DualMage     | Leap           |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  3.1 /  3.5 |  1.2 |    16 |  12
DualMage     | Air(500, 0)    |     10 |   6 |    0 |    0 |     0 |      0 |    0 |  2.8 /  2.8 |  0.8 |    10 |   8
DualMage     | Air(500, 3000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.8 /  2.8 |  0.8 |    21 |  16
DualMage     | Air(500, 8000) |     16 |   0 |    0 |    0 |     0 |      0 |    0 | 10.2 / 10.2 |  7.2 |    49 |  25
DualMage     | Air(500, -2500) |     16 |   0 |    0 |    0 |     0 |      0 |    0 |  2.9 /  2.9 |  0.8 |    34 |  25
```

The 9 to 10 s rows start 80 m over the rest beside the wall: the body slides on it for about 6 s, and a wall slide is footing, so the light
waits until it leaves the wall.

**The slab** (every body the same):

| speed | frames | bottom to top | top to bottom, empty | off its footing | gap between feet and top |
| --- | --- | --- | --- | --- | --- |
| 16 m/s (built) | 167 | 2.8 s | 1.4 s | never | 0.0 cm |
| 6 m/s | 397 | 6.6 s | 3.3 s | never | 0.0 cm |

The speed is the cruise; each end takes half a second to come to it or from it. All six bodies get onto the slab from the rest and off the
top onto stone 41. The 6 m/s row was measured before the slab's last move of 70 cm; the movement is the same.

**Also tested**: one rider while a second player comes to the rest (the slab cannot be called; it stays up while ridden); one caught while
another stands on the rest; the slab not coming down on a body held under it; a world cloned in mid-catch and mid-ride giving the same
checksum for 300 frames after another world had run in between; crouch and the unlit falling as they did.

## What it felt like, in numbers

- A walk off the rest: 0.8 s of falling, then 2 s back. About 2.8 s from the edge to standing again, at up to 14 m/s.
- **The time grows with the distance** (`DRAW_SPEED`): 2 s up to about 33 m, then as long as keeps the peak at 25 m/s (3.6 frames a
  metre). 49 m takes 2.9 s. Before this it was always 2 s, and 49 m went at 37 m/s.
- **From the top of the climb** (walking off the last stone, 187 m, rest lit, 16 directions). The rest of the 16 came down on a stone first.

```
body         | caught of 16 | far m | draw s | edge to standing s | peak m/s
Novice       |           10 |   109 |    6.6 |               18.2 |     25.0
Champion     |           10 |   109 |    6.6 |               18.2 |     25.0
ShadowReaver |            9 |   109 |    6.6 |                7.3 |     25.0
Elementalist |            9 |   109 |    6.6 |                7.4 |     25.0
BloodMage    |            9 |   109 |    6.6 |                7.3 |     25.0
DualMage     |            8 |   109 |    6.6 |                7.4 |     25.0
```

  109 m takes 6.6 s. The 18 s maxima are a fall that slid a wall for about 11 s before the light took it. Six and a half seconds of being
  carried may be too long to watch: a higher top speed, or a rest nearer (the plan's other rests), shortens it.
- **The view does not turn**: the look stays the mouse's and the camera travels with the body. So the swing is nought degrees and the
  whole of the travel. Not looked at on a screen; a player drawn as a body flying through stones may read badly until Look has drawn it.
- The lift at 16 m/s is 2.8 s for 37 m, with 32 m/s/s at each end.

## The climb, with and without the catch

`docs/world/upper16/climb_runs.rs.txt`, skill 50, 15 minutes of game a run, from the apron to the lid. "Without" is the same build with the
catch never taking hold; the slab and the crystal stand in both. **The bot does not know what a slab is** and was not taught.

| seed | best, m (with / without) | falls | hp lost | ended |
| --- | --- | --- | --- | --- |
| 0 | 143.2 / 121.7 | 79 / 65 | 228 / 846 | time / time |
| 1 | 36.4 / 36.4 | 56 / 56 | 796 / 796 | time / time |
| 2 | 36.4 / 36.4 | 76 / 76 | 601 / 601 | time / time |
| 3 | 43.7 / 43.7 | 75 / 75 | 960 / 960 | time / time |
| 4 | 112.4 / 70.4 | 72 / 63 | 455 / 569 | time / time |
| 5 | 36.4 / 36.4 | 33 / 33 | 650 / 650 | died / died |
| 6 | 58.1 / 58.1 | 61 / 61 | 652 / 652 | time / time |
| 7 | 36.4 / 36.4 | 41 / 41 | 927 / 927 | died / died |
| 8 | 43.7 / 43.7 | 71 / 71 | 817 / 817 | died / died |
| 9 | 112.4 / 72.9 | 77 / 73 | 748 / 817 | time / time |

Nobody reaches the top either way. The catch can only matter to a run that stands on the rest at 77.55 m: seeds 0, 4 and 9 (the three whose
best differs) went higher with it: 143.2 against 121.7 m, 112.4 against 70.4 m, 112.4 against 72.9 m. The others' best was under the rest
and they are the same run both ways. One rest cannot help a bot that dies or stalls below it (36.4 m is where most stop). Skill 75 was not finished. These runs were made
with the first draw, 2 s whatever the distance.

## What failed on the way, and what is not right yet

- The first slab place, 70 cm off today's, was under two falls off stone 35: `underfall_line_falls` failed (395 hp onto the slab, 25 m
  down). The slab was moved, the test left as it was. **A slab is a floor wherever it waits**: each one laid needs that test.
- The first crystal stood over the rim: `every_edge` failed (no hold on that side). Moved.
- The slab first ran after the frame's ground was read, so riders hung over it and lost their footing. It runs before now.
- **Leaving the slab while it moves throws you** (next section). That is the drifts' rule, and it is wrong for a lift.
- **Worked out, not tested**: a slam or plunge aimed more than 9 m down is caught like a fall; bleeding, burning and floor hazards are not
  stopped by the light; a fighter who lit the rest and fell at the foot is drawn up from there, as long as it is over the climb's ground.
- The harder lines, the other rests and the other slabs are not built. Drawing: no light, no lit crystal, no body of light.

## Leaving the slab while it moves

Each body, unlit, leaving at an eighth of the way, half way, and as it starts to slow at the top. "up" is how high over the point of
leaving; "hp" what the landing cost. Ranges are over the six bodies.

| when | how | 6 m/s: up, m | hp | 16 m/s: up, m | hp |
| --- | --- | --- | --- | --- | --- |
| start | step off | 2.9 to 3 | 0 | 9.2 to 9.9 | 0 |
| start | jump up | 7.2 to 10.2 | 0 | 11.3 to 14.8 | 0 |
| start | jump off | 7.2 to 10.2 | 0 | 10.4 to 14.5 | 0 |
| middle | step off | 2.9 to 3 | 0 | 9.6 to 10.4 | 0 |
| middle | jump up | 7.2 to 10.2 | 0 | 14.5 to 19.7 | 0 |
| middle | jump off | 7.2 to 10.2 | 0 | 14.5 to 19.7 | 0 |
| near top | step off | 1.5 | 0 | 4 | 0 |
| near top | jump up | 7.1 to 10.1 | 0 to 623 | 14.2 to 19.4 | 597 |
| near top | jump off | 7.1 to 10.1 | 0 | 14.2 to 19.4 | 0 |

A jump straight up always came down on the slab. Stepping or jumping off ended on a stone or in the lake, unhurt where it was the lake
(a lit fighter would be caught first). **Jumping straight up near the top hurts**: at 16 m/s every body loses 597 hp; at 6 m/s only the
Reaver (134), the Elementalist (276) and the Dual mage (623) are hurt. The slab stops and the jumper does not. **Recommended**: a ridden
slab gives no speed to whoever leaves it (one line in `drift.rs`, the `v` carried for a ridden drift), and a jumper over it is held to its
speed only while it holds them. Not done: it was not asked, and it wants its own run of this table.

## For Engine to rule on

| what | where | bytes | holds a position? |
| --- | --- | --- | --- |
| `Player::lit: u8` | which rest is lit, 0 none | 1 | no |
| `Player::drawn: u16` | frames left of being drawn back | 2 | no |
| `Player::drawn_of: u16` | out of how many, so a long draw eases too | 2 | no |
| `World::lift: u16` | the slab's frames up its rise | 2 | no |

`World` goes from **25,744 to 25,872 bytes** (cap 26,624; 752 left). `Player` from 736 to 752: it is 16-byte aligned, so anything from 1 to
16 more bytes costs 16, times eight seats; the second and third counter cost nothing over the first. Ways to pay less: keep the per-fighter
bytes in arrays on `World` (about 48 bytes in all), at the price of telling the forty or so `untouchable()` and `invulnerable()` sites
another way; or make being drawn an `Action`, at the price of every match on it. Each further slab is 2 bytes of `World`. **Nothing needs
`World::shift`.**

What it leans on: `drift.rs` (a drift with no clock, `Drift::ridden`, moved by `World::lift`; carried and let go like any other), the
`frozen`-like skip of `step_player`, `Player::fall_over` and the fall rule, `untouchable()`, the body separation's exception, and the
Underfall's map for the slab and crystal. `haul` was looked at and not used: it needs a point and a speed kept, and is broken by a hit;
the draw works each step out from where the body is and the two counters.

**Other places**: the catch acts only in the Underfall; the slab exists only on its map; the new fields are hashed only when not nought.
All 219 test programs of `sim` passed with it, the determinism, versus and pin tests among them; so did `net`'s (rollback and synctest) and
`play`'s `placed`, `intents`, `skill`, `water_stuck` and `wading`; clippy on `sim` and `game` ran with no error. Not run: the rest of
`play`'s tests, the frame budgets of `view`, the browser build, `gate.sh`.

## The fall with no solid box

`docs/world/climb22/no_fall_box.patch.txt`, not applied. Without the fall's two water boxes one test fails, `rent::
each_fall_stands_at_its_notch`, which only counts the two boxes. The climb's and the fall's tests and `play`'s course tests pass. Worked
out: nothing on the climb leans on the box (the stones keep south of it), no way up is opened, and shots and sight would pass through. The
drawing reads these boxes (`game::forms::MOUTHS`), so the patch alone would stop the fall being drawn.
