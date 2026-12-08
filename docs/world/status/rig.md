# Rig lead -- status (2026-12-08)
- Offered at 01e24c0a (= line c3d510a9 + Underfall 7b141e2 + rig): goto hops onto steps up on the rock ledges (planner fault, fixed); seen/fall tests read the world, not the layout; approach/auto/attack keep to goto's drop limits (13 m / 120 hp), say why they stall, go to a lost target's last-seen place; a seen-before body no longer wakes every intent. Gate green.
- Ground findings sent to the Underfall lead (straight walk off the spur: 25 m face, -651; a 16 m only-walk-down at (17.7,64.2); the route faces away from the kill at f600-614).
- Next: walk 7 once the creature lead's witnessed take lands; the 680 m herd reading; `do attack` uses the class's reach and keeps the look on the target; the exam and ladder.

## Needs from other seats
- Creature + Look leads: the Brackenmaw's stalk does not read on screen. Only skull/neck drop (skull 0.3 m vs 1.2 m); shoulders 1.3, plates 1.6, fan 2.1 m stay; it moves ~1.4 m in f17-f544 and holds still ~360 frames. At 95 m a few red pixels; at 15-38 m a low red sprawl, the same silhouette frozen or creeping (quick-eye pictures, not the game renderer; play obs now says what the body does).
- Engine: is `aim::in_view` blind to land relief? From the Underfall Lip, looking level, the play tool lists the herd 330 m off as in view, but the real picture shows no basin (the Lip's edge hides it below 6.5 deg down).
- Engine: `V3::flat_len` saturates at ~181 m (16.16 square overflows); the play tool hit it on the Underfall (herd 330 m off read 181). Any sim code measuring past 181 m is wrong. Play now uses its own `flat_gap`.
- Coordinator: decision numbers clash across seats (two 0001s, two 0002s); a per-seat prefix or one counter on the line?
- Engine: expose the renderer's "is this record a body yet" rule and a read-only list of Meadow bodies in World coordinates (placed on the ground, with velocity). Today `crates/game/src/sighted.rs::meadow_herds` holds the rule privately (MID; PROMOTING until due; DEMOTING once due) and `eye::distant` copies it line for line, with `Meadow::drawn` for the place. One `Meadow::records(&World) -> iterator` in sim would make it one source, not two that must be kept equal.
- Engine: `Ledger::meadow()` is blank until the first frame is confirmed (training: "the first frame kept is the one after the start"), so a tester's first look at `start` sees no herd. Play uses `Meadow::open(&world)` for that one frame; a ledger that opened its Meadow at `begin` in training too would do it for everyone.
- Engine: nothing of a record's hp or mood is exposed (only step velocity), so `obs` says `far (walking)` / `far (standing)` and no hp. If the Lakestilts' head-up/head-down/bolting should show at range, the record needs a bit for it.

