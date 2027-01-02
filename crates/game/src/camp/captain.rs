//! **The captain answers a newcomer, shown** (the four blind walks,
//! 2027-01-02: three of four "stood 3 m from the captain and nothing
//! happened", two never found the hunt). A Recruit who comes within
//! [`REACH`] of him, once, gets a turn toward them and an arm thrown out
//! toward the saddle where the hunt is, held a couple of seconds, then down:
//! the story is that they came in with the caravan and the hunters, and he
//! points them to the herd. No text, no mark: the gesture is the answer.
//!
//! Drawn only. It is never in the simulation (nothing in the game changes
//! with it), so it keeps to the renderer's own [`Camp`](super::Camp): the
//! frame it began on, once per camp. Everything here is a function of the
//! frame and of two positions.

use super::{NECK, wrap};
use view::Pose;

/// Within this, metres, a newcomer is answered.
pub const REACH: f32 = 8.0;
/// Frames the arm takes to come out, how long it is held, how long it takes
/// to come down. About two seconds out and held, at sixty frames a second.
pub const RISE: f32 = 20.0;
pub const HOLD: f32 = 100.0;
pub const FALL: f32 = 30.0;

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
/// laid and not yet won) is within [`REACH`], metres, and it has not been made.
pub fn due(newcomer: bool, gap: f32, begun: bool) -> bool {
    newcomer && !begun && gap < REACH
}

/// The captain's body and head, radians off where he stands facing, while the
/// arm is out `env`: the body comes round to `aim` (the way to the hunt) and the
/// head stays on the newcomer at `off`, as far as the neck lets it. With `env`
/// nought it is what it was.
pub fn turns(env: f32, head: f32, body: f32, aim: f32, off: f32) -> (f32, f32) {
    let body_now = wrap(body + wrap(aim - body) * env);
    let head_to = wrap(off - body_now).clamp(-NECK.to_radians(), NECK.to_radians());
    (head + wrap(head_to - head) * env, body_now)
}

/// The arm thrown straight out ahead of the body, the other let go of its
/// roll, `env` of the way from what the pose was.
pub fn point(pose: Pose, env: f32) -> Pose {
    let out = pose
        .spine(-2.0, 0.0, 0.0)
        .shoulder_r(88.0, 2.0, 0.0)
        .elbow_r(4.0)
        .wrist_r(0.0, 0.0, 0.0);
    pose.blend(&out, env)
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
        // About two seconds of it, held.
        assert!(envelope(110.0) > 0.99 && envelope(200.0) == 0.0);
    }

    #[test]
    fn it_begins_once_for_a_newcomer_within_reach_and_for_nobody_else() {
        assert!(due(true, REACH - 0.1, false));
        assert!(!due(true, REACH + 0.1, false));
        assert!(!due(true, 2.0, true), "once");
        assert!(!due(false, 2.0, false), "a class is no newcomer");
    }

    #[test]
    fn he_turns_to_the_way_while_his_head_stays_on_the_newcomer() {
        let (head, body) = turns(0.0, 0.3, 0.1, 2.0, 0.5);
        assert!((head - 0.3).abs() < 1e-5 && (body - 0.1).abs() < 1e-5);
        let (head, body) = turns(1.0, 0.3, 0.1, 2.0, 0.5);
        assert!((body - 2.0).abs() < 1e-5, "the body faces the way: {body}");
        // The newcomer is 1.5 rad to the side of where he now faces: the neck
        // gives what it can, 55 degrees.
        assert!(
            (head - (0.5f32 - 2.0).clamp(-0.96, 0.96)).abs() < 0.02,
            "{head}"
        );
    }
}
