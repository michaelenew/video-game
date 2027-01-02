//! Tests for the parts of presentation that must be correct rather than pretty.
//!
//! Everything here runs without a window, which is the point of `view` having
//! no engine dependency.

use sim::species::ridgeback;
use sim::state::Action;
use sim::{Input, World};
use view::interp::{TickClock, interpolate};
use view::play::{PoseInput, pose_for};
use view::skeleton::Joint;
use view::{CameraRig, camera::RigConfig};

// ---------------------------------------------------------------------------
// Interpolation
// ---------------------------------------------------------------------------

// The Reaver's shadow is drawn as a second body on a second skeleton, so the
// renderer has to be handed one -- and only for the class that has one. These
// are the two ways that goes wrong silently: no shadow at all, and a shadow
// pinned to her so the pair read as one figure with a rendering fault.

fn reaver() -> World {
    World::with_classes([sim::Class::ShadowReaver, sim::Class::Bulwark])
}

#[test]
fn only_the_reaver_is_handed_a_second_body() {
    let mut w = reaver();
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
    let frame = interpolate(&w, &w, 1.0);
    assert!(
        frame.shadows[0].is_some(),
        "the Reaver has no shadow to draw"
    );
    assert!(
        frame.shadows[1].is_none(),
        "the Bulwark was handed a shadow it has no mechanic for"
    );
}

#[test]
fn the_shadow_is_drawn_behind_her_rather_than_on_her() {
    // Its copy of a swing comes out of wherever it is standing, so two bodies
    // in one place is two threats a player cannot tell apart.
    let mut w = reaver();
    for _ in 0..40 {
        w.advance([Input::default(); 2]);
    }
    let frame = interpolate(&w, &w, 1.0);
    let her = frame.players[0];
    let it = frame.shadows[0].expect("the Reaver has a shadow");
    let gap = [it.pos[0] - her.pos[0], it.pos[2] - her.pos[2]];
    let apart = (gap[0] * gap[0] + gap[1] * gap[1]).sqrt();
    assert!(apart > 0.3, "the shadow is drawn {apart:.2} m from her");
    let ahead = gap[0] * her.facing[0] + gap[1] * her.facing[2];
    assert!(ahead < 0.0, "the shadow is drawn in front of her");
}

#[test]
fn a_travelling_shadow_holds_the_dash_and_a_standing_one_does_not() {
    // Two clips, and the renderer's cross-fade between them is the arrival. If
    // both states picked the same pose there would be nothing to fade.
    use view::play::Ghosting;
    let mut w = reaver();
    for _ in 0..20 {
        w.advance([Input::default(); 2]);
    }
    let mut seen = Vec::new();
    for frame in 0..60 {
        // Right click sends the shadow on this class -- see `moves::on_e`.
        let bits = if frame == 0 { Input::RIGHT } else { 0 };
        w.advance([Input::new(bits), Input::default()]);
        if let Some(it) = interpolate(&w, &w, 1.0).shadows[0] {
            if !seen.contains(&std::mem::discriminant(&it.doing)) {
                seen.push(std::mem::discriminant(&it.doing));
            }
        }
    }
    assert!(
        seen.contains(&std::mem::discriminant(&Ghosting::Dashing(0))),
        "the shadow crossed the arena without ever being in the dash"
    );
    assert!(
        seen.contains(&std::mem::discriminant(&Ghosting::Ready(0))),
        "the shadow arrived without ever reaching the ready stance"
    );
}

fn walked(frames: u32) -> World {
    let mut w = World::new();
    for _ in 0..frames {
        w.advance([Input::new(Input::W), Input::default()]);
    }
    w
}

#[test]
fn alpha_zero_is_the_old_snapshot_and_one_is_the_new() {
    let prev = walked(10);
    let cur = walked(11);
    let a = interpolate(&prev, &cur, 0.0);
    let b = interpolate(&prev, &cur, 1.0);
    assert!((a.players[0].pos[0] - prev.players[0].pos.x.to_f32_for_render()).abs() < 1e-4);
    assert!((b.players[0].pos[0] - cur.players[0].pos.x.to_f32_for_render()).abs() < 1e-4);
}

#[test]
fn interpolation_lands_between_the_snapshots() {
    let prev = walked(10);
    let cur = walked(11);
    let mid = interpolate(&prev, &cur, 0.5).players[0].pos[0];
    let lo = prev.players[0].pos.x.to_f32_for_render();
    let hi = cur.players[0].pos.x.to_f32_for_render();
    assert!(mid > lo && mid < hi, "{lo} < {mid} < {hi}");
}

#[test]
fn facing_stays_unit_length_through_a_turn() {
    // A plain component lerp shortens the vector mid-rotation, which shows up
    // as the character visibly shrinking.
    let prev = walked(4);
    let cur = walked(30);
    for step in 0..=10 {
        let f = interpolate(&prev, &cur, step as f32 / 10.0).players[0].facing;
        let len = (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt();
        assert!((len - 1.0).abs() < 1e-3, "facing length {len} at t={step}");
    }
}

#[test]
fn discrete_state_comes_from_the_newer_snapshot() {
    // There is no meaningful halfway point between startup frame 3 and 4.
    let mut prev = World::new();
    prev.advance([Input::new(Input::LEFT), Input::default()]);
    let mut cur = prev.clone();
    cur.advance([Input::default(), Input::default()]);
    let f = interpolate(&prev, &cur, 0.5);
    assert_eq!(f.players[0].action, cur.players[0].action);
    assert_eq!(f.sim_frame, cur.frame);
}

// ---------------------------------------------------------------------------
// Tick clock
// ---------------------------------------------------------------------------

#[test]
fn one_second_of_real_time_is_sixty_ticks() {
    let mut clock = TickClock::new();
    let mut ticks = 0;
    for _ in 0..120 {
        ticks += clock.advance(1.0 / 120.0); // 120 Hz display
    }
    assert_eq!(ticks, 60);
}

#[test]
fn a_long_stall_does_not_fast_forward_the_match() {
    let mut clock = TickClock::new();
    let ticks = clock.advance(30.0);
    assert!(ticks <= 5, "a stall produced {ticks} ticks of simulation");
}

#[test]
fn alpha_stays_in_range() {
    let mut clock = TickClock::new();
    for i in 0..500 {
        clock.advance(0.001 * i as f32);
        let a = clock.alpha();
        assert!((0.0..=1.0).contains(&a), "alpha {a}");
    }
}

// ---------------------------------------------------------------------------
// Camera
// ---------------------------------------------------------------------------

/// Flat direction the camera is pointed.
///
/// Measured eye-to-target. The camera points *at* the aim point rather than
/// along the look axis, and the eye is lifted above the fighter -- but lifted
/// straight up, on their own centre line, so the bearing is untouched and only
/// the pitch differs.
fn aim_dir(f: view::camera::Framing, _player: [f32; 3]) -> (f32, f32) {
    let (dx, dz) = (f.look_at[0] - f.eye[0], f.look_at[2] - f.eye[2]);
    let len = (dx * dx + dz * dz).sqrt();
    (dx / len, dz / len)
}

/// The tuned zones, which is what the camera is a solution to.
fn zones() -> view::camera::Zones {
    view::camera::Zones::tuned()
}

fn fov() -> f32 {
    view::camera::RigConfig::default().fov
}

fn settled(pitch: f32) -> (view::camera::Framing, [f32; 3]) {
    let mut rig = CameraRig::new(RigConfig::default());
    // Past the platforms in z, which reach four metres either side of the
    // middle, so the occlusion pull-in is not what these are measuring.
    let at = [0.0, 0.0, 8.0];
    for _ in 0..200 {
        rig.update(0.016, at, 0.0, pitch);
    }
    (rig.update(0.016, at, 0.0, pitch), at)
}

/// Where a world point lands, as a fraction up the screen from the bottom. The
/// crosshair is at one half by definition, because the camera points at it.
///
/// Through a tangent, because the screen is a flat plane a fixed distance in
/// front of the eye rather than an arc: twice the angle off centre is more than
/// twice the distance up the glass. It matters at the edges, which is where the
/// zones put the fighter.
fn on_screen(f: view::camera::Framing, point: [f32; 3]) -> f32 {
    let to = |p: [f32; 3]| {
        let v = [p[0] - f.eye[0], p[1] - f.eye[1], p[2] - f.eye[2]];
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-4);
        [v[0] / len, v[1] / len, v[2] / len]
    };
    let centre = to(f.look_at);
    let target = to(point);
    let dot: f32 = (0..3).map(|i| centre[i] * target[i]).sum();
    let angle = dot.clamp(-1.0, 1.0).acos();
    let signed = if target[1] < centre[1] { -angle } else { angle };
    0.5 + signed.tan() / (2.0 * (fov() * 0.5).tan())
}

/// How high around the sphere the eye has climbed, in radians.
fn elevation_at(pitch: f32) -> f32 {
    let (f, at) = settled(pitch);
    let back = ((f.eye[0] - at[0]).powi(2) + (f.eye[2] - at[2]).powi(2)).sqrt();
    (f.eye[1] - at[1]).atan2(back)
}

/// Where a waypoint written as a screen fraction actually lands on screen.
///
/// The two are the same number only when the player's field of view matches the
/// one the framing is written against. They are deliberately allowed to differ:
/// the framing has its own tuned field of view so that widening your view cannot
/// move your aim, which means a wider view shows more of the arena and puts the
/// fighter a little nearer the middle than the knob's percentage reads. This is
/// that conversion, so the waypoint tests stay exact through a change to either.
fn as_drawn(waypoint: f32) -> f32 {
    let framing = (sim::oven::view(sim::oven::ViewKnob::FramingFov) as f32).to_radians();
    let tilt = ((1.0 - 2.0 * waypoint) * (framing * 0.5).tan()).atan();
    0.5 - tilt.tan() / (2.0 * (fov() * 0.5).tan())
}

