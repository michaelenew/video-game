# Rig lead -- status (2026-12-08)
- Offered at 9a0b99a9: the creature slice (1a72214d) merged with the rig's goto fix (a goto cut short by a wake carries on with its rehearsed way; the Brackenmaw's wakes had stranded the Elementalist mid-jump).
- Walk 4 (docs/world/playtests/2026-12-08_underfall_blind_4.md): the herd answers and the Brackenmaw is fought; first plain "Yes" to going on; nobody saw the take (testers stop at f1300-3900).
- Next (rig): attack/auto walk off lethal drops; hit source "from nowhere"; look pitched down after attack; `do attack` uses the class's reach; score's "landed"; kill/lost-sight lines; crowd `new` wakes for every intent; offer `eye` at arrival; Q1 at pauses; the exam and ladder.

## Needs from other seats
- Engine: is `aim::in_view` blind to land relief? From the Underfall Lip, looking level, the play tool lists the herd 330 m off as in view, but the real picture shows no basin (the Lip's edge hides it below 6.5 deg down).
- Engine: `V3::flat_len` saturates at ~181 m (16.16 square overflows); the play tool hit it on the Underfall (herd 330 m off read 181). Any sim code measuring past 181 m is wrong. Play now uses its own `flat_gap`.
- Coordinator: decision numbers clash across seats (two 0001s, two 0002s); a per-seat prefix or one counter on the line?
- Engine: expose the renderer's "is this record a body yet" rule and a read-only list of Meadow bodies in World coordinates (placed on the ground, with velocity). Today `crates/game/src/sighted.rs::meadow_herds` holds the rule privately (MID; PROMOTING until due; DEMOTING once due) and `eye::distant` copies it line for line, with `Meadow::drawn` for the place. One `Meadow::records(&World) -> iterator` in sim would make it one source, not two that must be kept equal.
- Engine: `Ledger::meadow()` is blank until the first frame is confirmed (training: "the first frame kept is the one after the start"), so a tester's first look at `start` sees no herd. Play uses `Meadow::open(&world)` for that one frame; a ledger that opened its Meadow at `begin` in training too would do it for everyone.
- Engine: nothing of a record's hp or mood is exposed (only step velocity), so `obs` says `far (walking)` / `far (standing)` and no hp. If the Lakestilts' head-up/head-down/bolting should show at range, the record needs a bit for it.

