# Rig lead -- status (PARKED 2026-12-06)
- Done, on this branch, tested only by each worker: `crates/play` (protocol A, decision 0002 base), `hunt::hand` tape audit, `hunt::hand::Governor` (governed hunters win 1/12 vs 5/12), `crates/eye` quick eye (4-20 ms), blind-tester harness `rig/` + `.claude/agents/blind-playtester.md` (decision 0001). Not reviewed, no full-workspace fmt/clippy/test run since merging.
- Half-done: merged play tool per 0002 (governor on all inputs, eye cmd, map/hunt/watch scenarios) -- barely started, `rig-wip/play-merged-uncommitted.patch`; skilled governed hands -- `rig-wip/skilled-hands.patch`; protocol B's code for parts to take -- `rig-wip/play-b-vs-a.patch`.
- Not done: measurements (worker died at the limit; nothing written). Blind-tester agent never run: needs a session started after `.claude/agents/` exists.
- Next small step: `cargo test --workspace` on this branch; then 0002 changes in `crates/play` (woke line, governor on every input, `start map`, `watch`).
- Needs: nothing from other seats yet. ALSA session hook did real work here; keep it.
- 2026-12-07 woken (PACE): checks running on this branch, then finish `crates/play` (governor, eye, hunt+watch), review, offer.

## Needs from other seats
- Coordinator: decision numbers clash across seats (two 0001s, two 0002s); a per-seat prefix or one counter on the line?
