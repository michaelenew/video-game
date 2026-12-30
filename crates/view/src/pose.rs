//! What a character looks like at one instant, and how a person writes one
//! down.
//!
//! **The rule everything else depends on: pose is a pure function of simulation
//! state.** No accumulated animation time, no independently ticking player.
//! Rollback re-simulates past frames, so anything animating on its own clock
//! pops and slides every time a rollback happens.
//!
//! ```text
//! pose = f(action, frames into it, speed, stride, airtime, sim_frame)
//! ```
//!
//! All of that comes out of the snapshot. Cosmetic smoothing may live in the
//! renderer and is allowed to pop across a rollback -- one to eight frames of
//! visual discontinuity is imperceptible. Nothing that reads as gameplay may.
//!
//! ## A pose is angles
//!
//! Sixty-six numbers: three for where the hips are, and three for each of the
//! twenty-one joints. No positions anywhere else -- an elbow cannot be anywhere
//! except at the end of its upper arm, and saying so in the data structure is
//! what makes one clip play on six differently-proportioned bodies.
//!
//! Authoring is in **degrees**, through named methods, because that is how a
//! person describes a body:
//!
//! ```ignore
//! // Weight back, sword arm cocked, front foot light.
//! Pose::rest()
//!     .hips(0.0, -0.05, -0.10)
//!     .spine(-8.0, 0.0, -22.0)
//!     .chest(4.0, 0.0, -18.0)
//!     .head(0.0, 0.0, 20.0)
//!     .shoulder_r(-40.0, 28.0, 0.0)
//!     .elbow_r(95.0)
//!     .hip_l(18.0, 6.0, 0.0)
//!     .knee_l(22.0)
//! ```
//!
//! Every angle means the same thing on the left as on the right: positive
//! swing is forward, positive spread is away from the body, on both sides. The
//! mirroring lives in the skeleton, so mirroring a clip is a swap of the two
//! sides and nothing else.

use crate::ik;
use crate::math::{self, V3};
use crate::skeleton::{Group, JOINT_COUNT, JOINTS, Joint, Skeleton};
use std::sync::LazyLock;

/// Three for the hips' offset, then swing/spread/twist for each joint.
pub const CHANNELS: usize = 3 + JOINT_COUNT * 3;

/// The height an ankle sits at when its foot is flat on the floor. Foot targets
/// for `plant_l` and `plant_r` are ankles, so this is the `y` a grounded step
/// asks for.
pub const ANKLE_ON_GROUND: f32 = 0.06;

/// The body every pose is authored against: the middleweight, 1.8 m. Angles
/// retarget to any build for free; only the hip offset is in metres, and that
/// is scaled by the build when the skeleton is solved.
pub fn reference() -> &'static Skeleton {
    static REFERENCE: LazyLock<Skeleton> =
        LazyLock::new(|| Skeleton::new(crate::skeleton::Build::REFERENCE));
    &REFERENCE
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// `[0..3]` is the hip offset in reference metres; after that, three
    /// radians per joint in `JOINTS` order.
    pub channels: [f32; CHANNELS],
}

const RAD: f32 = std::f32::consts::PI / 180.0;

impl Default for Pose {
    fn default() -> Self {
        Pose::rest()
    }
}

impl Pose {
    /// Standing straight, arms at the sides, every channel zero.
    pub const fn rest() -> Pose {
        Pose {
            channels: [0.0; CHANNELS],
        }
    }

    pub const fn from_channels(channels: [f32; CHANNELS]) -> Pose {
        Pose { channels }
    }

    /// Where the hips sit, in reference metres from standing.
    pub fn root_offset(&self) -> V3 {
        [self.channels[0], self.channels[1], self.channels[2]]
    }

    pub fn angles(&self, j: Joint) -> [f32; 3] {
        let i = 3 + j.index() * 3;
        [self.channels[i], self.channels[i + 1], self.channels[i + 2]]
    }

    pub fn set_angles(&mut self, j: Joint, a: [f32; 3]) {
        let i = 3 + j.index() * 3;
        self.channels[i] = a[0];
        self.channels[i + 1] = a[1];
        self.channels[i + 2] = a[2];
    }

