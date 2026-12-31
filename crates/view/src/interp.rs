//! Render interpolation.
//!
//! The simulation is locked to 60 Hz; displays are not. Without interpolation a
//! perfect 60 Hz simulation still looks choppy on a 144 Hz monitor, and it reads
//! to the player as "the game feels bad" rather than as a missing feature.
//!
//! Strictly one-directional: this reads two snapshots and produces something to
//! draw. Nothing here is ever fed back into the simulation.

use crate::fx;
use crate::math::{Quat, V3};
use sim::Fx;
use sim::World;
use sim::class::Ghost;
use sim::state::{Action, MAX_PLAYERS};

/// Beyond this distance in one tick, treat the movement as a teleport and snap
/// rather than sliding the character across the arena. Blinks and swaps are
/// real moves in several kits.
const TELEPORT_SNAP: f32 = 3.0;

#[derive(Clone, Copy, Debug)]
pub struct PlayerView {
    pub pos: [f32; 3],
    /// Unit horizontal vector.
    pub facing: [f32; 3],
    pub action: Action,
    pub frames_left: u16,
    pub health: i32,
    pub grounded: bool,
    pub crouching: bool,
    /// Horizontal speed, for locomotion posing.
    pub speed: f32,
    /// Which way the body is moving relative to where it is facing: `x` is
    /// strafe, `z` is forward. This is what picks between the walk, the
    /// backpedal and the two sidesteps, and it has to come from velocity rather
    /// than from the input because a shove or a dodge moves you in directions
    /// you never asked for.
    ///
    /// **The strafe is positive to the body's *left* as drawn** (measured
    /// 2026-10-22: `D` moves a body to its drawn right and reads negative
    /// here; `tests/dodge.rs`, `a_roll_to_the_side_dives_the_way_the_body_goes`).
    /// This said "right" until then, and `play::directional` still weights the
    /// sidestep clips as if it were -- which wants checking on screen.
    pub travel: [f32; 2],
    /// Where the body is in its stride, in cycles, wrapping. Drives the walk
    /// and run clips so feet land where the body actually is rather than on a
    /// fixed cadence.
    pub stride: f32,
    pub air_frames: u16,
    pub since_landed: u16,
    pub parried: u16,
    pub crouched_for: u16,
    /// What the current stun was when it started, so a flinch can be picked by
    /// severity rather than guessed at halfway through.
    pub stun_total: u16,
    pub impact: sim::state::ImpactRecovery,
    /// Vertical speed, which is what separates rising from falling.
    pub rise: f32,
    /// How fast the character is turning, in turns per second, signed: positive
    /// is to the character's right. Derived from the two snapshots rather than
    /// stored, because a rotation between two frames *is* the turn rate and
    /// putting a second copy in the snapshot would only let it disagree.
    pub turn_rate: f32,
    /// How far above the horizon the current move was aimed, in radians.
    ///
    /// `facing` is flat, because a body turns level. This is the other half of
    /// the aim, and the renderer needs it for the same reason the simulation
    /// does: a shot that leaves along the crosshair has to *look* like it left
    /// along the crosshair, or the character is pointing one way and the
    /// attack is going another.
    pub aim_pitch: f32,
    /// How far the camera's framing has swung over to the airborne one. Blended
    /// between the two snapshots like every other continuous quantity, so the
    /// view does not step at the simulation's cadence -- see
    /// `sim::state::Player::aloft`.
    pub aloft: f32,
    /// How high the fighter's feet are off the floor, as the camera may know
    /// it: `sim::state::Player::clear`, blended like `aloft`.
    pub clear: f32,
    /// `sim::state::Player::over`, blended like `aloft`.
    pub over: sim::camera::Over,
    /// How far the creature has turned under this fighter, in radians, and so
    /// how far their whole frame of reference has turned with it -- **the
    /// simulation's own number**, out of `sim::state::Player::carry_yaw`.
    ///
    /// The camera needs it because the simulation has already spent it: a
    /// rider's look angle is the mouse plus this, and the eye, the ray the
    /// crosshair draws out of it and the body's facing are all built from that
    /// sum. A camera left on the mouse alone draws the fighter looking off to
    /// one side of the screen.
    ///
    /// It does not reset when you step off -- resetting it would whip the view
    /// round the moment you landed -- so it is not only a thing riders have.
    pub carried: f32,
    /// **Her feet are off the floor**: the Dual mage, deep on her own bar or
    /// ascended. `false` for everybody else, always.
    ///
    /// The simulation's own answer, `sim::state::floating`, rather than a
    /// second reading of the meter here. She moves faster while it is true, so
    /// a renderer that decided this for itself could draw a walking fighter
    /// travelling at a float's speed -- which is the same class of bug as an
    /// overlay that rebuilds the volume it illustrates.
    pub floating: bool,
    /// **How far she is sunk into her ground**, nought to one: the Blood
    /// mage swimming (2026-10-18, `sim::state::Player::swimming`), blended
    /// between the two snapshots so she slides under and back up rather than
    /// popping. Nought for everybody else, always.
    pub sunk: f32,
    /// **Swimming**: over its head in water and in it (`sim::water::afloat`, the
    /// same answer the simulation's step reads, worked out from the terrain
    /// and not kept in the snapshot). The body is held with its feet
    /// `sim::tuning::water_float` under the surface, which is where the swim's
    /// pose (`play::swim`) puts the hips from.
    pub afloat: bool,
    /// The water it stands, wades or swims in (`crate::wade`), if its feet
    /// are under a surface.
    pub wade: Option<crate::wade::Wade>,
    /// Which force she is carrying, for whatever is drawn in its colour. Only
    /// the Dual mage has one.
    pub force: Option<sim::class::Force>,
    /// How far the body is shaken off its mark this frame, in metres, forward
    /// and back: the **shudder** of a body that has just been struck, for the
    /// length of the impact freeze.
    ///
    /// The freeze holds both bodies still, and a still body is half of what
    /// reads as a hit; the other half is that the one who was struck is seen
    /// to take it. Alternating every frame and dying away as the freeze runs
    /// out, off `sim::state::Player::frozen` -- a pure function of the
    /// snapshot, so a rollback redraws the same shake. Presentation only: it
    /// moves the drawn hips, never the body, the camera or the aim.
    pub shudder: f32,
    /// **A body reeling from the Plunge** (2026-12-16, the art pass A6): 0 for
    /// none, 1 for a Plunge that landed, 2 for one that stopped an attack
    /// coming, and how many frames ago. A pure function of the snapshot's
    /// `plunged` and `plunged_for`, so a rollback redraws the same reel.
    pub reel: u8,
    pub reel_age: u8,
    /// The whole body turned over, in character space on top of the facing:
    /// the Reaver's dash jump flip and her Tumble (2026-10-10), and **every
    /// class's grounded dodge**, a dive roll (2026-10-21, `crate::dodge`).
    /// The identity for everything else. Off the simulation's clocks -- see
    /// [`roll_of`] -- so a rollback redraws it. Presentation only: the body,
    /// the camera and the aim never turn over.
    pub roll: Quat,
    /// The point the body is turned over about, in character space: the hips
    /// for a flip in the air, the middle of the ball for a roll on the floor.
    pub roll_about: V3,
    /// Where a rolling body's lowest point is meant to be, metres above the
    /// floor, and how firmly it is held there (`dodge::Turn`): up on a dive's
    /// arc, on the floor through the roll, nought held through a flip in the
    /// air. The renderer raises the drawn body by `dodge::lift` of them,
    /// measured off the pose it is drawing.
    pub roll_height: f32,
    pub roll_held: f32,
    /// How far the drawn body is turned about the vertical through its feet
    /// for a roll, in radians, the engine's way round: a roll to the side
    /// turns to face its travel, rolls forward and turns back
    /// (`dodge::Turn::yaw`). `roll` is in that turned frame. Nought otherwise.
    pub roll_yaw: f32,
    /// The ledge this fighter is holding, if any. See [`Hold`].
    pub ledge: Option<Hold>,
    /// On a wall slide, or just kicked off a wall, if either. See [`OnWall`].
    pub wall: Option<OnWall>,
}

