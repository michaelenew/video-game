//! **The captain answers a newcomer, shown** (the four blind walks,
//! 2027-01-02: three of four "stood 3 m from the captain and nothing
//! happened", two never found the hunt). A Recruit who comes within
//! [`REACH`] of him, once, gets a turn toward them and an arm thrown out
//! toward the saddle where the hunt is, held a couple of seconds, then down:
//! the story is that they came in with the caravan and the hunters, and he
//! points them to the herd. No text, no mark: the gesture is the answer.
//!
//! **It is made again** (2027-01-02, the coordinator: the first was too small
//! to read from where a player first sees it): each time the newcomer comes
//! within [`REACH`] of him while the hunt is unwon, once per approach, and
//! re-armed when they are past [`LEAVE`]. The body comes round to the road in
//! three-quarter profile, so the arm is seen along its length, held three
//! seconds with a jab, and he steps a pace toward the road.
//!
//! Drawn only. It is never in the simulation (nothing in the game changes
//! with it), so it keeps to the renderer's own [`Camp`](super::Camp): the
//! frame it began on, once per camp. Everything here is a function of the
//! frame and of two positions.

use super::{NECK, wrap};
use view::Pose;

/// Within this, metres, a newcomer is answered.
pub const REACH: f32 = 8.0;
/// Farther than this, metres, a newcomer has left, and he will answer the next
/// approach.
pub const LEAVE: f32 = 14.0;
/// Frames the body takes to come round and the arm out, how long it is held,
/// how long it takes to come down: a little over three and a half seconds at
/// sixty frames a second.
pub const RISE: f32 = 30.0;
pub const HOLD: f32 = 150.0;
pub const FALL: f32 = 30.0;
/// How far the chest stays turned from the way, radians, toward the left of
/// it: the body is seen three-quarters on and the arm out along its length,
/// rather than a back with an arm pointing into the screen.
pub const SIDE: f32 = 0.9;
/// A pace toward the road, metres.
pub const STEP: f32 = 0.7;

/// How far out the gesture is, `0..=1`, `age` frames after it began: eased in,
/// held, eased out; nothing before it and nothing after.
pub fn envelope(age: f32) -> f32 {
    let smooth = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    if age <= 0.0 || age >= RISE + HOLD + FALL {
        return 0.0;
    }
    smooth(age / RISE) * smooth((RISE + HOLD + FALL - age) / FALL)
}

/// Whether the gesture begins now: a newcomer (`newcomer`: a Recruit, the hunt
/// laid and not yet won) is within [`REACH`], metres, and this approach has
/// not been answered (`begun`).
pub fn due(newcomer: bool, gap: f32, begun: bool) -> bool {
    newcomer && !begun && gap < REACH
}

/// Whether this approach is still the one answered: it lasts until the newcomer
/// is past [`LEAVE`] (or is no newcomer), and then the next one is answered.
pub fn answered(begun: bool, newcomer: bool, gap: f32) -> bool {
    begun && newcomer && gap < LEAVE
}

/// The captain's body and head, radians off where he stands facing, while the
/// arm is out `env`: the body comes round to `aim` (the way to the hunt) and the
/// head stays on the newcomer at `off`, as far as the neck lets it. With `env`
/// nought it is what it was.
pub fn turns(env: f32, head: f32, body: f32, aim: f32, off: f32) -> (f32, f32) {
    let body_now = wrap(body + wrap(aim + SIDE - body) * env);
    let head_to = wrap(off - body_now).clamp(-NECK.to_radians(), NECK.to_radians());
    (head + wrap(head_to - head) * env, body_now)
}