    /// One channel of one joint, in degrees -- what a slider edits.
    pub fn degrees(&self, j: Joint, c: usize) -> f32 {
        self.angles(j)[c] / RAD
    }

    pub fn set_degrees(&mut self, j: Joint, c: usize, v: f32) {
        self.channels[3 + j.index() * 3 + c] = v * RAD;
    }

    /// Clamp every joint to what a body can actually do. The solver runs this
    /// on its output, so overshoot can be tuned for feel without anyone having
    /// to check it against anatomy.
    pub fn clamped(mut self, skeleton: &Skeleton) -> Pose {
        for j in JOINTS {
            let a = self.angles(j);
            let (s, p, t) = skeleton.bone(j).limits.clamp(a[0], a[1], a[2]);
            self.set_angles(j, [s, p, t]);
        }
        self
    }

    /// Does this pose ask for anything a body cannot do? Used by a test that
    /// holds every authored key to the same standard.
    pub fn violations(&self, skeleton: &Skeleton) -> Vec<(Joint, usize, f32)> {
        let mut out = Vec::new();
        for j in JOINTS {
            let a = self.angles(j);
            for (c, v) in a.iter().enumerate() {
                let (lo, hi) = skeleton.bone(j).limits.channel(c);
                if *v < lo - 1e-4 || *v > hi + 1e-4 {
                    out.push((j, c, v / RAD));
                }
            }
        }
        out
    }

    // -----------------------------------------------------------------------
    // Authoring
    // -----------------------------------------------------------------------

    /// Move the hips, in metres. Down is where most of a pose's weight lives:
    /// a crouch, a coil before a jump, the dip in a walk cycle.
    pub fn hips(mut self, x: f32, y: f32, z: f32) -> Pose {
        self.channels[0] = x;
        self.channels[1] = y;
        self.channels[2] = z;
        self
    }

    /// Rotate the whole body at the hips: lean forward, tilt sideways, turn.
    pub fn root(self, lean: f32, tilt: f32, turn: f32) -> Pose {
        self.set(Joint::Root, lean, tilt, turn)
    }

    /// Bend at the waist, lean sideways, twist.
    pub fn spine(self, bend: f32, side: f32, twist: f32) -> Pose {
        self.set(Joint::Spine, bend, side, twist)
    }

    /// The upper torso, on top of the spine. Most of a swing's rotation should
    /// be here and in the spine together -- a torso that turns as one block is
    /// the fastest way to make a character look like a mannequin.
    pub fn chest(self, bend: f32, side: f32, twist: f32) -> Pose {
        self.set(Joint::Chest, bend, side, twist)
    }

    /// Nod, tilt, look left or right. Positive turn looks to the character's
    /// own right.
    pub fn head(self, nod: f32, tilt: f32, turn: f32) -> Pose {
        self.set(Joint::Head, nod, tilt, turn)
    }

    /// Shoulder: forward, out from the body, rolled.
    pub fn shoulder_l(self, swing: f32, spread: f32, twist: f32) -> Pose {
        self.set(Joint::ArmL, swing, spread, twist)
    }

    pub fn shoulder_r(self, swing: f32, spread: f32, twist: f32) -> Pose {
        self.set(Joint::ArmR, swing, spread, twist)
    }

    /// Both shoulders at once -- a symmetric guard, a two-handed grip.
    pub fn shoulders(self, swing: f32, spread: f32, twist: f32) -> Pose {
        self.shoulder_l(swing, spread, twist)
            .shoulder_r(swing, spread, twist)
    }

    /// Elbow flexion. Zero is a straight arm; 150 is folded shut.
    pub fn elbow_l(self, bend: f32) -> Pose {
        self.set(Joint::ForearmL, bend, 0.0, 0.0)
    }

    pub fn elbow_r(self, bend: f32) -> Pose {
        self.set(Joint::ForearmR, bend, 0.0, 0.0)
    }

    pub fn elbows(self, bend: f32) -> Pose {
        self.elbow_l(bend).elbow_r(bend)
    }

