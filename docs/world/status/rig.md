# Rig lead -- status (2026-12-08)
- Bundle built at ae4d7d40: line f40e531e + creatures 48fc3a0c + engine 6abde8f2 + Underfall 97df386 + rig 4d831f2c (play/eye tests true of the hunted herd; far animals show hp/mood; one flat distance).
- Walk 5 (playtests/2026-12-08_underfall_blind_5.md): nobody saw the kill -- it fell inside long intents and nothing wakes a player for creature-on-creature events (rig fault, first next); the Brackenmaw became the goal; 3 of 3 would go on.
- Gate: fmt OK, clippy no new warnings, versus-check PASS, play/eye/hunt green; sim test brackenmaw.rs it_works_its_loop_and_keeps_to_the_shore_with_nobody_near FAILS on the stack ("frame 3519: in the water", tests/brackenmaw.rs:197) -- not rig code; sent to the coordinator.
- Next (rig): wake on creature events in view + events seen during an intent; fall warning for attack/auto/approach; the "-1 from nowhere"; died vs left; approach to last-seen.

## Needs from other seats
- Creature + Look leads: the Brackenmaw's stalk does not read on screen. Only skull/neck drop (skull 0.3 m vs 1.2 m); shoulders 1.3, plates 1.6, fan 2.1 m stay; it moves ~1.4 m in f17-f544 and holds still ~360 frames. At 95 m a few red pixels; at 15-38 m a low red sprawl, the same silhouette frozen or creeping (quick-eye pictures, not the game renderer; play obs now says what the body does).
- Engine: is `aim::in_view` blind to land relief? From the Underfall Lip, looking level, the play tool lists the herd 330 m off as in view, but the real picture shows no basin (the Lip's edge hides it below 6.5 deg down).
- Engine: `V3::flat_len` saturates at ~181 m (16.16 square overflows); the play tool hit it on the Underfall (herd 330 m off read 181). Any sim code measuring past 181 m is wrong. Play now uses its own `flat_gap`.
- Coordinator: decision numbers clash across seats (two 0001s, two 0002s); a per-seat prefix or one counter on the line?
- Engine: expose the renderer's "is this record a body yet" rule and a read-only list of Meadow bodies in World coordinates (placed on the ground, with velocity). Today `crates/game/src/sighted.rs::meadow_herds` holds the rule privately (MID; PROMOTING until due; DEMOTING once due) and `eye::distant` copies it line for line, with `Meadow::drawn` for the place. One `Meadow::records(&World) -> iterator` in sim would make it one source, not two that must be kept equal.
- Engine: `Ledger::meadow()` is blank until the first frame is confirmed (training: "the first frame kept is the one after the start"), so a tester's first look at `start` sees no herd. Play uses `Meadow::open(&world)` for that one frame; a ledger that opened its Meadow at `begin` in training too would do it for everyone.
- Engine: nothing of a record's hp or mood is exposed (only step velocity), so `obs` says `far (walking)` / `far (standing)` and no hp. If the Lakestilts' head-up/head-down/bolting should show at range, the record needs a bit for it.