fn feet_of(at: [f32; 3]) -> [f32; 3] {
    [at[0], 0.0, at[2]]
}

fn head_of(at: [f32; 3]) -> [f32; 3] {
    [at[0], sim::tuning::body_height().to_f32_for_render(), at[2]]
}

fn ramp(from: f32, to: f32, at: f32) -> f32 {
    from + (to - from) * at
}

#[test]
fn the_camera_sits_behind_the_fighter() {
    let mut rig = CameraRig::new(RigConfig::default());
    let at = [2.0, 0.0, -1.0];
    let f = rig.update(0.016, at, 0.0, 0.0);
    // Looking down +X means the camera is at smaller X than the fighter.
    assert!(f.eye[0] < 2.0, "camera at {} is not behind", f.eye[0]);
    // And it is pointed straight down the look axis. That is what makes screen
    // centre the direction the player is pointing, and it is why the reticle
    // can sit exactly in the middle of the screen by construction rather than
    // by correction.
    let ahead = [
        f.look_at[0] - f.eye[0],
        f.look_at[1] - f.eye[1],
        f.look_at[2] - f.eye[2],
    ];
    let len = (ahead[0] * ahead[0] + ahead[1] * ahead[1] + ahead[2] * ahead[2]).sqrt();
    assert!(
        (ahead[1] / len).asin().abs() < 0.01 && (ahead[2] / len).abs() < 0.01,
        "the camera is looking along {ahead:?}, not down the look axis"
    );
    assert!(f.eye[1] > 0.0, "camera is underground");
}

#[test]
fn the_camera_and_the_simulation_agree_on_forward() {
    // The invariant that makes camera-relative movement work at all. If the
    // renderer's yaw convention and `move_dir`'s disagree, W walks sideways and
    // nothing about the code looks wrong.
    //
    // **Exactly**, and that is why the eye sits on the fighter's own centre
    // line. The camera is pointed at the target rather than along the look
    // axis, so an eye slid sideways would turn the whole view and W would stop
    // walking up the screen.
    for eighth in 0..8u32 {
        let aim = (eighth * (u16::MAX as u32 + 1) / 8) as u16;
        let radians = aim as f32 / 65536.0 * std::f32::consts::TAU;
        let at = [0.0, 0.0, 8.0];

        let mut rig = CameraRig::new(RigConfig::default());
        let f = rig.update(0.016, at, radians, 0.0);
        let (cx, cz) = aim_dir(f, at);

        let sim_fwd = sim::state::move_dir(Input::aimed(0, aim).aim_turns(), 0, 1);
        let (sx, sz) = (sim_fwd.x.to_f32_for_render(), sim_fwd.z.to_f32_for_render());
        assert!(
            (cx - sx).abs() < 0.02 && (cz - sz).abs() < 0.02,
            "at {aim}: camera looks ({cx:.3}, {cz:.3}), W walks ({sx:.3}, {sz:.3})"
        );
    }
}

#[test]
fn the_eye_stays_on_the_fighters_own_centre_line() {
    // Reported: the camera sat behind and to the right, and it was wrong.
    // Directly behind is not a preference, it is what keeps the bearing exact
    // once the camera is pointed at the aim point.
    let at = [0.0, 0.0, 8.0];
    for eighth in 0..8u32 {
        let yaw = eighth as f32 / 8.0 * std::f32::consts::TAU;
        let mut rig = CameraRig::new(RigConfig::default());
        let f = rig.update(0.016, at, yaw, 0.0);
        let (dx, dz) = (f.eye[0] - at[0], f.eye[2] - at[2]);
        let sideways = (dx * yaw.sin() - dz * yaw.cos()).abs();
        assert!(
            sideways < 0.01,
            "at yaw {yaw:.2} the eye is {sideways:.2} m off the fighter's centre line"
        );
    }
}

#[test]
fn ground_that_turns_under_the_fighter_turns_the_camera_with_them() {
    // Stand on the creature and it walks a curve underneath you. The
    // simulation turns your whole frame of reference with it -- the facing, the
    // direction `W` walks, and the ray the crosshair draws all come off the
    // mouse *plus* how far the animal has turned (`sim`'s `carry_yaw`).
    //
    // The camera was the one that did not, and that is the whole of the
    // reported bug: the eye stayed on the mouse's angle while the fighter stood
    // at the mouse's angle plus the ride, so the character was drawn looking
    // off to one side of the screen and the crosshair stopped being the aim.
    // It never came back, either, because the carry survives being thrown off.
    //
    // The rule, stated so it cannot drift: **a quarter turn of ground frames
    // exactly like a quarter turn of mouse.**
    let at = [0.0, 0.0, 8.0];
    let pitch = -0.2;
    let quarter = std::f32::consts::FRAC_PI_2;

    let mut by_hand = CameraRig::new(RigConfig::default());
    let mouse = by_hand.update(0.016, at, quarter, pitch);

    let mut by_ground = CameraRig::new(RigConfig::default());
    let ground = by_ground.update_around(
        0.016,
        at,
        0.0,
        pitch,
        view::Surroundings {
            carried: quarter,
            floored: false,
            ..Default::default()
        },
    );

    assert!(
        (0..3).all(|i| (mouse.eye[i] - ground.eye[i]).abs() < 0.01),
        "the ground turned a quarter and the camera did not follow: eye at \
         {:?} rather than {:?}",
        ground.eye,
        mouse.eye
    );
    assert!(
        (0..3).all(|i| (mouse.look_at[i] - ground.look_at[i]).abs() < 0.01),
        "the ground turned a quarter and the view did not follow: looking at \
         {:?} rather than {:?}",
        ground.look_at,
        mouse.look_at
    );
}

#[test]
fn strafe_is_perpendicular_to_forward() {
    // D should be exactly ninety degrees off W, at every aim angle, or
    // circle-strafing drifts.
    for eighth in 0..8u32 {
        let aim = Input::aimed(0, (eighth * (u16::MAX as u32 + 1) / 8) as u16).aim_turns();
        let fwd = sim::state::move_dir(aim, 0, 1);
        let right = sim::state::move_dir(aim, 1, 0);
        let dot = fwd.dot(right).to_f32_for_render();
        assert!(dot.abs() < 0.01, "forward . right = {dot}");
    }
}

#[test]
fn the_mouse_is_never_smoothed() {
    // A smoothed mouse feels broken in a way players cannot name. The camera
    // must be where it is asked on the very frame it is asked.
    let at = [0.0, 0.0, 8.0];
    let yaw = std::f32::consts::FRAC_PI_2;
    let mut snapped = CameraRig::new(RigConfig::default());
    for _ in 0..60 {
        snapped.update(0.016, at, 0.0, 0.0);
    }
    let turned = snapped.update(0.016, at, yaw, 0.0);

    let mut held = CameraRig::new(RigConfig::default());
    for _ in 0..60 {
        held.update(0.016, at, yaw, 0.0);
    }
    let rested = held.update(0.016, at, yaw, 0.0);

    let (ax, az) = aim_dir(turned, at);
    let (bx, bz) = aim_dir(rested, at);
    assert!(
        (ax - bx).abs() < 0.01 && (az - bz).abs() < 0.01,
        "camera lagged the mouse: ({ax:.3}, {az:.3}) against ({bx:.3}, {bz:.3})"
    );
}

// ---------------------------------------------------------------------------
// The zones
//
// The camera is prescribed as waypoints in the vertical aim angle, each one
// saying where the fighter should appear. These are those waypoints, checked
// against what the rig actually draws. The numbers come from the Oven, so what
// is pinned here is the *shape* -- which is the design -- and never a value.
// ---------------------------------------------------------------------------

#[test]
fn the_eye_rides_a_fixed_sphere() {
    // The one thing the rig is not allowed to do while the player is only
    // steering: change how far away it is. The eye has exactly one place to be
    // -- somewhere on a sphere of the tuned radius centred on the fighter's
    // feet -- so aiming around moves it *along* that sphere and never off it.
    //
    // This is what a camera that dollies in and out feels wrong about, and it
    // is worth pinning as a distance rather than as a framing, because a
    // framing can be met by a hundred cameras and only one of them is this one.
    let z = zones();
    for step in 0..=34 {
        let pitch = -ramp(z.neutral_to, z.down_limit, step as f32 / 34.0);
        let (f, at) = settled(pitch);
        let feet = feet_of(at);
        let radius = ((f.eye[0] - feet[0]).powi(2)
            + (f.eye[1] - feet[1]).powi(2)
            + (f.eye[2] - feet[2]).powi(2))
        .sqrt();
        assert!(
            (radius - z.sphere).abs() < 0.02,
            "at {:.0} degrees the eye is {radius:.2} m out, not the {:.2} m sphere",
            pitch.to_degrees(),
            z.sphere
        );
    }
}

#[test]
fn the_neutral_zone_holds_the_fighter_low() {
    // Where most of a match is spent, and the waypoint that decides it: the
    // feet near the bottom of the frame, so the fighter is not sitting on the
    // reticle.
    //
    // Across the whole zone, exactly, and for free: the sphere is centred on
    // the feet and the tilt is fixed, so the feet sit at the same place on the
    // screen wherever around the sphere the eye has walked to. Nothing is
    // solved and nothing can run out of room.
    let z = zones();
    let steps = 20;
    for step in 0..=steps {
        let pitch = -ramp(z.neutral_to, z.floor_from, step as f32 / steps as f32);
        let (f, at) = settled(pitch);
        let feet = on_screen(f, feet_of(at));
        // Tight, because this is arithmetic rather than an approximation.
        let want = as_drawn(z.feet_neutral);
        assert!(
            (feet - want).abs() < 0.005,
            "at {:.0} degrees the feet are at {:.1}% instead of {:.1}%",
            pitch.to_degrees(),
            feet * 100.0,
            want * 100.0
        );
    }
}

