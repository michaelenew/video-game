//! **The hands on the edge** (`sim::state::hang_on`).
//!
//! The simulation holds a hanging body by its collision cylinder: feet
//! `tuning::ledge_depth` under the top, its middle a radius out from the face
//! and, where the rock comes out under the rim, up to `tuning::ledge_lean`
//! further (`sim::arena::Edge::out`). The clips are cut for one edge at one
//! distance, so their arms stop short of most of them. Here the edge is asked
//! for as it is ([`Rim::sample`]) and the pose is moved on to it
//! ([`hold`]): the palms on the lip, the shoulders under them, the body out
//! of the rock and the feet against the face where the face is in reach.
//!
//! Nothing here is kept between frames: a pose is a function of the snapshot
//! and the ground, so a rollback draws it again the same.

use crate::ik;
use crate::math::{self, V3};
use crate::pose::Pose;
use crate::skeleton::{Joint, Skeleton, aim_within, skeleton_for, solve};
use sim::arena::{Edge, Terrain};

/// How many places along the edge are asked for, and how far apart.
pub const LIPS: usize = 13;
const APART: f32 = 0.1;
/// How far under the top the face is asked for, in metres: at the shoulders,
/// the hips, the knees and the feet.
const DEPTHS: [f32; 4] = [0.4, 0.9, 1.4, 1.75];
/// The furthest out from the lip a face is looked for, and the furthest in.
const OUT: f32 = 1.5;
const IN: f32 = -0.7;

/// **The edge in her hands, in her own frame**: `+z` into the face, `+y` up,
/// from her feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rim {
    /// The lip, at [`APART`] metres along from [`LIPS`]` / 2` either way, in
    /// order of `x`.
    pub lip: [V3; LIPS],
    /// The first and last of `lip` with an edge under them: past them the
    /// edge has ended.
    pub ends: [u8; 2],
    /// How far the rock comes out from the lip at each of [`DEPTHS`]:
    /// below nought it is in under the rim.
    pub face: [f32; 4],
}

impl Rim {
    /// A straight edge over a sheer face, as far off and as high as a hang
    /// puts it: the middle case.
    pub fn straight(forward: f32, up: f32) -> Rim {
        Rim {
            lip: std::array::from_fn(|i| [along(i), up, forward]),
            ends: [0, LIPS as u8 - 1],
            face: [0.0; 4],
        }
    }

    /// The edge a body at `pos`, facing `facing`, holds at `edge`: the top is
    /// asked for where it ends, along it and under it, as the simulation asks
    /// (`Terrain::around`).
    pub fn sample(ground: &Terrain, edge: Edge, pos: [f32; 3], facing: [f32; 3]) -> Rim {
        let at = [
            crate::fx(edge.at.x),
            crate::fx(edge.at.y),
            crate::fx(edge.at.z),
        ];
        let n = [crate::fx(edge.normal.x), 0.0, crate::fx(edge.normal.z)];
        // Her own `+x`, facing the wall.
        let side = [-n[2], 0.0, n[0]];
        let turn = crate::body_turn([facing[0], facing[2]]).conjugate();
        let local = |p: V3| turn.rotate(math::sub(p, pos));
        // How far inside a `sim` step a top may stand and still be this edge.
        let step = crate::fx(sim::tuning::step_over());
        let mut rim = Rim::straight(0.0, 0.0);
        let mut found = [false; LIPS];
        for (i, seen) in found.iter_mut().enumerate() {
            let from = math::add(at, math::scale(side, along(i)));
            let top = |out: f32| top_at(ground, math::add(from, math::scale(n, out)), at[1], step);
            if let Some(out) = outermost(0.7, IN, |o| top(o).is_some()) {
                let p = math::add(from, math::scale(n, out));
                let y = top(out - 0.01).unwrap_or(at[1]);
                rim.lip[i] = local([p[0], y, p[2]]);
                *seen = true;
            }
        }
        // The run of the edge through the middle, or the whole of it at the
        // hold itself.
        let middle = LIPS / 2;
        if !found[middle] {
            rim.lip[middle] = local(at);
        }
        let mut ends = [middle, middle];
        while ends[0] > 0 && found[ends[0] - 1] {
            ends[0] -= 1;
        }
        while ends[1] + 1 < LIPS && found[ends[1] + 1] {
            ends[1] += 1;
        }
        for i in 0..LIPS {
            if i < ends[0] {
                rim.lip[i] = rim.lip[ends[0]];
            } else if i > ends[1] {
                rim.lip[i] = rim.lip[ends[1]];
            }
        }
        rim.ends = [ends[0] as u8, ends[1] as u8];
        let lip = rim.lip[middle];
        let back = crate::body_turn([facing[0], facing[2]]).rotate(lip);
        let lip_world = math::add(pos, back);
        for (slot, depth) in rim.face.iter_mut().zip(DEPTHS) {
            let rock = |out: f32| {
                let p = math::add(lip_world, math::scale(n, out));
                solid(ground, [p[0], lip_world[1] - depth, p[2]])
            };
            *slot = outermost(OUT, IN, rock).unwrap_or(IN);
        }
        rim
    }