    /// Elbow flexion plus forearm roll, which is what turns a palm over.
    pub fn forearm_l(self, bend: f32, twist: f32) -> Pose {
        self.set(Joint::ForearmL, bend, 0.0, twist)
    }

    pub fn forearm_r(self, bend: f32, twist: f32) -> Pose {
        self.set(Joint::ForearmR, bend, 0.0, twist)
    }

    pub fn wrist_l(self, bend: f32, spread: f32, twist: f32) -> Pose {
        self.set(Joint::HandL, bend, spread, twist)
    }

    pub fn wrist_r(self, bend: f32, spread: f32, twist: f32) -> Pose {
        self.set(Joint::HandR, bend, spread, twist)
    }

    pub fn wrists(self, bend: f32, spread: f32, twist: f32) -> Pose {
        self.wrist_l(bend, spread, twist)
            .wrist_r(bend, spread, twist)
    }

    /// The neck under the head: nod, tilt, turn. Usually left alone --
    /// [`secondary`] gives it a share of whatever the head does.
    pub fn neck(self, nod: f32, tilt: f32, turn: f32) -> Pose {
        self.set(Joint::Neck, nod, tilt, turn)
    }

    /// A collarbone: the shoulder rolled forward (a reach, a stab thrown
    /// to its full length) and lifted (a shrug). [`secondary`] adds what the
    /// arm's own angle asks for on top of this.
    pub fn clavicle_l(self, forward: f32, up: f32) -> Pose {
        self.set(Joint::ClavicleL, forward, up, 0.0)
    }

    pub fn clavicle_r(self, forward: f32, up: f32) -> Pose {
        self.set(Joint::ClavicleR, forward, up, 0.0)
    }

    /// The toes bent at the ball of the foot: negative turns them up, as a
    /// heel coming off the floor does. [`secondary`] keeps them on the floor
    /// by itself.
    pub fn toes_l(self, bend: f32) -> Pose {
        self.set(Joint::ToeL, bend, 0.0, 0.0)
    }

    pub fn toes_r(self, bend: f32) -> Pose {
        self.set(Joint::ToeR, bend, 0.0, 0.0)
    }

    /// Hip: leg forward, leg out to the side, leg rolled.
    pub fn hip_l(self, swing: f32, spread: f32, twist: f32) -> Pose {
        self.set(Joint::ThighL, swing, spread, twist)
    }

    pub fn hip_r(self, swing: f32, spread: f32, twist: f32) -> Pose {
        self.set(Joint::ThighR, swing, spread, twist)
    }

    pub fn hips_both(self, swing: f32, spread: f32, twist: f32) -> Pose {
        self.hip_l(swing, spread, twist).hip_r(swing, spread, twist)
    }

    /// Knee flexion. Zero is a straight leg; positive folds the heel back.
    pub fn knee_l(self, bend: f32) -> Pose {
        self.set(Joint::ShinL, bend, 0.0, 0.0)
    }

    pub fn knee_r(self, bend: f32) -> Pose {
        self.set(Joint::ShinR, bend, 0.0, 0.0)
    }

    pub fn knees(self, bend: f32) -> Pose {
        self.knee_l(bend).knee_r(bend)
    }

    /// Ankle: positive `point` drops the toe, which is what sells a push-off.
    pub fn ankle_l(self, point: f32, roll: f32, turn: f32) -> Pose {
        self.set(Joint::FootL, point, roll, turn)
    }

    pub fn ankle_r(self, point: f32, roll: f32, turn: f32) -> Pose {
        self.set(Joint::FootR, point, roll, turn)
    }

    pub fn ankles(self, point: f32, roll: f32, turn: f32) -> Pose {
        self.ankle_l(point, roll, turn).ankle_r(point, roll, turn)
    }

    /// Any joint, by name, in degrees.
    pub fn set(mut self, j: Joint, swing: f32, spread: f32, twist: f32) -> Pose {
        self.set_angles(j, [swing * RAD, spread * RAD, twist * RAD]);
        self
    }