#[test]
fn the_mouse_walks_the_eye_around_the_sphere_at_its_own_rate() {
    // **The property the whole rig is built to have.** Nothing is solved: the
    // eye's place on the sphere is the tilt minus the pitch, so a degree of
    // mouse is a degree around the sphere, exactly, everywhere in the zone.
    //
    // It is worth pinning as an equality rather than as "it moves", because the
    // failure this replaced was a camera that answered the mouse over part of
    // its range and then quietly stopped -- which looked fine in every framing
    // test, since an eye parked in the right place still frames correctly.
    let z = zones();
    let shallow = elevation_at(-z.neutral_to);
    let steep = elevation_at(-z.floor_from);
    let swept = steep - shallow;
    let asked = z.floor_from - z.neutral_to;
    assert!(
        (swept - asked).abs() < 0.02,
        "the mouse moved {:.1} degrees and the eye moved {:.1} around the sphere",
        asked.to_degrees(),
        swept.to_degrees()
    );
    // And evenly, not in a rush at one end.
    for step in 1..=10 {
        let from = -ramp(z.neutral_to, z.floor_from, (step - 1) as f32 / 10.0);
        let to = -ramp(z.neutral_to, z.floor_from, step as f32 / 10.0);
        let step_swept = elevation_at(to) - elevation_at(from);
        assert!(
            (step_swept - asked / 10.0).abs() < 0.02,
            "the eye moved {:.1} degrees over a tenth of the zone that asked for {:.1}",
            step_swept.to_degrees(),
            (asked / 10.0).to_degrees()
        );
    }
}

#[test]
fn past_the_neutral_zone_the_eye_moves_and_the_view_pans() {
    // The floor zone does two things at once, and it takes both. The eye keeps
    // working around the sphere, *and* the view pans the fighter up toward the
    // crosshair. An earlier pass pinned the eye and left the pan to do all of
    // it, which reads as the camera stopping halfway through a turn the player
    // can feel they are still making.
    let z = zones();
    let eye_at = |pitch: f32| {
        let (f, at) = settled(pitch);
        (
            [f.eye[0] - at[0], f.eye[1] - at[1], f.eye[2] - at[2]],
            on_screen(f, feet_of(at)),
        )
    };
    let steps = 40;
    let mut travelled = 0.0;
    let (mut was, started_at) = eye_at(-z.floor_from);
    for step in 1..=steps {
        let pitch = -ramp(z.floor_from, z.down_limit, step as f32 / steps as f32);
        let (eye, _) = eye_at(pitch);
        travelled +=
            ((eye[0] - was[0]).powi(2) + (eye[1] - was[1]).powi(2) + (eye[2] - was[2]).powi(2))
                .sqrt();
        was = eye;
    }
    let ended_at = eye_at(-z.down_limit).1;
    assert!(
        travelled > z.sphere * 0.15,
        "the eye only travelled {travelled:.2} m around a {:.2} m sphere across the floor zone",
        z.sphere
    );
    assert!(
        ended_at - started_at > 0.2,
        "the view barely panned: the feet went from {:.0}% to {:.0}%",
        started_at * 100.0,
        ended_at * 100.0
    );
}

#[test]
fn the_camera_never_jumps_as_the_aim_sweeps() {
    // The failure a solved camera is prone to, and the one a player would
    // notice instantly: two roots, a clamp releasing, or a condition going from
    // impossible to possible, and the eye teleports across the arena between
    // one frame and the next.
    //
    // Swept finely, and against the eye rather than the framing, because the
    // framing can stay put while the camera swings around behind it.
    let z = zones();
    let steps = 400;
    let mut previous: Option<[f32; 3]> = None;
    for step in 0..=steps {
        let pitch = -z.down_limit + step as f32 / steps as f32 * (z.down_limit + z.up_limit);
        let (f, at) = settled(pitch);
        let eye = [f.eye[0] - at[0], f.eye[1] - at[1], f.eye[2] - at[2]];
        if let Some(was) = previous {
            let moved =
                ((eye[0] - was[0]).powi(2) + (eye[1] - was[1]).powi(2) + (eye[2] - was[2]).powi(2))
                    .sqrt();
            let per_degree = moved / (z.down_limit + z.up_limit).to_degrees() * steps as f32;
            // As a share of the sphere rather than in metres, because the eye
            // slides along that sphere and a bigger one covers more ground for
            // the same change of angle. The fastest the rig moves on purpose is
            // the handover into the fighter's head, at about a tenth of the
            // radius per degree; a clamp releasing used to manage most of it in
            // a single degree.
            assert!(
                per_degree < 0.2 * z.sphere,
                "the eye jumped {per_degree:.2} m per degree at {:.1} degrees",
                pitch.to_degrees()
            );
        }
        previous = Some(eye);
    }
}

#[test]
fn the_floor_zone_walks_the_fighter_up_the_screen() {
    // Below the neutral zone the fighter climbs toward the crosshair, so that
    // at the bottom of the range the camera is looking at their own feet --
    // which is the shot that puts a stone underneath you.
    //
    // Two things do this at once, and it takes both. The eye keeps working
    // around the sphere, and the view pans -- the camera is pointed at the
    // crosshair's mark, which is itself sweeping onto the fighter's feet. The
    // neutral zone below has only the first of those; this zone adds the
    // second, which is what brings the eye back down off the top of the sphere
    // as the fighter comes to the middle of the frame.
    let z = zones();
    let mut last = f32::MIN;
    for step in 0..=8 {
        let pitch = -ramp(z.floor_from, z.down_limit, step as f32 / 8.0);
        let (f, at) = settled(pitch);
        let feet = on_screen(f, feet_of(at));
        assert!(
            feet > last - 0.01,
            "the fighter went back down the screen at {:.0} degrees",
            pitch.to_degrees()
        );
        last = feet;
    }
    assert!(
        last > z.feet_neutral + (z.feet_floor - z.feet_neutral) * 0.5,
        "at the bottom of the range the feet only reached {:.1}%, from {:.1}% toward {:.1}%",
        last * 100.0,
        z.feet_neutral * 100.0,
        z.feet_floor * 100.0
    );
}

#[test]
fn the_crosshair_rides_just_above_the_head_at_level() {
    // Aimed level there is no ground under the crosshair to read it against, so
    // the fighter's own head becomes the reference: keeping it just below the
    // mark is what makes a mid-range skillshot look like it is going where it
    // is going.
    let z = zones();
    let (f, at) = settled(0.0);
    let head = on_screen(f, head_of(at));
    assert!(
        (head - (0.5 - z.head_gap)).abs() < 0.03,
        "at level the head is at {:.1}%, not the {:.1}% just under the crosshair",
        head * 100.0,
        (0.5 - z.head_gap) * 100.0
    );
}

#[test]
fn aiming_up_standing_the_camera_stays_out_as_far_as_the_floor_lets_it() {
    // **Changed 2026-12-27** (the owner: "the camera never is inside the floor,
    // but it is still possible to look up"). Above the horizon the camera used
    // to walk into the fighter and be theirs by the handover angle. Standing, it
    // now stays out in third person, shortening only as far as keeps the eye off
    // the floor under it -- so the rig has not gone first-person anywhere in
    // the range, and the eye is out of the head until the floor leaves no room.
    let z = zones();
    assert_eq!(
        settled(0.0).0.first_person,
        0.0,
        "the handover had already started at the horizon"
    );
    let head = sim::tuning::body_height().to_f32_for_render();
    for step in 1..=8 {
        let pitch = step as f32 / 8.0 * z.head_lock;
        let (f, at) = settled(pitch);
        assert_eq!(f.first_person, 0.0, "handed over at step {step}");
        let off = ((f.eye[0] - at[0]).powi(2)
            + (f.eye[1] - at[1] - head).powi(2)
            + (f.eye[2] - at[2]).powi(2))
        .sqrt();
        assert!(
            off > 3.0,
            "the eye is only {off:.2} m from the head at step {step}"
        );
    }
    // Looking all the way up there is little room under the eye, but it is
    // still off the floor.
    let (f, at) = settled(z.up_limit);
    assert!(
        f.eye[1] >= at[1] + 0.25,
        "the eye is in the floor looking straight up"
    );
}

#[test]
fn the_eye_looking_up_is_on_the_line_the_ability_travels() {
    // The reason the zones centre the sphere on the head: the line the
    // crosshair draws passes through the fighter's head at every distance the
    // eye is let out to, so a shot aimed at the sky follows that line rather
    // than one parallel to it. (It used to be that the eye was on the head's
    // own small sphere; now it is let out, and the line is what stays.)
    let z = zones();
    let (f, at) = settled(z.head_lock * 1.5);
    let head = sim::tuning::body_height().to_f32_for_render();
    let h = [at[0], at[1] + head, at[2]];
    let d = [
        f.look_at[0] - f.eye[0],
        f.look_at[1] - f.eye[1],
        f.look_at[2] - f.eye[2],
    ];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let v = [h[0] - f.eye[0], h[1] - f.eye[1], h[2] - f.eye[2]];
    let cross = [
        v[1] * d[2] - v[2] * d[1],
        v[2] * d[0] - v[0] * d[2],
        v[0] * d[1] - v[1] * d[0],
    ];
    let off = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt() / len;
    // The eye is raised off the floor rather than brought in (`Eye bubble, may
    // rise this far`), which carries the head a little *below* the line and
    // never above it: the reticle is not on the fighter's head.
    let rise = sim::Fx::from_raw(sim::oven::view(sim::oven::ViewKnob::EyeRise)).to_f32_for_render();
    assert!(
        off <= rise + 0.05,
        "the line the crosshair draws misses the head by {off:.2} m"
    );
    let flat = (v[0] * d[0] + v[2] * d[2]) / (d[0] * d[0] + d[2] * d[2]).sqrt();
    let line_at_head = f.eye[1] + d[1] * flat / (d[0] * d[0] + d[2] * d[2]).sqrt();
    assert!(
        h[1] <= line_at_head + 0.05,
        "the head is {:.2} m above the line the crosshair draws",
        h[1] - line_at_head
    );
}

