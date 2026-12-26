# The first frame of a cold process, and rollback bursts (measured 2026-12-22)

Release, thread CPU time, a 4-core cloud machine shared with another build (expect +-30 %).
`sim/tests/cold_start.rs` (`cold_frame_report`, ignored: one process a case, `COLD_CASE=name`) and
`net/tests/burst.rs` (ignored).

**Built at a load already:** the valley's map (130-225 ms) and the Great Wood's bred kinds (~100 ms) as a
valley world is built; the Underfall's map (1.2-1.8 s, of it growth 0.6-0.9 s, the course 0.4-0.65 s, the
stops 0.15 s) and its kinds (~130 ms) as an Underfall world is. Versus and hunt worlds build none. A first
frame is 0.06-0.33 ms against 0.01-0.07 ms warm: first touch of code, memory and the small per-thread memos
(rig, climb shapes, land samples, tuning hash), not a table.

**Which thread steps the world:** the game's `tick_sim`, a Bevy system that could run on any pool thread
(one thread in a browser). `net`'s own threads only signal. The bred kinds' derived halves are kept by
thread, and renderer systems ask for them too.

| Landed in play | before | after |
| --- | --- | --- |
| versus, then into the valley or a hall (V, the menu) | 234-240 ms | under 0.1 ms; the game's start is ~240 ms longer |
| rollback burst on a thread that had built nothing (its load built every kind) | 105-150 ms | 1.5-3.6 ms |
| Underfall restart on such a thread | 124 ms | 0.7 ms |
| a bred creature woken on such a thread, each kind | 2.7 ms | 0.35 ms |

Fixed by: the game asks for the map and the Wood's kinds as it starts (`sim::lazy::load_valley`) and steps the
world on the main thread; a process keeps each kind as first built and a thread copies it. Every lazy table is
counted (`sim::lazy::built`), and `no_frame_builds_a_table` fails if a frame moves the count.

**Rollback bursts** (load, 12 frames again with a save and checksum each, the new frame; GGRS SyncTest through
`handle_requests_kept`; quickest of 5; us). Budget 4167. 227 bursts a case.

| Case | players | mean | p99 | worst | step | save | load | checksum |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| versus | 2 | 164 | 185 | 185 | 120 | 7 | 1 | 40 |
| hunt | 2 | 322 | 435 | 437 | 272 | 8 | 1 | 42 |
| the valley's cliffs | 2 | 657 | 732 | 738 | 595 | 8 | 1 | 58 |
| the Glade | 2 | 1278 | 1358 | 1375 | 1199 | 9 | 1 | 62 |
| the great tree's foot | 2 | 267 | 306 | 323 | 222 | 8 | 1 | 43 |
| the Underfall herd | 2 | 695 | 919 | 936 | 653 | 10 | 1 | 81 |
| four bred awake | 4 | 1009 | 1273 | 1337 | 915 | 11 | 1 | 85 |
| the course's foot | 2 | 631 | 743 | 753 | 561 | 9 | 1 | 72 |
| the Siegeshell | 2 | 726 | 982 | 994 | 656 | 11 | 1 | 89 |
| eight on the busiest hill | 8 | 450 | 527 | 536 | 563 | 15 | 2 | 48 |
| eight on the valley's saddle | 8 | 521 | 633 | 669 | 464 | 8 | 1 | 47 |
| eight in the Glade | 8 | 1648 | 1781 | 1786 | 1632 | 13 | 2 | 69 |

All 2724: mean 697, p99 1730, worst 1786 (before this change 711, 1753, 1818). Nothing is over. One cut: the
glue copied the world twice a frame (the tape's and the watcher's), now once, about 6 us a burst. Per-frame
checksums of every burst, and of the 399-case frame sweep, are the same before and after.

Not measured: a browser; the game's own per-frame watcher (replay tape, sound, bag, tutorial); a knob tuned
in a match, which makes the Oven rebuild the awake kinds inside frames (4 ms each).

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

# What the line's frame grew by, 22 to 23 December (measured 2026-12-23)

The coordinator's gate read 350-380 us for the valley's cliffs against 347. Old and new code, each built both
ways, one quiet machine, best of three:

| The valley's cliffs, us | quick builds (`lto = "off"`) | as before |
| --- | --- | --- |
| ba32fd6f | 155 | 104 |
| the line, 693db93d | 153 | 103 |
| after this change | 112 | 101 |

**It was the build setting, not the game.** `lto = "off"` (c127322e, 22 December, the Engine's) builds a third
faster and leaves small functions uncopied across the crate's pieces. `Drift::near` is one, asked of every moving
box on the map for every fighter three times a frame. It is now four comparisons on the box as it is written, and
only a box somebody is near is moved into place. What a player runs (`ship`, the browser) never had the setting.

**One thing had grown**: the Saddle, 51 to 74 us for a Reaver. Each of the lotus's twelve blades asks its path for
water twice a frame, on dry land. `Land::may_be_wet` answers that from the cell: 55 now. No scene costs more than
it did at ba32fd6f by more than the reading's own noise. `drifts.rs` and `water.rs` hold both shortcuts to the
answers they replace.

**The reading**: the five dearest scenes are now timed eight more times, by turns, and a fixed piece of work is
timed beside them. If the yardstick reads 200 %, the host is half as fast as the one here, and so is the number.

## 2026-12-26: whole seconds over the budget, which a mean hid

The full sweep (`every_frame_everywhere`, which the gate does not run) had two of the Underfall's bred homes at twice
the budget, home 29 with the Dual mage and home 26 with the Reaver. **It was neither class**: the sweep gives each home
one class by its number. With every mover, 190 frames in the sweep were over 347 us, a second or two on end.

**What it was.** Four creatures are awake at most. When a fifth is nearer, the pool asks each frame whether one of the
four may go back to rest unseen, and for that works out where its home would have it lie: its body put down and pushed
out of the rock, at five widths and four pushes each. Those homes have rock on every side, so no width is clear and
all of it is done, for several creatures, every frame. 85% of the frame.

**What was done.** Where a body lies is kept (`girth::Lain`), with everything the answer came of and only where nothing
that can move is near. A body wedged where it cannot be pushed is asked once, not four times. Whoever only looks for a
way asks yes or no (`Place::touches`) and is told at the first thing touched.

| us | before | after |
| --- | --- | --- |
| dearest frame of the sweep, those homes with every class | 730 | 323 |
| ninety-nine in a hundred, home 29, the dearest class | 612 | 166 to 281 |
| frames over 347 | 190 of 240,600 | 0 |

The checksum of every one of those frames is the same before and after. The gate sees it now:
`no_second_by_a_crowded_home_is_over_budget` reads frame by frame where the other test takes a match's mean.

**The bowl** (not on the line yet) is 60 us a step at its camp and climb-out, 108 at the ninety-ninth of a hundred, and
this did not change it: half is the land's heights, asked by the animals' walking and looking, spread over all of it.
Its ways are open, so there was no search to cut short. Left as it is.
