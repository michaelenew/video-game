//! Choosing which animation to play, and blending between them.
//!
//! Everything here is a pure function of the simulation snapshot. That is not
//! a style preference: rollback re-simulates past frames, so a clip that
//! advances on its own clock plays a different frame the second time through
//! and the character visibly jumps. Blending is allowed -- a blend of two pure
//! functions is still one -- but nothing may *accumulate*.
//!
//! ```text
//! pose = f(action, frames into it, stride phase, airtime, turn rate, health)
//! ```
//!
//! There is one exception, and it is deliberate: `Crossfade`, at the bottom of
//! this file, is renderer-local state. A fade that hiccups across a rollback's
//! one to eight frames is imperceptible, and the cut it removes is not.
//!
//! ## Three tricks worth knowing about
//!
//! **Locomotion is driven by ground covered, not by time.** A walk cycle on a
//! fixed cadence slides its feet the moment the body moves at any other speed.
//! Ours indexes the cycle by a stride phase the simulation carries, so a
//! footfall happens every stride's worth of metres at any speed, and the
//! directional clips are sampled at the *same phase* before being blended --
//! which is what keeps a diagonal from producing two feet on the ground at
//! once. The phase is an accumulator rather than `distance / stride`, because a
//! stride is longer at a sprint than at a walk and dividing by a changing
//! number makes the phase jump by whole cycles.
//!
//! **Stun clips finish with the stun.** `HitStun { left }` counts down, and
//! what matters is that the character is back on their feet on the exact frame
//! control returns. So the clip is indexed backwards from its last frame: a
//! stun longer than the clip holds the impact pose at the start, where holding
//! looks like being hurt, rather than standing around neutral at the end, where
//! it looks like the game forgot to give the controls back. A short heavy
//! hit on the ground fits the whole recoil into its countdown instead.
//!
//! **Turn clips are indexed by turn rate, not by time.** Facing follows the
//! mouse, so there is no "turn" event to start a clip on -- only a body that is
//! currently rotating quickly or slowly. Frame zero of a turn clip is neutral
//! and the last frame is a full committed turn; the renderer picks the frame
//! from how fast the body is actually rotating, and layers the difference over
//! whatever the legs are doing.

use crate::clips::Clip;
use crate::interp::PlayerView;
use crate::pose::Pose;
use crate::skeleton::{Group, Joint};
use sim::Class;
use sim::state::{Action, ImpactRecovery};

/// The stride numbers, in the renderer's units.
///
/// They live in `sim::tuning` because the **simulation** advances the stride
/// phase with them -- see `Player::stride` for why that cannot be worked out
/// here -- and the clips are authored against the same values. One copy, three
/// users, no drift.
const fn metres(v: sim::Fx) -> f32 {
    v.raw() as f32 / 65536.0
}

pub const WALK_AT: f32 = metres(sim::tuning::WALK_AT);
pub const RUN_AT: f32 = metres(sim::tuning::RUN_AT);
pub const WALK_STRIDE: f32 = metres(sim::tuning::WALK_STRIDE);
pub const RUN_STRIDE: f32 = metres(sim::tuning::RUN_STRIDE);
pub const CROUCH_STRIDE: f32 = metres(sim::tuning::CROUCH_STRIDE);
pub const STRAFE_STRIDE: f32 = metres(sim::tuning::STRAFE_STRIDE);

/// Turn rates, in turns per second, at which the two turn clips reach full
/// weight.
const TURN_SLOW: f32 = 0.22;
const TURN_FAST: f32 = 1.10;

/// A flight shorter than this lands without a landing animation. Hopping off a
/// kerb should not make the character crumple.
const LANDING_WORTH_PLAYING: u16 = 7;
/// And above this, the landing is a heavy one.
const HARD_FALL: u16 = 26;

/// Everything posing is allowed to depend on. All of it comes out of the
/// snapshot, or is derived from two consecutive snapshots.
#[derive(Clone, Copy, Debug)]
pub struct PoseInput {
    pub class: Class,
    pub action: Action,
    pub grounded: bool,
    pub crouching: bool,
    /// **Her feet are off the floor** -- the Dual mage, deep on her own bar or
    /// ascended. `false` for the other five classes, always.
    ///
    /// The simulation's answer, `sim::state::floating`, carried through
    /// `PlayerView`. It is the same predicate that makes her walk faster, so
    /// the pose and the speed cannot disagree about whether she is walking.
    pub floating: bool,
    /// **Over its head in water and in it** (`sim::water::afloat`, through
    /// `interp::PlayerView::afloat`): the body is held with its feet
    /// `sim::tuning::water_float` under the surface and swims, on the
    /// simulation's frame ([`swim`]).
    pub swimming: bool,
    /// The water its feet are under (`crate::wade`), if any.
    pub wade: Option<crate::wade::Wade>,
    pub speed: f32,
    /// Strafe and forward velocity in the character's own frame.
    pub travel: [f32; 2],
    /// The same two, eased.
    ///
    /// Two versions on purpose. The simulation goes from a standstill to a
    /// sprint in three frames and swaps travel direction in one, which no blend
    /// between walk cycles can follow -- so the *blend weights* read the eased
    /// pair. But a **choice** must read the real one: which way a dodge went is
    /// decided on its first frame and cannot be revised, and picking it from a
    /// value that is still catching up switches clips two frames into the roll.
    pub eased_speed: f32,
    pub eased_travel: [f32; 2],
    /// Where the body is in its stride, in cycles, wrapping.
    pub stride: f32,
    pub air_frames: u16,
    pub since_landed: u16,
    pub parried: u16,
    pub crouched_for: u16,
    pub stun_total: u16,
    pub impact: ImpactRecovery,
    pub rise: f32,
    /// Distance from the feet to the support below, in metres.
    pub clear: f32,
    /// Turns per second, positive to the character's right.
    pub turn_rate: f32,
    /// Radians above the horizon the current move was aimed along. Only the
    /// moves that actually leave along the crosshair use it.
    pub aim_pitch: f32,
    pub health: i32,
    /// Frames left of the between-rounds pause, if a round has ended.
    pub round_left: Option<u16>,
    /// Simulation frame. In the snapshot, so cyclic motion driven from it is
    /// deterministic -- and unlike the saturating counters it never stops
    /// advancing, which is what an idle that loops for twenty minutes needs.
    pub sim_frame: u32,
    /// How far a struck body is shaken off its mark, forward and back. See
    /// `interp::PlayerView::shudder`; added to the hips on top of whatever
    /// the clip does, so it shakes the body without choosing its pose.
    pub shudder: f32,
    /// A body reeling from the Plunge, and how long ago it landed
    /// (`interp::PlayerView::reel`).
    pub reel: u8,
    pub reel_age: u8,
    /// The ledge held, if any (`interp::Hold`): a hang, a shuffle or a climb
    /// instead of a flight.
    pub ledge: Option<crate::interp::Hold>,
    /// On a wall slide or kicking off a wall, if either (`interp::OnWall`):
    /// pressed to the face, or driving off it, instead of a flight.
    pub wall: Option<crate::interp::OnWall>,
    /// Show the skeleton at rest instead of animating it. The toggle exists so
    /// that "is this the clip or is this the rig?" can be answered in one
    /// keypress while looking at the thing.
    pub bind_pose: bool,
}

impl PoseInput {
    pub fn of(view: &PlayerView, class: Class, frame: &crate::Frame) -> PoseInput {
        PoseInput {
            class,
            action: view.action,
            grounded: view.grounded,
            crouching: view.crouching,
            floating: view.floating,
            swimming: view.afloat,
            wade: view.wade,
            speed: view.speed,
            travel: view.travel,
            eased_speed: view.speed,
            eased_travel: view.travel,
            stride: view.stride,
            air_frames: view.air_frames,
            since_landed: view.since_landed,
            parried: view.parried,
            crouched_for: view.crouched_for,
            stun_total: view.stun_total,
            impact: view.impact,
            rise: view.rise,
            clear: view.clear,
            turn_rate: view.turn_rate,
            aim_pitch: view.aim_pitch,
            health: view.health,
            round_left: frame.round_left,
            sim_frame: frame.sim_frame,
            shudder: view.shudder,
            reel: view.reel,
            reel_age: view.reel_age,
            ledge: view.ledge,
            wall: view.wall,
            bind_pose: false,
        }
    }
}

/// What produced a pose, as a number.
///
/// Only ever compared for equality. The renderer uses it to notice that the
/// character has switched to a different animation and cross-fade rather than
/// cut -- which is the one piece of animation state that is allowed to live
/// outside the snapshot, because a fade that hiccups across a rollback's one to
/// eight frames is imperceptible and a cut every time you start walking is not.
pub type Shape = u32;

/// The whole animation system, and what produced it.
pub fn pose_and_shape(input: PoseInput) -> (Pose, Shape) {
    let pose = pose_for(input);
    (pose, shape_of(input))
}

