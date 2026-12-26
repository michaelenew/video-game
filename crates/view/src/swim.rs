//! **The free swimmer**: a head-up crawl under way, treading water when still.
//!
//! The arms are placed by where the hands go, not by shoulder angles: a crawl
//! is a path -- in ahead, down and back under the body, out past the hip, and
//! forward **over** the water with the elbow high -- and [`ik::hand_to_near`]
//! finds the arm that puts the hand on it. Under way the phase is the
//! simulation's own stride (`Player::stride`, one stroke of both arms a
//! cycle), so the arms keep time with the way made, stop with the body and
//! redraw the same after a rollback. Treading sculls on the simulation's frame.
//!
//! Everything is laid out in the reference body's metres: a pose's hip offset
//! is scaled by the build when it is solved, so the surface is `water_float`
//! over the build's scale.

use std::f32::consts::TAU;

use crate::ik;
use crate::math::{self, V3};
use crate::play::PoseInput;
use crate::pose::{Pose, reference};
use crate::skeleton::{Joint, solve};

/// Frames to one scull of a body treading water. Divides any run of frames
/// cleanly enough: the clock is the simulation's own `u32`.
const TREAD_FRAMES: u32 = 96;

/// Beats of the legs to one stroke of the arms.
const KICKS: f32 = 3.0;

/// The speeds, in metres a second, between which treading turns into the
/// crawl. Wide, so that a swimmer starting and stopping eases over the whole
/// of the change of speed rather than holding a frozen stroke until the end.
const GOING: (f32, f32) = (0.3, 3.5);

/// A point of the hand's path: where in the stroke, the hand from its own
/// shoulder (out from the body, up, forward), and which way the elbow sticks.
type Key = (f32, V3, V3);

/// The right hand's path over one stroke. Nought is the hand going in, ahead.
///
/// **The hand holds the water while the body passes it**: from the catch to
/// the push it goes back as far as the swimmer goes on
/// (`tuning::water_stroke` a stroke), so a long glide and a quick pull.
const STROKE: [Key; 9] = [
    // In, and reaching.
    (0.00, [0.04, -0.02, 0.48], [0.8, 0.5, 0.0]),
    // Long ahead while the other arm comes over: the glide.
    (0.12, [0.02, -0.21, 0.51], [0.9, 0.4, 0.0]),
    // The catch: down, the elbow staying high.
    (0.22, [0.02, -0.25, 0.45], [1.0, 0.2, 0.0]),
    // The pull, under the chest.
    (0.32, [-0.04, -0.41, 0.08], [1.0, -0.1, -0.1]),
    // The push, past the hip.
    (0.42, [0.08, -0.31, -0.30], [0.7, 0.1, -0.7]),
    // Out of the water, elbow first.
    (0.54, [0.24, -0.02, -0.30], [0.5, 0.7, -0.6]),
    // Over the water, out to the side, the hand under the elbow.
    (0.68, [0.44, 0.14, -0.04], [0.3, 1.0, -0.2]),
    (0.82, [0.34, 0.17, 0.27], [0.6, 1.0, -0.1]),
    (0.93, [0.14, 0.11, 0.45], [0.8, 0.8, 0.0]),
];

/// The share of the stroke, from and to, over which the hand is out of the
/// water.
pub const RECOVERY: (f32, f32) = (0.55, 0.94);

