//! Where the eye is.
//!
//! **The camera is in the simulation now, and it has to be.** Not what it
//! looks like -- what it *points at*. The crosshair is the aim: a grounded
//! ability lands exactly where the crosshair is, so the ray that decides that
//! starts at the eye, and a ray that starts at the eye cannot be worked out
//! without knowing where the eye is.
//!
//! That is a reversal, and it is worth being plain about the cost. Camera
//! numbers used to be a personal setting, deliberately kept out of the desync
//! checksum, because aiming did not go through the camera. It does now, so they
//! are shared and checked like every other number that decides what happens.
//! Two peers framing the fight differently would aim differently, and neither
//! of them would be wrong, which is exactly the failure the checksum exists to
//! make loud. See `oven::hash`.
//!
//! Two things are deliberately *not* here. The **field of view** used for the
//! framing is its own tuned number rather than the player's setting, so that
//! widening your view does not move your aim; and the **follow smoothing,
//! floor clamp and occlusion pull-in** stay in `view::camera`, because they
//! move the drawn eye off this one and must not move the aim with it. Backed
//! against a wall the crosshair is a close reference rather than an exact one.
//!
//! ## The shape
//!
//! The camera is always on the surface of a sphere, looking inward past a
//! tilt, and the mouse walks it around that sphere at its own rate. A zone
//! changes the sphere -- where it is centred, how big it is, how far the view
//! is tilted off the line to its centre -- and never how the mouse drives it.
//!
//! The tilt is what does the framing, and the reason it works is that **the
//! sphere is centred on the thing being framed**. The line from the eye to
//! that centre is the radius the eye is standing on, whichever way round it has
//! walked, so turning the view up off that line by a fixed angle puts the
//! centre at a fixed place on the screen -- at every eye position, for free. A
//! tilt is a screen position written as an angle.
//!
//! Which leaves the eye's position free to be the mouse, directly:
//!
//! ```text
//! elevation = tilt - pitch
//! ```
//!
//! One degree of mouse, one degree around the sphere, in every zone. Nothing is
//! solved, so nothing can fail to be solvable -- which is what three earlier
//! attempts at this kept running into, each of them ending with the eye parked
//! against a limit where it stopped answering the mouse at all.
//!
//! ## Off the ground, height frames as well as pitch
//!
//! The zones above are a function of **pitch**, and they were authored for a
//! fighter standing on the floor. That is most of a match and none of the air.
//!
//! Jump, and the sphere is anchored to a body that has just risen several
//! metres: the eye goes up with it while the crosshair stays nailed to the
//! middle of the screen, so the patch of floor under the crosshair leaps
//! forward and back as you climb and fall. Aiming *down* from up there stopped
//! meaning anything -- the reticle was on a spot and nobody could predict which
//! spot.
//!
//! So height is a second driver, and what it does is **stop the camera going up
//! with you**:
//!
//! > Off the ground, the sphere stays centred below your feet, on the height
//! > you left. You climb the screen toward the crosshair instead of the camera
//! > climbing beside you -- until you are just under it, and from there it
//! > follows again.
//!
//! A vertical impulse already moves you toward the reticle; this is only the
//! camera getting out of the way and letting it read that way.
//!
//! **The reason it matters is the aim, not the look.** At a fixed downward
//! pitch, the spot on the floor under the crosshair is set by how high the eye
//! is: an eye that shoots up five metres with you sweeps that spot metres
//! further out while your hand is perfectly still. Hold the eye and the spot
//! holds too, which is the whole of the complaint that a shot aimed down from
//! the air went somewhere nobody chose.
//!
//! **How far it may hold is not a knob, it is the geometry**: exactly the rise
//! that takes you from where the pitch zone puts you to
//! [`head_under_the_crosshair`], and no further. Looking steeply down that room
//! is already spent -- the floor zone has you at the reticle with your feet on
//! the ground -- so there the camera stays glued to you, which is what you want
//! when you are looking at your own shadow. See [`hold`].
//!
//! Two knobs shape the approach, and both are what keep it from being
//! disorienting:
//!
//! - **An S-curve in height**, so a hop barely moves it and a real jump takes
//!   it all the way over -- [`aloft_target`].
//! - **A rate limit in time**, and an asymmetric one: quick to take hold on the
//!   way up, slower to let go on the way down, because terminal velocity is
//!   eighteen metres a second and the last few metres of a long fall arrive in
//!   a handful of frames -- [`aloft_step`]. That makes the framing *stateful*:
//!   it is carried per fighter in the snapshot (`Player::aloft`) and folded
//!   into the checksum, because the eye decides where abilities go and a camera
//!   with memory is a camera two peers can disagree about.

use crate::curve::Curve;
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::input::Input;
use crate::math::{V3, lerp};
use crate::oven::{ViewKnob as V, view};
use crate::tuning as t;

/// The sphere the eye is riding, at one aim angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ball {
    /// Height up the fighter the sphere is centred on. Zero is the feet.
    pub centre: Fx,
    pub radius: Fx,
    /// Where the sphere's centre sits on screen, as a fraction from the bottom.
    ///
    /// Kept as the screen position rather than as the angle, because that is
    /// what it is for and what the knob says. The angle is `atan` of it against
    /// the framing field of view, and it never has to be taken: what the
    /// placement needs is the tangent, which is this number directly.
    pub at: Fx,
}

fn turns(degrees: i32) -> Fx {
    Fx::ratio(degrees, 360)
}

fn pct(v: V) -> Fx {
    Fx::ratio(view(v), 100)
}

fn metres(v: V) -> Fx {
    Fx::from_raw(view(v))
}

/// How far down and up the aim may go, in turns.
pub fn limits() -> (Fx, Fx) {
    (turns(view(V::LookDownLimit)), turns(view(V::LookUpLimit)))
}