    // -----------------------------------------------------------------------
    // Inverse kinematics
    // -----------------------------------------------------------------------

    /// Put the left ankle at a point in character space and let the leg work
    /// out how. `[x, y, z]` in metres: +Z is forward, +Y up, ground at zero.
    ///
    /// Use this for anything with a planted foot. A foot given the same target
    /// on consecutive frames does not move, however much the hips do, which is
    /// what makes a walk cycle stop sliding.
    pub fn plant_l(mut self, target: V3) -> Pose {
        ik::foot_to(&mut self, reference(), true, target);
        self
    }

    pub fn plant_r(mut self, target: V3) -> Pose {
        ik::foot_to(&mut self, reference(), false, target);
        self
    }

    /// Put the left wrist at a point in character space.
    pub fn reach_l(mut self, target: V3) -> Pose {
        ik::hand_to(&mut self, reference(), true, target);
        self
    }

    pub fn reach_r(mut self, target: V3) -> Pose {
        ik::hand_to(&mut self, reference(), false, target);
        self
    }

    /// Level a foot with the floor.
    ///
    /// A planted foot solved by IK inherits whatever angle the shin ended up
    /// at, which points the sole into the ground or up at the ceiling. This
    /// works out the ankle angle that makes the sole flat -- and if the joint
    /// cannot reach that angle, the limits clamp it and the heel lifts, which
    /// is what a real ankle does at the end of a stride.
    ///
    /// Call it *after* planting the foot.
    pub fn level_l(self) -> Pose {
        self.level(Joint::FootL)
    }

    pub fn level_r(self) -> Pose {
        self.level(Joint::FootR)
    }

    pub fn level_feet(self) -> Pose {
        self.level_l().level_r()
    }

    /// Roll the foot onto the ball of its toe, whatever height the ankle is at.
    ///
    /// The other half of `level_l`. At the end of a stride the ankle is already
    /// rising while the toe is still carrying weight, and the ankle angle that
    /// keeps the toe on the floor depends on exactly how high the ankle got --
    /// which is not a number a person can hold in their head, and is exactly
    /// the kind of thing the kinematics should work out.
    ///
    /// If the ankle is too high to reach the floor, the joint goes as far as it
    /// can and the foot leaves the ground, which is what feet do.
    pub fn toe_floor_l(self) -> Pose {
        self.pivot(Joint::FootL)
    }

    pub fn toe_floor_r(self) -> Pose {
        self.pivot(Joint::FootR)
    }

    fn pivot(mut self, foot: Joint) -> Pose {
        let skeleton = reference();
        let bone = skeleton.bone(foot);
        let parent = foot.parent().expect("a foot hangs off a shin");
        let skin = crate::skeleton::solve(skeleton, &self);
        let shin = skin.rot[parent.index()];
        let ankle = skin.origin[foot.index()];

        // How low the sole gets for a given ankle angle. Solved against the
        // actual corners of the box rather than against the middle of its end,
        // because a foot pitched forty degrees puts its front-bottom corner
        // several centimetres below where the centreline says -- and several
        // centimetres is the whole difference between rolling onto a toe and
        // standing in the floor.
        let lowest = |angle: f32| {
            let rot = shin.mul(crate::math::Quat::from_x(angle * bone.swing_sign));
            let centre = math::add(ankle, rot.rotate(bone.box_at));
            let h = bone.half;
            let mut low = f32::MAX;
            for sx in [-1.0, 1.0f32] {
                for sz in [-1.0, 1.0f32] {
                    let corner = rot.rotate([sx * h[0], -h[1], sz * h[2]]);
                    low = low.min(centre[1] + corner[1]);
                }
            }
            low
        };

        let (lo, hi) = bone.limits.swing;
        // Start level and roll the toe down until the sole reaches the floor.
        // Monotone across that range, so twenty halvings settle it.
        let level = {
            let p = shin.rotate([0.0, 1.0, 0.0])[1];
            let q = shin.rotate([0.0, 0.0, 1.0])[1];
            (q.atan2(p) / bone.swing_sign).clamp(lo, hi)
        };
        // A few millimetres of daylight rather than exactly touching. The
        // solver's springs lag the keys, and a foot that is precisely on the
        // floor at every key is under it between them.
        const CLEARANCE: f32 = 0.008;
        let mut low = level;
        let mut high = hi;
        if lowest(level) <= CLEARANCE {
            // Already in the floor at level: the ankle is below where a flat
            // foot would put it, and there is nothing to roll onto.
            low = lo;
            high = level;
        }
        for _ in 0..20 {
            let mid = 0.5 * (low + high);
            if lowest(mid) > CLEARANCE {
                low = mid;
            } else {
                high = mid;
            }
        }

        let mut a = self.angles(foot);
        a[0] = low.clamp(lo, hi);
        self.set_angles(foot, a);
        self
    }

