# Camera

A boom camera behind the hunter on the centre line. The crosshair is at screen centre by construction, and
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
| A low top is looked over, not walked into (under 1.7 m over the feet, `LOW_TOP`) | same file: `unobstructed_fraction` (two marches), `inside_geometry(.., ignoring_under)` |
| Own weapon fading near the lens | `crates/view/src/arms.rs` `lens_alpha`; applied in `place_champion_arms`, `crates/game/src/main.rs` |
| Reading a threat behind the hunter | `crates/view/src/camera/sight.rs`, `Sightline::update` in `drive_camera` |
| Grass in front of the lens | `crates/game/src/cover.wgsl`, `COVER_NEAR` |
| Own body fading | `fade_own_body`, `crates/game/src/main.rs` |
| The quarry's tail drawn see-through | `crates/view/src/through.rs` |

Tests in `crates/view/tests/`: `camera_through_fighter.rs`, `camera_by_a_creature.rs`, `back_to_a_bank.rs`, `carried_eye.rs`,
`eye_over_water.rs`, `behind_a_plate.rs`, `camera_knobs.rs`, `camcheck.rs`, `camera_by_a_wall.rs` (fighter beside every box of the yard; `cargo run -p view --example camera_by_a_wall -- 0.8` prints the numbers).

## What the rig does in hard spots (BUILT)

- Looking level over a downward slope can put an entire charging face behind the local hunter, both below the reticle. Keep aim and eye in place. For individual generated animals in pursuit or attacking, project the posed head and shoulders onto the hunter’s plane. Where they overlap, ease up to 72% additional translucency on the local body and the Champion’s idle weapon. Use the stronger of this fade and the normal near-camera fade. Give the silhouette back through the last 3.5 m of depth, or when a sidestep clears the view. Keep attacking steel legible. This never fades the animal.
- At a shallow pitch, grass right against the lens can hide the approach. Thin entire tufts by their shared seed within 1.85 m of the eye, leaving their size alone. A downward look keeps the ground cover.
- Going up steep ground the camera rises and its limit is a band ([feel-log.md](../../design/feel-log.md)).
- In water it follows the swimmer; the eye is kept out of rock; the arm comes in with its back to steep land.
- The arm goes through a creature the fighter is close to: a grown body is drawn WHOLE (no joint scaled, no part hidden; removed 2026-12-28, the owner: no seeing through animals for now; see the last section). History: the skin-cut tried here tore into black slabs (a cut joint hidden at the world origin) and then hid too much or too little; pictures `docs/world/pictures/quarry_skin_*.jpg`; the strike with the cut removed, whole body at every frame, the fighter covered in the last ones as the owner accepts: `quarry_strike_whole_body.jpg`.
- The Champion's weapon thins within 1 m of the eye. Pictures: `docs/world/pictures/camera_*.jpg`.

- 2026-12-27: a solid under head height beside the fighter no longer pulls the arm in (the trial's second part, where the Champion left the screen). ON BRANCH `claude/world-engine` e49800c15, offered; before/after `docs/world/pictures/camera_low_top_beside_trial_before_top_after_bottom.jpg`.

- 2026-12-27: looking up standing keeps a third-person arm (the floor, not an angle, shortens it): `crates/sim/src/camera.rs` `room`, `kept_off`, `kept_out`; the aimed and the drawn eye are the same eye. ON BRANCH, offered. Pictures `docs/world/pictures/camera_looking_up_*.jpg`.

## Traps and what is open

- Looking up: the aimed eye (sim) is let out of the head wherever the floor allows, so **moving the handover knob or the bubble moves where shots go**; every upward look on the ground aims from a different eye than before 2026-12-27 and the movement search's fixtures were refound for it.
- **An arm floor (keep 2.5 m and rise over the wall) was built and reverted** on 2026-12-27: it lost the fighter below the picture. Do not rebuild it.
- With a tall wall behind, the camera still sits at the shoulder; only the Champion's weapon thins (OWED: the same for the model classes' weapons, about 60 to 80 lines, ink material per seat; no close-weapon case found for them yet).
- **Do not slide the eye sideways round an obstacle:** the drawn eye would part from the aimed one and the crosshair would stop meaning where a shot goes. Rise or lengthen along the same arm line only.
- The eye can end inside a floating platform slab (15 of 327 stands at the yard's far edge, 4 before the low-top mend): platforms are cut away, not held off (`Terrain::seen_around`). Not mended.
- **Measured 2026-12-27** (`cargo run --release -p view --example camera_where_he_stands -- <kind> [metres]`, kind 25 is 4.7 m long): facing a big body at sword reach the fighter's place on screen depends only on the player's look, not on the animal (same numbers for a 6 m body). Level look: head 0.55, feet 0.73 of the screen from the top. Looking 0.3 rad down: feet 0.83, just over the dodge prompt and the move tiles. Looking up 0.15 rad or more: (before the looking-up change below) the eye came into his head, he was faded and the arm was about 1 m; now the arm stays about 7.5 m. So a fighter at the bottom edge in a still is the pitch the still was taken at.
- For generated animals, the eye could end inside the body or the body between eye and fighter; measure with `cargo run --release -p view --example camera_by_a_body -- <kind> [metres]`. How much of this remains after the box drawing is not verified.
- OWED: the camera squeezes in when looking across the broken-ground slot.

## Seeing the fighter through something in the way (read before writing any)

- **The one see-through there is: the Great Wood's window.** BUILT. A round
  window is cut in the wood between the eye and the fighter, in the shader,
  and the same mesh is drawn again see-through over the hole. It changes no
  geometry and no joint. `Paint::window`, `Paint::ghost`, `Paint::cut` in
  `crates/game/src/paint.rs`; `cut.wgsl`, `paint_prepass.wgsl`; drawn twice
  in `crates/game/src/stream.rs`. A quarry's long tail has its own measure,
  `crates/view/src/through.rs`.
- **Animals are NOT seen through, for now.** The owner, 2026-12-28: "I am
  unconvinced we want the camera to see through animals, and if it does it
  needs to use the same code as we added for the great wood, which does not
  affect geometry like the animal version does. I think no more seeing
  through animals for now and make sure the see through code is in the
  index so we don't rewrite it again." So the cut that was in
  `crates/game/src/bredskin.rs` (joints of the parts the arm crosses scaled
  away, `Boom::passes_through` in `beast.rs`) is REMOVED (2026-12-28): a
  grown body is drawn whole at every distance, never as boxes. If seeing through an animal is ever wanted, it is the
  window above, never a change to the body's joints or mesh.