    /// The lip at `x` across her, between the places asked for.
    pub fn at(&self, x: f32) -> V3 {
        let lo = self.lip[self.ends[0] as usize];
        let hi = self.lip[self.ends[1] as usize];
        if x <= lo[0] {
            return lo;
        }
        if x >= hi[0] {
            return hi;
        }
        for w in self.lip.windows(2) {
            if x >= w[0][0] && x <= w[1][0] && w[1][0] > w[0][0] {
                let mut t = (x - w[0][0]) / (w[1][0] - w[0][0]);
                // Where one rock ends beside another the edge jumps: a hand
                // is on one or the other, never between them.
                if (w[1][1] - w[0][1]).abs() > 0.03 || (w[1][2] - w[0][2]).abs() > 0.12 {
                    t = t.round();
                }
                return math::add(w[0], math::scale(math::sub(w[1], w[0]), t));
            }
        }
        lo
    }

    /// Level, into the face, square to the lip at `x`.
    pub fn inward(&self, x: f32) -> V3 {
        let (a, b) = (self.at(x - 0.12), self.at(x + 0.12));
        math::normalize_or([a[2] - b[2], 0.0, b[0] - a[0]], [0.0, 0.0, 1.0])
    }

    /// Where a palm lies on the lip at `x`: on it, a finger's breadth in,
    /// `lift` over it.
    fn palm(&self, x: f32, lift: f32) -> V3 {
        let on = math::add(self.at(x), math::scale(self.inward(x), 0.02));
        [on[0], on[1] + 0.02 + lift, on[2]]
    }

    /// How far the rock comes out from the lip `depth` metres under it.
    pub fn face_at(&self, depth: f32) -> f32 {
        let i = DEPTHS.iter().position(|d| depth <= *d);
        match i {
            Some(0) => self.face[0],
            Some(i) => {
                let t = (depth - DEPTHS[i - 1]) / (DEPTHS[i] - DEPTHS[i - 1]);
                self.face[i - 1] + (self.face[i] - self.face[i - 1]) * t
            }
            None => self.face[DEPTHS.len() - 1],
        }
    }
}

fn along(i: usize) -> f32 {
    (i as f32 - (LIPS / 2) as f32) * APART
}

/// The outermost `out`, from `from` in to `to`, where `there` holds.
fn outermost(from: f32, to: f32, there: impl Fn(f32) -> bool) -> Option<f32> {
    const STRIDE: f32 = 0.1;
    let mut out = from;
    while out >= to {
        if there(out) {
            let (mut inside, mut outside) = (out, (out + STRIDE).min(from));
            for _ in 0..5 {
                let mid = (inside + outside) * 0.5;
                if there(mid) {
                    inside = mid;
                } else {
                    outside = mid;
                }
            }
            return Some(inside);
        }
        out -= STRIDE;
    }
    None
}

fn sim_of(v: f32) -> sim::Fx {
    sim::Fx::from_raw((v * crate::FX) as i32)
}

/// The highest top over (x, z) within a step of `y`.
fn top_at(ground: &Terrain, p: V3, y: f32, step: f32) -> Option<f32> {
    let at = sim::V3::new(sim_of(p[0]), sim_of(y), sim_of(p[2]));
    let mut best = None;
    for s in ground.around(at, sim::Fx::ZERO) {
        let top = crate::fx(s.max.y);
        if (top - y).abs() <= step && s.over(at.x, at.z, sim::Fx::ZERO) {
            best = Some(best.map_or(top, |b: f32| b.max(top)));
        }
    }
    best
}