/// **A fighter on a wall, as the renderer draws it** (2026-10-20): sliding
/// down it (`sim::state::Player::sliding`), or kicking off it, read off
/// `wall_jumps` and how far the body has got from where it jumped
/// (`wall_jumped`). Nothing here is new state: the simulation had all of it,
/// and until this nothing drew any of it, so a slide looked exactly like a
/// fall that happened to be beside a wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnWall {
    /// The wall is on her **left** in the drawn pose. The clips are cut for a
    /// wall on the left and mirrored for one on the right.
    pub left: bool,
    /// How far the drawn body is turned off `facing` to stand side-on to the
    /// wall, in radians about the vertical: the engine's yaw, so a facing of
    /// yaw `a` is drawn at `a + turn`. **Presentation only** -- the camera,
    /// the aim and the simulation's facing never turn -- and eased into by
    /// `play::Crossfade::turn`, so starting a slide is a turn, not a snap.
    pub turn: f32,
    /// Metres a second down the wall; never negative. How hard the hand and
    /// foot judder, how thick the dust is, how loud the scrape.
    pub down: f32,
    /// `None` on the slide. Kicking off, how far off the face she has got,
    /// nought (on it) to one (`play::KICK_REACH`): the kick clip is indexed
    /// by it.
    pub kick: Option<f32>,
    /// Out of the wall, flat and unit, in the arena.
    pub normal: [f32; 3],
    /// The point on the face she is against (or left), level with her feet,
    /// in the arena: where the dust comes off.
    pub contact: [f32; 3],
}

