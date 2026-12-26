# The full sweep: what refuses a hand on the climb

Measured 2026-12-23 on `claude/world-underfall` at 7a10679d. No rule and no
stone changed. Tools: `ledge_sweep.rs.txt` (a `sim` example: `box`,
`stones`, `movers`), `ledge_replay.rs.txt`. Tables: `ledge_table.tsv` (the
Novice, every stone), `ledge_table_movers_refused.tsv` (every mover, 20
stones, only what was not held and climbed), `stones.tsv` (where each stone
is), `replay_945483d.tsv`. The test the new rule must meet:
`crates/sim/tests/course_ledges.rs`, ignored until then.

## The one thing to fix first

A body pushed flush against a face ends 1 to 64 raw units (at most 1 mm)
**inside** its radius, and `Terrain::ledge_near` rejects `d < radius` as
"over the top". With 1 mm of slack tried locally (not committed), over every
stone, Novice:

| | held and climbed | refused at the edge | held, not climbed |
| --- | --- | --- | --- |
| as it is | 20,615 | 12,142 | 358 |
| 1 mm slack | 29,337 | 3,294 | 493 |

What is left with the slack: 1,921 held out by a flare (foot boulders), 866
took another edge, 312 no headroom (spire and a few rounds), 66 further out
with nothing holding, 42 passed the window in one step, 29 on a footing, 23
something under the feet, 19 in the water, 15 still rising, 1 rounding.

## How it was flown

16 bearings, stick into the wall and no stick, eleven arrivals: `short`
(just short and falling), `jump0.5/1.0/1.5` (a running jump that falls that
far short of the rim), `high0.5/1.0/1.5` (a running jump whose apex is that
far under the top), `rising` (up past the rim from 3 m under), `fast12`,
`fast18` (falling past at that speed), `along` (running along the rim).
Bobbing stones at three phases. A reason is the first condition of the real
code that failed on the frame that got furthest. The re-asked conditions
agreed with the game on every frame.

**Check of the sweep itself:** on a plain box ledge (arena 19, 8 x 5 m) every
arrival and bearing holds and climbs, except `jump1.0` and `jump1.5`, which
never reach it: a real miss, not the rule.

"Reached" means that, feet in the hands' window, the body was within the
reach of the rim or against the stone's rock. "Refused at the edge" is
reached and not held.

## Novice, by kind of stone (flights)

| kind | held and climbed | held, not climbed | refused at the edge | never got there | landed on top |
| --- | --- | --- | --- | --- | --- |
| bobbing | 2144 | 0 | 1312 | 640 | 128 |
| foot boulder | 0 | 0 | 2017 | 335 | 112 |
| branch round | 358 | 0 | 222 | 124 | 0 |
| exit | 0 | 0 | 98 | 58 | 196 |
| foot hung round | 1136 | 0 | 797 | 531 | 0 |
| line round | 8587 | 270 | 6184 | 3260 | 3 |
| lookout | 282 | 0 | 0 | 70 | 0 |
| other | 487 | 0 | 383 | 186 | 0 |
| rest slab | 2613 | 88 | 65 | 682 | 72 |
| root | 1104 | 0 | 42 | 258 | 4 |
| shelf slab | 3900 | 0 | 662 | 988 | 82 |
| shore plate | 4 | 0 | 72 | 5040 | 164 |
| spire | 0 | 0 | 288 | 64 | 0 |

Shore plates are met by a swimmer: the hands' window is under water, and the
swimmer climbs out another way.

## Refused at the edge, by reason (Novice, as it is)

8,063 inside the radius by rounding; 1,921 further out than the reach, held
out by rock; 1,638 took hold of another edge; 326 no headroom beside the
edge; 66 further out, nothing holding; 42 passed the window in one step; 29
on a footing; 23 something under the hanging feet; 19 in the water; 15 still
rising.

- **Flare** (foot boulders): the rim is set back from the side a body meets,
  by 0.0 to 0.2 m more than the reach. Not one boulder edge holds.
