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
        assert_eq!(cue::of(impact, None, 5), None, "{impact:?}");
        assert_eq!(cue::of(impact, Some(0), 5), None, "{impact:?} with a count");
    }
    // A window of `span` frames: frame `age` has `span - age` left.
    for span in [2u16, 20, 37] {
        for (impact, in_air) in [
            (Airborne { can_recover: true }, true),
            (Prone { can_recover: true }, false),
        ] {
            assert_eq!(cue::of(impact, None, span), None, "a window with no count");
            let at = |age: u16| cue::of(impact, Some(age), span - age).expect("open");
            let first = at(0);
            assert_eq!(first.in_air, in_air);
            // Wide at the open frame, snug on the last, shrinking every frame
            // in between, and at full strength throughout: it closes, it does
            // not fade.
            assert!((first.ring_radius() - cue::RING_WIDE).abs() < 1e-4);
            assert!((at(span - 1).ring_radius() - cue::RING_SNUG).abs() < 1e-4);
            for age in 1..span {
                assert!(
                    at(age).ring_radius() < at(age - 1).ring_radius(),
                    "span {span}: no smaller at {age}"
                );
                assert_eq!(at(age).ring(), first.ring(), "the ring dimmed at {age}");
            }
            assert!(first.ring() > 0.99, "bright from the first frame");
        }
    }
}

#[test]
fn the_body_is_lit_while_down_and_brighter_when_it_may_act_and_never_when_free() {
    assert_eq!(cue::body(Up, None), 0.0, "a free fighter has no rim");
    assert_eq!(cue::body(Up, Some(3)), 0.0, "nor with a stale count");
    for impact in [
        Airborne { can_recover: false },
        Prone { can_recover: false },
        Rising,
    ] {
        assert_eq!(cue::body(impact, None), cue::BODY_DOWN, "{impact:?}");
    }
    for impact in [Airborne { can_recover: true }, Prone { can_recover: true }] {
        assert_eq!(cue::body(impact, Some(5)), cue::BODY_OPEN, "{impact:?}");
    }
    const { assert!(cue::BODY_OPEN > cue::BODY_DOWN && cue::BODY_DOWN > 0.0) };
}

/// Perpendicular distance from `p` to the line through `a` along unit `d`.
fn off_the_line(p: [f32; 3], a: [f32; 3], d: [f32; 3]) -> f32 {
    let v = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let t = v[0] * d[0] + v[1] * d[1] + v[2] * d[2];
    let w = [v[0] - t * d[0], v[1] - t * d[1], v[2] - t * d[2]];
    (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt()
}

/// The widened arm opens along the line of sight, so the drawn eye is on the
/// same crosshair ray as the one the aim starts from, at every tick of the
/// fall and of the way out, and whatever the pitch: a shot fired at once
/// after rising leaves from where the reticle points.
#[test]
fn the_opened_arm_keeps_the_eye_on_the_crosshair_ray() {
    for pitch in [-0.5f32, -0.3, 0.0, 0.2] {
        let cfg = RigConfig::default();
        let (mut plain, mut held) = (CameraRig::new(cfg), CameraRig::new(cfg));
        let free = Surroundings::default();
        let down = Surroundings {
            floored: true,
            ..Default::default()
        };
        // The look is along +x (yaw 0), pitched.
        let look = [pitch.cos(), pitch.sin(), 0.0];
        let mut worst = 0.0f32;
        let mut opened = 0.0f32;
        for tick in 0..240 {
            let around = if (30..120).contains(&tick) {
                down
            } else {
                free
            };
            let p = plain.update_around(1.0 / 60.0, [0.0; 3], 0.0, pitch, free);
            let h = held.update_around(1.0 / 60.0, [0.0; 3], 0.0, pitch, around);
            worst = worst.max(off_the_line(h.eye, p.eye, look));
            opened = opened.max(
                ((h.eye[0] - p.eye[0]).powi(2)
                    + (h.eye[1] - p.eye[1]).powi(2)
                    + (h.eye[2] - p.eye[2]).powi(2))
                .sqrt(),
            );
        }
        // Looking up, the eye is already near the floor and has little room
        // to go back along the ray: it stays on the ray and opens less.
        if pitch <= 0.0 {
            assert!(
                opened > 1.0,
                "pitch {pitch}: the arm opened only {opened} m"
            );
        }
        assert!(
            worst < 0.15,
            "pitch {pitch}: the drawn eye was {worst} m off the crosshair ray"
        );
    }
}
