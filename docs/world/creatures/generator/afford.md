# How many small creatures can a frame afford?

Measured 2026-12-17 on `afford` (from `claude/world-creatures` 591c9d88), `--release`, one 4-core Linux box, thread CPU
time (`CLOCK_THREAD_CPUTIME_ID`, as `crates/sim/tests/budget.rs` does), alternating runs (every count once per round,
9-11 rounds, 600 frames a run), **medians**. Run-to-run spread is about +-15 %; read the shape, not the last digit.

## The answer

- **Today, as built: about 70 bodies fit a quarter of the advance budget and about 130 fit all of it; the snapshot
  holds 86.** (Budget: 348 us, one `advance` = 1/48 of 16.7 ms.) On this head the World is 23,296 B against the 26,624 B
  cap (headroom 3,328 B), and a body costs 61 B of it. If the line's World is the 26,400 B the status notes quote
  (headroom 224 B), **the snapshot binds first, at 35 bodies**; the cap, not the clock, is the wall.
- **The time is not linear, and the reason is one function.** Cost per advance is about `0.44 us x N + 0.014 us x N^2`.
  The quadratic is `pack::keep_apart`, which tests every pair of slots: with it switched off (a throwaway experiment,
  reverted) the cost is a flat **0.43-0.45 us per body out to 256**. A grid or a sort in `keep_apart` makes bodies
  linear: 100 us buys 227, a third of the budget buys ~400, all of it ~750.
- **A slimmer record moves the byte wall, not the time wall.** At 16 B a body the same bytes hold 125 (224 B headroom) to
  307 (3,328 B headroom); at 24 B, 85 to 209. Then time binds first (~130 as is, ~750 with a grid), and the view's.