/// The hand and elbow at `u` of the stroke: a smooth closed curve through
/// [`STROKE`].
fn hand(u: f32) -> (V3, V3) {
    let n = STROKE.len();
    let u = u.rem_euclid(1.0);
    let i = STROKE.iter().rposition(|k| k.0 <= u).unwrap_or(0);
    let at = |j: usize| STROKE[j % n];
    let (a, b) = (at(i), at(i + 1));
    let span = (b.0 - a.0).rem_euclid(1.0);
    let t = (u - a.0) / span;
    let (before, after) = (at(i + n - 1), at(i + 2));
    let curve = |p: fn(&Key) -> V3| -> V3 {
        std::array::from_fn(|c| {
            // Slopes per unit of the stroke, so uneven keys keep one speed.
            let m0 = (p(&b)[c] - p(&before)[c]) / (b.0 - before.0).rem_euclid(1.0);
            let m1 = (p(&after)[c] - p(&a)[c]) / (after.0 - a.0).rem_euclid(1.0);
            let (t2, t3) = (t * t, t * t * t);
            p(&a)[c] * (2.0 * t3 - 3.0 * t2 + 1.0)
                + m0 * span * (t3 - 2.0 * t2 + t)
                + p(&b)[c] * (-2.0 * t3 + 3.0 * t2)
                + m1 * span * (t3 - t2)
        })
    };
    (curve(|k| k.1), curve(|k| k.2))
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// How far into the crawl a swimmer going at `speed` is, nought to one.
pub fn going(speed: f32) -> f32 {
    let t = ((speed - GOING.0) / (GOING.1 - GOING.0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The free swimmer's pose.
///
/// One construction from treading (`going` nought) to the crawl (one): the
/// hands are blended where they are, not the arms' angles, so the change
/// between them never takes an arm the long way round.
pub fn pose(input: &PoseInput) -> Pose {
    drawn(input, false)
}

/// **The swimmer with nothing else to do**: as [`pose`], and treading it
/// sits low, chin at the water, bobbing, and sculls wide at the surface --
/// seen from behind, a body keeping itself up and not one standing. A
/// swimmer who fights keeps [`pose`]'s hips, so a blow lands where it did.
pub fn free(input: &PoseInput) -> Pose {
    drawn(input, true)
}

fn drawn(input: &PoseInput, idle: bool) -> Pose {
    // Where the water really is over the feet: the line the simulation holds
    // a swimmer at, but for the moment it takes to get there.
    let float = sim::tuning::water_float().to_f32_for_render();
    let float = input.wade.map_or(float, |w| w.sunk.clamp(0.8, float + 0.4));
    let hip = reference().bone(Joint::Root).offset[1];
    let scale = crate::skeleton::build_for(input.class).scale.max(0.1);
    let surface = float / scale;
    let m = going(input.eased_speed);

    let scull = (input.sim_frame % TREAD_FRAMES) as f32 / TREAD_FRAMES as f32 * TAU;
    let (s, c) = scull.sin_cos();
    let u = input.stride;
    let turn = u * TAU;
    let kick = (turn * KICKS).sin();
    let roll = turn.sin();

    // The trunk near level under way and upright when still. The hips carry
    // half the lie and the spine and chest the rest: none bends far enough
    // alone. The head and neck give it back, so the face is up and forward.
    let lean = mix(8.0, 50.0, m);
    let bend = mix(0.0, 22.0, m);
    let chest = mix(0.0, 6.0, m);
    let hips_y = mix(
        surface - 0.50 + 0.025 * s + 0.03 * (2.0 * scull).sin(),
        surface - 0.14 + 0.015 * (turn * 2.0).sin(),
        m,
    );
    // Treading: the legs go round in turn, knees apart. Under way: they trail
    // level behind and beat.
    let thigh = |side: f32| mix(32.0 + 17.0 * side * s, -24.0 + 5.0 * side * kick, m);
    let knee = |side: f32| mix(74.0 + 23.0 * side * c, 8.0 + 7.0 * (1.0 - side * kick), m);
    let mut pose = Pose::rest()
        .hips(0.0, hips_y - hip, mix(0.0, -0.24, m))
        // Twist at the hips is the roll about the body's own length: the
        // shoulder whose arm comes over rises.
        .root(lean, 0.0, 13.0 * roll * m)
        .spine(bend, 0.0, 0.0)
        .chest(chest, 0.0, 5.0 * roll * m)
        .neck(mix(-2.0, -28.0, m), 0.0, 0.0)
        .head(mix(-4.0, -44.0, m), 0.0, -12.0 * roll * m)
        .hip_l(thigh(1.0), mix(23.0 + 8.0 * c, 4.0, m), 0.0)
        .hip_r(thigh(-1.0), mix(23.0 - 8.0 * c, 4.0, m), 0.0)
        .knee_l(knee(1.0))
        .knee_r(knee(-1.0))
        .ankles(mix(10.0, 45.0, m), 0.0, 0.0);

    // Idle and treading, the head is put at the water, whatever the build's
    // proportions: up on the push of each half of the scull, sinking between.
    if idle {
        let body = crate::skeleton::Skeleton::new(crate::skeleton::build_for(input.class));
        let head = solve(&body, &pose).origin[Joint::Head.index()][1];
        let want = float + 0.15 + 0.085 * (2.0 * scull).sin();
        pose.channels[1] += (want - head) / scale * (1.0 - m);
    }

    let skin = solve(reference(), &pose);
    for (left, upper, side) in [(true, Joint::ArmL, -1.0f32), (false, Joint::ArmR, 1.0)] {
        let shoulder = skin.origin[upper.index()];
        // Treading: the hands out to the sides, just under the surface,
        // sweeping apart and together -- wide enough to be seen doing it
        // from behind.
        let (still, still_elbow): (V3, V3) = if idle {
            // At the surface itself, far out, so both show past the body.
            let y = surface - 0.01 + 0.025 * c - shoulder[1];
            ([0.38 + 0.11 * s, y, 0.24 - 0.14 * c], [0.7, -0.7, -0.3])
        } else {
            (
                [0.33 + 0.11 * s, -0.13 + 0.04 * c, 0.24 - 0.09 * s],
                [0.5, -0.8, -0.4],
            )
        };
        let (go, elbow) = hand(u + if left { 0.5 } else { 0.0 });
        let at: V3 = std::array::from_fn(|i| mix(still[i], go[i], m));
        let out: V3 = std::array::from_fn(|i| mix(still_elbow[i], elbow[i], m));
        let target = math::add(shoulder, [at[0] * side, at[1], at[2]]);
        let elbow = [out[0] * side, out[1], out[2]];
        ik::hand_to_near(&mut pose, reference(), left, target, elbow);
    }
    pose.clamped(reference())
}
