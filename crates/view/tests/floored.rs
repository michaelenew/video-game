//! **A floored fighter is kept in the picture, and told when they can act.**
//!
//! The blind review of the first hunt's charge (2026-12-31): thrown back
//! toward the camera and lying under the animal, the fighter was under the
//! bottom edge of the frame, and nothing on the body said when the window
//! opened. `camera::FLOORED_BACK` opens the arm while the fall is on;
//! `view::cue` says the window, and only when it is open.

use sim::state::ImpactRecovery::{Airborne, None as Up, Prone, Rising};
use view::camera::{CameraRig, Framing, RigConfig, Surroundings};
use view::cue;

/// How far below the middle of the screen a point is, as a share of the
/// half-height of the frame: 1 is the bottom edge, more is off it.
fn below_middle(f: &Framing, at: [f32; 3], fov: f32) -> f32 {
    let d = [at[0] - f.eye[0], at[1] - f.eye[1], at[2] - f.eye[2]];
    let w = [
        f.look_at[0] - f.eye[0],
        f.look_at[1] - f.eye[1],
        f.look_at[2] - f.eye[2],
    ];
    let pitch = |v: [f32; 3]| v[1].atan2(v[0].hypot(v[2]));
    (pitch(w) - pitch(d)).tan() / (fov * 0.5).tan()
}

/// A fighter settled at the origin looking along +x is thrown four metres
/// back toward the camera and a little up; the frame after a few ticks.
fn thrown(floored: bool, ticks: usize) -> (Framing, [f32; 3]) {
    let cfg = RigConfig::default();
    let mut rig = CameraRig::new(cfg);
    for _ in 0..120 {
        rig.update(1.0 / 60.0, [0.0; 3], 0.0, -0.3);
    }
    let body = [-4.0, 1.0, 0.0];
    let around = Surroundings {
        floored,
        ..Default::default()
    };
    let mut f = rig.update_around(1.0 / 60.0, body, 0.0, -0.3, around);
    for _ in 0..ticks {
        f = rig.update_around(1.0 / 60.0, body, 0.0, -0.3, around);
    }
    (f, [body[0], body[1] + 0.9, body[2]])
}

#[test]
fn the_camera_keeps_a_floored_fighter_in_frame() {
    let fov = RigConfig::default().fov;
    for ticks in [6, 20, 60] {
        let (held, at) = thrown(true, ticks);
        let (plain, _) = thrown(false, ticks);
        let (h, p) = (below_middle(&held, at, fov), below_middle(&plain, at, fov));
        eprintln!("ticks {ticks}: floored {h:.2} plain {p:.2}");
        assert!(
            h < 0.95,
            "after {ticks} ticks the body is at {h} of the half-frame down"
        );
        assert!(h < p, "opening the arm must help, {h} vs {p}");
    }
}

#[test]
fn the_arm_opens_and_closes_by_easing_not_by_a_jump() {
    let mut rig = CameraRig::new(RigConfig::default());
    let mut last = 0.0;
    for _ in 0..30 {
        rig.update(1.0 / 60.0, [0.0; 3], 0.0, -0.3);
    }
    assert_eq!(rig.floored_fraction(), 0.0);
    let down = Surroundings {
        floored: true,
        ..Default::default()
    };
    for _ in 0..90 {
        rig.update_around(1.0 / 60.0, [0.0; 3], 0.0, -0.3, down);
        let now = rig.floored_fraction();
        assert!(now - last < 0.25, "a step of {}", now - last);
        last = now;
    }
    assert!(last > 0.99);
    for _ in 0..120 {
        rig.update_around(1.0 / 60.0, [0.0; 3], 0.0, -0.3, Surroundings::default());
        let now = rig.floored_fraction();
        // Quick on the way out by design: the drawn eye must be back on the
        // aimed-from one within a few ticks of the fighter being free.
        assert!(last - now < 0.45, "a step of {}", last - now);
        last = now;
    }
    assert!(last < 0.01);
}

#[test]
fn the_cue_is_on_exactly_when_the_window_is_open() {
    for impact in [
        Up,
        Rising,
        Airborne { can_recover: false },
        Prone { can_recover: false },
    ] {
        assert_eq!(cue::of(impact, None), None, "{impact:?}");
        assert_eq!(cue::of(impact, Some(0)), None, "{impact:?} with a count");
    }
    for (impact, in_air) in [
        (Airborne { can_recover: true }, true),
        (Prone { can_recover: true }, false),
    ] {
        assert_eq!(cue::of(impact, None), None, "a window with no count");
        let c = cue::of(impact, Some(0)).expect("open");
        assert_eq!(c.in_air, in_air);
        assert!(c.flash() > 0.99, "a flash on the first frame");
        let late = cue::of(impact, Some(cue::FLASH_FRAMES + 30)).unwrap();
        assert_eq!(late.flash(), 0.0, "the flash is over");
        assert!(late.rim() > 0.3, "the rim is held while it is open");
        assert!(c.flash_radius() < late.flash_radius());
    }
}
