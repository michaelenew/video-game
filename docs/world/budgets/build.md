# Build budget

## 2026-12-22: the round that took 2.3 hours

Four cores, nothing else running.

| What | Before | After |
| --- | --- | --- |
| The merge gate, after a change to the simulation | 67 min | 11.3 min, 3.4 of it compiling |
| The gate, warm | not measured | 10.2 min |
| The full suite's run, once built | 61 min | 7.5 to 8.5 min |
| First test build in a fresh worktree | a cold Bevy, 19 to 29 min | 4.1 min |
| A `game` build in a worktree with nothing changed | 174 s | 1 s |
| A picture's game binary, source unchanged | a build | 0.5 s |
| The Underfall's map from nothing | 12.7 s | 2.0 s |

The gate is bounded by work, not by waiting: about 42 processor-minutes over
four cores. Three things made most of the difference: test programs run side
by side (`scripts/test-all.py`), the Underfall's map is planned six times
faster, and the slowest tests stopped working the same thing out twice.

**What still costs**, in processor-seconds: `game`
`every_stage_of_every_line_grows` 200 (the mesh field is worked out at every
point of a 260-cell grid, near the surface or not: the next thing to fix, and
it is the game's own loading time too), `sim no_traps` 168, `play seen` 123,
`sim underfall_course` 118, `play intents` 108.

**Seeded, never shared.** Cargo names our crates by their path in the
workspace and judges them by mtime, so two checkouts on one target directory
take each other's builds. A worktree gets hard links to the outside crates and
compiles ours. **cargo-nextest was tried**: it starts a process a test, which
pays for the world's making every time, and takes five minutes to install.

## Before that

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