/// The five zones, bottom to top, and the boundary above each.
const FLOOR: usize = 0;
const NEUTRAL: usize = 1;
const TURN: usize = 2;
const HANDOVER: usize = 3;
const EYES: usize = 4;

/// Where each zone starts and ends, in turns.
fn edges() -> [(Fx, Fx); 5] {
    let (down, up) = limits();
    let floor_from = turns(view(V::FloorZoneFrom)).neg();
    let neutral_to = turns(view(V::NeutralZoneTo)).neg();
    let head_lock = turns(view(V::HeadLockAt));
    [
        (down.neg(), floor_from),
        (floor_from, neutral_to),
        (neutral_to, Fx::ZERO),
        (Fx::ZERO, head_lock),
        (head_lock, up),
    ]
}

/// How much of each zone's own span is given over to easing, at each end.
///
/// A share of the zone's own ramp, which is what makes one number mean the same
/// thing in a band four degrees wide and one seventy-five degrees wide. Half is
/// the most it can be: at half, the two ends meet and the ramp is eased the
/// whole way through, which is as smooth as a zone gets.
fn eases() -> [Fx; 5] {
    let share = [
        pct(V::SmoothFloor),
        pct(V::SmoothNeutral),
        pct(V::SmoothTurn),
        pct(V::SmoothHandover),
        pct(V::SmoothEyes),
    ];
    share.map(|s| s.clamp(Fx::ZERO, Fx::ratio(1, 2)))
}

/// A ramp that leaves and arrives at a standstill, without giving up its middle.
///
/// **The whole of the smoothing, and it is a remap of the ramp rather than
/// anything added on top.** A zone boundary with nothing done about it is
/// continuous in position and not in speed: the eye arrives moving one way and
/// leaves moving another. That is not seen so much as felt, and it reads as the
/// camera changing its mind.
///
/// A neighbouring zone at a shared boundary is holding still -- its own ramp has
/// either not started or already finished -- so all that is needed is for this
/// one to start and finish at rest too. The first and last `ease` of the ramp
/// are the cubic through `(0,0)` and `(1,1)` that leaves flat and arrives at the
/// straight line's own slope, so the two meet without a corner. Everything
/// between them is untouched, which is what keeps the waypoints exactly true
/// wherever the window does not reach.
fn eased(t: Fx, ease: Fx) -> Fx {
    if ease.raw() <= 0 {
        return t;
    }
    // `u * u * (2 - u)`: flat at nought, and at one it is climbing at exactly
    // the gradient of the line it is joining.
    let knee = |u: Fx| ease.mul(u.mul(u).mul(Fx::from_int(2).sub(u)));
    if t.raw() < ease.raw() {
        knee(t.div(ease))
    } else if t.raw() > Fx::ONE.sub(ease).raw() {
        Fx::ONE.sub(knee(Fx::ONE.sub(t).div(ease)))
    } else {
        t
    }
}

/// The sphere zone `z` asks for at this aim angle.
///
/// Every zone answers at *any* angle, not only inside its own band: past its
/// edges its ramp simply runs out, which leaves it holding the waypoint it was
/// heading for. That is what makes the handover below a plain weighted average
/// rather than a special case -- outside the window the two zones already agree,
/// so blending them changes nothing.
fn ball_of(z: usize, pitch: Fx) -> Ball {
    let (lo, hi) = edges()[z];
    let span = hi.sub(lo);
    let t = if span.raw() > 0 {
        pitch.sub(lo).div(span).clamp(Fx::ZERO, Fx::ONE)
    } else {
        Fx::ONE
    };
    let t = eased(t, eases()[z]);
    let body = t::body_height();
    let sphere = metres(V::Sphere);
    let low = pct(V::FeetNeutral);
    let level = head_under_the_crosshair();
    let centred = Fx::ratio(1, 2);

    match z {
        // **The floor zone.** The view tilts down onto the fighter's own feet,
        // so that at the bottom of the range the crosshair is on them -- the
        // shot that puts a stone underneath you.
        FLOOR => Ball {
            centre: Fx::ZERO,
            radius: sphere,
            at: lerp(pct(V::FeetFloor), low, t),
        },
        // **The neutral zone**, where most of a match is spent. Nothing about
        // the sphere changes here at all -- only where the eye is on it -- so
        // the fighter sits at exactly the same spot on screen through the whole
        // band while the camera swings around behind them.
        NEUTRAL => Ball {
            centre: Fx::ZERO,
            radius: sphere,
            at: low,
        },
        // **The turn.** The sphere slides up the body to the head and the tilt
        // comes with it, until at level the crosshair rides just above the head
        // -- which is what gives a mid-range skillshot something to key off when
        // there is no ground under the aim to read it against.
        TURN => Ball {
            centre: lerp(Fx::ZERO, body, t),
            radius: sphere,
            at: lerp(low, level, t),
        },
        // **The handover.** The sphere shrinks onto the head and the tilt goes
        // to nothing, which leaves the camera looking straight down the line the
        // crosshair draws.
        HANDOVER => Ball {
            centre: body,
            radius: lerp(sphere, metres(V::HeadSphere), t),
            at: lerp(level, centred, t),
        },
        // **The fighter's own eye**, and nothing moves again.
        _ => Ball {
            centre: body,
            radius: metres(V::HeadSphere),
            at: centred,
        },
    }
}

/// Where the head sits on screen when the crosshair is riding **just above
/// it**.
///
/// One number, read twice on purpose: it is the top waypoint of the turn zone
/// and it is the whole of the airborne framing, because those are the same
/// sentence. A second copy would be a second thing to drag apart, and then the
/// camera would mean one thing when you looked level and another when you
/// jumped.
fn head_under_the_crosshair() -> Fx {
    Fx::ratio(1, 2).sub(pct(V::HeadGapLevel))
}