/// Is a point in rock: a solid, or the land.
pub fn solid(ground: &Terrain, p: V3) -> bool {
    let at = sim::V3::new(sim_of(p[0]), sim_of(p[1]), sim_of(p[2]));
    if crate::fx(ground.relief_at(at.x, at.z)) > p[1] + 0.02 {
        return true;
    }
    let (lo, hi) = (at.y, at.y.add(sim::Fx::from_raw(64)));
    ground.around(at, sim::Fx::ZERO).any(|s| {
        s.min.y.raw() < hi.raw()
            && s.max.y.raw() > lo.raw()
            && s.side_push(at.x, at.z, sim::Fx::ZERO, lo, hi).is_some()
    })
}

// ---------------------------------------------------------------------------
// The pose
// ---------------------------------------------------------------------------

/// How fast along the edge a hanging body has to be going before its hands
/// go over one another.
const SHUFFLING: f32 = crate::play::SHUFFLING;
/// A hand's turn in the shuffle, in frames: on the rock, then over to its
/// next place. The other hand is half a turn behind, so one is always on.
const PERIOD: f32 = 16.0;
const PLANTED: f32 = 10.0;
/// How high a hand is lifted on its way over.
const LIFT: f32 = 0.09;

/// Where the palm on `side` (-1 or 1, her `x`) rests, `time` frames into a
/// hold going `along` metres a second across her; and how high it is off the
/// lip.
fn palm_across(side: f32, rest: f32, along: f32, time: f32) -> (f32, f32) {
    if along.abs() <= SHUFFLING {
        return (side * rest, 0.0);
    }
    let phase = (time + if side > 0.0 { PERIOD * 0.5 } else { 0.0 }).rem_euclid(PERIOD);
    // A planted hand stays where it is on the rock while the body goes on:
    // across her it comes back at the body's own speed.
    let stride = along * PLANTED / crate::TICK_HZ;
    if phase < PLANTED {
        (side * rest + stride * (0.5 - phase / PLANTED), 0.0)
    } else {
        let t = (phase - PLANTED) / (PERIOD - PLANTED);
        let ease = t * t * (3.0 - 2.0 * t);
        (
            side * rest + stride * (ease - 0.5),
            (std::f32::consts::PI * t).sin() * LIFT,
        )
    }
}

fn arm_of(left: bool) -> [Joint; 3] {
    if left {
        [Joint::ArmL, Joint::ForearmL, Joint::HandL]
    } else {
        [Joint::ArmR, Joint::ForearmR, Joint::HandR]
    }
}

/// The wrist on `target`, the elbow out, down and a little back from the
/// face: the same wish every frame, so no elbow flips over between two.
fn wrist_to(pose: &mut Pose, skeleton: &Skeleton, left: bool, side: f32, target: V3) {
    let pole = math::normalize_or([side * 0.75, -0.6, -0.3], [0.0, -1.0, 0.0]);
    let mut trial = *pose;
    if ik::reach(&mut trial, skeleton, arm_of(left)[0], target, pole) < 0.015 {
        *pose = trial;
    } else {
        ik::hand_to_near(pose, skeleton, left, target, pole);
    }
}

/// Lay the hand on `side` with its palm on `palm`, fingers along `fingers`.
fn lay_hand(pose: &mut Pose, skeleton: &Skeleton, left: bool, side: f32, palm: V3, fingers: V3) {
    let [_, forearm, hand] = arm_of(left);
    let bone = *skeleton.bone(hand);
    let half = bone.length * 0.5;
    let mut pointed = fingers;
    for _ in 0..2 {
        wrist_to(
            pose,
            skeleton,
            left,
            side,
            math::sub(palm, math::scale(pointed, half)),
        );
        let skin = solve(skeleton, pose);
        let inv = skin.rot[forearm.index()].conjugate();
        let held = pose.angles(hand);
        let (swing, spread) = aim_within(&bone, hand, inv.rotate(fingers), (held[0], held[1]));
        let (s, p, t) = bone.limits.clamp(swing, spread, held[2]);
        pose.set_angles(hand, [s, p, t]);
        let skin = solve(skeleton, pose);
        pointed = skin.rot[hand.index()].rotate(bone.axis);
    }
    // And the wrist once more for where the hand ended up pointing.
    wrist_to(
        pose,
        skeleton,
        left,
        side,
        math::sub(palm, math::scale(pointed, half)),
    );
}

