# Rig lead -- status (2026-12-12)
- 4724356e: lure lines LEAKED into testers' replies in round 1 (my fault; testers quoted the cue ids). Now: lure lines go only to a side file (`--lure-log`) and the slot run log; the `lure` wake is removed; play-mcp strips any lure line from replies. Round 1's sightings stand (the game's in_view), its choices and quotes do not.
- Walk length enforced from outside: every reply ends `[session time m:ss -- the session runs at least 10:00]`; rig/walk-status.py says whether a run met it and the neutral resume message; the runner resumes the same tester up to 5 times.
- Earlier today: audit slot fix, `start underfall_walk`, walk-report, per-run logs, relaunch on rebuild.

## Needs from other seats
- Look + engine: the first view streams in over ~170 render frames (~37 s here, ~3 s at 60 fps); a shot or a first impression at a sim frame is incomplete. Fix: build the whole first view before frame 1, or a shot rig that waits for stream idle rather than wall seconds.
- Creature + Look leads: the Brackenmaw's stalk does not read on screen. Only skull/neck drop (skull 0.3 m vs 1.2 m); shoulders 1.3, plates 1.6, fan 2.1 m stay; it moves ~1.4 m in f17-f544 and holds still ~360 frames. At 95 m a few red pixels; at 15-38 m a low red sprawl, the same silhouette frozen or creeping (quick-eye pictures, not the game renderer; play obs now says what the body does).
- Engine: is `aim::in_view` blind to land relief? From the Underfall Lip, looking level, the play tool lists the herd 330 m off as in view, but the real picture shows no basin (the Lip's edge hides it below 6.5 deg down).
- Engine: `V3::flat_len` saturates at ~181 m (16.16 square overflows); the play tool hit it on the Underfall (herd 330 m off read 181). Any sim code measuring past 181 m is wrong. Play now uses its own `flat_gap`.
- Coordinator: decision numbers clash across seats (two 0001s, two 0002s); a per-seat prefix or one counter on the line?
- Engine: expose the renderer's "is this record a body yet" rule and a read-only list of Meadow bodies in World coordinates (placed on the ground, with velocity). Today `crates/game/src/sighted.rs::meadow_herds` holds the rule privately (MID; PROMOTING until due; DEMOTING once due) and `eye::distant` copies it line for line, with `Meadow::drawn` for the place. One `Meadow::records(&World) -> iterator` in sim would make it one source, not two that must be kept equal.
- Engine: `Ledger::meadow()` is blank until the first frame is confirmed (training: "the first frame kept is the one after the start"), so a tester's first look at `start` sees no herd. Play uses `Meadow::open(&world)` for that one frame; a ledger that opened its Meadow at `begin` in training too would do it for everyone.
- Engine: nothing of a record's hp or mood is exposed (only step velocity), so `obs` says `far (walking)` / `far (standing)` and no hp. If the Lakestilts' head-up/head-down/bolting should show at range, the record needs a bit for it.