/// Half the framing field of view, as a tangent.
///
/// Taken as a tangent and never as an angle, which is the trick the whole
/// module rests on: a screen fraction times this is a distance, and a distance
/// divided by it is a screen fraction, with no arctangent anywhere.
fn tan_half_fov() -> Fx {
    let half = Fx::ratio(view(V::FramingFov), 720);
    let across = cos_turns(half);
    if across.raw() > 0 {
        sin_turns(half).div(across)
    } else {
        Fx::ZERO
    }
}

/// How far the camera may hold still while a fighter climbs away from it, in
/// metres.
///
/// **Derived, not tuned.** It is the rise that takes the fighter from wherever
/// the pitch zone has put them on screen up to
/// [`head_under_the_crosshair`] -- no further, because past that they would be
/// climbing over the reticle, and the reticle is the one thing on screen a
/// player is deliberately holding still.
///
/// Which means it answers the awkward cases without being told about them.
/// Looking steeply down, the floor zone already has the fighter at the
/// crosshair with their feet on the ground, so there is no room left and the
/// camera stays glued to them -- exactly right when what you are looking at is
/// the patch of floor you are standing over. Looking level or up, the turn and
/// the handover have already taken the framing past this, and the room is zero
/// again.
///
/// The conversion from a share of the screen to metres is the screen's own
/// height *at the sphere's surface*: `2 · radius · tan(fov/2)`, which is the
/// same tangent the tilt is built from.
fn hold(standing: &Ball) -> Fx {
    let room = head_under_the_crosshair().sub(standing.at);
    if room.raw() <= 0 {
        return Fx::ZERO;
    }
    let screen = standing.radius.mul(tan_half_fov()).mul(Fx::from_int(2));
    room.mul(screen)
}

/// The S-curve: how far over to the airborne framing a fighter `height` above
/// the floor should be, from none of it to all of it.
///
/// **In height, not in time.** Time is [`aloft_step`]'s job. Keeping them apart
/// is what makes a hop and a fall from the same height frame the same way at
/// the same moment: the curve says where the camera belongs and the rate limit
/// says how fast it may get there.
///
/// The shape is the Oven's, on the same cubic the stone rise uses -- flat at
/// the bottom so a short hop barely moves the view, flat at the top so arriving
/// at full height is not a jolt.
pub fn aloft_target(height: Fx) -> Fx {
    let full = metres(V::AloftFull);
    let through = if full.raw() > 0 {
        height.max(Fx::ZERO).div(full)
    } else {
        Fx::ONE
    };
    aloft_curve().at(through)
}

/// The Oven's airborne-framing curve.
fn aloft_curve() -> Curve {
    Curve {
        x1: metres(V::AloftCurveX1),
        y1: metres(V::AloftCurveY1),
        x2: metres(V::AloftCurveX2),
        y2: metres(V::AloftCurveY2),
    }
}

/// One frame of the swing toward `target`, held to the camera's own rate limit.
///
/// **Two rates, because the two directions are not the same problem.** Going up
/// you leave the floor at a standstill and the curve is flat down there, so the
/// framing has time to take hold and wants to be quick about it -- the camera
/// should already be out of the way by the time you are climbing in earnest.
/// Coming down is the opposite: terminal velocity is eighteen metres a second,
/// so the last few metres of a long fall arrive in a handful of frames, and a
/// framing that tracked height exactly would snap the view through its whole
/// travel in those frames. Letting go slower than it takes hold turns that into
/// a glide. Set the two equal and the asymmetry is simply off.
///
/// It is also why the framing is **state**: a value that may only move so far
/// per frame is a value that remembers where it was. It lives in the snapshot
/// (`state::Player::aloft`) and is folded into the checksum, like everything
/// else that decides where an ability goes.
pub fn aloft_step(now: Fx, target: Fx) -> Fx {
    let gap = target.sub(now);
    let rate = if gap.raw() > 0 {
        Fx::from_raw(view(V::AloftRate))
    } else {
        Fx::from_raw(view(V::AloftEase))
    }
    .max(Fx::ZERO);
    let next = if gap.abs().raw() <= rate.raw() {
        target
    } else if gap.raw() > 0 {
        now.add(rate)
    } else {
        now.sub(rate)
    };
    next.clamp(Fx::ZERO, Fx::ONE)
}

/// **The sphere the zones ask for** at this aim angle, held where it was left
/// in the air (`aloft`), and before the floor's bubble has let it out.
fn zoned(pitch: Fx, aloft: Fx) -> Ball {
    let z = edges()
        .iter()
        .position(|(_, hi)| pitch.raw() <= hi.raw())
        .unwrap_or(EYES);
    let standing = ball_of(z, pitch);
    let dropped = hold(&standing).mul(aloft.clamp(Fx::ZERO, Fx::ONE));
    Ball {
        centre: standing.centre.sub(dropped),
        ..standing
    }
}

/// The sphere the eye rides at this aim angle and this far off the ground.
///
/// Whichever zone the angle is in, with that zone's ramp eased at both ends so
/// that it hands over to its neighbours without a corner -- see `eased` -- and
/// then **dropped**: off the ground the sphere is centred below the fighter's
/// feet, on the height they left, so that rising carries them up the screen
/// rather than carrying the camera along with them.
///
/// `aloft` is how much of that hold is in effect, nought to one -- see
/// [`aloft_target`] for where it comes from and [`aloft_step`] for why it has
/// memory. The metres it is a share of are [`hold`]'s, which is the geometry
/// rather than a number: the fighter is never carried past the crosshair.
///
/// Nothing else about the sphere moves. The zones decide where a fighter sits
/// on screen and this does not argue with them; it only declines to follow one
/// upward for a while.
pub fn ball(pitch: Fx, aloft: Fx, clear: Fx) -> Ball {
    ball_and_lift(pitch, aloft, clear, t::water_float()).0
}

