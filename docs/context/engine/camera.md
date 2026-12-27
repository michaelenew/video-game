# Camera

A boom camera behind and over the shoulder. The crosshair is at screen centre by construction, and
the simulation aims from the same eye. Design: [architecture.md §The camera](../../design/architecture.md).
Check any level with `cargo run -p view --example camcheck -- <arena> "x,z,from; ..."`.

## Where it is

| Thing | Code |
| --- | --- |
| Framing each picture | `crates/view/src/camera.rs`: `CameraRig::update_around`, `RigConfig` |
| Arm shortening at walls and bodies | same file: `unobstructed_fraction`, `inside_geometry` (uses `Terrain::seen_around`) |
| Arm passing through a creature | `lets_the_arm_through`, `CLOSE` = 6 m; the parts in the way are hidden in `crates/game/src/beast.rs` |
| Back to steep land | `room_under_steep` (map only) |
| The simulation's eye, used by aim | `crates/sim/src/camera.rs`: `eye`, `eye_under` (held under a cave roof) |
| Own weapon fading near the lens | `crates/view/src/arms.rs` `lens_alpha`; applied in `place_champion_arms`, `crates/game/src/main.rs` |
| Own body fading | `fade_own_body`, `crates/game/src/main.rs` |
| The quarry's tail drawn see-through | `crates/view/src/through.rs` |

Tests in `crates/view/tests/`: `camera_by_a_creature.rs`, `back_to_a_bank.rs`, `carried_eye.rs`,
`eye_over_water.rs`, `behind_a_plate.rs`, `camera_knobs.rs`, `camcheck.rs`.

## Built, by date

- 2026-12-12: going up steep ground, the camera rises and the limit is a band ([feel-log.md](../../design/feel-log.md)).
- 2026-12-24: water (the swimmer's camera), the eye kept out of rock, and the arm comes in with its back to steep land.
- 2026-12-27: the arm goes through a creature the fighter is close to, pieces near the arm are not drawn, a grown body gives way to its boxes.
- 2026-12-27: the Champion's weapon thins within 1 m of the eye. Pictures: `docs/world/pictures/camera_*.jpg`.

## Traps and what is open

- **An arm floor (keep 2.5 m and rise over the wall) was built and reverted** on 2026-12-27: it lost the fighter below the picture. Do not rebuild it.
- With a wall behind, the camera still sits at the shoulder; only the Champion's weapon thins. Other classes' weapons were not verified.
- For generated animals, the eye could end inside the body or the body between eye and fighter; measure with `cargo run --release -p view --example camera_by_a_body -- <kind> [metres]`. How much of this remains after the box drawing is not verified.
- Listed as next on 2026-12-26 and not done: the camera squeezes in when looking across the broken-ground slot.