/// **A fighter on a ledge, as the renderer needs it** (`sim::state::Ledge`):
/// how it is holding on, how far into that, and how fast it is going hand
/// over hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    pub grip: sim::state::Grip,
    /// Frames into the grip: the climb's clip is indexed by it.
    pub clock: u8,
    /// Frames the grip lasts where it is one with an end: a climb out of the
    /// water (`Ledge::out_frames`), by how high the bank is. Nought otherwise.
    pub length: u8,
    /// Frames since the catch, which the hang and the shuffle loop on.
    pub since: u8,
    /// Metres a second along the wall, positive to the character's own right.
    /// **Off the two snapshots' positions**, because a hanging body's velocity
    /// is held at zero -- the shuffle moves it by placing it.
    pub along: f32,
    /// Frames since the catch, part frames and all.
    pub time: f32,
    /// The edge in her hands, where the ground was there to be asked. None
    /// draws the clip as it is cut.
    pub rim: Option<crate::ledge::Rim>,
}

/// How far the body is turned over this snapshot, and about where. See
/// [`PlayerView::roll`].
///
/// Each is a whole number of turns over the stretch of frames it belongs to,
/// eased in and out, so it starts and ends upright. `travel` is the body's own
/// (`PlayerView::travel`), which is what picks a roll's direction -- the same
/// reading that picks its clip (`dodge::way`).
pub fn roll_of(p: &sim::state::Player, travel: [f32; 2]) -> Rolled {
    use sim::moves::reaver as r;
    use std::f32::consts::TAU;
    // About the hips: a flip in the air goes over rather than cartwheeling
    // off its own toes.
    const HIPS: V3 = [0.0, 0.95, 0.0];
    let upright = Rolled {
        over: Quat::IDENTITY,
        about: HIPS,
        height: 0.0,
        held: 0.0,
        yaw: 0.0,
    };
    if let Action::Dodge { left } = p.action {
        // On the floor, and travelling under its own legs: the Reaver's dash
        // to her shadow is driven along its own line, up onto a dais if it
        // must, and keeps its own drawing.
        if !p.grounded || sim::shadow::dash_drive(p).is_some() {
            return upright;
        }
        let frame = crate::dodge::length().saturating_sub(left) as f32;
        let t = crate::dodge::turned(p.class, crate::dodge::way(travel), frame);
        return Rolled {
            over: t.over,
            about: t.about,
            height: t.height,
            held: t.held,
            yaw: t.yaw,
        };
    }
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    // **The Dual mage's storm is a flip in** (2026-11-08, from play: "I need
    // the animation to convey flipping through the air nimbly"): one turn
    // over the last `STORM_FLIP` frames of the leap, so she comes out of it
    // upright as the lightning comes down where she lands. A leap shorter
    // than that starts part of the way round.
    if p.class == sim::Class::DualMage {
        const STORM_FLIP: f32 = 16.0;
        let Some(left) = sim::dual::storm_flight(p) else {
            return upright;
        };
        let through = 1.0 - (left as f32 / STORM_FLIP);
        return Rolled {
            over: Quat::from_x(ease(through) * TAU),
            ..upright
        };
    }
    if p.class != sim::Class::ShadowReaver {
        return upright;
    }
    let mut flip = 0.0;
    if let Some(through) = sim::shadow::flip_through(p) {
        flip = ease(through.to_f32_for_render()) * TAU;
    }
    // How far through a move she is, over the frames given.
    let through = |kind: u8, over: &dyn Fn(&sim::moves::Move) -> u16| -> Option<f32> {
        let m = sim::moves::get(p.class, kind);
        let elapsed = match p.action {
            Action::Startup { kind: k, left } if k == kind => m.startup.saturating_sub(left),
            Action::Active { kind: k, left } if k == kind => m.startup + m.active - left,
            Action::Recovery { kind: k, left } if k == kind => {
                m.startup + m.active + m.recovery - left
            }
            _ => return None,
        };
        Some(elapsed as f32 / over(&m).max(1) as f32)
    };
    // The Tumble turns her over once, through the throw and the rise.
    if p.action.attack_kind() == Some(r::TUMBLE) {
        flip = ease(through(r::TUMBLE, &|m| m.startup + m.active + m.recovery / 2).unwrap_or(0.0))
            * TAU;
    }
    Rolled {
        over: Quat::from_x(flip),
        ..upright
    }
}

/// A body's whole-body turn on one snapshot. See [`PlayerView::roll`].
#[derive(Clone, Copy, Debug)]
pub struct Rolled {
    pub over: Quat,
    pub about: V3,
    pub height: f32,
    pub held: f32,
    pub yaw: f32,
}