- **"A swarm as one body" is the cheap way to teem**: one record (61 B today, 16 B slim) and ~0.5 us of sim, drawn as
  N shapes at ~0.07 us each on the CPU (the far-herd shape's measured cost), so 256 drawn gnats is ~1 slot and ~18 us of
  view, against 256 real bodies at ~1.1 ms of sim and 15.6 KB. What it gives up is in the last section.
- **The Meadow's far records are nearly free**: 9 ns a record per confirmed frame, 32 B each, outside the snapshot.
  They are limited by `MAX_ANIMALS` (64) and by promotion (one near pack, 32 slots), not by cost.

## 1. Sim cost per body per advance

`crates/sim/tests/afford.rs`, `what_a_small_body_costs_an_advance` (`#[ignore]`; command in its header). One idle
Champion, health topped up each frame, the other seat dead; N bodies of the commonest kind on a ring 4 m or 30 m from
the fighter (or a 6 m grid), pack mustered, the `World::hunt_of`/`hunt_in` scene of the species (gnawers and gnats in
the default arena, the lakestilt herd on the Hornback's meadow). **N = 0 is the same scene with the pack and no
bodies**, so a delta is the bodies only. Above 32 the cap in `critter.rs` was raised to 256 for the measurement and put
back; that build's N = 0 is 5 us dearer (`keep_apart` still walks the empty slots), so the two tables below have
different baselines.

As built (`MAX_CRITTERS` 32), ring 4 m, us per advance over N = 0:

| bodies | gnawers | gnats | lakestilts |
| --- | --- | --- | --- |
| 0 (base) | 13.1 | 9.9 | 12.3 |
| 8 | +1.2 | +3.1 | +1.6 |
| 16 | +9.2 | +7.9 | +8.2 |
| 24 | +16.5 | +14.5 | +16.5 |
| 32 | +27.6 | +23.5 | +26.1 |

With the cap raised, ring 30 m (4 m ring, 6 m grid within about 10 %), us over N = 0, and us per body:

| bodies | gnawers | gnats | lakestilts | per body (mean) |
| --- | --- | --- | --- | --- |
| 8 | +2.1 | +4.6 | +2.1 | 0.4 |
| 16 | +12.5 | +11.6 | +15.5 | 0.8 |
| 32 | +32.3 | +29.1 | +38.0 | 1.0 |
| 64 | +85.7 | +84.7 | +104.0 | 1.4 |
| 128 | +354.7 | +287.2 | +345.5 | 2.5 |
| 256 | +1,082 | +1,082 | +1,108 | 4.2 |

The three kinds cost the same within noise, so the kind is not the question; the count is. Bodies are 8-11 % of the
budget at today's 32 (the worst class in a hunt is ~50 us on its own; the base here is the fighter and the place).
`keep_apart` off (gnats, ring 30 m, 256-slot build): +3.2, +7.3, +10.7, +14.2, +27.9, +54.8, +111.9 us at 8, 16, 24,
32, 64, 128, 256 bodies: 0.44 us each, flat. The positions did not matter (ring, grid, spread or piled): the cost is
the pair scan, not the shoving.

What the fit gives (`delta = 0.44 N + 0.014 N^2` us, matches the table to ~10 %), bodies that fit:

| share of the 348 us advance (less a ~15 us base) | as built | `keep_apart` linear (0.44 N) |
| --- | --- | --- |
| 25 % (87 us) | ~63 | ~200 |
| 100 us | ~70 | ~227 |
| 50 % (174 us) | ~97 | ~395 |
| 100 % (333 us over base) | ~138 | ~750 |

One fighter was near them. A pack's attack machinery (tokens, ring places) is per fighter, so eight seated fighters
are heavier than this; and the idle fighter being hit is the active case (bodies attack), not the quiet one.

### The Meadow's far records

`what_a_far_record_costs_a_confirmed_frame`: the Underfall, three herds, thirty records, nobody near, the table
truncated to 0/10/20/30 records. `Meadow::keep` costs **285 ns with none, 383 / 476 / 532 ns at 10 / 20 / 30: about
9 ns a record**, per *confirmed* frame, not per advance, and not on the rollback path. At the 64-record limit it is
under 1 us. Memory is `Record` 32 B outside the snapshot (the whole `Meadow` is 2,176 B), the checkpoint a late joiner
needs is about 24 B a record (decision 0007: ~6.2 KB at 256), and the snapshot holds 16 B (`Link`) whatever the count.

## 2. View cost per small body

`crates/view/tests/afford.rs`, `what_a_wader_costs_to_pose`. `view` is where a body is posed; the Bevy side (a transform,
a mesh, the GPU) is `game` and was **not** measured (no GPU run here). What `view` costs per Lakestilt:

| what | per body | 256 bodies |
| --- | --- | --- |
| near, skinned: `cue` + `pose` + `Rig::build` | 2.0-2.2 us | 0.54 ms |
| far shape: `cue` + `far` | 0.055-0.08 us | 19 us |

The view budget is 1/8 of a frame, 2,083 us, against ~50 us for the fighters: the pose work alone would allow ~900
near bodies, so for a wader the view's CPU pose is not the wall; the skinned draw is, and that is unmeasured. For the
small bodies of every other pack `game::critters` spawns **ten mesh entities a slot for each of 32 slots in 4 pools
(1,280 entities) once, and `place` walks all of them every frame**, live or not: a fixed cost that does not shrink
with fewer bodies and grows with the cap (the cap at 256 would be ten thousand entities). That is where a real
frame-time measurement (`--profile`, with Xvfb and lavapipe from `setup-tools.sh shot`) is owed; the number to
beat is `place`'s cost per entity times 10 N.

## 3. Snapshot bytes per body, and the headroom

`what_a_body_weighs` (same file). World this head: **23,296 B**, cap `SNAPSHOT_CAP` 26,624 B, headroom 3,328 B.
(The status notes quote 26,400 B; this checkout's effects pool is 96, not 128, and its own `world_bytes` table sums to
23,296. If the line you are working on is 26,400, use the second column.)

| body | bytes | notes |
| --- | --- | --- |
| `Critter` | 60 | pos 12, vel 12, `seared` 8, `swung`, `perch` 6, `mount`, `health`, `timer`, `clock`, 8 one-byte fields |
| marginal body in the World | **61** | raising `MAX_CRITTERS` 32 -> 64 grew the World by 1,952 B: 60 + 1.1 (a bit in each of nine `CritterSet`s) |
| `Critters` (32) | 1,924 | what the snapshot holds today |
| `Pack` | 460 | once; does not grow with bodies |
| pack member | 0 | a member is a Critter; the pack's own state is the memo |
| Meadow `Record` | 32 | outside the snapshot |
| `meadow::Link` | 16 | in the snapshot, whatever the count |

Total bodies the snapshot holds = (1,924 + headroom) / bytes per body. (The 1,924 is what the 32 slots already take.)

| record | headroom 3,328 B (this head) | headroom 224 B (status notes) |
| --- | --- | --- |
| today, 61 B | **86** | **35** |
| 24 B (+1.1) | 209 | 85 |
| 16 B (+1.1) | 307 | 125 |

What the smallest honest record holds: **16 B** is feet x and z as i32 centimetres (8), yaw u16, timer u16, and four
bytes of state, health, kind, clock (y comes from `ground_under`, velocity from the last two frames); **24 B** adds a
y i16, a velocity pair, flags and a target, which is what a body that attacks and is knocked about needs. That is the
Meadow's `Record` with the `px`/`pz` and the report tape taken off (32 B today). Today's 60 B is the hit-and-run
machinery: eight `seared` bytes and a `swung` mask per body so a swing or a blade cuts each body once. A slim record
means those move out to the pack, per fighter, per swing, which is a rewrite of the hit pass, not a repack.

## 4. Which limit binds first

| | bodies in the world | what stops it |
| --- | --- | --- |
| now (this head) | 32 slots by constant; 86 by bytes; ~70-130 by time | the **constant**, then **bytes (86)** and the **time (~70 at a quarter of the advance, ~130 at all of it)** are close together |
| now, if the World is 26,400 B | 35 | **bytes**, at once |
| slim 16 B record, same time | 125-307 by bytes; ~138 by time | **time**, `keep_apart`'s square |
| slim record and a linear `keep_apart` | 125-307 by bytes; ~750 by time | **bytes**, then the skinned draw |
| a swarm as one body | 1 slot and 61 B for any N | the drawing: ~0.07 us a drawn animal on the CPU, plus the GPU |
| the Meadow | 64 records, 32 B each outside the snapshot | `MAX_ANIMALS`, then **one near pack at a time** (promotion) |

So the cap on the snapshot is the wall for real bodies, `keep_apart` is the first thing to fix if the cap moves, and
neither is the wall for **seen** animals: the Meadow and a swarm record are what teeming is made of; real bodies are
for the ones a fighter can touch. A place that teems for the eye wants hundreds drawn from tens of records; a place that
teems for the fight wants the 32 it has, and a grid in `keep_apart` for the day that is not enough.

## 5. A swarm as one body

One `Critter` (or one Meadow-style record: centre, heading, state, timer, a count) drawn as N shapes, each placed by a
pure function of (record, frame, index): a sway and a wander round the centre, so it is a function of the snapshot and
rolls back like the far herds do. Costs, from the measurements above:

| | per swarm | per drawn animal |
| --- | --- | --- |
| snapshot | 61 B (a Critter) or 16 B (a slim record) | 0 |
| sim | ~0.5 us | 0 |
| `view`, CPU | | ~0.07 us (the far shape's cue and pose) |
| 256 drawn | 1 slot, 61 B, ~0.5 us sim, ~18 us view | against 15.6 KB and ~1.1 ms for 256 real bodies |

What it gives up: no animal in it can be hit alone (a swarm is one box with one health, or a swarm that thins as it is
cut, a count), none can flee or fight on its own, and it cannot stand on a ledge a body would not. Gnats, flies, a
shoal, a flock overhead and a crowd of mice underfoot are what a swarm is honest for. A fighter's swing killing one
rabbit of a warren is a body.

## How to reproduce

```
cargo test --release -p sim  --test afford -- --ignored --nocapture --test-threads=1
cargo test --release -p view --test afford -- --ignored --nocapture
cargo test --release -p sim  --test world_bytes -- --nocapture
```

Past 32 bodies: set `MAX_CRITTERS` in `crates/sim/src/critter.rs` to 256 for the run and put it back. The
`keep_apart` experiment is a `return` at the top of `pack::keep_apart`, also put back. Neither is committed. The
tests assert nothing about a clock; `budget.rs` is that guard, and none of it was changed.
