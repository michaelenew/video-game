# Engine lead -- status

Branch `claude/world-engine`. Owns World/snapshot, aim.rs, arena::Terrain, atlas, the Oven; plan §6, §3d, §5.

## The simulation's budgets (design inside these)

Measured 2026-12-06 (release, this 4-core box; researcher scratch timing, idle fighters).
**These are today's numbers. Many lives (note 0039) will replace them with the tiered capacity.**

| What | Budget / cost today |
| --- | --- |
| One `advance` (frame) | 347 µs budget (`FRAME_NS/48`); versus ~8 µs; a hunt 19-50 µs; a hunt with full pack 44-86 µs |
| Rollback burst | up to 12 frames re-simulated + a save each; burst gets 1/4 of a frame |
| Checksum per saved frame | ~35 µs, flat; with 12 saves it is the largest single cost in a burst |
| Snapshot | 26,624 B cap; 26,192 used; **432 B spare** |
| A full creature (`Monster`) | 216 B + species state in the one `Lore`; ~15-35 µs/frame; **2 slots** |
| A small body (`Critter`) | 60 B; ~1-1.5 µs/frame; **32 slots, one species, one pack** |
| A frame-function animal (far) | 0 B; drawn from `valley::sight`; cost is the renderer's |
| A hunt | one per world (`Lore`, `Pack`, `Journey.den` are single) |

Rules for every seat: nothing allocates in a frame; anything gameplay-relevant is in the
snapshot or a pure function of the frame; no versus pin moves.

## Built
- Decisions 0002 (two kinds of small life, one pack), 0003 (species id blocks).

## In progress
- §6 versus guard: build-time budget, `scripts/versus-check.sh`, `world` feature decision.
- §3d many lives: facts gathered; two rival designs being written, then spikes.
- Promised to the Underfall lead (2-3 days, after the build timing): `atlas::of(ArenaId)` + `--underfall`, camcheck on that map; `still_for` per fighter (world-only, unhashed outside the world).

## Next
- §5 stack of floors: note, rival designs, spike, build.

## Blocked
- nothing