/// Which branch of the selection this state lands in.
///
/// Deliberately coarse: two frames of the same walk are the same shape, and a
/// walk and a run are too, because the blend between them is continuous and
/// fading it against itself would only soften it. What has to be caught is a
/// *discontinuity* -- walking into an attack, an attack into a hit.
fn shape_of(input: PoseInput) -> Shape {
    /// Added to an action's shape in the water.
    const SWUM: Shape = 1000;
    if input.health <= 0 {
        return 1;
    }
    match input.impact {
        ImpactRecovery::Airborne { can_recover: false } => return 221,
        ImpactRecovery::Airborne { can_recover: true } => return 222,
        ImpactRecovery::Prone { can_recover: false } => return 223,
        ImpactRecovery::Prone { can_recover: true } | ImpactRecovery::Rising => return 224,
        ImpactRecovery::None => {}
    }
    if undecided(&input) {
        return shape_of(PoseInput {
            action: Action::Free,
            ..input
        });
    }
    // The same action in the water and out of it are two pictures, so a blow
    // that lifts a swimmer clear fades, and so does the fall back in. A free
    // swimmer has its own numbers below.
    if input.swimming && !matches!(input.action, Action::Free) {
        let dry = shape_of(PoseInput {
            swimming: false,
            ..input
        });
        return dry + SWUM;
    }
    match input.action {
        // Four phases of one move, not three plus a prelude: a channel is the
        // wind-up held open, and the frame the button comes up is the frame the
        // clip carries on from. Fading between them would blur the contact
        // frame, which is the one frame that must be sharp.
        Action::Channel { kind, .. }
        | Action::Startup { kind, .. }
        | Action::Active { kind, .. }
        | Action::Recovery { kind, .. } => 100 + kind as u32,
        Action::Guard { .. } => 200,
        Action::BlockStun { .. } => 201,
        Action::HitStun { .. } => 202,
        Action::Stagger { .. } => 203,
        Action::Held { .. } => 204,
        Action::Dodge { .. } => 205,
        Action::Free => {
            if let Some(hold) = input.ledge {
                match on_the_ledge(hold) {
                    Holding::Hang => 212,
                    Holding::Shuffle { right: true } => 213,
                    Holding::Shuffle { right: false } => 214,
                    Holding::Climb => 215,
                }
            } else if input.swimming
                || input.wade.is_some_and(|w| w.depth > 0.1) && !input.floating && !input.crouching
            {
                // Wading, treading water and swimming are one shape: the pose itself
                // runs from one to the other with the eased speed
                // (`swim::pose`), and a fade on top of that only held a frozen
                // frame.
                220
            } else if let Some(wall) = input.wall {
                // A side each, so changing which side of her the wall is on
                // is a fade rather than a cut from one mirror to the other.
                match (wall.kick.is_some(), wall.left) {
                    (false, true) => 216,
                    (false, false) => 217,
                    (true, true) => 218,
                    (true, false) => 219,
                }
            } else if !input.grounded {
                206
            } else if input.crouching {
                207
            } else if input.floating {
                // Floating and standing are different animations and the bar
                // can cross its threshold in one frame, so this needs a shape
                // of its own or coming out of depth is a cut from a hover to a
                // walk. Still and moving are separate for the reason below.
                if input.speed < 0.5 { 210 } else { 211 }
            } else if input.speed < 0.5 {
                // Standing and moving are different animations, and the
                // simulation goes from one to the other in a single frame -- it
                // has no ground friction to speak of, on purpose. Without the
                // distinction here, stopping is a cut from a full sprint to an
                // idle with nothing in between.
                208
            } else {
                209
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The Reaver's shadow
// ---------------------------------------------------------------------------

/// What the second body is doing with itself, in the terms posing needs.
///
/// A renderer-side reading of `sim::class::Ghost`, with the frame counts the
/// clips are indexed by already worked out. Kept separate from the simulation's
/// enum so the two flights -- out to the spot, and home again -- can share one
/// animation without the simulation having to agree that they are the same
/// thing, which they are not.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ghosting {
    /// At her shoulder, doing whatever she is doing a few frames late.
    Attending,
    /// Travelling, this many frames into it.
    Dashing(u16),
    /// Standing where it arrived, this many frames ago.
    Ready(u16),
}

/// The shadow's pose, and what produced it.
///
/// **Her animation is the default.** The shadow is a copy of her, so almost
/// everything it does is one of her clips played late — `input.action` is the
/// echo, already lagged by the simulation, and everything from the walk cycle
/// to a Slash comes straight out of [`pose_for`]. Two things are the shadow's
/// own, and only two: crossing the arena, and standing where it landed.
pub fn shadow_pose_and_shape(input: PoseInput, doing: Ghosting) -> (Pose, Shape) {
    // A copy of a swing beats standing about. A shadow out on the field is
    // still throwing her moves, and the ready stance must not eat them.
    if input.action.attack_kind().is_some() {
        return pose_and_shape(input);
    }
    match doing {
        Ghosting::Attending => pose_and_shape(input),
        Ghosting::Dashing(frame) => (
            crate::pose::secondary(Clip::ShadowDash.at(frame as u32)),
            300,
        ),
        Ghosting::Ready(since) => (
            crate::pose::secondary(Clip::ShadowReady.at(since as u32)),
            301,
        ),
    }
}

/// Renderer-local cross-fade between animations.
///
/// Held outside the snapshot on purpose. A rollback rewinds the fade to
/// whatever it was, which is wrong by up to eight frames of blend weight and
/// invisible; cutting straight from a walk into a wind-up is visible every
/// single time.
#[derive(Clone, Copy, Debug)]
pub struct Crossfade {
    /// What was on screen when the animation last changed.
    from: Pose,
    /// What was on screen last frame, which is what the next fade starts from.
    drawn: Pose,
    shape: Shape,
    /// Frames of fade left.
    left: f32,
    /// Frames the fade runs for.
    length: f32,
    /// How fast the body is going, smoothed.
    ///
    /// Only the blend weights read this -- the stride phase comes from the
    /// simulation, so smoothing the speed cannot make the legs run on the spot.
    /// It exists because the simulation accelerates from a standstill to a
    /// sprint in three frames, and blending idle to walk to run that fast is a
    /// pop however good the clips are.
    speed: f32,
    /// Which way the body is going, smoothed.
    ///
    /// The four directional walk clips are blended by this, and the raw value
    /// changes in one frame when a key goes down -- so a step to the side
    /// arrives as a cut from one cycle to another. Smoothing the *direction*
    /// rather than fading the result is the better fix: the stride phase still
    /// comes from distance walked, so the feet stay where they belong while the
    /// body turns into the new direction over a few frames.
    travel: [f32; 2],
    /// How far the drawn body is turned off its facing, eased toward
    /// `interp::OnWall::turn` (and back to nothing off the wall). Read by the
    /// renderer through [`Crossfade::turn`]. Renderer-local for the same
    /// reason the fade is: a turn that hiccups across a rollback is
    /// imperceptible, and a body that snaps a quarter turn round the frame a
    /// slide starts is not.
    turn: f32,
    /// The body's lean into its going and its changes of speed
    /// (`crate::lean`), laid over whatever the fade says.
    lean: crate::lean::Lean,
}

/// Frames a change of animation fades over.
const FADE: f32 = 6.0;
/// A swimmer's blow or a short heavy hit on the floor. A regular fade
/// would cover the recoil and reveal only the recovery.
const BLOW_FADE: f32 = 2.0;

/// How fast a catch is drawn: a grab should feel caught.
const CAUGHT_FADE: f32 = 3.0;

/// Is `shape` one of the ledge's (`shape_of`)?
fn on_a_ledge(shape: Shape) -> bool {
    (212..=215).contains(&shape)
}

/// How fast the drawn body turns side-on to a wall, and back: the share of
/// what is left closed each second, as a rate. About a tenth of a second to
/// most of the way.
const TURNING_IN: f32 = 18.0;
/// And back to its facing for a swimmer who does something: most of the way in
/// three frames.
const TURNING_BACK: f32 = 36.0;
/// A free swimmer coming round to the way it goes: most of the way in 0.15 s.
const TURNING_SWUM: f32 = 13.0;

impl Default for Crossfade {
    fn default() -> Self {
        Crossfade {
            from: Pose::rest(),
            drawn: Pose::rest(),
            shape: Shape::MAX,
            left: 0.0,
            length: FADE,
            speed: 0.0,
            travel: [0.0, 1.0],
            turn: 0.0,
            lean: crate::lean::Lean::default(),
        }
    }
}

impl Crossfade {
    /// The shadow's pose this frame, faded the same way hers is.
    ///
    /// The fade is what turns "travelling" into "arrived": the dash clip and
    /// the ready stance are two shapes, so the moment the flight ends the
    /// second body eases out of the lean and into a guard without anybody
    /// authoring the transition.
    pub fn shadow(&mut self, input: PoseInput, doing: Ghosting, dt: f32) -> Pose {
        let input = self.eased(input, dt);
        let (target, shape) = shadow_pose_and_shape(input, doing);
        self.blend_into(target, shape, dt)
    }

    /// Pose this frame, fading out of whatever was on screen when the animation
    /// last changed. `dt` is real seconds, so the fade is the same length at any
    /// refresh rate.
    pub fn pose(&mut self, input: PoseInput, dt: f32) -> Pose {
        let input = self.eased(input, dt);
        self.turn_toward(input, dt);
        // The shape is decided by the real speed, so stopping still starts a
        // fade at the moment it happens; only the blending is eased.
        let shape = shape_of(input);
        let target = pose_for(input);
        let blow = match input.action {
            Action::HitStun { .. } => {
                input.swimming || input.grounded && short_heavy(input.stun_total)
            }
            Action::Stagger { .. } => input.swimming,
            _ => false,
        };
        let across_surface = shape_of(PoseInput {
            swimming: !input.swimming,
            ..input
        });
        let changed = shape != self.shape;
        // Not on the first picture, and not the same blow crossing the surface.
        let impact = input.impact != ImpactRecovery::None;
        let fresh =
            changed && self.shape != Shape::MAX && (impact || blow && self.shape != across_surface);
        if changed {
            self.length = if fresh {
                BLOW_FADE
            } else if on_a_ledge(shape) && !on_a_ledge(self.shape) {
                CAUGHT_FADE
            } else {
                FADE
            };
        }
        if fresh {
            // Start a frame in, so the first picture of the blow already has
            // half of it.
            self.from = self.drawn;
            self.shape = shape;
            self.left = self.length - 1.0;
        }
        let pose = self.blend_into(target, shape, dt);
        // Only a body on its feet doing nothing but moving leans into it:
        // an attack, a dodge or a flight carries its own weight.
        let free = input.grounded
            && !input.bind_pose
            && input.health > 0
            && input.ledge.is_none()
            && input.wall.is_none()
            && matches!(input.action, Action::Free);
        self.lean.step(input.travel, free, dt);
        self.lean.over(pose)
    }

    /// How far the drawn body is turned off its facing this frame, in
    /// radians about the vertical, the engine's way round: draw the body at
    /// the facing's yaw plus this. Nought except on a wall
    /// (`interp::OnWall::turn`).
    pub fn turn(&self) -> f32 {
        self.turn
    }

    /// Ease the drawn turn toward the one the wall asks for, the short way
    /// round.
    fn turn_toward(&mut self, input: PoseInput, dt: f32) {
        use std::f32::consts::{PI, TAU};
        // **A free swimmer turns its body to the way it goes**: a crawl
        // sliding sideways is nobody swimming. Backward it keeps its facing
        // and sculls. Anything it does (a blow, a dodge) turns it back at
        // once, so the blow is drawn where it lands.
        let [strafe, forward] = input.travel;
        let free = matches!(input.action, Action::Free);
        // On a ledge she faces it square, at once: her hands are on it.
        if input.ledge.is_some() {
            self.turn = 0.0;
            return;
        }
        let target = match input.wall {
            Some(wall) if !input.bind_pose => wall.turn,
            _ if input.swimming
                && free
                && !input.bind_pose
                && input.health > 0
                && input.speed > 0.3
                && !crate::interp::swims_backward(input.travel) =>
            {
                strafe.atan2(forward) * crate::wade::swim_share(&input)
            }
            _ => 0.0,
        };
        let wrap = |a: f32| (a + PI).rem_euclid(TAU) - PI;
        let step = wrap(target - self.turn);
        let rate = match input.swimming {
            true if free => TURNING_SWUM,
            true => TURNING_BACK,
            false => TURNING_IN,
        };
        let k = 1.0 - (-dt * rate).exp();
        self.turn = wrap(self.turn + step * k);
    }

    /// Fill in the eased half of the input: how fast this body is going and
    /// which way, both smoothed.
    fn eased(&mut self, input: PoseInput, dt: f32) -> PoseInput {
        let mut input = input;
        // Slower coming down than going up. Starting to run is a decision and
        // should look like one; stopping is momentum running out, and blending
        // a sprint into an idle in five frames looks like the character was
        // switched off rather than slowed down.
        // A swimmer carried backward is not stroking: its eased speed goes
        // toward nought, so it sculls upright and the dodge backward does not
        // end lying forward into a crawl.
        let swum = crate::wade::swim_share(&input) > 0.5;
        let speed = if swum && crate::interp::swims_backward(input.travel) {
            0.0
        } else {
            input.speed
        };
        // A swimmer gathers way slowly: the lie from upright to level is a
        // third of a second's work, not three frames'.
        let rate = match swum {
            true if speed > self.speed => 0.06,
            _ if speed > self.speed => 0.20,
            _ => 0.075,
        };
        let k = (dt * 60.0 * rate).clamp(0.0, 1.0);
        self.speed += (speed - self.speed) * k;
        input.eased_speed = self.speed;
        input.eased_travel = self.smooth_travel(input.travel, dt);
        input
    }

    /// Ease from whatever is on screen into `target`, starting a new fade when
    /// the shape changes. Shared by her and by her shadow, because a fade is a
    /// fade whichever body it is on.
    fn blend_into(&mut self, target: Pose, shape: Shape, dt: f32) -> Pose {
        if shape != self.shape {
            // Fade from the picture that was actually on screen, not from the
            // old clip's idea of this frame: the point is that nothing jumps,
            // and a fade interrupted halfway has to continue from where it got
            // to rather than snapping back to where it started.
            self.from = if self.shape == Shape::MAX {
                target
            } else {
                self.drawn
            };
            self.shape = shape;
            self.left = self.length;
        }
        let out = if self.left > 0.0 {
            // Eased, so the fade has no corner at either end.
            let t = 1.0 - (self.left / self.length).clamp(0.0, 1.0);
            let k = t * t * (3.0 - 2.0 * t);
            if k > 0.0 {
                same_reading(self.from, &target).blend(&target, k)
            } else {
                self.from
            }
        } else {
            target
        };
        self.left = (self.left - dt * 60.0).max(0.0);
        self.drawn = out;
        out
    }

    /// Ease the travel *direction*, and give it the eased speed.
    ///
    /// The direction is remembered when the body stops, rather than collapsing
    /// to nothing: the eased speed takes several frames to come down, and a
    /// direction of zero during those frames leaves the walk blend with no
    /// clips to weight and nothing to draw.
    fn smooth_travel(&mut self, want: [f32; 2], dt: f32) -> [f32; 2] {
        let speed = (want[0] * want[0] + want[1] * want[1]).sqrt();
        if speed >= 0.2 {
            // Turned round to it, never averaged toward it (2026-12-26). The
            // average of a direction and its exact opposite, made one long
            // again, is the direction it started from: a run straight back
            // after a run ahead kept the forward run's legs for as long as it
            // lasted, and a left after a right the same.
            let k = (dt * 60.0 * 0.16).clamp(0.0, 1.0);
            let from = self.travel[0].atan2(self.travel[1]);
            let to = want[0].atan2(want[1]);
            let whole = std::f32::consts::TAU;
            let by = (to - from + 1.5 * whole).rem_euclid(whole) - 0.5 * whole;
            let (x, z) = (from + by * k).sin_cos();
            self.travel = [x, z];
        }
        [self.travel[0] * self.speed, self.travel[1] * self.speed]
    }
}

/// `from` with each upper arm's three angles written the way round that is
/// nearest `to`'s. Swing, spread and twist say every rotation twice
/// (`skeleton::other_reading`), and an arm near overhead is solved now one way
/// and now the other: blended number by number across the two it would wind
/// right round, between two poses that look alike.
pub(crate) fn same_reading(mut from: Pose, to: &Pose) -> Pose {
    let skeleton = crate::pose::reference();
    for arm in [Joint::ArmL, Joint::ArmR] {
        let (a, b) = (from.angles(arm), to.angles(arm));
        let other = crate::skeleton::other_reading(skeleton.bone(arm), arm, a);
        let far = |r: [f32; 3]| (0..3).map(|i| (r[i] - b[i]).abs()).sum::<f32>();
        // Only a reading the joint can hold: one past its limits is another
        // pose.
        let limits = &skeleton.bone(arm).limits;
        let held = (0..3).all(|i| {
            let (lo, hi) = limits.channel(i);
            (lo..=hi).contains(&other[i])
        });
        if held && far(other) + 0.5 < far(a) {
            from.set_angles(arm, other);
        }
    }
    from
}

/// The whole animation system.
pub fn pose_for(input: PoseInput) -> Pose {
    if input.bind_pose {
        return Pose::rest();
    }
    let mut pose = chosen(input);
    // The shudder of a body that has just been struck, over whatever the clip
    // says. Forward and back along the body, which is the line the blow came
    // in on for anybody who was facing it.
    if input.shudder != 0.0 {
        pose.channels[2] += input.shudder;
    }
    if input.reel > 0 {
        reel_over(&mut pose, input.reel, input.reel_age);
    }
    // Neck, collarbones and toes, which no clip is asked to write.
    let mut pose = crate::pose::secondary_over(pose, !input.swimming);
    if input.health > 0
        && input.impact != ImpactRecovery::None
        && (input.grounded || input.rise < 0.0 && (0.0..1.0).contains(&input.clear))
    {
        // Between two planted keys the feet trace arcs. On the way down one
        // of those arcs can go through the floor before the shoulders land.
        let skeleton = crate::skeleton::skeleton_for(input.class);
        let skin = crate::skeleton::solve(&skeleton, &pose);
        let low = crate::dodge::lowest(&skin, &skeleton, crate::math::Quat::IDENTITY, [0.; 3]);
        let room = if input.grounded { 0.0 } else { input.clear };
        pose.channels[1] += (-room - low).max(0.0) / skeleton.scale;
    }
    // **A hanging body's hands go on the edge last** (`crate::ledge`): the
    // collarbones move the shoulders, and the hands are solved from where
    // they end up.
    match input.ledge {
        // Out of the water is a haul of its own.
        Some(crate::interp::Hold {
            grip: sim::state::Grip::Out,
            rim: Some(rim),
            length,
            time,
            ..
        }) if input.action == Action::Free && input.health > 0 => {
            let stood = Clip::LedgeClimb.at(Clip::LedgeClimb.length() as u32 - 1);
            crate::ledge::haul(stood, input.class, &rim, time / length.max(1) as f32)
        }
        Some(crate::interp::Hold {
            rim: Some(rim),
            along,
            time,
            ..
        }) if input.action == Action::Free && input.health > 0 => {
            crate::ledge::hold(pose, input.class, &rim, along, time)
        }
        _ => pose,
    }
}

/// **The reel** (2026-12-16, the art pass A6, from play: "stagger the attacker
/// before they can get the attack off"). A body the Plunge landed on is
/// thrown back off his heels: the hips driven back and down, the knees gone,
/// the trunk and the head flung behind him and the arms thrown wide, the
/// pose a body takes when the blow he was winding up for is knocked out of
/// him. Laid over the stagger clip, which holds its first frame this long,
/// and a function of how many frames ago the Plunge landed (`age`) only --
/// quick in (three frames, overshooting), held, and eased out before the
/// stagger itself ends. `kind` 2, a Plunge that caught an attack coming,
/// reels further.
pub fn reel_over(pose: &mut Pose, kind: u8, age: u8) {
    use crate::skeleton::Joint;
    let a = age as f32;
    let weight = if a < 3.0 {
        a / 3.0 * 1.25
    } else if a < 6.0 {
        1.25 - 0.25 * (a - 3.0) / 3.0
    } else if a < 18.0 {
        1.0
    } else {
        (1.0 - (a - 18.0) / 10.0).max(0.0)
    };
    let k = weight * if kind >= 2 { 1.2 } else { 1.0 };
    let mut add = |j: Joint, c: usize, v: f32| {
        let i = 3 + j.index() * 3 + c;
        pose.channels[i] += v * k;
    };
    add(Joint::Root, 0, 0.24);
    add(Joint::Spine, 0, 0.22);
    add(Joint::Chest, 0, 0.20);
    add(Joint::Neck, 0, 0.20);
    add(Joint::Head, 0, 0.35);
    // Arms thrown out and back.
    for arm in [Joint::ArmL, Joint::ArmR] {
        add(arm, 0, 0.9);
        add(arm, 1, 0.9);
    }
    for fore in [Joint::ForearmL, Joint::ForearmR] {
        add(fore, 0, 0.5);
    }
    // The knees gone.
    for (thigh, shin) in [(Joint::ThighL, Joint::ShinL), (Joint::ThighR, Joint::ShinR)] {
        add(thigh, 0, 0.55);
        add(shin, 0, 0.95);
    }
    pose.channels[1] -= 0.22 * k;
    pose.channels[2] -= 0.32 * k;
}

/// The pose the clips say, before anything is laid over it.
fn chosen(input: PoseInput) -> Pose {
    // Dead overrides everything. A body that keeps guarding after the round is
    // over reads as a bug even when every other frame is right.
    if input.health <= 0 {
        if let Some(left) = input.round_left {
            let total = sim::tuning::round_over_frames();
            return Clip::Defeat.at(total.saturating_sub(left) as u32);
        }
        return Clip::Defeat.at(0);
    }

    if let Some(pose) = impact_pose(input) {
        return pose;
    }

    // **A Dual mage's click not yet a tap or a hold** (2026-10-13): her body
    // is free until it is one or the other, so neither the auto's clip nor
    // the spell's has begun when the other comes out.
    if undecided(&input) {
        return free(input);
    }
    match input.action {
        // A channel sits on the move's first frame for as long as it is held:
        // the body is coiled, and `attack` reads an elapsed of zero for any
        // action that is not one of the three timed phases.
        Action::Channel { kind, .. }
        | Action::Startup { kind, .. }
        | Action::Active { kind, .. }
        | Action::Recovery { kind, .. } => {
            let pose = attack(input, kind);
            if input.swimming {
                swim_attack(input, pose)
            } else {
                pose
            }
        }
        Action::Guard { held } => guard(input, held),
        Action::BlockStun { left } => from_the_end(Clip::BlockStun, left),
        Action::HitStun { left } => {
            if input.swimming {
                swim_hit(input, left)
            } else if !input.grounded {
                Clip::Launched.at(input.air_frames as u32)
            } else if short_heavy(input.stun_total) {
                // Shake holds for 18 frames. Counting back from 25 would
                // freeze on frame 7, past both the blast and the first step.
                let elapsed = input.stun_total.saturating_sub(left);
                let end = Clip::HitHeavy.length() - 1;
                Clip::HitHeavy.at_fractional(f32::from(elapsed * end) / f32::from(input.stun_total))
            } else if input.stun_total > Clip::HitLight.length() {
                from_the_end(Clip::HitHeavy, left)
            } else {
                from_the_end(Clip::HitLight, left)
            }
        }
        Action::Stagger { left } => swim_stagger(input, from_the_end(Clip::Stagger, left)),
        // Held loops for as long as somebody is holding you, so it wants a
        // clock that keeps going rather than one that ends.
        Action::Held { .. } => over_the_tread(input, Clip::Grabbed.at(input.sim_frame)),
        Action::Dodge { left } => dodge(input, left),
        Action::Free => free(input),
    }
}

/// The shoulders give on landing, then take weight again when a grounded escape
/// opens. Place the palms on the floor at each key. The original defeat keys
/// let the arms go limp through the ground after the body falls.
fn impact_pose(input: PoseInput) -> Option<Pose> {
    use std::sync::LazyLock;

    static DOWN: LazyLock<Pose> = LazyLock::new(|| {
        Clip::Defeat
            .at(39)
            .hip_l(-30., 5., 0.)
            .knee_l(25.)
            .hip_r(-42., 15., 0.)
            .knee_r(21.)
            .ankles(45., 0., 0.)
            .shoulder_l(42., 36., 55.)
            .elbow_l(130.)
            .shoulder_r(8., 58., 73.)
            .elbow_r(145.)
            .wrists(-12., 0., 0.)
    });
    static BRACED: LazyLock<Pose> = LazyLock::new(|| {
        Clip::Defeat
            .at(30)
            .hip_l(-10., 10., 0.)
            .knee_l(40.)
            .hip_r(-14., 25., 0.)
            .knee_r(40.)
            .ankles(45., 0., 0.)
            .shoulder_l(51., 46., 10.)
            .elbow_l(88.)
            .shoulder_r(-4., 71., 14.)
            .elbow_r(116.)
            .wrists(-12., 0., 0.)
    });
    static KNEEL: LazyLock<Pose> = LazyLock::new(|| {
        Clip::Defeat
            .at(18)
            .plant_l([-0.16, 0.08, 0.16])
            .plant_r([0.17, 0.11, -0.42])
    });
    // **The window is open: the body gathers to rise** (`docs/context/intent/recovery.md`,
    // the blind reads of the first hunt's film). Not a held version of the
    // landing: halfway from it to the kneel, so one knee is drawn under the
    // hips and the chest and head come up off the floor, with one palm planted
    // ahead -- the shape of somebody about to push up. It is shown from the
    // frame the window opens (`Prone { can_recover: true }`) until the
    // fighter acts or the window closes, and the flat `DOWN` is what came
    // before it, so the change between the two is the cue, on the body.
    static GATHER: LazyLock<Pose> = LazyLock::new(|| {
        let a = *BRACED;
        let b = *KNEEL;
        same_reading(a, &b)
            .blend(&b, 0.2)
            .plant_l([-0.16, 0.08, 0.14])
            .plant_r([0.17, 0.11, -0.62])
            .reach_r([0.30, 0.02, 0.42])
            .head(-14., 0., 0.)
    });

    // Downed hips rest at floor height regardless of how long the standing
    // legs are. Apply in reference metres; the skin scales once per build.
    let on_floor = |mut pose: Pose| {
        let build = crate::skeleton::build_for(input.class);
        pose.channels[1] += (1.0 - build.limb) * crate::pose::reference().leg_reach();
        pose
    };
    let elapsed = input.stun_total.saturating_sub(input.action.frames_left());
    let mix = |a: Pose, b: Pose, t: f32| {
        let t = t.clamp(0.0, 1.0);
        same_reading(a, &b).blend(&b, t * t * (3.0 - 2.0 * t))
    };
    Some(match input.impact {
        ImpactRecovery::None => return None,
        ImpactRecovery::Airborne { can_recover } => {
            let thrown = Clip::Launched.at(u32::from(elapsed));
            let body = if can_recover {
                // Draw one knee and both arms in. The fighter is still falling
                // until a jump actually rights them on this trajectory.
                thrown
                    .spine(14., -3., 10.)
                    .head(12., -4., 4.)
                    .hip_l(70., 8., 0.)
                    .knee_l(100.)
                    .shoulder_l(28., 20., 0.)
                    .elbow_l(68.)
                    .shoulder_r(8., 26., 0.)
                    .elbow_r(52.)
            } else {
                thrown
            };
            // Spread the turn toward the floor over the last six ticks of
            // descent. A ledge far below must leave the body in flight.
            if input.rise < -0.1 && input.clear >= 0.0 {
                let remaining = input.clear / -input.rise;
                mix(body, on_floor(*BRACED), 1.0 - remaining / 0.10)
            } else {
                body
            }
        }
        ImpactRecovery::Prone { can_recover: false } => {
            on_floor(mix(*BRACED, *DOWN, f32::from(elapsed) / 5.0))
        }
        ImpactRecovery::Prone { can_recover: true } => on_floor(*GATHER),
        ImpactRecovery::Rising => {
            let t = f32::from(elapsed) / f32::from(input.stun_total.saturating_sub(1).max(1));
            if t < 0.45 {
                on_floor(mix(*GATHER, *KNEEL, t / 0.45))
            } else {
                mix(on_floor(*KNEEL), grounded(input), (t - 0.45) / 0.55)
            }
        }
    })
}

/// Is this the Dual mage's click held but not yet decided -- the hold of one
/// of her long holds, which is a tap until it fills (`moves::Charge::TapOrHold`)?
fn undecided(input: &PoseInput) -> bool {
    matches!(
        input.action,
        Action::Channel { kind, .. }
            if sim::moves::charge(input.class, kind) == Some(sim::moves::Charge::TapOrHold)
    )
}

/// An attack, indexed by how far into the move it is.
///
/// The clip's length comes from the move table, so this is a straight
/// correspondence: clip frame *n* is move frame *n*, and the contact pose is on
/// the frame the hitbox appears. Nothing lines up by accident.
fn attack(input: PoseInput, kind: u8) -> Pose {
    let (startup, active, _) = sim::moves::frames(input.class, kind);
    let elapsed = match input.action {
        Action::Startup { left, .. } => startup.saturating_sub(left),
        Action::Active { left, .. } => startup + active.saturating_sub(left),
        Action::Recovery { left, .. } => {
            let (_, _, recovery) = sim::moves::frames(input.class, kind);
            startup + active + recovery.saturating_sub(left)
        }
        // A channel holds one frame of the clip for as long as it is held,
        // and which frame is which charge it is. A Grasp is wound up before
        // the move and coils on its first frame. A Strike is held *after*
        // the startup, with the fire gathered in her hands, so it holds the
        // last frame of the wind-up. The crack's hold is the stone kept
        // churning under the floor: hands raised and waiting, which is the
        // Fissure clip's own tell a quarter of the way into its startup.
        Action::Channel { .. } => match sim::moves::charge(input.class, kind) {
            Some(sim::moves::Charge::Strike) => startup.saturating_sub(1),
            Some(sim::moves::Charge::Crack) => startup / 4,
            _ => 0,
        },
        _ => 0,
    };
    let clip = move_clip(input.class, kind);
    let pose = aim_along(clip.at(elapsed as u32), input, kind);

    // A move you can walk during should walk. `mobility` is the fraction of
    // walking speed the move leaves you, and a poke thrown on the move with
    // its feet nailed down is the tell that an attack was animated in
    // isolation from the locomotion it interrupts.
    let mobility = sim::moves::get(input.class, kind).mobility as f32 / 100.0;
    if mobility > 0.05 && input.eased_speed > 0.6 && input.grounded {
        let weight = (input.eased_speed / RUN_AT).clamp(0.0, 1.0) * mobility * 0.7;
        let legs = locomotion(input);
        return pose.blend(&pose.take_group(&legs, Group::Legs), weight);
    }
    pose
}

/// Tilt a shot's pose on to the line it is actually fired along.
///
/// The clips are authored level, because a clip is a shape and not an angle.
/// One move in the game leaves the body along the crosshair rather than along
/// the flat facing -- the Elementalist's auto, which is a ray -- and drawing
/// that one level meant the character threw a horizontal flick while the shot
/// went up at forty degrees. The bolt's own author's note said as much: the
/// off hand was "the only thing in the pose that says which way the bolt
/// went".
///
/// Spread over three joints rather than put on one. A body that aims upward
/// opens at the waist, opens again at the chest, and raises the shoulders; all
/// of it on the shoulder would be a raised arm on a level torso, which reads as
/// a shrug. The shares add to a little over one so the hand clears the line the
/// eye is on.
fn aim_along(pose: Pose, input: PoseInput, kind: u8) -> Pose {
    if !aims_along_the_crosshair(input.class, kind) {
        return pose;
    }
    let degrees = input.aim_pitch.to_degrees();
    if degrees.abs() < 0.5 {
        return pose;
    }
    // Negative bend opens the torso upward, positive swing lifts an arm
    // forward and up -- the conventions `view/tests/kinematics.rs` pins.
    let mut out = pose;
    for (joint, share) in [
        (Joint::Spine, -0.25),
        (Joint::Chest, -0.35),
        (Joint::ArmL, 0.55),
        (Joint::ArmR, 0.55),
    ] {
        let c = 0; // swing for a limb, bend for a torso segment: the same channel
        out.set_degrees(joint, c, out.degrees(joint, c) + degrees * share);
    }
    // The head goes with the aim, and by the whole angle: she is looking at
    // what she is shooting at, and a head left on the horizon is the one part
    // of this that would be noticed as wrong.
    out.set_degrees(Joint::Head, 0, out.degrees(Joint::Head, 0) - degrees * 0.6);
    out.clamped(crate::pose::reference())
}

/// Does this move leave the body at an angle, rather than level?
///
/// Straight from the move table, so the animation cannot disagree with the
/// simulation about which moves are tilted. Two of the four are: a skillshot
/// flies at what the crosshair is on, and a swing comes out along the body
/// tilted by the camera's pitch outside its dead zone. The other two are not —
/// a grounded cast comes out of the floor and the body is only gesturing at it,
/// and a move aimed at the mechanic is pointed at something the player placed
/// earlier.
///
/// The angle itself arrives as `aim_pitch`, already dead-zoned: by the time the
/// pose sees it, it is the angle the attack actually came out at.
pub fn aims_along_the_crosshair(class: Class, kind: u8) -> bool {
    // And the Twin lance: both arms go down the line the lance does.
    (class == Class::DualMage && kind == sim::moves::dual::TWIN_LANCE)
        || matches!(
            sim::moves::get(class, kind).aim(),
            sim::aim::Kind::Skillshot | sim::aim::Kind::Swing
        )
}

/// Which clip animates one class's move slot: every move its own, since
/// 2026-10-14.
///
/// Clamped to the last slot the class actually binds, so a class whose mechanic
/// is a state change rather than an ability never asks for a clip that does not
/// exist -- see `sim::moves::bound`.
pub fn move_clip(class: Class, slot: u8) -> Clip {
    // Clamped per class, because they no longer all have three: the Blood mage
    // has five and the Champion nineteen, one per square of its
    // weapon-by-stance grid. A slot a class does not have falls back to its
    // special.
    let slot = slot.min(sim::moves::slots(class) as u8 - 1);
    match (class.drawn_as(), slot) {
        // `drawn_as` never returns it: the Champion's clips are its own.
        (Class::Recruit, _) => Clip::ChampionSword,
        (Class::Bulwark, 0) => Clip::BulwarkPoke,
        (Class::Bulwark, 1) => Clip::BulwarkCommitted,
        (Class::Bulwark, 2) => Clip::BulwarkSpecial,
        (Class::Bulwark, 3) => Clip::BulwarkRebound,
        (Class::Bulwark, 4) => Clip::BulwarkRam,
        (Class::Bulwark, 5) => Clip::BulwarkUnload,
        (Class::Bulwark, _) => Clip::BulwarkShieldStep,
        (Class::Champion, 0) => Clip::ChampionSword,
        (Class::Champion, 1) => Clip::ChampionHammer,
        (Class::Champion, 2) => Clip::ChampionSpear,
        (Class::Champion, 3) => Clip::ChampionBackcut,
        (Class::Champion, 4) => Clip::ChampionUproot,
        (Class::Champion, 5) => Clip::ChampionSkewer,
        (Class::Champion, 6) => Clip::ChampionUpcut,
        (Class::Champion, 7) => Clip::ChampionEarthbreaker,
        (Class::Champion, 8) => Clip::ChampionWhirl,
        (Class::Champion, 9) => Clip::ChampionAirSword,
        (Class::Champion, 10) => Clip::ChampionAirHammer,
        (Class::Champion, 11) => Clip::ChampionAirSpear,
        (Class::Champion, 12) => Clip::ChampionRushSlash,
        (Class::Champion, 13) => Clip::ChampionRushSweep,
        (Class::Champion, 14) => Clip::ChampionRushStab,
        (Class::Champion, 15) => Clip::ChampionRisingCut,
        (Class::Champion, 16) => Clip::ChampionUppercut,
        (Class::Champion, 17) => Clip::ChampionPoleDrive,
        (Class::Champion, 18) => Clip::ChampionVault,
        (Class::Champion, 19) => Clip::ChampionCrescent,
        (Class::Champion, 20) => Clip::ChampionShockwave,
        (Class::Champion, 21) => Clip::ChampionRepel,
        (Class::Champion, 22) => Clip::ChampionThousandCuts,
        (Class::Champion, 23) => Clip::ChampionMeteor,
        (Class::Champion, 24) => Clip::ChampionHeavenPiercer,
        // The Bear, his ability: the heaviest overhead he has, stretched to
        // its frames.
        (Class::Champion, _) => Clip::ChampionEarthbreaker,
        (Class::ShadowReaver, 0) => Clip::ReaverPoke,
        (Class::ShadowReaver, 1) => Clip::ReaverCommitted,
        (Class::ShadowReaver, 2) => Clip::ReaverSpecial,
        (Class::ShadowReaver, 3) => Clip::ReaverMechanic,
        (Class::ShadowReaver, 4) => Clip::ReaverPlunge,
        (Class::ShadowReaver, 5) => Clip::ReaverFan,
        (Class::ShadowReaver, 6) => Clip::ReaverWhirl,
        (Class::ShadowReaver, 7) => Clip::ReaverGallows,
        (Class::ShadowReaver, 8) => Clip::ReaverTumble,
        (Class::ShadowReaver, 9) => Clip::ReaverRisingWhirl,
        (Class::ShadowReaver, 10) => Clip::ReaverShuriken,
        (Class::ShadowReaver, _) => Clip::ReaverLever,
        (Class::Elementalist, 0) => Clip::ElementalistPoke,
        (Class::Elementalist, 1) => Clip::ElementalistCommitted,
        (Class::Elementalist, 2) => Clip::ElementalistSpecial,
        (Class::Elementalist, 3) => Clip::ElementalistHeavy,
        (Class::Elementalist, 4) => Clip::ElementalistAirBolt,
        (Class::Elementalist, 5) => Clip::ElementalistGale,
        (Class::Elementalist, 6) => Clip::ElementalistLandfall,
        (Class::Elementalist, 7) => Clip::ElementalistCinder,
        (Class::Elementalist, 8) => Clip::ElementalistUpdraft,
        (Class::Elementalist, 9) => Clip::ElementalistDowndraft,
        (Class::Elementalist, 10) => Clip::ElementalistQuake,
        (Class::Elementalist, 11) => Clip::ElementalistTremor,
        (Class::Elementalist, 12) => Clip::ElementalistAirBall,
        (Class::Elementalist, 13) => Clip::ElementalistFireCarpet,
        (Class::Elementalist, 14) => Clip::ElementalistFireFountain,
        (Class::Elementalist, 15) => Clip::ElementalistEarthJump,
        (Class::Elementalist, _) => Clip::ElementalistVise,
        // Her territory (2026-10-18): the Sweep, the Reap and the Harvest
        // are the scythe swung, the haft clip drawn for the Rising reap; a
        // heart is planted with the summoning lift.
        // The Cast is thrown (2026-11-07): the head is the blade, cast off
        // the haft's end like a line off a rod.
        (Class::BloodMage, 0) => Clip::BloodThrow,
        (Class::BloodMage, 1) => Clip::BloodCommitted,
        (Class::BloodMage, 2) => Clip::BloodSpecial,
        (Class::BloodMage, 3) => Clip::BloodMechanic,
        (Class::BloodMage, 4) => Clip::BloodSweep,
        (Class::BloodMage, 5) => Clip::BloodSummon,
        (Class::BloodMage, 6) => Clip::BloodWings,
        (Class::BloodMage, 7) => Clip::BloodUpheaval,
        (Class::BloodMage, 8) => Clip::BloodStake,
        (Class::BloodMage, 9) => Clip::BloodCoagulate,
        (Class::BloodMage, 10) => Clip::BloodSweep,
        (Class::BloodMage, 11) => Clip::BloodVines,
        (Class::BloodMage, 12) => Clip::BloodCascade,
        (Class::BloodMage, 14) => Clip::BloodThorns,
        (Class::BloodMage, _) => Clip::BloodSweep,
        // A clip per move since 2026-10-14. The Dual mage's spellbook
        // (2026-10-12) came after the clips drawn for her old kit, so hers
        // are the clips she has, by what each move does with her arms.
        (Class::DualMage, 0) => Clip::DualDark,
        (Class::DualMage, 1) => Clip::DualSpecial,
        // Judgement is a dash out on the press since 2026-11-08: the sweep's
        // heave, as the Abyss is, not the verdict over her head.
        (Class::DualMage, 2) => Clip::DualSweep,
        (Class::DualMage, 3) => Clip::DualSweep,
        (Class::DualMage, 4) => Clip::DualLight,
        (Class::DualMage, 5) => Clip::DualDark,
        (Class::DualMage, 6) => Clip::DualLight,
        // Phase and the Equinox kept their numbers through her spellbook, so
        // the clips drawn for them on 2026-10-14 are theirs still.
        (Class::DualMage, 7) => Clip::DualPhase,
        (Class::DualMage, 8) => Clip::DualDarkLance,
        (Class::DualMage, 9) => Clip::DualSweep,
        (Class::DualMage, 10) => Clip::DualEquinox,
        (Class::DualMage, 11) => Clip::DualDarkLance,
        (Class::DualMage, 12) => Clip::DualDark,
        (Class::DualMage, 13) => Clip::DualSweep,
        (Class::DualMage, 14) => Clip::DualLightLance,
        // The long holds (2026-10-12): the cloud and the disk are raised over
        // her head, so both are the raised special; the flurry is the whole
        // body thrown down a line, the sweep's heave.
        // The storm since 2026-11-08 is a leap and a flip in: arms drawn in
        // and pushed through, Phase's carry, while `interp::roll_of` turns
        // her over.
        (Class::DualMage, 15) => Clip::DualPhase,
        (Class::DualMage, 16) => Clip::DualSpecial,
        (Class::DualMage, 17) => Clip::DualSweep,
        (Class::DualMage, 18) => Clip::DualTwinLance,
        (Class::DualMage, _) => Clip::DualSpecial,
    }
}

fn guard(input: PoseInput, held: u16) -> Pose {
    // A parry that just landed takes over. It is the one piece of feedback the
    // defender gets for the hardest input in the game.
    if input.parried > 0 {
        let elapsed = sim::state::PARRY_FLOURISH.saturating_sub(input.parried);
        return Clip::Parry.at(elapsed as u32);
    }
    let entry = Clip::GuardIn.length();
    if held < entry {
        Clip::GuardIn.at(held as u32)
    } else {
        Clip::GuardIdle.at((held - entry) as u32)
    }
}

/// Hits too long for the light clip but too short to start the heavy
/// one at contact when counted from the end.
fn short_heavy(total: u16) -> bool {
    total > Clip::HitLight.length() && total < Clip::HitHeavy.length() - 1
}

/// Index a clip backwards from its last frame, so it finishes exactly as the
/// countdown does.
fn from_the_end(clip: Clip, left: u16) -> Pose {
    let last = clip.length().saturating_sub(1);
    clip.at(last.saturating_sub(left.min(last)) as u32)
}

fn dodge(input: PoseInput, left: u16) -> Pose {
    if input.swimming {
        return swim_dodge(input, left);
    }
    if !input.grounded {
        let len = Clip::AirDodge.length();
        return Clip::AirDodge.at(len.saturating_sub(left) as u32);
    }
    // Which way the body is actually going, and whose roll it is. The turn
    // that carries this clip over is read off the same two
    // (`interp::roll_of`), so the two cannot disagree.
    let clip = crate::dodge::clip(input.class, crate::dodge::way(input.travel));
    let len = clip.length();
    clip.at(len.saturating_sub(left) as u32)
}

/// Nobody is doing anything to this character and it is not attacking: the
/// state a player spends most of a match in, and the one worth the most care.
fn free(input: PoseInput) -> Pose {
    if let Some(hold) = input.ledge {
        return ledge(hold);
    }
    // **In water**, drawn off its depth (`crate::wade`): the walk taken as
    // the water lets it be, and past a body's head easing into the swim.
    if let Some(wade) = input.wade
        && !input.floating
        && !input.crouching
    {
        let share = crate::wade::swim_share(&input);
        if share >= 1.0 {
            return crate::swim::free(&input);
        }
        // The water takes a landing: coming up out of a swim is not a fall.
        let mut walk = input;
        if wade.depth >= 0.9 {
            walk.air_frames = 0;
        }
        let wading = crate::wade::over(&walk, wade, on_the_floor(walk));
        if share <= 0.0 {
            return wading;
        }
        let swim = crate::swim::free(&input);
        return crate::wade::ease(wading, swim, share);
    }
    // **Swimming** is not a flight: a body in deep water is never grounded
    // (`sim::water`), and would take the airborne pose without this.
    if input.swimming {
        return crate::swim::free(&input);
    }
    if let Some(wall) = input.wall {
        return on_the_wall(input, wall);
    }
    if !input.grounded {
        return airborne(input);
    }

    on_the_floor(input)
}

/// A body on its feet: standing, walking, running, or just landed.
fn on_the_floor(input: PoseInput) -> Pose {
    // Landing, if the flight was long enough to be worth acknowledging.
    if input.air_frames >= LANDING_WORTH_PLAYING {
        let clip = if input.air_frames >= HARD_FALL {
            Clip::LandHeavy
        } else {
            Clip::LandSoft
        };
        let elapsed = input.since_landed.saturating_sub(1);
        if elapsed < clip.length() {
            let landing = clip.at(elapsed as u32);
            // Blend out of the landing into whatever the player is already
            // doing, rather than locking the controls away for its duration.
            let out = (elapsed as f32 / clip.length() as f32).powi(2);
            return landing.blend(&grounded(input), out);
        }
    }

    grounded(input)
}

/// The lean a fighting swimmer's body keeps, in degrees: treading, and under
/// way. A crawl lies at about sixty; a blow is thrown from half up.
const FIGHT_LEAN: [f32; 2] = [24.0, 36.0];
/// How much higher a swimmer who fights under way rides than one who treads,
/// in metres over the feet: part of the way to the crawl's, and no more,
/// because the blow lands where it would have on land.
const FIGHT_RISE: f32 = 0.12;

/// How far into the stroke a swimming body is, from treading to going.
fn under_way(input: &PoseInput) -> f32 {
    ((input.eased_speed - 0.15) / (WALK_AT * 0.5)).clamp(0.0, 1.0)
}

/// **A swimmer who attacks or channels** (`docs/world/water-bodies/
/// swim-attack-pose.md`): the swim's hips and legs, with the move's torso,
/// head and arms over them.
///
/// The body keeps part of the swim's forward lean, so the change does not read
/// as standing up, and gives half of it back at the waist and the shoulders:
/// the arms point where they pointed, so the drawn weapon stays on the move's
/// volume, and the eyes stay on the target. The hips keep the move's own reach
/// forward and aside, and never sink under where treading holds them.
fn swim_attack(input: PoseInput, clip: Pose) -> Pose {
    let base = crate::swim::pose(&input);
    let tread = treading(input);
    let moving = under_way(&input);
    let mut out = clip.take_group(&base, Group::Legs);
    let scale = crate::skeleton::build_for(input.class).scale.max(0.1);
    out.channels[1] = clip.channels[1].max(tread.channels[1]) + moving * FIGHT_RISE / scale;

    let lean = FIGHT_LEAN[0] + (FIGHT_LEAN[1] - FIGHT_LEAN[0]) * moving;
    let was = clip.degrees(Joint::Root, 0);
    // The hips' own limit: a move already bent over takes only what is left.
    let added = (was + lean).min(50.0) - was;
    let added = added.max(0.0);
    out.set_degrees(Joint::Root, 0, was + added);
    let back = added * 0.5;
    out.set_degrees(Joint::Spine, 0, out.degrees(Joint::Spine, 0) - back);
    out.set_degrees(Joint::Head, 0, out.degrees(Joint::Head, 0) - back);
    for arm in [Joint::ArmL, Joint::ArmR] {
        out.set_degrees(arm, 0, out.degrees(arm, 0) + back);
    }
    out.clamped(crate::pose::reference())
}

/// The upper body: what a swimmer keeps of a clip drawn standing.
const UPPER: [Group; 4] = [Group::Spine, Group::Chest, Group::Head, Group::Arms];

/// A swimmer's tread, whatever its speed.
fn treading(input: PoseInput) -> Pose {
    crate::swim::pose(&PoseInput {
        eased_speed: 0.0,
        ..input
    })
}

/// Staggered or held in the water: the tread's hips and legs under the state's
/// own upper body. On land, the clip.
fn over_the_tread(input: PoseInput, clip: Pose) -> Pose {
    if !input.swimming {
        return clip;
    }
    UPPER
        .into_iter()
        .fold(treading(input), |out, group| out.take_group(&clip, group))
}

/// How far a swimmer is thrown back by a blow: the lean and the sideways roll
/// at the hips, the head, the arms flung out (degrees), and how far it sinks
/// (metres). Light, then heavy.
const KNOCKED: [[f32; 5]; 2] = [
    [24.0, 14.0, 20.0, 35.0, 0.06],
    [40.0, 26.0, 30.0, 65.0, 0.2],
];

/// **Thrown back in the water.** A body with nothing under its feet has no
/// stance to take a blow on, so the whole of it rocks back about the hips,
/// rolls to a side and sinks, arms flung wide: what reads from behind, where a
/// bend of the torso alone does not show. `amount` is one at the blow.
fn knocked(
    mut out: Pose,
    input: PoseInput,
    [lean, roll, head, arms, sink]: [f32; 5],
    amount: f32,
) -> Pose {
    let scale = crate::skeleton::build_for(input.class).scale.max(0.1);
    out.channels[1] -= sink * amount / scale;
    let mut add = |j: Joint, c: usize, v: f32| {
        out.set_degrees(j, c, out.degrees(j, c) + v * amount);
    };
    add(Joint::Root, 0, -lean);
    add(Joint::Root, 1, roll);
    add(Joint::Head, 0, -head);
    add(Joint::ArmL, 1, arms);
    add(Joint::ArmR, 1, arms);
    out.clamped(crate::pose::reference())
}

/// Struck in the water: the tread, with what the hit does to the torso and
/// arms laid on it, and the body thrown back, coming upright again as the
/// stun runs out. A blow that lifts the body clear turns `swimming` off, and it
/// is launched as anybody is.
fn swim_hit(input: PoseInput, left: u16) -> Pose {
    let tread = treading(input);
    let heavy = input.stun_total > Clip::HitLight.length();
    let clip = if heavy {
        Clip::HitHeavy
    } else {
        Clip::HitLight
    };
    let struck = tread.layered(&from_the_end(clip, left).difference(&Pose::rest()), 1.0);
    let out = UPPER
        .into_iter()
        .fold(tread, |out, group| out.take_group(&struck, group));
    let total = input.stun_total.max(left).max(1);
    let amount = (left as f32 / total as f32).sqrt();
    knocked(out, input, KNOCKED[usize::from(heavy)], amount)
}

/// Frames to one roll of a staggered swimmer, and to one beat of its legs.
const REEL_FRAMES: u16 = 24;
const FLAIL_KICK_FRAMES: u16 = 14;

/// Staggered in the water: **floundering**. Tipped back and rolling, one arm
/// thrown up as the other drops, the elbows bent, the legs kicking out of step
/// to stay up. Never both arms out level, which read as balancing. Counted
/// from the frame the stagger began, so every one starts the same way.
fn swim_stagger(input: PoseInput, clip: Pose) -> Pose {
    if !input.swimming {
        return clip;
    }
    let tau = std::f32::consts::TAU;
    let since = match input.action {
        Action::Stagger { left } => input.stun_total.saturating_sub(left),
        _ => 0,
    };
    let beat = |frames: u16| ((since % frames) as f32 / frames as f32 * tau).sin();
    let reel = ((since % REEL_FRAMES) as f32 / REEL_FRAMES as f32 * tau).cos();
    let kick = beat(FLAIL_KICK_FRAMES);
    let mut out = over_the_tread(input, clip);
    let mut arm = |upper: Joint, fore: Joint, up: f32| {
        // `up` from one (flung over the head) to nought (down by the side).
        out.set_degrees(upper, 0, 20.0 + 110.0 * up);
        out.set_degrees(upper, 1, 16.0 + 10.0 * up);
        out.set_degrees(upper, 2, 0.0);
        out.set_degrees(fore, 0, 85.0 - 35.0 * up);
    };
    arm(Joint::ArmL, Joint::ForearmL, 0.5 + 0.5 * reel);
    arm(Joint::ArmR, Joint::ForearmR, 0.5 - 0.5 * reel);
    let mut leg = |thigh: Joint, shin: Joint, k: f32| {
        // Knees apart and the swing kept short of a stride: from the side a
        // wider one read as running.
        out.set_degrees(thigh, 0, 18.0 + 22.0 * k);
        out.set_degrees(thigh, 1, 16.0);
        out.set_degrees(shin, 0, 58.0 - 26.0 * k);
    };
    leg(Joint::ThighL, Joint::ShinL, kick);
    leg(Joint::ThighR, Joint::ShinR, -kick);
    let out = knocked(out, input, [0.0, 22.0, 0.0, 0.0, 0.0], beat(REEL_FRAMES));
    knocked(out, input, [20.0, 0.0, 10.0, 0.0, 0.08], 1.0)
}

/// Frames to one beat of a dodging swimmer's kick.
const KICK_FRAMES: u16 = 10;

/// **A dodge in the water**: a burst along the surface, the body flat and
/// streamlined, arms out ahead, kicking hard. Turned to the way it goes by the
/// whole-body yaw (`interp`), so it is only ever drawn head first. Backward,
/// which is not turned to, it is [`swim_shove`].
fn swim_dodge(input: PoseInput, left: u16) -> Pose {
    let float = sim::tuning::water_float().to_f32_for_render();
    let hip = crate::pose::reference().bone(Joint::Root).offset[1];
    let scale = crate::skeleton::build_for(input.class).scale.max(0.1);
    let kick = ((left % KICK_FRAMES) as f32 / KICK_FRAMES as f32 * std::f32::consts::TAU).sin();
    if crate::interp::swims_backward(input.travel) {
        return swim_shove((float - 0.22) / scale - hip, kick);
    }
    // The hips and the spine share the lie: neither bends far enough alone.
    Pose::rest()
        .hips(0.0, (float - 0.05) / scale - hip, 0.0)
        .root(50.0, 0.0, 0.0)
        .spine(24.0, 0.0, 0.0)
        .chest(8.0, 0.0, 0.0)
        .neck(-25.0, 0.0, 0.0)
        .head(-35.0, 0.0, 0.0)
        .shoulder_l(168.0, 6.0, 0.0)
        .shoulder_r(168.0, 6.0, 0.0)
        .elbows(6.0)
        .hip_l(-28.0 + 22.0 * kick, 2.0, 0.0)
        .hip_r(-28.0 - 22.0 * kick, 2.0, 0.0)
        .knee_l(8.0 + 24.0 * (1.0 - kick))
        .knee_r(8.0 + 24.0 * (1.0 + kick))
        .ankles(40.0, 0.0, 0.0)
        .clamped(crate::pose::reference())
}

/// **The dodge backward**: a shove off, facing where it faced. The body leans
/// back on the water, the legs come up and kick out in front, the arms stay
/// reaching ahead, a little apart so they show past the trunk from behind, and
/// the chin tucks to keep the eyes forward.
fn swim_shove(hips: f32, kick: f32) -> Pose {
    Pose::rest()
        .hips(0.0, hips, 0.0)
        .root(-34.0, 0.0, 0.0)
        .spine(-6.0, 0.0, 0.0)
        .neck(12.0, 0.0, 0.0)
        .head(20.0, 0.0, 0.0)
        .shoulder_l(62.0, 22.0, 0.0)
        .shoulder_r(62.0, 22.0, 0.0)
        .elbows(14.0)
        .hip_l(44.0 + 20.0 * kick, 5.0, 0.0)
        .hip_r(44.0 - 20.0 * kick, 5.0, 0.0)
        .knee_l(10.0 + 22.0 * (1.0 - kick))
        .knee_r(10.0 + 22.0 * (1.0 + kick))
        .ankles(35.0, 0.0, 0.0)
        .clamped(crate::pose::reference())
}

/// How fast along the wall a hanging body has to be going before its hands
/// go over one another, in metres a second. Under the shuffle's own speed
/// (`tuning::ledge_shuffle`), over the wobble of a body settling on its edge.
pub(crate) const SHUFFLING: f32 = 0.3;

/// What a body on a ledge is doing, in the terms the clips are cut in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Holding {
    Hang,
    Shuffle { right: bool },
    Climb,
}

fn on_the_ledge(hold: crate::interp::Hold) -> Holding {
    use sim::state::Grip;
    match hold.grip {
        Grip::Climb | Grip::Out => Holding::Climb,
        _ if hold.along.abs() > SHUFFLING => Holding::Shuffle {
            right: hold.along > 0.0,
        },
        _ => Holding::Hang,
    }
}

/// **On a ledge** (`sim::state::hang_on`): the hang, the shuffle or the climb.
///
/// The catch -- the frames the simulation spends settling the body from its
/// fall into the hang -- is the hang itself: the shape changes from the fall's
/// to the hang's on the frame of the catch, and the cross-fade is the settle.
/// The hands are then laid on the edge as it is and the body hung from them
/// (`crate::ledge`). The shuffle is one clip moving to her right, and played backwards it moves
/// to her left: a planted hand slides one way across the body, and time run
/// the other way slides it the other. The climb is indexed by the
/// simulation's own clock, because the body is carried along the climb's path
/// by it, frame by frame.
fn ledge(hold: crate::interp::Hold) -> Pose {
    match on_the_ledge(hold) {
        Holding::Hang => Clip::LedgeHang.at(hold.since as u32),
        Holding::Shuffle { right } => {
            let len = Clip::LedgeShuffle.length() as u32;
            let at = hold.since as u32 % len;
            Clip::LedgeShuffle.at(if right { at } else { (len - at) % len })
        }
        // Out of the water it is the same climb, played over however long the
        // bank takes.
        Holding::Climb if hold.length > 0 => {
            let last = Clip::LedgeClimb.length() as u32 - 1;
            Clip::LedgeClimb.at(last * hold.clock as u32 / hold.length as u32)
        }
        Holding::Climb => Clip::LedgeClimb.at(hold.clock.saturating_sub(1) as u32),
    }
}

/// How far off the face the kick runs, in metres: the kick clip is indexed
/// by distance over this, and blends into the flight as it runs out. About a
/// third of a second at the push the Oven gives a wall jump.
pub const KICK_REACH: f32 = 1.2;

/// How fast down a wall a slide has to be going for the stick and slip to
/// play at full size, in metres a second: the slide's own cap
/// (`sim::tuning::wall_slide_speed`). Slower, the body is more pressed and
/// less shaken: a slide held almost still on the face is a still press.
fn slide_full() -> f32 {
    sim::tuning::wall_slide_speed().to_f32_for_render().max(0.5)
}

/// **On a wall** (2026-10-20, `interp::OnWall`): pressed to it and dragging,
/// or kicking off it.
///
/// Both clips are cut for a wall on her left and mirrored for one on her
/// right. The slide is the still press (its frame 0) blended into its own
/// judder by how fast she is going down: the judder loops on the simulation's
/// frame, so it is the same judder on a rollback, and only its size follows
/// the speed -- a cadence that followed the speed would jump whenever the
/// speed did. The kick is indexed by distance off the face and blends into
/// the flight as it reaches `KICK_REACH`, so it ends as the flight it hands
/// over to.
fn on_the_wall(input: PoseInput, wall: crate::interp::OnWall) -> Pose {
    let pose = match wall.kick {
        None => {
            let shaken = (wall.down / slide_full()).clamp(0.0, 1.0);
            Clip::WallSlide
                .at(0)
                .blend(&Clip::WallSlide.at(input.sim_frame), shaken)
        }
        Some(off) => {
            let last = Clip::WallKick.length().saturating_sub(1) as f32;
            let kick = Clip::WallKick.at_fractional(off * last);
            let out = off * off * (3.0 - 2.0 * off);
            let since = input.air_frames.saturating_sub(Clip::JumpTakeoff.length()) as u32;
            kick.blend(&flight(input, since), out)
        }
    };
    if wall.left { pose } else { pose.mirrored() }
}

fn airborne(input: PoseInput) -> Pose {
    let takeoff = Clip::JumpTakeoff.length();
    if input.air_frames < takeoff {
        let pose = Clip::JumpTakeoff.at(input.air_frames as u32);
        // **Hand over rather than cut.** The takeoff's last frame and the
        // flight's first are two separately authored poses, and the join
        // between them was a hard switch inside one shape -- so the crossfade
        // in `Crossfade` never saw it and never softened it. How bad the seam
        // looked depended on how fast you were going when you left the floor,
        // which is exactly the kind of bug that hides: fine most of the time,
        // and a visible hitch on the jumps that happen mid-sprint.
        //
        // The last few frames of the takeoff blend into the flight pose they
        // are about to become, which costs nothing and removes the seam
        // entirely.
        const HANDOVER: u16 = 3;
        let into = takeoff.saturating_sub(HANDOVER);
        if input.air_frames >= into {
            let k = (input.air_frames - into + 1) as f32 / HANDOVER as f32;
            return pose.blend(&flight(input, 0), k.clamp(0.0, 1.0));
        }
        return pose;
    }
    flight(input, (input.air_frames - takeoff) as u32)
}

/// Rising, hanging, falling -- picked from vertical speed, and cross-faded so
/// the turn at the top is a turn rather than a cut.
fn flight(input: PoseInput, since: u32) -> Pose {
    const HANG: f32 = 3.5;
    if input.rise > HANG {
        Clip::JumpRise.at(since)
    } else if input.rise < -HANG {
        Clip::JumpFall.at(since)
    } else {
        let k = (input.rise / HANG).clamp(-1.0, 1.0);
        let apex = Clip::JumpApex.at(since);
        if k >= 0.0 {
            apex.blend(&Clip::JumpRise.at(since), k)
        } else {
            apex.blend(&Clip::JumpFall.at(since), -k)
        }
    }
}

fn grounded(input: PoseInput) -> Pose {
    let base = if input.crouching {
        crouched(input)
    } else if input.floating {
        // **The one class whose locomotion has two states.** Deep on her own
        // bar or ascended, the Dual mage stops walking -- see
        // `sim::state::floating`, which is also what makes her faster, so the
        // pose and the speed are one decision rather than two.
        //
        // Crouching still wins, above. Ducking is a thing the player is
        // actively asking for on this frame and the float is a thing that is
        // simply true, and when the two disagree the input is the one to
        // believe.
        hovering(input)
    } else {
        locomotion(input)
    };
    turn_layer(input, base)
}

/// Floating: hanging still, or travelling without stepping.
///
/// The same two-clip shape `locomotion` has, and blended the same way and by
/// the same number, so the hand-off as she starts and stops moving behaves like
/// the walk's. What it does *not* have is four directions: there is no stride
/// to be facing along, so travelling sideways is the same trailing body seen
/// from the side rather than a separate clip.
///
/// **The flag is the rule, and the class is not checked here.** Who is able to
/// float is `sim::state::floating`, which answers for one class and `false` for
/// the other five -- `dual_mage::nobody_else_floats` pins that. Asking again
/// here would put the same rule in two files, which is the arrangement where
/// one of them is eventually wrong.
fn hovering(input: PoseInput) -> Pose {
    let still = Clip::DualFloat.at(idle_phase(input));
    if input.eased_speed < 0.15 {
        return still;
    }
    let cycle = Clip::DualDrift;
    let moving = cycle.at_fractional(input.stride * cycle.length() as f32);
    let weight = (input.eased_speed / WALK_AT).clamp(0.0, 1.0);
    still.blend(&moving, weight)
}

fn crouched(input: PoseInput) -> Pose {
    let entry = Clip::CrouchIn.length();
    let settle = (input.since_landed.min(entry) as f32 / entry as f32).clamp(0.0, 1.0);
    let held = if input.speed > 0.4 {
        Clip::CrouchWalk.at_fractional(input.stride * Clip::CrouchWalk.length() as f32)
    } else {
        Clip::CrouchIdle.at(input.since_landed as u32)
    };
    Clip::CrouchIn.at(0).blend(&held, settle.max(0.35))
}

/// Idle, walk and run, blended by speed and by which way the body is going.
///
/// The four directional clips are sampled at the **same stride phase** before
/// being blended. Sampling them independently is the classic way to get a
/// diagonal walk with both feet planted at once, because the two clips drift
/// out of step with each other within a couple of seconds.
fn locomotion(input: PoseInput) -> Pose {
    let speed = input.eased_speed;
    if speed < 0.15 {
        return Clip::Idle.at(idle_phase(input));
    }

    let gait = ((speed - WALK_AT) / (RUN_AT - WALK_AT)).clamp(0.0, 1.0);
    // The phase is already in cycles: the simulation integrated `speed / stride`
    // to get it, which is the only way to keep it continuous when the stride
    // itself changes with speed and direction.
    let phase = input.stride;

    let walk = directional(input, phase, false);
    let run = directional(input, phase, true);
    let moving = walk.blend(&run, gait);

    // Below a walk, fade out of the idle rather than snapping into a stride.
    let into_stride = (speed / WALK_AT).clamp(0.0, 1.0);
    Clip::Idle.at(idle_phase(input)).blend(&moving, into_stride)
}

/// Idle is the one cyclic clip with no ground covered to run on, so it uses the
/// frame counter -- which is in the snapshot, so it rolls back cleanly, and
/// which never stops advancing, so an idle held for twenty minutes does not
/// freeze the way a saturating counter would.
fn idle_phase(input: PoseInput) -> u32 {
    input.sim_frame
}

/// The four directions, weighted by where the body is actually going.
fn directional(input: PoseInput, phase: f32, run: bool) -> Pose {
    let (fwd, back, left, right) = if run {
        (
            Clip::RunForward,
            Clip::RunBack,
            Clip::RunLeft,
            Clip::RunRight,
        )
    } else {
        (
            Clip::WalkForward,
            Clip::WalkBack,
            Clip::WalkLeft,
            Clip::WalkRight,
        )
    };

    let [strafe, forward] = input.eased_travel;
    let len = (strafe * strafe + forward * forward).sqrt();
    // Degenerate only if something upstream handed us a zero vector at speed;
    // facing forward is the honest answer rather than a pose of nothing.
    let (sx, sz) = if len < 1e-3 {
        (0.0, 1.0)
    } else {
        (strafe / len, forward / len)
    };

    let w = [
        (fwd, sz.max(0.0)),
        (back, (-sz).max(0.0)),
        // `PlayerView::travel`'s strafe is positive to the body's left. These
        // two were the other way about until 2026-12-26, and every sidestep in
        // the game ran its feet against the ground.
        (left, sx.max(0.0)),
        (right, (-sx).max(0.0)),
    ];
    let total: f32 = w.iter().map(|(_, k)| k).sum::<f32>().max(1e-4);

    let mut out = Pose::rest();
    let mut first = true;
    let mut used = 0.0;
    for (clip, weight) in w {
        let k = weight / total;
        if k < 1e-3 {
            continue;
        }
        let sampled = clip.at_fractional(phase * clip.length() as f32);
        if first {
            out = sampled;
            used = k;
            first = false;
        } else {
            used += k;
            out = out.blend(&sampled, k / used);
        }
    }
    out
}

/// Lean into a turn, on top of whatever else is happening.
///
/// Layered as a *difference* from the turn clip's own first frame, so a turn
/// authored as a full-body action can be applied over a walk without erasing
/// the walk's legs.
fn turn_layer(input: PoseInput, base: Pose) -> Pose {
    let rate = input.turn_rate.abs();
    if rate < TURN_SLOW * 0.25 {
        return base;
    }
    let right = input.turn_rate > 0.0;
    let (slow, fast) = if right {
        (Clip::TurnRightSlow, Clip::TurnRightFast)
    } else {
        (Clip::TurnLeftSlow, Clip::TurnLeftFast)
    };

    // How committed the turn is, and how fast it is: one picks the frame within
    // a clip, the other picks between the two clips.
    let commitment = (rate / TURN_FAST).clamp(0.0, 1.0);
    let hardness = ((rate - TURN_SLOW) / (TURN_FAST - TURN_SLOW)).clamp(0.0, 1.0);

    let sample = |clip: Clip| {
        let last = (clip.length().saturating_sub(1)) as f32;
        let at = clip.at_fractional(commitment * last);
        at.difference(&clip.at(0))
    };
    let delta = sample(slow).blend(&sample(fast), hardness);

    // Walking absorbs a lot of a turn already; layering the full lean on top of
    // a run bends the character in half.
    let damped = 1.0 - 0.45 * (input.eased_speed / RUN_AT).clamp(0.0, 1.0);
    base.layered(&delta, damped)
        .clamped(crate::pose::reference())
}