/// [`ball`], and how far the eye is **raised** rather than brought in where
/// the floor is close (`Eye bubble, may rise this far`): the second thing
/// the eye is placed with. `water` is how far over the feet the water's
/// surface is, for a swimmer; nobody else's is read.
fn ball_and_lift(pitch: Fx, aloft: Fx, clear: Fx, water: Fx) -> (Ball, Fx) {
    let (down, up) = limits();
    let pitch = pitch.clamp(down.neg(), up);
    let held = zoned(pitch, aloft);
    // The rise is a thing of the ground: in the air the eye is on the head
    // and the crosshair on the fighter, as it always was.
    let ground = Fx::ONE.sub(aloft.clamp(Fx::ZERO, Fx::ONE));
    let (radius, lift) = let_out_lifted(&held, pitch, clear, ground, water);
    (Ball { radius, ..held }, lift)
}

/// The tilt's and the elevation's sines and cosines for this sphere at this
/// pitch: `(cos_e, sin_e)`, where the elevation is how far above the sphere's
/// centre the eye stands, as an angle. Never takes an angle -- see [`eye`].
fn elevation(ball: &Ball, pitch: Fx) -> (Fx, Fx) {
    // The tilt, as a tangent, straight from the screen position it means.
    let tan_tilt = Fx::ONE
        .sub(ball.at.mul(Fx::from_int(2)))
        .mul(tan_half_fov());

    // Its sine and cosine without ever taking the angle: a tangent of `k` is
    // the right triangle with sides `k` and one, so the hypotenuse does all the
    // work. This is the only reason the whole model fits in fixed point
    // without an arctangent.
    let hyp = Fx::ONE.add(tan_tilt.mul(tan_tilt)).sqrt();
    let (cos_tilt, sin_tilt) = (Fx::ONE.div(hyp), tan_tilt.div(hyp));

    // elevation = tilt - pitch, as a sine and a cosine, by the difference
    // identities -- so the eye lands without an angle being named anywhere.
    let (cos_p, sin_p) = (cos_turns(pitch), sin_turns(pitch));
    let cos_e = cos_tilt.mul(cos_p).add(sin_tilt.mul(sin_p));
    let sin_e = sin_tilt.mul(cos_p).sub(cos_tilt.mul(sin_p));
    (cos_e, sin_e)
}

/// How far the eye is kept off the floor under it, by how high the feet are
/// off that floor: `Eye bubble, kept off the floor standing` on the ground,
/// growing to `Eye bubble` as they leave it.
fn kept_off(clear: Fx) -> Fx {
    let full = metres(V::EyeBubble);
    let standing = metres(V::EyeStanding).min(full);
    if clear.raw() >= full.raw() || full.raw() <= 0 {
        return full;
    }
    standing.add(full.sub(standing).mul(clear.max(Fx::ZERO).div(full)))
}

/// The room the eye has under the sphere's centre before it comes within the
/// bubble of the floor, in metres: how high the centre is over the floor under
/// the fighter's feet, less how far the eye is kept off it.
///
/// **Standing too** (2026-12-27, the owner: "the camera never is inside the
/// floor, but it is still possible to look up"). It used to be capped at the
/// feet's own height off the floor -- nothing standing -- so looking up shrank
/// the camera onto the head at ten degrees whatever the floor was doing. Now
/// the arm is shortened only as far as keeps the eye off the floor, and it is
/// the head's height that is the room.
fn room(centre: Fx, clear: Fx) -> Fx {
    clear.add(centre).sub(kept_off(clear))
}

/// How far into its pull-back the bubble is, nought to one: the soft edge.
///
/// Nought with no room, one once there are `Eye bubble, soft edge` metres of
/// it, and eased at both ends between -- so the camera leaves the head, and
/// arrives at the distance the floor allows, without a corner in either.
fn opened(room: Fx) -> Fx {
    let soft = metres(V::EyeBubbleSoft);
    let u = if soft.raw() > 0 {
        room.div(soft).clamp(Fx::ZERO, Fx::ONE)
    } else if room.raw() > 0 {
        Fx::ONE
    } else {
        Fx::ZERO
    };
    eased_share(u)
}

/// `u * u * (3 - 2u)`: nought to one, flat at both ends.
fn eased_share(u: Fx) -> Fx {
    let u = u.clamp(Fx::ZERO, Fx::ONE);
    u.mul(u).mul(Fx::from_int(3).sub(u.mul(Fx::from_int(2))))
}

