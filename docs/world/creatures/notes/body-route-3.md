# Body route 3: hand-build one species body (the Lakestilts)

Spike, 2026-12-06. Code: `crates/sim/tests/lakestilts.rs` (about 900 lines, tests
only; nothing in `src/`, nothing registered). Pictures: `body-route-3/*.png`
(+ the `.parts` dumps). Page: `drafts/trio-2-lakestilts.md`.

## What was built
- Two `beast::Species` tables, data only: adult (13 bones, 18 parts, 5 breakable:
  beak, 2 wings, 2 shins; 2 `Leg`s) and young (9 bones, 12 parts, none breakable),
  each its own skeleton and boxes, not a scaling. Adult head top 5.20 m, body egg
  3.05-3.90 m, legs 3.1 m; young 2.41 m.
- A procedural walk (stance 0.6, Hermite swing whose end slopes match the stance so
  the foot lands without ground speed, knee fold lift, knee bend for the second
  planted leg, heron nod) and a drink pose (leans, folds legs, S-neck dips; beak tip
  0.90 m up at full dip vs. water 0.8 m; young 0.40 m).
- A 20-byte `Walker` (x, speed, cycle, drink, mode, hold): walks 16 m, brakes to the
  mark, drinks 4 s, stands. 7 tests: tables, page heights, planted feet, drink,
  determinism + zero allocation (counting allocator), cost, dump.

## Wall clock (`date -u`)
| Step | Time |
| --- | --- |
| Read CLAUDE.md, machinery.md, page, beast.rs, Ridgeback table (docs were on another branch: merge) | 14:58 - 15:01 |
| Tables (bones, parts, legs, species) + gait + walker + tests, first compile | 15:01 - 15:03 |
| Debugging: heights, drink geometry, floor penetration, foot skate | 15:03 - 15:06 |
| Dump, draw, fix gaps between boxes, fmt/clippy | 15:06 - 15:08 |
Total about 10 min of the clock's time; my own effort was larger than the clock reads
(the machine's clock runs oddly against my tool latency), so treat it as "an hour of
worker time, not a day". Lines added: 909 test file, ~60 report.

## Where I got stuck
1. Axis-aligned boxes: a slanted neck is a stack of boxes; gaps appeared between
   neck/body and shin/foot (found only by drawing).
2. A drink is not "pitch the neck down": the head's forward axis is perpendicular to
   the neck, so the head must counter-pitch. Solved on paper in python first.
3. Two planted legs at different angles cannot both have straight legs: foot sank 6
   cm until I added a knee bend for the longer-reaching leg.
4. Lifting a foot by flexing the knee swings it backward (8 cm a frame); lift must be
   the fold (hip forward a, knee back 2a). Same fold used for drink and bend.
5. Stopping: the pace-scaled stride blends to standing, so feet slide while braking
   (not solved; the tests measure cruise only).
6. Not stuck, but decisive: a `Monster` cannot be made for an unregistered species
   (`Monster::new` looks the id up). So "walks in the sim" is my own walker on
   `Rig::build`, not the brain. Scale is read from the Oven by `SpeciesId`; I borrowed
   `RIDGEBACK` (size 1). A real species needs its id, `COUNT`, tuned.rs, baked.rs.

## Does it read as the page's animal? Honestly: partly
Proportions are right to the metre (see `lakestilts_pair.png`): a tall thin-legged
egg-bodied bird with a long neck and spike beak, and a young with a short, fat look.
But it is a stack of rectangles: the egg is three boxes, the S-neck a stepped column,
wings fold flat and are barely visible in the side view, the legs are slabs. It reads
"stilt bird, stiff"; the walk frames show a convincing leg cycle; the drink frames
(`lakestilts_adult_drink.png`) read as a heron bending to the water. It would only
look like the animal through the grown-body pass (`game/grown.rs`), which I did not try.
No in-game picture: a species not in the registry cannot be shown in the game without
registering it (the cheap route would be to register it as a dev species, which was
ruled out). The drawn boxes are what the game's default draws.

## Cost
- Per frame, walker + pose + `Rig::build` (18 or 9 bones), test profile: adult
  1.9-3.4 us, young 1.3-2.4 us (noisy, shared machine); one `advance` budget is 347 us.
  Zero heap allocation (asserted). Fixed point throughout; no floats in the data.
- Snapshot: 20 B walker per body if it were a free-standing walker; unregistered, 0 B
  in `World`. `Pose` 496 B and `Rig` 2008 B are stack values. A real `Monster` slot is
  216 B and `World` has 432 B spare.
- Build time: `sim` lib untouched; the test file adds one test binary, about 15 s to
  compile incrementally. No src change, so no lib build change.

## What this proves and does not
Proves: a body that matches the page's measurements, with a gait that plants feet
(mean slip 0.001 m/frame at 0.022 walked; peak one-frame spike at lift-off about the
walking step), is a day-scale job when the rules are known. Does not: baked clips
(the `crates/anim` authored recipes, 700-1,000 lines per species per machinery.md),
registry/knobs/tuned/baked, hunter plan, look, any fight or brain. The gait here is
procedural and per-body parameters (stride, swing, lift, fold, dip) are 10 numbers; they
would be Oven knobs in `src/`.

## Estimate for the next hand-built body
Known path, a similar biped/quadruped, body only, to this standard:
about 3-5 worker-hours (tables 1, gait tuned to planted feet 1-2, drawing/fix loop 1,
test 0.5), plus 2-3 for the young. Add 6-10 for baked clips and the registry/knob/
bake/look steps machinery.md lists, and the fight, plan and brain are separate. The
generic pieces (`Gait`, `pose`, `Walker`, the dump, the tests) are reusable, which is
the cut worth taking: a second species would be mostly tables.

## Verdict
1. A page-true body (heights, young as its own kind) is cheap by hand: about an hour.
2. The painful parts were gait geometry (fold, bend, hermite), not the tables.
3. Boxes read stiff; the drawn result is "a stilt bird", not yet "the Lakestilts".
4. Unregistered species cannot run in the sim's `Monster`; real cost starts at registry.
5. Frame and snapshot cost is negligible (about 2 us, 0 allocations, 0 B in `World`).
6. Next body 3-5 h body-only; add 8-13 h to be a runnable registered species.