    /// Level the foot, then tip it: positive drops the toe, negative lifts it.
    ///
    /// This is the authoring unit for a stride. A heel strike is `toe_l(-12)`,
    /// a flat plant is `toe_l(0)`, and pushing off the ball of the foot is
    /// `toe_l(35)` -- none of which a person can express as an absolute ankle
    /// angle, because the answer depends on what the shin is doing.
    pub fn toe_l(self, degrees: f32) -> Pose {
        self.tip(Joint::FootL, degrees)
    }

    pub fn toe_r(self, degrees: f32) -> Pose {
        self.tip(Joint::FootR, degrees)
    }

    fn tip(self, foot: Joint, degrees: f32) -> Pose {
        let mut p = self.level(foot);
        let mut a = p.angles(foot);
        let (lo, hi) = reference().bone(foot).limits.swing;
        let mut want = (a[0] + degrees * RAD).clamp(lo, hi);
        if degrees > 0.0 {
            // Dropping the toe past where the sole meets the floor is not
            // something a foot can do -- what it does instead is lift the heel,
            // which is a pivot about the toe and is exactly what `toe_floor`
            // solves. Capping here means `toe_l(30)` on a foot already flat on
            // the ground is a no-op rather than a toe through the floorboards,
            // and an author cannot get it wrong by not knowing how high the
            // ankle happens to be.
            let ceiling = self.pivot(foot).angles(foot)[0];
            want = want.min(ceiling);
        }
        a[0] = want;
        p.set_angles(foot, a);
        p
    }

    fn level(mut self, foot: Joint) -> Pose {
        let skeleton = reference();
        let parent = foot.parent().expect("a foot hangs off a shin");
        let shin = crate::skeleton::solve(skeleton, &self).rot[parent.index()];
        // The foot points along its own +Z. Under the shin's rotation, the
        // ankle angle that flattens it is one atan2 -- see `skeleton::solve`
        // for why the composition is what it is.
        let up_y = shin.rotate([0.0, 1.0, 0.0])[1];
        let fwd_y = shin.rotate([0.0, 0.0, 1.0])[1];
        let angle = fwd_y.atan2(up_y);
        let mut a = self.angles(foot);
        // Clamped, because an ankle cannot always reach flat -- a leg stretched
        // out behind the body runs out of joint first, and what a real ankle
        // does then is lift the heel. Levelling is derived rather than
        // authored, so clamping it here is doing what was asked rather than
        // overruling it.
        let (lo, hi) = skeleton.bone(foot).limits.swing;
        a[0] = (angle / skeleton.bone(foot).swing_sign).clamp(lo, hi);
        self.set_angles(foot, a);
        self
    }

    // -----------------------------------------------------------------------
    // Combining
    // -----------------------------------------------------------------------

    /// The same pose on the other side. Left becomes right, sideways lean and
    /// twist flip, everything else stays -- which is the whole point of naming
    /// the channels rather than storing raw Euler angles.
    pub fn mirrored(&self) -> Pose {
        let mut out = *self;
        out.channels[0] = -self.channels[0];
        for j in JOINTS {
            let a = self.angles(j.opposite());
            if j.opposite() == j {
                out.set_angles(j, [a[0], -a[1], -a[2]]);
            } else {
                out.set_angles(j, a);
            }
        }
        out
    }