/// **The bubble**: the radius the zones asked for, let back out toward the
/// full sphere as far as the floor under the fighter allows.
///
/// Looking up, the zones shrink the sphere onto the head -- the handover --
/// because on the ground an eye swung down behind a fighter looking up would
/// go into the floor. That is the floor's reason, and off the ground the floor
/// is somewhere else. So the camera keeps the sphere's own radius **unless
/// that would bring the eye within `Eye bubble` of the floor under the
/// fighter**, and stops exactly there if so: a hard edge, not a slope. The
/// soft edge is [`opened`], easing the pull-back in over the first two metres of
/// room so that leaving the floor is not a switch.
///
/// Three things it never does, and they are the no-regression argument:
///
/// - **It never moves a camera on the ground.** [`room`] is at most the
///   fighter's height off the floor, nought standing, and nought room is the
///   zones' radius exactly.
/// - **It never moves the crosshair.** The tilt -- where the sphere's centre
///   sits on screen -- is the zones', untouched; only the distance changes,
///   and a distance along the line to the centre does not move the centre on
///   screen. Looking up, the zones have centred the head, so the crosshair is
///   on the fighter at every distance.
/// - **It never jumps.** Continuous in room through [`opened`], room
///   continuous in height through [`clear_step`]'s rate limit, and continuous
///   in pitch because the floor's limit is (it runs to the full sphere as the
///   eye comes level with the centre, which is where the zones' own radius
///   already is).
///
/// What it does not see is anything but the floor: a wall or a ledge behind
/// the fighter is the drawn camera's to pull in from, as it always was in
/// third person (`view::camera`).
///
/// **A swimmer's is another rule** (2026-12-24, `clear` below nought: see
/// [`clear_afloat`]): the whole sphere at every look, and the eye **raised** to
/// just over the water where the sphere would have it lower. As a body with no
/// room under it, a swimmer looking up had the eye brought into the head and
/// was not drawn; as a body in the air, the eye went under the lake.
fn let_out_lifted(ball: &Ball, pitch: Fx, clear: Fx, ground: Fx, water: Fx) -> (Fx, Fx) {
    let sphere = metres(V::Sphere);
    if clear.raw() < 0 {
        let share = eased_share(clear.neg());
        // From what the ground's own rule lets out at the water's edge
        // (2026-12-27), so that stepping out of the water changes nothing:
        // the zones' radius only until standing looking up was let out.
        let (edge, edge_lift) = let_out_lifted(ball, pitch, Fx::ZERO, ground, water);
        let radius = edge.add(sphere.sub(edge).max(Fx::ZERO).mul(share));
        let (_, sin_e) = elevation(ball, pitch);
        let stands = ball.centre.add(radius.mul(sin_e));
        let least = water.add(eye_over_water());
        let lift = least.sub(stands).max(Fx::ZERO).mul(share);
        return (radius, lift.add(edge_lift.mul(Fx::ONE.sub(share))));
    }
    if ball.radius.raw() >= sphere.raw() {
        return (ball.radius, Fx::ZERO);
    }
    let room = room(ball.centre, clear);
    let share = opened(room);
    if share.raw() <= 0 {
        return (ball.radius, Fx::ZERO);
    }
    let (_, sin_e) = elevation(ball, pitch);
    let below = sin_e.neg();
    // How far back the eye may go before the floor's bubble stops it. Asked as
    // a product rather than a quotient first, so a level eye -- `below` near
    // nothing -- never divides.
    let (floor_allows, lift) = if below.raw() <= 0 || below.mul(sphere).raw() <= room.raw() {
        (sphere, Fx::ZERO)
    } else {
        // **Rise rather than come in** (2026-12-12): where the floor would
        // shorten the arm, the eye is raised off it by as much as it needs,
        // up to `Eye bubble, may rise this far`, and the arm comes in only by
        // what the rise could not buy. With the knob at nothing, it is the
        // arm alone, as it was.
        let need = below.mul(sphere).sub(room);
        let mut rise = need.min(metres(V::EyeRise).max(Fx::ZERO).mul(ground));
        // **Not by more than the distance it buys** (2026-12-15): the fighter
        // drops down the screen by the rise over the eye's distance, so a rise
        // that is a large share of the distance pushes the feet off the
        // bottom. The eye is at `(room + rise) / below`; holding `rise` to a
        // share `k` of that gives `rise <= k * room / (below - k)`, and where
        // `below` is no more than `k` the share can never be exceeded.
        let share = metres(V::EyeRiseShare).max(Fx::ZERO);
        if share.raw() > 0 && below.raw() > share.raw() {
            rise = rise.min(share.mul(room.max(Fx::ZERO)).div(below.sub(share)));
        }
        (room.add(rise).div(below).min(sphere), rise)
    };
    let wants = floor_allows.max(ball.radius);
    (
        ball.radius.add(wants.sub(ball.radius).mul(share)),
        lift.mul(share),
    )
}

/// How far the bubble has let the camera back out of the head, nought to one:
/// for the drawn camera, which treats an eye inside the head and an eye in
/// the air behind it differently (its floor clamp and its arm's pull-in only
/// apply to the second).
pub fn let_out_share(pitch: Fx, aloft: Fx, clear: Fx) -> Fx {
    let (down, up) = limits();
    let pitch = pitch.clamp(down.neg(), up);
    let inside = zoned(pitch, aloft);
    let sphere = metres(V::Sphere);
    let out = ball(pitch, aloft, clear).radius.sub(inside.radius);
    let span = sphere.sub(inside.radius);
    if span.raw() <= 0 {
        return Fx::ZERO;
    }
    let of_the_sphere = out.div(span).clamp(Fx::ZERO, Fx::ONE);
    // **Out as far as the floor allows is out** (2026-12-27): standing looking
    // up the arm is let out only as far as the floor under it lets it, and
    // that is the eye in third person, whatever share of the whole sphere it
    // is. Measured against what the ground allows standing, where there is
    // any room.
    let edge = ball(pitch, aloft, Fx::ZERO).radius.sub(inside.radius);
    if edge.raw() > Fx::ratio(1, 20).raw() {
        return of_the_sphere.max(out.div(edge).clamp(Fx::ZERO, Fx::ONE));
    }
    of_the_sphere
}

/// How far past what the ground's own rule lets out standing (`clear` nought)
/// the arm is let out at this height, nought to one: where a swimmer's
/// share starts from, so that going in the water and coming out of it
/// changes nothing (2026-12-27).
fn let_out_past_the_edge(pitch: Fx, aloft: Fx, clear: Fx) -> Fx {
    let (down, up) = limits();
    let pitch = pitch.clamp(down.neg(), up);
    let edge = ball(pitch, aloft, Fx::ZERO).radius;
    let span = metres(V::Sphere).sub(edge);
    if span.raw() <= 0 {
        return Fx::ZERO;
    }
    ball(pitch, aloft, clear)
        .radius
        .sub(edge)
        .div(span)
        .clamp(Fx::ZERO, Fx::ONE)
}