#[test]
fn the_look_stops_short_of_straight_up_and_straight_down() {
    // At the pole the fighter's own vertical plane stops being defined and the
    // camera has nothing left to be behind.
    let z = zones();
    let quarter = std::f32::consts::FRAC_PI_2;
    assert!(
        z.down_limit < quarter && z.up_limit < quarter,
        "the limits reach the pole: {:.2} / {:.2}",
        z.down_limit,
        z.up_limit
    );
    for pitch in [-10.0f32, 10.0] {
        let mut rig = CameraRig::new(RigConfig::default());
        let at = [0.0, 0.0, 8.0];
        let f = rig.update(0.016, at, 0.0, pitch);
        assert!(f.eye[1] > 0.0, "a wild mouse put the eye underground");
        assert!(
            f.eye.iter().all(|v| v.is_finite()),
            "a wild mouse produced {:?}",
            f.eye
        );
    }
}

#[test]
fn the_camera_never_ends_up_under_the_floor() {
    let z = zones();
    for step in 0..=40 {
        let pitch = -z.down_limit + step as f32 / 40.0 * (z.down_limit + z.up_limit);
        let f = settled(pitch).0;
        assert!(f.eye[1] > 0.0, "eye underground at pitch {pitch:.2}");
    }
}

// ---------------------------------------------------------------------------
// Posing -- the property that matters is purity
// ---------------------------------------------------------------------------

fn input_at(action: Action, stride: f32, frame: u32) -> PoseInput {
    PoseInput {
        class: sim::Class::Bulwark,
        action,
        grounded: true,
        crouching: false,
        floating: false,
        swimming: false,
        wade: None,
        crouched_for: 0,
        speed: 0.0,
        travel: [0.0, 0.0],
        eased_speed: 0.0,
        eased_travel: [0.0, 0.0],
        stride,
        air_frames: 0,
        since_landed: frame as u16,
        parried: 0,
        stun_total: 0,
        impact: sim::state::ImpactRecovery::None,
        rise: 0.0,
        clear: 0.0,
        turn_rate: 0.0,
        aim_pitch: 0.0,
        health: 1000,
        round_left: None,
        sim_frame: frame,
        shudder: 0.0,
        reel: 0,
        reel_age: 0,
        ledge: None,
        wall: None,
        bind_pose: false,
    }
}

#[test]
fn a_thrown_fighter_braces_then_pushes_off_the_floor() {
    use sim::state::ImpactRecovery::{Airborne, Prone, Rising};
    for class in std::iter::once(sim::Class::Recruit).chain(sim::class::ALL_CLASSES) {
        let mut input = input_at(Action::HitStun { left: 18 }, 0., 60);
        input.class = class;
        input.grounded = false;
        input.stun_total = 24;
        input.impact = Airborne { can_recover: false };
        let thrown = joint_at(input, Joint::ShinL);
        input.impact = Airborne { can_recover: true };
        assert!(
            joint_at(input, Joint::ShinL)[1] > thrown[1] + 0.12,
            "{class:?} should gather one knee"
        );

        input.rise = -3.;
        input.clear = 0.16;
        let sk = view::skeleton::skeleton_for(class);
        let skin = view::skeleton::solve(&sk, &pose_for(input));
        let low = view::dodge::lowest(&skin, &sk, view::math::Quat::IDENTITY, [0.; 3]);
        assert!(input.clear + low > -0.001, "{class:?} clips the landing");

        input.grounded = true;
        input.impact = Prone { can_recover: false };
        let down = joint_at(input, Joint::Head)[1];
        assert!(down < 0.28, "{class:?} down at {down}");
        for joint in [Joint::HandL, Joint::HandR, Joint::ShinL, Joint::ShinR] {
            let y = joint_at(input, joint)[1];
            assert!((0.0..0.16).contains(&y), "{class:?} {joint:?} at {y}");
        }
        input.impact = Prone { can_recover: true };
        // The open window is a body gathering to rise, not the landing held:
        // the head is well up off the floor, a palm is planted ahead and one
        // knee is drawn under the hips (`play::impact_pose`, `GATHER`).
        let braced = joint_at(input, Joint::Head)[1];
        assert!(
            braced > down + 0.4 && braced < 0.85,
            "{class:?} gathers with its head at {braced}, down at {down}"
        );
        let palm = joint_at(input, Joint::HandR)[1];
        assert!(palm < 0.2, "{class:?} has no palm planted: {palm}");
        let (knee, trailing) = (joint_at(input, Joint::ShinL), joint_at(input, Joint::ShinR));
        assert!(
            knee[2] > trailing[2] + 0.4,
            "{class:?} has no knee under it: {knee:?} against {trailing:?}"
        );
        input.impact = Rising;
        input.action = Action::HitStun { left: 12 };
        let kneeling = joint_at(input, Joint::Head)[1];
        input.action = Action::HitStun { left: 1 };
        let upright = joint_at(input, Joint::Head)[1];
        assert!(kneeling > braced + 0.30 && upright > kneeling + 0.25);
        assert!(upright > 1.35);
    }
}

#[test]
fn a_short_grounded_heavy_hit_shows_contact_even_during_hitstop() {
    use view::clips::Clip;
    use view::play::Crossfade;
    let mut fighter = input_at(Action::Free, 0.0, 41);
    fighter.class = sim::Class::Champion;
    let mut fade = Crossfade::default();
    let dt = 1.0 / 60.0;
    let before = fade.pose(fighter, dt);
    // Harrowgate's Shake. The stun countdown stands still during hitstop.
    fighter.stun_total = 18;
    fighter.action = Action::HitStun { left: 18 };
    let blast = view::pose::secondary(Clip::HitHeavy.at(0));
    assert_eq!(pose_for(fighter), blast);
    let first = fade.pose(fighter, dt);
    assert!(first.separation(&before) > 0.25 * blast.separation(&before));
    assert_eq!(fade.pose(fighter, dt), blast);
    fighter.action = Action::HitStun { left: 9 };
    assert_eq!(
        pose_for(fighter),
        view::pose::secondary(Clip::HitHeavy.at_fractional(12.5))
    );
    fighter.action = Action::HitStun { left: 0 };
    assert_eq!(
        pose_for(fighter),
        view::pose::secondary(Clip::HitHeavy.at(25))
    );
}

#[test]
fn posing_is_a_pure_function_of_state() {
    // The whole rollback-safe animation argument rests on this.
    let cases = [
        input_at(Action::Free, 0.0, 41),
        input_at(Action::Startup { kind: 0, left: 2 }, 0.0, 41),
        input_at(Action::Active { kind: 1, left: 1 }, 0.0, 41),
        input_at(Action::Guard { held: 3 }, 0.0, 41),
        input_at(Action::HitStun { left: 4 }, 0.0, 41),
    ];
    for c in cases {
        assert_eq!(pose_for(c), pose_for(c));
    }
}

#[test]
fn replaying_a_frame_reproduces_its_pose() {
    // Simulate past a frame, then come back to it the way a rollback would.
    let mut w = World::new();
    let script: Vec<_> = (0..40u32)
        .map(|i| {
            [
                Input::new(if i % 9 == 0 { Input::LEFT } else { Input::W }),
                Input::default(),
            ]
        })
        .collect();
    for i in &script[..20] {
        w.advance(*i);
    }
    let snapshot = w.clone();
    let at_20 = pose_of(&w);
    for i in &script[20..] {
        w.advance(*i);
    }
    let mut replay = snapshot;
    assert_eq!(pose_of(&replay), at_20);
    for i in &script[20..] {
        replay.advance(*i);
    }
    assert_eq!(pose_of(&replay), pose_of(&w));
}

/// Pose the way the renderer does: from the interpolated view of two identical
/// snapshots, so every animation clock in the snapshot is exercised.
fn pose_of(w: &World) -> view::Pose {
    let frame = view::interpolate(w, w, 0.0);
    pose_for(PoseInput::of(&frame.players[0], w.players[0].class, &frame))
}

#[test]
fn walking_moves_the_legs_and_idling_does_not() {
    // And it has to be *distance* that moves them, not time: a walk cycle on a
    // fixed cadence skates the moment the body moves at any other speed.
    let mut moving = input_at(Action::Free, 0.0, 12);
    moving.speed = 7.0;
    moving.travel = [0.0, 7.0];
    moving.eased_speed = 7.0;
    moving.eased_travel = [0.0, 7.0];
    let leg = |p: &view::Pose| p.degrees(Joint::ThighL, 0);

    let mut swung: f32 = 0.0;
    for i in 0..20 {
        let mut at = moving;
        at.stride = i as f32 * 0.06;
        swung = swung.max((leg(&pose_for(at)) - leg(&pose_for(moving))).abs());
    }
    assert!(
        swung > 8.0,
        "legs did not swing over a stride: {swung} degrees"
    );

    let idle = input_at(Action::Free, 0.0, 12);
    let mut idle_swing: f32 = 0.0;
    for i in 0..20 {
        let mut at = idle;
        at.stride = i as f32 * 0.06;
        idle_swing = idle_swing.max((leg(&pose_for(at)) - leg(&pose_for(idle))).abs());
    }
    assert!(idle_swing < 1.0, "a standing character is striding");
}

