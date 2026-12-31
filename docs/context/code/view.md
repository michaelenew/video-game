# Code map: `crates/view` (presentation logic with no engine)

Camera, posing, interpolation and effect geometry as pure functions of the simulation's snapshot, so
they are unit tested without a window. 36,000 lines with tests and examples (about 6,000 of them a
generated table). `crates/game` draws what this works out. BUILT on the working line (2026-12-27).
Other engine-free crates (`anim`, `look`, `sound`, `strokes`): [view/other-crates.md](view/other-crates.md).
Code map of the program: [game.md](game.md). Camera history: [engine/camera.md](../engine/camera.md).
Animation design: [animation.md](../../design/animation.md).

## Source files (`crates/view/src/`, number is lines)

| File | What it holds (main items) |
| --- | --- |
| `lib.rs` 141 | Shared frames: `body_turn`, `into_world`, `hand_joint` and `drawn_joint` (a drawn pose swaps left and right), aim and pitch units. |
| `camera.rs` 932 | The follow camera: `CameraRig` (`update`, `update_around`, `shift`), `Zones`, `unobstructed_fraction`, `inside_geometry`, `lets_the_arm_through`. |
| `camcheck.rs` 416 | Walks a route with the fight camera and reports where it misbehaves ([level-design](../../design/level-design.md), play check). |
| `through.rs` 117 | How see-through a long body is when between eye and fighter (quarry tail). |
| `interp.rs` 894 | Blends two snapshots for the display: `interpolate`, `PlayerView`. |
| `play.rs` 1717 | `pose_for`, `PoseInput`, `Crossfade`, shadow poses. Grounded heavy hits shorter than their clip (including Shake) show the full recoil within the stun countdown. The entry fade takes two frames. See `crates/view/tests/presentation.rs`. |
| `clips.rs` 633 | The list of clips and lengths: a contract between `anim` and `play`. |
| `baked.rs` 5923 | GENERATED clip tables (`cargo run -p anim --bin bake`, or the F9 hub). Do not edit. |
| `skeleton.rs` 995 | The 21 joints, bones, limits, forward kinematics (`Joint`, `Skeleton`, `build_for`). |
| `pose.rs` 765 | A pose as joint angles, and how one is written. |
| `ik.rs` 298 | Two-bone inverse kinematics. |
| `math.rs` 166 | Vector and quaternion arithmetic. |
| `dodge.rs` 442 | Each class's dive roll. |
| `lean.rs` 261 | Lean into starts, stops and turns. |
| `ledge.rs` 561 | Hands on the edge when hanging. |
| `swim.rs` 200, `wade.rs` 156 | Swimming and wading poses. |
| `arms.rs` 1091 | The Champion's liquid weapon: shapes drawn where the hit test is. |
| `scythe.rs` 288 | Blood mage's scythe and its reach. |
| `wings.rs` 335 | The Dual mage's six wings, which are her two bars. |
| `trail.rs` 228 | Blade arcs and dash streaks as ribbons. |
| `hud.rs` 242 | What the HUD says: tiles, meters, the hint line. |
| `bars.rs` 747 | Which creatures have a health bar, where, and the drain slice. |
| `hits.rs` 774, `hits/fighter.rs` 347, `hits/place.rs` 454 | Damage numbers, who struck, and where on a body the blow met. |
| `heave.rs` 1217, `dust.rs` 469 | Broken ground's plate shapes and dust puffs ([0046](../../design/exploration/0046_ground_that_breaks.md)). |
| `splash.rs` 473 | Water splash marks. |
| `spoor.rs` | [Generated creature contact](../look-and-sound.md#generated-creatures-in-contact) from posed feet, shockwaves and swept shots. |
| `thread.rs` 769 | The wounded hunter's trail geometry. |
| `waders.rs` 897 | Lakestilts' poses from the herd snapshot. |
| `brackenmaw.rs` 197 | The Brackenmaw's pose. |
| `bred.rs` 177 | Joints of a bred creature's grown skin. |
| `wild.rs` | Swarms and falling bodies. `lay_down` checks the entire roll for floor clearance. A low trunk can fit on its side and still catch a corner halfway over. See [fall.rs](../../../crates/view/tests/fall.rs). |
| `hunter.rs` 301 | The dying hunter's pose. |
| `opening.rs` 47 | When the opening's cover lifts. |

## Examples (`cargo run -p view --example <name>`; use `./scripts/cargo.sh` for builds)

| Name | What it does |
| --- | --- |
| `camcheck` | The camera check on a route (part of the hand-over standard, D1-D7). |
| `camera_by_a_body` | Eye distance and clipping with a fighter at sword reach of bred bodies. |
| `slopewalk`, `slopelook` | Walk movers up steep ground, or stand looking up it, with the camera. |
| `slopescan x0 x1 z0 z1 step [valley]`, `slopeprof` | Text map of land too steep to walk; a slope profile. |
| `stepcost` | Cost per sim step and camera frame on a slope. |
| `runout` | Prints our running joint by joint, to compare with recordings. |
| `wader_poses -- <out.parts>`, `brackenmaw_poses -- <out.parts>` | Pose galleries as boxes; waders are drawn by `docs/world/playbook/tools/wader_sheet.py`. |

## Tests (`crates/view/tests/`)

| File | Holds |
| --- | --- |
| `presentation.rs` | General presentation correctness. |
| `spoor.rs` | Skid directions, force, pressure wave timing, flight and replay replacement. |
| `kinematics.rs` | The skeleton behaves like a body. |
| `budget.rs`, `afford.rs`, `swarm.rs`, `resting.rs` | Frame budget and no allocation; costs of small bodies, swarms, sleepers. |
| `camcheck.rs`, `camera_knobs.rs`, `camera_by_a_creature.rs`, `back_to_a_bank.rs`, `behind_a_plate.rs`, `carried_eye.rs`, `eye_over_water.rs`, `needle.rs`, `galewing.rs` | The camera: judge, slider extremes, big creatures, steep banks, raised ground, being carried, water, pinnacle tops, a flyer. |
| `arms.rs`, `wings.rs` | Weapon drawn where the hit is; wings match bars. |
| `bars.rs`, `hits.rs`, `hits_fighters.rs`, `hit_place.rs` | One bar per creature; one number per hit, rollback-safe; fighters; impact point. |
| `dodge.rs`, `lean.rs`, `ledge.rs`, `swim.rs`, `wade.rs`, `fall.rs` | Rolls, lean, hands on the edge, swim, wade, dead bodies fall. |
| `waders.rs`, `brackenmaw.rs`, `bred.rs`, `thread.rs` | Creature poses, grown joints, the trail. |