/// **The room a fighter standing on a slope has behind them**, in metres: how
/// far their feet are over the land the eye would hang over, read
/// `Eye bubble, floor read this far behind on land` back along the look and
/// half as far (the higher of the two floors), never less than nothing.
///
/// Looking up the slope you walk up, the floor under the fighter is the
/// wrong floor to keep the eye off: the eye is behind and below the head, over
/// ground that falls away behind them, and the bubble held it in the head for
/// the floor it was not near (2026-12-12). Nought off the land, on a box,
/// on the level, with the knob at nothing, or with no look to read -- which
/// is every arena fought on alone, so no versus fight moves.
pub fn room_behind(pos: V3, look: Option<Input>, arena: &crate::arena::Terrain) -> Fx {
    let behind = metres(V::EyeBubbleBehind);
    let Some(look) = look else {
        return Fx::ZERO;
    };
    if behind.raw() <= 0 || !arena.on_map() || !arena.on_land(pos) {
        return Fx::ZERO;
    }
    let here = arena.relief_at(pos);
    // Standing on the land itself, not on something raised from it.
    if pos.y.sub(here).raw() > crate::arena::SKIN.raw() {
        return Fx::ZERO;
    }
    let along = V3::from_turns(look.aim_turns());
    let floor_at = |back: Fx| {
        let (x, z) = (pos.x.sub(along.x.mul(back)), pos.z.sub(along.z.mul(back)));
        arena.relief_at(V3::new(x, pos.y, z))
    };
    let floor = floor_at(behind).max(floor_at(Fx::from_raw(behind.raw() >> 1)));
    pos.y.sub(floor).max(Fx::ZERO)
}

/// One frame of the fighter's height off the floor **as the camera is allowed
/// to know it** (`state::Player::clear`).
///
/// Down at once, because the bubble is a hard edge: an eye that learned of a
/// floor late would already be in it. Up by at most `Eye bubble, most it opens
/// a frame`, because stepping off a ledge puts the floor metres away in one
/// frame, and the camera would follow it out in that frame.
///
/// Out of the water, what was let out over it ([`clear_afloat`]) comes in a
/// frame at a time; or, thrown so high that no floor is near the eye, is
/// carried over as the room that lets out as much.
pub fn clear_step(now: Fx, height: Fx) -> Fx {
    let height = height.max(Fx::ZERO);
    if now.raw() < 0 {
        let as_room = metres(V::EyeBubbleSoft).mul(now.neg());
        if height.raw() >= metres(V::Sphere).raw() {
            return as_room;
        }
        return now.add(AFLOAT_A_FRAME).min(Fx::ZERO);
    }
    let rate = metres(V::EyeBubbleRate).max(Fx::ZERO);
    height.min(now.add(rate))
}

/// How much of the way between the ground's camera and a swimmer's a frame
/// goes, either way: half a second for all of it.
const AFLOAT_A_FRAME: Fx = Fx::ratio(1, 30);

/// How far over the water the eye is kept.
pub fn eye_over_water() -> Fx {
    metres(V::EyeOverWater)
}

/// **[`clear_step`] for a swimmer**: below nought, and by how much of the
/// swimmer's camera is in effect, down to one below. The surface is where a
/// swimmer's feet say it is (`tuning::water_float` over them), so a share is
/// all there is to keep. One let out of the head in the air already
/// ([`let_out_share`], at this look) goes on from there, and does not come
/// into it on the way.
pub fn clear_afloat(now: Fx, look: Option<Input>, aloft: Fx) -> Fx {
    let share = if now.raw() > 0 {
        let pitch = look.map_or(Fx::ZERO, |l| l.pitch_turns());
        let out = let_out_past_the_edge(pitch, aloft, now);
        // Which share eases to that: halved down to it.
        let (mut lo, mut hi) = (Fx::ZERO, Fx::ONE);
        for _ in 0..10 {
            let mid = Fx::from_raw((lo.raw() + hi.raw()) / 2);
            if eased_share(mid).raw() < out.raw() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        hi
    } else {
        now.neg()
    };
    share.add(AFLOAT_A_FRAME).min(Fx::ONE).neg()
}

/// **What a plate of broken ground does to the eye** (`crate::heave`): raised,
/// and, where that would not be enough, brought in along its line to the
/// fighter's middle. Nought is nothing at all, which is everywhere with no
/// line of broken ground.
///
/// Carried per fighter in the snapshot (`state::Player::over`) like
/// [`aloft_step`]'s share, and for the same reason: a plate's edge is a sheer
/// step, so what it asks for changes all at once, and the eye goes there at a
/// rate. **It is in the shared eye**, so the crosshair stays the drawn one's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Over {
    /// Metres the eye is raised.
    pub rise: Fx,
    /// The share of the line to the fighter's middle the eye is brought in by.
    pub draw: Fx,
}

/// Places asked along the line from the fighter to the eye and on past it.
const ASKED: i32 = 28;
/// Nearer the fighter than this share of the line, nothing is asked: it is
/// inside them.
const NEAREST: Fx = Fx::ratio(1, 10);
/// A plate this far out of its place counts in full.
const MOVED: Fx = Fx::ratio(1, 2);

/// The fighter's middle: what the eye is to see.
fn middle_of(pos: V3) -> V3 {
    V3::new(
        pos.x,
        pos.y.add(Fx::from_raw(t::body_height().raw() / 2)),
        pos.z,
    )
}

