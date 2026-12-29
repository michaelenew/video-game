//! **The dying hunter's pose** on the Underfall's wake ledge: half lying on
//! one hip, propped on one elbow, legs trailing back, head turned to the
//! recruit, the other arm out along the way to go. A function of the
//! simulation's frame and nothing else: only the breath and the pointing
//! arm move.
//!
//! Everything here is in the **hunter's frame**: the origin on the ground
//! under the hips, `+y` up, `+z` the flat way to what they point at, `+x`
//! toward the side the recruit wakes on.

use crate::ik;
use crate::math::{self, Quat, V3, add, normalize_or, scale, sub};
use crate::pose::Pose;
use crate::skeleton::{Joint, Skeleton, Skin, skeleton_for, solve};

/// How high the spine stands from the ground, radians.
const PITCH: f32 = 45.0;
/// How far the chest is tipped toward the ground from facing the recruit,
/// degrees; negative, turned a little to the roof.
const TIP: f32 = -8.0;
/// The hips' joint over the ground: lying on one of them.
const HIPS: f32 = 0.17;
/// The whole body is swung this far about the hips, head end toward the
/// recruit and legs away, degrees: lying straight back along the way they
/// point, the recruit looks up the length of them and they read as sitting.
const SWING: f32 = 36.0;
/// One breath, in frames.
const BREATH: f32 = 250.0;
/// One sag and lift of the pointing arm, in frames.
const SAG: f32 = 410.0;

/// Where the body is and how it is held.
#[derive(Clone, Copy, Debug)]
pub struct Lie {
    /// Character space to the hunter's frame: `turn * p + at`.
    pub turn: Quat,
    pub at: V3,
    pub pose: Pose,
}

impl Lie {
    pub fn skeleton() -> Skeleton {
        skeleton_for(sim::scene::CLASSES[sim::scene::MAREN])
    }

    /// A point of character space in the hunter's frame.
    pub fn place(&self, p: V3) -> V3 {
        add(self.turn.rotate(p), self.at)
    }