/// The turn between two snapshots' turns, the short way round. Both are a
/// few degrees apart at most -- the fastest roll is a turn in a dozen frames --
/// so a normalised blend is as good as a slerp and cheaper.
fn roll_between(from: Quat, to: Quat, a: f32) -> Quat {
    let (f, t) = (from.0, to.0);
    let dot = f[0] * t[0] + f[1] * t[1] + f[2] * t[2] + f[3] * t[3];
    let s = if dot < 0.0 { -1.0 } else { 1.0 };
    Quat(std::array::from_fn(|i| f[i] * s + (t[i] - f[i] * s) * a)).normalized()
}

/// How far a struck body is thrown off its mark at the start of the freeze.
/// Centimetres: enough to see, not enough to look like movement.
const SHUDDER: f32 = 0.07;
/// The freeze length over which the shudder is at full size. A freeze shorter
/// than this shakes less, which is right: a sword cut barely catches.
const SHUDDER_FULL: f32 = 8.0;

/// The shudder of a body on this snapshot. See [`PlayerView::shudder`].
///
/// Only a body that was *struck* shakes -- stunned, frozen -- and not the one
/// that did the striking, which is frozen too and has to read as solid.
pub fn shudder_of(p: &sim::state::Player) -> f32 {
    if p.frozen == 0 || !p.action.stunned() {
        return 0.0;
    }
    let size = SHUDDER * (p.frozen as f32 / SHUDDER_FULL).min(1.0);
    if p.frozen % 2 == 0 { size } else { -size }
}

/// The Reaver's second body, ready to draw.
///
/// A body rather than a marker, because that is what it is: a translucent copy
/// of her with its own place, its own facing and its own animation. It is drawn
/// on a second skeleton, so what the renderer needs of it is the same handful
/// of things it needs of her.
#[derive(Clone, Copy, Debug)]
pub struct ShadowView {
    pub pos: [f32; 3],
    pub facing: [f32; 3],
    /// The move it is repeating, already lagged by the simulation. `Free` when
    /// it is copying nothing.
    pub action: Action,
    pub speed: f32,
    pub travel: [f32; 2],
    /// What it is doing with itself, and how many frames it has been doing it.
    pub doing: crate::play::Ghosting,
}

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub players: [PlayerView; MAX_PLAYERS],
    /// The Reaver's shadow, for whichever fighter is a Reaver. `None` on the
    /// other five classes, which do not have a second body.
    pub shadows: [Option<ShadowView>; MAX_PLAYERS],
    /// Simulation frame of the newer snapshot. Deterministic, so it is safe to
    /// drive cyclic animation from.
    pub sim_frame: u32,
    /// Frames left of the between-rounds pause, when a round has ended. This
    /// is the clock the loser's collapse runs on.
    pub round_left: Option<u16>,
}

/// Blend two snapshots. `alpha` is the fraction of a tick elapsed since `cur`.
///
/// Only continuous quantities are blended. Discrete state -- the action, the
/// frame counter -- is taken from `cur` rather than interpolated, because there
/// is no meaningful halfway point between startup frame 3 and startup frame 4.
pub fn interpolate(prev: &World, cur: &World, alpha: f32) -> Frame {
    let a = alpha.clamp(0.0, 1.0);
    // Who swims is a question of the land under them, so it is asked of the
    // terrain, once, and only where there is a map with water on it. The ground
    // is built on the stack, as the simulation's own step builds it.
    let holding = cur.players.iter().any(|p| p.ledge.is_some());
    let ground = (cur.valley.on || holding).then(|| cur.terrain());
    let mut players = [view_of(&prev.players[0], &cur.players[0], a); MAX_PLAYERS];
    for (slot, (p, c)) in players
        .iter_mut()
        .zip(prev.players.iter().zip(cur.players.iter()))
    {
        *slot = view_of(p, c, a);
        // And down in it: a body whose feet have only just gone under is still
        // in the air to look at, and a crawl drawn there swims over the water.
        slot.afloat = ground.as_ref().is_some_and(|g| {
            sim::water::afloat(c, g)
                && sim::water::wet(g, c.pos)
                    .is_some_and(|w| w.surface.sub(c.pos.y).to_f32_for_render() >= SUNK_TO_SWIM)
        });
        slot.wade = ground.as_ref().and_then(|g| wade_of(p, c, g, slot));
        if let (Some(hold), Some(g)) = (slot.ledge.as_mut(), ground.as_ref()) {
            hold.rim = Some(crate::ledge::Rim::sample(
                g,
                c.ledge.edge,
                slot.pos,
                slot.facing,
            ));
            hold.time = (hold.since as f32 - 1.0 + a).max(0.0);
        }
        if slot.afloat {
            slot.roll_yaw = dive_yaw(c.action, slot.travel);
        }
    }
    let shadows = std::array::from_fn(|i| shadow_of(&prev.players[i], &cur.players[i], a));
    Frame {
        players,
        shadows,
        sim_frame: cur.frame,
        round_left: match cur.phase {
            sim::state::Phase::RoundOver { left, .. } => Some(left),
            sim::state::Phase::Fighting | sim::state::Phase::Picking { .. } => None,
        },
    }
}