/// **What the ground asks of the eye**: enough rise for the line from it to
/// the fighter's middle to clear every moved plate, up to `Eye over plates,
/// rises at most` of the eye's distance, and past that how far in along the
/// line it has to come to be in front of the plate.
pub fn over_wanted(
    pos: V3,
    look: Input,
    aloft: Fx,
    clear: Fx,
    arena: &crate::arena::Terrain,
) -> Over {
    // A swimmer's eye is kept over the water, by its own rule.
    if arena.heave.line == 0 || clear.raw() < 0 {
        return Over::default();
    }
    let at = eye(pos, look, aloft, clear);
    let middle = middle_of(pos);
    let line = at.sub(middle);
    let most = crate::math::wide_len(line).mul(metres(V::PlateRiseShare));
    let over = metres(V::PlateClear);
    let under_him = arena.plate_lift(pos).abs();
    // Past the eye too, counting for less the further: an edge coming up
    // behind raises the eye by degrees before the eye is over it.
    let past = metres(V::PlatePastEye);
    let end = Fx::ONE.add(past);
    let mut rise = Fx::ZERO;
    let mut near = Fx::ONE;
    for i in 0..ASKED {
        let along = NEAREST.add(end.sub(NEAREST).mul(Fx::ratio(i, ASKED - 1)));
        let p = V3::new(
            middle.x.add(line.x.mul(along)),
            pos.y,
            middle.z.add(line.z.mul(along)),
        );
        let moved = arena.plate_lift(p).abs().max(under_him);
        if moved.raw() == 0 {
            continue;
        }
        let under = arena
            .relief_at(p)
            .add(over)
            .sub(middle.y.add(line.y.mul(along.min(Fx::ONE))));
        if under.raw() <= 0 {
            continue;
        }
        let counts = moved
            .div(MOVED)
            .min(Fx::ONE)
            .mul(end.sub(along).div(past).clamp(Fx::ZERO, Fx::ONE));
        let need = under.mul(counts).div(along.min(Fx::ONE));
        rise = rise.max(need.min(most));
        // What the rise cannot buy: in front of it instead.
        let short = need.sub(most);
        if short.raw() > 0 && along.raw() < Fx::ONE.raw() {
            let in_front = along.sub(NEAREST).max(metres(V::PlateNearest));
            let share = short.div(MOVED).min(Fx::ONE);
            near = near.min(Fx::ONE.sub(Fx::ONE.sub(in_front).mul(share)));
        }
    }
    Over {
        rise,
        draw: Fx::ONE.sub(near),
    }
}

/// One frame of the eye toward what the ground asks: quick to clear it, slow
/// to come back, so a row of slabs walked over does not pump the view.
pub fn over_step(now: Over, want: Over) -> Over {
    let step = |now: Fx, want: Fx, out: V, back: V| {
        let (out, back) = (Fx::from_raw(view(out)), Fx::from_raw(view(back)));
        now.add(want.sub(now).clamp(back.neg(), out))
    };
    Over {
        rise: step(now.rise, want.rise, V::PlateRiseRate, V::PlateFallRate),
        draw: step(now.draw, want.draw, V::PlateInRate, V::PlateOutRate),
    }
}

/// The eye raised and brought in by `over`.
fn lifted_over(at: V3, pos: V3, over: Over) -> V3 {
    if over == Over::default() {
        return at;
    }
    let middle = middle_of(pos);
    let line = at.add(V3::new(Fx::ZERO, over.rise, Fx::ZERO)).sub(middle);
    middle.add(line.scale(Fx::ONE.sub(over.draw)))
}

/// Where the eye is, for a fighter at `pos` looking this way.
///
/// `aloft` is how far the framing has swung over to the airborne one -- zero
/// with their feet on something, one well above it, and whatever
/// [`aloft_step`] has walked it to in between. It is a fighter's own state
/// rather than a function of this position, because it has memory: see
/// `state::Player::aloft`.
///
/// `clear` is how high their feet are off the floor under them, as the camera
/// may know it -- `state::Player::clear`, nought standing -- which is how far
/// the bubble lets the eye back out of the head looking up: see [`let_out`].
pub fn eye(pos: V3, look: Input, aloft: Fx, clear: Fx) -> V3 {
    // A swimmer's feet hang this far under the surface.
    eye_with(pos, look, aloft, clear, t::water_float())
}

/// [`eye`], told how far over the feet a swimmer's water is.
fn eye_with(pos: V3, look: Input, aloft: Fx, clear: Fx, water: Fx) -> V3 {
    let (down, up) = limits();
    let pitch = look.pitch_turns().clamp(down.neg(), up);
    let (ball, lift) = ball_and_lift(pitch, aloft, clear, water);
    let (cos_e, sin_e) = elevation(&ball, pitch);

    let along = V3::from_turns(look.aim_turns());
    let back = ball.radius.mul(cos_e);
    V3::new(
        pos.x.sub(along.x.mul(back)),
        pos.y.add(ball.centre).add(ball.radius.mul(sin_e)).add(lift),
        pos.z.sub(along.z.mul(back)),
    )
}

/// **The eye the zones alone would put there**, before the floor's bubble has
/// let the camera out of the head: what the bubble is measured against.
pub fn eye_in_the_zones(pos: V3, look: Input, aloft: Fx) -> V3 {
    let (down, up) = limits();
    let pitch = look.pitch_turns().clamp(down.neg(), up);
    let ball = zoned(pitch, aloft);
    let (cos_e, sin_e) = elevation(&ball, pitch);
    let along = V3::from_turns(look.aim_turns());
    let back = ball.radius.mul(cos_e);
    V3::new(
        pos.x.sub(along.x.mul(back)),
        pos.y.add(ball.centre).add(ball.radius.mul(sin_e)),
        pos.z.sub(along.z.mul(back)),
    )
}

/// Is this point in the ground the eye is kept out of: under the land by less
/// than the eye is kept off it, or in a solid -- `every` one, or only those the
/// camera is held off by (`Terrain::seen_around`, the drawn arm's own)?
fn in_the_ground(p: V3, arena: &crate::arena::Terrain, every: bool, feet: Fx) -> bool {
    // The floor under the eye no higher than the fighter's feet, as the drawn
    // arm reads it (`view::camera`): the land or a top, not a wall beside.
    if arena.floor_holds(V3::new(p.x, feet, p.z), p.y, metres(V::EyeStanding)) {
        return true;
    }
    let holds = |s: crate::arena::Solid| {
        p.y.raw() > s.min.y.sub(crate::arena::SKIN).raw()
            && p.y.raw() < s.max.y.add(crate::arena::SKIN).raw()
            && s.covers_at(p.x, p.z, p.y.clamp(s.min.y, s.max.y), crate::arena::SKIN)
    };
    if every {
        arena.near_point(p, Fx::ONE, false).any(holds)
    } else {
        arena.near_point(p, Fx::ONE, true).any(holds)
    }
}

