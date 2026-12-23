# Shelf round 1: build results (builder)

Module `crates/sim/src/shelf/` (mod, kit, peak, tumble, bobbers, hawser, drover, mat, peg, welling), raised into the
Underfall plan by one line in `underfall/mod.rs` (`crate::shelf::put(&mut plan);` after `summit::put`) plus
`pub mod shelf;` in `lib.rs`. Tests: `crates/sim/tests/shelf.rs`; `knobs.rs` lists the nine new level-data files.
Nothing at x > -36; spur sight untouched. The mountain (PEAK table) is copied here; the Underfall lead deletes theirs.

## Lures built (all eight) and the mountain

| id | where | built | verdict (blind walkers) |
| --- | --- | --- | --- |
| A1 Tumble | x -46..-126, z 538..584 | 243 lumps from one 20-point outline, ramp 3 to 11 m, crow rock 11 m, scatter, pit filler | NOT WALKED |
| A2 Bobbers | tooth (-172, 538), slabs round it | 5-drum tooth 15 m, 3 slab drifts (lift 1.2 m, 4.5 s), 5-lump ramp | NOT WALKED |
| A3 Hanging Stair | tall horn east face | 12 swaying slab drifts from 14 m up, plaque at foot, landing + gate (2 jambs, lintel) at 264 m | NOT WALKED |
| A4 Hawser | (-152, 582) to (-330, 562) | 14-point line, ~108 solids, 5 gaps, 5 swaying slabs (drifts), heaps every 40 m, flat cut end | NOT WALKED |
| S1 drover | (-40, 642) to peg's first ledge | 1 drift, boulder r 2.4 m, 3 m tall, 18 s legs, 6 s dwells | NOT WALKED |
| S2 tussock mat | x -95..-49, z 588..624 | 96 solids: hummock/log/scree/bush by weight, thin at exit; 3 ringed hollows with a lee gap | NOT WALKED |
| S3 peg | (-126, 612), 44.5 m | 8 drums, 14 ledges 6 m to 41 m, hanging root drift, cut top | NOT WALKED |
| S4 welling | (-70, 700) | 3 tiers (2.5/5.5/8.5 m), rim with lee gap, root drift (4 s) | NOT WALKED |

## Cut or changed, and why
- Drawn-only things (reeds, stems, runnel, seep pool, dust, brink half-wall, trees): no drawing hook for them; cut.
- Drover: a drift has two stops, so the 5-waypoint loop is one straight out-and-back; its near stop is ~65 m from the exit
  (the mat lies between), not 25 m. Ledge 1 of the peg is 6 m (not 3 m) so the drover is the only way to it.
- Peg: the catch-shelf skirt was cut; drops from ledges above ~9 m fall to the lid and cost fall damage. The last
  20 m wall-jump work became ordinary ledges.
- A3: slabs rise 5 m, not 6 (the horn is 83 m); ring became a gate on a landing (the summit is a spike, 1.5 m wide).
- Welling top is y 198.5, not 205.
- A1 was moved south (z 538..584) to leave the ground to S2.
- A1 steps are by rule, not tested to the top: the flood's jump filter rejects knife-edge landings, so only the walk to
  every foot is proven for ridge tops (movers reach 198-202 m on it).

