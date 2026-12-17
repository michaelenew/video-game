# Rig lead -- status (2026-12-17)
- Offered (2026-12-16): line 39669856 (creatures 3f39a474, Underfall 9b28f7a1, SlopeRound on) merged clean; rig tests green (play, eye, hunt, rig scripts); one unused import fixed.
- Calibration 1 (docs/world/playtests/2026-12-12_calibration_sight_1.md): not passed; picture moved a tester to the pillars, scene words named the falls. Calibration 2 (docs/world/playtests/2026-12-15_calibration_sight_2.md): waterfall wanted 5/6, going up 6/6, columns 0/6; accepted by the coordinator for lure trials on the falls, going up and near the start.

## Now (2026-12-17, coordinator: steer, 1 Sonnet + 1 Haiku)
Line cfbc23a4 merged. Six faults from the last dozen blind walks, in the coordinator's order:
1. `do attack` at a small creature tilts the camera to the floor -- rig's look or `aim::look_onto`? (if aim/camera: report, do not patch);
2. `goto` says a place is not walkable only after a long walk, and steers into the hunter -- must say early;
3. `take` fails on loot listed at 0-2 m after a death;
4. creatures labelled, landmarks not -- label both or neither;
5. `do retreat` done in 0 frames;
6. a rebuild mid-walk voids the walk -- pin the binary per walk.
Sonnet worker on 1-4 (branch rig/faults-a, running). 5-6 done and merged (rig/faults-b): retreat backs off at least 1 s before its 14 m stop; a walk runs a pinned copy of the binary, a new build is taken only at `start` or `restart`. Light gate:
`cargo test --release -p play -p eye -p manual` + rig python tests. Then offer one head.

**Still to come (only when the coordinator says):** blind walks run as the Novice. The class-movement job is the
engine lead's (below).

## Handed to the engine lead (kept for reference)
The owner, 2026-12-15 (plan §2g):
One job, two halves, ahead of everything else.

**A. Class movement for blind testers.** "There is a way back to the start. The fact the agents can't find it means
they are bad at the characters. They need to be able to use class abilities to make up extra height." Going up is
jumping and dashing, never a slow climb. A tester must be able, and inclined, to use its class's own movement: held
jumps, wall-jumps, dashes, each mover's mobility ability, chained, aimed at a ledge it can see.
- verbs that make a jump or dash toward a seen point one command (through the Governor, as every input is);
- after a failed jump, the tool says how short it fell (height and distance to the ledge it was aimed at);
- at `start`, the class's movement listed as "how your class gets up things" (from the kit, per class);
- tester body text (`rig/blind-playtester.body.md`, regenerate with `make-testers.py`): "your class has ways up;
  try them before deciding a wall is the end".
No route solved, nothing named, no lure or place pointed at.

**B. goto wording.** "goto needs to be considerate that not everywhere may be reachable by just walking." Make goto
(and approach/auto, which share its planner) say what it found, never "no way": how far it got, where it stopped
(x,z), what is in the way (a face N m high and its steepness, water and its depth, a gap N m wide, a drop N m), and
that this is the limit of the planner (walks, run-up hops, step-offs) -- not of the class, which can wall-jump, dash
and more (point to half A's verbs). Tests on the wording: no reply says "no way"/"no path"/"unreachable"; a stop names
the obstacle with its size; the planner's limit is stated.

**Pass mark.** From `underfall_walk`, most blind testers, unprompted, get back up to the starting ledge by the way that
exists, on at least three movers; Haiku and Sonnet reported separately. Until then a walk report's "could not get up"
is not evidence about the world (say so on every report until passed).

## Needs from other seats
- Look + Underfall (and the owner): why no tester wanted the columns (docs/world/playtests/2026-12-15_columns_question.md): mostly the PLACE -- bare 140 m rock cones, nothing at the foot, no way up, a ~70 deg face in water; then the words (merged into one "long low mass" with roof and cliffs; the rig will split shapes that touch the roof); then the picture (adequate, but they read as pedestals: they narrow upward and the fog cuts their join with the lid, which is the same grey). Not compared with the real game's frame yet.
- Look + engine: the first view streams in over ~170 render frames (~37 s here, ~3 s at 60 fps); a shot or a first impression at a sim frame is incomplete. Fix: build the whole first view before frame 1, or a shot rig that waits for stream idle rather than wall seconds.
- Creature + Look leads: the Brackenmaw's stalk does not read on screen. Only skull/neck drop (skull 0.3 m vs 1.2 m); shoulders 1.3, plates 1.6, fan 2.1 m stay; it moves ~1.4 m in f17-f544 and holds still ~360 frames. At 95 m a few red pixels; at 15-38 m a low red sprawl, the same silhouette frozen or creeping (quick-eye pictures, not the game renderer; play obs now says what the body does).
- Engine: is `aim::in_view` blind to land relief? From the Underfall Lip, looking level, the play tool lists the herd 330 m off as in view, but the real picture shows no basin (the Lip's edge hides it below 6.5 deg down).
- Engine: `V3::flat_len` saturates at ~181 m (16.16 square overflows); the play tool hit it on the Underfall (herd 330 m off read 181). Any sim code measuring past 181 m is wrong. Play now uses its own `flat_gap`.
- Coordinator: decision numbers clash across seats (two 0001s, two 0002s); a per-seat prefix or one counter on the line?
- Engine: expose the renderer's "is this record a body yet" rule and a read-only list of Meadow bodies in World coordinates (placed on the ground, with velocity). Today `crates/game/src/sighted.rs::meadow_herds` holds the rule privately (MID; PROMOTING until due; DEMOTING once due) and `eye::distant` copies it line for line, with `Meadow::drawn` for the place. One `Meadow::records(&World) -> iterator` in sim would make it one source, not two that must be kept equal.
- Engine: `Ledger::meadow()` is blank until the first frame is confirmed (training: "the first frame kept is the one after the start"), so a tester's first look at `start` sees no herd. Play uses `Meadow::open(&world)` for that one frame; a ledger that opened its Meadow at `begin` in training too would do it for everyone.
- Engine: nothing of a record's hp or mood is exposed (only step velocity), so `obs` says `far (walking)` / `far (standing)` and no hp. If the Lakestilts' head-up/head-down/bolting should show at range, the record needs a bit for it.