    /// The same pose thrown with the **other arm**, standing in the same place.
    ///
    /// [`Pose::mirrored`] swaps the legs too, which is right for a pose that
    /// stands on its own and wrong for one frame of an attack: a clip has to
    /// start and end on the idle's own stance, and a mirrored stance is not
    /// that stance, so the feet would swap sides on the first frame and swap
    /// back on the last. This mirrors everything above the hips -- the arms,
    /// the chest, the head, the way the body turns into the blow -- and then
    /// **puts the feet back exactly where they were**, which is what makes a
    /// left jab and a right cross two clips off one set of poses.
    ///
    /// The hips turn with the punch, so the legs are re-solved rather than
    /// copied: a leg hangs off the root, and holding its angles while the root
    /// turns the other way drags the foot across the floor.
    pub fn other_arm(&self) -> Pose {
        let planted = crate::skeleton::solve(reference(), self);
        let feet = [
            planted.origin[Joint::FootL.index()],
            planted.origin[Joint::FootR.index()],
        ];
        let mut out = self.mirrored();
        // Where the weight is is a fact about the stance, not about the arm.
        out.channels[0] = self.channels[0];
        let mut out = out.plant_l(feet[0]).plant_r(feet[1]);
        // The ankles are authored per foot -- a lifted heel, a pointed toe --
        // and the IK above only reaches the ankle, not the angle of the sole.
        for foot in [Joint::FootL, Joint::FootR] {
            out.set_angles(foot, self.angles(foot));
        }
        out
    }

    /// Straight blend, channel by channel. Angles, so there is no shortening
    /// artefact to worry about, and the ranges involved are far from any wrap.
    pub fn blend(&self, other: &Pose, t: f32) -> Pose {
        let mut out = *self;
        for i in 0..CHANNELS {
            out.channels[i] = self.channels[i] + (other.channels[i] - self.channels[i]) * t;
        }
        out
    }

    /// Add a second pose's channels on top, scaled. Used for layering: a turn's
    /// lean on top of a walk, a hit's flinch on top of a guard.
    pub fn layered(&self, delta: &Pose, weight: f32) -> Pose {
        let mut out = *self;
        for i in 0..CHANNELS {
            out.channels[i] += delta.channels[i] * weight;
        }
        out
    }

    /// Difference between two poses, for layering one over another later.
    pub fn difference(&self, base: &Pose) -> Pose {
        let mut out = *self;
        for i in 0..CHANNELS {
            out.channels[i] = self.channels[i] - base.channels[i];
        }
        out
    }

    /// Replace one body group's channels from another pose. This is how an
    /// upper-body attack is played over whatever the legs are already doing.
    pub fn take_group(&self, other: &Pose, group: Group) -> Pose {
        let mut out = *self;
        for j in JOINTS {
            if j.group() == group {
                out.set_angles(j, other.angles(j));
            }
        }
        out
    }

    /// How far apart two poses are, summed over every channel. A crude but
    /// useful measure: tests use it to assert that two poses actually read
    /// differently at gameplay distance.
    pub fn separation(&self, other: &Pose) -> f32 {
        (0..CHANNELS)
            .map(|i| (self.channels[i] - other.channels[i]).abs())
            .sum()
    }

    /// Where a joint ends up on the reference body. Convenience for tests and
    /// for the contact sheets.
    pub fn joint_at(&self, j: Joint) -> V3 {
        crate::skeleton::solve(reference(), self).origin[j.index()]
    }

    /// Lowest corner of either foot, which is what a clip has to keep on the
    /// floor unless it means not to.
    ///
    /// The corners, not the centre: a foot is 22 cm long, so at a 40-degree
    /// push-off the toe is 7 cm below where the middle of the box is, and a
    /// check that ignores that passes a clip whose toes are through the floor.
    pub fn lowest_foot(&self, skeleton: &Skeleton) -> f32 {
        let skin = crate::skeleton::solve(skeleton, self);
        let mut lowest = f32::MAX;
        for j in [Joint::FootL, Joint::FootR] {
            let (centre, rot) = skin.box_of(skeleton, j);
            let h = skeleton.bone(j).half;
            for sx in [-1.0, 1.0f32] {
                for sy in [-1.0, 1.0f32] {
                    for sz in [-1.0, 1.0f32] {
                        let corner = rot.rotate([sx * h[0], sy * h[1], sz * h[2]]);
                        lowest = lowest.min(centre[1] + corner[1]);
                    }
                }
            }
        }
        lowest
    }

