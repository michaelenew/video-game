# Every single frame, everywhere (measured 2026-12-22)

`sim/tests/budget.rs` `every_frame_everywhere` (ignored): 399 cases, 239,400 frames -- the budget
scenarios for every class; each mover running, jumping and attacking through the Underfall and the Wood;
every bred home; every place and seam on the map. Release, thread CPU time, **each frame the quickest of
5 runs**, on a loaded 4-core machine (load 11; expect +-30 %). Budget 347 us.

| All frames | mean | p99 | p99.9 | worst | over 250 us | over 347 us |
| --- | --- | --- | --- | --- | --- | --- |
| before | 34 | 163 | 220 | 885 | 68 | 22 |
| after | 36 | 155 | 201 | 228 | 0 | 0 |

| Worst frame, us | before | after |
| --- | --- | --- |
| tour of the map's places (a swing in the open) | 886 | 208 |
| the herd, the Underfall | 384 | 167 |
| the valley's cliffs | 300 | 228 |
| bred creatures' homes | 148 | 202 |
| chase far from home | 147 | 202 |
| the Siegeshell at the wall | 173 | 193 |

The last three did not change in instructions; the difference is the machine.

**The cause:** a swing asks what the crosshair passed through (`aim::stands_at`), and that asked for the
terrain along a line with no end: every box on the map, ray-tested. **The cut:** terrain is asked no
further than the farthest body on the ray (none: not at all), 32 m of line at a time.

| Frame | instructions before | after |
| --- | --- | --- |
| tour of South Bank, frame 340 | 8.72 M | 1.06 M |
| tour of Mouth, frame 498 | 7.91 M | 0.98 M |
| the Siegeshell at the wall, frame 563 (not touched) | 1.94 M | 1.95 M |

What is left at the top is 1.5-2.3 M instructions (the valley's cliffs, Glade): creature fights, not one
fault. Not measured: a first frame on a cold process (lazy tables), four or more fighters outside the
budget scenarios, rollback bursts.

# The simulation frame: what is really left (measured 2026-12-07)

Asked: the coordinator -- `sim/tests/budget.rs` `a_frame_of_simulation_fits_its_budget` fails about 2 runs
in 3 on the cloud machines, 349-441 µs against 347 µs (`FRAME_NS/48`), always "in a chase far from home".

**How it measures:** 600 `World::advance` calls, averaged, best of 3 repeats per case, the worst case asserted
(budget.rs ~78, ~140-160). `cargo test` runs sim at opt-level 1 (`Cargo.toml:17-18`). No warm-up.

**The chase case** (Upper Meadow Ridgebacks chasing an egg on the Bank road; valley frame shifted; 2 creatures):

| Profile | Min | Median | Worst single sample |
| --- | --- | --- | --- |
| dev (opt 1) | 212-242 µs | 212-316 µs | 383 µs |
| release | 184-210 µs | 184-222 µs | 325 µs |

Not reproduced here: 10/10 alone and 3/3 in the full file pass, including with the four cores loaded.

**Where the time goes** (callgrind, release, Bulwark chase, ~2.7 M instructions per frame). The parts overlap:
`step_player` 42 %, `Monster::step_with` 41 %, Terrain `resolve` 34 %, `downhill` 28 %, `wide_flat_len` 28 %,
`Fx::sqrt` 14 %.

**Has it grown?** No. Revision 1746753 (2026-11-06) measures the same: dev medians 214-257, release 201-254.

**Verdict:** the machine, not growth. A failure needs all three repeats of one case to hit contention at once,
most likely during a full workspace test run. But the headroom in this case is **1.4-1.8x, not the 5-40x the
budget is meant to have**. The code comment's "about 50 µs" is stale for a valley chase.

**What it means for the world:** a valley chase with two creatures already spends ~60 % of one advance. Many
lives (0039) cannot add near-tier cost on top of today's chase. It has to come with savings in the chase path
(terrain resolve, `downhill`, `wide_flat_len`/`sqrt` are the candidates), or move work off the per-frame path.
The budget is not loosened.
