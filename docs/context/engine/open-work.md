# Engine: open, owed and parked

Source: the dated log [status/engine.md](../../world/status/engine.md) (newest entries at the bottom).
Items are as that log left them; "not re-checked" is implied unless a date says otherwise.

## Intro's scene and broken ground (PAUSED by the owner, 2026-12-26)

- BUILT: broken ground steps 1 to 3 (`crates/sim/src/heave.rs`, `heave/`, `view/src/{heave,dust}.rs`; `--heave --quarry`), design [0046](../../design/exploration/0046_ground_that_breaks.md), films in `docs/design/exploration/0046_img/`.
- BUILT and merged: the slot and the towed cart (`--heave --quarry --ride`). Nobody has ridden it by hand.
- OWED: the bowl's own broken-ground lines (points are in the log, "PARKED 2026-12-26").
- OWED: the collapse into the pit (plan in the same entry; `bowl::NEW_HOLE`, `bowl::plug()`).

## Core cleanup and load (2026-12-26 to 27)

- BUILT: field lists, shared blow and ray questions, lingering effects per class. One `Body` type for all bodies was deliberately not built.
- OWED, by size of saving: textures compressed at build time, the river, the holes' edges, fewer drawing programs.
- Set aside: covering every start (`docs/world/engine-wip/cover-any-start.patch`).
- With the owner: Quake and Tremor never hurt a creature; Cataclysm hurts only a creature.

## Close camera (2026-12-27)

- OFFERED, accepted (e49800c15): a low top beside the fighter is looked over. Wall numbers: 977 stands in the training yard, 495 with an arm under 2.5 m beside a low top before, 0 after (`crates/view/tests/camera_by_a_wall.rs`).
- OPEN FAULT, not to be mended now: the eye can end inside a floating platform slab (15 of 327 stands at the yard's far edge; 4 before the mend).
- OWED: the weapon fade for the model classes (Reaver first), about 60 to 80 lines; no close-weapon case found yet. Not measured: where the fighter stands on screen facing a 5 m body at sword reach.

- **Looking up puts the eye in the fighter's head (measured 2026-12-27, `cargo run --release -p view --example camera_looking_up`):** on open ground with no animal, the arm is 9.3 m level, 4.0 m at 0.10 rad up, 1.1 m at 0.15 and 0.9 m from 0.2 rad (the body fully faded). It is not the floor and not the animal: it is the designed handover into first person (`Zones::first_person`, the knob `HeadLockAt` = 10 degrees; feel log 2026-09-12). The aimed eye (`crates/sim/src/camera.rs`) uses the same knob, so changing it moves where shots go. With `HeadLockAt` 25 degrees the arm is 6.4 m at 0.15 rad and 2.5 m at 0.30, the eye 0.9 to 1.1 m up and the fighter's head under the crosshair (body dimmed 0.4 to 0.5); with 40 degrees 7.9 m and 5.2 m. NOT DECIDED: whether to move the handover later (a knob, but it moves the aim), or give the drawn camera a low third-person look-up that leaves the aimed eye alone.

## Water (BUILT, 2026-12-20 to 23)

- `crates/sim/src/water.rs`; documents in [water-bodies](../../world/water-bodies/README.md). Swimmers fight, shots and fire are weakened, bred creatures wade or dive.
- Open: should a swimmer be able to keep the Brackenmaw at a distance; nothing draws `World::splashes` or `spent_in_water`; the lake's edge is drawn but not simulated in places; the valley's far view draws water that is not there.

## Other loose ends

- Unconfirmed: the Dual mage and Blood mage gain height in open air (12-24, not looked at by the engine seat).
- The Underfall's bowl costs 60 to 65 µs a step at the camp (creatures finding their way round).
- The page draws no shadow of the fighter's own.
- Unfinished spikes kept as patches in `docs/world/engine-wip/` (many-lives, meadow).
- Parked: teaching agent testers class movement; a short gate (an everyday one after a sim change was still about 12 minutes on 12-24).
