//! **Wading, and the change between it and the swim**, drawn off the depth of
//! the water alone ([`Wade`]).
//!
//! ```text
//!   ankle to knee   knees lifted high, the swinging foot clear of the water.
//!   waist and over  legs pushed slowly through it, not lifted; arms held up
//!                   and out; the trunk leaning in and turning with each step.
//!   over its head   from `water_swim_from`, standing eases into the swim over
//!                   [`EASE`] metres more of depth.
//! ```
//!
//! The feet keep the walk's own places along the ground, which run on
//! `Player::stride`, so nothing slides; only their height is changed. The
//! whole of it is a function of the input: no clock of its own.

use std::f32::consts::TAU;

use crate::ik;
use crate::math::{self, V3};
use crate::play::PoseInput;
use crate::pose::{Pose, reference};
use crate::skeleton::{Joint, solve};

/// The water a fighter is in, metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wade {
    /// The surface over the ground (or the stone) under it.
    pub depth: f32,
    /// The surface over its feet: the same while it walks, less or more while
    /// the simulation holds or drops a swimmer.
    pub sunk: f32,
}

/// Metres of depth past `water_swim_from` over which standing becomes
/// swimming. **Small**: from that depth the simulation holds her at the
/// surface, walking nowhere. It was a metre, and in the Underfall's two
/// metres of lake a swimmer was drawn half walking, upright with her legs
/// striding.
pub const EASE: f32 = 0.2;

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn swim_from() -> f32 {
    sim::tuning::water_swim_from().to_f32_for_render()
}

/// How far into the swim this depth is: nought standing, one swimming.
pub fn swum(wade: Wade) -> f32 {
    smooth((wade.depth - swim_from()) / EASE)
}

/// How far into the swim an input is: its depth's share, or all of it for a
/// swimmer with no water told (`Wade` is `None`).
pub fn swim_share(input: &PoseInput) -> f32 {
    if !input.swimming {
        return 0.0;
    }
    input.wade.map_or(1.0, swum)
}

/// The walk (or the stand) `walk`, as it is taken in this water.
pub fn over(input: &PoseInput, wade: Wade, walk: Pose) -> Pose {
    let d = wade.depth.min(swim_from());
    let any = smooth((d - 0.08) / 0.3);
    if any <= 0.0 {
        return walk;
    }
    let scale = crate::skeleton::build_for(input.class).scale.max(0.1);
    let skeleton = reference();
    // High knees: in from the ankle, gone again by the waist.
    let knee = any * (1.0 - smooth((d - 0.55) / 0.4));
    let push = smooth((d - 0.55) / 0.4);
    let arms = smooth((d - 0.55) / 0.5);
    let moving = (input.eased_speed / 1.2).clamp(0.0, 1.0);
    let step = (input.stride * TAU).sin();

    // The feet where the walk has them, before anything moves the hips.
    let was = solve(skeleton, &walk);
    let rest = solve(skeleton, &Pose::rest()).origin[Joint::FootL.index()][1];

    let mut body = walk;
    body.channels[1] -= 0.07 * push;
    let lean = (6.0 * knee + 15.0 * push) * moving + 3.0 * push;
    let turn = (5.0 * knee + 11.0 * push) * moving * step;
    let mut add = |j: Joint, c: usize, v: f32| body.set_degrees(j, c, body.degrees(j, c) + v);
    add(Joint::Root, 0, lean * 0.45);
    add(Joint::Spine, 0, lean * 0.55);
    add(Joint::Spine, 2, turn * 0.5);
    add(Joint::Chest, 2, turn * 0.5);
    add(Joint::Head, 0, -lean * 0.7);

    let mut legs = body;
    for (left, foot) in [(true, Joint::FootL), (false, Joint::FootR)] {
        let at = was.origin[foot.index()];
        // How far off the ground the walk already has this foot: the one
        // swinging through.
        let swing = smooth((at[1] - rest) / 0.16);
        // Clear of the water, as far as a knee can lift it.
        let clear = (d / scale + 0.1).min(0.55).max(at[1]);
        let high = at[1] + (clear - at[1]) * swing * knee * moving;
        let low = rest + (high - rest) * (1.0 - 0.75 * push);
        ik::foot_to(&mut legs, skeleton, left, [at[0], low, at[2]]);
    }
    let mut out = body.blend(&legs, any);

    if arms > 0.0 {
        let mut up = out;
        let skin = solve(skeleton, &up);
        for (left, upper, side) in [(true, Joint::ArmL, -1.0f32), (false, Joint::ArmR, 1.0)] {
            let shoulder = skin.origin[upper.index()];
            // Just over the water, but no higher than the shoulders.
            let y = (d / scale + 0.14).min(shoulder[1] + 0.04);
            let target: V3 = [
                shoulder[0] + side * (0.34 + 0.03 * step),
                y,
                shoulder[2] + 0.16 - side * 0.13 * step * moving,
            ];
            let elbow = math::normalize_or([side, -0.5, -0.5], [0.0, -1.0, 0.0]);
            ik::hand_to_near(&mut up, skeleton, left, target, elbow);
        }
        out = crate::play::same_reading(out, &up).blend(&up, arms);
    }
    // A swimmer not yet on its feet (or just off them) stands where the bed
    // would have it, whatever height the simulation holds it at.
    let held = smooth((d - 1.0) / 0.3) * (wade.sunk - d).clamp(-0.4, 0.4);
    out.channels[1] += held / scale;
    out.clamped(skeleton)
}

/// Standing eased into swimming, `share` of the way. The body is the two
/// poses blended; **the hands are blended where they are**, and the arms
/// found again, because an arm held up and an arm coming over in a stroke
/// blended angle by angle goes the long way round between them.
pub fn ease(wading: Pose, swim: Pose, share: f32) -> Pose {
    let skeleton = reference();
    let mut out = crate::play::same_reading(wading, &swim).blend(&swim, share);
    let (a, b) = (solve(skeleton, &wading), solve(skeleton, &swim));
    for (left, upper, hand) in [
        (true, Joint::ArmL, Joint::HandL),
        (false, Joint::ArmR, Joint::HandR),
    ] {
        let (s, h) = (upper.index(), hand.index());
        let from = math::sub(a.origin[h], a.origin[s]);
        let to = math::sub(b.origin[h], b.origin[s]);
        let rel: V3 = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * share);
        let was = ik::elbow_of(&wading, skeleton, left);
        let is = ik::elbow_of(&swim, skeleton, left);
        let elbow: V3 = std::array::from_fn(|i| was[i] + (is[i] - was[i]) * share);
        let shoulder = solve(skeleton, &out).origin[s];
        ik::hand_to_near(&mut out, skeleton, left, math::add(shoulder, rel), elbow);
    }
    out
}