    /// The two places a foot can touch the ground: the back and front of the
    /// sole, in character space.
    ///
    /// Which of them is carrying the weight is the whole question when you are
    /// asking whether a foot is sliding: flat on the floor both are, at a heel
    /// strike it is the heel, and rolling off the end of a stride it is the toe
    /// -- and the ankle is moving in that last case however planted the foot is.
    ///
    /// Taken from the actual corners of the box rather than from the ankle with
    /// a fudge subtracted, because a foot pitched thirty degrees puts its toe
    /// two centimetres from where the fudge says, and two centimetres is the
    /// difference between a planted foot and one through the floor.
    pub fn foot_contact(&self, skeleton: &Skeleton, left: bool) -> (V3, V3) {
        let j = if left { Joint::FootL } else { Joint::FootR };
        let skin = crate::skeleton::solve(skeleton, self);
        let (centre, rot) = skin.box_of(skeleton, j);
        let h = skeleton.bone(j).half;
        let at = |z: f32| math::add(centre, rot.rotate([0.0, -h[1], z]));
        (at(-h[2]), at(h[2]))
    }
}

/// Every joint's box, ready for the renderer.
pub fn boxes(skeleton: &Skeleton, pose: &Pose) -> [(V3, math::Quat); JOINT_COUNT] {
    let skin = crate::skeleton::solve(skeleton, pose);
    let mut out = [(math::ZERO, math::Quat::IDENTITY); JOINT_COUNT];
    for j in JOINTS {
        out[j.index()] = skin.box_of(skeleton, j);
    }
    out
}

/// Full box dimensions for a joint on a given build.
pub fn part_size(skeleton: &Skeleton, j: Joint) -> [f32; 3] {
    let h = skeleton.bone(j).half;
    [h[0] * 2.0, h[1] * 2.0, h[2] * 2.0]
}

/// **What a body does without being told** (2026-10-20): laid over every
/// pose the clips make, so the twenty-one joints move like a body even where
/// a clip was written for sixteen.
///
/// - **The neck takes a share of the head**, so a nod or a turn pivots low,
///   at the base of the neck, rather than at the jaw.
/// - **The collarbones follow the arm.** A shoulder does not raise an arm
///   alone: past the horizontal the collarbone lifts, and reaching forward it
///   rolls forward, which is the last of a reach and the difference between
///   a stab that extends and one that stops at the chest. An arm's angles are
///   measured from the chest (`Joint::turns_with`), so it still points where
///   the clip said: only the shoulder moves, and the hand with it.
/// - **The toes stay on the floor** when the heel lifts, bent at the ball of
///   the foot, instead of driving into it.
///
/// Angles are build-agnostic, so this works on the reference skeleton and is
/// true of every class. No allocation: a handful of rotations a frame.
pub fn secondary(pose: Pose) -> Pose {
    secondary_over(pose, true)
}

