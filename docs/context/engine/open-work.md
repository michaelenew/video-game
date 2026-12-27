# Engine: open, owed and parked

Source: the dated log [status/engine.md](../../world/status/engine.md) (newest entries at the bottom).
Items are as that log left them; "not re-checked" is implied unless a date says otherwise.

## Intro's scene and broken ground (PAUSED by the owner, 2026-12-26)

- BUILT: broken ground steps 1 to 3 (`crates/sim/src/heave.rs`, `heave/`, `view/src/{heave,dust}.rs`; `--heave --quarry`), design [0046](../../design/exploration/0046_ground_that_breaks.md), films in `docs/design/exploration/0046_img/`.
- BUILT and merged: the slot and the towed cart (`--heave --quarry --ride`). Nobody has ridden it by hand.
- OWED: the bowl's own broken-ground lines (points are in the log, "PARKED 2026-12-26").
- OWED: the collapse into the pit (plan in the same entry; `bowl::NEW_HOLE`, `bowl::plug()`).

## Core cleanup and load (2026-12-26 to 27)

- BUILT: field lists, shared blow and ray questions, lingering effects per class. There is deliberately no single `Body` type for all bodies.
- OWED, by size of saving: textures compressed at build time, the river, the holes' edges, fewer drawing programs.
- Set aside: covering every start (`docs/world/engine-wip/cover-any-start.patch`).
- With the owner: Quake and Tremor never hurt a creature; Cataclysm hurts only a creature.

## Water (BUILT, 2026-12-20 to 23)

- `crates/sim/src/water.rs`; documents in [water-bodies](../../world/water-bodies/README.md). Swimmers fight, shots and fire are weakened, bred creatures wade or dive.
- Open: should a swimmer be able to keep the Brackenmaw at a distance; nothing draws `World::splashes` or `spent_in_water`; the lake's edge is drawn but not simulated in places; the valley's far view draws water that is not there.

## Other loose ends

- Unconfirmed: the Dual mage and Blood mage gain height in open air (12-24, not looked at by the engine seat).
- The Underfall's bowl costs 60 to 65 µs a step at the camp (creatures finding their way round).
- The page draws no shadow of the fighter's own.
- Unfinished spikes kept as patches in `docs/world/engine-wip/` (many-lives, meadow).
- Parked: teaching agent testers class movement; a short gate (an everyday one after a sim change was still about 12 minutes on 12-24).