fn mean(a: V3, b: V3) -> V3 {
    math::scale(math::add(a, b), 0.5)
}

/// Turn the whole body about `about` by `angle` radians of pitch, feet away
/// from the face.
fn swing_out(pose: &mut Pose, skeleton: &Skeleton, angle: f32, about: V3) {
    if angle > 1e-3 {
        let mut a = pose.angles(Joint::Root);
        let skin = solve(skeleton, pose);
        let was = skin.origin[Joint::FootL.index()][2] - skin.origin[Joint::Root.index()][2];
        let mut trial = *pose;
        trial.set_angles(Joint::Root, [a[0] + angle, a[1], a[2]]);
        let after = solve(skeleton, &trial);
        let is = after.origin[Joint::FootL.index()][2] - after.origin[Joint::Root.index()][2];
        a[0] += if is < was { angle } else { -angle };
        pose.set_angles(Joint::Root, a);
    }
    move_shoulders(pose, skeleton, about);
}

/// Move the whole body so that the point between the shoulders is at `to`.
fn move_shoulders(pose: &mut Pose, skeleton: &Skeleton, to: V3) {
    let skin = solve(skeleton, pose);
    let now = mean(
        skin.origin[Joint::ArmL.index()],
        skin.origin[Joint::ArmR.index()],
    );
    let by = math::scale(math::sub(to, now), 1.0 / skeleton.scale);
    for i in 0..3 {
        pose.channels[i] += by[i];
    }
}

/// The haul's shape at its turns: how far through it, the shoulders over the
/// lip and past it (metres; below nought is the water's side), how far the
/// trunk leans, how far the right knee has come over, and how far the left
/// still kicks.
#[rustfmt::skip]
const HAUL: [(f32, [f32; 5]); 5] = [
    // The hands slap on to the bank, the body still low in the water.
    (0.00, [-0.16, -0.24, 14.0, 0.0, 1.0]),
    // The pull: elbows out and bent, the chin over the lip.
    (0.25, [ 0.04, -0.17, 24.0, 0.0, 0.8]),
    // The press: the arms straight under her, the chest up over the bank.
    (0.55, [ 0.46,  0.04, 34.0, 0.15, 0.0]),
    // A knee over, the weight going forward on to it.
    (0.74, [ 0.46,  0.20, 50.0, 1.0, 0.0]),
    // Pushing up off it: the stand is blended in from here.
    (1.00, [ 0.80,  0.30, 30.0, 0.6, 0.0]),
];

/// The share of the haul over which she comes up on to her feet, and over
/// which her hands leave the bank.
const STANDING: (f32, f32) = (0.72, 1.0);
const LETTING_GO: (f32, f32) = (0.74, 0.90);

