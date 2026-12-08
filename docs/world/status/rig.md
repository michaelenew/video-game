# Rig lead -- status (2026-12-08)
- Done: blind play from any lead's session (slots play1-3, `blind-playtester-1..3`, audit script); play/eye see Meadow animals continuously across the tier line (same source as the renderer, ids kept); `goto` is a search over rehearsed landings (fold-backs). Offered at f34e7e44.
- Walks: docs/world/playtests/ -- walk 1 void; walk 2 and 3 reached the herd and fought; every tester asks for a goal; no tester has used `eye`.
- Next (rig, from walk 3): a crowd's arrivals wake once; score's "landed" wrong in herd fights; the 650-690 m reading after a fall; `do <move> <target>`; a run summary on the woke line; Q1's questions at pauses; the exam and ladder; skilled governed hands.
- Costs: fight 7-10k frames/s; obs 0.06 ms with herds; eye ~3 ms; goto plan ~0.65 s; real picture ~40 s a look.

## Needs from other seats
- Engine: is `aim::in_view` blind to land relief? From the Underfall Lip, looking level, the play tool lists the herd 330 m off as in view, but the real picture shows no basin (the Lip's edge hides it below 6.5 deg down).
- Engine: `V3::flat_len` saturates at ~181 m (16.16 square overflows); the play tool hit it on the Underfall (herd 330 m off read 181). Any sim code measuring past 181 m is wrong. Play now uses its own `flat_gap`.
- Coordinator: decision numbers clash across seats (two 0001s, two 0002s); a per-seat prefix or one counter on the line?
- Engine: expose the renderer's "is this record a body yet" rule and a read-only list of Meadow bodies in World coordinates (placed on the ground, with velocity). Today `crates/game/src/sighted.rs::meadow_herds` holds the rule privately (MID; PROMOTING until due; DEMOTING once due) and `eye::distant` copies it line for line, with `Meadow::drawn` for the place. One `Meadow::records(&World) -> iterator` in sim would make it one source, not two that must be kept equal.
- Engine: `Ledger::meadow()` is blank until the first frame is confirmed (training: "the first frame kept is the one after the start"), so a tester's first look at `start` sees no herd. Play uses `Meadow::open(&world)` for that one frame; a ledger that opened its Meadow at `begin` in training too would do it for everyone.
- Engine: nothing of a record's hp or mood is exposed (only step velocity), so `obs` says `far (walking)` / `far (standing)` and no hp. If the Lakestilts' head-up/head-down/bolting should show at range, the record needs a bit for it.