#[test]
fn camera_pulls_in_rather_than_sitting_inside_a_platform() {
    // The arena has platforms around x = +/-7. Put the fight beside one so the
    // camera arm has to pass through it, and check the camera does not end up
    // buried in geometry.
    let mut rig = CameraRig::new(RigConfig::default());
    // Beside the left-hand platform, not on it: looking away from the platform
    // swings the camera arm straight through it.
    let spot = [-4.0, 0.0, 0.0];
    // Let the smoothed focus settle, then sweep the whole circle: the player
    // can look anywhere, so every angle has to be safe, not just the easy ones.
    for _ in 0..200 {
        rig.update(0.016, spot, 0.0, 0.0);
    }
    for step in 0..64 {
        let yaw = step as f32 / 64.0 * std::f32::consts::TAU;
        for pitch in [-0.8, 0.0, 0.8] {
            let framing = rig.update(0.016, spot, yaw, pitch);
            let inside = sim::arena::proving_ground::ARENA.solids().iter().any(|s| {
                (0..3).all(|i| {
                    let lo = [s.min.x, s.min.y, s.min.z][i].to_f32_for_render();
                    let hi = [s.max.x, s.max.y, s.max.z][i].to_f32_for_render();
                    framing.eye[i] > lo && framing.eye[i] < hi
                })
            });
            assert!(
                !inside,
                "camera inside geometry at yaw {yaw:.2} pitch {pitch}: {:?}",
                framing.eye
            );
            assert!(
                framing.eye[1] > 0.0,
                "camera underground at yaw {yaw:.2} pitch {pitch}: {:?}",
                framing.eye
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Playing a whole match through the animation system
// ---------------------------------------------------------------------------

/// Run a scripted match and hand every frame to the poser the way the renderer
/// does. Returns the pose drawn on each frame for player one.
fn play_through(frames: u32) -> Vec<view::Pose> {
    let mut w = World::with_classes([sim::Class::Champion, sim::Class::Bulwark]);
    let mut fade = view::play::Crossfade::default();
    let mut drawn = Vec::new();
    for i in 0..frames {
        // A script that visits every branch of the selection: walking, running,
        // turning, jumping, dodging, attacking, guarding, being hit.
        let phase = i % 120;
        let bits = match phase {
            0..=20 => Input::W,
            21..=32 => Input::W | Input::A,
            33..=40 => Input::SPACE,
            41..=48 => Input::SHIFT | Input::D,
            49..=60 => Input::LEFT,
            61..=72 => Input::SHIFT | Input::LEFT,
            73..=86 => Input::RIGHT,
            87..=96 => Input::CROUCH,
            97..=104 => Input::S,
            _ => 0,
        };
        let aim = ((i * 700) % 65536) as u16;
        let prev = w.clone();
        w.advance([Input::aimed(bits, aim), Input::new(Input::RIGHT)]);
        let frame = view::interpolate(&prev, &w, 1.0);
        let input = view::play::PoseInput::of(&frame.players[0], w.players[0].class, &frame);
        drawn.push(fade.pose(input, 1.0 / 60.0));
    }
    drawn
}

#[test]
fn nothing_the_animation_system_draws_is_a_jump() {
    // Clips are switched, not cross-faded, inside `pose_for`; the fade on top is
    // what stops walking into a wind-up from being a visible cut. This is the
    // test that says it works, over a match that visits every branch.
    let drawn = play_through(600);
    let skeleton = view::pose::reference();
    let mut worst = 0.0f32;
    let mut at = (0usize, "");
    for (i, pair) in drawn.windows(2).enumerate() {
        let before = view::skeleton::solve(skeleton, &pair[0]);
        let after = view::skeleton::solve(skeleton, &pair[1]);
        // Relative to the hips, like the clip standard in `anim`: a body that
        // is travelling moves every joint on it, and that is the character
        // going somewhere rather than the pose jumping.
        let root = {
            let (p, q) = (before.origin[0], after.origin[0]);
            [q[0] - p[0], q[1] - p[1], q[2] - p[2]]
        };
        for j in view::skeleton::JOINTS {
            let (p, q) = (before.origin[j.index()], after.origin[j.index()]);
            let moved = ((q[0] - p[0] - root[0]).powi(2)
                + (q[1] - p[1] - root[1]).powi(2)
                + (q[2] - p[2] - root[2]).powi(2))
            .sqrt();
            if moved > worst {
                worst = moved;
                at = (i, j.name());
            }
        }
    }
    // Comfortably above what any single clip is allowed and far below a cut:
    // switching from a sprint into a wind-up without a fade moves a hand about
    // a metre in one frame, and that is the failure this exists to catch.
    assert!(
        worst < 0.45,
        "{} moved {worst:.3} m relative to the hips between frames {} and {}",
        at.1,
        at.0,
        at.0 + 1
    );
}

#[test]
fn nothing_the_animation_system_draws_is_broken() {
    let skeleton = view::pose::reference();
    for (i, pose) in play_through(600).iter().enumerate() {
        for (c, v) in pose.channels.iter().enumerate() {
            assert!(v.is_finite(), "frame {i} channel {c} is {v}");
        }
        let bad = pose.violations(skeleton);
        assert!(bad.is_empty(), "frame {i}: {bad:?}");
    }
}

#[test]
fn the_stride_phase_blends_the_short_way_round() {
    // The phase wraps, so a tick that crosses the wrap is a small step forward
    // rather than a large one backwards -- and getting that wrong makes the
    // legs snap backwards once per stride.
    let mut w = World::new();
    // Walk for long enough to cross the wrap a few times.
    let mut last = 0.0f32;
    let mut worst = 0.0f32;
    for i in 0..400 {
        let prev = w.clone();
        w.advance([Input::new(Input::W), Input::default()]);
        for step in 0..4 {
            let alpha = step as f32 / 4.0;
            let frame = view::interpolate(&prev, &w, alpha);
            let phase = frame.players[0].stride;
            assert!((0.0..1.0).contains(&phase), "phase {phase} out of range");
            if i > 2 {
                let step = (phase - last).rem_euclid(1.0);
                worst = worst.max(step);
            }
            last = phase;
        }
    }
    // A quarter of a tick at seven metres per second over a 2.7 m stride is
    // about a hundredth of a cycle. Anything near a whole cycle is a wrap
    // handled the long way round.
    assert!(worst < 0.1, "the phase jumped {worst:.3} of a cycle");
}

// ---------------------------------------------------------------------------
// The camera, with a creature in the arena
//
// It gets the two rules the rig already has rather than a third: geometry when
// you are beside it, a surface when you are on it. Both halves are visible
// enough to be worth pinning -- the first as a camera inside a ribcage, the
// second as a camera jammed against the rider's back.
// ---------------------------------------------------------------------------

fn a_creature_at(x: f32, yaw_turns: f32) -> sim::Monster {
    let mut beast = sim::Monster::new(sim::species::SpeciesId::RIDGEBACK);
    beast.pos = sim::V3::new(
        sim::Fx::ratio((x * 100.0) as i32, 100),
        sim::Fx::ZERO,
        sim::Fx::ZERO,
    );
    beast.yaw = sim::Fx::ratio((yaw_turns * 1000.0) as i32, 1000);
    beast
}

#[test]
fn the_camera_never_ends_up_inside_the_creature() {
    let beast = a_creature_at(0.0, 0.0);
    let mut rig = CameraRig::new(RigConfig::default());
    // Beside it, at arm's length -- the case where the animal is between the
    // eye and the fighter for most of a turn.
    let spot = [0.0, 0.0, 3.0];
    for _ in 0..40 {
        rig.update_around(
            0.016,
            spot,
            0.0,
            0.0,
            view::Surroundings {
                beasts: &[Some(beast)],
                aboard: false,
                aloft: 0.0,
                clear: 0.0,
                over: Default::default(),
                carried: 0.0,
                floored: false,
                arena: sim::arena::Terrain::bare(&sim::arena::proving_ground::ARENA),
            },
        );
    }
    for step in 0..48 {
        let yaw = step as f32 / 48.0 * std::f32::consts::TAU;
        let framing = rig.update_around(
            0.016,
            spot,
            yaw,
            0.0,
            view::Surroundings {
                beasts: &[Some(beast)],
                aboard: false,
                aloft: 0.0,
                clear: 0.0,
                over: Default::default(),
                carried: 0.0,
                floored: false,
                arena: sim::arena::Terrain::bare(&sim::arena::proving_ground::ARENA),
            },
        );
        let eye = sim::V3::new(
            sim::Fx::ratio((framing.eye[0] * 1000.0) as i32, 1000),
            sim::Fx::ratio((framing.eye[1] * 1000.0) as i32, 1000),
            sim::Fx::ratio((framing.eye[2] * 1000.0) as i32, 1000),
        );
        assert!(
            !beast.contains(eye, sim::Fx::ZERO),
            "camera inside the creature at yaw {yaw:.2}: {:?}",
            framing.eye
        );
    }
}

#[test]
fn riding_does_not_jam_the_camera_against_your_own_back() {
    // An arm pointing backwards from someone standing on an animal goes
    // straight into the animal. Treated as geometry it clamps to nothing and
    // the player is left looking at the back of their own head.
    let beast = a_creature_at(0.0, 0.0);
    let back = ridgeback::SPECIES
        .shape(ridgeback::BARREL)
        .max
        .y
        .to_f32_for_render();
    let spot = [0.0, back, 0.0];
    let mut rig = CameraRig::new(RigConfig::default());
    let mut framing = rig.update_around(
        0.016,
        spot,
        0.0,
        0.0,
        view::Surroundings {
            beasts: &[Some(beast)],
            aboard: true,
            aloft: 0.0,
            clear: 0.0,
            over: Default::default(),
            carried: 0.0,
            floored: false,
            arena: sim::arena::Terrain::bare(&sim::arena::proving_ground::ARENA),
        },
    );
    for _ in 0..60 {
        framing = rig.update_around(
            0.016,
            spot,
            0.0,
            0.0,
            view::Surroundings {
                beasts: &[Some(beast)],
                aboard: true,
                aloft: 0.0,
                clear: 0.0,
                over: Default::default(),
                carried: 0.0,
                floored: false,
                arena: sim::arena::Terrain::bare(&sim::arena::proving_ground::ARENA),
            },
        );
    }
    // Against the same shot with nothing underfoot, rather than against a bare
    // number: what matters is that the creature did not shorten the arm, and
    // how long the arm is in the first place is the sphere's business.
    let mut alone = CameraRig::new(RigConfig::default());
    let mut loose = alone.update(0.016, spot, 0.0, 0.0);
    for _ in 0..60 {
        loose = alone.update(0.016, spot, 0.0, 0.0);
    }
    let reach = |f: view::camera::Framing| {
        ((f.eye[0] - spot[0]).powi(2) + (f.eye[2] - spot[2]).powi(2)).sqrt()
    };
    let (arm, free) = (reach(framing), reach(loose));
    assert!(
        arm > free * 0.9,
        "the arm collapsed from {free:.2} m to {arm:.2} m while riding -- the creature \
         is being treated as something to dodge rather than something to stand on"
    );
    assert!(
        framing.eye[1] > back,
        "the eye is at {:.2} m, below the back it is looking along at {back:.2}",
        framing.eye[1]
    );
}

#[test]
fn the_body_is_simply_drawn_while_the_fighter_is_out_in_the_open() {
    // The fade is measured on the eye the camera actually ended up at, which is
    // what lets a wall behind the fighter take their body away -- and is also
    // what would let it wink out for no reason if the two distances were tuned
    // against each other badly. Aimed where the rig rests, in the open, the
    // fighter is simply drawn.
    let f = settled(zones().neutral_pitch()).0;
    assert_eq!(
        f.hidden,
        0.0,
        "the fighter was {:.0}% faded away while standing in the open",
        f.hidden * 100.0
    );
}

#[test]
fn only_a_close_eye_ever_takes_the_whole_body() {
    // The rule, swept across the entire look range. There are two reasons to
    // stop drawing the fighter you are driving and only one of them is allowed
    // to finish the job: the crosshair reason **dims**, and the eye being close
    // is what makes somebody disappear.
    //
    // Why it matters is a spacing argument rather than a rendering one. A body
    // that winks out while the camera is still a full arm behind it takes its
    // own position with it, and where you are standing is what every decision
    // about range is measured from -- how far the other fighter is, whether you
    // are inside your own reach, which way you would dodge.
    let z = zones();
    let mut seen_dim = false;
    let mut seen_gone = false;
    for step in 0..=120 {
        let pitch = -z.down_limit + (z.down_limit + z.up_limit) * step as f32 / 120.0;
        let (f, at) = settled(pitch);
        let body = sim::tuning::body_height().to_f32_for_render();
        let middle = [at[0], at[1] + body * 0.5, at[2]];
        let reach = (0..3)
            .map(|i| (f.eye[i] - middle[i]).powi(2))
            .sum::<f32>()
            .sqrt();
        // Past the soft edge of the fade (`fade_near` to half as far again),
        // where the whole body is only taken by the eye being close.
        if reach > z.fade_near * 1.5 {
            assert!(
                f.hidden < 1.0,
                "at {:.0} deg the eye is {reach:.2} m out and the body is gone \
                 anyway -- only being close is supposed to do that",
                pitch.to_degrees()
            );
            assert!(
                f.hidden <= z.crosshair_dim + 0.001,
                "at {:.0} deg the body is {:.0}% faded, past the {:.0}% the \
                 crosshair reason is allowed",
                pitch.to_degrees(),
                f.hidden * 100.0,
                z.crosshair_dim * 100.0
            );
        }
        seen_dim |= f.hidden > 0.01 && f.hidden < 1.0;
        seen_gone |= f.hidden >= 1.0;
    }
    // Both halves have to actually happen in the sweep, or the assertion above
    // is being satisfied by a fade that never fires at all.
    assert!(seen_dim, "the body was never dimmed anywhere in the range");
    assert!(
        seen_gone,
        "the body never went away, so looking up no longer hands over to first \
         person -- see `Framing::hidden`"
    );
}

#[test]
fn the_eye_never_changes_pace_abruptly_at_a_zone_boundary() {
    // The camera being continuous is not the same as the camera being smooth.
    // Every version of this rig has held the eye's *position* together across a
    // boundary; what gave them away was the eye's *speed*, which arrived at a
    // boundary moving one way and left moving another. That is not seen so much
    // as felt -- the camera reads as changing its mind -- and it is what the
    // per-zone easing is for.
    //
    // Measured as the change in speed from one step to the next, against the
    // change within a zone at the same sampling. A boundary is not allowed to be
    // meaningfully worse than the ordinary motion either side of it.
    let z = zones();
    let steps = 1800;
    let sweep = z.down_limit + z.up_limit;
    let eye_at = |pitch: f32| {
        let (f, at) = settled(pitch);
        [f.eye[0] - at[0], f.eye[1] - at[1], f.eye[2] - at[2]]
    };
    let apart = |a: [f32; 3], b: [f32; 3]| {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    };

    let mut speeds = Vec::with_capacity(steps);
    let mut was = eye_at(-z.down_limit);
    for step in 1..=steps {
        let pitch = -z.down_limit + step as f32 / steps as f32 * sweep;
        let now = eye_at(pitch);
        speeds.push((pitch, apart(now, was)));
        was = now;
    }

    // What an ordinary step of the mouse does to the pace, away from any
    // boundary, with the top few discarded so that one noisy sample from the
    // simulation's fixed point does not set the bar.
    let mut ordinary: Vec<f32> = speeds
        .windows(2)
        .filter(|w| {
            [-z.floor_from, -z.neutral_to, 0.0, z.head_lock]
                .iter()
                .all(|b| (w[1].0 - b).abs() > 0.05)
        })
        .map(|w| (w[1].1 - w[0].1).abs())
        .collect();
    ordinary.sort_by(f32::total_cmp);
    let usual = ordinary[ordinary.len() * 99 / 100];

    for boundary in [-z.floor_from, -z.neutral_to, 0.0, z.head_lock] {
        let worst = speeds
            .windows(2)
            .filter(|w| (w[1].0 - boundary).abs() <= 0.05)
            .map(|w| (w[1].1 - w[0].1).abs())
            .fold(0.0f32, f32::max);
        assert!(
            worst <= usual * 3.0,
            "crossing {:.0} degrees changed the eye's pace by {worst:.5} m in one step, \
             against {usual:.5} for an ordinary step -- the zones are being swapped rather \
             than handed over",
            boundary.to_degrees()
        );
    }
}

// ---------------------------------------------------------------------------
// Aiming a shot that is a line
// ---------------------------------------------------------------------------

/// The Elementalist mid-shot, aimed `pitch` degrees above the horizon.
fn shooting(pitch: f32) -> PoseInput {
    PoseInput {
        class: sim::Class::Elementalist,
        action: Action::Active { kind: 0, left: 1 },
        aim_pitch: pitch.to_radians(),
        ..input_at(Action::Active { kind: 0, left: 1 }, 0.0, 40)
    }
}

/// Where a joint ends up once the whole pose has been solved.
fn joint_at(input: PoseInput, joint: Joint) -> [f32; 3] {
    let skeleton = view::skeleton::skeleton_for(input.class);
    view::skeleton::solve(&skeleton, &pose_for(input)).origin[joint.index()]
}

#[test]
fn a_shot_aimed_up_is_thrown_up() {
    // The animation has to agree with the shot. The Elementalist's auto is a
    // ray along the crosshair, so a shot forty degrees above the horizon that
    // is animated as a level flick has the character pointing one way while
    // the attack goes another -- which is precisely the complaint the whole
    // rework answers, and it is not fixed until the body shows it.
    let level = joint_at(shooting(0.0), Joint::HandR);
    let high = joint_at(shooting(40.0), Joint::HandR);
    let low = joint_at(shooting(-40.0), Joint::HandR);

    assert!(
        high[1] > level[1] + 0.08,
        "aiming up moved the throwing hand from {:.2} m to {:.2} m -- not enough to read",
        level[1],
        high[1]
    );
    assert!(
        low[1] < level[1] - 0.08,
        "aiming down moved the throwing hand from {:.2} m to {:.2} m",
        level[1],
        low[1]
    );

    // And the head goes with it, or she is shooting at something she is not
    // looking at.
    let head_level = joint_at(shooting(0.0), Joint::Head);
    let head_high = joint_at(shooting(40.0), Joint::Head);
    assert!(
        head_high[1] >= head_level[1] - 0.01,
        "the head dropped while the aim went up"
    );
}

#[test]
fn a_swing_is_drawn_at_the_angle_it_comes_out_at() {
    // Melee is tilted too, because melee happens in the air and on slopes. The
    // *dead zone* that keeps it level while you look slightly down at somebody
    // is the simulation's job and is tested there; by the time the pose sees
    // the angle it is the one the attack actually came out at, so the body
    // follows it.
    let swinging = |pitch: f32| PoseInput {
        aim_pitch: pitch.to_radians(),
        ..input_at(Action::Active { kind: 0, left: 1 }, 0.0, 40)
    };
    let level = joint_at(swinging(0.0), Joint::HandR);
    let high = joint_at(swinging(40.0), Joint::HandR);
    assert!(
        high[1] > level[1] + 0.08,
        "a swing aimed forty degrees up drew its hand at {:.2} m against {:.2} m level",
        high[1],
        level[1]
    );
}

#[test]
fn a_grounded_cast_is_not_tilted_by_the_aim() {
    // The other half of the rule. A pillar of flame comes out of the floor
    // wherever the crosshair put it, and the caster is gesturing at the place
    // rather than throwing anything along a line -- so looking down to place
    // one must not double her over.
    let casting = |pitch: f32| PoseInput {
        class: sim::Class::Elementalist,
        aim_pitch: pitch.to_radians(),
        ..input_at(Action::Active { kind: 2, left: 1 }, 0.0, 40)
    };
    assert_eq!(
        joint_at(casting(0.0), Joint::HandR),
        joint_at(casting(-40.0), Joint::HandR),
        "the fire pillar's cast followed the camera down"
    );
}

#[test]
fn the_opening_pitch_is_inside_the_neutral_zone() {
    // Where a match opens is the first thing anybody sees, and on this rig it
    // decides more than which way the camera faces: the eye rides further out
    // the further below the horizon you look, so the opening angle is what
    // makes the difference between seeing your own fighter standing in an arena
    // and seeing a patch of floor with your own shield across it.
    //
    // Both boundaries matter and for different reasons. Past `floor_from` the
    // view starts tilting toward your own feet, so a match would open pointed
    // at the ground. Above `neutral_to` the sphere starts travelling up to the
    // head and the eye comes in, so a match would open too close to see
    // yourself. Between them there is room to steer either way without
    // crossing anything, which is the whole point of resting in a zone rather
    // than on an edge.
    let z = zones();
    let opening = -z.start_pitch().to_degrees();
    let (floor, neutral) = (z.floor_from.to_degrees(), z.neutral_to.to_degrees());

    assert!(
        opening < floor,
        "a match opens at {opening:.0} degrees below level, past the floor zone at \
         {floor:.0} -- the view is tilted at your own feet before anybody has moved"
    );
    assert!(
        opening > neutral,
        "a match opens at {opening:.0} degrees below level, above the neutral zone at \
         {neutral:.0} -- the eye has come in and you cannot see your own fighter"
    );

    // Not on either edge, either. A knob nudged one degree should not change
    // which zone the game starts in.
    let margin = (floor - neutral) * 0.15;
    assert!(
        opening < floor - margin && opening > neutral + margin,
        "a match opens at {opening:.0} degrees, within a nudge of a zone boundary \
         ({neutral:.0} to {floor:.0})"
    );
}

#[test]
fn a_match_opens_showing_the_fighter_rather_than_the_floor() {
    // The property the number is for, rather than the number. At the opening
    // angle the eye has to be far enough back that the fighter is in front of
    // it and drawn, which is what "third person" means and is not true at every
    // pitch this rig allows -- near level the eye is close enough that the body
    // is faded out of the way.
    let (f, at) = settled(zones().start_pitch());
    // Flat distance, not one axis: the eye goes wherever the yaw sends it.
    let back = (0..3)
        .step_by(2)
        .map(|i| (f.eye[i] - at[i]).powi(2))
        .sum::<f32>()
        .sqrt();
    assert!(
        back > 1.0,
        "the eye opens {back:.2} m from the fighter, which is not a view of them"
    );
    assert_eq!(
        f.hidden,
        0.0,
        "the fighter is {:.0}% faded away at the angle the match opens at",
        f.hidden * 100.0
    );
}

// ---------------------------------------------------------------------------
// The Dual mage, off the floor
// ---------------------------------------------------------------------------

/// Her, standing still, floating or not.
fn dual(floating: bool) -> PoseInput {
    let mut input = input_at(Action::Free, 0.0, 61);
    input.class = sim::Class::DualMage;
    input.floating = floating;
    input
}

#[test]
fn floating_is_a_different_body_from_standing() {
    // The visible half of the reward for riding the edge of her bar. The
    // simulation half is that she moves faster (`sim::state::floating`), and the
    // two come off the same predicate on purpose -- a renderer that decided
    // this for itself could draw a walk at a float's speed.
    let standing = pose_for(dual(false));
    let hanging = pose_for(dual(true));
    assert_ne!(
        standing, hanging,
        "deep on her own bar she is drawn exactly as she is standing"
    );

    // **Pointed feet are the whole tell.** Positive ankle swing drops the toe;
    // a fighter on the floor has it near flat, because a heel that leaves the
    // ground reads as being about to step.
    let toes = |p: &view::pose::Pose, j| p.angles(j)[0];
    for foot in [Joint::FootL, Joint::FootR] {
        assert!(
            toes(&hanging, foot) > toes(&standing, foot) + 0.3,
            "her feet are no more pointed floating ({:.2}) than standing ({:.2})",
            toes(&hanging, foot),
            toes(&standing, foot)
        );
    }
    // And the knees stay soft rather than locking straight: an angel hangs,
    // she does not stand to attention in mid-air.
    for knee in [Joint::ShinL, Joint::ShinR] {
        assert!(
            hanging.angles(knee)[0] > 0.1,
            "her knees are straight while floating"
        );
    }
}

#[test]
fn a_floating_body_still_poses_from_state_alone() {
    // The rollback rule, asked of the two new clips. They loop off the
    // simulation frame like the idle does, so the answer has to be the same
    // every time for the same frame.
    for moving in [0.0, 4.0] {
        let mut input = dual(true);
        input.speed = moving;
        input.eased_speed = moving;
        input.stride = 0.37;
        assert_eq!(pose_for(input), pose_for(input));
    }
}

#[test]
fn a_struck_body_shudders_through_the_freeze_and_the_striker_does_not() {
    // The freeze holds both bodies still; what tells the two apart on screen is
    // that the one who was hit is seen to take it. Out on open floor, a step
    // apart, and the hammer, because it freezes longest.
    let mut w = sim::World::with_classes([sim::Class::Champion, sim::Class::Bulwark]);
    let y = w.players[0].pos.y;
    w.players[0].pos = sim::V3::new(sim::Fx::ZERO, y, sim::Fx::from_int(8));
    w.players[1].pos = sim::V3::new(sim::Fx::ratio(6, 5), y, sim::Fx::from_int(8));
    let mut shook = Vec::new();
    // Pressed once: held, the hammer is a charge (exploration 0015).
    for f in 0..80 {
        let press = if f == 0 { sim::Input::MIDDLE } else { 0 };
        w.advance([sim::Input::aimed(press, 0), sim::Input::aimed(0, 1 << 15)]);
        let struck = view::interp::shudder_of(&w.players[1]);
        let striker = view::interp::shudder_of(&w.players[0]);
        assert_eq!(striker, 0.0, "the body that landed the blow shook");
        if w.players[1].frozen > 0 {
            shook.push(struck);
        } else {
            assert_eq!(struck, 0.0, "the shudder outlasted the freeze");
        }
    }
    assert!(shook.len() > 2, "the hammer never landed");
    assert!(
        shook.windows(2).all(|p| p[0] * p[1] < 0.0),
        "the shudder does not alternate: {shook:?}"
    );
}

// ---------------------------------------------------------------------------
// On a ledge (2026-10-16)
// ---------------------------------------------------------------------------

fn on_a_ledge(grip: sim::state::Grip, clock: u8, since: u8, along: f32) -> PoseInput {
    PoseInput {
        grounded: false,
        ledge: Some(view::interp::Hold {
            grip,
            clock,
            length: 0,
            since,
            along,
            time: since as f32,
            rim: None,
        }),
        ..input_at(Action::Free, 0.0, 40)
    }
}

#[test]
fn a_body_on_a_ledge_hangs_shuffles_and_climbs_rather_than_falls() {
    use sim::state::Grip;
    use view::clips::Clip;
    // What is drawn is the clip with the body's own secondary motion over it
    // (`pose::secondary`), as everything is.
    let drawn = |clip: Clip, frame: u32| view::pose::secondary(clip.at(frame)).channels;
    let hang = pose_for(on_a_ledge(Grip::Hang, 30, 30, 0.0));
    assert_eq!(hang.channels, drawn(Clip::LedgeHang, 30));
    // The catch's settle is the hang too.
    let catch = pose_for(on_a_ledge(Grip::Catch, 3, 3, 0.0));
    assert_eq!(catch.channels, drawn(Clip::LedgeHang, 3));
    // Along the wall to her right plays the shuffle forward, to her left
    // backward.
    let right = pose_for(on_a_ledge(Grip::Hang, 30, 3, 1.5));
    assert_eq!(right.channels, drawn(Clip::LedgeShuffle, 3));
    let left = pose_for(on_a_ledge(Grip::Hang, 30, 3, -1.5));
    let len = Clip::LedgeShuffle.length() as u32;
    assert_eq!(left.channels, drawn(Clip::LedgeShuffle, len - 3));
    // The climb is on the simulation's clock, which counts from one.
    let climb = pose_for(on_a_ledge(Grip::Climb, 10, 60, 0.0));
    assert_eq!(climb.channels, drawn(Clip::LedgeClimb, 9));
    assert_ne!(climb.channels, Clip::JumpFall.at(0).channels);
}

#[test]
fn the_climb_is_as_long_as_the_simulation_says() {
    assert_eq!(
        view::clips::Clip::LedgeClimb.length(),
        sim::tuning::ledge_climb() as u16
    );
}

// ---------------------------------------------------------------------------
// On a wall (2026-10-20)
// ---------------------------------------------------------------------------

fn on_a_wall(left: bool, down: f32, kick: Option<f32>, frame: u32) -> PoseInput {
    PoseInput {
        grounded: false,
        air_frames: 40,
        rise: -down,
        wall: Some(view::interp::OnWall {
            left,
            turn: 0.0,
            down,
            kick,
            normal: [0.0, 0.0, -1.0],
            contact: [20.0, 3.0, 6.0],
        }),
        ..input_at(Action::Free, 0.0, frame)
    }
}

#[test]
fn a_body_on_a_wall_slide_is_pressed_to_it_rather_than_falling() {
    use view::clips::Clip;
    // What is drawn is the clip with the body's own secondary motion over it
    // (`pose::secondary`), as everything is.
    let drawn = |pose: view::pose::Pose| view::pose::secondary(pose).channels;
    // Held still on the face: the press, frame 0.
    let still = pose_for(on_a_wall(true, 0.0, None, 37));
    assert_eq!(still.channels, drawn(Clip::WallSlide.at(0)));
    assert_ne!(still.channels, drawn(Clip::JumpFall.at(0)));
    // Going down it fast: the stick and slip, on the simulation's frame.
    let fast = pose_for(on_a_wall(true, 8.0, None, 37));
    assert_eq!(fast.channels, drawn(Clip::WallSlide.at(37)));
    // A wall on her right is the same slide in the mirror.
    let right = pose_for(on_a_wall(false, 8.0, None, 37));
    assert_eq!(right.channels, drawn(Clip::WallSlide.at(37).mirrored()));
    // Each its own shape, and none of them the fall's, so going on to a wall
    // or changing which side of her it is on is a fade, not a cut.
    let shape = |i: PoseInput| view::play::pose_and_shape(i).1;
    let falling = PoseInput {
        wall: None,
        ..on_a_wall(true, 8.0, None, 37)
    };
    let shapes = [
        shape(falling),
        shape(on_a_wall(true, 8.0, None, 37)),
        shape(on_a_wall(false, 8.0, None, 37)),
        shape(on_a_wall(true, 0.0, Some(0.2), 37)),
    ];
    for (i, a) in shapes.iter().enumerate() {
        for b in &shapes[i + 1..] {
            assert_ne!(a, b, "{shapes:?}");
        }
    }
}

#[test]
fn a_kick_off_the_wall_is_drawn_by_how_far_off_it_she_is() {
    use view::clips::Clip;
    // What is drawn is the clip with the body's own secondary motion over it
    // (`pose::secondary`), as everything is.
    let drawn = |pose: view::pose::Pose| view::pose::secondary(pose).channels;
    // On the face, the kick's first frame; halfway out, a blend of the kick
    // into the flight it is handing over to.
    let on = pose_for(on_a_wall(true, 0.0, Some(0.0), 40));
    assert_eq!(on.channels, drawn(Clip::WallKick.at(0)));
    let half = pose_for(on_a_wall(true, 0.0, Some(0.5), 40));
    assert_ne!(half.channels, drawn(Clip::WallKick.at(0)));
    assert_ne!(half.channels, drawn(Clip::JumpFall.at(0)));
}

/// One fighter in the air against a wall facing `-z`, sliding, and the
/// world a frame on.
fn sliding_world(facing: sim::V3, along: i32) -> (World, World) {
    let mut w = World::with_classes([sim::Class::Champion; 2]);
    let p = &mut w.players[0];
    p.grounded = false;
    p.pos = sim::V3::new(
        sim::Fx::from_int(20),
        sim::Fx::from_int(3),
        sim::Fx::from_int(5),
    );
    p.vel = sim::V3::new(
        sim::Fx::from_int(along),
        sim::Fx::from_int(-3),
        sim::Fx::ZERO,
    );
    p.facing = facing;
    p.sliding = true;
    p.wall = sim::state::Wall {
        at: p.pos,
        normal: sim::V3::new(sim::Fx::ZERO, sim::Fx::ZERO, sim::Fx::from_int(-1)),
    };
    p.wall_since = 0;
    let prev = w.clone();
    w.frame += 1;
    (prev, w)
}

#[test]
fn a_slide_is_drawn_side_on_to_the_wall_the_way_she_is_going() {
    use sim::{Fx, V3};
    let into = V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE);
    // Facing into the wall (+z), going along it to +x.
    let (prev, cur) = sliding_world(into, 2);
    let on = interpolate(&prev, &cur, 1.0).players[0]
        .wall
        .expect("a sliding fighter is on the wall");
    assert!(on.kick.is_none());
    assert!((on.down - 3.0).abs() < 0.01, "{on:?}");
    // Drawn along the face the way she is going, +x: the facing's yaw (0)
    // plus the turn is a quarter turn.
    assert!((on.turn.sin() - 1.0).abs() < 1e-3, "{on:?}");
    // Going +x with the wall at +z, the wall is on her right: a body
    // facing +x has its left at -z.
    assert!(!on.left, "{on:?}");
    // Going the other way along it, the other way round.
    let (prev, cur) = sliding_world(into, -2);
    let other = interpolate(&prev, &cur, 1.0).players[0].wall.unwrap();
    assert!(other.left);
    assert!((other.turn.sin() + 1.0).abs() < 1e-3, "{other:?}");
    // Off the slide, nothing.
    let (prev, mut cur) = sliding_world(into, 2);
    cur.players[0].sliding = false;
    assert!(interpolate(&prev, &cur, 1.0).players[0].wall.is_none());
}

#[test]
fn a_wall_jump_is_a_kick_until_she_is_clear_of_the_face() {
    use sim::{Fx, V3};
    let (prev, mut cur) = sliding_world(V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE), 0);
    let p = &mut cur.players[0];
    p.sliding = false;
    p.wall_jumped = p.wall;
    p.wall_jumps = 1;
    p.wall_since = u8::MAX;
    p.vel = V3::new(Fx::ZERO, Fx::from_int(8), Fx::from_int(-5));
    // Half a metre off the face (out is -z).
    p.pos.z = p.pos.z.sub(Fx::ratio(1, 2));
    let kick = interpolate(&prev, &cur, 1.0).players[0].wall.unwrap();
    let off = kick.kick.expect("kicking");
    assert!((off - 0.5 / view::play::KICK_REACH).abs() < 0.01, "{off}");
    // Clear of it, the flight.
    cur.players[0].pos.z = cur.players[0].pos.z.sub(Fx::from_int(2));
    assert!(interpolate(&prev, &cur, 1.0).players[0].wall.is_none());
}

#[test]
fn the_drawn_body_turns_round_to_the_wall_rather_than_snapping() {
    let mut fade = view::play::Crossfade::default();
    let mut slide = on_a_wall(true, 3.0, None, 40);
    if let Some(w) = slide.wall.as_mut() {
        w.turn = std::f32::consts::FRAC_PI_2;
    }
    fade.pose(slide, 1.0 / 60.0);
    let first = fade.turn();
    assert!(first > 0.05 && first < 0.5, "{first}");
    for _ in 0..30 {
        fade.pose(slide, 1.0 / 60.0);
    }
    assert!((fade.turn() - std::f32::consts::FRAC_PI_2).abs() < 0.02);
    // Off the wall, back round to the facing.
    for _ in 0..30 {
        fade.pose(input_at(Action::Free, 0.0, 40), 1.0 / 60.0);
    }
    assert!(fade.turn().abs() < 0.02, "{}", fade.turn());
}

#[test]
fn legs_turn_round_when_the_run_does() {
    // Ahead and then straight back, and one side and then the other: the clip
    // under the body has to be the one for the way it is going. It was not,
    // for as long as the run back lasted (2026-12-26).
    use view::clips::Clip;
    let skeleton = view::pose::reference();
    for (first, then, clip) in [
        (Input::W, Input::S, Clip::RunBack),
        (Input::S, Input::W, Clip::RunForward),
        (Input::A, Input::D, Clip::RunRight),
        (Input::D, Input::A, Clip::RunLeft),
    ] {
        let mut w = World::with_classes([sim::Class::Champion, sim::Class::Bulwark]);
        let start = w.players[0].pos;
        w.players[1].pos.z = sim::Fx::from_raw(w.players[1].pos.z.raw() + (6 << 16));
        let mut fade = view::play::Crossfade::default();
        let mut worst: f32 = 0.0;
        for i in 0..80 {
            let before = w.clone();
            w.advance([
                Input::looking_at(if i < 30 { first } else { then }, 0, 0),
                Input::new(0),
            ]);
            let frame = view::interpolate(&before, &w, 1.0);
            let input = view::play::PoseInput::of(&frame.players[0], w.players[0].class, &frame);
            let pose = fade.pose(input, 1.0 / 60.0);
            w.players[0].pos = start;
            // Half a second after it turned, the feet are that clip's.
            if i >= 60 {
                let want = clip.at_fractional(input.stride * clip.length() as f32);
                let feet = |p: &view::Pose| {
                    let skin = view::skeleton::solve(skeleton, p);
                    [Joint::FootL, Joint::FootR].map(|j| skin.origin[j.index()])
                };
                for (a, b) in feet(&pose).into_iter().zip(feet(&want)) {
                    worst = worst.max((a[0] - b[0]).hypot(a[2] - b[2]));
                }
            }
        }
        assert!(worst < 0.12, "{clip:?}: a foot {worst} m from its own clip");
    }
}