/// The water a body's feet are under: on its feet, swimming, or settling the
/// last of the way between the two. A jump is none of these.
fn wade_of(
    p: &sim::state::Player,
    c: &sim::state::Player,
    ground: &sim::arena::Terrain,
    slot: &PlayerView,
) -> Option<crate::wade::Wade> {
    if c.health <= 0 || c.aboard() || c.ledge.is_some() || c.swimming() {
        return None;
    }
    let now = sim::water::wet(ground, c.pos)?;
    let surface = now.surface.to_f32_for_render();
    let sunk = surface - slot.pos[1];
    if sunk <= 0.02 {
        return None;
    }
    let depth = now.depth.to_f32_for_render();
    let before = sim::water::wet(ground, p.pos).map_or(depth, |w| w.depth.to_f32_for_render());
    // Held at the surface and let go onto the bed, a body is off its feet for
    // a few frames on the way.
    let settling =
        !c.grounded && depth >= 0.9 && c.vel.y.to_f32_for_render() <= 0.5 && depth - sunk <= 0.45;
    (c.grounded || slot.afloat || settling).then(|| crate::wade::Wade {
        depth: lerp(before, depth, a_of(p, c, slot.pos)),
        sunk,
    })
}

/// How far between two snapshots a drawn place is.
fn a_of(p: &sim::state::Player, c: &sim::state::Player, pos: [f32; 3]) -> f32 {
    let from = [fx(p.pos.x), fx(p.pos.y), fx(p.pos.z)];
    let to = [fx(c.pos.x), fx(c.pos.y), fx(c.pos.z)];
    let whole = dist(from, to);
    if whole < 1e-5 {
        1.0
    } else {
        (dist(from, pos) / whole).clamp(0.0, 1.0)
    }
}

/// Is a swimmer's travel mostly **backward**? Past 112.5 degrees off the
/// facing, which is midway between the keys' two nearest headings (a side at
/// 90, a back diagonal at 135), so no direction a player can ask for sits on
/// the line. A dodge locks the facing and sets the velocity once, so the answer
/// holds for the whole of it. `travel`'s second half is forward.
pub fn swims_backward(travel: [f32; 2]) -> bool {
    let [strafe, forward] = travel;
    forward < -0.2 && -forward > strafe.abs() * (std::f32::consts::FRAC_PI_8).tan()
}

/// How far a dodging swimmer is turned to face its travel: a burst along the
/// surface goes head first forward or to a side. **Backward it does not turn**
/// ([`swims_backward`]): half round and back again in a third of a second read
/// as tumbling, so it keeps facing and is drawn shoving off (`play`). Turned in
/// over the first frames and back over the last, off the dodge's own count.
/// `travel`'s strafe is positive to the body's left, which is `+X` as drawn
/// (`dodge::way`).
pub fn dive_yaw(action: Action, travel: [f32; 2]) -> f32 {
    let Action::Dodge { left } = action else {
        return 0.0;
    };
    let [strafe, forward] = travel;
    if strafe.abs() + forward.abs() < 0.2 || swims_backward(travel) {
        return 0.0;
    }
    let done = crate::dodge::length().saturating_sub(left) as f32;
    let weight = (done / 4.0).min(left as f32 / 6.0).clamp(0.0, 1.0);
    strafe.atan2(forward) * weight
}

