# Crowded homes and swept strikes

**Engineering probe, 2026-12-31, based on `bc3a7d51d`. Keep it off the integration branch.**
The focused sequence costs less in these readings, but the whole encounter shows
no consistent improvement. The candidate adds 7,984 bytes of scratch per thread.
The unchanged threshold stays at 347,222 ns. Neither timing nor gameplay tests
were relaxed.

## What to reproduce

Run the release [budget test](../../../crates/sim/tests/budget.rs) on an idle
machine with `./scripts/cargo.sh test --release -p sim --test budget -- no_second_by_a_crowded_home_is_over_budget --exact --nocapture`.
It remains a hard check in the ordinary suite. The three names in
[test-all.py](../../../scripts/test-all.py) under `TIMED` exclude this test, so
`--timed` alone misses it.

The original combined gate at `427433e1b` failed at 388,628 ns for the Blood
Mage flailing at Underfall home 26. Two isolated repetitions of that baseline
passed at 224,644 and 320,166 ns. The unmodified test on the candidate passed at
218,084 ns, worst at home 29 running with the Reaver. The isolated passes do
not close the earlier full gate.

## Where the work went

For the Blood Mage case, U26 pounces. Inspect the zero-based script inputs
227–229 and 556–559. [Swept contact](../../../crates/sim/src/breed/world/contact.rs)
asks for the current joints and the previous ones. With one body cached per
actor, looking backwards can rebuild the previous body. A turn near rock
alone does not explain these frames.

The probe in [world.rs](../../../crates/sim/src/breed/world.rs) places each part
once and reuses its centre, axes and half extents. For a strike, two thread-local
slots hold unspent boxes. Parity selects a slot. The complete live record,
frame, map origin and Oven edit count must match. Each call still loads the
actor and brain. Recovery still acts once on the caller's copy. The snapshot,
terrain, hit volumes and sweep rules stay unchanged.

## Evidence and limits

Repeat each of the budget's 20 cases from the same initial world, saving
`World::checksum` after every advance. Separately, hash each present live
record's `boxes` in slot and part order, including centre, half extents, axes
and name. All 12,000 world checksums and 12,000 geometry hashes matched the
guard-path build at `e69ae0a45`. The frame allocation, snapshot size, warm
rollback and all 16 Oven checks passed, including
[replaying the same frame after a shift or tuning edit](../../../crates/sim/tests/oven.rs).

For a separate comparison, repeat the budget's three-run frame minima and
99th percentile, alternating reference and candidate order across three pairs.
The release reference predates the guard clearance change. Its 12,000
world checksums also matched. These are different builds, so the comparison
cannot assign a speedup to the cache alone.

| Reading in ns | Release reference at `427433e1b` | Probe on `bc3a7d51d` |
| --- | ---: | ---: |
| Median of the seven selected frames across three runs | 118,406 | 103,914 |
| Median of three Blood Mage home 26 flail p99 readings | 124,185 | 154,830 |
| Worst case p99 in each run | 188,710 / 191,875 / 251,764 | 189,311 / 179,787 / 196,512 |

The selected strike frames are only part of the encounter. The evidence
does not justify adding the cache to the shared build.
