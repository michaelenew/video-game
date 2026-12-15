# Rig lead -- status (2026-12-15)
- Offered at 3ee701ae: line a99d8b10 + Underfall f2daaf8 merged; play reads only `sim::underfall::lures::cues()` (empty now; side channel only); lure leak fix; Underfall sessions go on after a kill or a death (the game's own rule: wake at your last cairn); `look round` in every mode; Dual mage's own burn named; `--sight both` (picture + scene words) the default in all slots.
- Calibration 1 (docs/world/playtests/2026-12-12_calibration_sight_1.md): not passed; picture moved a tester to the pillars, scene words named the falls. Calibration 2 (both sights together, six walks) is next; the first attempt died at the usage limit before any walk.

## Next worker job (when a slot is given) -- the owner, 2026-12-15
"Goto needs to be considerate that not everywhere may be reachable by just walking." Five of six calibration walks
ended at `goto` "stuck"/"no way on from here" and testers read it as the world refusing. Make goto (and approach/auto,
which share its planner) say what it found, never "no way": how far it got, where it stopped (x,z), what is in the way
(a face N m high and its steepness, water and its depth, a gap N m wide, a drop N m), and that this is the limit of
what goto's planner tried (walks, run-up hops and step-offs it rehearsed) -- not of what the class can do (it does not
try wall-jumps, climbs, swims, updrafts or riding moving ground). Do not solve the route for the tester, name a lure or
point at a way. Tests on the wording (like the no-"lure" tests): no reply says "no way"/"no path"/"unreachable"; a stop
names the obstacle with its size; the planner's limit is stated.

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