fn view_of(p: &sim::state::Player, c: &sim::state::Player, a: f32) -> PlayerView {
    let from = [fx(p.pos.x), fx(p.pos.y), fx(p.pos.z)];
    let to = [fx(c.pos.x), fx(c.pos.y), fx(c.pos.z)];

    let jump = dist(from, to);
    let pos = if jump > TELEPORT_SNAP {
        to
    } else {
        [
            lerp(from[0], to[0], a),
            lerp(from[1], to[1], a),
            lerp(from[2], to[2], a),
        ]
    };

    // Normalised lerp for facing. A plain component lerp shortens the vector as
    // it rotates, which shows up as the character shrinking mid-turn.
    let facing = nlerp(
        [fx(p.facing.x), 0.0, fx(p.facing.z)],
        [fx(c.facing.x), 0.0, fx(c.facing.z)],
        a,
    );

    let speed = (fx(c.vel.x).powi(2) + fx(c.vel.z).powi(2)).sqrt();

    // Velocity in the character's own frame: forward along the facing, strafe
    // across it.
    let (fwd, side) = (facing, [facing[2], 0.0, -facing[0]]);
    let vel = [fx(c.vel.x), 0.0, fx(c.vel.z)];
    let travel = [
        vel[0] * side[0] + vel[2] * side[2],
        vel[0] * fwd[0] + vel[2] * fwd[2],
    ];

    // Signed angle from the previous facing to the current one, per second.
    let prev = [fx(p.facing.x), 0.0, fx(p.facing.z)];
    let cur = [fx(c.facing.x), 0.0, fx(c.facing.z)];
    let cross = prev[2] * cur[0] - prev[0] * cur[2];
    let dot = (prev[0] * cur[0] + prev[2] * cur[2]).clamp(-1.0, 1.0);
    let turn_rate = cross.atan2(dot) / std::f32::consts::TAU * crate::TICK_HZ;

    // The aim's vertical half, as an angle. `aim_dir` is a unit vector, so its
    // height *is* the sine of the pitch. Blended between the two snapshots
    // like every other continuous quantity, so the arm does not step.
    let pitch_of = |v: &sim::state::Player| fx(v.aim_dir().y).clamp(-1.0, 1.0).asin();
    let aim_pitch = lerp(pitch_of(p), pitch_of(c), a);
    let aloft = lerp(fx(p.aloft), fx(c.aloft), a);
    // Over nought it is metres and under it a swimmer's share
    // (`sim::camera::clear_afloat`): between one and the other there is nothing.
    let clear = if (p.clear.raw() < 0) == (c.clear.raw() < 0) {
        lerp(fx(p.clear), fx(c.clear), a)
    } else {
        fx(c.clear)
    };
    let between = |was: Fx, now: Fx| was.add(now.sub(was).mul(Fx::from_raw((a * 65536.0) as i32)));
    let over = sim::camera::Over {
        rise: between(p.over.rise, c.over.rise),
        draw: between(p.over.draw, c.over.draw),
    };
    // The carried yaw, blended the **short way round**. It is kept wrapped into
    // half a turn either side, so a rider turning past the back of the animal
    // steps from just under a half to just over minus a half, and a plain lerp
    // across that would swing the whole view the long way for one frame.
    let carried = {
        let (was, now) = (fx(p.carry_yaw), fx(c.carry_yaw));
        let step = now - was;
        (was + (step - step.round()) * a) * std::f32::consts::TAU
    };

    // The turn of a roll, blended like everything else continuous: a whole
    // turn in a dozen frames is thirty degrees a tick, which steps visibly on
    // any screen faster than the simulation. The pivot is the newer one's.
    let (was, now) = (roll_of(p, travel), roll_of(c, travel));
    let roll = roll_between(was.over, now.over, a);

    PlayerView {
        pos,
        facing,
        action: c.action,
        frames_left: c.action.frames_left(),
        health: c.health,
        grounded: c.grounded,
        crouching: c.crouching,
        speed,
        travel,
        stride: stride_between(p.stride, c.stride, a),
        air_frames: c.air_frames,
        since_landed: c.since_landed,
        parried: c.parried,
        crouched_for: c.crouched_for,
        stun_total: c.stun_total,
        impact: c.impact_recovery(),
        rise: fx(c.vel.y),
        turn_rate,
        aim_pitch,
        aloft,
        clear,
        over,
        carried,
        floating: sim::state::floating(c),
        sunk: lerp(p.swimming() as u8 as f32, c.swimming() as u8 as f32, a),
        afloat: false,
        wade: None,
        force: match c.mechanic {
            sim::class::Mechanic::Meter { colour, .. } => Some(colour),
            _ => None,
        },
        shudder: shudder_of(c),
        reel: if c.plunged_for > 0 && matches!(c.action, Action::Stagger { .. }) {
            c.plunged
        } else {
            0
        },
        reel_age: sim::shadow::PICTURE_FOR.saturating_sub(c.plunged_for),
        roll,
        roll_about: now.about,
        roll_height: lerp(was.height, now.height, a),
        roll_held: lerp(was.held, now.held, a),
        roll_yaw: lerp(was.yaw, now.yaw, a),
        ledge: hold_of(p, c, facing),
        wall: wall_of(c, pos, facing),
    }
}

