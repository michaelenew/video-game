# The start of the climb goes where people look (2026-12-24, night)

Three rounds of blind walkers were lost at the start, all toward the fall. So
nothing at the bottom turns now: the grass, the first step, the second, the
first rest and the first slab stand in one line at the falling water
(`sheet.png`, seen from above), and the slab does the turning. At its top rest
1 and its crystal stand wholly in the picture of somebody who has not turned.

`python3 docs/world/climb29/sheet.py` prints the table (gaps, rises, turns)
from `underfall/seam.rs` and draws the sheet again. The tests are in
`crates/sim/tests/underfall_seam.rs`.

- **A jump at the fall goes on up.** From the second step a full jump lands on
  rest 0 or the slab, and from rest 0 on the slab: the Novice and all five
  movers, five places on each, none to 4 m of run-up. The slab is 8 m square
  for this: the Dual mage jumps furthest.
- **Holding straight at the fall** from the grass ends at rest 1's height in 7
  to 8 s.
- **Falling short** costs up to 2 s back to the first step.
- **Jumping at the fall from the lift's top or rest 1** costs 3.3 to 5.7 s: the
  light sets one down on rest 1. A long jump from rest 1 reached the cliff
  behind the fall, and a slide down a wall did not count as a fall, so an
  Elementalist slid 46 m for 12 s to the lake. It counts now, over 20 m up
  (`seam::SLIDE_FOOT`, read by `catch.rs`; it was the shaft only).
- **The clean run**: Novice 53.3 s, Dual mage 56.3 s (52.9 and 56.0 before).

## Pictures (a player's own camera, facing the fall; `r1` as one arrives)

| file | what is still wrong |
| --- | --- |
| `arrive.jpg` | A low stone by the bank at the right, there to lift waders out, was cut from 6 m across to under 5 and tucked in; it can still be taken for a step. The slab hides behind rest 0. |
| `a1.jpg` | The same stone. |
| `a2.jpg` | The slab is a thin line behind rest 0. |
| `r0.jpg` | The great crystal is at the right, beside the way and not on it. |
| `top.jpg` | The fall is still what is straight ahead; rest 1 is to the right. |
| `r1.jpg` | The first stone of the curve is cut by the right edge. |

## Known

- From a metre left of where one arrives, the Dual mage's long jump comes down
  on the first step's back edge and her next one ends on a low lip.
- At rest 1 the way turns 63 degrees; everywhere above it, 51 or less.
- Drawn back to rest 1 while looking away from the fall, the simulation's own
  eye is in the cliff for some frames (under the test's 100 in a row).
- Nobody has walked it yet.