fn eased(t: f32, (from, to): (f32, f32)) -> f32 {
    let k = ((t - from) / (to - from)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

fn haul_at(t: f32) -> [f32; 5] {
    let i = HAUL.iter().rposition(|k| k.0 <= t).unwrap_or(0);
    let (a, b) = (HAUL[i], HAUL[(i + 1).min(HAUL.len() - 1)]);
    let k = eased(t, (a.0, b.0.max(a.0 + 1e-3)));
    std::array::from_fn(|c| a.1[c] + (b.1[c] - a.1[c]) * k)
}

/// How far past the lip a palm is laid, beyond where a hang holds it, metres.
const FLAT_ON: f32 = 0.16;
/// How far in front of the face a knee or an ankle keeps its middle, metres.
const CLEAR: f32 = 0.08;

/// **Nothing of a leg goes into the bank**: while the lip is over her feet, a
/// knee or an ankle under it keeps the near side of the face, and the whole
/// body is moved back by as much as the deepest of them is in.
fn out_of_the_face(mut pose: Pose, skeleton: &Skeleton, lip: V3) -> Pose {
    if lip[1] <= 0.05 {
        return pose;
    }
    let skin = solve(skeleton, &pose);
    let mut deep: f32 = 0.0;
    for j in [Joint::ShinL, Joint::ShinR, Joint::FootL, Joint::FootR] {
        let at = skin.origin[j.index()];
        if at[1] < lip[1] - 0.03 {
            deep = deep.max(at[2] + CLEAR - lip[2]);
        }
    }
    pose.channels[2] -= deep.min(0.35) / skeleton.scale;
    pose
}

/// **Out of the water on to a bank** (`sim::state::Grip::Out`): a haul, not
/// the ledge's climb. The hands on the lip, the chest up over them, a knee
/// over, and up to stand in `stood`. `t` is how far through the simulation's
/// own climb she is, nought to one.
///
/// The simulation lifts her feet straight up the face and then carries them
/// in over the top, so the lip comes down to her and goes back under her:
/// everything here is placed against the lip as it is now, and the legs hang
/// below it wherever that leaves them.
pub fn haul(stood: Pose, class: sim::Class, rim: &Rim, t: f32) -> Pose {
    let t = t.clamp(0.0, 1.0);
    let skeleton = skeleton_for(class);
    let lip = rim.at(0.0);
    let [over, past, lean, knee, kick] = haul_at(t);
    // No knee comes over a lip that is still up at her hips.
    let knee = knee * (1.0 - eased(lip[1], (0.05, 0.55)));
    // The left leg beats once or twice as it is dragged up.
    let beat = (t * 22.0).sin() * kick;
    let thigh = |to: f32| lean * 0.8 + (to - lean * 0.8) * knee;
    let mut pose = Pose::rest()
        .root(lean * 0.6, 0.0, -7.0 * knee)
        .spine(lean * 0.4, 0.0, 4.0 * knee)
        .chest(0.0, 0.0, 4.0 * knee)
        .head(-lean * 0.75, 0.0, 0.0)
        .hip_l(lean * 0.8 + 14.0 * beat, 6.0, 0.0)
        .knee_l(22.0 + 20.0 * beat.abs() + 14.0 * knee)
        .hip_r(thigh(104.0) - 14.0 * beat, 6.0 + 34.0 * knee, 0.0)
        .knee_r(26.0 + 98.0 * knee + 16.0 * beat.abs())
        .ankles(30.0, 0.0, 0.0);
    move_shoulders(&mut pose, &skeleton, [lip[0], lip[1] + over, lip[2] + past]);
    let pose = pose.clamped(&skeleton);
    let pose = pose.blend(&crate::play::same_reading(stood, &pose), eased(t, STANDING));
    let pose = out_of_the_face(pose, &skeleton, lip);

    let hands = 1.0 - eased(t, LETTING_GO);
    if hands <= 0.0 {
        return pose;
    }
    let skin = solve(&skeleton, &pose);
    let half =
        (skin.origin[Joint::ArmL.index()][0] - skin.origin[Joint::ArmR.index()][0]).abs() * 0.5;
    let mut held = pose;
    for left in [true, false] {
        let [upper, _, _] = arm_of(left);
        let side = skin.origin[upper.index()][0].signum();
        let x = side * (half + 0.08);
        let inward = rim.inward(x);
        // Well on to the top: the drawn rock can stand a little inside
        // what is solid, and a hand short of it holds air.
        let palm = math::add(rim.palm(x, 0.0), math::scale(inward, FLAT_ON));
        let fingers = math::normalize_or([inward[0], -0.1, inward[2]], [0.0, 0.0, 1.0]);
        lay_hand(&mut held, &skeleton, left, side, palm, fingers);
    }
    pose.blend(&crate::play::same_reading(held, &pose), hands)
}

/// **`base` with its hands on `rim`** and its body hung from them.
///
/// `along` is how fast she is going across the edge (to her `+x`), and `time`
/// the frames since the catch, part frames and all: the hands' turns are cut
/// from it. A climb carries her up past the edge, and the pose lets go of it
/// as she does: the hands last, the body first.
pub fn hold(base: Pose, class: sim::Class, rim: &Rim, along: f32, time: f32) -> Pose {
    let up = rim.lip[LIPS / 2][1];
    let hands = ((up - 0.9) / 0.4).clamp(0.0, 1.0);
    if hands <= 0.0 {
        return base;
    }
    let body = ((up - 1.45) / 0.4).clamp(0.0, 1.0);
    let skeleton = skeleton_for(class);
    let arm = skeleton.bone(Joint::ArmL).length + skeleton.bone(Joint::ForearmL).length;
    let leg = skeleton.bone(Joint::ThighL).length + skeleton.bone(Joint::ShinL).length;

    let mut pose = base;
    let skin = solve(&skeleton, &pose);
    let shoulder = |j: Joint| skin.origin[j.index()];
    let between = mean(shoulder(Joint::ArmL), shoulder(Joint::ArmR));
    let torso = between[1] - skin.origin[Joint::ThighL.index()][1];
    let half = (shoulder(Joint::ArmL)[0] - shoulder(Joint::ArmR)[0]).abs() * 0.5;

    // **The shoulders**: under the hands, clear of the rock there, and no
    // further than an arm bent to carry her reaches.
    let lip = rim.at(0.0);
    let drop = arm * 0.78;
    let reach = arm * 0.93;
    let out = (rim.face_at(drop) + 0.17).clamp(0.24, reach);
    let drop = drop.min((reach * reach - out * out).max(0.01).sqrt());
    let to = [lip[0], lip[1] - drop, lip[2] - out];

    // **The body**: swung out from the shoulders as far as the rock under
    // the rim asks, at the hips, the knees and the feet.
    let mut angle: f32 = 0.0;
    for (below, thick) in [
        (torso * 0.6, 0.16),
        (torso, 0.17),
        (torso + leg * 0.5, 0.12),
        (torso + leg, 0.08),
    ] {
        let need = rim.face_at(drop + below) + thick;
        angle = angle.max((need - out).max(0.0).atan2(below));
    }
    let angle = angle.min(0.9);

    let mut hung = pose;
    swing_out(&mut hung, &skeleton, angle, to);

    // **The feet**: on the face where it is within a bent leg's reach, knees
    // out; free where it is not.
    let skin = solve(&skeleton, &hung);
    let hip = skin.origin[Joint::Root.index()];
    for (left, thigh, depth) in [(true, Joint::ThighL, 0.80), (false, Joint::ThighR, 0.62)] {
        let root = skin.origin[thigh.index()];
        let y = hip[1] - leg * depth;
        let face = lip[2] - rim.face_at(lip[1] - y);
        let target = [root[0] * 1.1, y, face - 0.10];
        let gap = target[2] - root[2];
        if (-0.05..0.42).contains(&gap) && angle < 0.6 {
            ik::foot_to(&mut hung, &skeleton, left, target);
        } else {
            // A free leg swings a little, each at its own time.
            let phase = time * 0.07 + if left { 0.0 } else { 1.9 };
            let mut a = hung.angles(thigh);
            a[0] += 0.07 * phase.sin();
            hung.set_angles(thigh, a);
        }
    }
    pose = pose.blend(&crate::play::same_reading(hung, &pose), body);

    // **The hands**, on the lip.
    let skin = solve(&skeleton, &pose);
    let mut held = pose;
    for left in [true, false] {
        let [upper, _, _] = arm_of(left);
        let side = skin.origin[upper.index()][0].signum();
        let (mut x, lift) = palm_across(side, half + 0.05, along, time);
        // Where the edge runs off from her -- a corner, a second rock -- the
        // hand takes it nearer the middle, where the arm reaches it.
        let mut inward = rim.inward(x);
        let mut palm = rim.palm(x, lift);
        for _ in 0..3 {
            if math::length(math::sub(palm, skin.origin[upper.index()])) <= arm * 0.98 {
                break;
            }
            x *= 0.5;
            inward = rim.inward(x);
            palm = rim.palm(x, lift);
        }
        let fingers = math::normalize_or([inward[0], -0.15, inward[2]], [0.0, 0.0, 1.0]);
        lay_hand(&mut held, &skeleton, left, side, palm, fingers);
    }
    pose.blend(&crate::play::same_reading(held, &pose), hands)
}
