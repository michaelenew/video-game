# Shelf round 3: a first step that shows

One job (2026-12-23): make where the mountain's stair and the tower's ledges
begin visible, and let everyone start up both. No reward, no gate work, no
full climb, no new landmarks. **No blind walk has been run on it; the gate has
not been run.**

## What was built

| what | where |
| --- | --- |
| Six dark stones from the ground up the mountain's east flank, on broken rock, ending under the hung slabs (tops 1.0, 3.0, 5.1, 7.1, 9.0 m, the foot course's own terrace at 10.9, one stone on it at 12.5, then the slabs at 14, 19, 24) | `shelf/peak.rs` `FOOT` |
| Three dark stones on broken rock standing out of the tower toward the climb-out (1.6, 3.1, 4.6 m, then the first ledge at 6); the spiral turned to begin there | `shelf/peg.rs` `START`, `FIRST_TURN` |
| A worn way of dark earth patches from x -38 to both feet; 17 fallen treads and broken rocks beside the long leg | `shelf/way.rs` (new) |
| The ridge broken down to low rubble along the line from the climb-out to the mountain's foot, so the way goes straight through and the mountain is framed in the gap; the crow rock moved to (-98, 550), top 10.3 m | `shelf/tumble.rs` `GAP_*`, `CROW` |
| The tussock mat grazed away along the way | `shelf/mat.rs` |
| The old plaque at (-324, 548) deleted: it led nowhere | `shelf/peak.rs` |

Nothing is east of x -36. `tumble::PASS`, the spur's sight and the Underfall's
files are untouched.

**Solids and drifts:** 443 and 13 before; 696 and 13 after (way 287, ridge
178, mat 101, peg 96, stair 20, mountain 14). Ceiling in the test: 1500, 40.

## How high each gets

`tests/shelf.rs`, `everyone_walks_the_way_and_starts_up_both_climbs`: from the
`start shelf` spot, on real input, walk the way and jump footing to footing
until one will not go. The probe tries a fixed set of jumps, so these are
floors, not limits.

| | tower | mountain |
| --- | --- | --- |
| Champion | 6 m | 19 m |
| Shadow Reaver | 6 m | 19 m |
| Elementalist | 6 m | 19 m |
| Blood mage | 6 m | 19 m |
| Dual mage | 9 m | 19 m |
| Novice (plain jump, one dash) | 6 m | 19 m |

The play tool's `climb` went further on the tower, so ledges above the first
do go: Novice and Champion to 22 m, Elementalist to 16.5 m. On the mountain
`climb mountain` from the foot took a Novice and a Champion 14 m up in 7 steps.
The 24 m slab is out of reach of the probe: up, and just out of reach.

## Tests

```
test-all -p sim --only shelf,underfall,no_traps,knobs,budget,no_floats
  PASS: 40 passed, 0 failed, 2 ignored in 6 programs
test-all -p sim --only arena,...,underfall*,valley   (34 programs)
  FAIL: 264 passed, 1 failed  -- underfall_steps: the moved crow rock was a 4.4 m step
  crow rock lowered to 10.3 m, then:
test-all -p sim --only underfall_steps,shelf
  PASS: 11 passed, 0 failed
test-all -p play
  PASS: 188 passed, 0 failed, 0 ignored in 48 programs
tests/shelf.rs alone: 10 passed; "233 corners, 0 hold a body"
```

Only `underfall_steps` and `shelf` were run again after the crow rock was
lowered by 0.7 m. The `game` crate's tests, clippy and the browser
check were not run (they are the gate's).

`every_mover_gets_from_the_ground_to_the_pegs_first_ledge` is replaced by the
test above, which asks the same of the new flight and more (walks there, both
climbs, the Novice). The no-traps test's feet moved with what they stand for.

## What the picture and the game each show

**play** (`play/`: pictures and the command logs): from the climb-out, the
tower, the mountain through the gap and a brown way running to it. At the
tower's foot, three slabs stepping up. At the mountain's foot, one stair from
the ground into the hung slabs. The words do not call the way a path.

**game** (`shots/`, Champion's own camera; taken before the crow rock was
lowered):

- `exit.png`: the way runs through the gap to the mountain and the hung stair
  shows. **The ground stones are a few pixels at 310 m**, and the tower's
  flight is hidden behind the Underfall's boulders (`summit::RISE`): from
  here one sees ledges, not where they begin.
- `half_way.png`: the best of them. One line: way, stones, stair. The fallen
  treads beside it read as dark boxes.
- `tower_foot.png`: the three treads read as a start, clearly not trunk. They
  are smooth identical planks, and their heaps barely show from in front.
- `mountain_foot.png`: reads as a stair. Ruler-made slabs; the heaps are
  little truncated cones. **A dark green striped column with thin pale spars
  stands to the right and hides part of the stair**; there is no solid there
  and it is not in `play`'s picture. Not identified (something drawn only).
- In all of them **the way is pale pink flat cut-outs, not earth**.

## For the Look lead (not edited here)

1. The way: `Material::Peat` turned slabs come out as chamfered boxes, pale
   pink on their tops. Wanted: dark trodden earth with a ragged edge. Best is
   the trodden line in the lid's own ground along `sim::shelf::way::legs()`
   (`forms/summit.rs`, `bare`/`ground_at`), with the patches drawn in the same
   colour or not at all.
2. The treads, fixed and hung (`peak::FOOT`, `peg::START`,
   `peak::slab_places`): broken slabs, no two alike, not planks.
3. The heaps under the treads: broken rock, not cones.
4. The green column at the mountain's east face (about (-340, 525)): find it
   and move it off the stair.

## For the Rig (crates/play, crates/eye; not edited)

- The tower is not a landmark, so `climb` has no name for it. It is at
  (-126, 612), 44.5 m over the lid.
- `go` across the plain stops with "not all on ground you have seen" though
  the whole lid is flat and in view; it takes a `look` and another `go`.
- A stop on the dry lid says "water up to 3.1 m deep round it": the words
  read the lake under the lid (`hemmed_in` uses the land's depth).
- `climb mountain` asked from the gap climbs the ridge beside it, not the
  mountain. Ask it again at the foot.

## Faults and what is not proven

- The way starts 12 m west of the climb-out: east of x -36 is the Underfall's.
- Its patches are flat rectangles overlapped three at a time; from close they
  still look like laid boards.
- The ridge is a smaller ridge now: its middle is rubble.
- Falls from the treads are not caught.
- The hung slabs' sway was not changed. The probe gets from the last fixed
  stone onto the first two of them.
- Nothing on top pays anything, as ordered.

## Build time

`cargo.sh --report` today, this checkout: 61 builds, 43.5 min (the whole day's,
rounds before this one included). Longest today 213 s. No `BUILD ALERT` line.

The commit's co-author line names the model that did the work (Sonnet 5.6, as
the session states it), not the one the brief named.
