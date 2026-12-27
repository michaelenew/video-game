# Code map: `crates/game/src/main.rs` (11,475 lines)

The hub of the program: module list, startup, the one resource that holds the match (`Sim`), the
frame loop, input, camera, and the drawing of fighters and of most class effects. Back to
[game.md](../game.md). Ranges are approximate (2026-12-27); search by name.

| Lines | Region | Main items |
| --- | --- | --- |
| 1-170 | Header, the `mod` list | Every other file of the crate is declared here. |
| 170-485 | Choosing what starts | `parse_class`, `chosen_start`, `chosen_classes`, `chosen_players`, `start_world` (which world each flag builds), `cart_world`. |
| 486-930 | The app | `main`, `headless` (for tests), `assemble` (**every plugin and every system, in run order; a new system is registered here**), `window`. |
| 931-1210 | Resources | `Sim` (the match: worlds, driver, dummy, rewind), `Playback`, `Rewind`, pose fades, `Dummy`, `Sparring`. |
| 1204-1340 | Starting a game | `Sim::default`, `camp_for`, `kept_for`, `open` (a menu opens what a link opens). |
| 1340-1510 | Mannequin parts | `limb_form`, `ball_width`, `pose_balls`, `hide_empty_seats`, `build`. |
| 1510-2760 | Screenshot set-ups | `shot_*` functions, one per `SHOT_*` that arranges a scene (`shot_blood`, `shot_move`, `shot_bred`, `shot_hurt`, `shot_stone`, `shot_at`). |
| 2760-2900 | Script helpers, dev mode | `Scripted`, `shot_slow`, `shot_eye`, `shot_bare`, `env_f32`, `dev_mode`, `toggle_dev_mode`. |
| 2900-3025 | The look | `Look` (yaw and pitch), `Rig` (wraps `view::CameraRig`), `InsideOwnHead`. |
| 3025-3535 | Components | `Fighter`, `BodyPart`, the pools for effects, structures, wings, curses, spells; `EffectLook` (materials). |
| 3538-4458 | `setup` | Camera and lights (about 3540-3625), fighters (3629), effect pool (3768), structures (4105), beams (4142), wings (4197), spells (4238), scythe (4261), Champion weapons (4279). Pools are fixed: nothing spawns mid-fight. |
| 4459-4680 | Fighter bodies | `fade_own_body`, `pose_models` (the glb skins), `swing_coats`, `colour_by_side`. |
| 4681-5700 | Placing per-class things | `place_structures`, `place_plant_thorns`, `place_beams`, `place_bolts`, `place_debris`, `place_gusts`, `place_discs`, `place_wingspans`, `place_marks`, `place_scythes`, `place_champion_arms`, `place_champion_glow`, `place_curses`. |
| 5699-6520 | Spells | `place_spells`, `spell_piece`, `orb_piece`, `flurry_piece`, `place_effects`, `show_piece`, `place_auras`, `aura_piece`. |
| 6520-7660 | Effect drawing | `Piece`, `Shape`, `Skin`, `EffectLook`, shape helpers (`plate`, `hoop`, `rod`), **`effect_piece`** (about 6926: what every effect in the simulation is drawn as, at the size its hit test reads). |
| 7660-8720 | Individual effects | `lotus_look`, `shuriken`, `stain_piece`, `vine_piece`, `heart_piece`, `thorn_spray`, `scythe_head_piece`, `reaping_cut`, `place_copies` (the Reaping's five), `gremlin_piece`. |
| 8720-8800 | Shields | `mechanic_world_pos`, `place_shields`. |
| 8800-9475 | **The frame loop** | `tick_sim` (8823): trophies, dev keys (8877-8980), Novice and morph keys (8985-9075), restart, course and picker keys (9075-9160), dummy, replay key, meeting a peer (about 9181), input, whole fixed ticks. Runs on the main thread (`MainThread`). |
| 9475-9560 | Round end, replay | `say_region_findings`, `record_round_end`, `save_replay`, `word_of`, `scripted_or`. |
| 9553-10130 | Inputs that are not a person | `dummy_input`, `spar` (the bot), `rehearsal`, `script`, `shot_press`/`parse_press` (`SHOT_PRESS`), `demo_input` (`DEMO=1`). |
| 10121-10262 | Reading the keyboard | `read_player_two`, **`read_input`** (every player-one binding). |
| 10263-10500 | Posing and mouse | `apply_poses` (clip to skeleton, per seat), `shadow_input`, `cursor_should_be_captured`, `mouse_look` (sensitivity and FOV keys near 10521). |
| 10635-10850 | Camera | `drive_camera` (feeds `view::camera`; portrait and beast cameras, `SHOT_EYE`), `body_frame`, `fx3`. |
| 10852-11475 | Tests, one helper | `mod tests`, `mod rehearsing`, `chain_piece`. |
