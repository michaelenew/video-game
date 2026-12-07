# Engine lead -- status (2026-12-07)

- Done: `scripts/versus-check.sh` (51 tests, green; 8m18s cold, 30s warm); build budget `docs/world/budgets/build.md`;
  species COUNT 14->17 stopgap (0003 revised); 0002. Offered to the coordinator at 71e53b1+.
- Checked at 71e53b1: fmt clean; clippy warnings only, none that block (two seen, in pair.rs and beast.rs, which this change did not touch; the rest not read); cargo test --workspace --no-fail-fast, 203 binaries, 0 failed.
- Frame budget finding: `docs/world/budgets/frame.md` -- the flaky test is the machine, but a valley chase is 190-250 µs of 347 (1.4-1.8x headroom). Many lives must pay for itself.
- Half-done in `docs/world/engine-wip/`: many-lives spikes A/B (patches, unfinished), designs + critique (hybrid B favoured).
- Next small steps, one at a time: (1) atlas::of(ArenaId)+--underfall+camcheck; (2) still_for (world-only, unhashed);
  (3) species ids past 32; (4) finish the many-lives spike, note 0039; (5) floors.
- Budgets for other seats: see this file's history (2026-12-06): 432 B snapshot spare; Monster 216 B / 15-35 us;
  Critter 60 B / 1-1.5 us; one hunt, one pack, 2 monsters, 32 critters (species ids: 14-16 now, max 32).

## Needs from other seats
- none
