# Engine lead -- status (2026-12-07)

- Done: `scripts/versus-check.sh` (51 tests, green; 8m18s cold, 30s warm); build budget `docs/world/budgets/build.md`;
  species COUNT 14->17 stopgap (0003 revised); 0002. Offered to the coordinator at 71e53b1+.
- Checked at 71e53b1: fmt clean; clippy warnings only, none that block (two seen, in pair.rs and beast.rs, which this change did not touch; the rest not read); cargo test --workspace --no-fail-fast, 203 binaries, 0 failed.
- Frame budget finding: `docs/world/budgets/frame.md` -- the flaky test is the machine, but a valley chase is 190-250 µs of 347 (1.4-1.8x headroom). Many lives must pay for itself.
- Underfall as its own map (b5de626): `atlas::of(ArenaId)`, stub `sim::underfall` (ArenaId 91, one flat place), `--underfall` / `?underfall`, camcheck. No World/hash change. Reviewed; chase cost before/after within noise (Champion chase 185.4 -> 189.1 µs median, Elementalist flat). Known gap: no runtime map switch (stream cache not reset).
- Chase cost cut (4974853): land `isqrt` in u64 when it fits; checksums equal every frame, 6 classes x 22 scenarios; chase 204 -> 190 µs. Gate proposal for the owner: 0004 (thread CPU time; timing on its own line in versus-check). Workspace 214 binaries 0 failed; clippy warnings only (29, existing).
- Land-height cost (5aa2320, 3b70e92): a sample visits only the way pieces near its 8 m cell; the land's memo no longer sends half-metre neighbours to one slot; `resolve_among` asks each point once. Heights and per-frame checksums identical (6 classes x 22 scenarios + herd idle/scripted/startled, 2,000 frames). Release, min/median: Underfall herd 24.2/25.0 -> 14.3/14.9 us; valley chase Champion 154/156 -> 93/104 us, ShadowReaver 172/181 -> 108/129 us (noisy machine). No World change. versus-check PASS; workspace all pass but the budget.rs timing test under load (passes on rerun, with and without the change).
- BUILT (a88681a) -- a resident herd is not a hunt: `World::hunting()` is "any monster or a pack", so the Underfall herd turns cairns off and credits a hunt won. Split it in two: `creatures_here()` (the old meaning: friendly fire, targets, shadow facing, blows landing) and `hunting()` = a monster, or a pack that is not resident. Resident = no monster and the place says so (`underfall::is`, later a per-place flag): zero bytes, nothing hashed. Each of the ~20 callers is sorted into one of the two by reading it. Versus never has a pack or monster, so no pin can move; versus-check proves it on the build.
- Built a88681a: creatures_here() / resident() / hunting(); per-frame checksums identical (6 classes x 22 scenarios); 5 tests in underfall_herd.rs. Cairn heal on the Underfall untested -- the stub has no cairn. The Underfall's own "down on the Underfall" branch (state.rs ~3538) is now unreached; the peaceful stand_back does the same.
- 0004 decided A + D, built 804a730: budget.rs times on thread CPU time (Instant fallback); versus-check prints TIMING apart from the pins. Worst frame 197-206 us of 347 (one 260 us first run).
- 0039 middle tier drafted (8a832f2): near <150 m / middle to ~500 m / far; two rivals; the deciding spike named, not built.
- Half-done in `docs/world/engine-wip/`: many-lives spikes A/B (patches, unfinished), designs + critique (hybrid B favoured).
- Next small steps, one at a time: (1) still_for (world-only, unhashed);
  (3) species ids past 32; (4) finish the many-lives spike, note 0039; (5) floors.
- Budgets for other seats: see this file's history (2026-12-06): 432 B snapshot spare; Monster 216 B / 15-35 us;
  Critter 60 B / 1-1.5 us; one hunt, one pack, 2 monsters, 32 critters (species ids: 14-16 now, max 32).

## Needs from other seats
- Underfall lead: a cairn on the level (so its heal can be tested), and delete the now-unreached "Down on the Underfall" branch in `World::step` (state.rs ~3538) or tell me to.
- Underfall lead: replace the stub -- rewrite `plan()` in `crates/sim/src/underfall/mod.rs`, add its arena tables/PLACEs and register them in `ids()`, `is()`, `place()`, add the ids to `arena::lookup`, set `START`. The stub is in `arena::all()`, so the sweeps (spawns, relief, rim, four, skies) will test the real level too.