/// The arm thrown out toward the way, a little above level and straight, the
/// body leaning into it, with a jab every second and a half while it is held
/// (`age` frames from the start), `env` of the way from what the pose was.
pub fn point(pose: Pose, env: f32, age: f32) -> Pose {
    let jab = (age / 45.0 * std::f32::consts::TAU).sin().max(0.0) * env;
    let out = pose
        .spine(6.0, 0.0, 0.0)
        .shoulder_r(104.0 + 8.0 * jab, SIDE.to_degrees() + 4.0 * jab, 0.0)
        .elbow_r(2.0)
        .wrist_r(0.0, 0.0, 0.0);
    pose.blend(&out, env)
}

/// Where he stands while it lasts: `STEP` metres along `way` (a unit flat
/// direction), `env` of the way there.
pub fn stepped(at: bevy::math::Vec3, way: bevy::math::Vec2, env: f32) -> bevy::math::Vec3 {
    at + bevy::math::Vec3::new(way.x, 0.0, way.y) * (STEP * env)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arm_comes_out_is_held_and_goes_back() {
        assert_eq!(envelope(-5.0), 0.0);
        assert_eq!(envelope(0.0), 0.0);
        assert!(envelope(RISE * 0.5) > 0.0 && envelope(RISE * 0.5) < 1.0);
        assert!((envelope(RISE + HOLD * 0.5) - 1.0).abs() < 1e-6);
        assert!(envelope(RISE + HOLD + FALL * 0.5) < 1.0);
        assert_eq!(envelope(RISE + HOLD + FALL), 0.0);
        assert_eq!(envelope(10_000.0), 0.0);
        // Three and a half seconds of it, held for three.
        assert!(envelope(110.0) > 0.99 && envelope(RISE + HOLD + FALL) == 0.0);
        const { assert!((RISE + HOLD + FALL) / 60.0 >= 3.5) };
    }

    #[test]
    fn it_begins_once_for_a_newcomer_within_reach_and_for_nobody_else() {
        assert!(due(true, REACH - 0.1, false));
        assert!(!due(true, REACH + 0.1, false));
        assert!(!due(true, 2.0, true), "once");
        assert!(!due(false, 2.0, false), "a class is no newcomer");
    }

    #[test]
    fn each_approach_is_answered_once_and_the_next_again() {
        // Walks in: answered; lingers in the gap between: not again.
        assert!(answered(true, true, REACH - 1.0));
        assert!(answered(true, true, LEAVE - 1.0), "between the two, still");
        assert!(!due(true, REACH - 1.0, answered(true, true, LEAVE - 1.0)));
        // Past LEAVE it is re-armed; the next approach begins it again.
        assert!(!answered(true, true, LEAVE + 1.0));
        assert!(due(true, REACH - 1.0, answered(true, true, LEAVE + 1.0)));
        // A class (the hunt won, a plate or a new class) answers nothing, and
        // re-arms.
        assert!(!answered(true, false, 2.0));
        assert!(!due(false, 2.0, false));
    }

    #[test]
    fn he_steps_toward_the_road_and_back() {
        use bevy::math::{Vec2, Vec3};
        let at = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(stepped(at, Vec2::X, 0.0), at);
        let to = stepped(at, Vec2::X, 1.0);
        assert!((to.x - 1.0 - STEP).abs() < 1e-5 && to.y == 2.0 && to.z == 3.0);
    }

    #[test]
    fn he_turns_to_the_way_while_his_head_stays_on_the_newcomer() {
        let (head, body) = turns(0.0, 0.3, 0.1, 2.0, 0.5);
        assert!((head - 0.3).abs() < 1e-5 && (body - 0.1).abs() < 1e-5);
        let (head, body) = turns(1.0, 0.3, 0.1, 2.0, 0.5);
        assert!(
            (body - (2.0 + SIDE)).abs() < 1e-5,
            "the body faces the way, three-quarters on: {body}"
        );
        // The newcomer is 1.5 rad to the side of where he now faces: the neck
        // gives what it can, 55 degrees.
        assert!(
            (head - (0.5f32 - 2.0 - SIDE).clamp(-0.96, 0.96)).abs() < 0.02,
            "{head}"
        );
    }
}