## Costs
596 solids, 23 drifts (A3 12, A2 3, A4 5, S1 1, S3 1, S4 1). Step time: `tests/budget.rs` passes alone (once, under a
full parallel run, it read 351 us against 347 us in the valley's cliffs: a load blip, not the Underfall).
Build time: see `./scripts/cargo.sh --report` (builds of sim ~2 min cold-seeded, ~40 s warm). No BUILD ALERT line seen.

## Tests
`cargo test -p sim --no-fail-fast`: everything passes except the one fixed after (no_floats caught `c.0.0` in mat.rs as a
float literal; fixed, re-run green). `tests/shelf.rs` (7): every MOVER walks from the lid at (-40, 576) to the foot of every
lure and every node it reaches on the lid gets back (flood on a 1 m grid, ~30 s); no drift within 0.5 m of a fixed solid
over its cycle (real shapes); nothing east of x -36, over the hole or below the lid; cost ceiling. Findings fixed on the way:
pits between lumps (pit filler `kit::fill_pits`, denser ridge), peg root clipped the trunk, hawser sway touched its neighbour.

## Blind walks, the planned pair (2026-12-22, built at e4f277e6, after the line merge)

`walks/novice.md`, `walks/champion.md`. Both audits passed (only the game tool), both past 10:00, neither died.

| | slot 1 | slot 2 |
| --- | --- | --- |
| model, class | Haiku, Novice | Sonnet, Champion |
| played | 10:00, 198 commands | 10:05, 97 commands |
| left the roof | f232 (4 s), walked off a ledge | f117 (2 s), walked off a ledge |
| back on the roof | by f25501 | f29872 |
| time on the roof | about 3:00 | about 1:50 |
| hp at the end | 11 (the cavern's creatures) | 135 (one fall took it from 970 to 225) |

## What the four walks say

- **The pit wins the first seconds.** Three of the four were off the roof within 13 s of game time, and the
  fourth went down later. The Novice and Champion walked over the edge without meaning to. The hole is in the
  Underfall's ground (x > -36): for that lead as much as ours.
- **No lure paid anybody.** No report names anything reached or received on top.
- **One lure read as a pull: the Hanging Stair.** The Champion saw the slabs up the mountain and the frame on
  the summit, wanted to reach it, and could not find where the stair starts (f33741-34318).
- **The tower has no way on** (Champion f31151-31697, first-pair Elementalist). Both asked for a first step.
- Both walkers on the planned pair ended near the mountain or tower; the Novice spent the last 125 s of the run
  in a gap at (-326, 580) and only watched. It walked in, and did not try walking back: not shown to be a trap.
- The drover, mat, hawser, bobbers, peg and welling drew no remark from anyone.

The Shelf has no lure cues (`sim::underfall::lures`), so the logs cannot say which lures were on screen; the
distances below are logged positions only. Closest on the roof: Novice: mountain 10 m, Tumble 23 m (y 201).
Champion: Peg 11 m, mountain 26 m, mat 36 m.

## For the cut
1. Something between the exit and the lip that stops an accidental walk into the pit, or makes the roof's pull
   louder than the drop (with the Underfall lead).
2. A first step, visible from the ground, at the Peg and at the Hanging Stair.
3. Lure cues for the eight, so the next walks can tell "not seen" from "seen and passed".

## Play-tool and rig faults (for whoever owns `play`)
- The walker's own figure is a plain blue cylinder and their own footsteps print `snd: step stone`; walkers read
  them as an object.
- `score` printed DOES NOT REPRODUCE in both planned walks. Not investigated.
- `play` has a `save <path>` command that writes a file: the Novice walker used it at the end. `rig/README.md`
  says `play` must not expose a file command.
- The Novice's opening text points to the wagon 540 m off, down in the pit: a pull away from the roof.

## Blind walks, first pair (2026-12-22, built at f09e1107: before the line merge at 0886386c)

Two walkers, both audits passed (only the game tool), both past 10:00, neither died. Full reports: `walks/first-pair.md`.

| | slot 1 | slot 2 |
| --- | --- | --- |
| model, class | Haiku, Champion | Sonnet, Elementalist |
| played | 10:01, 252 commands | 10:50, 138 commands |
| time on the roof | first 3:11, then fell into the pit and never came back | about 3:45, in three spells |
| left the roof by | walking off the lid hole's edge (f11460) | going down the pit at the exit (f779) |
| highest on the roof | y 192 | y 201 (f18348, at -111,576: by position, the Tumble) |

**Verdict: none of the eight lures paid either walker.** No walker report names anything reached or received on top.
The "NOT WALKED" column above is per lure and is not proof either way for the ones they passed near: closest
logged positions on the roof were Hawser 14 m (slot 1, f2532, walked past without remark), Peg 8 m and Tumble
30 m (slot 2, f16554 and f18308). Nobody came within 130 m of the Welling. The Shelf has no lure cues in
`sim::underfall::lures`, so "lure seen/reached" lines never name one: these figures are positions only.

What they did and said:
- Both went for the mountain first or second and could not climb it (slot 1 f4678, slot 2 f12645-12966), as in
  the walks before this round.
- Slot 2 spent f15413-18494 near the Peg and Tumble trying to get up a ledged tower: from y 190 to 201, never
  onto a ledge. "It would be cool if ... the tower had one visible first step." (By position it is the Peg,
  whose first ledge is 6 m and reached only off the drover; the walker never mentions the drover.)
- Both found the pit a stronger pull than anything on top once they looked down.
- Neither remarked on the drover, the mat's hollows, the slabs or the gate.
