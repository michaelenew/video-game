# Rig lead -- status (2026-12-07)
- Done: `crates/play` per decision 0002 -- every input through `hunt::hand::Governor` (tapes pass `hunt --bin hand`), `eye` (quick-eye PNG), `start hunt <species> <arena> [class]`, `watch Ns every ks`, `woke:`/`error` lines, sight-only replies (reviewed: no leaks of off-screen bodies). `scripts/play.sh`; how-to `docs/world/playbook/tools/play.md`. Offered to the coordinator at aa3ebb05.
- Costs: 7.3-10k frames/s in a fight; `obs` <0.02 ms; `eye` 320x180 ~3 ms arena, 3-5 ms valley; 0 allocations in World/Governor/Hunter per frame. Full suite 17 min, clippy 2.7 min on this 4-core box.
- Also on branch: `hunt::hand` audit + Governor; `crates/eye`; blind-tester harness `rig/` (decision 0001), never run yet.
- Half-done: skilled governed hands (`rig-wip/skilled-hands.patch`; governed hunters win 1/12 vs 5/12).
- Next steps (not started): blind-tester first run in a fresh session; measurements of the real picture; the exam and ladder; valley/map scenario when the second map exists.

## Needs from other seats
- Engine: is `aim::in_view` blind to land relief? From the Underfall Lip, looking level, the play tool lists the herd 330 m off as in view, but the real picture shows no basin (the Lip's edge hides it below 6.5 deg down).
- Engine: `V3::flat_len` saturates at ~181 m (16.16 square overflows); the play tool hit it on the Underfall (herd 330 m off read 181). Any sim code measuring past 181 m is wrong. Play now uses its own `flat_gap`.
- Coordinator: decision numbers clash across seats (two 0001s, two 0002s); a per-seat prefix or one counter on the line?
