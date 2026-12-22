# Why the look is at the floor after `do attack` (hand-off to the Rig lead)

**Cause: the rig's (crates/play), not the camera or the simulation.** Nothing in sim or game writes a stored look; the sim only reads `Input.pitch`.

1. `facing` in `crates/play/src/intent.rs:279` turns every Approach/Attack/Circle/Retreat frame toward `v.point` with `Session::look_onto` (lib.rs:1636 -> `aim::look_onto_closely`). `v.point` for a critter is `c.body(sp).middle()` (observe.rs:561). The crosshair is cast from the boom camera above the shoulder, so to put it on a knee-high body 1-2 m away the pitch must be steep.
2. `Session::frame` (lib.rs:951) stores each frame's input look as `self.want`, so the pointing persists after the intent ends.
3. The only reset, "leave the look level unless something is on screen within 15 m" (lib.rs:1947-1950 for `do`, bot.rs:806 for go/climb), never fires in a fight, because the pack is within 15 m and on screen. So the pitch stays at about -67 to -74 until the tester types `look 0 0`.

Trace (`start gnawers champion`, `wake -windup -new`, `do approach near 0.02s` per frame): look pitch 0 until gap 2.6 m, then -59, -60, -62, -65, -67 over five frames as the gap closes to 1.3 m; it stays -67 after the approach ends; the next attacks read -70, -68, -64, -69, -56... -82 (turning about, but always steep).

Is steep needed to hit? No. Experiment (not committed): forcing pitch 0 in `facing` when gap < 4 m, four `do attack near 2.5s` landed 5 blows against 6 steep, look stayed 0. `aim::swing_stands` already stoops a level swing to the nearest body in reach along the facing (crates/play/tests/close_aim.rs pins that only steep looks pass the crosshair through the body, so `stands_at` is no help, but `swing_stands` is).

Repro: `cargo test --release -p play --test attack_look -- --ignored --nocapture` (`trace_the_look_across_an_attack_on_a_gnawer`, `trace_the_look_frame_by_frame_into_a_gnawer`, `count_the_blows_that_land_in_ten_seconds`).

Suggested remedy (rig): in `facing`, when the intent is a melee approach/attack and the target is within swing reach (`hands.reach`) take the yaw from `look_onto` but keep the pitch the player had before the intent (or 0, or the pitch of a point at the player's own eye height); and on every intent end restore the pre-intent pitch instead of the "nothing seen within 15 m" test. Not for the sim: do not change the swing for this.