/// On the wall, or just off it. See [`OnWall`].
fn wall_of(c: &sim::state::Player, pos: [f32; 3], facing: [f32; 3]) -> Option<OnWall> {
    if c.grounded || c.ledge.is_some() || c.health <= 0 {
        return None;
    }
    let (wall, kick) = if c.sliding && c.wall.is_some() {
        (c.wall, None)
    } else if c.wall_jumps > 0
        && c.wall_jumped.is_some()
        && c.wall_since == u8::MAX
        && c.vel.y.raw() > 0
    {
        // Off the face, along its normal, since the jump: the kick is drawn
        // by distance, so it is the same kick at any push the Oven gives it.
        let n = c.wall_jumped.normal;
        let at = c.wall_jumped.at;
        let off = (pos[0] - fx(at.x)) * fx(n.x) + (pos[2] - fx(at.z)) * fx(n.z);
        let k = (off / crate::play::KICK_REACH).max(0.0);
        if k >= 1.0 {
            return None;
        }
        (c.wall_jumped, Some(k))
    } else {
        return None;
    };
    let n = [fx(wall.normal.x), 0.0, fx(wall.normal.z)];
    // The two ways to stand side-on to it: the wall on her left, facing
    // `(n.z, -n.x)`, or on her right, facing the other way. Whichever way she
    // is going along it; with nothing to say that, whichever her facing is
    // nearer; facing straight into or out of it, one fixed by the wall
    // itself, so a slide with the mouse on the face does not flick from side
    // to side.
    let on_left = [n[2], 0.0, -n[0]];
    let along = fx(c.vel.x) * on_left[0] + fx(c.vel.z) * on_left[2];
    let looking = facing[0] * on_left[0] + facing[2] * on_left[2];
    let left = if along.abs() > ALONG_DECIDES {
        along > 0.0
    } else if looking.abs() > LOOK_DECIDES {
        looking > 0.0
    } else {
        n[0] + 0.5 * n[2] >= 0.0
    };
    let drawn = if left {
        on_left
    } else {
        [-on_left[0], 0.0, -on_left[2]]
    };
    let yaw = |v: [f32; 3]| v[0].atan2(v[2]);
    let turn = wrap(yaw(drawn) - yaw(facing));
    let r = fx(sim::tuning::body_radius());
    Some(OnWall {
        left,
        turn,
        down: (-fx(c.vel.y)).max(0.0),
        kick,
        normal: n,
        contact: match kick {
            None => [pos[0] - n[0] * r, pos[1], pos[2] - n[2] * r],
            Some(_) => [
                fx(wall.at.x) - n[0] * r,
                fx(wall.at.y),
                fx(wall.at.z) - n[2] * r,
            ],
        },
    })
}

/// How fast along a wall a slide has to be going for that to say which way
/// she turns side-on to it, in metres a second; and how far her facing has to
/// be off straight into the wall (the cosine along it) for that to.
const ALONG_DECIDES: f32 = 0.8;
const LOOK_DECIDES: f32 = 0.35;

/// An angle into half a turn either side of zero.
fn wrap(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (a + PI).rem_euclid(TAU) - PI
}

/// The ledge held between two snapshots. See [`Hold`].
fn hold_of(p: &sim::state::Player, c: &sim::state::Player, facing: [f32; 3]) -> Option<Hold> {
    if !c.ledge.is_some() {
        return None;
    }
    let along = if p.ledge.is_some() && p.ledge.grip == c.ledge.grip {
        let side = [facing[2], -facing[0]];
        let step = [fx(c.pos.x) - fx(p.pos.x), fx(c.pos.z) - fx(p.pos.z)];
        (step[0] * side[0] + step[1] * side[1]) * crate::TICK_HZ
    } else {
        0.0
    };
    Some(Hold {
        grip: c.ledge.grip,
        clock: c.ledge.clock,
        length: match c.ledge.grip {
            sim::state::Grip::Out => c.ledge.out_frames(),
            _ => 0,
        },
        since: c.ledge.since,
        along,
        time: c.ledge.since as f32,
        rim: None,
    })
}

/// The shadow between two snapshots.
///
/// Interpolated like the body it copies, and for the same reason: it crosses
/// the arena at thirty metres a second, so a shadow drawn on the simulation's
/// own cadence would strobe across a fast monitor.
///
/// **Its clock comes out of the simulation rather than being counted here.**
/// How far into a flight it is comes from `Ghost::Casting`'s own age, and how
/// long it has been standing still is derived from that age running past the
/// end of the throw -- both in the snapshot, so a rollback redraws the same
/// frame of the same clip.
fn shadow_of(p: &sim::state::Player, c: &sim::state::Player, a: f32) -> Option<ShadowView> {
    let (was, now) = (sim::shadow::of(p)?, sim::shadow::of(c)?);
    let from = [fx(was.pos.x), fx(was.pos.y), fx(was.pos.z)];
    let to = [fx(now.pos.x), fx(now.pos.y), fx(now.pos.z)];
    let jump = dist(from, to);
    let pos = if jump > TELEPORT_SNAP {
        to
    } else {
        [
            lerp(from[0], to[0], a),
            lerp(from[1], to[1], a),
            lerp(from[2], to[2], a),
        ]
    };
    let facing = nlerp(
        [fx(was.facing.x), 0.0, fx(was.facing.z)],
        [fx(now.facing.x), 0.0, fx(now.facing.z)],
        a,
    );

    // Speed from the step it actually took, since a shadow carries no velocity
    // -- where it is next frame is worked out from its age, not integrated.
    let step = [to[0] - from[0], to[2] - from[2]];
    let speed = (step[0] * step[0] + step[1] * step[1]).sqrt() * crate::TICK_HZ;
    let side = [facing[2], -facing[0]];
    let travel = [
        (step[0] * side[0] + step[1] * side[1]) * crate::TICK_HZ,
        (step[0] * facing[0] + step[1] * facing[2]) * crate::TICK_HZ,
    ];

    Some(ShadowView {
        pos,
        facing,
        action: sim::shadow::echo_action(c.class, now).unwrap_or(Action::Free),
        speed,
        travel,
        doing: ghosting(now),
    })
}