- **Another edge** is mostly the stone's own lump underneath: the hand ends
  low, under the stone.
- **Held, not climbed**, line rounds (270): held on the second rock's rim,
  whose top is 8 cm under the main rock's, so the main rock is "in the way"
  of standing up. Room for the climb should allow a step.
- **Held, not climbed**, rest slabs (88): something 1.1 m square and 2.2 m
  tall stands on the slab beside that rim.
- **Spire**: its own stacked body takes the headroom beside every edge.

## The ten worst (share of 352 flights refused at the edge; bobbing: of 1,056)

| stone | map x, top, z | refused | why |
| --- | --- | --- | --- |
| F15 boulder | 8.6, 5.9, 563.7 | 304 | flare |
| F13 boulder | -7.8, 2.5, 537.2 | 297 | flare |
| F3 boulder | -8.0, 5.2, 556.2 | 296 | flare |
| F12 boulder | -16.5, 3.5, 551.9 | 294 | flare |
| F16 boulder | 18.0, 3.2, 564.9 | 292 | flare |
| F4 boulder | -0.8, 7.4, 563.1 | 292 | flare |
| F14 spire | 38.7, 31.8, 563.7 | 288 | no headroom |
| F2 boulder | -8.1, 2.5, 547.4 | 242 | flare |
| B1.113 bobbing | -22.9, 123.3, 545.3 | 342 of 1,056 | rounding |
| B1.117 bobbing | -7.4, 140.0, 536.0 | 334 of 1,056 | rounding |

Worst of the main line: L0 (-7.5, 25.5, 557.0) 173; L40 (-23.1, 112.4,
558.5) 157; L62 (-2.5, 161.1, 578.8) 157; L64 150; L11 149; L70 148; L29
147; L66 146; L30 144; L53 142. All chiefly rounding.

## Every mover (20 stones, same arrivals, as it is)

| class | held and climbed | refused at the edge | never got there | landed on top |
| --- | --- | --- | --- | --- |
| Champion | 2938 | 2215 | 1813 | 74 |
| Shadow Reaver | 3273 | 2209 | 1479 | 79 |
| Elementalist | 3304 | 2115 | 1474 | 147 |
| Blood mage | 3118 | 2016 | 1832 | 74 |
| Dual mage | 3147 | 2145 | 1601 | 147 |

The same causes in the same order: no class is different in kind.

## Which arrivals a player would call "no edge grab"

Any that reached the edge and was not held. By share of flights: `jump0.5`
(1,672 refused), `fast18`, `fast12`, `high1.0`, `rising`, `high0.5`,
`short`, `high1.5`: all of them, mostly by the rounding. Against a flared
boulder every arrival is refused. **Not** that complaint: `jump1.0` and
`jump1.5` mostly never reach the edge (they miss a plain box too), and
"landed on top". The stick matters little: 6,482 refused with it in, 5,660
with none.

## The owner's replay (build 945483d, end hash matches)

On the climb, frames 48700 to 62875, 24 airborne visits beside an edge:

| count | what |
| --- | --- |
| 9 | swimming under a shore plate; climbed out each time |
| 4 | held out by a flare, 0.02 to 0.22 m past the reach (F4 twice, F16, one rock at map 5, 26, 553) |
| 3 | the rounding (F7, F9, L0): 1, 4 and 31 mm of slack each take these three and no others |
| 3 | still rising, and did not land on it |
| 3 | top more than 2.3 m over the feet |
| 1 | stick away from the face (F8) |
| 1 | taken (F5): the one grab |

None was refused for want of room to hang. Frames 27000 to 41300 are a rock
run elsewhere (map x -170 to -96): 21 visits, 5 taken, none rounding, the
rest nearly all a jump still rising that then landed on top.

## Not measured

- The ignored test compiles and is formatted; it has **not been run**.
- The slack was not tried on the movers, nor on bred or non-course ledges.
- Arrivals with a dodge, a class move, or two jumps were not flown.