    pub fn skin(&self) -> Skin {
        solve(&Self::skeleton(), &self.pose)
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A laboured breath, 0 empty to 1 full: a quick pull, held a moment with a
/// catch in it, let out slowly, and a wait.
pub fn breath(frame: f32) -> f32 {
    let p = (frame / BREATH).rem_euclid(1.0);
    if p < 0.22 {
        smooth(p / 0.22)
    } else if p < 0.34 {
        // The catch.
        1.0 - 0.12 * (std::f32::consts::PI * (p - 0.22) / 0.12).sin()
    } else if p < 0.82 {
        1.0 - smooth((p - 0.34) / 0.48)
    } else {
        0.0
    }
}

/// How far the pointing arm has sunk, 0 to 1.
pub fn sag(frame: f32) -> f32 {
    let p = (frame / SAG).rem_euclid(1.0);
    // Sinks slowly, is hauled back up.
    if p < 0.72 {
        smooth(p / 0.72)
    } else {
        1.0 - smooth((p - 0.72) / 0.28)
    }
}

/// The pose on `frame`: `aim` is what is pointed at and `watch` where the
/// recruit's eyes are, both in the hunter's frame.
pub fn lie(frame: f32, aim: V3, watch: V3) -> Lie {
    // Posed with the legs straight back, then swung as one: the mark and the
    // recruit are turned the other way first, so both are still looked at.
    let swing = Quat::from_y(math::deg(SWING));
    let back = swing.conjugate();
    let lie = straight(frame, back.rotate(aim), back.rotate(watch));
    Lie {
        turn: swing.mul(lie.turn),
        at: swing.rotate(lie.at),
        pose: lie.pose,
    }
}

fn straight(frame: f32, aim: V3, watch: V3) -> Lie {
    let sk = Lie::skeleton();
    let deg = math::deg;
    // Lay the body: the spine pitched up from the ground toward `+z`, then
    // rolled about itself until the chest faces `+x`, barely tipped.
    let u = [0.0, deg(PITCH).sin(), deg(PITCH).cos()];
    let turn = Quat::axis_angle(u, deg(90.0 - TIP)).mul(Quat::from_x(deg(90.0 - PITCH)));
    let at = sub([0.0, HIPS, 0.0], turn.rotate([0.0, sk.hip_height, 0.0]));
    let back = turn.conjugate();
    let into = |p: V3| back.rotate(sub(p, at));
    let out = |skin: &Skin, j: Joint| add(turn.rotate(skin.origin[j.index()]), at);

    let full = breath(frame);
    // The trunk on an empty chest, and with this much breath in it.
    let trunk = |full: f32| {
        Pose::rest()
            // Heaved up from the waist, away from the ground.
            .spine(-7.0, 9.0, -6.0)
            .chest(-8.0 - 5.0 * full, 5.0, -15.0)
            .clavicle_l(4.0, 6.0)
            .clavicle_r(30.0, 4.0 + 6.0 * full)
    };
    let mut pose = trunk(full);

    // The legs: knees and ankles put on the ground.
    let thigh = sk.bone(Joint::ThighL).length;
    let shin = sk.bone(Joint::ShinL).length;
    // The lower leg is the left slot's, the upper the right's.
    for (upper, knee_way, foot_way, knee_y, foot_y) in [
        (Joint::ThighL, [0.34, -1.0], [-0.22, -0.98], 0.075, 0.07),
        (Joint::ThighR, [0.90, -0.60], [-0.10, -1.0], 0.085, 0.07),
    ] {
        let skin = solve(&sk, &pose);
        let hip = out(&skin, upper);
        let knee = reach_floor(hip, knee_way, knee_y, thigh);
        let foot = reach_floor(knee, foot_way, foot_y, shin);
        let mid = scale(add(hip, foot), 0.5);
        ik::reach(
            &mut pose,
            &sk,
            upper,
            into(foot),
            back.rotate(sub(knee, mid)),
        );
    }

    // The arm propping them: elbow on the ground under the shoulder, forearm
    // along it toward the recruit. Both are put where the empty chest leaves
    // them, so breathing does not slide them.
    let skin = solve(&sk, &trunk(0.0));
    let shoulder = out(&skin, Joint::ArmL);
    let elbow = reach_floor(shoulder, [0.45, 0.9], 0.055, sk.bone(Joint::ArmL).length);
    let hand = reach_floor(elbow, [1.0, 0.25], 0.035, sk.bone(Joint::ForearmL).length);
    let mid = scale(add(shoulder, hand), 0.5);
    ik::reach(
        &mut pose,
        &sk,
        Joint::ArmL,
        into(hand),
        back.rotate(sub(elbow, mid)),
    );
    // Flat on its palm.
    pose = pose.wrist_l(-25.0, 0.0, 0.0);

    // The arm that points: from its own shoulder straight at the mark, a
    // little low and lifted again as they tire and try.
    let skin = solve(&sk, &pose);
    let shoulder = out(&skin, Joint::ArmR);
    let mut way = normalize_or(sub(aim, shoulder), [0.0, 0.0, 1.0]);
    way[1] += 0.075 - 0.11 * sag(frame) + 0.02 * full;
    let way = normalize_or(way, [0.0, 0.0, 1.0]);
    // The upper arm lifted up and out from the head, the forearm and hand
    // laid along the line: the hood would hide a straight arm from the
    // recruit, who sees it from behind.
    let lifted = normalize_or(
        add(add(scale(way, 0.55), [0.0, 0.55, 0.0]), [0.62, 0.0, 0.0]),
        way,
    );
    let elbow = add(shoulder, scale(lifted, sk.bone(Joint::ArmR).length));
    let hand = add(elbow, scale(way, sk.bone(Joint::ForearmR).length));
    // After the last order Maren lowers the hand holding her token.
    let until = sim::underfall::orders::QUIET as f32;
    let t = ((frame - until + 60.) / 60.).clamp(0., 1.);
    let t = t * t * (3. - 2. * t);
    let rest = add(shoulder, [0.22, -0.45, 0.21]);
    let hand = add(hand, scale(sub(rest, hand), t));
    let mid = scale(add(shoulder, hand), 0.5);
    ik::reach(
        &mut pose,
        &sk,
        Joint::ArmR,
        into(hand),
        back.rotate(sub(elbow, mid)),
    );

    // The head, turned to the recruit: the turn and the nod that take the
    // chest's forward to them, shared with the neck.
    let skin = solve(&sk, &pose);
    let head = out(&skin, Joint::Head);
    let want = skin.rot[Joint::Chest.index()]
        .conjugate()
        .rotate(back.rotate(normalize_or(sub(watch, head), [1.0, 0.0, 0.0])));
    let yaw = math::to_deg(want[0].clamp(-1.0, 1.0).asin());
    let nod = math::to_deg((-want[1]).atan2(want[2]));
    let pose = pose.neck(nod * 0.4 - 3.0 * full, -5.0, yaw * 0.4).head(
        nod * 0.55 - 2.0 * full,
        -7.0,
        yaw * 0.6,
    );

    Lie {
        turn,
        at,
        pose: pose.clamped(&sk),
    }
}

/// A point `length` from `from`, at height `y`, the flat way `way`: where a
/// bone's far end rests on the ground.
fn reach_floor(from: V3, way: [f32; 2], y: f32, length: f32) -> V3 {
    let drop = from[1] - y;
    let flat = (length * length - drop * drop).max(0.0).sqrt();
    let n = (way[0] * way[0] + way[1] * way[1]).sqrt();
    let p = [from[0] + way[0] / n * flat, y, from[2] + way[1] / n * flat];
    if drop.abs() <= length {
        p
    } else {
        add(
            from,
            scale(normalize_or(sub(p, from), [0.0, -1.0, 0.0]), length),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real mark and the wake spot, in the hunter's frame, near enough.
    const AIM: V3 = [0.0, -21.0, 528.0];
    const WATCH: V3 = [2.25, 1.6, -2.0];

    fn joint(l: &Lie, j: Joint) -> V3 {
        l.place(l.skin().origin[j.index()])
    }

    #[test]
    fn rests_on_the_ground_and_points_the_way() {
        for frame in [0.0, 40.0, 120.0, 300.0, 700.0] {
            let l = lie(frame, AIM, WATCH);
            let skin = l.skin();
            for j in crate::skeleton::JOINTS {
                let p = l.place(skin.origin[j.index()]);
                assert!(p[1] > -0.01, "{} under the ground: {p:?}", j.name());
                assert!(
                    p[0].abs() < 0.7 && p[2] < 1.2 && p[2] > -1.6,
                    "{}: {p:?}",
                    j.name()
                );
            }
            for j in [
                Joint::ShinL,
                Joint::ShinR,
                Joint::FootL,
                Joint::FootR,
                Joint::ForearmL,
                Joint::HandL,
            ] {
                let y = joint(&l, j)[1];
                assert!(y < 0.13, "{} off the ground: {y}", j.name());
            }
            let (s, h) = (joint(&l, Joint::ForearmR), joint(&l, Joint::HandR));
            let way = normalize_or(sub(h, s), [0.0; 3]);
            let want = normalize_or(sub(AIM, s), [0.0; 3]);
            let off = math::dot(way, want).acos().to_degrees();
            assert!(off < 12.0, "the forearm is {off} degrees off");
        }
    }

    #[test]
    fn lowers_the_token_at_the_last_order() {
        let until = sim::underfall::orders::QUIET;
        let hand = |f: u32| joint(&lie(f as f32, AIM, WATCH), Joint::HandR);
        assert!(hand(until - 60)[1] - hand(until)[1] > 0.30);
        for f in until - 60..=until {
            assert!(hand(f)[1] > 0.06);
            assert!(math::length(sub(hand(f), hand(f + 1))) < 0.035);
        }
    }

    #[test]
    fn faces_the_recruit() {
        let l = lie(0.0, AIM, WATCH);
        let skin = l.skin();
        let face = l
            .turn
            .rotate(skin.rot[Joint::Head.index()].rotate([0.0, 0.0, 1.0]));
        let head = joint(&l, Joint::Head);
        let off = math::dot(face, normalize_or(sub(WATCH, head), [0.0; 3]))
            .acos()
            .to_degrees();
        assert!(off < 25.0, "the face is {off} degrees off");
    }

    #[test]
    fn only_the_breath_and_the_arm_move() {
        let (a, b) = (lie(0.0, AIM, WATCH), lie(295.0, AIM, WATCH));
        for j in [Joint::Root, Joint::ShinL, Joint::FootR, Joint::HandL] {
            let moved = math::length(sub(joint(&a, j), joint(&b, j)));
            assert!(moved < 0.015, "{} moved {moved}", j.name());
        }
        let moved = math::length(sub(joint(&a, Joint::HandR), joint(&b, Joint::HandR)));
        assert!(moved > 0.02, "the arm hardly moved: {moved}");
        assert_eq!(lie(77.5, AIM, WATCH).pose, lie(77.5, AIM, WATCH).pose);
    }
}
