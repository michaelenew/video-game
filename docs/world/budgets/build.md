# Build budget

Measured on the 4-core development machine. Clean builds were timed on
2026-12-06 and are not re-timed; the incremental and guard timings were taken
2026-12-07.

| Case | Measured | Budget (+25%) |
| --- | --- | --- |
| clean `cargo build -p game` (debug) | 16 min | 20 min |
| clean `cargo build -p sim` | ~1 min 01 s | 1 min 16 s |
| clean `cargo test -p sim --no-run` | ~1 min 14 s | 1 min 33 s |
| incremental sim rebuild, one-line change (range seen 2026-12-06) | 5 s - 39 s | 49 s |
| incremental, comment touched in `moves.rs` (combat), `test -p sim --no-run` | 16 s | 20 s |
| incremental, comment touched in `valley.rs` (world content), same | 17 s | 21 s |
| `scripts/versus-check.sh`, cold (release, first run, builds sim/net/view tests) | 8 min 18 s | 10 min 23 s |
| `scripts/versus-check.sh`, warm (nothing changed) | 30 s | 38 s |

## Reading the numbers

World content shares the `sim` crate with combat, so a world edit recompiles
the whole crate and relinks every test binary: 17 s for `valley.rs` against
16 s for `moves.rs`, i.e. no difference. Every world edit costs a combat-sized
rebuild (about 16 s, up to 39 s in the worst case seen), and the versus guard
after it costs 30 s warm once the release test binaries are relinked.

If the budget above is broken, the remedy is a `world` cargo feature on `sim`
(on by default) so that versus work can build without world content.