/// **The eye brought back along its arm** from `at` toward `from` (where the
/// zones had it): as far as the first thing the camera is held off by on the
/// way (the drawn arm's own rule, so the two stay one eye), and then out of
/// every solid it is in. A march and a bisection: the arm is a few metres, and
/// the halvings are a centimetre. The first thing on the way rather than any
/// edge, so the eye is continuous as the arm moves over a bank.
fn kept_out(at: V3, from: V3, arena: &crate::arena::Terrain, feet: Fx) -> V3 {
    // Where the zones' own eye was in it already (a bank behind, looking
    // level), the arm is no longer than it ever was: nothing is let out into it.
    if at == from || in_the_ground(from, arena, true, feet) {
        return if at == from { at } else { from };
    }
    const STEPS: i32 = 24;
    let along = at.sub(from);
    let mut reach = at;
    for i in 1..=STEPS {
        let t = Fx::ratio(i, STEPS);
        if in_the_ground(from.add(along.scale(t)), arena, false, feet) {
            let (mut free, mut held) = (Fx::ratio(i - 1, STEPS), t);
            for _ in 0..6 {
                let mid = Fx::from_raw((free.raw() + held.raw()) / 2);
                if in_the_ground(from.add(along.scale(mid)), arena, false, feet) {
                    held = mid;
                } else {
                    free = mid;
                }
            }
            reach = from.add(along.scale(free));
            break;
        }
    }
    // At the start of the arm, which was found clear a moment ago.
    if reach == from || !in_the_ground(reach, arena, true, feet) {
        return reach;
    }
    let along = reach.sub(from);
    let (mut free, mut held) = (Fx::ZERO, Fx::ONE);
    for _ in 0..8 {
        let mid = Fx::from_raw((free.raw() + held.raw()) / 2);
        if in_the_ground(from.add(along.scale(mid)), arena, true, feet) {
            held = mid;
        } else {
            free = mid;
        }
    }
    from.add(along.scale(free))
}

/// [`eye`], kept under the arena's ceiling.
///
/// **The aiming ray starts here**, so an eye that rose through a cave's vault
/// would cast every shot from inside the rock. It is held
/// `tuning::eye_under_ceiling` below the lowest ceiling over the eye or over
/// the fighter -- a solid hanging from the roof whose underside is above the
/// fighter's head -- and nowhere else does it move. With no ceiling over
/// either it is [`eye`] exactly, which is every arena but a cave or a course.
/// Near a ceiling's edge the limit slopes away (`tuning::eye_ceiling_slope`)
/// rather than stopping, so crossing an edge never jumps the eye.
///
/// The drawn camera starts from this one too (`view::camera`), so the
/// crosshair and the eye stay the same line under a vault.
///
/// `over` is what broken ground has done to it ([`Over`]):
/// `state::Player::over`, nought anywhere there is none.
pub fn eye_under(
    pos: V3,
    look: Input,
    aloft: Fx,
    clear: Fx,
    over: Over,
    arena: &crate::arena::Terrain,
) -> V3 {
    eye_held(pos, look, aloft, clear, over, arena, true)
}

/// [`eye_under`] **before the arm is brought back out of the ground and the
/// solids** (`keep_out`): what the drawn camera starts from. It has a march of
/// its own for what the camera is held off by, eased on the way out
/// (`view::camera`), so the arm lets go of a bank or a wall gradually; the aimed
/// eye has no memory to ease with, and is brought back at once.
pub fn eye_for_drawing(
    pos: V3,
    look: Input,
    aloft: Fx,
    clear: Fx,
    over: Over,
    arena: &crate::arena::Terrain,
) -> V3 {
    eye_held(pos, look, aloft, clear, over, arena, false)
}

fn eye_held(
    pos: V3,
    look: Input,
    aloft: Fx,
    clear: Fx,
    over: Over,
    arena: &crate::arena::Terrain,
    keep_out: bool,
) -> V3 {
    // Where the ground says the surface is, which a swimmer still coming to
    // her line, or just out on a bank, is not yet at.
    let water = (clear.raw() < 0)
        .then(|| arena.water_surface_at(pos))
        .flatten()
        .map_or(t::water_float(), |s| s.sub(pos.y));
    let mut at = lifted_over(eye_with(pos, look, aloft, clear, water), pos, over);
    let head = pos.y.add(t::body_height());
    // **Never in the floor or a solid, by what was let out** (2026-12-27): the
    // arm let out of the head looking up comes back along its own line toward
    // the eye the zones would have put there, only as far as it must to be
    // out of whatever it is in. Looking level or down nothing was let out and
    // nothing is moved.
    if keep_out {
        at = kept_out(
            at,
            lifted_over(eye_in_the_zones(pos, look, aloft), pos, over),
            arena,
            pos.y,
        );
    }
    // **Nor under water**: in the air over a lake the floor the sphere is let
    // out over is the bed. (A swimmer's is over it already, and this holds it
    // there as she comes to her line.) Not asked standing, where the bubble
    // holds -- and **asked standing too** since the arm is let out of the head
    // there (2026-12-27): a body wading in water with the arm out behind it
    // has the eye over the lake bed.
    if let Some(surface) = arena.water_surface_at(at) {
        at.y = at.y.max(surface.add(eye_over_water()));
    }
    // Sloped rather than a footprint test, so the eye moves continuously as
    // it or the body passes an edge: see `Terrain::ceiling_near`.
    let slope = t::eye_ceiling_slope();
    let over_eye = arena.ceiling_near(at.x, at.z, head, slope);
    let over_body = arena.ceiling_near(pos.x, pos.z, head, slope);
    let lowest = match (over_eye, over_body) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    if let Some(ceiling) = lowest {
        let cap = ceiling.sub(t::eye_under_ceiling()).max(head);
        if at.y.raw() > cap.raw() {
            at.y = cap;
        }
    }
    at
}