/// Which animation state the shadow is in, with the frame count the clip is
/// indexed by.
fn ghosting(shadow: sim::class::Shadow) -> crate::play::Ghosting {
    use crate::play::Ghosting;
    match shadow.doing {
        Ghost::Attending => Ghosting::Attending,
        Ghost::Casting { age, .. } => Ghosting::Dashing(age),
        // Coming home has no age of its own -- it is a chase rather than a
        // flight of a fixed length -- so it holds the last frame of the dash,
        // which is the pose it should be in the whole way anyway.
        Ghost::Returning { .. } => Ghosting::Dashing(u16::MAX),
        Ghost::Waiting => Ghosting::Ready(0),
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// How far under the surface the feet of a swimmer are before it is drawn
/// swimming, metres: over half of `water_float`, where it is held.
const SUNK_TO_SWIM: f32 = 0.8;

/// Blend the stride phase across a tick, the short way round.
///
/// It has to be blended like any other continuous quantity, or the legs step at
/// 60 Hz while the body moves at the display's rate and the feet visibly
/// stutter against the ground. And it has to be blended *the short way*: the
/// phase wraps, so a step from 0.99 to 0.01 of a cycle is a fiftieth of a
/// stride forward, not almost a whole one backwards.
fn stride_between(prev: u16, cur: u16, a: f32) -> f32 {
    let delta = cur.wrapping_sub(prev) as i16 as f32;
    let phase = prev as f32 + delta * a;
    phase.rem_euclid(65536.0) / 65536.0
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt()
}

fn nlerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let v = [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
    ];
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len < 1e-5 {
        // Degenerate: the two facings are opposed and cancelled. Keep the
        // newer one rather than emitting a zero vector.
        b
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// Accumulates real time and reports how many fixed ticks to run and how far
/// between the last two the renderer should draw.
///
/// Keeping this separate from the engine's own timing means the tick cadence is
/// testable, which matters because a subtle bug here is invisible until the
/// game feels wrong on somebody else's monitor.
#[derive(Debug)]
pub struct TickClock {
    accumulator: f32,
    /// Ticks in one frame are capped so a stall does not produce a burst of
    /// simulation the player cannot react to.
    max_ticks_per_frame: u32,
}

impl TickClock {
    pub fn new() -> TickClock {
        TickClock {
            accumulator: 0.0,
            max_ticks_per_frame: 5,
        }
    }

    /// Feed real elapsed seconds; get back the number of fixed ticks to run.
    pub fn advance(&mut self, dt: f32) -> u32 {
        // Clamp pathological deltas: a breakpoint or a dragged window should
        // not fast-forward the match.
        self.accumulator += dt.clamp(0.0, 0.25);
        let mut ticks = 0;
        while self.accumulator >= crate::TICK_SECONDS && ticks < self.max_ticks_per_frame {
            self.accumulator -= crate::TICK_SECONDS;
            ticks += 1;
        }
        if ticks == self.max_ticks_per_frame {
            self.accumulator = 0.0; // drop the backlog rather than spiralling
        }
        ticks
    }

    /// Hold the picture `alpha` of the way between the two snapshots, for a
    /// clock that is no longer fed: a screenshot stopped on a frame
    /// (`SHOT_ALPHA`), which would otherwise land wherever the last picture
    /// left the accumulator.
    pub fn hold(&mut self, alpha: f32) {
        self.accumulator = alpha.clamp(0.0, 1.0) * crate::TICK_SECONDS;
    }

    /// How far between the previous and current snapshot to draw, in 0..1.
    pub fn alpha(&self) -> f32 {
        (self.accumulator / crate::TICK_SECONDS).clamp(0.0, 1.0)
    }
}

impl Default for TickClock {
    fn default() -> Self {
        TickClock::new()
    }
}