/// [`secondary`], for a body with no floor at its feet unless `floored`: a
/// swimmer's feet pass the height of its own origin in open water, and a toe
/// held off a floor there snaps.
pub fn secondary_over(mut pose: Pose, floored: bool) -> Pose {
    let skeleton = reference();
    // The neck.
    let head = pose.angles(Joint::Head);
    let neck = pose.angles(Joint::Neck);
    const NECK_SHARE: f32 = 0.4;
    pose.set_angles(
        Joint::Neck,
        [
            neck[0] + head[0] * NECK_SHARE,
            neck[1] + head[1] * NECK_SHARE,
            neck[2] + head[2] * NECK_SHARE,
        ],
    );
    pose.set_angles(
        Joint::Head,
        [
            head[0] * (1.0 - NECK_SHARE),
            head[1] * (1.0 - NECK_SHARE),
            head[2] * (1.0 - NECK_SHARE),
        ],
    );

    // The collarbones.
    for (clavicle, arm) in [
        (Joint::ClavicleL, Joint::ArmL),
        (Joint::ClavicleR, Joint::ArmR),
    ] {
        let a = pose.angles(arm);
        let bone = skeleton.bone(arm);
        let dir = crate::skeleton::pointing(bone, arm, a[0], a[1]);
        let smooth = |x: f32, lo: f32, hi: f32| {
            let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        // Lifted as the arm rises (`dir.y` from -1 hanging to 1 overhead),
        // rolled forward as it reaches ahead and back as it swings behind.
        let up = 24.0 * RAD * smooth(dir[1], -0.25, 1.0);
        let forward = 20.0 * RAD * smooth(dir[2], 0.1, 1.0) * (1.0 - 0.5 * dir[1].max(0.0))
            - 9.0 * RAD * smooth(-dir[2], 0.2, 1.0);
        let c = pose.angles(clavicle);
        let c = [c[0] + forward, c[1] + up, c[2]];
        pose.set_angles(clavicle, c);
    }

    // The toes, kept out of a floor where there is one under them.
    if !floored {
        return pose;
    }
    let skin = crate::skeleton::solve(skeleton, &pose);
    for toe in [Joint::ToeL, Joint::ToeR] {
        let foot = toe.parent().expect("a toe hangs off a foot");
        let at = skin.origin[toe.index()];
        if at[1] > 0.08 {
            continue;
        }
        let bone = skeleton.bone(toe);
        let held = pose.angles(toe);
        let foot_rot = skin.rot[foot.index()];
        let tip_y = |bend: f32| {
            let r = foot_rot.mul(crate::skeleton::local_rotation(bone, toe, [bend, 0.0, 0.0]));
            at[1] + r.rotate([0.0, 0.0, bone.length])[1]
        };
        // Bend up, a few degrees at a time, until the tips clear the floor.
        let floor = 0.006;
        let mut bend = held[0];
        let lowest = bone.limits.swing.0;
        while tip_y(bend) < floor && bend > lowest {
            bend = (bend - 4.0 * RAD).max(lowest);
        }
        pose.set_angles(toe, [bend, held[1], held[2]]);
    }
    pose
}

/// Weight on raised shoulders. The seed first checks the fall, then the
/// legs stream behind it, one knee still tucked from the leap. Keep this
/// a function of time since *this catch*, including on a rollback.
pub fn beneath_seed(age: u16, otherwise: Pose) -> Pose {
    if age == 0 {
        return otherwise;
    }
    let open = (age as f32 / 20.).min(1.);
    let sway = (age as f32 * 0.087).sin();
    Pose::rest()
        .root(-8., 2. * sway, 0.)
        .head(10., 0., 0.)
        .clavicle_l(0., 15.)
        .clavicle_r(0., 15.)
        .shoulders(155., 5., 0.)
        .elbows(25. - 12. * open)
        .hips_both(20. - 38. * open, 6., 0.)
        .knee_l(52. - 28. * open + 5. * sway)
        .knee_r(78. - 35. * open - 6. * sway)
        .ankles(24., 0., 0.)
}

/// A free hand stretches up while the feet are still planted. Leave
/// locomotion, the weapon arm and any actual swing alone.
pub fn seed(w: &sim::World, seat: usize, pose: Pose) -> Pose {
    if !crate::hud::under_seed(w, seat) {
        return beneath_seed(w.players[seat].glide, pose);
    }
    // The drawn left arm occupies the right slot (crate::drawn_joint).
    let frame = w.frame;
    let lift = (frame as f32 * 0.067).sin();
    pose.head(-24., 0., 0.)
        .neck(-12., 0., 0.)
        .clavicle_r(6., 13. + 3. * lift)
        .shoulder_r(141. + 7. * lift, 0., 0.)
        .elbow_r(16. - 6. * lift)
}
