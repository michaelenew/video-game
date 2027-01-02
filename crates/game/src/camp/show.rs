//! **A veteran shows a Recruit what the class is** (the coordinator, 2027-01-02:
//! the advancement moment's checklist asks "has the player seen each of the
//! five classes do its signature thing, from their own camera, before
//! choosing?", and a veteran idling with a sword does not say it). A Recruit
//! who comes within [`REACH`] of one of the five gets the class's move once,
//! plainly bigger than anything a Recruit can do, and then the veteran goes
//! back to work; it is made again on the next approach, after the Recruit has
//! been past [`LEAVE`].
//!
//! Drawn only, like the captain's answer (`super::captain`): a function of the
//! frame the show began on and of two positions, kept in the renderer's own
//! [`Camp`](super::Camp), never in the simulation. It is made of what the
//! camp already has: the class's own joints bent (no clip is added) and the
//! pooled meshes (a ring, a rod, a cone, a ball, a cube) in the materials the
//! props are in. Nothing is drawn for anybody who is not a Recruit, nor during
//! the flash.
//!
//! Everything here is in the frame of the veteran's mark (`+z` the way it
//! faces) with `d`, the unit way the show is thrown: toward the Recruit, turned
//! [`ASIDE`] to the side so that nothing lands on them.

use bevy::math::{Quat, Vec3};
use sim::Class;
use view::Pose;

/// Within this, metres, a Recruit is shown.
pub const REACH: f32 = 7.0;
/// Beyond this, metres, the next approach is shown.
pub const LEAVE: f32 = 12.0;
/// How long the show lasts, frames: two and a half seconds at sixty a second.
pub const LENGTH: f32 = 150.0;
/// The frame of the blow, the throw, the rise: the wind up is before it.
pub const HIT: f32 = 42.0;
/// How far the thrown part is turned from the Recruit, radians.
pub const ASIDE: f32 = 0.75;
/// The most pieces a show is made of.
pub const PIECES: usize = 6;

/// Whether it begins now: a Recruit (`recruit`: the seat's class, and not in
/// the flash) is within [`REACH`] and this approach has not been shown.
pub fn due(recruit: bool, gap: f32, shown: bool) -> bool {
    recruit && !shown && gap < REACH
}

/// Whether this approach is still the one shown: until the Recruit is past
/// [`LEAVE`], or is a class.
pub fn shown(shown: bool, recruit: bool, gap: f32) -> bool {
    shown && recruit && gap < LEAVE
}

/// Frames since it began, if it is going on: nothing before and nothing after.
pub fn age(began: Option<f32>, frame: f32) -> Option<f32> {
    let a = frame - began?;
    (0.0..LENGTH).contains(&a).then_some(a)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The two weights of a show's body: the wind up (`0..=1`, coming in over the
/// first frames and giving way at [`HIT`]) and the blow (in over six frames,
/// held, then let go by the end).
pub fn weights(age: f32) -> (f32, f32) {
    let hit = smooth((age - HIT) / 6.0);
    let wind = smooth(age / (HIT - 6.0)) * (1.0 - hit);
    let blow = hit * (1.0 - smooth((age - 90.0) / 50.0));
    (wind, blow)
}

/// The unit flat way `heading` (radians off `+z` toward `+x`) points.
pub fn way(heading: f32) -> Vec3 {
    Quat::from_rotation_y(heading) * Vec3::Z
}

/// How far a veteran's body is moved from its mark, in the mark's frame (the
/// Reaver's dash out to her shadow, and back).
pub fn moved(class: Class, age: f32, heading: f32) -> Vec3 {
    if class != Class::ShadowReaver {
        return Vec3::ZERO;
    }
    let out = smooth((age - (HIT + 10.0)) / 8.0) * (1.0 - smooth((age - 104.0) / 8.0));
    way(heading) * (DASH * out)
}

/// How far the Reaver's dash goes, metres.
const DASH: f32 = 6.0;

/// Where her shadow stands, in the mark's frame and from where she now is:
/// `rest` beside her, thrown out past the end of the dash at the blow, and
/// back when she is.
pub fn shadow(age: f32, heading: f32, rest: Vec3) -> Vec3 {
    let out = smooth((age - HIT) / 6.0) * (1.0 - smooth((age - 104.0) / 8.0));
    let there = way(heading) * (DASH + 0.5);
    rest + (there - rest) * out - moved(Class::ShadowReaver, age, heading)
}

/// The class's joints bent for the show, `age` frames in: the wind up and then
/// the blow, each of the class's own.
pub fn pose(class: Class, base: Pose, age: f32) -> Pose {
    let (wind, blow) = weights(age);
    let (a, b) = match class {
        // The blade over her head in both hands, then brought down.
        Class::Champion => (
            base.spine(-12.0, 0.0, 0.0)
                .shoulders(168.0, 6.0, 0.0)
                .elbows(30.0),
            base.spine(24.0, 0.0, 0.0)
                .shoulders(46.0, 6.0, 0.0)
                .elbows(22.0)
                .knees(18.0),
        ),
        // Low, the hand out to the shadow, then thrown.
        Class::ShadowReaver => (
            base.spine(18.0, 0.0, 14.0)
                .knees(24.0)
                .shoulder_r(66.0, 34.0, 0.0)
                .elbow_r(50.0)
                .shoulder_l(30.0, 22.0, 0.0)
                .elbow_l(70.0),
            base.spine(8.0, 0.0, -16.0)
                .knees(10.0)
                .shoulder_r(96.0, 30.0, 0.0)
                .elbow_r(4.0)
                .shoulder_l(20.0, 40.0, 0.0)
                .elbow_l(60.0),
        ),
        // Hands low and open at the sides, then both thrown up and out.
        Class::Elementalist => (
            base.spine(10.0, 0.0, 0.0)
                .shoulders(16.0, 44.0, 0.0)
                .elbows(70.0)
                .knees(14.0),
            base.spine(-8.0, 0.0, 0.0)
                .shoulders(128.0, 26.0, 0.0)
                .elbows(10.0),
        ),
        // Bent over the pool, a hand down to it, then up.
        Class::BloodMage => (
            base.spine(20.0, 0.0, 6.0)
                .shoulder_r(34.0, 16.0, 0.0)
                .elbow_r(40.0)
                .shoulder_l(60.0, 40.0, 0.0)
                .elbow_l(30.0),
            base.spine(-8.0, 0.0, 0.0)
                .shoulder_r(150.0, 18.0, 0.0)
                .elbow_r(8.0)
                .shoulder_l(50.0, 50.0, 0.0)
                .elbow_l(30.0),
        ),
        // Across the chest, then both flung wide.
        Class::DualMage => (
            base.shoulders(76.0, -6.0, 0.0).elbows(104.0),
            base.shoulders(86.0, 66.0, 0.0).elbows(12.0),
        ),
        _ => return base,
    };
    base.blend(&a, wind).blend(&b, blow)
}

/// Where the class's sword lies while it is shown, as a direction out of the
/// hand, the blade's own `+y`; `along` is what it is at rest. The Champion only.
pub fn blade(class: Class, along: Vec3, age: f32) -> (Vec3, f32) {
    if class != Class::Champion {
        return (along, 1.0);
    }
    let (wind, blow) = weights(age);
    let up = Vec3::new(0.0, 1.0, 0.18).normalize();
    let down = Vec3::new(0.0, -0.62, 0.78).normalize();
    let dir = along.lerp(up, wind).lerp(down, blow).normalize();
    // Longer than a blade: the set piece is seen from across the yard.
    (dir, 1.0 + 0.5 * (wind + blow).min(1.0))
}

/// A piece's place, turn and size, in the mark's frame (`heading` the way it
/// is thrown, `at` the mark's own spot of the pool, the veteran standing
/// `moved` from her mark): or nothing, if it is not there now.
pub fn piece(class: Class, k: usize, age: f32, heading: f32) -> Option<(Vec3, Quat, Vec3)> {
    let d = way(heading);
    let p = Vec3::new(d.z, 0.0, -d.x);
    let since = age - HIT;
    let rise = |from: f32, up: f32, down: f32| {
        smooth((age - from) / up) * (1.0 - smooth((age - down) / 30.0))
    };
    match class {
        // A ring out over the ground from where the blade struck, and a
        // second behind it, and four chunks thrown up off it.
        Class::Champion => {
            let at = d * 2.4;
            match k {
                0 | 1 => {
                    let lag = k as f32 * 7.0;
                    let t = ((since - lag) / 34.0).clamp(0.0, 1.0);
                    if since - lag < 0.0 || t >= 1.0 {
                        return None;
                    }
                    let s = 1.0 + 14.0 * (1.0 - (1.0 - t).powi(2));
                    Some((
                        at + Vec3::Y * 0.06,
                        Quat::IDENTITY,
                        Vec3::new(s, 1.6 * (1.0 - t * 0.6), s),
                    ))
                }
                _ => {
                    let n = (k - 2) as f32;
                    let t = since / 36.0;
                    if !(0.0..1.0).contains(&t) {
                        return None;
                    }
                    let a = n * 1.6 + 0.4;
                    let out = Vec3::new(a.cos(), 0.0, a.sin()) * (0.9 + 0.5 * n) * t;
                    let up = 11.0 * t * (1.0 - t) * (1.0 + 0.3 * n);
                    Some((
                        at + out + Vec3::Y * up,
                        Quat::from_euler(bevy::math::EulerRot::XYZ, t * 5.0, t * 4.0, n),
                        Vec3::splat(0.6 * (1.0 - t * 0.5)),
                    ))
                }
            }
        }
        // Where she was, and the path she ran down.
        Class::ShadowReaver => {
            let dash = smooth((age - (HIT + 10.0)) / 8.0);
            let back = smooth((age - 104.0) / 8.0);
            let fade = 1.0 - smooth((age - 70.0) / 40.0);
            if dash <= 0.0 || back >= 1.0 {
                return None;
            }
            let quick = (dash * (1.0 - back)).max(0.0);
            match k {
                0..=2 => {
                    let lift = [0.35, 0.95, 1.55][k];
                    let width = [1.1, 0.7, 0.5][k] * fade.max(0.0);
                    let run = DASH * (1.0 - back);
                    Some((
                        d * (run * 0.5) + Vec3::Y * lift,
                        Quat::from_rotation_arc(Vec3::Z, d),
                        Vec3::new(width, width, run.max(0.01) * (0.4 + 0.6 * quick)),
                    ))
                }
                3 => Some((
                    Vec3::Y * 0.92,
                    Quat::IDENTITY,
                    Vec3::new(0.62, 1.66, 0.36) * (0.5 + 0.5 * fade.max(0.0)),
                )),
                _ => None,
            }
        }
        // Stone out of the floor three metres off, and two shorter either side.
        Class::Elementalist => {
            let (at, tall, wide, from, width_k) = match k {
                0 => (d * 3.0, 4.8, 1.6, HIT, 0.0),
                1 => (d * 2.4 + p * 2.0, 3.0, 1.1, HIT + 5.0, 0.0),
                2 => (d * 2.4 - p * 2.0, 3.0, 1.1, HIT + 8.0, 0.0),
                3 | 4 => {
                    let n = (k - 3) as f32;
                    let t = since / 40.0;
                    if !(0.0..1.0).contains(&t) {
                        return None;
                    }
                    let a = 0.9 + n * 2.4;
                    let out = Vec3::new(a.cos(), 0.0, a.sin()) * (0.7 + 0.4 * n) * t;
                    return Some((
                        d * 3.0 + out + Vec3::Y * (6.0 * t * (1.0 - t) + 0.2),
                        Quat::from_rotation_y(t * 6.0),
                        Vec3::splat(0.8 * (1.0 - t * 0.6)),
                    ));
                }
                _ => return None,
            };
            let _ = width_k;
            let h = tall * rise(from, 12.0, 100.0);
            (h > 0.02).then(|| {
                (
                    at + Vec3::Y * (h * 0.5),
                    Quat::from_rotation_y(k as f32),
                    Vec3::new(wide, h, wide),
                )
            })
        }
        // Three spikes out of the pool, and the pool flung wider.
        Class::BloodMage => {
            let pool = Vec3::new(0.3, 0.0, 0.75);
            match k {
                0..=2 => {
                    let (off, tall, wide, from) = [
                        (Vec3::ZERO, 4.4, 0.9, HIT),
                        (Vec3::new(1.2, 0.0, 0.2), 2.8, 0.6, HIT + 5.0),
                        (Vec3::new(-1.0, 0.0, 0.5), 2.4, 0.5, HIT + 9.0),
                    ][k];
                    let h = tall * rise(from, 7.0, 100.0);
                    (h > 0.02).then(|| {
                        (
                            pool + off + Vec3::Y * (h * 0.5),
                            Quat::IDENTITY,
                            Vec3::new(wide, h, wide),
                        )
                    })
                }
                3 => {
                    let r = rise(HIT - 4.0, 10.0, 104.0);
                    let s = 1.6 + 3.2 * r;
                    (r > 0.02)
                        .then(|| (pool + Vec3::Y * 0.04, Quat::IDENTITY, Vec3::new(s, 0.03, s)))
                }
                _ => None,
            }
        }
        // Six, a light and a dark in turn, each out along a wave.
        Class::DualMage => {
            let t = (since - 5.0 * k as f32) / 26.0;
            if !(0.0..1.0).contains(&t) {
                return None;
            }
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let far = 10.0 * t;
            let sway = side * 0.7 * (t * std::f32::consts::TAU).sin().abs().max(0.3);
            Some((
                d * far + p * sway + Vec3::Y * (1.4 + 0.5 * (t * 3.0).sin()),
                Quat::IDENTITY,
                Vec3::splat(0.85 * (1.0 - t * t)),
            ))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_begins_for_a_recruit_within_reach_once_and_is_made_again_after_leaving() {
        assert!(due(true, REACH - 0.1, false));
        assert!(!due(true, REACH + 0.1, false), "out of reach");
        assert!(!due(true, 2.0, true), "once an approach");
        assert!(!due(false, 2.0, false), "a class is shown nothing");
        assert!(shown(true, true, LEAVE - 0.1), "still the same approach");
        assert!(!due(true, 3.0, shown(true, true, LEAVE - 0.1)));
        assert!(!shown(true, true, LEAVE + 0.1), "left");
        assert!(due(true, 3.0, shown(true, true, LEAVE + 0.1)), "again");
        assert!(
            !shown(true, false, 3.0),
            "a class re-arms it and is shown nothing"
        );
    }

    #[test]
    fn it_lasts_its_length_and_is_nothing_before_or_after() {
        assert_eq!(age(None, 50.0), None);
        assert_eq!(age(Some(100.0), 99.0), None);
        assert_eq!(age(Some(100.0), 100.0), Some(0.0));
        assert_eq!(age(Some(100.0), 100.0 + LENGTH), None);
        const { assert!(LENGTH >= 120.0 && LENGTH <= 180.0) };
    }

    #[test]
    fn the_wind_up_gives_way_to_the_blow_and_the_body_is_its_own_again() {
        let (w, b) = weights(1.0);
        assert!(w < 0.1 && b == 0.0);
        let (w, b) = weights(HIT - 2.0);
        assert!(w > 0.9 && b == 0.0);
        let (w, b) = weights(HIT + 8.0);
        assert!(w == 0.0 && b > 0.95);
        let (w, b) = weights(LENGTH - 0.5);
        assert!(w == 0.0 && b < 0.02, "back at work: {b}");
    }

    #[test]
    fn each_class_has_its_own_show_and_only_the_five() {
        let base = view::Clip::Idle.at(0);
        for class in [
            Class::Champion,
            Class::ShadowReaver,
            Class::Elementalist,
            Class::BloodMage,
            Class::DualMage,
        ] {
            let there = (0..PIECES)
                .filter(|&k| piece(class, k, HIT + 16.0, 0.3).is_some())
                .count();
            assert!(there >= 3, "{class:?} has {there} pieces at its peak");
            assert!(
                (0..PIECES).all(|k| piece(class, k, LENGTH - 1.0, 0.3).is_none()),
                "{class:?} leaves something standing at the end"
            );
            // The pose at the blow is not the pose at rest.
            let at_rest = pose(class, base, 0.0);
            let peak = pose(class, base, HIT + 16.0);
            assert!(format!("{at_rest:?}") != format!("{peak:?}"), "{class:?}");
        }
        assert!((0..PIECES).all(|k| piece(Class::Recruit, k, HIT + 16.0, 0.0).is_none()));
    }

    #[test]
    fn the_reaver_runs_out_and_back_and_the_others_stay() {
        assert_eq!(moved(Class::ShadowReaver, 0.0, 0.0), Vec3::ZERO);
        let far = moved(Class::ShadowReaver, HIT + 30.0, 0.0);
        assert!((far.length() - 6.0).abs() < 0.01, "{far}");
        assert!(moved(Class::ShadowReaver, LENGTH - 1.0, 0.0).length() < 0.01);
        // Her shadow is where she is going, as seen from where she stands.
        let rest = Vec3::new(-1.3, 0.0, 0.4);
        assert!((shadow(0.0, 0.0, rest) - rest).length() < 1e-4);
        let thrown = shadow(HIT + 8.0, 0.0, rest);
        assert!(thrown.z > 1.0, "{thrown}");
        assert_eq!(moved(Class::Champion, HIT + 30.0, 0.0), Vec3::ZERO);
    }

    #[test]
    fn the_blade_goes_over_her_head_and_is_longer_than_a_blade() {
        let along = Vec3::new(0.30, -0.42, 0.86).normalize();
        let (up, long) = blade(Class::Champion, along, HIT - 2.0);
        assert!(up.y > 0.9 && long > 1.4);
        let (down, _) = blade(Class::Champion, along, HIT + 20.0);
        assert!(down.y < -0.4);
        assert_eq!(blade(Class::BloodMage, along, HIT), (along, 1.0));
    }
}
