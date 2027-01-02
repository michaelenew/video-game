//! Every number that decides how the game feels, in one place.
//!
//! These will be changed constantly and over a long period. Two rules make that
//! survivable:
//!
//! 1. **Each value carries its provenance** — why it is what it is, or an
//!    explicit note that it was a guess. A number nobody can justify is a
//!    number nobody dares change.
//! 2. **`docs/design/feel-log.md` records the experiments.** The value lives
//!    here; the reasoning lives there. Reverted experiments are the valuable
//!    ones, so they get logged too.
//!
//! `crates/sim/tests/feel.rs` pins the *relationships* between these, not the
//! values. Move a number freely; if a relationship test fails, either it is a
//! bug or a design decision changed and the documents need updating with it.

use crate::fixed::Fx;
use crate::oven::{self, Scalar};

// ---------------------------------------------------------------------------
// Movement
// ---------------------------------------------------------------------------

/// Walk speed. Everything else is spaced against this, so it is the first
/// number to get right and the most expensive one to change later.
pub fn move_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MoveSpeed))
}

/// Guarding is a crawl. Blocking should not be a way to travel.
pub fn guard_move_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GuardMoveSpeed))
}

/// Crouching is slower than walking, so ducking an overhead costs tempo.
pub fn crouch_move_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CrouchMoveSpeed))
}

/// Takeoff speed, and the gravity it is chosen against.
///
/// Deliberately floatier than a first pass would pick. Verticality is meant to
/// be part of the positioning game, and a jump you are only airborne for a third
/// of a second in is one nobody has time to *do* anything with -- you commit,
/// and it is over before you have read the situation you jumped into. A beginner
/// needs long enough in the air to notice where the other player went.
///
/// **Cut from 17.7 to 16.2 on 2026-09-17**, taking about a third off every
/// apex in the game. Apex goes as the *square* of this and airtime goes as this,
/// so the height came down by a third while the hang only lost a fifth -- which
/// is why the height is tuned here rather than by leaning on gravity. A full
/// hop now runs from 2.7 m on the Bulwark to 6.0 m on the Dual mage, over 0.7 s
/// to 1.2 s.
///
/// The reason is that a jump is the *floor* of this game's movement system
/// rather than the whole of it. The Elementalist rides a structure up and the
/// Champion vaults, and both were being reached to within a quarter by pressing
/// space. See `docs/design/feel-log.md`.
pub fn jump_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::JumpSpeed))
}
pub fn gravity() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::Gravity))
}

/// Terminal velocity. Without one, a long fall arrives faster than anyone can
/// react to, and per-class fall speed stops meaning anything at the bottom.
pub fn fall_cap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FallCap))
}

/// Gravity multiplier while the jump button is still held and you are rising.
///
/// This is what makes jump height variable: hold for a taller jump, tap for a
/// short one, and everything in between. It is a *sustain* rather than a cut on
/// release, because a cut makes the short hop feel like the jump was taken away
/// from you, whereas a sustain makes the tall one feel earned.
///
/// **Raised from 0.56 to 0.72 on 2026-09-17, with the window below cut from 26
/// frames to 18.** Together those two were what made a held jump read as an
/// elevator. At 0.56 for 26 frames the rise lost only half its speed over four
/// tenths of a second and covered five of its six metres doing it, so the climb
/// looked like a constant one and gravity looked like something that switched
/// on at the top. A sustain has to be a *discount* on gravity rather than a
/// suspension of it, and you have to be able to see the rise slowing the whole
/// way up. See `docs/design/feel-log.md`.
pub fn jump_hold_gravity() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::JumpHoldGravity))
}

/// How long the sustain can last. Beyond this, gravity is gravity.
///
/// Long enough to be a real decision, short enough that most of the rise
/// happens under ordinary gravity -- see [`jump_hold_gravity`] for why those
/// are the two things it is balanced between.
pub fn jump_hold_frames() -> u16 {
    oven::scalar(Scalar::JumpHoldFrames) as u16
}

/// Air acceleration, Quake-style. See `state::air_accelerate`.
pub fn air_accel() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirAccel))
}

/// Ceiling on horizontal air speed, as a multiple of the ground walk.
///
/// A deliberate divergence from Source, where strafing gains speed without
/// bound and that unboundedness became the genre. In a fighter built on spacing,
/// a player who can reach any part of the arena from any other has removed
/// spacing from the game. Set high enough that good strafing is rewarded.
pub fn air_speed_cap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirSpeedCap))
}

/// Turn rate toward the opponent, per tick, as a fraction of remaining error.
pub fn turn_rate() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TurnRate))
}
/// Slower while guarding. This is what makes the facing arc a real cost and
/// what lets an opponent walk around a turtle.
pub fn guard_turn_rate() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GuardTurnRate))
}

// ---------------------------------------------------------------------------
// Defence
// ---------------------------------------------------------------------------

/// Cosine of the guard arc half-angle. 0.5 is a 120-degree frontal arc.
/// Guard is an arc, not a bubble -- see `defense.md`.
pub fn guard_arc_cos() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GuardArcCos))
}

/// Frames at the start of a guard that parry instead of blocking.
///
/// **The most important open number in the game.** Human reaction is roughly
/// 15 frames at 60 Hz, so four frames makes parry a read rather than a
/// reaction, which is intended. Whether it is *findable* is the question.
pub fn parry_window() -> u16 {
    oven::scalar(Scalar::ParryWindow) as u16
}

/// How long a move you just threw is unavailable to you.
///
/// **This is not a cooldown, and the difference is the whole of why it is
/// allowed to exist** -- see `docs/design/combat-kernel.md`. A cooldown asks
/// *did I have it available*, which it can ask because it takes a move away
/// from you while you are doing something else. This only ever locks the move
/// you have just this moment thrown, so the answer is always "yes, everything
/// else in the kit": it does not gate access, it charges for *repetition*.
///
/// Thirty frames is half a second, and it is measured from the frame the move
/// comes out rather than from the end of its recovery. That is what keeps it
/// honest: it can only ever spend frames you would otherwise have had free, so
/// a move that already commits you for longer than this never notices it at
/// all. Every committed heavy in the game is in that group, and every auto and
/// fast poke is not -- which is exactly the set the rule is aimed at. The
/// relationship is pinned by `feel::the_lockout_only_taxes_the_cheap_moves`.
///
/// A guess, and flagged as one: 30 is the first number, not a measured one.
pub fn repeat_lockout() -> u16 {
    oven::scalar(Scalar::RepeatLockout) as u16
}

/// What share of a move's impact freeze a **blocked** blow gets, as a percentage.
///
/// Less than a clean hit, and not nothing. A blow taken on a guard still
/// arrives -- the shield rings, the arms give -- and a block that registered
/// with no weight at all would read as the attack passing through. But the
/// freeze is the headline of a *landed* hit, and a block that felt as heavy as
/// one would be telling both players the wrong thing about what just happened.
///
/// Both bodies pay it equally, so it moves no frame-advantage number: on block
/// is still exactly what the frame table prints. See [`crate::moves::Move::hitstop`].
pub fn freeze_on_block() -> u16 {
    oven::scalar(Scalar::FreezeOnBlock) as u16
}

/// How long a fighter holds still when the creature's blow lands on them.
///
/// One number for every move the animal has rather than a column on its table,
/// because what it is for is different: the creature does not freeze -- it is
/// thirteen metres of animal and one fighter being hit does not stop it -- so
/// this is only the victim's half, the moment of being struck before the
/// knockback takes them. It is there so a bite reads as a bite.
pub fn creature_freeze() -> u16 {
    oven::scalar(Scalar::FreezeCreature) as u16
}

/// The other direction: a fighter's blow on a creature freezes both of them
/// when its move's own impact freeze is at least this many frames -- the
/// hammer, the finishers, the heavy cuts -- for that move's length. Lighter
/// blows freeze nothing, so a string of quick cuts keeps its pace. From play:
/// strong hits on a creature did not land like strong hits.
pub fn creature_heavy_from() -> u16 {
    oven::scalar(Scalar::FreezeHeavyOnCreature) as u16
}

/// What a successful parry costs the attacker. Must be long enough that the
/// punish is worth the risk of trying to parry at all.
pub fn parry_stagger() -> u16 {
    oven::scalar(Scalar::ParryStagger) as u16
}

/// Dodge: committed, directional, invulnerable only at the start.
pub fn dodge_frames() -> u16 {
    oven::scalar(Scalar::DodgeFrames) as u16
}
/// Fewer than DODGE_FRAMES, so the tail is punishable. If these were equal,
/// dodge would beat everything and never be punished.
pub fn dodge_iframes() -> u16 {
    oven::scalar(Scalar::DodgeIframes) as u16
}
pub fn dodge_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DodgeSpeed))
}

/// How far a crouch lowers the hurtbox. Currently only matters as a flag, since
/// overheads are decided by move property rather than geometry.
pub fn crouch_height_scale() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CrouchHeightScale))
}

// ---------------------------------------------------------------------------
// Bodies and the arena
// ---------------------------------------------------------------------------

/// How far beside a start mark the third and fourth fighters stand
/// (`arena::Mark::seat`).
pub fn seat_flank() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SeatFlank)).max(Fx::ZERO)
}

pub fn body_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BodyRadius))
}
/// How far the floor may fall away under grounded feet before it is a drop
/// (`arena::relief`, and any step that low).
pub fn step_down() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StepDown)).max(Fx::ZERO)
}

// Ground that breaks (`crate::heave`).

pub fn heave_rise_frames() -> u16 {
    oven::scalar(Scalar::HeaveRise).clamp(0, u16::MAX as i32) as u16
}

pub fn heave_settle_frames() -> u16 {
    oven::scalar(Scalar::HeaveSettle).clamp(0, u16::MAX as i32) as u16
}

pub fn heave_stays() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveStays))
}

pub fn heave_bend() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveBend))
}

pub fn heave_knock() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveKnock))
}

pub fn heave_tilt() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveTilt))
}

pub fn heave_open_after() -> u16 {
    oven::scalar(Scalar::HeaveOpenAfter).clamp(0, u16::MAX as i32) as u16
}

pub fn heave_open_frames() -> u16 {
    oven::scalar(Scalar::HeaveOpenFrames).clamp(0, u16::MAX as i32) as u16
}

pub fn heave_crown_gap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveCrownGap))
}

pub fn heave_door_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveDoorReach))
}

pub fn heave_crown_drop() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveCrownDrop))
}

pub fn heave_door_steepen() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveDoorSteepen))
}

pub fn heave_door_tilt() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveDoorTilt))
}

pub fn heave_door_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveDoorLift))
}

pub fn heave_cross_flat() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveCrossFlat))
}

pub fn heave_cross_ease() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveCrossEase))
}
pub fn heave_throw_brake() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveThrowBrake))
}
pub fn heave_throw_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveThrowShare))
}
pub fn heave_throw_most() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveThrowMost))
}
pub fn heave_hole_wide() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveHoleWide))
}
pub fn heave_hole_deep() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveHoleDeep))
}
pub fn heave_hole_rim() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveHoleRim))
}
pub fn heave_hole_frames() -> u16 {
    oven::scalar(Scalar::HeaveHoleFrames).clamp(1, u16::MAX as i32) as u16
}
/// Half the width of the slot the tail drags out of its hole.
pub fn heave_slot_wide() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveSlotWide))
}
/// How deep the slot's floor is.
pub fn heave_slot_deep() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveSlotDeep))
}
/// How long the slope is that the slot ends in, either end.
pub fn heave_slot_ramp() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveSlotRamp))
}
// Thrown earth and trees that go over (`crate::heave::scenery`).
pub fn heave_clod_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveClodUp))
}
pub fn heave_clod_out() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveClodOut))
}
pub fn heave_clod_back() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveClodBack))
}
pub fn heave_clod_gravity() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveClodGravity))
}
pub fn heave_clod_small() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveClodSmall))
}
pub fn heave_clod_big() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveClodBig))
}
pub fn heave_clod_solid() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveClodSolid))
}
pub fn heave_clod_sink() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveClodSink))
}
pub fn heave_clod_damage() -> i32 {
    oven::scalar(Scalar::HeaveClodDamage)
}
pub fn heave_clod_stun() -> u16 {
    oven::scalar(Scalar::HeaveClodStun).clamp(0, u16::MAX as i32) as u16
}
pub fn heave_clod_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveClodPush))
}
pub fn heave_tree_tilt() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveTreeTilt))
}
pub fn heave_tree_fall() -> u16 {
    oven::scalar(Scalar::HeaveTreeFall).clamp(0, u16::MAX as i32) as u16
}
pub fn heave_tree_damage() -> i32 {
    oven::scalar(Scalar::HeaveTreeDamage)
}
pub fn heave_tree_stun() -> u16 {
    oven::scalar(Scalar::HeaveTreeStun).clamp(0, u16::MAX as i32) as u16
}
pub fn heave_tree_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveTreePush))
}
pub fn heave_log_high() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveLogHigh))
}

/// How much of the quarry's run remains when its back lifts the bowl.
pub fn heave_bowl_lead() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveBowlLead))
}

/// Ground this close to the fault gives way on the frame of impact.
pub fn heave_fault_half() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveFaultHalf))
}

/// Frames per metre beyond the fault on the overhanging bank.
pub fn heave_shelf_delay() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveShelfDelay))
}

/// Frames per metre beyond the fault on the steep bank.
pub fn heave_scarp_delay() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeaveScarpDelay))
}

/// **The step a body walks up**: a box whose top is no further than this
/// above grounded feet is stood on rather than walked into
/// (`arena::Terrain::resolve`). Also what a seam in the land may rise by
/// in a step and still be walked over.
pub fn step_over() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StepOver)).max(Fx::ZERO)
}

/// The steepest ground a body walks up, as rise over run (`valley::land`).
/// The regions' declared reach: the farthest anything acts in one go. Not a
/// rule any move obeys -- a declaration the dev watchdog holds the game to.
/// See `crate::region`.
pub fn region_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RegionReach))
}

/// The regions' declared speed of light, in metres a second.
pub fn region_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RegionSpeed))
}

/// How many frames old a neighbouring region's outcome may be.
pub fn region_delay() -> u32 {
    oven::scalar(Scalar::RegionDelay).max(1) as u32
}

/// How far a region's checksum zone reaches past its hexagon.
pub fn region_overlap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RegionOverlap))
}

/// A region hexagon's circumradius: centre to corner.
pub fn region_size() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RegionSize))
}

/// How many frames behind a simulated neighbour's heartbeat runs.
pub fn region_neighbour_lag() -> u32 {
    oven::scalar(Scalar::RegionNeighbourLag).max(0) as u32
}

/// **The Meadow's near line** (`crate::meadow`): a middle animal is brought
/// into the world when a fighter is nearer than this, in centimetres.
pub fn meadow_near_cm() -> i64 {
    (oven::scalar(Scalar::MeadowNear).max(0) as i64 * 100) >> 16
}

/// **The Meadow's far line**: a body goes back to the Meadow only when every
/// fighter is further than this, in centimetres. Never less than the near
/// line, so the two cannot cross.
pub fn meadow_far_cm() -> i64 {
    ((oven::scalar(Scalar::MeadowFar).max(0) as i64 * 100) >> 16).max(meadow_near_cm())
}

/// How long a body stands at rest, unhurt, before the Meadow may take it
/// back.
pub fn meadow_rest() -> u32 {
    oven::scalar(Scalar::MeadowRest).max(0) as u32
}

/// Frames between one region aggregate and the next (`crate::crowd`).
pub fn crowd_epoch() -> u32 {
    oven::scalar(Scalar::CrowdEpoch).max(1) as u32
}

/// How many frames after its epoch an aggregate is fed to the world: the
/// lookahead that makes every hop free (0018, S1).
pub fn crowd_lookahead() -> u32 {
    oven::scalar(Scalar::CrowdLookahead).max(0) as u32
}

/// The crowd's and the flow's time constant, in frames: at least the
/// lookahead, so a value read late reads as nearly current (0018, S3).
pub fn crowd_tau() -> u32 {
    oven::scalar(Scalar::CrowdTau).max(1) as u32
}

/// The heat's time constant, in frames.
pub fn crowd_heat_tau() -> u32 {
    oven::scalar(Scalar::CrowdHeatTau).max(1) as u32
}

/// How many fighters, by the field, next door before a calm pack takes it as
/// an alarm. Zero: never.
pub fn crowd_hears() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CrowdHears))
}

pub fn terrain_steepest() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TerrainSteepest)).max(Fx::ratio(1, 10))
}

/// How fast a fighter slides down ground too steep to stand on, in metres a
/// second along the ground.
pub fn slide_pace() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SlidePace)).max(Fx::ONE)
}

/// How long a fighter has slid before a jump leaves the bank, in frames: less
/// is a step up a short one that did not hold, and the next hop is off the
/// footing it slid back to.
pub fn slide_jump() -> u8 {
    oven::scalar(Scalar::SlideJump).clamp(1, 60) as u8
}

/// Steeper than this is a cliff: a body falls down it, touching it, and is not
/// sliding.
pub fn terrain_cliff() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TerrainCliff)).max(Fx::ONE)
}

/// How fast anything else slides off ground too steep to stand on, in metres a
/// second.
pub fn terrain_slide() -> Fx {
    let back = slope_slide_back();
    if slope_band().raw() > 0 && back.raw() > 0 {
        return back;
    }
    Fx::from_raw(oven::scalar(Scalar::TerrainSlide)).max(Fx::ZERO)
}

/// **How many frames a press of space is good for**: pressed this soon
/// before the feet arrive, she jumps on landing. A space held longer than
/// this lands and stays landed. See `state::jump_pressed`.
pub fn jump_buffer() -> u32 {
    oven::scalar(Scalar::JumpBuffer).clamp(0, 30) as u32
}

/// **The least speed the walk keys alone carry a body to in the air**, in
/// metres a second, whatever its class's own steering (2026-11-03, from
/// play: popped straight up, the Elementalist could drift a metre a second
/// at most and could not steer her own landing). Only how far the keys can
/// take her is raised: how fast they turn her round stays the class's own
/// (`air_accel` times its steering), which is what the courses' turn-arounds
/// are sized against. See `state::air_accelerate`.
pub fn air_drift_floor() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirDriftFloor)).max(Fx::ZERO)
}

/// How fast an updraft carries a body up.
pub fn vent_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::VentRise)).max(Fx::ZERO)
}

/// **What an updraft's column takes off a body's flat speed**, as a share a
/// second: a body flown in keeps a little of its momentum, not all of it.
pub fn vent_drag() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::VentDrag)).max(Fx::ZERO)
}

/// **How hard an updraft draws a body to its middle**, in metres a second
/// each second at the column's rim and less nearer in. Gentle next to air
/// control, so the walk still takes a body out when it means to go.
pub fn vent_pull() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::VentPull)).max(Fx::ZERO)
}

/// How fast the falling water of a waterfall pushes a body in it down
/// (`arena::waterfall`).
pub fn falls_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FallsPush)).max(Fx::ZERO)
}
pub fn body_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BodyHeight))
}

/// How high above the feet an ability comes out of.
///
/// **The single point the whole aiming scheme is hung on.** It is where a
/// skillshot starts, it is what the range sphere is centred on, and it is the
/// point the camera orbits -- so the line the crosshair draws in space and the
/// line the ability travels are the same line. Move it and all three move
/// together, which is the only way they can stay honest.
///
/// Chest height on a fighter who is `body_height` tall: hands, not eyes. Eye
/// height would put the origin where the camera is and read as a first-person
/// shot fired from a third-person body.
pub fn cast_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CastHeight))
}

/// How far to one side of the centre line a hand is.
///
/// One number for the whole roster, like the body radius, and for the same
/// reason: the simulation does not know how broad any particular fighter's
/// shoulders are drawn -- that is a build in `view::skeleton` -- and a hit
/// volume that changed size with the model would make the same move a different
/// move on six characters.
///
/// It matters for exactly one thing, and it is worth being precise about which:
/// **where a one-armed move leaves from.** See `crate::aim::hand_origin`. A
/// punch that came out of the sternum would put the Dual mage's dark and light
/// autos in the same place, and which of the two just landed is the whole of
/// how her meter is steered.
pub fn hand_offset() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HandOffset))
}

// ---------------------------------------------------------------------------
// Match
// ---------------------------------------------------------------------------

/// Target time to kill in versus is about 60 seconds. With the damage numbers
/// in `moves.rs` that is roughly six committed hits or seventeen pokes --
/// untested against a real match.
pub fn max_health() -> i32 {
    oven::scalar(Scalar::MaxHealth)
}

/// Pause after a knockout before the next round starts.
pub fn round_over_frames() -> u16 {
    oven::scalar(Scalar::RoundOverFrames) as u16
}

/// How long the pick before a versus round lasts, at most: the classes are
/// chosen in it and locked for the round (`state::Phase::Picking`).
pub fn class_pick() -> u16 {
    oven::scalar(Scalar::ClassPick).clamp(0, u16::MAX as i32) as u16
}

/// **King of the Hill** (`crate::versus`): how long the point is locked at
/// a round's start.
pub fn hill_unlock() -> u16 {
    oven::scalar(Scalar::HillUnlock).max(0) as u16
}

/// How long one fighter standing alone on the point takes to capture it.
pub fn hill_capture() -> u16 {
    oven::scalar(Scalar::HillCapture).max(1) as u16
}

/// How much faster a second fighter of the same side makes a capture, in
/// hundredths of one fighter's rate.
pub fn hill_second() -> u16 {
    oven::scalar(Scalar::HillSecond).max(0) as u16
}

/// How fast a capture drains while nobody stands on the point, in
/// hundredths of one fighter's rate.
pub fn hill_decay() -> u16 {
    oven::scalar(Scalar::HillDecay).max(0) as u16
}

/// How long each side must hold the point to win.
pub fn hill_clock() -> u16 {
    oven::scalar(Scalar::HillClock).clamp(1, u16::MAX as i32) as u16
}

/// How long a fighter knocked out on the hill waits to stand back up.
pub fn hill_respawn() -> u16 {
    oven::scalar(Scalar::HillRespawn).max(0) as u16
}

/// How long the middle point of a five-point map is locked at the start.
pub fn front_unlock() -> u16 {
    oven::scalar(Scalar::FrontUnlock).max(0) as u16
}

/// The longest a round on a five-point map runs.
pub fn front_clock() -> u32 {
    oven::scalar(Scalar::FrontClock).max(1) as u32
}

/// How much of the clock a capture on a five-point map gives back.
pub fn front_bonus() -> u32 {
    oven::scalar(Scalar::FrontBonus).max(0) as u32
}

/// How high over the point's surface a body's feet still count as on it:
/// the column of air a hop stays inside (`versus::Hill`).
pub fn hill_column() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HillColumn)).max(Fx::ZERO)
}

/// Reaction time at 60 Hz, used by the feel tests to reason about what is and
/// is not reactable. Roughly 250 ms, which is the usual figure for a simple
/// visual reaction.
pub const HUMAN_REACTION_FRAMES: u16 = 15;

/// **Half the width of what the camera shows**, in turns: a little over fifty
/// degrees either side, a 16:9 screen at the default field of view, taken as
/// a cone round the look. What "on the screen" means wherever the rules ask
/// it of a fighter's view -- a pack's bite begun off it is answered only by
/// its marker (`pack::watch`) -- and what the fight report's hidden commits
/// count against. Not a feel number: it is what the renderer shows.
pub const SCREEN_HALF_VIEW: Fx = Fx::from_raw(9100);

/// The airdodge: shorter and slower than the grounded one.
///
/// Shorter because you are already committed by being in the air -- the jump
/// was the commitment, and stacking a long vulnerable tail on top of it would
/// make any anti-air a guaranteed kill. Slower because a horizontal burst at
/// ground-dodge speed, from a standing jump, crosses more of the arena than a
/// dodge should.
pub fn air_dodge_frames() -> u16 {
    oven::scalar(Scalar::AirDodgeFrames) as u16
}
pub fn air_dodge_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirDodgeSpeed))
}

/// Percent of walking speed kept while throwing a fast poke.
///
/// Pokes are the neutral tool and get thrown constantly. Rooting you for every
/// one made neutral sticky and read as the game snatching the controls away --
/// reported as jarring, and it was. Slowing you keeps the cost without the
/// lurch: you still cannot close or escape at full speed while swinging.
///
/// Sits between the crouch walk and the free walk, so "slowed by swinging" is a
/// speed the player already has a feel for.
pub fn poke_mobility() -> u8 {
    oven::scalar(Scalar::PokeMobility) as u8
}

/// Percent of walking speed kept while throwing a committed move.
///
/// **Nothing roots any more.** Committed moves used to set this to zero, which
/// is what commitment used to mean: you stopped, and the stick did nothing
/// until the move was over. It read as jarring for exactly the reason the poke
/// did -- a character who ignores the input is the game taking the controls
/// away -- and the answer is the same one, further down. A crawl.
///
/// Below the guard walk, which is the slowest thing you can otherwise choose to
/// do, so a committed move is still the most your feet ever cost you. What
/// commitment means now is the other half of it: you cannot jump, dodge, guard
/// or throw anything else until the move is finished, and that was always the
/// part doing the work. See `docs/design/controls.md`.
pub fn committed_mobility() -> u8 {
    oven::scalar(Scalar::CommittedMobility) as u8
}

/// How much horizontal speed survives each frame of a move that hinders you.
///
/// A move takes your feet away in proportion to how much it commits you, but
/// *arriving* at the hindered speed is a ramp rather than an assignment. The
/// snap from a full walk to nothing in a single frame was the jarring half of
/// the old dead stop, and dropping straight to a crawl instead would have put
/// the same lurch back with a different number at the bottom of it. Over about
/// four frames this bleeds down to whatever the move allows.
///
/// It is also what stops you dead when you let the stick go mid-move: the floor
/// of the ramp is the move's own speed while you are steering, and zero when
/// you are not.
pub fn hindrance_decay() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HindranceDecay))
}

/// How much vertical speed survives each frame of an aerial's hang.
///
/// The first version deleted it outright, which read as the game snatching the
/// jump away mid-rise. Slowing the momentum instead keeps the extra control
/// over jump height that attacking gives you, without the lurch: you feel the
/// rise bleed off rather than stop.
pub fn air_stall_damp() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirStallDamp))
}

/// A small shove in the direction you are holding, when a poke is thrown in the
/// air.
///
/// The basic attack is the one you throw constantly, so this is what makes
/// attacking part of air movement rather than a pause in it -- the hang gives
/// it float, the shove gives it punch. Clamped by the air speed cap like any
/// other air movement, so it cannot be chained into crossing the arena.
pub fn air_attack_boost() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirAttackBoost))
}

// ---------------------------------------------------------------------------
// The Blood mage's movement, both of it behind a flag
// ---------------------------------------------------------------------------
//
// **This class has no movement at all and cannot stay that way.** Everything
// else in the roster has one thing it does with the ground: the Reaver crosses
// to her shadow, the Elementalist rides a structure up, the Champion vaults,
// the Dual mage floats, the Bulwark leaps to its shield. The Blood mage walks.
// In a game where jumping was just cut back specifically so that the class
// techniques matter more, walking is not a position to be in.
//
// Two answers are built, both off a flag, because which one is the class is a
// question for somebody playing it rather than for this file:
//
//   * **The Grasp haul.** Four arms that converge on a wall or on the creature
//     rather than on a person pull *her* instead, which is a grappling hook
//     made out of an ability she already has. It is the one with a thematic
//     tie -- the arms are already a thing that closes distance, and this is
//     the same sentence with the subject swapped -- and it costs her a whiffed
//     Grasp's worth of health to use as movement.
//   * **The blink dodge.** Her dodge covers a long flat distance at once
//     instead of a short one over twenty-two frames. Honest about what it is:
//     there is no thematic tie, and it leans entirely on the animation to make
//     it feel like it belongs.
//
// The combinations are the point. Both on is a very mobile Blood mage and
// probably too much; neither is where she is today.

/// Does a Grasp that catches nothing but scenery pull her to it?
pub fn grasp_hauls() -> bool {
    oven::scalar(Scalar::GraspHauls) != 0
}

/// How fast the haul reels her in.
///
/// Constant while it runs, like the Reaver's dash and for the same reason: the
/// distance is whatever the Grasp's own reach and hold chose, so a decaying
/// pull would cover a distance that depends on how the decay happens to be
/// tuned rather than on the thing the player aimed.
///
/// Constant *speed* rather than constant time, which is the opposite of the
/// blink below and right for the opposite reason: you are being reeled in on a
/// rope, so a short pull is quick and a long one is a journey. That difference
/// is the whole of why `Player::haul_speed` is a field and not a knob.
pub fn grasp_haul_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GraspHaulSpeed))
}

/// Is her dodge a blink?
pub fn dodge_blinks() -> bool {
    oven::scalar(Scalar::DodgeBlinks) != 0
}

/// How far the blink goes.
///
/// Longer than a dodge covers, which is the whole of the idea -- an ordinary
/// dodge is `dodge_speed` decaying over `dodge_frames` and lands a little over
/// four metres away. **Flat**, and deliberately: what this class is missing is
/// ground, not height, and a blink that also went up would be a second jump on
/// the one class that has not earned one.
pub fn blink_range() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BlinkRange))
}

/// How many frames the blink takes to cross that distance.
///
/// Not zero. A teleport that resolves inside one frame cannot be read by the
/// person opposite -- she is simply somewhere else -- and it cannot be drawn
/// either, which on the answer with no thematic tie is the only thing it has
/// going for it. A handful of frames is a smear rather than a cut, and it
/// still lands well inside the dodge's own invulnerability.
pub fn blink_frames() -> u16 {
    oven::scalar(Scalar::BlinkFrames).max(1) as u16
}

/// How much faster the Dual mage moves once she is deep or ascended.
///
/// The one thing on this class that depth moves which is **not** a force.
/// Everything else on the curve is how hard she hits and how big it is; this is
/// how fast she gets there, and it is a step rather than a curve because it is
/// answering a yes-or-no question -- are her feet on the floor -- rather than a
/// how-much one. See `state::floating`.
pub fn float_move_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FloatMoveSpeed))
}

/// What each successive aerial hang in one airtime is worth.
///
/// **The air gives you less each time you ask.** A hang costs nothing but the
/// move that carries it, and the repeat lockout only stops one move being
/// thrown twice -- so a class with two interchangeable pokes can alternate them
/// and simply not come down. The Dual mage is that class by construction: her
/// two autos are the same punch mirrored, and they are how she steers her
/// meter, so she throws them alternately as a matter of course.
///
/// Compounding rather than a hard cap, because a cap has an edge somebody finds
/// and plays against, and this has none: the sum of every hang an airtime can
/// contain is `first / (1 - this)`, which is bounded however long you stay up.
/// Reset on landing, like the airdodge.
pub fn air_stall_falloff() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirStallFalloff))
}

/// What gravity is multiplied by while sliding down a wall.
///
/// **Plainly slower than a fall, never a ledge.** The slide is a partial
/// recovery -- reaching a wall buys some control back and the fall rule's
/// footing (`state::cling_to_the_wall`) -- so it has to be felt, and since
/// 2026-10-20 it is felt hard (the owner: "slower slide speed"): a third of
/// gravity and a fifth of the fall cap, a slide of a few metres a second.
/// It still never stops, so a wall is a place to choose a jump from, not a
/// place to wait. Gravity and the cap are both scaled because a short fall
/// never reaches the cap, and a slide that only changed the cap would do
/// nothing on one.
pub fn wall_slide_gravity() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallSlideGravity))
}

/// What the fall cap is multiplied by while sliding down a wall.
pub fn wall_slide_fall() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallSlideFall))
}

/// **How fast a slide goes down a wall**, at its cap, in metres a second and
/// positive: the universal fall cap times [`wall_slide_fall`]. What the
/// drawn slide, its dust and its scrape count as going at full pace, so a
/// slide tuned slower or faster is drawn and heard at its own pace.
pub fn wall_slide_speed() -> Fx {
    fall_cap().mul(wall_slide_fall()).abs()
}

/// How fast a slide holds a body into the wall it is on.
///
/// The resolve only reports a wall it had to push a body out of, and a body
/// against a wall has had its speed into it taken off -- so with nothing
/// holding it there, a slide would last one frame. Steering away from the
/// wall is how a slide is left, so this is kept small: any push away beats it.
pub fn wall_stick() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallStick))
}

/// A wall jump's rise, as a share of the class's takeoff speed.
///
/// A fresh vertical speed rather than an addition, like the Dual mage's
/// second jump, so it works on the way down -- which is when you are on a
/// wall. No sustain: the height is the wall's to give, not the button's.
pub fn wall_jump_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallJumpRise))
}

/// How fast a wall jump pushes a body away from the wall, in metres a second.
pub fn wall_jump_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallJumpPush))
}

/// **How many frames after a wall jump the stick is not heard back into
/// the wall** (2026-11-04): the part of the air steering that points into the
/// face just kicked off is dropped, so a player still holding into the wall
/// from the slide is carried off it by the push rather than steered straight
/// back on (`state::off_the_kicked_wall`). Along it and away steer as ever.
pub fn wall_jump_lock() -> u8 {
    oven::scalar(Scalar::WallJumpLock).clamp(0, 200) as u8
}

/// How many frames after leaving a wall a jump is still off it.
pub fn wall_jump_grace() -> u8 {
    oven::scalar(Scalar::WallJumpGrace).clamp(0, 200) as u8
}

/// Two walls are the same wall when they face within this of each other
/// (the cosine of the angle between them) ...
pub fn wall_same_turn() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallSameTurn))
}

/// ... and their faces are no further apart than this, in metres.
///
/// A face, not a box: a long wall built from several boxes is one wall, and
/// two boxes' faces in one line are one face to a body sliding along them.
pub fn wall_same_gap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallSameGap))
}

/// **How far below the last jump off a wall the next one off it may be.**
///
/// The wall jump just taken off a face is not offered off that face again
/// until the body is this much lower than where it jumped. That is what
/// stops jump, strafe back, jump again being a ladder: every jump off the
/// same wall leaves from at least this much below the last, so the climb
/// runs downhill however it is played. Any height above zero bounds it; the
/// size is how much a return trip costs. A different wall is not held to it.
pub fn wall_jump_drop() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallJumpDrop)).max(Fx::ZERO)
}

/// **The three envelopes a wall is pushed in**: the cosine of the half-angle
/// round straight into a wall, and round straight out of it, inside which the
/// stick counts as into it or away from it. Between the two it is along the
/// wall. Measured on the stick as it would walk you on the floor, by the
/// camera -- what "toward the wall" means to the player. At 45 degrees the
/// three are a quarter, a quarter and a half of the circle.
pub fn wall_cone() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallCone))
}

/// How many frames a wall slide holds whichever it last became, on or off,
/// before the stick can change it again.
///
/// **A debounce, because the two answers meet at a line.** Without it a
/// stick that wobbles across the edge of the "into" envelope -- or a body
/// pushed off a wall by leaving it, and steered back by the same hand --
/// would start and end a slide on alternate frames, each start resetting the
/// fall's height and each end freeing the air control, which is a fall
/// cancelled by wiggling.
pub fn wall_slide_flip() -> u8 {
    oven::scalar(Scalar::WallSlideFlip).clamp(0, 200) as u8
}

/// How fast the stick steers a wall slide along the wall: a little, not a
/// walk. Into the wall does nothing more than hold it there.
pub fn wall_slide_steer() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallSlideSteer))
}

/// How much of the gap between the slide's speed along the wall and what the
/// stick asks for is closed each frame, when the slide is short of it or
/// going the other way: a turn round on a wall is gradual (2026-11-04).
pub fn wall_slide_grip() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallSlideGrip))
}

/// **What a slide keeps of its speed along the wall beyond what the stick
/// asks, a frame** (2026-11-04): with the stick into the wall or let go, of
/// all of it, so a run onto a wall bleeds toward nothing within a second
/// (`state::hold_to_the_wall`). From 2026-10-20 to then it was 0.99, and the
/// run was all but kept.
pub fn wall_slide_keep() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallSlideKeep))
}

/// **How much of a fall faster than the slide's cap the wall takes off, a
/// frame** (2026-10-20). A body arriving at a wall at full fall speed is
/// caught by it over a few frames rather than snapped to the slide's speed
/// in one, or left to fall past at the old one: the grab is the first thing
/// that says "you are on the wall".
pub fn wall_slide_catch() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallSlideCatch))
}

/// **How fast a wall jump carries the body along the wall the way the stick
/// points**, at least, in metres a second (2026-10-20).
///
/// Scaled by how much of the stick is along the wall: straight away from it
/// carries nothing, along it the whole of this, between the two its share.
/// Speed already going that way faster is kept. So the jump goes where the
/// stick says, out and forward, rather than straight out of the face.
pub fn wall_jump_carry() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallJumpCarry))
}

/// **How many frames a press of jump in the air is kept for a wall**
/// (2026-10-20): pressed this soon before the body reaches one, it is a wall
/// jump the frame the wall is there. With the grace after
/// ([`wall_jump_grace`]) the press has a window round the touch both ways.
/// A press the air spent on something else -- the Dual mage's wing beat --
/// is not kept.
pub fn wall_jump_buffer() -> u8 {
    oven::scalar(Scalar::WallJumpBuffer).clamp(0, 200) as u8
}

/// **How much of the body's height a face has to cover to be a wall**, in
/// metres (2026-10-20, from play: the slide was drawn "on very thin
/// platforms where I wouldn't be able to slide at all"). The side of a slab
/// a body brushes in the air stops it as it always did, but it is not slid
/// on, jumped off or drawn as a wall unless the face behind the body is at
/// least this tall, counted over the body from the feet to the head
/// (`Terrain::wall_face`). So the slide also ends as the feet pass the
/// bottom of a wall, with the rest of the face too short to hold a body.
pub fn wall_face_high() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallFaceHigh))
}

/// **How wide a face has to be to be a wall**, across the body, in metres
/// (2026-10-20): the face is measured at the body's middle and half this
/// either side along it, and the shortest of the three is what counts. A
/// post, or the end of a narrow stone, is not slid on.
pub fn wall_face_wide() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallFaceWide))
}

/// **How fast a body may be moving away from an edge and still catch it**,
/// in metres a second, out of the face. Moving toward it is never too fast.
/// Faster away is a body that meant to go -- a run off the edge, a dodge -- or
/// was sent.
pub fn ledge_away() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LedgeAway))
}

/// Frames from the catch before a stick held into the wall through it climbs.
///
/// **Into the wall means two things on a ledge**: catch it, and climb it. A
/// player who pushed toward the edge to catch it may want to hang, so a push
/// held through the catch waits this long; one let go and pressed in again
/// is a decision, and climbs at once.
pub fn ledge_hold_on() -> u8 {
    oven::scalar(Scalar::LedgeHoldOn).clamp(0, 250) as u8
}

/// Frames pressed into a wall that cannot be climbed -- no room on its top
/// and no roof over it -- before the hold lets go (`state::hang_on`).
pub fn ledge_nowhere() -> u8 {
    oven::scalar(Scalar::LedgeNowhere).clamp(0, 250) as u8
}

/// Where a hold's edge goes no further, how far off the wall the stick may
/// point (its part along the face's normal) and still climb
/// (`state::hang_on`).
pub fn ledge_end_lean() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LedgeEndLean))
}

/// A falling body catches a ledge whose top is between this ...
pub fn ledge_reach_low() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LedgeReachLow))
}

/// ... and this far over its feet: about the shoulder to the reach of the
/// arms stretched overhead.
/// Wide enough that a fall at terminal velocity cannot step over the band in
/// one frame.
pub fn ledge_reach_high() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LedgeReachHigh))
}

/// How far past the body's radius an edge can be and still be caught: the
/// near miss forgiven.
pub fn ledge_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LedgeReach))
}

/// How far out past a sheer face's hang the rock under a rim may hold the
/// body, and she reaches in to it (`arena::Terrain::ledge_near`).
pub fn ledge_lean() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LedgeLean)).max(Fx::ZERO)
}

/// How far inside a rim that hangs over it the body's middle may be and still
/// take hold of it.
pub fn ledge_under() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LedgeUnder)).max(Fx::ZERO)
}

/// How far under the top a hanging body's feet are.
pub fn ledge_depth() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LedgeDepth))
}

/// Frames a catch takes to settle the body into the hang. Walking off, the
/// body drops a hang's depth to get there, and drawn in one frame that is a
/// pop.
pub fn ledge_catch() -> u8 {
    oven::scalar(Scalar::LedgeCatch).clamp(1, 250) as u8
}

/// **Frames the climb up takes**, all of them unable to act and open to
/// being hit -- a hit lets go of the ledge.
///
/// **Slow on purpose.** The ledge is the forgiving way up, and a jump that
/// lands is the quick one: a climb that cost less than a missed jump's retry
/// would make catching the ledge the way to play.
pub fn ledge_climb() -> u8 {
    oven::scalar(Scalar::LedgeClimb).clamp(1, 250) as u8
}

/// The share of the climb spent pulling up to the top; the rest is getting
/// over it onto the top.
pub fn ledge_climb_rise() -> Fx {
    Fx::ratio(oven::scalar(Scalar::LedgeClimbRise).clamp(0, 100), 100)
}

/// How fast a hanging body moves hand over hand along its edge.
pub fn ledge_shuffle() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LedgeShuffle))
}

/// How fast letting go of a ledge pushes a body off its face.
///
/// **Letting go is quick.** No frames are spent on it: a body that lets go
/// is falling, and free to act, on the next frame -- the opposite trade to
/// the climb.
pub fn ledge_let_go() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LedgeLetGo))
}

/// Frames after letting go of a ledge before any ledge catches again, so
/// letting go is not caught by the ledge just let go of.
pub fn ledge_regrab() -> u8 {
    oven::scalar(Scalar::LedgeRegrab).clamp(0, 250) as u8
}

/// Fraction of your upward speed kept when you let go of jump while rising.
///
/// The sustain alone cannot give a short hop worth having. Holding reduces
/// gravity, so the only thing separating a tap from a hold is that multiplier —
/// which means the short hop is *exactly* that fraction of the full one, and a
/// sustain gentle enough to feel good leaves the floor at about two thirds of
/// the ceiling. A platform fighter wants a quarter or less.
///
/// Cutting the velocity on release is the knob that lowers the floor without
/// touching the ceiling: the full hop never releases while rising, so it is
/// untouched, and the short hop scales with the *square* of this because apex
/// goes as velocity squared.
///
/// Trimmed to 0.52 on 2026-09-17 to hold the short hop at a quarter of the full
/// one after the sustain was shortened. A stiffer sustain takes more off the
/// full hop than off the tap, so without this the two would have drifted back
/// toward each other.
pub fn jump_release_cut() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::JumpReleaseCut))
}

// ---------------------------------------------------------------------------
// Persistent effects
// ---------------------------------------------------------------------------

/// How often a field effect damages. The number in the move table is per tick,
/// not per frame -- a field hitting every frame would do sixty times its listed
/// damage a second.
pub fn effect_tick_frames() -> u16 {
    oven::scalar(Scalar::EffectTickFrames) as u16
}

/// The fire pillar grows. It starts narrow and short, and the two halves grow
/// differently: the base spreads *out* and the column reaches *up*, so the
/// threat to someone on the ground and the threat to someone jumping over
/// arrive on different schedules.
pub fn pillar_base_radius_start() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PillarBaseRadiusStart))
}
pub fn pillar_base_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PillarBaseRadius))
}
pub fn pillar_base_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PillarBaseHeight))
}
pub fn pillar_radius_start() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PillarRadiusStart))
}
pub fn pillar_column_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PillarColumnRadius))
}
pub fn pillar_height_start() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PillarHeightStart))
}
pub fn pillar_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PillarHeight))
}
pub fn pillar_life() -> u16 {
    oven::scalar(Scalar::PillarLife) as u16
}

/// Movement multiplier for anything a Black spike caught, on bare floor or
/// in an eruption. The slow is what makes leaving cost time.
pub fn spike_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpikeSlow))
}

/// Frames a structure takes to climb out of the ground.
///
/// It was described here as cosmetic -- it is earth, so it comes up through the
/// floor rather than appearing in the air -- and that stopped being true when a
/// stone became a solid you can stand on. **How long the rise takes is how fast
/// the eruption is**, because the burst at the end of the curve is a real
/// surface speed that a rider keeps ([`stone_lift`]), and it is therefore the
/// knob that decides how high a structure jump goes.
///
/// **Left at 14, and that is a decision rather than an oversight.** It was
/// moved to 16 and then 17 on 2026-09-17 to bring the structure jumps down, and
/// put back the next day.
///
/// The chain a structure jump is made of turns out to be a **resonance**
/// between how fast she rises and how fast the stone grows: the eruption has to
/// outrun her by just enough to catch her feet again, and how many takeoffs
/// each technique gets out of one stone therefore moves around under tuning --
/// and moves *non-monotonically*. Raising her jump can cost the single a link,
/// because she outruns the stone that was going to catch her. Three frames on
/// this knob roughly halved the double while the single barely noticed.
///
/// A knob with that shape is not one to turn on a calculation. If the structure
/// jumps need to come down again, somebody has to play each setting rather than
/// solve for a target. See `docs/design/feel-log.md`.
pub fn structure_rise() -> u16 {
    oven::scalar(Scalar::StructureRise) as u16
}

/// How wide a structure stands. Visual size and, later, what a fire pillar
/// detonates -- structures have no clock, so there is no lifetime beside it.
pub fn structure_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StructureRadius))
}

/// How long a slow lingers after leaving the field that applied it. Without a
/// tail the slow flickers on the boundary.
pub fn slow_frames() -> u16 {
    oven::scalar(Scalar::SlowFrames) as u16
}

/// Damage a fire pillar deals each tick to anyone inside either of its volumes.
pub fn pillar_damage() -> i32 {
    oven::scalar(Scalar::PillarDamage)
}

// ---------------------------------------------------------------------------
// Class furniture
// ---------------------------------------------------------------------------
//
// Numbers that used to be `const` in the middle of the code that used them.
// They are as much "how this class feels" as any frame count, and being out of
// the Oven's reach meant they could only be changed by a recompile -- and, in
// the body's case, could silently disagree with the knob meant to control them.

/// How fast the Bulwark's shield travels.
pub fn shield_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShieldSpeed))
}

/// How far it goes before planting.
pub fn shield_range() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShieldRange))
}

pub fn shield_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShieldRadius))
}

pub fn shield_damage() -> i32 {
    oven::scalar(Scalar::ShieldDamage)
}

pub fn shield_hitstun() -> u16 {
    oven::scalar(Scalar::ShieldHitstun) as u16
}

pub fn shield_blockstun() -> u16 {
    oven::scalar(Scalar::ShieldBlockstun) as u16
}

pub fn shield_knockback() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShieldKnockback))
}

/// Horizontal speed of the leap to a shield in flight -- the Bulwark's approach.
pub fn leap_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeapSpeed))
}

pub fn leap_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeapRise))
}

/// The most weight the shield holds, in health: what it can be holding at once.
/// A guess at a little over two committed blows, so a Bulwark who has blocked a
/// string is visibly full and one who blocked a poke is visibly not.
pub fn weight_cap() -> Fx {
    Fx::from_int(oven::scalar(Scalar::WeightCap))
}

/// How long a full shield takes to empty with nothing landing on it. A clock
/// rather than a rate, so the knob reads the way the play script asks the
/// question: ten seconds and the exchange is over.
pub fn weight_drain_frames() -> i32 {
    oven::scalar(Scalar::WeightDrain)
}

/// A parried blow's deposit, as a multiple of its damage. The four-frame read
/// already pays a stagger; this is how much more it pays. Open -- see
/// `bulwark-v2.md`.
pub fn parry_load() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ParryLoad))
}

/// What each unit of weight adds to Slam's damage. Half, so a full shield's
/// slam gives back half of what it took on top of the blow itself -- enough to
/// be the class's big hit without being a round.
pub fn slam_weight_damage() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SlamWeightDamage))
}

/// How much wider Slam's shake is from a full shield, in metres; a part-full
/// one adds its share.
pub fn slam_weight_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SlamWeightRadius))
}

/// What Slam adds per metre per second the Bulwark was falling when it came
/// down -- the scaling the kit sketched, so a slam out of a leap is worth more
/// than one thrown standing. The Champion's spike charges the same way.
pub fn slam_fall_damage() -> i32 {
    oven::scalar(Scalar::SlamFallDamage)
}

/// How full the shield must be for Slam's shake to stagger, as a share of the
/// cap.
pub fn slam_stagger_share() -> Fx {
    Fx::ratio(oven::scalar(Scalar::SlamStaggerShare), 100)
}

/// The stagger a full slam's shake leaves on whoever it catches unguarded.
pub fn slam_full_stagger() -> u16 {
    oven::scalar(Scalar::SlamStaggerFrames) as u16
}

/// A full shield's flight speed, as a share of an empty one's: a loaded throw
/// is a boulder, and a boulder is slower to arrive and easier to read.
pub fn throw_speed_full() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrowSpeedFull))
}

/// What each unit of weight adds to the thrown shield's damage.
pub fn throw_weight_damage() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrowWeightDamage))
}

/// How full a thrown shield must be to knock down what it hits, as a share of
/// the cap.
pub fn knockdown_share() -> Fx {
    Fx::ratio(oven::scalar(Scalar::KnockdownShare), 100)
}

/// How long a loaded throw leaves its victim on the floor.
pub fn knockdown_frames() -> u16 {
    oven::scalar(Scalar::KnockdownFrames) as u16
}

/// The planted shield's size as a wall, empty and full, as multiples of the
/// Elementalist's stone. Between the two by how full it landed.
pub fn wall_size_empty() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallSizeEmpty))
}

pub fn wall_size_full() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WallSizeFull))
}

/// Blocked knockback at a full shield, as a share of it empty. The more it has
/// taken, the less it moves -- the pushback resistance `defense.md` promised.
pub fn heavy_pushback() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeavyPushback))
}

/// How far behind her the attending shadow stands.
///
/// Presentation with teeth: the shadow copies her swings, so where it stands is
/// where its copy lands. Behind her rather than on her, so the two bodies can
/// be told apart at a glance -- which is the whole reason the number exists.
pub fn shadow_trail() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowTrail))
}

/// How much of the gap the attending shadow closes each frame.
///
/// An ease rather than a hard follow, so it swings out behind her when she
/// turns and drifts back in when she stops. One is welded to her back.
pub fn shadow_follow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowFollow))
}

/// How many frames after her the shadow throws the same move.
pub fn shadow_lag() -> u16 {
    oven::scalar(Scalar::ShadowLag).max(0) as u16
}

/// What the shadow's copy of a move deals, as a share of hers.
pub fn shadow_echo() -> Fx {
    Fx::ratio(oven::scalar(Scalar::ShadowEcho), 100)
}

/// Frames the shadow spends flying out to where it was sent.
pub fn shadow_send_frames() -> u16 {
    oven::scalar(Scalar::ShadowSendFrames).max(1) as u16
}

/// How fast the shadow comes home when it is recalled.
pub fn shadow_home_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowHomeSpeed))
}

/// How much speed the recall leaves whoever it runs through.
pub fn shadow_recall_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowRecallSlow))
}

/// How near the crosshair has to be to the shadow for a forward dodge to become
/// a dash to it.
///
/// A radius around the shadow, in metres, tested against the crosshair's own
/// ray -- see `aim::pointing_at`. Generous on purpose: the dodge is the
/// class's movement and it must not be lost to a pixel.
pub fn shadow_lock_cone() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowLockCone))
}

/// How long a right click stays live, waiting for a frame she can spend it on.
///
/// Counted in frames **including the press itself**, so 1 means no memory at
/// all -- the press is read on the frame it happens or not at all, which is how
/// every other button in the game works.
///
/// It exists because the shadow is the one input in the kit that is not an
/// attack. An attack eaten by another move's frames is the game telling you
/// that you were busy, and that is correct. The shadow is the class's *escape*
/// -- from where she is standing and from what she has committed to -- and an
/// escape that only answers on one frame in twenty is not an escape, it is a
/// timing test with the mechanic behind it.
///
/// **Send shadow cuts a recovery short on its own** (see
/// `state::queue_the_shadow`), so the only frames left for this number to
/// cover are the startup and active ones of whatever she is already throwing.
/// That is what sets it, and it is measured rather than guessed: the longest
/// of those is Executioner's sixteen and four, which puts the first
/// cancellable frame twenty-two frames after the move began. Twenty-four
/// carries a press thrown alongside it, with a frame to spare.
///
/// Anything shorter breaks a chain the kit is named for. Twelve was tried
/// first, derived from Slash on the grounds that Slash is the move she throws
/// most -- and it silently dropped `Q` then right click, the lotus drag that
/// the kit document calls the class's biggest turn, because the Guillotine
/// takes sixteen frames to become cancellable. Deriving a buffer from the
/// *commonest* input rather than the *longest wait* is how you get a number
/// that works everywhere except the combo.
///
/// Being hit clears it outright, so the memory never survives a change of
/// situation -- see `shadow::queue_order`. That is what lets it be this long
/// without the shadow ever flying out on a press the player had given up on,
/// which would be worse than dropping one: where the shadow stands is the
/// whole class.
pub fn shadow_buffer() -> u16 {
    oven::scalar(Scalar::ShadowBuffer).max(1) as u16
}

/// How long the carry lasts: the window a dash's arrival opens, in which a jump
/// takes the speed she crossed at up with her.
///
/// **A timing rather than a distance.** What is left of the dodge when she
/// arrives is already a window of exactly this kind -- she is still sliding,
/// and the slide decays -- but its length is however much of the dodge the
/// crossing did not spend, which is a function of how far away she left the
/// shadow. At the end of a long dash that is about a frame, and a tech nobody
/// can hit at the range the class is built around is a tech that does not
/// exist. So arriving tops the dodge up to at least this many frames, and the
/// window is the same length however far she came.
///
/// It never *shortens* one: a short dash keeps the whole vulnerable tail it
/// has always had, and only the first frames of that tail are the window.
pub fn shadow_carry() -> u16 {
    oven::scalar(Scalar::ShadowCarry).max(0) as u16
}

/// How many frames the crosshair shows that a send was refused.
pub fn shadow_refused_show() -> u8 {
    oven::scalar(Scalar::ShadowRefusedShow).clamp(1, 255) as u8
}

/// How many frames before the dash arrives a jump press is kept for the dash
/// jump. The dash is a dodge and a dodge is not actionable, so without this a
/// press a frame early fell on the floor and the dash jump read as badly
/// buffered.
pub fn dash_jump_buffer() -> i32 {
    oven::scalar(Scalar::DashJumpBuffer).max(0)
}

// ---------------------------------------------------------------------------
// The Reaver's v2: the shadow aims and keeps a tally, and her hits cash it
// ---------------------------------------------------------------------------
//
// First values, 2026-09-23, all guesses from `docs/design/shadow-reaver-v2.md`
// and none of them played. The feel log is where they get argued about.

/// How far past the copied move's reach the shadow, out on the field, will
/// still turn to a body. Half a metre: enough that a target stepping out of
/// reach during the wind-up is still followed, not so much that a copy turns to
/// somebody it plainly cannot touch.
pub fn shadow_aim_slack() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowAimSlack))
}

/// Does the shadow, out on the field, turn its copy to a body at all? On. The
/// switch is there so the before and after can be played side by side.
pub fn shadow_aims() -> bool {
    oven::scalar(Scalar::ShadowAims) != 0
}

/// What the **attending** shadow's copy deals, as a share of her swing. Half of
/// the field copy's, from the proposal: with the tally in place, the copy at
/// her heel is the one thing in the kit that argues for standing in melee, and
/// it has to argue less. Twelve rather than twelve and a half because it is a
/// percentage.
pub fn shadow_echo_attending() -> Fx {
    Fx::ratio(oven::scalar(Scalar::ShadowEchoAttending), 100)
}

/// The most marks one body can carry. Five is the proposal's first guess: too
/// low and the burst is a bonus, too high and the shadow never fills it before
/// the victim walks away.
pub fn mark_cap() -> u8 {
    oven::scalar(Scalar::MarkCap).clamp(1, 255) as u8
}

/// Frames between one mark fading and the next. A second and a half, the
/// middle of the proposal's "a second or two": stalling should clean you, and
/// a tally left alone for the length of a full cap should be gone.
pub fn mark_fade() -> u16 {
    oven::scalar(Scalar::MarkFade).max(1) as u16
}

/// **A full tally holds** (2026-12-15, from play: "the stacks feel like they
/// are always slipping away right before I cash in"). The fifth mark buys this
/// long before the tally goes, and it goes all at once rather than one a
/// fade. Each further mark landing on a full tally starts it again.
pub fn mark_full_hold() -> u16 {
    oven::scalar(Scalar::MarkFullHold).max(1) as u16
}

/// The Plunge's stagger on any hit that gets through (2026-12-15): the prize
/// for diving onto somebody, whatever the tally. Frames.
pub fn plunge_stagger() -> u16 {
    oven::scalar(Scalar::PlungeStagger).max(0) as u16
}

/// What the Plunge adds to that stagger when the victim was in the middle of
/// an attack of his own -- its wind-up or its blow -- the dive that stops it
/// before it comes out.
pub fn plunge_catch() -> u16 {
    oven::scalar(Scalar::PlungeCatch).max(0) as u16
}

/// What share of the marks Gallows leaves on the body it cashes, rounded down.
pub fn gallows_keeps() -> i32 {
    oven::scalar(Scalar::GallowsKeeps).clamp(0, 100)
}

/// How long the Sentence's death mark lasts.
pub fn sentence_for() -> u16 {
    oven::scalar(Scalar::SentenceFor).max(1) as u16
}

/// What share, in per cent, of what the Reaver took off the sentenced body
/// meanwhile is dealt again when the mark goes off.
pub fn sentence_echo() -> i32 {
    oven::scalar(Scalar::SentenceEcho).max(0)
}

/// The most the echo may deal, as a share (in per cent) of the sentenced
/// body's full bar: a Sentence laid on a long, bloody exchange is still not a
/// kill button (`R11`).
pub fn sentence_echo_cap() -> i32 {
    oven::scalar(Scalar::SentenceEchoCap).clamp(0, 100)
}

/// How long the echo's picture is kept in the snapshot.
pub fn sentence_pop() -> u8 {
    oven::scalar(Scalar::SentencePop).clamp(1, 255) as u8
}

/// How many marks the echo lays on the body it went off in: the Sentence is a
/// setup for the tally as much as a payoff.
pub fn sentence_marks() -> u8 {
    oven::scalar(Scalar::SentenceMarks).clamp(0, 255) as u8
}

/// What each mark adds to the swing that spends it, as a multiple of the
/// swing. Four tenths, so a full tally of five triples it.
pub fn mark_worth() -> i32 {
    oven::scalar(Scalar::MarkWorth).max(0)
}

/// The stagger a cash-in at a full tally applies. Half a second: a hard stop,
/// behind the hardest condition in her kit -- the rule `ability-spec.md` sets
/// for staggers.
pub fn cash_stagger() -> u16 {
    oven::scalar(Scalar::CashStagger).max(0) as u16
}

/// **The Reaping** (2026-10-19): how long the picture of a cash-in at a full
/// tally plays: five copies of her shadow stepping in round him, bringing
/// her Executioner down on him together, and folding back into her one at a
/// time. The game's copies keep their own clock inside it and are home by
/// about the sixtieth frame (`game::place_copies`).
pub fn reaping_life() -> u16 {
    oven::scalar(Scalar::ReapingLife).max(1) as u16
}

// ---------------------------------------------------------------------------
// Health, per class
// ---------------------------------------------------------------------------

/// A class's health, as `max_health` times its own multiplier.
///
/// Per class the way jump, gravity and fall already are. The Reaver starts at
/// three quarters, because a class whose whole pattern is *not being there*
/// should be the one that cannot afford to be. The Bulwark's number is the
/// Bulwark thread's to set -- its v2 wants it highest -- and everybody else is
/// one until a design says otherwise.
pub fn health_of(class: crate::class::Class) -> i32 {
    use crate::class::Class;
    let knob = match class {
        Class::Bulwark => Scalar::HealthBulwark,
        Class::Champion => Scalar::HealthChampion,
        Class::ShadowReaver => Scalar::HealthReaver,
        Class::Elementalist => Scalar::HealthElementalist,
        Class::BloodMage => Scalar::HealthBloodMage,
        Class::DualMage => Scalar::HealthDualMage,
        Class::Recruit => Scalar::HealthRecruit,
    };
    Fx::from_int(max_health())
        .mul(Fx::from_raw(oven::scalar(knob)))
        .to_int()
        .max(1)
}

/// What a jump out of the dash's carry keeps of the dash's speed, flat.
///
/// All of it, again, since 2026-10-04: the jump out of a dash is the Reaver's
/// timing-based mobility and it launches her. A fifth from 2026-09-23 made it
/// an ordinary jump. The dash still stops on the shadow (that part of
/// 2026-09-23 was for precise fighting and stays); the speed is banked for the
/// jump and bled by the dodge's decay through the carry, as the old slide was,
/// so the earlier the press the further she goes. Three quarters since
/// 2026-10-18, with the rise cut the same ([`dash_jump_rise`]): "shadow dash
/// jump speeds nerfed to 75% of current values across the board".
pub fn dash_jump_keep() -> Fx {
    Fx::ratio(oven::scalar(Scalar::DashJumpKeep), 100)
}

/// How fast she crosses to her shadow on a dash.
///
/// Constant while the dash runs rather than a decaying shove, so the distance
/// covered is a fact about the leash rather than about how the dodge's decay
/// happens to be tuned this week. Fast enough to cross the **whole leash**
/// inside one dodge, which is the property that makes the dash a reliable
/// escape rather than a gamble on how far away she left the thing.
///
/// That property is `reaver::the_dash_crosses_the_whole_leash`, which did not
/// exist until 2026-09-17 -- the leash went to twice the throw that day, and
/// the one thing standing between that and a dash that runs out of dodge
/// halfway across the arena was a sentence in this comment. The dash ends with
/// the dodge, so falling short means spending the dodge and arriving nowhere.
///
/// **Since 2026-10-12 there is no leash**, and the property runs the other
/// way: the dash is only offered to a shadow within what a dodge's frames
/// cover at this speed (`shadow::dash_is_asked_for`), so it still never falls
/// short. `reaver::the_dash_reaches_further_than_the_send` holds that this
/// covers at least a send's reach.
pub fn shadow_dash_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowDashSpeed))
}

/// How far the Guillotine's blades travel from the shadow.
pub fn lotus_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LotusRadius))
}

/// The height above the shadow's feet that the whole flower lies in.
///
/// **The lotus is flat.** It opens in one horizontal plane, holds there and
/// closes there, so every blade is at this height for the whole of its life.
///
/// It used to arc instead: the blades left the shadow's feet, rose to a peak
/// mid-eruption and came back down to the floor at full extension. Two things
/// were wrong with that, and only one of them was how it looked. A blade at its
/// furthest reach was back at ground level, so the volume that is supposed to
/// be the punishing part of the ability spent the end of its travel half buried
/// in the floor. And a flower that changes height while it turns is hard to
/// read as a *plane* being swept, which is what a player has to judge when they
/// decide whether they are standing in one.
///
/// Midriff on a fighter `body_height` tall -- below the chest that
/// `cast_height` puts a cast at, because these come out of the shadow's waist
/// rather than its hands.
pub fn lotus_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LotusHeight))
}

/// How far a blade's path bends as it goes, in turns.
///
/// Zero is twelve spokes. Anything else is what makes it a lotus: each blade
/// leaves on its own bearing and keeps turning, so the twelve of them open like
/// petals rather than a starburst.
pub fn lotus_curl() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LotusCurl))
}

/// How far a blade turns on the way **home**, in turns, and the other way.
///
/// The return is its own spiral rather than the eruption played backwards.
/// Coming home the blade sweeps this far against the direction it opened in,
/// and it is deliberately more than `lotus_curl`, so it turns past the bearing
/// it started on instead of unwinding onto it.
///
/// **That is a hit test as much as a look.** Set equal to `lotus_curl` the
/// blade retraces its outward arm exactly -- and ground a blade has already
/// crossed is ground whose occupants have already been cut and have had the
/// whole hold to leave, so a retraced return can only catch somebody who walked
/// back into the same line. Winding past the start means the way home sweeps
/// floor the way out never touched, which is what makes the drag through a
/// crowd the ability's own description of itself rather than a second helping
/// of the first pass.
pub fn lotus_uncurl() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LotusUncurl))
}

/// How wide a blade is, in the plane the flower lies in.
///
/// The **width** of a shuriken rather than the radius of a ball: paired with
/// `lotus_blade_thickness`, which is how thin it is across that plane. It used
/// to be both at once, at 0.45 -- wider than a fighter's own body, which is why
/// six of them read as beach balls. Twelve at 0.22 is a flower made of blades.
pub fn lotus_blade_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LotusBladeRadius))
}

/// Half a blade's thickness, across the plane it lies in.
///
/// The other half of the shuriken. A blade tested as a sphere reached from a
/// standing fighter's shins to their chest, which is not a shape anybody can do
/// anything about; a slab this thin at waist height is one they can **jump**,
/// and that is the counterplay the ability's own description always implied.
///
/// Half rather than whole because it is used either side of the plane, which is
/// where the flower actually is -- see `state::World::sliced`.
pub fn lotus_blade_thickness() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LotusBladeThick))
}

/// Frames the blades take to reach full extension.
pub fn lotus_erupt() -> u16 {
    oven::scalar(Scalar::LotusErupt).max(1) as u16
}

/// Frames they hang there before coming back.
pub fn lotus_hold() -> u16 {
    oven::scalar(Scalar::LotusHold).max(0) as u16
}

/// Frames they spend chasing the shadow home.
pub fn lotus_return() -> u16 {
    oven::scalar(Scalar::LotusReturn).max(1) as u16
}

/// What a blade deals on the way back, as a share of what it dealt going out.
pub fn lotus_return_damage() -> Fx {
    Fx::ratio(oven::scalar(Scalar::LotusReturnDamage), 100)
}

/// **How many of the twelve blades can cut one body on one pass**, out or home
/// -- a fighter or the creature, the same number. The Ridgeback is wide enough
/// that every blade reached it, so a Guillotine on it was twelve hits out and
/// twelve back, several times what the same move did to a person; a fighter
/// caught near the shadow could take several too. The first blades to arrive
/// land and the rest pass through, and the count starts again at the turn.
pub fn lotus_blades_a_pass() -> usize {
    oven::scalar(Scalar::LotusBladesAPass).max(1) as usize
}

/// How much speed a blade leaves whoever it catches.
pub fn lotus_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LotusSlow))
}

/// How far from the Elementalist a stone can be raised.
///
/// It used to put one a fixed distance straight ahead, which meant the only way
/// to place a stone anywhere was to walk there. It is a **reach** now: the stone
/// comes up where the crosshair is, and this is as far as that can be. Raised
/// from 2.5 m when the meaning changed -- a fixed 2.5 m ahead is a sensible
/// place to stand a stone, and a 2.5 m leash is barely enough room to aim in.
pub fn raise_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StructureAhead))
}

pub fn structure_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StructureHeight))
}

/// What a dodge keeps of its speed each frame.
pub fn dodge_decay() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DodgeDecay))
}

/// What knockback keeps each frame. Decay rather than a dead stop, so being hit
/// mid-jump is not immediately steered out of.
///
/// **This is the number that decides how far a shove carries**, together with
/// the move's own knockback speed and how long its stun lasts: the slide is
/// `speed * dt * (1 + d + d^2 + ...)`, cut off when the stun ends. At 0.86 the
/// series summed to a sixth of a metre per unit of speed and gave up most of it
/// in the first six frames, which is why a sword cut moved somebody fifteen
/// centimetres and nobody could see it. 0.9 keeps the slide going long enough
/// to read as travel. There used to be a second knob beside this one called
/// "Knockback decay" that nothing read; it is gone, so the one in the Oven is
/// the one that moves people.
pub fn stun_decay() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StunDecay))
}

/// What a class divides a fighter's knockback by. Above one is a heavy.
///
/// Knockback only, never hitstun: frame data is authored per move, and a
/// class-dependent stun would make the frame table's "on hit" column stop
/// being a property of the move. So a heavy takes the same stun and travels
/// less far out of it -- heavies are combo food, which is the answer a
/// platform fighter gives too. It divides blocked pushback as well, which is
/// where `defense.md`'s "the Bulwark resists pushback" comes from without
/// being written twice. Between fighters only. See `docs/design/stun.md`.
pub fn weight_of(class: crate::class::Class) -> Fx {
    use crate::class::Class;
    let knob = match class {
        Class::Bulwark => Scalar::WeightBulwark,
        Class::Champion => Scalar::WeightChampion,
        Class::ShadowReaver => Scalar::WeightReaver,
        Class::Elementalist => Scalar::WeightElementalist,
        Class::BloodMage => Scalar::WeightBloodMage,
        Class::DualMage => Scalar::WeightDualMage,
        Class::Recruit => Scalar::WeightRecruit,
    };
    Fx::from_raw(oven::scalar(knob)).max(Fx::ratio(1, 10))
}

/// The ordinary creature share, used by packs and generated animals.
/// For a monster with a species table use [`monster_worth`]. Versus damage
/// never passes through either function.
pub fn creature_worth(class: crate::class::Class, damage: i32) -> i32 {
    use crate::class::Class;
    let knob = match class {
        Class::Bulwark => Scalar::CreatureWorthBulwark,
        Class::Champion => Scalar::CreatureWorthChampion,
        Class::ShadowReaver => Scalar::CreatureWorthReaver,
        Class::Elementalist => Scalar::CreatureWorthElementalist,
        Class::BloodMage => Scalar::CreatureWorthBloodMage,
        Class::DualMage => Scalar::CreatureWorthDualMage,
        Class::Recruit => Scalar::CreatureWorthRecruit,
    };
    damage_share(knob, damage)
}

/// A valley monster's damage budget is tied to the thresholds on its parts.
/// Keep that calibration independent of the first job. All other monsters,
/// including those on the Underfall shore, use the ordinary creature share.
pub fn monster_worth(species: crate::species::SpeciesId, class: crate::Class, damage: i32) -> i32 {
    use crate::Class;
    use crate::species::SpeciesId as S;
    if !matches!(
        species,
        S::RIDGEBACK
            | S::MIREBACK
            | S::SANDMAW
            | S::PAIR
            | S::BROODMOTHER
            | S::VEILSTALKER
            | S::MANTIS
            | S::GALEWING
            | S::SIEGESHELL
    ) {
        return creature_worth(class, damage);
    }
    let knob = match class {
        Class::Champion => Scalar::ValleyWorthChampion,
        Class::ShadowReaver => Scalar::ValleyWorthReaver,
        Class::Elementalist => Scalar::ValleyWorthElementalist,
        Class::BloodMage => Scalar::ValleyWorthBloodMage,
        Class::DualMage => Scalar::ValleyWorthDualMage,
        Class::Bulwark | Class::Recruit => return creature_worth(class, damage),
    };
    damage_share(knob, damage)
}

fn damage_share(knob: Scalar, damage: i32) -> i32 {
    let share = oven::scalar(knob).max(0);
    if damage <= 0 || share == 100 {
        return damage;
    }
    (damage * share / 100).max(i32::from(share > 0))
}

/// **The swell**: how much a fighter's knockback grows by the time their bar
/// is empty. One plus this, at death; one at full health. Smash's percent, for
/// a bar that counts down.
pub fn swell_knockback() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SwellKnockback))
}

/// What a fighter's shove is worth, against another fighter, at full
/// health: the start of the swell's line. The line rises from here to the
/// same multiple at death [`swell_knockback`] sets, so a higher start is a
/// slower climb, not a higher ceiling. The shove only; a launch starts at one.
pub fn swell_start() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SwellStart))
}

/// The second term of the knockback swell, per share of the victim's bar the
/// blow itself took: a committed move grows harder against a hurt opponent
/// than a poke does, so a jab never turns into a launcher just by being
/// thrown late.
pub fn swell_blow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SwellBlow))
}

/// How much a fighter's hitstun grows by the time their bar is empty. Far
/// slower than [`swell_knockback`], and the gap between the two is the combo
/// design: the stun grows and moves start to link, the knockback grows faster
/// and throws the victim out of reach again.
pub fn swell_hitstun() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SwellHitstun))
}

/// What each hit in a string keeps of the hitstun swell the hit before it had.
/// A ranged move re-aims at wherever the victim landed, so distance cannot end
/// its string; this does. Never below the move table's own hitstun.
pub fn combo_decay() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ComboDecay))
}

// ---------------------------------------------------------------------------
// Stride
// ---------------------------------------------------------------------------
//
// How much ground one full cycle of a walk or a run covers. These are the
// numbers that decide whether the feet skate, and they are shared three ways:
// the simulation advances the stride phase with them, the renderer plays the
// clips at that phase, and the clips themselves are authored by placing every
// planted foot with the same arithmetic. One copy, here, or the feet slide.
//
// They are not free choices: a stride has to be one the leg can reach, and
// a cadence a person would take.

/// Speed at which the walk cycle is at full weight. The guarding walk speed is
/// two, and that is the speed a fighter spends a tense exchange at.
pub const WALK_AT: Fx = Fx::ratio(22, 10);
/// And where the run is. Seven metres per second is a run by any honest
/// measure, whatever the movement knob is called.
pub const RUN_AT: Fx = Fx::ratio(7, 1);

// A cycle is two steps. A person's stride runs to about one and a half to
// two times their leg's length walking and four to five running at speed,
// at about two and a half steps a second walking briskly and three running
// (2026-10-22: these were 1.1 and 2.7 m, four and five steps a second -- the
// frantic shuffle that made every gait look wrong). The hips ride on the
// standing leg (`anim::clips::locomotion`, `Step::hip_height`), so a longer
// stride no longer runs the leg out.
pub const WALK_STRIDE: Fx = Fx::ratio(150, 100);
pub const RUN_STRIDE: Fx = Fx::ratio(390, 100);
pub const CROUCH_STRIDE: Fx = Fx::ratio(80, 100);
/// A sidestep covers less ground per cycle than a stride forward, because a leg
/// swung sideways runs out of hip long before one swung forward runs out of leg.
pub const STRAFE_STRIDE: Fx = Fx::ratio(72, 100);

/// What a body keeps while the round-over pause runs.
pub fn settle_decay() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SettleDecay))
}

// ---------------------------------------------------------------------------
// The Champion
// ---------------------------------------------------------------------------
//
// The class used to be three multipliers -- reach, damage and recovery, one set
// per weapon -- laid over one three-move table. Those nine numbers are gone.
// Each weapon now has its own moves with their own frame data on its own mouse
// button, which is both what the multipliers were trying to buy and something
// a multiplier cannot buy: a hammer that is *shaped* differently from a spear
// rather than a spear with bigger numbers. What is left here is Rush, which is
// the part of the class that is genuinely one mechanic rather than a move.

/// How fast the dash travels. Above the dodge, which is the point: Rush is the
/// Champion's answer to every gap in the arena, and a dash you could walk
/// alongside would not be one.
pub fn rush_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RushSpeed))
}

/// How long the dash lasts. Speed times this is the distance it covers, which
/// is the number that actually matters for spacing.
pub fn rush_frames() -> u16 {
    oven::scalar(Scalar::RushFrames) as u16
}

/// Frames after a dash ends before the charge is back.
///
/// One charge is the design (see `docs/design/champion.md`): Rush is the only
/// way out of a committed tail, so spending it has to be a decision. The
/// recharge is what makes it one.
pub fn rush_recharge() -> u16 {
    oven::scalar(Scalar::RushRecharge) as u16
}

/// **Braced, not armoured.** The share of a blow's damage the Champion takes
/// through most of a Rush; the blow does not stop him. See
/// `docs/design/exploration/0015_champion_momentum_and_the_charge.md`, C1.
pub fn rush_damage_taken() -> u16 {
    oven::scalar(Scalar::RushDamageTaken).clamp(0, 100) as u16
}

/// The last frames of a Rush, in which one blow is **eaten whole**: the
/// shoulder down as he arrives. Once a Rush.
pub fn rush_eat_frames() -> u16 {
    oven::scalar(Scalar::RushEatFrames).max(0) as u16
}

/// Damage taken over one Rush, after the bracing, that ends it the ordinary
/// way: a creature's bite stops him, a poke does not.
pub fn rush_breaks() -> i32 {
    oven::scalar(Scalar::RushBreaks).max(0)
}

/// How far past touching a body the Rush's shoulder reaches.
pub fn shoulder_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShoulderReach))
}

/// **The shoulder**, which is the string's first hit when a Rush runs into a
/// body: its damage, its stuns, its shove and its freeze.
pub fn shoulder_damage() -> i32 {
    oven::scalar(Scalar::ShoulderDamage)
}

pub fn shoulder_hitstun() -> u16 {
    oven::scalar(Scalar::ShoulderHitstun) as u16
}

pub fn shoulder_blockstun() -> u16 {
    oven::scalar(Scalar::ShoulderBlockstun) as u16
}

pub fn shoulder_knockback() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShoulderKnockback))
}

pub fn shoulder_freeze() -> u16 {
    oven::scalar(Scalar::ShoulderFreeze) as u16
}

/// **The Beat** (exploration 0015, C2): what a true link -- the next link
/// pressed on the beat, see [`beat_from`] -- adds to its damage, as a
/// percentage, and to its freeze, in frames.
pub fn true_link_damage() -> u16 {
    oven::scalar(Scalar::TrueLinkDamage).max(0) as u16
}

pub fn true_link_freeze() -> u16 {
    oven::scalar(Scalar::TrueLinkFreeze).max(0) as u16
}

/// **Tap to combo, hold to finish** (exploration 0015, the fourth round).
/// Frames a link's button must be held, counted from the press, for it to be
/// that weapon's finisher rather than the link: about a wind-up, so a press a
/// little long on the sword's six frames is still the sword.
pub fn hold_from() -> u16 {
    oven::scalar(Scalar::HoldFrom).max(1) as u16
}

/// How fast he walks while holding, as a share of his walk: a crawl. He turns
/// freely -- the aim is live through any channel.
pub fn hold_mobility() -> u8 {
    oven::scalar(Scalar::HoldMobility).clamp(0, 100) as u8
}

// The full charges (exploration 0015, C5). Each is read where its move
// comes out; see `state::World::champion_comes_out`.

/// Crescent, flies (m).
pub fn crescent_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CrescentReach))
}

/// Crescent, speed (m/s).
pub fn crescent_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CrescentSpeed))
}

/// Crescent, half-width (m).
pub fn crescent_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CrescentRadius))
}

/// Crescent, damage.
pub fn crescent_damage() -> i32 {
    oven::scalar(Scalar::CrescentDamage)
}

/// Bear, paw lands this far out (m).
pub fn bear_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BearReach))
}

/// Bear, paw and foreleg half-thickness (m).
pub fn bear_paw() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BearPaw))
}

/// Bear, paw comes down over the wind-up's last (frames).
pub fn bear_swing() -> u16 {
    oven::scalar(Scalar::BearSwing).max(0) as u16
}

/// Bear, fades over (frames).
pub fn bear_linger() -> u16 {
    oven::scalar(Scalar::BearLinger).max(0) as u16
}

/// Bear, paw damage.
pub fn bear_damage() -> i32 {
    oven::scalar(Scalar::BearDamage)
}

/// Bear, paw impact freeze (frames).
pub fn bear_freeze() -> u16 {
    oven::scalar(Scalar::BearFreeze).max(0) as u16
}

/// Bear, paw starts this high (m).
pub fn bear_high() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BearHigh))
}

/// Bear, shoulder height as it rears (m).
pub fn bear_stands() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BearStands))
}

/// Bear, shoulder short of the paw as it lands (m).
pub fn bear_arm() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BearArm))
}

/// Bear, shoulder over the paw as it lands (m).
pub fn bear_shoulder() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BearShoulder))
}

/// Bear, stands this far behind him (m).
pub fn bear_behind() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BearBehind))
}

/// Bear, share of the foreleg that strikes.
pub fn bear_forearm() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BearForearm))
}

/// Bear, paw stops this far off the floor (m).
pub fn bear_rests() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BearRests))
}

/// **A target takes another blow after** this long, so that one blow is one
/// blow however many of its parts touch (`crate::targets`).
pub fn target_blow_gap() -> u8 {
    oven::scalar(Scalar::TargetBlowGap).clamp(1, 60) as u8
}

/// A wrong blow shakes a target, and shows its mark, for this long.
pub fn target_shake() -> i16 {
    oven::scalar(Scalar::TargetShake).clamp(1, 120) as i16
}

/// Shockwave, ring out to (m).
pub fn shockwave_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShockwaveReach))
}

/// Meteor, ring out to (m).
pub fn meteor_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MeteorReach))
}

/// Shockwave, ring speed (m/s).
pub fn shockwave_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShockwaveSpeed))
}

/// Shockwave, ring damage.
pub fn shockwave_damage() -> i32 {
    oven::scalar(Scalar::ShockwaveDamage)
}

/// Meteor, ring damage.
pub fn meteor_ring_damage() -> i32 {
    oven::scalar(Scalar::MeteorRingDamage)
}

/// Shockwave, guard crushed for (frames).
pub fn shockwave_crush() -> u16 {
    oven::scalar(Scalar::ShockwaveCrush).max(0) as u16
}

/// Meteor, leap rise (m/s).
pub fn meteor_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MeteorRise))
}

/// Thousand Cuts, dashes (m).
pub fn cuts_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CutsReach))
}

/// Thousand Cuts, dash speed (m/s).
pub fn cuts_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CutsSpeed))
}

/// Thousand Cuts, cuts land after.
pub fn cuts_delay() -> u16 {
    oven::scalar(Scalar::CutsDelay).max(0) as u16
}

/// Thousand Cuts, a cut every.
pub fn cuts_every() -> u16 {
    oven::scalar(Scalar::CutsEvery).max(0) as u16
}

/// Thousand Cuts, cuts.
pub fn cuts_count() -> i32 {
    oven::scalar(Scalar::CutsCount)
}

/// Thousand Cuts, damage a cut.
pub fn cuts_damage() -> i32 {
    oven::scalar(Scalar::CutsDamage)
}

/// Thousand Cuts, the last cut.
pub fn cuts_last_damage() -> i32 {
    oven::scalar(Scalar::CutsLastDamage)
}

/// Thousand Cuts, the last cut throws up (m/s).
pub fn cuts_launch() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CutsLaunch))
}

/// Thousand Cuts, cuts reach off the line (m).
pub fn cuts_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CutsRadius))
}

/// Heaven-piercer, javelin speed (m/s).
pub fn javelin_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::JavelinSpeed))
}

/// Heaven-piercer, waits for him.
pub fn javelin_rest() -> u16 {
    oven::scalar(Scalar::JavelinRest).max(0) as u16
}

/// Heaven-piercer, he follows at (m/s).
pub fn follow_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FollowSpeed))
}

/// Heaven-piercer, tear-out radius (m).
pub fn tear_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TearRadius))
}

/// Heaven-piercer, tear-out damage.
pub fn tear_damage() -> i32 {
    oven::scalar(Scalar::TearDamage)
}

/// Heaven-piercer, tear-out throws up (m/s).
pub fn tear_launch() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TearLaunch))
}

/// How far below the horizon you have to be pointing for a spear thrown out of
/// a Rush to plant in the floor and vault instead of stabbing.
///
/// In turns, positive, measured downward. The two moves share a button and are
/// told apart by where you are looking, which is the only separator that does
/// not cost another key -- and it is also the honest one: a pole vault *is* a
/// spear aimed at the ground.
pub fn vault_pitch() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::VaultPitch))
}

/// How much of the dash's speed the vault carries into the air.
///
/// Under one: planting the spear is what turns speed into height, and a vault
/// that kept all of its run would be a jump with extra steps.
pub fn vault_carry() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::VaultCarry))
}

/// Extra upward speed from pressing jump while an uppercut has hold of
/// somebody. The "we are settling this in the air" button.
pub fn uppercut_leap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::UppercutLeap))
}

/// Knockback multiplier against a target who is already off the ground.
///
/// Someone airborne has nothing to brace against, which is the whole reason
/// the air game is worth playing: the same swing that shoves a standing
/// fighter a metre sends a falling one across the arena.
pub fn air_hit_knockback() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirHitKnockback))
}

/// Damage per metre per second of impact when a spiked fighter hits the floor.
///
/// Bounded by terminal velocity rather than by this number: whatever the spike
/// sets, the fall cap is what the ground sees, so the worst case is knowable.
pub fn slam_damage() -> i32 {
    oven::scalar(Scalar::SlamDamage)
}

/// How long a spiked fighter is on the floor after landing.
pub fn slam_stagger() -> u16 {
    oven::scalar(Scalar::SlamStagger) as u16
}

/// The shove the aerial spear's fan gives the Champion when it connects.
///
/// On hit rather than on throw. It is the difference between a repositioning
/// tool and a movement option: you get the boost for *catching* somebody, so
/// the fan is thrown at people rather than at the air.
pub fn spear_fan_boost() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpearFanBoost))
}

/// Where a cut across the body is thrown from, as a fraction of the height
/// everything else is cast at.
///
/// **A sweep is a low cut.** The hands stay near the hip and the weapon crosses
/// the whole front, which is how the Champion's sweep has always been animated
/// -- see `crates/anim/src/clips/champion.rs`. It is a knob rather than a
/// constant because it decides what the sword can reach, and "what the sword
/// can reach" turned out to be the difference between a Ridgeback hunt with a
/// climb in it and one without: a cut thrown from the chest and dead level
/// passes over the ridge you climbed up there to break.
pub fn sweep_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SweepHeight))
}

/// And how far below level that cut travels, in turns.
pub fn sweep_dip() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SweepDip))
}

/// How far out the point of a thrust already is when the hitbox appears, as a
/// fraction of the move's reach.
///
/// Under one, because a thrust that sprang to full extension on its first
/// active frame would have no visible travel at all -- and the last of the
/// extension is what a defender is reading when they decide to step back.
pub fn thrust_extend() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrustExtend))
}

// --- The ground chain ------------------------------------------------------
//
// Three hits deep, and every hit is a free choice of all three weapons. What
// these four numbers decide is the *rhythm* of that -- how long you have to
// commit to the next hit, and how much of a link's tail you serve before it can
// begin. The move table decides everything else.

/// How long a chain survives once the fighter stops swinging.
///
/// It is the window the next hit has to arrive in, and it is a real decision
/// rather than a formality: long enough to feel a beat in, short enough that a
/// string is something you commit to rather than something you can leave lying
/// around. Parked at full for as long as a link is actually running, so a slow
/// finisher cannot time its own chain out from under itself -- see
/// `state::step_mechanic`. **Counted from the moment he may act again**
/// (2026-10-20): a landed link's earliest cancel, a whiffed one's end -- so
/// it is the same window for every weapon, and the Beat sits in it.
pub fn chain_grace() -> u16 {
    oven::scalar(Scalar::ChainGrace) as u16
}

/// **Only a press throws a link** (2026-10-20, from play): how long a weapon
/// press is kept for, waiting for the link it asked for to be allowed out.
/// A press made this close before the recovery may be cut comes out on the
/// frame it may; one made earlier than that is lost. A held button is one
/// press, never a string.
pub fn press_kept() -> u16 {
    oven::scalar(Scalar::PressKept).clamp(0, u8::MAX as i32) as u16
}

/// **The Beat is a rhythm, not a race** (2026-10-20, from play). The window
/// for the next hit -- [`chain_grace`] frames, counted from the moment he may
/// act again -- has a sweet spot `Beat, falls at` of the way along it, and
/// `Beat, lasts` wide: the frames since he could act that it runs from and
/// to (exclusive). The same frames for every weapon, so a slow weapon is slow
/// by its swing and never by its beat. It was the impact freeze, which is as
/// soon as possible, and mashing found it. Never the window's first frame.
pub fn beat_from() -> u16 {
    let lasts = beat_lasts();
    let middle = chain_grace() as i32 * oven::scalar(Scalar::BeatAt).clamp(0, 100) / 100;
    (middle - lasts as i32 / 2).clamp(1, chain_grace().max(1) as i32) as u16
}

/// The end of the Beat, exclusive. See [`beat_from`].
pub fn beat_to() -> u16 {
    (beat_from() + beat_lasts()).min(chain_grace())
}

fn beat_lasts() -> u16 {
    oven::scalar(Scalar::BeatLasts).clamp(1, u8::MAX as i32) as u16
}

/// How much of a connected link's recovery you serve before the next link may
/// start, when the next one is a **different** weapon. A percentage of that
/// move's own recovery, so a heavy tail still costs more than a light one.
///
/// Below [`chain_cancel_repeated`], and that gap is the whole of the class's
/// nonlinear incentive: one haft with three heads, and the weapon re-forms out
/// of the follow-through rather than being re-chambered. Set the two equal and
/// the incentive is off without anything else changing.
pub fn chain_cancel_swapped() -> u16 {
    oven::scalar(Scalar::ChainCancelSwap).clamp(0, 100) as u16
}

/// The same, for swinging the **same** weapon twice in a row.
///
/// Higher, but not by much. Repeating a weapon is meant to stay completely
/// viable -- "strong when played linearly" is a design goal for this class, not
/// a concession -- so the repeat is a few frames slower rather than a wall.
pub fn chain_cancel_repeated() -> u16 {
    oven::scalar(Scalar::ChainCancelRepeat).clamp(0, 100) as u16
}

/// How long after the jump button goes down a weapon click still takes off.
///
/// "Attack as you jump" is one intention and two buttons, and nobody presses
/// two buttons on the same frame. This is how wrong the timing may be and still
/// mean what the player meant. See `state::arm_takeoff`.
pub fn takeoff_window() -> u16 {
    oven::scalar(Scalar::TakeoffWindow) as u16
}

/// How many frames into a jump the Champion's rising attack is still thrown
/// from the floor he just left. See `state::rise_from_the_floor`.
pub fn floor_grace() -> u8 {
    oven::scalar(Scalar::FloorGrace).clamp(0, 255) as u8
}

/// How many frames into a grounded swing's startup a jump press still turns
/// it into the rising attack. See `state::rise_out_of_a_swing`.
pub fn takeoff_late() -> u16 {
    oven::scalar(Scalar::TakeoffLate).max(0) as u16
}

/// The forward shove the spear's takeoff gives, on the frame the shaft reaches
/// the floor.
///
/// The move is a jump with a weapon in it: `Move::self_lift` supplies the
/// height and this supplies the direction, so the pole drive is how a Champion
/// crosses ground and gains height in one press. Read from the live input, like
/// the aerial fan's shove -- you choose where to go as the spear lands.
pub fn pole_drive_boost() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PoleDriveBoost))
}

/// How far outside the punching shoulder the Dual mage's auto starts, in
/// metres past the shoulder's own offset (`hand_offset`). See `moves::orb_at`.
pub fn orb_out() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::OrbOut)).max(Fx::ZERO)
}

/// How far behind her the auto starts, in metres. See `moves::orb_at`.
pub fn orb_back() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::OrbBack)).max(Fx::ZERO)
}

/// How much further out than it started the auto bows on its way, in
/// metres, before it comes back in to her centre line. See `moves::orb_at`.
pub fn orb_bows_out() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::OrbBowsOut)).max(Fx::ZERO)
}

/// What the auto's **sweet spot** multiplies damage by: the last frame of its
/// flight, at full reach dead in front of her. A ball you can throw all day,
/// with one place in it worth standing a reach away for.
pub fn orb_sweet() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::OrbSweet))
}

/// How big the auto's sweet spot is: a bubble of its own at the end of the
/// flight, not the ball's `Move::radius`. How forgiving the sweet spot is
/// about distance.
pub fn orb_sweet_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::OrbSweetRadius))
}

/// How far along its bar throwing an auto fills the Dual mage -- and a
/// takeoff, and each bar for a tap of the middle click.
///
/// The small unit, and since 2026-10-12 the way she builds: an auto is the
/// thing you throw constantly, so it is the thing the bar is calibrated in.
pub fn meter_auto_push() -> i32 {
    oven::scalar(Scalar::MeterAutoPush)
}

/// How much of its own bar a spell vents -- the Devour, the Smite and the
/// unbound four (2026-10-12: they filled it, before the autos became the
/// builders and the spells the release).
pub fn meter_cast_push() -> i32 {
    oven::scalar(Scalar::MeterCastPush)
}

/// How long ascension lasts, once both bars are goaded to the top together.
///
/// **A clock rather than a state you have to escape.** The first version had no
/// exit at all: reaching the end burned you until you were nearly dead and then
/// went on burning, with nothing to do about it. The design's own answer is
/// that the drain *is* the clock (see `docs/design/dual-mage.md`).
///
/// Six seconds, from three: at three a person had time for two or three
/// abilities and it was over before they had noticed it had begun unless they
/// were watching the bar. The drain a frame halved with it, so the whole ride
/// still costs the same seventy per cent of a health bar.
pub fn ascension_frames() -> u16 {
    oven::scalar(Scalar::AscensionFrames) as u16
}

/// Health it costs per frame while it runs. It can never be the thing that
/// kills you -- the same clamp the burn already had.
pub fn ascension_drain() -> i32 {
    oven::scalar(Scalar::AscensionDrain)
}

/// The longest she is staggered when it ends: the ceiling of a stagger that
/// is **graduated** by how much of the drain her hits refunded, down to
/// [`ascension_stun_floor`]. A near miss reads as a near miss.
pub fn ascension_stun() -> u16 {
    oven::scalar(Scalar::AscensionStun) as u16
}

/// The top of either bar, in whole units. Both run from zero to this.
pub fn meter_max() -> i32 {
    oven::scalar(Scalar::MeterMax)
}

// ---------------------------------------------------------------------------
// The two bars and the hill between them -- see `crate::dual`
// ---------------------------------------------------------------------------
//
// v2 of the mechanic, 2026-09-23. The first values were chosen against the
// cadence in `docs/design/dual-mage.md`; the same day's play came back
// overtuned, and the values below are the second pass, tuned to the
// **benchmarks** in that document -- player actions and their outcomes, which
// `cargo run -p sim --bin goad` prints and `tests/dual_mage.rs` pins. The feel
// log for the date carries both passes.

/// How far apart the two bars may sit and still count as level, in whole
/// units of the bar. Inside it nothing moves on its own; outside it the hill
/// starts.
///
/// **The cadence sets it.** One cast from level has to stay inside, two have
/// to leave, the finisher always leaves, and the alternating rhythm -- an auto
/// and a cast on one side, then the same on the other -- has to stay inside.
/// So it is at least an auto plus a cast and less than two casts: with pushes
/// of 5, 9 and 20 that is between 14 and 18, and 16 is the middle of it.
pub fn meter_band() -> i32 {
    oven::scalar(Scalar::MeterBand)
}

/// How fast the higher bar rises and the lower falls, per second, for every
/// unit the gap is outside the band.
///
/// The slope of the hill. One a second per unit means a Judgement thrown from
/// level -- four outside the band -- is already at the cap, so the finisher
/// starts something the other hand has to answer within a cast or two. The
/// first pass had it at two; the runaway read as too fast.
pub fn drift_gain() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DriftGain))
}

/// The most the drift ever moves either bar, per second.
///
/// Chosen against benchmark B6: uncorrected, a Judgement from level empties the
/// lower bar in eight to twelve seconds, and answered with the far-side hand
/// -- an auto, the cast, an auto or two -- it is back inside the band within
/// one exchange of the finisher recovering. Far-side autos alone claw it back
/// slowly: ten a second onto the low bar against a gap that widens at twice
/// this. The first pass was ten a second, and it read as bars that drained too
/// fast; the burn is what bites now, not the drift.
pub fn drift_cap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DriftCap))
}

/// Health per second the gap costs, per unit outside the band.
pub fn burn_gain() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BurnGain))
}

/// The most the burn ever costs, per second.
///
/// Twenty-five, against benchmark B7: ignoring a runaway for ten seconds costs
/// about what the Judgement that started it did to them -- a fifth of a health
/// bar -- and fully one-sided for half a round costs between half and four
/// fifths. The first pass was fifteen and read as a footnote. It cannot kill
/// either way; `dual::singe_health` stops at one.
pub fn burn_cap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BurnCap))
}

/// How fast both bars fall on their own, per second, always.
///
/// What makes a tier something she holds by fighting. Two a second, against
/// benchmarks B4 and B5: clean alternating reaches the blink in ten to
/// fourteen seconds, the second jump in sixteen to twenty-one and the wings in
/// twenty to twenty-six -- once a round, with commitment -- and stopping at
/// three quarters keeps the blink for at least two exchanges and loses it
/// inside seven. The first pass was six, and it read as bars that drained too
/// fast; the plan's own wish for the blink to go inside one exchange was
/// dropped with it, in favour of the slower drain the person asked for.
pub fn meter_calm() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MeterCalm))
}

/// The lower bar at which the dodge becomes a blink. Half.
pub fn tier_blink() -> i32 {
    oven::scalar(Scalar::TierBlink)
}

/// The lower bar at which she gets a second jump and a slower fall. Three
/// quarters.
pub fn tier_jump() -> i32 {
    oven::scalar(Scalar::TierJump)
}

/// The lower bar at which both are counted as full and she ascends.
///
/// A hair under the top rather than the top itself, and it has to be: the
/// calm runs every frame and the two bars are pushed by two different presses,
/// so the moment one is topped up the other has already lost a little, and
/// both can never be at exactly the top on the same frame. Ninety-five is what
/// the other bar keeps through one move's worth of calm with room to spare.
pub fn tier_wings() -> i32 {
    oven::scalar(Scalar::TierWings)
}

/// The second jump's impulse, as a share of the first.
pub fn second_jump() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SecondJump))
}

/// What the fall cap is multiplied by while she holds the second tier.
pub fn slow_fall() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SlowFall))
}

/// Health returned for every hit landed while ascending.
///
/// The refund the original design wrote and never built. Forty against a drain
/// of two a frame means the cost is paid back in full by eighteen hits in six
/// seconds, which nobody will do -- it is meant to keep her alive one
/// connection at a time, not to make the ride free.
pub fn ascension_refund() -> i32 {
    oven::scalar(Scalar::AscensionRefund)
}

/// The shortest the stagger on the way out gets, for a ride that paid itself
/// back. [`ascension_stun`] is the longest, for one that landed nothing.
pub fn ascension_stun_floor() -> u16 {
    oven::scalar(Scalar::AscensionStunFloor) as u16
}

// ---------------------------------------------------------------------------
// Stones
// ---------------------------------------------------------------------------
//
// A structure stopped being a marker and became a solid, so it needs the
// numbers a solid needs: what it does to what is in its way, and what it costs
// to be standing on the spot when one arrives. See `crate::stones`.

/// How far out of the ground a stone has to be before it counts as erupting
/// rather than churning.
///
/// A fraction of the rise rather than a frame count, so it is the *curve* that
/// decides when the telegraph ends. Reshape the rise and the warning moves with
/// it; pick a frame instead and the two drift apart the first time anybody
/// drags a handle.
pub fn stone_erupt() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneErupt))
}

/// Movement multiplier while a stone is churning under your feet.
///
/// Slight on purpose. This is the telegraph made tactile -- you feel the ground
/// go before you see the stone -- and a telegraph that also stops you moving
/// would make the eruption unavoidable rather than readable.
pub fn stone_churn_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneChurnSlow))
}

/// What the eruption costs whoever stood on it. Small: the stagger is the
/// point, and the damage is there so that ignoring a telegraph is never free.
pub fn stone_erupt_damage() -> i32 {
    oven::scalar(Scalar::StoneEruptDamage)
}

pub fn stone_erupt_stagger() -> u16 {
    oven::scalar(Scalar::StoneEruptStagger) as u16
}

/// How much of a rising surface's speed whatever is riding it keeps.
///
/// The eruption's own climb is what throws a stone -- or a fighter -- off the
/// top of another, so this is the knob that decides whether a stone raised
/// underneath is a lift or a launch. One, and a rider leaves at exactly the
/// speed the surface was climbing at.
///
/// Moved to 0.44 on 2026-09-17 and put back the next day, with the rise. See
/// [`structure_rise`] for why neither of them is a knob to turn on a
/// calculation.
pub fn stone_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneLift))
}

/// Fraction of the closing speed a stone hands to whatever it runs into.
pub fn stone_knock_handed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneKnockHanded))
}

/// What both stones keep of their speed after a knock. Below one, so the
/// exchange costs them both and a stone cannot bowl through a row of them.
pub fn stone_knock_damp() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneKnockDamp))
}

/// What a resting stone keeps of its speed each frame. This is what brings a
/// knocked stone to a stop somewhere short of the far wall.
pub fn stone_friction() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneFriction))
}

/// The curve a structure climbs out of the ground on.
pub fn structure_rise_curve() -> crate::curve::Curve {
    crate::curve::Curve {
        x1: Fx::from_raw(oven::scalar(Scalar::RiseCurveX1)),
        y1: Fx::from_raw(oven::scalar(Scalar::RiseCurveY1)),
        x2: Fx::from_raw(oven::scalar(Scalar::RiseCurveX2)),
        y2: Fx::from_raw(oven::scalar(Scalar::RiseCurveY2)),
    }
}

// ---------------------------------------------------------------------------
// The Elementalist's auto, aimed through terrain
// ---------------------------------------------------------------------------
//
// Bolt is a beam: a ray along the crosshair, and whatever it meets first is
// the move. See `docs/design/kits/elementalist.md` and `crate::bolt`.
//
// **The beam's own length and thickness are not here.** They are the move
// table's `reach` and `radius`, because the beam *is* the move -- a second
// copy of its range would only be a number the frame table could disagree
// with. What is here is everything the beam's three outcomes need.

/// How fast a kicked stone leaves. The ceiling `stones::launch_decel` eases
/// down from over the back of its travel.
pub fn bolt_knock_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BoltKnockSpeed))
}

/// How far a kicked stone travels before it is considered spent. Measured
/// from where the kick began, not a lifetime -- a stone parked by a wall
/// partway through still counts the same distance it would have covered.
pub fn bolt_knock_range() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BoltKnockRange))
}

/// Where in that travel the stone starts dying off, as a fraction of the
/// whole. Below it the stone keeps the shot's full speed; above it, speed
/// eases toward zero by the time the travel runs out.
pub fn bolt_knock_decel_start() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BoltKnockDecelStart))
}

/// Below this closing speed a kicked stone is too slow to call a hit. It
/// still shoves like any other stone; it just does not hurt anyone.
pub fn bolt_knock_min_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BoltKnockMinSpeed))
}

/// Damage per whole metre-per-second of closing speed, so a stone kicked at
/// someone close to the point-blank ceiling hits far harder than one that has
/// mostly died off by the time it reaches them.
pub fn bolt_knock_damage_per_speed() -> i32 {
    oven::scalar(Scalar::BoltKnockDamagePerSpeed)
}

pub fn bolt_knock_stagger() -> u16 {
    oven::scalar(Scalar::BoltKnockStagger) as u16
}

/// How much of the closing speed a caught fighter is pushed with.
pub fn bolt_knock_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BoltKnockPush))
}

// The fire bolt: what leaves a pillar the beam was aimed through. The one
// thing she throws that has a speed, and the only part of the auto that can
// be dodged after it is thrown.

/// How fast it flies. Fast enough that it is a poke rather than a lob -- it
/// crosses the arena in about a second and is not meaningfully led.
pub fn fire_bolt_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FireBoltSpeed))
}

/// How far it gets before it is spent. A distance rather than a lifetime, so
/// retuning the speed does not silently retune the range with it.
pub fn fire_bolt_range() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FireBoltRange))
}

/// How thick it is. Small: a bolt you can walk out of the way of.
pub fn fire_bolt_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FireBoltRadius))
}

/// Low to middling -- more than the beam's own poke, far less than anything
/// she commits frames to.
pub fn fire_bolt_damage() -> i32 {
    oven::scalar(Scalar::FireBoltDamage)
}

/// A little stagger, unlike the beam, which has none. The bolt is the part of
/// the auto that had to be earned by putting a pillar down first.
pub fn fire_bolt_stagger() -> u16 {
    oven::scalar(Scalar::FireBoltStagger) as u16
}

pub fn fire_bolt_blockstun() -> u16 {
    oven::scalar(Scalar::FireBoltBlockstun) as u16
}

pub fn fire_bolt_knockback() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FireBoltKnockback))
}

// Cataclysm: the heavy, on right click. See `crate::effects::EffectKind::FireTornado`
// for what a fire pillar becomes, and `crate::debris` for what a structure
// scatters into. Neither invents a hitbox of its own where an existing one
// already answers the question -- the tornado ticks and is stood in exactly
// like the pillar it was, and the debris is thrown along the beam's own line.

/// How fast a loosed pillar crosses the arena. Visibly faster than a walk, so
/// outrunning one head-on is not an option -- stepping off its line is.
pub fn tornado_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TornadoSpeed))
}

/// Acceleration toward the tornado's own live centre for anyone caught inside
/// its pillar volumes, in the same units gravity is -- comparable in
/// strength, deliberately, so getting pulled in reads as a real force rather
/// than a nudge.
pub fn tornado_pull() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TornadoPull))
}

/// How long a loosed pillar can fly before it burns out on its own clock,
/// counted from the frame it was cut loose rather than from when it was
/// first planted -- see `Effect::tornado_pos` and `state::World::step_effects`.
/// Separate from how grown it is: growth is `pillar_life`'s question, answered
/// continuously from the moment it was planted, so a pillar cut loose late in
/// its life is already mature and one cut loose early keeps growing into
/// itself as it travels -- either way, this is only asking how much longer it
/// gets to exist once it starts moving.
pub fn tornado_travel_life() -> u16 {
    oven::scalar(Scalar::TornadoTravelLife) as u16
}

/// How fast each piece of a broken structure flies.
pub fn debris_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DebrisSpeed))
}

/// How far a piece travels before it burns out unspent -- a shotgun has a
/// falloff range, not an infinite one.
pub fn debris_range() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DebrisRange))
}

/// How fat a piece is for its own hit test.
pub fn debris_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DebrisRadius))
}

/// The cone's half-angle, in turns, from the beam's own line to the ring of
/// outer pieces -- see `crate::debris::blast`. The shotgun's spread, not its
/// damage falloff -- there is none of that, a piece hits for the same either
/// way.
pub fn debris_spread() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DebrisSpread))
}

/// Damage a single piece deals -- this, times however many pieces actually
/// connect, is what a close-range blast is worth over a far one.
pub fn debris_damage() -> i32 {
    oven::scalar(Scalar::DebrisDamage)
}

pub fn debris_stagger() -> u16 {
    oven::scalar(Scalar::DebrisStagger) as u16
}

pub fn debris_blockstun() -> u16 {
    oven::scalar(Scalar::DebrisBlockstun) as u16
}

pub fn debris_knockback() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DebrisKnockback))
}

// ---------------------------------------------------------------------------
// The Blood mage
//
// Everything she throws costs blood, and the cost is per move -- it is in the
// move table beside the damage, as is what share of a pool each move drinks.
// What is here is the *shape* of the things she puts into the world -- how tall
// the spike stands, how far the blade flies, how wide the arms of a Grasp open
// -- and the two halves of her mechanic: how grey behaves, and how a pool does.
// See `docs/design/blood-mage.md`.
// ---------------------------------------------------------------------------

/// How fast grey health fades, in points per second.
///
/// A rate rather than a lifetime on purpose: a large wound stays open longer
/// than a small one, and there is always a clock. The first number is the one
/// the design asks for -- a full committed cast's worth of grey (a Reap's cost)
/// survives one whole exchange, its startup to the end of its recovery plus a
/// dodge, before the fade has taken half of it. Too fast and the blade never
/// gets long enough to matter; too slow and it is "missing health makes you
/// stronger", which every berserk mechanic has already been.
pub fn grey_fade() -> i32 {
    oven::scalar(Scalar::GreyFade)
}

/// What the scythe's reach is multiplied by at a full bar of grey.
///
/// The one reach in the game allowed to scale with a bar, on the one condition
/// that the blade is drawn at the length it hits at -- `view/tests/kinematics.rs`
/// holds it to that. Half again as long is the first guess from the design:
/// enough to be read across the arena, which is the whole justification.
pub fn grey_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GreyReach))
}

/// What the scythe's damage is multiplied by at a full bar of grey. The same
/// curve as the reach, its own number.
pub fn grey_damage() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GreyDamage))
}

/// What the scythe's hit volume's radius is multiplied by at a full bar of
/// grey. The weapon is drawn at one size; the extra is drawn as essence, the
/// life force doing the swinging. A wider volume is an easier collection of
/// the pools it passes over, which is what rewards staying grey and pressing.
pub fn grey_width() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GreyWidth))
}

/// How many frames the Haemorrhage's bolt takes to cross its reach.
pub fn haemorrhage_flight() -> u16 {
    oven::scalar(Scalar::HaemorrhageFlight) as u16
}

/// The bolt's radius. Wider than the Bloodletter's blade on purpose: it is
/// the *easier* thing in a kit where everything else can miss.
pub fn haemorrhage_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HaemorrhageRadius))
}

/// How long a bleed runs, in frames.
pub fn bleed_lasts() -> u16 {
    oven::scalar(Scalar::BleedLasts) as u16
}

/// How often a bleed ticks, in frames. Each tick spills a pool under the
/// victim, so this is also how far apart the trail's pools are for a victim
/// walking away: at twelve frames and a walk of seven a second the pools land
/// under a metre and a half apart, inside a bare spike's eruption, so a spike
/// on one end of the trail runs the length of it.
pub fn bleed_tick() -> u16 {
    oven::scalar(Scalar::BleedTick).max(1) as u16
}

/// What each tick of a bleed takes.
pub fn bleed_damage() -> i32 {
    oven::scalar(Scalar::BleedDamage)
}

/// Where the sweep's **tip** begins, as a share of the blade's live reach.
///
/// The one piece of execution in the auto: the outer part of the blade hits
/// harder, and it is the part that reaches. Measured from the caster's feet
/// rather than from the hub, because the question a player asks is "how far
/// away were they", and the answer is the same whichever way the sweep is
/// tilted.
pub fn sweep_tip() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SweepTip))
}

/// What the tip of the sweep multiplies the damage by.
pub fn sweep_tip_damage() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SweepTipDamage))
}

/// The volume at which a pool is a full body's size.
///
/// A pool is a shadowy figure of the fighter it came out of, not a puddle: as
/// wide and as tall as a body at this much volume, and shrinking toward
/// `pool_least` as it drains. A Reap's worth, so one committed hit leaves a
/// whole figure and a sweep leaves a small one.
pub fn pool_full() -> i32 {
    oven::scalar(Scalar::PoolFull).max(1)
}

/// The smallest a pool is drawn and tested at, as a share of a body. A pool
/// that shrank to nothing before it drained would be a heal you cannot see.
pub fn pool_least() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PoolLeast))
}

/// How fast a pool drains, in volume per second.
///
/// Litres a second rather than seconds a pool, so a big pool outlives a small
/// one. This is the counterplay knob: a mobile opponent leaves small pools far
/// apart, and by the time she has forced anybody onto one it has gone.
pub fn pool_drain() -> i32 {
    oven::scalar(Scalar::PoolDrain)
}

/// How many pools one Blood mage can have on the floor. Past it her oldest
/// makes way (2026-10-19; it used to be the new blood that merged into her
/// newest, so a long fight stopped making stains where blood was spilled).
pub fn pool_cap() -> usize {
    oven::scalar(Scalar::PoolCap).clamp(1, crate::effects::MAX_EFFECTS as i32) as usize
}

/// How high above a pool the crosshair may be and still count as on it, for
/// the blink: the pool's disc is the width, and this is the slack standing on
/// it. The Reaver's `shadow_lock_cone`, pointed at a puddle instead of a
/// body; separate because a disc on the floor and a standing figure are not
/// the same shape to aim at. See `aim::pointing_at_disc`.
pub fn pool_lock() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PoolLock))
}

/// How long the spike's eruption stands out of the floor. Cosmetic and
/// gameplay at once: the launch and the slow land on its first frame, and the
/// rest is the thing you can see from across the arena.
pub fn spike_erupt() -> u16 {
    oven::scalar(Scalar::SpikeErupt) as u16
}

/// How wide a spike cast on a pool erupts, per square root of the pool's
/// volume: the bigger the pool, the bigger the eruption. Sized by the volume
/// rather than by the pool's own radius, which is a body's width at most --
/// the eruption is the pool spent all at once, and a Reap's worth of blood
/// coming up out of the floor covers more than one figure's footprint.
pub fn erupt_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EruptRadius))
}

/// How tall the eruption stands, against `spike_height` for a bare spike.
pub fn erupt_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EruptHeight))
}

/// What the eruption multiplies the spike's damage by. The other half of what
/// makes a spike on a pool the payoff placement rather than the same spike.
pub fn erupt_damage() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EruptDamage))
}

/// How tall the black spike stands out of the ground.
///
/// Cosmetic and gameplay at once, and the reason it is a number rather than a
/// constant in the renderer: the spike is the tell. A field that is only a
/// stain on the floor is one you do not see until you are standing in it, which
/// makes a placement ability into a trap, and the class wants you to look at
/// the thing and decide to walk around it.
pub fn spike_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpikeHeight))
}

/// Frames the Bloodletter takes to fly out and come all the way home.
///
/// The whole flight, both passes. Half of it is the way out.
pub fn bloodletter_flight() -> u16 {
    oven::scalar(Scalar::BloodletterFlight) as u16
}

/// How fat the blade is. Small: it is a thrown knife, not a wave.
pub fn bloodletter_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BloodletterRadius))
}

/// Frames the Grasp's four arms take to open and converge.
pub fn grasp_flight() -> u16 {
    oven::scalar(Scalar::GraspFlight) as u16
}

/// How far off the centre line the arms bow at their widest.
///
/// The reason the ability is not just four copies of one skillshot: they leave
/// as a cone and arrive as a point, so the volume they sweep is a lens rather
/// than a line, and standing anywhere inside it gets you clipped by one or two.
/// All four is a much smaller place to be, which is what makes the root a read.
pub fn grasp_spread() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GraspSpread))
}

/// How fat one arm is.
pub fn grasp_arm_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GraspArmRadius))
}

/// Frames the arms hold somebody still before they start pulling.
///
/// The front of the hold rather than a separate state: you are caught, and for
/// a moment nothing else happens. It is what stops the haul reading as a
/// teleport, and it is the window the caster spends starting whatever is
/// supposed to meet them.
pub fn grasp_bind() -> u16 {
    oven::scalar(Scalar::GraspBind) as u16
}

/// How big the aim marker is drawn. Presentation, and a knob because a marker
/// you cannot pick out of the arena is the same as no marker.
pub fn grasp_mark() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GraspMark))
}

/// How fast anything that grabs hauls its catch in, in metres per second.
///
/// Fast, and finite. A blink reads as the game moving somebody for you; a haul
/// you can watch is a thing that happened to them, and it is the difference
/// between the ability landing and the ability *looking* like it landed. One
/// knob for every grab in the game, because it is a property of being dragged
/// rather than of the thing doing the dragging.
///
/// **Raised with the Grasp's reach on 2026-09-17**, and `feel.rs` is what
/// noticed: the hold is a fixed number of frames and the haul has to cover the
/// whole reach inside it, so lengthening the throw without this drops a
/// full-range catch halfway home -- standing in mid-air, mid-drag, suddenly
/// able to walk. Invisible at short range and total at long range, which is the
/// worst way for a number to be wrong.
pub fn reel_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ReelSpeed))
}

/// What a Blood mage's damage is multiplied by against something that cannot
/// move -- rooted, staggered, held, or a creature on its side.
///
/// The class's damage identity, and the reason its root is a setup rather than
/// a small reward. See `class::Class::preys_on_the_disabled` for which classes
/// it applies to and `state::Player::disabled` for what counts.
pub fn disabled_damage_mul() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DisabledDamageMul))
}

/// How far below the horizon a melee swing stays level.
///
/// The camera sits above the shoulder, so looking *at* someone standing at your
/// own height means looking slightly down at them. Without a dead zone a swing
/// that followed the camera would tilt into the floor every time you fought
/// anybody. Inside it the swing is the standard arc in front of the body;
/// outside it, up or down by whatever is left over. Degrees, because that is
/// how the rest of the camera's angles are written. See `crate::aim::swing_path`.
pub fn swing_level_to() -> i32 {
    oven::scalar(Scalar::SwingLevelTo)
}

/// How far to either side of a swing's own line a short body still counts as
/// the thing it is swung at (metres, past the body's own half-width). See
/// `crate::aim::swing_stands`.
pub fn swing_band() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SwingBand))
}

// ---------------------------------------------------------------------------
// The creatures
//
// Each species' numbers are its own now: the ones every creature has are read
// through `species::Species` (see `species/common.rs`), and the ones only it
// has are declared in its own file. What is left here is what riding any of
// them costs.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Riding
// ---------------------------------------------------------------------------

/// How close a falling body has to be to a mountable face to land on it.
pub fn mount_snap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MountSnap))
}

/// How far you may overhang the edge of a part before you are off it, as a
/// fraction of your own width.
pub fn edge_grace() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EdgeGrace))
}

/// **The buck.** Acceleration of the surface under your feet, above which you
/// come off it. Not a flag on a move: a move that whips the tail throws whoever
/// is on the tail and does nothing to somebody on the shoulder, and nobody had
/// to write that down.
pub fn grip() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::Grip))
}
/// Crouching multiplies grip. The answer to a shake that is neither "dodge" nor
/// "leave", and a real decision because bracing costs you the attack you were
/// about to throw.
pub fn brace_grip() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BraceGrip))
}

/// What being thrown off does to you.
pub fn throw_kick() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrowKick))
}
pub fn throw_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrowLift))
}
pub fn throw_stun() -> u16 {
    oven::scalar(Scalar::ThrowStun) as u16
}

/// **What a buck costs you.**
///
/// Nothing the creature throws can reach its own back, so a rider is safe from
/// every hitbox it has -- which would make the back a room you sit in if losing
/// your grip were free. It is not: you came off four and a half metres of
/// animal, helpless, and you land.
///
/// It is also what makes the two answers to a buck worth knowing. Bracing and
/// jumping both cost something -- the attack you were about to throw, or the
/// read you have to get right -- and neither is worth paying for unless the
/// alternative has a price.
pub fn throw_damage() -> i32 {
    oven::scalar(Scalar::ThrowDamage)
}

/// Frames after landing before the grip test starts. You get a moment to plant
/// your feet; without it the first frame aboard looks like an enormous
/// acceleration, because it is.
pub fn mount_settle() -> u16 {
    oven::scalar(Scalar::MountSettle) as u16
}

/// Walking speed on the creature's back, as a fraction of the ordinary one.
pub fn rider_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RiderSpeed))
}

/// **The cap on what a jump off the creature carries with it.**
///
/// A leap takes the surface's own velocity, which is what makes stepping off
/// the back of a charging animal a real option. Uncapped, it also makes
/// *jumping the shake* impossible: the back is whipping sideways at forty
/// metres a second on the frame you leave it, so the answer to a buck would be
/// to get flung slightly further away by choice.
///
/// You can only take with you as much momentum as you had time to push off
/// against, so the carry is capped. That single line is what turns the shake
/// from a thing you brace through into a thing you can read and hop -- and
/// getting the timing wrong still throws you, because a late jump is a jump
/// that never left the ground. See `docs/design/monsters.md` §3.
pub fn leap_carry() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeapCarry))
}

/// A step you can walk up rather than having to jump.
///
/// The creature is terrain, not a set of ledges: a rider who walks into a
/// mountable face this close above their feet is put on top of it instead of
/// stopped by it, which is what every platformer does and what lets a climb
/// that starts at the tail reach the ridge.
pub fn step_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StepUp))
}

// ---------------------------------------------------------------------------
// The Elementalist, off the ground
// ---------------------------------------------------------------------------
//
// Three moves, and everything that is not a frame count is here. What *is* a
// frame count -- startup, active, recovery, the hang -- stays in the move
// table, along with the two things the shots take from their own row: how far
// they reach and how thick they are. A second copy of either would only be a
// number the frame table could disagree with, which is the same argument the
// beam's own range makes above.
//
// See `docs/design/kits/elementalist.md` and `crate::gust`.

/// How fast the Air bolt travels.
///
/// Slower than a fire bolt on purpose: the fire bolt is the payoff for putting
/// a pillar between you and somebody, and this is the shot she throws
/// constantly. A poke you can see coming is a poke you can answer, which is
/// what makes throwing it a decision rather than a reflex.
pub fn air_bolt_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBoltSpeed))
}

/// How fast the Gale disc travels.
///
/// Half the Air bolt's, and the slowest thing she throws. It has to be walked
/// away from: a disc that grows into a real hit at the far end of its travel
/// is only a decision if the target has time to decide.
pub fn gale_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GaleSpeed))
}

/// How big the Gale is as it leaves her hand, as a share of the size it
/// reaches at the end of its travel.
///
/// The move table's `radius` is the far end; this is the near one. What it
/// buys is the whole of the move's spacing: damage and knockback ride the same
/// fraction, so a disc caught at point-blank range is a puff of air and one
/// caught at the tip is the heaviest shove in the kit. The same inversion
/// Flame spitter is written around -- see the kit -- and the opposite of every
/// other projectile in the game.
pub fn gale_start() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GaleStart))
}

/// How far the Gale has to travel to be all of itself.
///
/// **Not its reach, and that is the point.** How far a shot goes and how
/// quickly it comes up to size are two decisions, and one number for both means
/// every change to the range silently retunes the growth: double the reach and
/// the disc is half as big everywhere a fighter actually stands. Past this it
/// simply stays full size for the rest of its flight, which is the shape a
/// thrown disc has anyway -- it opens, and then it is open.
pub fn gale_grow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GaleGrow))
}

/// How fast Landfall drives her at the floor once the wind-up is spent.
///
/// Fast enough that the plunge reads as a commitment rather than a fall, and
/// slow enough that it is a *descent* somebody can hit her out of -- which is
/// most of what the move is. From the top of her jump it lasts about as long
/// again as the hang did.
pub fn landfall_dive() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LandfallDive))
}

/// How far in front of her the Landfall stone comes up.
///
/// A distance rather than a reach, and the only placement in the class the
/// crosshair does not decide: she is arriving, not aiming. Just past a body
/// radius plus a stone's, so the slab stands clear of where she lands rather
/// than shoving her off her own arrival. See `aim::planted_ahead`.
pub fn landfall_ahead() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LandfallAhead))
}

/// How long the Landfall stone takes to come out of the floor.
///
/// Well under `structure_rise`, and that is the point: an ordinary stone is
/// raised and the rise is its telegraph, while this one is *driven* up by a
/// body hitting the ground and has already been telegraphed by the plunge
/// that put it there. The two phases still come off the same curve, so the
/// churn and the eruption move with it -- see `crate::stones`.
pub fn landfall_rise() -> u16 {
    oven::scalar(Scalar::LandfallRise).max(1) as u16
}

/// How far above the floor the Landfall stone throws what it erupts under,
/// in turns.
///
/// An eighth of a turn is forty-five degrees: up and away in equal measure. A
/// slab levered out of the ground at an angle throws you along the angle, so
/// this is a push *and* a pop rather than either on its own -- and pointing it
/// away from her is what makes the move a way of clearing the space she has
/// just landed in.
pub fn landfall_tilt() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LandfallTilt))
}

/// How hard the Landfall stone's eruption throws whoever is standing over it.
///
/// An ordinary eruption does damage and a stagger and leaves you where you
/// were. This one adds the shove, along the angle above. The damage and the
/// stagger are still `stone_erupt_damage` and `stone_erupt_stagger` -- it is
/// the same eruption, leaning.
pub fn landfall_erupt() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LandfallErupt))
}

// --- Fire in the air: the Cinder spray, and what a lit shot is worth -------
//
// v2 of the class, 2026-09-30. The air row was three projectiles that met
// nothing she built; this is what they fly through. See
// `docs/design/elementalist-v2.md` and `crate::gust::Gale::Ember`.

/// How fast the Cinder spray's ember flies before it bursts.
///
/// Slower than the Air bolt: it is not a shot, it is a thing thrown to a
/// place, and the place is where the crosshair's range sphere puts it.
pub fn cinder_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CinderSpeed))
}

/// The radius of the cloud a Cinder spray bursts into -- the ball a shot has
/// to fly through to come out lit, and the patch it burns on the floor.
pub fn embers_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EmbersRadius))
}

/// How long a cloud of embers hangs. A couple of seconds: long enough to fly
/// a shot through on purpose, short enough that the air is not on fire for
/// the rest of the round.
pub fn embers_life() -> u16 {
    oven::scalar(Scalar::EmbersLife).max(1) as u16
}

/// What standing in a cloud costs per tick. Gentle: the cloud is for lighting
/// things, and the burn is what makes standing in it a mistake rather than
/// what kills anybody.
pub fn embers_damage() -> i32 {
    oven::scalar(Scalar::EmbersDamage)
}

/// The radius of the burst a **lit** shot leaves where it lands -- the small
/// explosion, as a smaller cloud of the same kind.
pub fn lit_burst_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LitBurstRadius))
}

/// How much more a shot that flew through fire deals, as a share of its own
/// row's damage.
pub fn lit_bonus() -> Fx {
    Fx::ratio(oven::scalar(Scalar::LitBonus).clamp(0, 100), 100)
}

/// How hard the Gale shoves a stone it passes, as a multiple of the beam's own
/// kick speed, before the disc's swell is applied. Zero switches the shove off.
pub fn gale_stone_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GaleStonePush))
}

// --- The charges: the Strike, Fissure's crack, and the ground it leaves -----
//
// See `moves::Charge` and `docs/design/elementalist-v2.md` §"The charges".

/// How long rough terrain stays broken.
pub fn rough_life() -> u16 {
    oven::scalar(Scalar::RoughLife).max(1) as u16
}

/// What share of their speed a fighter keeps while crossing rough terrain.
pub fn rough_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoughSlow))
}

/// How far either side of the crack's line the ground is broken.
pub fn rough_width() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoughWidth))
}

/// What a full Strike is worth against the burn it replaces.
///
/// One is the honest number: a full hold concentrates the pillar's whole burn
/// into one hit and nothing more. Above it a full hold is a free upgrade;
/// below it a trap. The harness pins the ratio; a person picks the value.
pub fn strike_worth() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StrikeWorth))
}

/// The whole burn a fire pillar would deal to somebody who stood in it for
/// its whole life -- what a full Strike concentrates into one hit.
pub fn pillar_burn_total() -> i32 {
    let ticks = (pillar_life() / effect_tick_frames().max(1)) as i32;
    pillar_damage() * ticks
}

// --- Air on her body: the two drafts and the two bursts --------------------
//
// See `moves::elementalist::UPDRAFT` and `DOWNDRAFT`, and
// `docs/design/elementalist-v2.md` §"Updraft and Downdraft".

/// How wide the column is, from her centre.
pub fn draft_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DraftRadius))
}

/// How tall the column is: a body is in it by its feet, up to here.
pub fn draft_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DraftHeight))
}

/// How long either column blows after the cast. What "landing while it is
/// still blowing" means, for the Downdraft.
pub fn draft_life() -> u16 {
    oven::scalar(Scalar::DraftLife).max(1) as u16
}

/// The vertical speed an Updraft hands everybody in it, her included. Each
/// class's own gravity then decides how high that goes.
pub fn updraft_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::UpdraftLift))
}

/// The vertical speed an Updraft hands a stone in it.
pub fn updraft_stone_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::UpdraftStoneLift))
}

/// The downward speed a Downdraft drives her and everything airborne in it at.
pub fn downdraft_drive() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DowndraftDrive))
}

/// How far the air ring reaches from her feet.
pub fn air_ring_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirRingRadius))
}

/// How hard it shoves everybody inside it, outward.
pub fn air_ring_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirRingPush))
}

/// The brief stagger the shove needs. A fighter free to act sets his own
/// velocity from the stick every frame, which would erase the shove before
/// it moved him; a few frames of not being free is what lets it land.
pub fn air_ring_stagger() -> u16 {
    oven::scalar(Scalar::AirRingStagger) as u16
}

/// How long the ring is drawn after its one shove.
pub fn air_ring_life() -> u16 {
    oven::scalar(Scalar::AirRingLife).max(1) as u16
}

/// How fast the ring of fire races outward.
pub fn fire_ring_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FireRingSpeed))
}

/// How far it gets before it is spent.
pub fn fire_ring_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FireRingReach))
}

/// How thick the ring is, from its live radius: a body inside this band of it
/// is in the fire.
pub fn fire_ring_width() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FireRingWidth))
}

pub fn fire_ring_damage() -> i32 {
    oven::scalar(Scalar::FireRingDamage)
}

pub fn fire_ring_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FireRingPush))
}

pub fn fire_ring_stagger() -> u16 {
    oven::scalar(Scalar::FireRingStagger) as u16
}

// --- Fire on earth, and the two Quakes --------------------------------------

/// How long a stone burns once lit.
pub fn lit_stone_life() -> u16 {
    oven::scalar(Scalar::LitStoneLife).max(1) as u16
}

/// What standing on a lit stone costs per tick.
pub fn lit_stone_burn() -> i32 {
    oven::scalar(Scalar::LitStoneBurn)
}

/// How wide the shaking patch is.
pub fn quake_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuakeRadius))
}

/// How long it shakes before it erupts. All telegraph, which is the point.
pub fn quake_shake() -> u16 {
    oven::scalar(Scalar::QuakeShake).max(1) as u16
}

/// The stagger a mover in it takes, once.
pub fn quake_stagger() -> u16 {
    oven::scalar(Scalar::QuakeStagger) as u16
}

/// Below this flat speed a body counts as standing still, and the shake
/// leaves it alone.
pub fn quake_still_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuakeStillSpeed))
}

/// What the eruption deals to everyone in the patch when the shake ends.
pub fn quake_damage() -> i32 {
    oven::scalar(Scalar::QuakeDamage)
}

/// How hard the eruption shoves them outward.
pub fn quake_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuakePush))
}

// --- The dodge into a stone ------------------------------------------------

/// How far away a stone may stand for a dodge at it to break through it.
/// About what a dodge covers: the dodge has to carry her into it.
pub fn break_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreakReach))
}

/// How far off a stone's middle the crosshair may sit and still count as
/// on it. The Reaver's dash has the same kind of slack for her shadow.
pub fn break_lock() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreakLock))
}

// --- The step, the diagonal, and going up with them ------------------------

/// How many frames before the hitbox a stepping move starts driving the body.
///
/// Shared across the whole roster, because the **shape** of a step is a rule and
/// only its size is a per-move decision: every stepping move drives for this many
/// frames and then the frame its hitbox appears on, so the feet always arrive
/// with the weapon rather than some frames before or after it. A long distance
/// over that fixed window is a dash and a short one is a step, which is why
/// [`crate::moves::Move::step`] is one number rather than two.
///
/// The run-up is what stops a step being a teleport on the frame of contact: the
/// body is already travelling when the weapon lands, which is the whole of what
/// "the body goes with it" looks like from the other side.
pub fn step_lead() -> u16 {
    oven::scalar(Scalar::StepLead) as u16
}

/// How far a diagonal cut's plane is rolled off the vertical, in turns.
///
/// Zero is [`crate::moves::Plane::Upright`] and a quarter turn is
/// [`crate::moves::Plane::Flat`], so this slider's two ends are the other two
/// planes and everything interesting is in the middle. An eighth of a turn is
/// corner to corner: the head starts as far to the side as it does above, which
/// is what makes the cut own the width of the front *and* the height of a body
/// instead of choosing.
///
/// **One magnitude, two mirrored cuts.** The sign lives in
/// [`crate::moves::Plane::Diagonal`]'s own hand, the same way the Dual mage's
/// two wings share one span -- so a tuner cannot roll the sword's first cut and
/// forget its second.
pub fn cut_roll() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CutRoll))
}

/// What the hammer finisher's knock-up is multiplied by when the Champion jumps
/// into it.
///
/// Above one, and the whole of what the decision buys: the finisher throws them
/// up either way, and electing to go with them throws them *higher* as well as
/// putting you there to meet them. See `state::going_up_with_them`.
pub fn hammer_leap_launch() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HammerLeapLaunch))
}

/// The Champion's own upward speed on the frame that finisher connects, when the
/// jump was pressed during it.
///
/// Paid **on contact**, not on the press, which is the same rule the aerial
/// fan's shove follows and for the same reason: a whiffed finisher that still
/// launched you into the air would be a free escape attached to the most
/// punishable move in the kit. You go up because it landed.
pub fn hammer_leap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HammerLeap))
}

// ---------------------------------------------------------------------------
// The Dual mage's depth curve
// ---------------------------------------------------------------------------
//
// The class's founding idea: **power scales continuously with the bar of the
// force a move is made of.** Two numbers describe the whole of it, and one
// function reads them -- `state::depth`, through `dual::depth_at` -- so that "a
// cast from a full bar is a bigger cast" is one rule rather than a thing each
// ability remembers to do. See `docs/design/dual-mage.md`.

/// What a cast from an empty bar is worth, as a multiplier.
///
/// **Below one, and it has to be.** A bar she has not goaded is a being she has
/// not fed, and the only way to say that in numbers is to make an empty bar
/// cost her something. Everything she throws from empty comes out thin.
///
/// Six tenths, and the ceiling is fourteen tenths: the first pass was half to
/// double, and a Judgement from a full bar was forty per cent of a health bar.
/// The spread is narrower now, and the base damage came down with it -- see
/// benchmarks B1 to B3 in `docs/design/dual-mage.md`.
pub fn depth_floor() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DepthFloor))
}

/// And what the same cast is worth from a full bar.
///
/// Above one, by as much as a full bar is meant to be frightening. The gap
/// between this and [`depth_floor`] is the reason to goad; the hill between
/// the two bars is the reason not to goad one of them alone.
pub fn depth_ceiling() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DepthCeiling))
}

/// How much of the depth curve the **size** of a volume takes, as a percentage.
///
/// Damage always rides the whole curve. Whether a deep cast is also *bigger* is
/// a separate question with a separate answer, because the two are different
/// kinds of threat: more damage is worse to be hit by, more radius is harder to
/// not be hit by. A hundred is the two moving together.
///
/// The two autos never grow whatever this says -- see
/// `moves::dual::is_an_auto`, which is where that exemption is declared and
/// why.
pub fn depth_size() -> Fx {
    Fx::ratio(oven::scalar(Scalar::DepthSize), 100)
}

/// How much of its own bar a major spends: the whole of it, as tuned
/// (2026-10-12). The reward for having built -- a major is worth the bar it was
/// thrown from, read before this -- and the way out of a runaway, which is the
/// high bar climbing. It pushed the bar further than anything else until the
/// owner asked for the majors to spend it.
pub fn meter_finisher_push() -> i32 {
    oven::scalar(Scalar::MeterFinisherPush)
}

/// What the sweet spot multiplies the shove by.
pub fn orb_sweet_shove() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::OrbSweetShove))
}

/// What Sweep's **dark** form leaves on whoever it caught: their walking speed,
/// as a multiplier.
///
/// Sweep is one move with two answers rather than two moves, because the shape
/// is the same either way -- both arms across the whole front, driven from the
/// hips. What changes is what happens to the people it caught: light throws
/// them off their feet, dark takes their legs out from under them in the other
/// sense. The light form spends the move's own `knockback` and `launch`; the
/// dark form spends this and [`sweep_heal`].
pub fn sweep_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SweepSlow))
}

/// And what the dark form gives her back, per target caught.
///
/// Per target rather than a share of the damage, which is the point of it being
/// the panic button: a Sweep that catches two people is worth twice as much as
/// one that catches one, so the answer to being swarmed is the same move as the
/// answer to being cornered.
pub fn sweep_heal() -> i32 {
    oven::scalar(Scalar::SweepHeal)
}

/// How wide the light Lance's burst is where the line ran out.
pub fn lance_burst_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LanceBurstRadius))
}

/// What that burst deals.
///
/// More than the line that carried it, and deliberately: the line is the
/// delivery and the burst is the ability. That is what makes it a thing you aim
/// *past* somebody -- the far end of the throw is where the damage is, so
/// landing it means picking a point behind them rather than on them.
pub fn lance_burst_damage() -> i32 {
    oven::scalar(Scalar::LanceBurstDamage)
}

/// And how long it hangs there.
pub fn lance_burst_life() -> u16 {
    oven::scalar(Scalar::LanceBurstLife) as u16
}

/// How long the dark Lance's tether can hold, at most.
pub fn tether_life() -> u16 {
    oven::scalar(Scalar::TetherLife) as u16
}

/// What it takes out of whatever it caught, per tick.
pub fn tether_drain() -> i32 {
    oven::scalar(Scalar::TetherDrain)
}

/// How far the two of them may get apart before the line parts.
///
/// **The whole cost of the ability.** A drain that held at any range would be a
/// ranged class's tool on a melee class's kit; breaking on distance is what
/// keeps her standing next to the thing she is draining, which is exactly where
/// a fragile body does not want to be. It is the same argument as autoing back
/// toward centre, made by a different ability.
pub fn tether_leash() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TetherLeash))
}

/// How wide the field Judgement leaves is.
pub fn judgement_field_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::JudgementFieldRadius))
}

/// What that field deals per tick. Low: the strike is the damage, and the field
/// is the ground it leaves behind.
pub fn judgement_field_damage() -> i32 {
    oven::scalar(Scalar::JudgementFieldDamage)
}

/// And how long it lasts before the depth curve gets hold of it.
pub fn judgement_field_life() -> u16 {
    oven::scalar(Scalar::JudgementFieldLife) as u16
}

/// How fast she moves while standing in her own field.
///
/// The kit's "moving through it grants you speed", which is the half of the
/// field that is for her rather than against them. Above one: the field is a
/// place she wants to be, so that a Judgement thrown at somebody's feet is also
/// a Judgement thrown at her own next few seconds.
pub fn judgement_field_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::JudgementFieldSpeed))
}

/// Light catches a fighter this far under their last footing (`crate::catch`).
pub fn catch_drop() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CatchDrop))
}
pub fn catch_draw() -> u16 {
    oven::scalar(Scalar::CatchDraw) as u16
}
pub fn catch_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CatchSpeed))
}
pub fn lift_ease() -> u16 {
    oven::scalar(Scalar::LiftEase) as u16
}
pub fn lift_back() -> u16 {
    oven::scalar(Scalar::LiftBack) as u16
}
pub fn lift_over() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LiftOver))
}
pub fn catch_gate() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CatchGate))
}
pub fn catch_round() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CatchRound))
}
pub fn catch_under() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CatchUnder))
}
pub fn catch_turn() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CatchTurn))
}

/// A fall is free up to this many metres. See `state::Player::fall_over`.
pub fn fall_free() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FallFree))
}

/// Damage for every metre a fall goes past [`fall_free`].
pub fn fall_per_metre() -> i32 {
    oven::scalar(Scalar::FallPerMetre)
}

/// A landing slower than this takes half a fall's damage: the Dual mage's
/// slow fall, dropped from a height she did not climb to herself.
pub fn fall_soft() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FallSoft))
}

/// How fast the eye's ceiling rises per metre outside a hanging solid's
/// footprint. See `arena::Arena::ceiling_near`.
pub fn eye_ceiling_slope() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EyeCeilingSlope)).max(Fx::ZERO)
}

/// How far under a ceiling the eye is held. See `camera::eye_under`.
pub fn eye_under_ceiling() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EyeUnderCeiling))
}

// ---------------------------------------------------------------------------
// The Elementalist on three clicks, 2026-10-09
// ---------------------------------------------------------------------------
//
// See `docs/design/exploration/0008_elementalist_on_three_clicks.md`.

/// The Air ball's radius on a tap: where a ball let go at once starts.
pub fn air_ball_radius_tap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBallRadiusTap)).max(Fx::ratio(1, 10))
}

/// The Air ball's radius at the longest hold.
pub fn air_ball_radius_full() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBallRadiusFull)).max(air_ball_radius_tap())
}

/// How fast a tapped ball travels.
pub fn air_ball_speed_tap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBallSpeedTap)).max(Fx::ZERO)
}

/// How fast a fully held ball travels. Between the two, the speed follows the
/// size, so a bigger ball is a faster one -- and since it also lasts longer,
/// how far it goes grows with the square of how big it was let go.
pub fn air_ball_speed_full() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBallSpeedFull)).max(air_ball_speed_tap())
}

/// How fast a travelling ball shrinks, in metres of radius a second. Steady,
/// so how long a ball lasts is its size at the release over this, and anybody
/// looking at it can read how far it will go.
pub fn air_ball_shrink() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBallShrink)).max(Fx::ratio(1, 100))
}

/// The smallest a ball can be and still hold a body. Below it, whatever it was
/// carrying drops out with the ball's speed and the ball goes on empty.
pub fn air_ball_holds() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBallHolds)).max(Fx::ZERO)
}

/// How much faster a ball shrinks while it carries somebody: carrying is paid
/// for, which is the answer 0008 leans to on a charge that moves her.
pub fn air_ball_carried_shrink() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBallCarriedShrink)).max(Fx::ONE)
}

/// How long a Fire carpet hangs where she laid it.
pub fn carpet_life() -> u16 {
    oven::scalar(Scalar::CarpetLife).max(1) as u16
}

/// How long the pillar a full Strike spent is still seen, shooting up and
/// gone: always less than a burn tick, so it never burns. See `World::advance`
/// where the Strike spends the pillar.
pub fn strike_flash() -> u16 {
    oven::scalar(Scalar::StrikeFlash).max(1) as u16
}

/// How fast a Fire carpet comes down while it hangs, in metres a second.
/// Each end stops on the floor under it. See `state::World::sink_the_carpet`.
pub fn carpet_sink() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CarpetSink)).max(Fx::ZERO)
}

/// How far in front of her the carpet starts, along her look.
pub fn carpet_ahead() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CarpetAhead)).max(Fx::ZERO)
}

/// What the Fire carpet burns for on each damage tick. A number of its own,
/// as the pillar's and the cloud's are: the move that lays it hits nobody.
pub fn carpet_damage() -> i32 {
    oven::scalar(Scalar::CarpetDamage).max(0)
}

/// What a Thermal throws her up at: an Updraft that shares space with her own
/// fire.
pub fn thermal_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThermalLift)).max(Fx::ZERO)
}

/// What a Thermal off a Fire carpet throws her along it at.
pub fn thermal_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThermalPush)).max(Fx::ZERO)
}

/// What the Updraft throws her up at when she casts it **from the floor**.
///
/// More than a jump, on purpose: a takeoff spent on the Updraft is the one
/// her trip will not have in the air, so it has to buy more than space alone
/// would. From the air it is the move's own `self_lift`, as before.
pub fn updraft_floor_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::UpdraftFloorLift)).max(Fx::ZERO)
}

/// The push along the way she is walking that the Updraft from the floor adds
/// to her run. Nothing when she is not steering: then it goes straight up.
pub fn updraft_floor_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::UpdraftFloorPush)).max(Fx::ZERO)
}

/// How many frames of the Fire carpet's recovery she must wait out before her
/// next move may cut the rest short. See `state::cancel_the_carpet`.
pub fn carpet_cancel_from() -> u16 {
    oven::scalar(Scalar::CarpetCancelFrom).max(0) as u16
}

/// How many frames the Fire carpet's cancel stays open. Miss it and the
/// recovery is paid in full. Zero turns the cancel off.
pub fn carpet_cancel_for() -> u16 {
    oven::scalar(Scalar::CarpetCancelFor).max(0) as u16
}

/// How many frames of the recovery of anything but a push she must wait out
/// before `Q` or `E` may cut the rest short. See `state::cancel_into_a_push`.
pub fn push_cancel_from() -> u16 {
    oven::scalar(Scalar::PushCancelFrom).max(0) as u16
}

/// What each Fire carpet after the first in one airtime hangs her for, as a
/// share of the one before. See `state::Player::carpets`.
pub fn carpet_hang_falloff() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CarpetHangFalloff))
}

/// How long the Fire fountain's wash burns where she took off.
pub fn fountain_life() -> u16 {
    oven::scalar(Scalar::FountainLife).max(1) as u16
}

/// How wide the Fire fountain's wash is.
pub fn fountain_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FountainRadius)).max(Fx::ratio(1, 10))
}

/// How many of the fountain's first frames are the burst: the move's own hit,
/// once per body, at the move's radius.
pub fn fountain_burst() -> u16 {
    oven::scalar(Scalar::FountainBurst).max(1) as u16
}

/// What the wash burns for on each damage tick after the burst.
pub fn fountain_damage() -> i32 {
    oven::scalar(Scalar::FountainDamage).max(0)
}

/// How much of her upward speed the earth jump's stone leaves with.
pub fn earth_stone_keep_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EarthStoneKeepUp)).max(Fx::ZERO)
}

/// How much of her run the earth jump's stone leaves with.
pub fn earth_stone_keep_flat() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EarthStoneKeepFlat)).max(Fx::ZERO)
}

/// The earth jump's stone falls at this share of the world's gravity, which is
/// gentler than she falls. It is what makes the two meet: a stone that left a little slower and falls a
/// little softer is under her again when she comes down, if she has not
/// changed her mind on the way.
pub fn earth_stone_gravity() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EarthStoneGravity)).max(Fx::ZERO)
}

/// How much bigger the earth jump is off a stone that shatters under her.
pub fn earth_shatter_jump() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EarthShatterJump)).max(Fx::ONE)
}

/// How fast a stone in the air is driven back into the ground when she
/// earth-jumps off it.
pub fn earth_meteor_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EarthMeteorSpeed)).max(Fx::ONE)
}

// ---------------------------------------------------------------------------
// The Blood mage on three clicks, 2026-10-09
// ---------------------------------------------------------------------------
//
// See `docs/design/exploration/0009_blood_mage_on_three_clicks.md`.

/// A held Blood nova or Blood jet takes one percent of her red every this
/// many frames: the hold is paid in blood as it goes.
pub fn blood_pays_every() -> u16 {
    oven::scalar(Scalar::BloodPaysEvery).max(1) as u16
}

/// How fast the Blood jet drives her along her aim while it is held.
pub fn jet_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::JetSpeed)).max(Fx::ZERO)
}

/// The least the jet lifts her, however level she aims it: a jet aimed at the
/// horizon still leaves the floor.
pub fn jet_least_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::JetLeastRise)).max(Fx::ZERO)
}

/// What the jet's wake deals for every frame it was held, over the move's own
/// damage.
pub fn jet_damage_per_frame() -> i32 {
    oven::scalar(Scalar::JetDamagePerFrame).max(0)
}

/// How long the Nail holds somebody it caught in the air.
pub fn nail_pin() -> u16 {
    oven::scalar(Scalar::NailPin).max(0) as u16
}

/// How long the Nail flies its reach.
pub fn nail_flight() -> u16 {
    oven::scalar(Scalar::NailFlight).max(1) as u16
}

/// How fast the Hook pulls her to what it caught.
pub fn hook_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HookSpeed)).max(Fx::ONE)
}

/// Does the Haemorrhage's bleed run on a creature? On since 2026-10-09: the
/// creature bleeds. A flag so the old answer can be played against the new.
pub fn bleed_on_creatures() -> bool {
    oven::scalar(Scalar::BleedOnCreatures) != 0
}

/// How far below her own footing a stone she did not point down at may land:
/// past an edge, a placement comes back toward her rather than falling to the
/// floor below. See `aim::kept_up`.
pub fn placement_drop() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PlacementDrop)).max(Fx::ZERO)
}

/// How fast an Air ball that has rolled off an edge sinks, carrying whoever
/// is in it, until it meets the floor.
pub fn air_ball_sink() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBallSink)).max(Fx::ZERO)
}

/// **The tilt** (2026-11-03): how many frames make one reading of her walk
/// for the Updraft thrown in the air. The push is the best share of any run
/// this long, round the press, that she held a direction -- so a tap is a
/// little and a held key is all of it. See `state::updraft_tilt`.
pub fn updraft_tilt_window() -> u32 {
    oven::scalar(Scalar::UpdraftTiltWindow).clamp(1, 30) as u32
}

/// How many frames before the Updraft's press the tilt starts reading her
/// walk: a key pressed a moment before the click still counts.
pub fn updraft_tilt_before() -> u32 {
    oven::scalar(Scalar::UpdraftTiltBefore).clamp(0, 16) as u32
}

/// The push the Updraft gives her in the air along the walk she held, in
/// metres a second, at a full tilt. A share of the tilt is that share of it.
pub fn updraft_air_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::UpdraftAirPush)).max(Fx::ZERO)
}

/// How fast Fissure's surge runs along its line, in metres a second.
pub fn surge_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SurgeSpeed)).max(Fx::ONE)
}

/// How much more than the move's own damage a full hold's surge deals: a
/// tap is the move's number, a full hold `1 +` this times it.
pub fn surge_damage_gain() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SurgeDamageGain)).max(Fx::ZERO)
}

/// The same for its knockback and its throw.
pub fn surge_knock_gain() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SurgeKnockGain)).max(Fx::ZERO)
}

/// How hard the surge throws somebody it strikes up, at a tap.
pub fn surge_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SurgeLift)).max(Fx::ZERO)
}

/// What a burning Air ball deals whoever it holds, on the tick.
pub fn wind_fire_burn() -> i32 {
    oven::scalar(Scalar::WindFireBurn).max(0)
}

/// What a burning Updraft or Downdraft deals each body in it, once.
pub fn draft_fire_burn() -> i32 {
    oven::scalar(Scalar::DraftFireBurn).max(0)
}

/// How fast A and D turn the Air ball she is riding, in turns a second.
pub fn air_ball_turn() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBallSteer)).max(Fx::ZERO)
}

/// What share of its size an Air ball keeps when it is knocked off a wall or
/// a stone.
pub fn air_ball_knock() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AirBallKnock)).clamp(Fx::ZERO, Fx::ONE)
}

/// How often a curse ticks: every stack on a body deals `curse_tick` and drains it to whoever laid it.
pub fn curse_every() -> u16 {
    oven::scalar(Scalar::CurseEvery).max(0) as u16
}

/// How long Binary's twin stars orbit her.
pub fn binary_orbits() -> u16 {
    oven::scalar(Scalar::BinaryOrbits).max(0) as u16
}

/// How long the Abyss's black sun pins, ticks and curses before it collapses.
pub fn abyss_life() -> u16 {
    oven::scalar(Scalar::AbyssLife).max(0) as u16
}

/// Presentation: how many frames a burst -- Judgement's outer columns, Apotheosis -- stays in the world after its one frame of hitting.
pub fn spell_flash() -> u16 {
    oven::scalar(Scalar::SpellFlash).max(0) as u16
}

/// The curse's one clock: a new stack resets it; when it runs out one stack goes and it starts again.
pub fn curse_fades() -> u16 {
    oven::scalar(Scalar::CurseFades).max(0) as u16
}

/// What one stack of a curse is worth when light purges it, before the curve and her power.
pub fn purge_damage() -> i32 {
    oven::scalar(Scalar::PurgeDamage).max(0)
}

/// How long a big enough purge staggers a fighter.
pub fn purge_stagger() -> u16 {
    oven::scalar(Scalar::PurgeStagger).max(0) as u16
}

/// What each stack of a curse deals on its tick, before her Dark power, all of it drained to her.
pub fn curse_tick() -> i32 {
    oven::scalar(Scalar::CurseTick).max(0)
}

/// What the Grasping shade and the Abyss leave a body's walking speed at while they hold it.
pub fn root_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RootSlow)).max(Fx::ZERO)
}

/// How often the Abyss lays a curse stack on everything under it.
pub fn abyss_curse_every() -> u16 {
    oven::scalar(Scalar::AbyssCurseEvery).max(0) as u16
}

/// How fast Descent drives her down its line.
pub fn descent_dive() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DescentDive)).max(Fx::ZERO)
}

/// How far along the line Shadowstep finds a cursed body; a clean one only as far as the row's reach.
pub fn shadowstep_cursed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowstepCursed)).max(Fx::ZERO)
}

/// What Equinox adds to its own lift at a full lower bar, in proportion below it: the most level mage jumps highest.
pub fn equinox_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EquinoxLift)).max(Fx::ZERO)
}

/// How fast the Plunge drives her down its line.
pub fn plunge_dive() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PlungeDive)).max(Fx::ZERO)
}

/// How far off straight down, in turns, the Plunge may be aimed: the edge of the cone `aim::plunge_dir` holds them in.
pub fn plunge_cone() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PlungeCone)).max(Fx::ZERO)
}

/// How far Gallows drives her, in metres (2026-10-18): the length of the
/// rise, and the reach the crosshair is read to (`aim::rise_dir`).
pub fn gallows_drive() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GallowsDrive)).max(Fx::ZERO)
}

/// The shallowest Gallows climbs, in turns above level: pointed level or
/// down, it drives up at this angle; pointed up steeper, where it points.
pub fn gallows_climb() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GallowsClimb)).max(Fx::ZERO)
}

/// What she keeps of the drive's speed once it is over, so a rise is a rise
/// of the drive's length rather than a launch that carries on past it.
pub fn gallows_kept() -> Fx {
    Fx::ratio(oven::scalar(Scalar::GallowsKept).clamp(0, 100), 100)
}

/// How long after a dash collects the shadow before she may send it again
/// (2026-10-18): the three moves on right click wait for it. Collecting it
/// any other way is the ordinary lockout's.
pub fn send_after_dash() -> u16 {
    oven::scalar(Scalar::SendAfterDash).max(0) as u16
}

/// What a dash jump keeps of the rise an ordinary jump and its hop would
/// give (2026-10-18): the dash jump nerfed with its carry,
/// [`dash_jump_keep`].
pub fn dash_jump_rise() -> Fx {
    Fx::ratio(oven::scalar(Scalar::DashJumpRise).clamp(0, 100), 100)
}

/// What each Fan's hang is worth against the one before it, compounding,
/// while she keeps throwing them (2026-10-18): on top of
/// [`air_stall_falloff`], and not reset by landing -- only by
/// [`fan_forget`] frames without one.
pub fn fan_falloff() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FanFalloff)).clamp(Fx::ZERO, Fx::ONE)
}

/// How long without throwing a Fan before the run of them is forgotten and
/// the next hangs in full.
pub fn fan_forget() -> u16 {
    oven::scalar(Scalar::FanForget).max(1) as u16
}

/// How long a sent shadow waits before it comes home on its own, from when it arrives. Every send starts it over (2026-10-12).
pub fn shadow_return() -> u16 {
    oven::scalar(Scalar::ShadowReturn).max(1) as u16
}

/// How close she has to stand to a waiting shadow to collect it -- and burst.
pub fn shadow_collect_within() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowCollectWithin)).max(Fx::ZERO)
}

/// What the burst deals each body it cuts as she collects her shadow.
pub fn burst_damage() -> i32 {
    oven::scalar(Scalar::BurstDamage).max(0)
}

/// How far round her the burst reaches, across the floor.
pub fn burst_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BurstRadius)).max(Fx::ZERO)
}

/// How long the burst is seen. It cuts each body once whenever it reaches them.
pub fn burst_life() -> u16 {
    oven::scalar(Scalar::BurstLife).max(1) as u16
}

/// How long the Whirl spins, from the throw.
pub fn whirl_lasts() -> u16 {
    oven::scalar(Scalar::WhirlLasts).max(1) as u16
}

/// How many frames apart the Whirl's cuts are: a body standing in it is cut once each.
pub fn whirl_every() -> u16 {
    oven::scalar(Scalar::WhirlEvery).max(1) as u16
}

/// How fast the Plunge's ring of shadow runs outward from where she lands.
pub fn shadow_ring_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowRingSpeed)).max(Fx::ZERO)
}

/// How far out the Plunge's ring runs before it is gone -- past the blade's own hit, which is the point of it.
pub fn shadow_ring_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowRingReach)).max(Fx::ZERO)
}

/// How thick the Plunge's ring is, either side of its radius.
pub fn shadow_ring_width() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowRingWidth)).max(Fx::ZERO)
}

/// What the Plunge's ring deals to each body it passes: a little, for the
/// feeling of the blow landing, not a second hit.
pub fn shadow_ring_damage() -> i32 {
    oven::scalar(Scalar::ShadowRingDamage).max(0)
}

/// How hard the Plunge's ring shoves a body outward.
pub fn shadow_ring_push() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowRingPush)).max(Fx::ZERO)
}

/// How long the Plunge's ring staggers a body it passes.
pub fn shadow_ring_stagger() -> u16 {
    oven::scalar(Scalar::ShadowRingStagger).max(0) as u16
}

/// How far above or below her waist the burst reaches: it is a disc, not a ball.
pub fn disc_thickness() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DiscThickness)).max(Fx::ZERO)
}

/// How wide the sweet spot at the end of the Reave is: a body this close to the middle of the blade's disc takes the sweet spot's damage.
pub fn reave_sweet() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ReaveSweet)).max(Fx::ZERO)
}

/// What the Reave's sweet spot is worth, as a multiple of the hit.
pub fn reave_sweet_damage() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ReaveSweetDamage)).max(Fx::ONE)
}

/// What the dash jump adds upward on top of an ordinary jump: the hop of the forward flip.
pub fn dash_jump_hop() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::DashJumpHop)).max(Fx::ZERO)
}

/// How long the forward flip out of a dash jump takes. Read by the renderer; kept in the snapshot so a rollback does not pop it.
pub fn dash_flip() -> u16 {
    oven::scalar(Scalar::DashFlip).max(1) as u16
}

/// The longest the dash to her shadow lasts, and so, with its speed, how far
/// it reaches. Its own knob since 2026-10-22: it was the dodge's length, and
/// the dodge grew.
pub fn shadow_dash_frames() -> u16 {
    oven::scalar(Scalar::ShadowDashFrames).max(1) as u16
}

/// How far apart, in turns, the blades of a fan are: the Tumble's down from the crosshair's line, the Fan's level either side of it.
pub fn thrown_spread() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrownSpread)).max(Fx::ZERO)
}

/// How fast thrown blades fly: the Shuriken, the Tumble and the Fan.
pub fn thrown_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrownSpeed)).max(Fx::ZERO)
}

/// **How far outside its room a hunt holds**: while anybody on their feet is
/// within this far past the room's footprint, the hunt goes on, creature and
/// all, and stepping back in finds it as it was. A step out of a door
/// mid-fight is not giving up; walking this far away is.
pub fn hunt_held_past() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HuntHeldPast)).max(Fx::ZERO)
}

/// **How long a range rests once beaten** before its creature is back
/// (`valley::ranges`, VALE-3: "after a while"), in frames.
pub fn range_rest_frames() -> u32 {
    (oven::scalar(Scalar::RangeRest).max(0) as u32).saturating_mul(crate::TICK_HZ)
}

/// Frames between one spent mark going off and the next.
pub fn mark_gap() -> u8 {
    oven::scalar(Scalar::MarkGap).clamp(1, 5) as u8
}

/// What the mark that fills a cash-in's tally, its fifth, adds instead.
pub fn mark_fifth() -> i32 {
    oven::scalar(Scalar::MarkFifth).max(0)
}

/// How fast the Battering ram carries him forward.
pub fn ram_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RamSpeed)).max(Fx::ZERO)
}

/// How much the Battering ram lifts him: low, because it goes along the floor.
pub fn ram_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RamLift)).max(Fx::ZERO)
}

/// How hard Rebound throws him back off what the shield met.
pub fn rebound_kick() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ReboundKick)).max(Fx::ZERO)
}

/// How hard Rebound throws him up off what the shield met.
pub fn rebound_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ReboundLift)).max(Fx::ZERO)
}

/// Unload's lift with nothing in the shield: a stomp and barely a hop.
pub fn unload_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::UnloadLift)).max(Fx::ZERO)
}

/// What a full shield adds to Unload's lift, in proportion to how full it is.
pub fn unload_lift_full() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::UnloadLiftFull)).max(Fx::ZERO)
}

/// How fast he falls at most with the guard held in the air.
pub fn sail_fall() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SailFall)).max(Fx::ZERO)
}

/// The Shield step's lift off an empty shield.
pub fn step_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StepLift)).max(Fx::ZERO)
}

/// What a full shield's height adds to the Shield step's lift.
pub fn step_lift_full() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StepLiftFull)).max(Fx::ZERO)
}

/// How fast the Shield step carries him forward over the shield.
pub fn step_forward() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StepForward)).max(Fx::ZERO)
}

/// The purge's convexity: n stacks are worth n(1 + this x n) of `purge_damage`, so each is worth more than the last.
pub fn purge_curve() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PurgeCurve)).max(Fx::ZERO)
}

/// The fewest stacks whose purge staggers a fighter.
pub fn purge_stagger_from() -> u8 {
    oven::scalar(Scalar::PurgeStaggerFrom).clamp(0, 255) as u8
}

/// The most stacks a curse holds.
pub fn curse_most() -> u8 {
    oven::scalar(Scalar::CurseMost).clamp(0, 255) as u8
}

/// How long the Grasping shade roots a body.
pub fn root_for() -> u16 {
    oven::scalar(Scalar::RootFor).max(0) as u16
}

/// How long a sigil stays written on the ground.
pub fn sigil_lasts() -> u16 {
    oven::scalar(Scalar::SigilLasts).max(0) as u16
}

/// How wide a sigil is before her power: Smite's and Descent's.
pub fn sigil_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SigilRadius)).max(Fx::ZERO)
}

/// How wide the sigil Sanctuary writes at her feet is, before her power.
pub fn sanctuary_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SanctuaryRadius)).max(Fx::ZERO)
}

/// How much of every wound her own sigil takes off while she stands in it.
pub fn sigil_wards() -> i32 {
    oven::scalar(Scalar::SigilWards).max(0)
}

/// What her sigil deals anybody else standing in it, on the curse's tick.
pub fn sigil_burn() -> i32 {
    oven::scalar(Scalar::SigilBurn).max(0)
}

/// How many sigils of hers may be written at once; another replaces the oldest.
pub fn sigils_at_once() -> usize {
    oven::scalar(Scalar::SigilsAtOnce).max(1) as usize
}

/// What is left of an auto's recovery when she hops out of it: the hop is
/// the rest of the recovery, so a flurry of autos and hops is a rhythm.
pub fn auto_hop_recovery() -> u16 {
    oven::scalar(Scalar::AutoHopRecovery).max(0) as u16
}

/// How far from her middle Binary's stars orbit.
pub fn binary_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BinaryRadius)).max(Fx::ZERO)
}

/// How big each of Binary's stars is, as a hit, before her power.
pub fn binary_star() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BinaryStar)).max(Fx::ZERO)
}

/// The shortest gap between one star striking the same body twice.
pub fn binary_every() -> u16 {
    oven::scalar(Scalar::BinaryEvery).max(0) as u16
}

/// What one of Binary's stars deals when it strikes, before her power.
pub fn binary_damage() -> i32 {
    oven::scalar(Scalar::BinaryDamage).max(0)
}

/// How fast Binary's stars go round her, in whole turns a second.
pub fn binary_spin() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BinarySpin)).max(Fx::ZERO)
}

/// How far Shadowstep takes her along the line when there is no body on it.
pub fn shadowstep_bare() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowstepBare)).max(Fx::ZERO)
}

/// How far past the body she arrives behind.
pub fn shadowstep_behind() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowstepBehind)).max(Fx::ZERO)
}

/// How long the Veil keeps her untouchable as she rises.
pub fn veil_for() -> u8 {
    oven::scalar(Scalar::VeilFor).clamp(0, 255) as u8
}

/// How much Equinox moves from her higher bar to her lower one, at most half the gap.
pub fn equinox_levels() -> i32 {
    oven::scalar(Scalar::EquinoxLevels).max(0)
}

/// How big the Abyss and Judgement arrive from an empty bar, as a multiple of their row.
pub fn major_size_empty() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MajorSizeEmpty)).max(Fx::ZERO)
}

/// How big the Abyss and Judgement arrive from a full bar, as a multiple of their row.
pub fn major_size_full() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MajorSizeFull)).max(Fx::ZERO)
}

/// How many columns of light Judgement brings down from a full Light bar: one from empty, in proportion between.
pub fn judgement_columns() -> u8 {
    oven::scalar(Scalar::JudgementColumns).clamp(0, 255) as u8
}

/// How far Judgement's outer columns stand from its middle one.
pub fn judgement_apart() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::JudgementApart)).max(Fx::ZERO)
}

/// The last blow the Abyss deals everything under it as it collapses, before her power.
pub fn abyss_collapse() -> i32 {
    oven::scalar(Scalar::AbyssCollapse).max(0)
}

/// How far the nova that bursts from her as she ascends reaches.
pub fn apotheosis_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ApotheosisReach)).max(Fx::ZERO)
}

/// What the nova deals, at the top of her power.
pub fn apotheosis_damage() -> i32 {
    oven::scalar(Scalar::ApotheosisDamage).max(0)
}

/// How much of a curse's tick comes back to whoever laid it: less than all of
/// it, or one hand's curse pays for the burn of a runaway on its own.
pub fn curse_drains() -> i32 {
    oven::scalar(Scalar::CurseDrains).clamp(0, 100)
}

/// How thick the probe is that the Shadowstep carries along the crosshair's
/// line to find a creature's part: thin, because the crosshair is a point and
/// a sac on a spider's back is above her flank by less than a body's width.
pub fn shadowstep_probe() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShadowstepProbe)).max(Fx::ratio(1, 100))
}

/// How far the hop after an auto carries her along the floor, the way she is
/// holding.
pub fn auto_hop() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AutoHop)).max(Fx::ZERO)
}

/// How fast the hop after an auto goes.
pub fn auto_hop_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AutoHopSpeed)).max(Fx::ONE)
}

/// How high the hop after an auto lifts her from an empty lower bar.
pub fn auto_hop_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AutoHopLift)).max(Fx::ZERO)
}

/// How much higher the hop lifts her from a full lower bar, in proportion
/// between.
pub fn auto_hop_lift_full() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AutoHopLiftFull)).max(Fx::ZERO)
}

/// How much higher the hop after an auto thrown **in the air** goes, once a
/// jump -- a second jump made of the auto. Every one of them while ascending.
pub fn auto_air_jump() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::AutoAirJump)).max(Fx::ZERO)
}

/// How high over her feet her disk and her storm cloud hang. See
/// `aim::overhead`.
pub fn overhead_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::OverheadHeight)).max(Fx::ONE)
}

/// How much of its bar a long hold spends.
pub fn hold_fills() -> i32 {
    oven::scalar(Scalar::HoldFills).max(0)
}

/// How near the crosshair's point a body has to be for Chain lightning's
/// first bolt to find it.
pub fn chain_first() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ChainFirst)).max(Fx::ZERO)
}

/// How near the last body the next has to be for the lightning to leap.
pub fn chain_hop() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ChainHop)).max(Fx::ZERO)
}

/// How many bodies one Chain lightning strikes at most.
pub fn chain_links() -> usize {
    oven::scalar(Scalar::ChainLinks).clamp(1, 6) as usize
}

/// How wide each bolt strikes where it lands.
pub fn chain_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ChainRadius)).max(Fx::ratio(1, 10))
}

/// How fast she dashes down the line of a Flurry dash.
pub fn flurry_dash_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FlurryDashSpeed)).max(Fx::ONE)
}

/// The speed Phase -- and the Equinox, which blinks as it leaves the floor --
/// leaves her carrying along the blink.
pub fn phase_carry() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PhaseCarry)).max(Fx::ZERO)
}

/// How fast Phase and the Equinox send her up as the blink ends.
pub fn phase_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PhaseRise)).max(Fx::ZERO)
}

/// How far inside a lone arena's bounds the hop after an auto stops: its
/// wall stands on them, and a hop stopped on the line landed her on top of
/// it. See `aim::hop_to`.
pub fn hop_keeps_inside() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HopKeepsInside)).max(Fx::ZERO)
}

/// How long the Flurry dash's disk stands, struck, at the end of its active
/// window before she dashes to it: the last frames of the window, after the
/// blows (`moves::flurry_blow`).
pub fn flurry_pause() -> u16 {
    oven::scalar(Scalar::FlurryPause).max(0) as u16
}

/// How many frames before she reaches the disk a jump is kept for the
/// arrival, and thrown carrying the run (the Reaver's dash jump, on hers).
pub fn flurry_jump_buffer() -> u16 {
    oven::scalar(Scalar::FlurryJumpBuffer).max(0) as u16
}

/// How much of the run's speed the jump out of it carries.
pub fn flurry_jump_keep() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FlurryJumpKeep)).max(Fx::ZERO)
}

/// What a hit through one of her stains adds to itself, as a share of the
/// stain's essence: the stain is drunk, and the blow is harder for it.
pub fn stain_hit_bonus(essence: i32) -> i32 {
    essence.max(0) * oven::scalar(Scalar::StainHitBonus).max(0) / 100
}

/// What walking into one of her stains drinks of it, as a share of its
/// essence. All of it, to begin with: getting health back was too hard.
pub fn stain_walk_drinks() -> i32 {
    oven::scalar(Scalar::StainWalkDrinks).clamp(0, 100)
}

// The blaster's knobs (2026-10-12). See
// `docs/design/exploration/0015_blood_mage_blaster.md`.

/// Charge, tier two at.
pub fn tier_two() -> u16 {
    oven::scalar(Scalar::TierTwo).max(1) as u16
}

/// Charge, tier three at.
pub fn tier_three() -> u16 {
    oven::scalar(Scalar::TierThree).max(1) as u16
}

/// Charge, tier two costs (% of red).
pub fn tier_two_cost() -> i32 {
    oven::scalar(Scalar::TierTwoCost).max(0)
}

/// Charge, tier three costs (% of red).
pub fn tier_three_cost() -> i32 {
    oven::scalar(Scalar::TierThreeCost).max(0)
}

/// Charge, tier two hits (x).
pub fn tier_two_power() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TierTwoPower).max(0))
}

/// Charge, tier three hits (x).
pub fn tier_three_power() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TierThreePower).max(0))
}

/// Charge, faster at full grey (x).
pub fn charge_grey_faster() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ChargeGreyFaster).max(0))
}

/// Vessel, 1% of red every.
pub fn vessel_bleeds_every() -> u16 {
    oven::scalar(Scalar::VesselBleedsEvery).max(1) as u16
}

/// Black spike, tier two each (x).
pub fn spike_two_power() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpikeTwoPower).max(0))
}

/// Black spike, tier three field radius.
pub fn spike_field_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpikeFieldRadius).max(0))
}

/// Black spike, tier three each wave (x).
pub fn spike_field_power() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpikeFieldPower).max(0))
}

/// Black spike, tier three waves.
pub fn spike_waves() -> i32 {
    oven::scalar(Scalar::SpikeWaves).max(0)
}

/// Black spike, tier three wave every.
pub fn spike_wave_every() -> u16 {
    oven::scalar(Scalar::SpikeWaveEvery).max(1) as u16
}

/// Blood wings, frames to cross.
pub fn wings_frames() -> u16 {
    oven::scalar(Scalar::WingsFrames).max(1) as u16
}

/// Teleport, to a stain within (m).
pub fn teleport_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TeleportReach).max(0))
}

/// Hemoplague, cloud lasts.
pub fn plague_lasts() -> u16 {
    oven::scalar(Scalar::PlagueLasts).max(1) as u16
}

/// Hemoplague, hurts every.
pub fn plague_tick() -> u16 {
    oven::scalar(Scalar::PlagueTick).max(1) as u16
}

/// Hemoplague, cloud height.
pub fn plague_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PlagueHeight).max(0))
}

/// How fast she walks while holding a charge, as a share of a walk: a crawl,
/// whatever the move's own row says about its cast.
pub fn charge_crawl() -> i32 {
    oven::scalar(Scalar::ChargeCrawl).clamp(0, 100)
}

/// How far past an eruption's edge a stain of hers is still set off by it:
/// what lets a spike on the start of a bleeding fighter's trail run the trail.
pub fn erupt_chain() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::EruptChain).max(0))
}

// Stains, thralls and the Well (2026-10-13). See
// `docs/design/exploration/0016_blood_mage_thralls_and_the_well.md`.

/// Stain, settles before it can be drunk.
pub fn stain_settles() -> u16 {
    oven::scalar(Scalar::StainSettles).max(0) as u16
}

/// Coagulate, gathers stains within (m).
pub fn coagulate_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CoagulateReach).max(0))
}

/// Coagulate, stains slide at (m/s).
pub fn coagulate_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CoagulateSpeed).max(0))
}

/// Thralls at once.
pub fn thrall_cap() -> i32 {
    oven::scalar(Scalar::ThrallCap).max(0)
}

/// Thrall, runs at (m/s).
pub fn thrall_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrallSpeed).max(0))
}

/// Thrall, goes for a body within (m).
pub fn thrall_seek() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrallSeek).max(0))
}

/// Thrall, bites within (m).
pub fn thrall_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrallReach).max(0))
}

/// Thrall, a bite spends (% of it).
pub fn thrall_bite() -> i32 {
    oven::scalar(Scalar::ThrallBite).max(0)
}

/// Thrall, a bite spends at least.
pub fn thrall_bite_least() -> i32 {
    oven::scalar(Scalar::ThrallBiteLeast).max(0)
}

/// Thrall, bites every.
pub fn thrall_bite_every() -> u16 {
    oven::scalar(Scalar::ThrallBiteEvery).max(0) as u16
}

/// Rising reap, cone half-width (cos).
pub fn reap_cone() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ReapCone).max(0))
}

/// Rising reap, hurls thralls at (m/s).
pub fn reap_hurl() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ReapHurl).max(0))
}

/// Rising reap, hurls thralls for.
pub fn reap_hurl_for() -> u16 {
    oven::scalar(Scalar::ReapHurlFor).max(0) as u16
}

/// Grey, holds before it fades: the frames after grey last opened before the fade starts.
pub fn grey_grace() -> u16 {
    oven::scalar(Scalar::GreyGrace).max(0) as u16
}

/// Advancement, the flash lasts (frames; the seat is untouchable throughout).
pub fn becoming_length() -> u8 {
    oven::scalar(Scalar::BecomingLength).clamp(1, 255) as u8
}

/// Advancement, no hands for the first (frames of the flash).
pub fn becoming_lock() -> u8 {
    oven::scalar(Scalar::BecomingLock).clamp(0, 255) as u8
}

/// Hemoplague, starts at radius: the cloud the moment the hold opens.
pub fn plague_from() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PlagueFrom).max(0))
}

/// Hemoplague, grows to radius: the cloud at the end of the hold.
pub fn plague_to() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PlagueTo).max(0))
}

/// Hemoplague, slows to (x): what is in the cloud moves at this share of its speed.
pub fn plague_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PlagueSlow).max(0))
}

/// Finisher, damage per grey spent (x): what each point of grey a finisher spends adds to its blow.
pub fn finisher_per_grey() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FinisherPerGrey).max(0))
}

/// Black vines, erupt out over: the frames the vines take to reach the edge of the cloud.
pub fn vines_grow() -> u16 {
    oven::scalar(Scalar::VinesGrow).max(0) as u16
}

/// Black vines, stand for: how long the vines stay, bleeding and slowing.
pub fn vines_lasts() -> u16 {
    oven::scalar(Scalar::VinesLasts).max(0) as u16
}

/// Black vines, bleed what enters every: how often the standing vines open a bleed and slow.
pub fn vines_tick() -> u16 {
    oven::scalar(Scalar::VinesTick).max(0) as u16
}

/// Black vines, radius per cloud radius (x): how far past the cloud the vines spread.
pub fn vines_size() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::VinesSize).max(0))
}

/// Stain, a chained eruption waits: the frames between one stain erupting and the next it sets off.
pub fn chain_delay() -> u16 {
    oven::scalar(Scalar::ChainDelay).max(0) as u16
}

/// Black spike, widest ring at a full hold (m): the spikes beyond the first stand on a ring this wide at the end of the hold.
pub fn spike_spread_most() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpikeSpreadMost).max(0))
}

/// Black spike, spikes at a full hold: how many a hold to the end raises.
pub fn spikes_most() -> i32 {
    oven::scalar(Scalar::SpikesMost).max(0)
}

// Momentum (exploration 0015, C4): the Champion's meter. See
// `state::feed_the_momentum`.

/// Momentum, the meter holds.
pub fn momentum_max() -> i32 {
    oven::scalar(Scalar::MomentumMax).max(0)
}

/// Momentum, a hit that lands.
pub fn momentum_hit() -> i32 {
    oven::scalar(Scalar::MomentumHit).max(0)
}

/// Momentum, more for a different weapon.
pub fn momentum_swap() -> i32 {
    oven::scalar(Scalar::MomentumSwap).max(0)
}

/// Momentum, more for a true link.
pub fn momentum_beat() -> i32 {
    oven::scalar(Scalar::MomentumBeat).max(0)
}

/// Momentum, more for a full charge.
pub fn momentum_full() -> i32 {
    oven::scalar(Scalar::MomentumFull).max(0)
}

/// Momentum, holds after a hit for.
pub fn momentum_holds() -> u16 {
    oven::scalar(Scalar::MomentumHolds).max(0) as u16
}

/// Momentum, drains a frame after.
pub fn momentum_drain() -> i32 {
    oven::scalar(Scalar::MomentumDrain).max(0)
}

/// Momentum, a hit taken costs (%).
pub fn momentum_hurt() -> i32 {
    oven::scalar(Scalar::MomentumHurt).max(0)
}

// Break and the Clash (exploration 0015, C6 and C7). See `state::impact`
// and `state::clashing`.

/// Impact, hammer blows into strain (%).
pub fn impact_hammer() -> i32 {
    oven::scalar(Scalar::ImpactHammer).max(0)
}

/// Impact, third links into strain (%).
pub fn impact_third() -> i32 {
    oven::scalar(Scalar::ImpactThird).max(0)
}

/// Impact, true links into strain (%).
pub fn impact_beat() -> i32 {
    oven::scalar(Scalar::ImpactBeat).max(0)
}

/// Impact, full charges into strain (%).
pub fn impact_full() -> i32 {
    oven::scalar(Scalar::ImpactFull).max(0)
}

/// Impact, of a full charge's extra into poise (%).
pub fn impact_poise() -> i32 {
    oven::scalar(Scalar::ImpactPoise).max(0)
}

/// Meteor, stumbles a creature for.
pub fn meteor_stumble() -> u16 {
    oven::scalar(Scalar::MeteorStumble).max(0) as u16
}

/// Clash, a creature flinches for.
pub fn clash_flinch() -> u16 {
    oven::scalar(Scalar::ClashFlinch).max(0) as u16
}

/// Clash, the lighter blow staggers for.
pub fn clash_stagger() -> u16 {
    oven::scalar(Scalar::ClashStagger).max(0) as u16
}

/// Clash, both freeze for.
pub fn clash_freeze() -> u16 {
    oven::scalar(Scalar::ClashFreeze).max(0) as u16
}

/// **What momentum is worth** (exploration 0015, the fourth round): what a
/// full meter adds to every hit he lands, as a percentage -- less, in
/// proportion, for a meter less full.
pub fn momentum_buff() -> i32 {
    oven::scalar(Scalar::MomentumBuff).max(0)
}

/// What a full meter **spent** adds to a finisher's damage and to the size of
/// what it puts in the world -- every finisher spends the meter, whatever is
/// in it, and is worth its share of this.
pub fn momentum_spend() -> i32 {
    oven::scalar(Scalar::MomentumSpend).max(0)
}

/// What a full meter spent adds to the stagger a finisher's victim is in, in
/// frames; its share for less.
pub fn momentum_stagger() -> u16 {
    oven::scalar(Scalar::MomentumStagger).max(0) as u16
}

/// How far a fighter whose blow the Champion clashed may be and still be
/// staggered by it: their own swing, not a bolt from across the arena.
pub fn clash_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ClashReach))
}

/// The hammer's finisher thrown in the air: how fast he is driven back down
/// to the floor (m/s). See `state::begin_full_charge`.
pub fn slam_dive() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SlamDive))
}

/// The hammer's slam from the air goes down the crosshair's line, held inside
/// a cone this wide round straight down (turns).
pub fn slam_cone() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SlamCone))
}

/// Crimson cascade, pools round the first eruption: how many the impact spills round its edge.
pub fn cascade_first() -> i32 {
    oven::scalar(Scalar::CascadeFirst).max(0)
}

/// Crimson cascade, pools each eruption spills: how many each of its pools spills further out when it goes up.
pub fn cascade_branch() -> i32 {
    oven::scalar(Scalar::CascadeBranch).max(0)
}

/// Crimson cascade, generations: how many times its pools spill pools of their own.
pub fn cascade_generations() -> i32 {
    oven::scalar(Scalar::CascadeGenerations).max(0)
}

/// Crimson cascade, a pool erupts after: the moment between a pool landing and going up.
pub fn cascade_fuse() -> u16 {
    oven::scalar(Scalar::CascadeFuse).max(0) as u16
}

/// Crimson cascade, pools land this far out (m): how far past an eruption its pools land.
pub fn cascade_step() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CascadeStep).max(0))
}

/// Crimson cascade, each pool of its parent (x): what share of a pool's blood each pool it spills holds.
pub fn cascade_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CascadeShare).max(0))
}

/// Crimson cascade, smallest pool it spills: below this the cascade stops spreading.
pub fn cascade_least() -> i32 {
    oven::scalar(Scalar::CascadeLeast).max(0)
}

/// Crimson cascade, reaches for stains within (m): a pool it spills goes toward the nearest stain of hers this close, however small, rather than straight out.
pub fn cascade_track() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CascadeTrack).max(0))
}

/// Crimson cascade, an eruption per full stain (x): what a cascade pool's eruption hits for, as a share of the spike's row, for each `pool_full` of blood it held.
pub fn cascade_power() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CascadePower).max(0))
}

/// **A finisher pays back what it spent** (2026-10-14): the grey it burned is
/// owed to her, and every point of damage the finisher deals turns this
/// share of a point of that back into red. A finisher that lands is not a
/// permanent loss; one that whiffs still is.
pub fn finisher_repays() -> i32 {
    oven::scalar(Scalar::FinisherRepays).max(0)
}

// **The Blood mage's territory** (2026-10-18): her ground, swimming in
// it, thralls and hearts on it, and the scythe. See `crate::ground` and
// `docs/design/exploration/0021_blood_mage_territory.md`.

/// Ground, a stain spreads round it (m): how far past its own column a standing stain counts as her ground.
pub fn ground_stain_spread() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GroundStainSpread).max(0))
}

/// Ground, widest patch (m): a patch merged into grows no wider.
pub fn ground_widest() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GroundWidest).max(0))
}

/// Ground, a touch lasts: the life of the patch a move of hers lays where it touches.
pub fn ground_touch_lasts() -> u16 {
    oven::scalar(Scalar::GroundTouchLasts).max(0) as u16
}

/// Ground, a faded stain lasts: the life of the patch a stain leaves when it drains away.
pub fn ground_stain_lasts() -> u16 {
    oven::scalar(Scalar::GroundStainLasts).max(0) as u16
}

/// Ground, bridges a gap of (m): two patches of hers this close, edge to edge, grow a bridge.
pub fn ground_bridge() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GroundBridge).max(0))
}

/// Ground, her moves hit (x): the strong version -- what a move she started on her ground deals, as a share of the weak one.
pub fn ground_power() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GroundPower).max(0))
}

/// Ground, thrown off her ground seeds (x): a touch from a move started off her ground lays this much wider and longer a patch.
pub fn ground_seed_off() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GroundSeedOff).max(0))
}

/// Ground, counts this far above or below it (m): how near a patch's height a body is still standing on it.
pub fn ground_slack() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GroundSlack).max(0))
}

/// Ground, joined loses a frame of life every: how much slower a patch touching another of hers fades.
pub fn ground_joined_every() -> u16 {
    oven::scalar(Scalar::GroundJoinedEvery).max(0) as u16
}

/// Ground, bridges are laid every: how often the gaps are looked for.
pub fn ground_bridge_every() -> u16 {
    oven::scalar(Scalar::GroundBridgeEvery).max(0) as u16
}

/// Ground, a bridge reaches past both edges (m).
pub fn ground_bridge_overlap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GroundBridgeOverlap).max(0))
}

/// Ground, a touch lays at least (m): the smallest patch a touch lays, however thin the thing that touched.
pub fn ground_touch_least() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GroundTouchLeast).max(0))
}

/// Swim, speed (x walk): how fast she moves sunk in her ground.
pub fn swim_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SwimSpeed).max(0))
}

/// Swim, stands this tall (m): her hurt volume while she swims.
pub fn swim_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SwimHeight).max(0))
}

/// Swim, pops out at the edge at (m/s): the burst she leaves her ground with when she swims off it.
pub fn swim_pop() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SwimPop).max(0))
}

/// How long her pop out of her ground lasts, and so, with its speed, how far
/// it goes. Its own knob since 2026-10-22: it was half the dodge's length,
/// and the dodge grew.
pub fn swim_pop_frames() -> u16 {
    oven::scalar(Scalar::SwimPopFrames).max(1) as u16
}

/// Thrall, on her ground bites (x).
pub fn thrall_ground_bite() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrallGroundBite).max(0))
}

/// Thrall, on her ground runs (x).
pub fn thrall_ground_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrallGroundSpeed).max(0))
}

/// Thrall, leaves her ground by (m): it goes for a body this near her ground, and no further.
pub fn thrall_leash() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThrallLeash).max(0))
}

/// Heart, holds what she paid (x).
pub fn heart_from_paid() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeartFromPaid).max(0))
}

/// Heart, holds at least.
pub fn heart_least() -> i32 {
    oven::scalar(Scalar::HeartLeast).max(0)
}

/// Heart, a thrall costs it: the blood a heart spends on each thrall it sends out.
pub fn heart_thrall() -> i32 {
    oven::scalar(Scalar::HeartThrall).max(0)
}

/// Heart, sends a thrall every.
pub fn heart_every() -> u16 {
    oven::scalar(Scalar::HeartEvery).max(0) as u16
}

/// Heart, holds ground round it (m).
pub fn heart_ground() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeartGround).max(0))
}

/// Hearts at once: a heart past this replaces her oldest.
pub fn hearts_most() -> i32 {
    oven::scalar(Scalar::HeartsMost).max(0)
}

/// Reap, lunges further on her ground (x).
pub fn reap_ground_step() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ReapGroundStep).max(0))
}

/// Sweep, the third of a string hits (x).
pub fn sweep_third() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SweepThird).max(0))
}

/// Harvest, reaches all round (m): the stains it drinks, as far as its blade goes.
pub fn harvest_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HarvestReach).max(0))
}

/// Heart, earned by dealing: the damage she has to land to fill her heart
/// meter, which `E` empties to plant one.
pub fn heart_meter_full() -> i32 {
    oven::scalar(Scalar::HeartMeterFull).max(1)
}

// ---------------------------------------------------------------------------
// A crossbred creature in a fight (`sim::breed::actor`, `sim::breed::brain`)
// ---------------------------------------------------------------------------

/// How fast a built body turns, in turns a second times the square root of
/// its length in metres: a body four metres long at a half turns a quarter
/// turn a second, one sixteen metres long an eighth. A giant turns slowly,
/// which is what makes getting round to its side an answer.
pub fn breed_turn() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedTurn))
}

/// Frames between a creature's glances at its target (bestiary §1.5: it
/// samples, it does not watch).
pub fn breed_glance() -> i32 {
    oven::scalar(Scalar::BreedGlance).max(1)
}

/// Frames it waits between moves when it has no aggression at all; its
/// aggression shortens it to nothing.
pub fn breed_pause() -> i32 {
    oven::scalar(Scalar::BreedPause).max(0)
}

/// It runs flat out to close when further than this many of its own body
/// lengths, or [`breed_run_at_least`] metres, whichever is more.
pub fn breed_run_lengths() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedRunLengths))
}

pub fn breed_run_at_least() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedRunAtLeast))
}

/// The most frames a burrowing body stays under before it has to come up:
/// under, it cannot be hit, so it is never there for long.
pub fn breed_under_most() -> i32 {
    oven::scalar(Scalar::BreedUnderMost).max(1)
}

/// How fast it travels under, as a share of its top speed.
pub fn breed_under_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedUnderSpeed))
}

/// A burrower weighs going under to close on somebody further than this
/// many of its marks' radii from its body.
pub fn breed_burrow_from() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedBurrowFrom))
}

/// How far under the surface a lurking swimmer's back is, how far out of it
/// when it is up, and how far off the bed it keeps.
pub fn breed_dive_cover() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedDiveCover))
}

/// The share of its health under which a swimmer is hurt.
pub fn breed_dive_hurt() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedDiveHurt))
}

/// A diver comes up once in this many frames.
pub fn breed_up_every() -> i32 {
    oven::scalar(Scalar::BreedUpEvery)
}

/// And stays up for this many.
pub fn breed_up_for() -> i32 {
    oven::scalar(Scalar::BreedUpFor)
}

/// The share of the depth a swimmer dives below the surface.
pub fn breed_swim_hold() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSwimHold))
}

/// A swimmer's pace, as a share of its walking top speed.
pub fn breed_swim_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSwimSpeed))
}

/// How thick a thigh is, of its leg's own thickness.
pub fn bred_thigh() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredThigh))
}

/// How thick a shin is, of its leg's own thickness.
pub fn bred_shin() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredShin))
}

/// How much more of a leg the pair that drives a body has.
pub fn bred_drive() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredDrive))
}

/// How thick the mass where a leg meets the trunk is, of the leg's own thickness.
pub fn bred_root() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredRoot))
}

/// How far down the thigh that mass runs, as a share of it.
pub fn bred_root_long() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredRootLong))
}

/// How deep the chest is, of the trunk's own depth.
pub fn bred_chest_deep() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredChestDeep))
}

/// How deep the belly is, of the trunk's own depth.
pub fn bred_belly_deep() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredBellyDeep))
}

/// How deep the hips are, of the trunk's own depth.
pub fn bred_hips_deep() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHipsDeep))
}

/// How wide the chest is, of the trunk's own width.
pub fn bred_chest_wide() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredChestWide))
}

/// How wide the hips are, of the trunk's own width.
pub fn bred_hips_wide() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHipsWide))
}

/// How deep a chest is at the least, of the trunk's width.
pub fn bred_chest_round() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredChestRound))
}

/// How much of the depth a trunk gains is under it, not over its back.
pub fn bred_flesh_hang() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFleshHang))
}

/// How thick a neck is where it leaves the shoulders.
pub fn bred_neck_base() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredNeckBase))
}

/// How thick a neck is where it meets the head.
pub fn bred_neck_top() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredNeckTop))
}

/// How far a muzzle goes past the skull, of half the skull's length.
pub fn bred_muzzle() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredMuzzle))
}

/// How thick a muzzle is, of the skull it comes out of.
pub fn bred_muzzle_thick() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredMuzzleThick))
}

/// Whether a bred body wears flesh at all.
pub fn bred_flesh() -> bool {
    oven::scalar(Scalar::BredFlesh) != 0
}

/// How much of the legs' taper a sprung leg has.
pub fn bred_flesh_sprung() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFleshSprung))
}

/// How much of the legs' taper a column has.
pub fn bred_flesh_column() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFleshColumn))
}

/// How much of the legs' taper a stub has.
pub fn bred_flesh_stub() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFleshStub))
}

/// How much of the legs' taper a digger's arm has.
pub fn bred_flesh_spade() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFleshSpade))
}

/// How much of a grazer's chest is in its belly.
pub fn bred_gut() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredGut))
}

/// How far the belly of the fastest body is tucked up.
pub fn bred_tuck() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredTuck))
}

/// How much of their taper the heaviest body's hips and shins are spared.
pub fn bred_stout() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredStout))
}

/// How wide the front segment of a body that has one is.
pub fn bred_thorax() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredThorax))
}

/// How much of its own length and depth a body's rear segment keeps.
pub fn bred_rump() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredRump))
}

/// How thick a long neck is where it leaves the shoulders.
pub fn bred_long_base() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredLongBase))
}

/// How thick a long neck is where it meets the head.
pub fn bred_long_top() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredLongTop))
}

/// How big the head on a long neck is, of its own size.
pub fn bred_long_head() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredLongHead))
}

/// How far a head on a raised neck is tipped back to level.
pub fn bred_head_level() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHeadLevel))
}

/// How thick a grazer's muzzle is, of the skull it comes out of.
pub fn bred_muzzle_grazer() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredMuzzleGrazer))
}

/// How much longer a toothed or beaked muzzle is.
pub fn bred_muzzle_teeth() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredMuzzleTeeth))
}

/// How thick the last ring of a ringed body is, of its own thickness.
pub fn bred_rings() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredRings))
}

/// How much of its own length a rear segment with a tail on it keeps.
pub fn bred_rump_tailed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredRumpTailed))
}

/// How much of the trunk's length is chest.
pub fn bred_chest_long() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredChestLong))
}

/// How much of the trunk's length is hips.
pub fn bred_hips_long() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHipsLong))
}

/// How wide a frill is, of the plan's.
pub fn bred_frill_wide() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFrillWide))
}

/// How tall a frill is, of the plan's.
pub fn bred_frill_tall() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFrillTall))
}

/// The most a frill is across or up, of the trunk's width.
pub fn bred_frill_cap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFrillCap))
}

/// How far a collar leans back, in turns.
pub fn bred_collar_lean() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredCollarLean))
}

/// Where a collar is rooted: the share of its height its middle is up the plate (0 off).
pub fn bred_collar_root() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredCollarRoot))
}

/// Whether a collared body has a horn on its nose.
pub fn bred_nose_horn() -> bool {
    oven::scalar(Scalar::BredNoseHorn) != 0
}

/// How many turns below level a collared head's muzzle points.
pub fn bred_head_nose() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHeadNose))
}

/// How far lower a collared head is carried on its neck, in turns.
pub fn bred_head_carry() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHeadCarry))
}

/// How many times its head's width a collar spans.
pub fn bred_collar_spread() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredCollarSpread))
}

/// How many skull half-heights over the skull a collar's middle stands.
pub fn bred_collar_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredCollarRise))
}

/// How many times deeper again a collared head is.
pub fn bred_head_deep() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHeadDeep))
}

/// How many times thicker a collared body's neck and chest are.
pub fn bred_collar_body() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredCollarBody))
}

/// A collared hunter's fangs, as a share of its head's height.
pub fn bred_fang() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFang))
}

/// Whether a frilled body keeps its frill whole.
pub fn bred_collar() -> bool {
    oven::scalar(Scalar::BredCollar) != 0
}

/// How many times its plan's size a collared head is.
pub fn bred_head_heavy() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHeadHeavy))
}

/// How far back a frill leans, in turns.
pub fn bred_frill_lean() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFrillLean))
}

/// The thinnest a shin is, of its leg's own thickness.
pub fn bred_shin_least() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredShinLeast))
}

/// How much of the depth a belly gains hangs under it.
pub fn bred_belly_hang() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredBellyHang))
}

/// How much of the end pairs' flesh a pair of legs between them has.
pub fn bred_middle() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredMiddle))
}

/// How thick a haunch is across, of how deep it is.
pub fn bred_root_flat() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredRootFlat))
}

/// The deepest a haunch is, of the trunk at its deepest.
pub fn bred_root_cap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredRootCap))
}

/// How much of the legs' taper a column under an upright body has.
pub fn bred_flesh_upright() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFleshUpright))
}

/// The deepest a haunch on a leg held out to the side is, of its own length.
pub fn bred_root_square() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredRootSquare))
}

/// How much of a haunch a body that flies has: what it carries, it lifts.
pub fn bred_root_flier() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredRootFlier))
}

/// How steeply a head carried high may look up before it is tipped level.
pub fn bred_head_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHeadUp))
}

/// How far ahead a head carried high leans before it is tipped level in full.
pub fn bred_head_back() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHeadBack))
}

/// How much of its muzzle a head hung low is drawn back by.
pub fn bred_low_tuck() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredLowTuck))
}

/// Whether the builds on trial are worn (`flesh::Cut::of`).
pub fn bred_own_build() -> bool {
    oven::scalar(Scalar::BredOwnBuild) != 0
}

/// How light a body is before its legs are bare.
pub fn bred_light() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredLight))
}

/// A broad trunk's chest, of its depth.
pub fn bred_broad_chest() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredBroadChest))
}

/// A broad trunk's middle, of its depth: a dome, not a stair.
pub fn bred_broad_belly() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredBroadBelly))
}

/// A broad trunk's hips, of its depth.
pub fn bred_broad_hips() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredBroadHips))
}

/// A broad trunk's chest, of its width.
pub fn bred_broad_front() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredBroadFront))
}

/// A broad trunk's hips, of its width.
pub fn bred_broad_rear() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredBroadRear))
}

/// How much of a broad trunk's length its chest is, and its hips.
pub fn bred_broad_ends() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredBroadEnds))
}

/// How wide a trunk that is broader than long may be, of its length.
pub fn bred_broad_most() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredBroadMost))
}

/// How much of a sail or a ridge stands clear of the flesh under it.
pub fn bred_back_shows() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredBackShows))
}

/// How far a shell on a level back stands over the flesh, of the trunk's half-depth.
pub fn bred_shell_over() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredShellOver))
}

/// How deep a land creature wades, as a share of its height.
pub fn breed_wade_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedWadeShare))
}

/// A clinger's pace on a wall or a roof, as a share of its top speed.
pub fn breed_cling_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedClingSpeed))
}

/// A ball's roll, metres a second for each share of the slope it is on.
pub fn breed_roll_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedRollSpeed))
}

/// Eyes are this share of its length off the floor.
pub fn breed_eye() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedEye))
}

/// How far poor eyes see, metres.
pub fn breed_sight_poor() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSightPoor))
}

/// How far sharp eyes see, metres.
pub fn breed_sight_sharp() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSightSharp))
}

/// The half-angle of the eyes' field, turns off its facing.
pub fn breed_sight_cone() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSightCone))
}

/// How far a moving body is heard, metres.
pub fn breed_hear() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedHear))
}

/// How far a body moving on the floor is felt through it, metres.
pub fn breed_feel() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedFeel))
}

/// How far a trail is smelt, metres.
pub fn breed_smell() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSmell))
}

/// How far a fallen body is smelt, metres.
pub fn breed_carrion() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedCarrion))
}

/// Below this speed (m/s) a body is still: no sound, no tremor, no motion.
pub fn breed_still() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedStill))
}

/// The least light ordinary eyes see by, a share of daylight.
pub fn breed_dim() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedDim))
}

/// The light above which eyes made for the dark are blind.
pub fn breed_dazzle() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedDazzle))
}

/// How far round a carried light the light reaches, metres.
pub fn breed_lamp() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedLamp))
}

/// The light under a roof where a place says nothing of its own.
pub fn breed_gloom() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedGloom))
}

/// Frames a creature that senses keeps believing what it no longer senses.
pub fn breed_memory() -> i32 {
    oven::scalar(Scalar::BreedMemory).max(1)
}

/// An ambusher springs within this many of its reaches.
pub fn breed_ambush_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedAmbushReach))
}

/// A sprung ambusher lies down again beyond this many springs.
pub fn breed_ambush_give_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedAmbushGiveUp))
}

/// Prey flees what is longer than this many of its own lengths.
pub fn breed_outmatch() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedOutmatch))
}

/// A crouching body counts as this share of its height.
pub fn breed_crouch() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedCrouch))
}

/// The share of a bolting flock's run that is toward its mates.
pub fn breed_flock_pull() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedFlockPull))
}

/// How near its den a guard counts as home, metres.
pub fn breed_home_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedHomeReach))
}

/// Aggression a guard near its den, or a creature in the dark, is given.
pub fn breed_den_fury() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedDenFury))
}

/// How near a fallen body a scavenger feeds, metres.
pub fn breed_eat() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedEat))
}

/// How far a scavenger keeps from a live fighter, metres.
pub fn breed_wary() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedWary))
}

/// The light above which a light-shy creature retreats.
pub fn breed_shy_above() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedShyAbove))
}

/// How far round it a light-shy creature looks for the dark, metres.
pub fn breed_shy_step() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedShyStep))
}

/// How fast a swarm's members wander about their places, turns a second.
pub fn breed_swarm_rate() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSwarmRate))
}

/// How far off a solid's face a swarm's members stay, metres.
pub fn breed_swarm_shy() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSwarmShy))
}

/// How steeply a swarm's members fan back round the end of a solid: metres
/// less held back for each metre past it.
pub fn breed_swarm_fan() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSwarmFan))
}

/// The share of its spread a swarm draws in to before it rushes.
pub fn breed_swarm_gather() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSwarmGather))
}

/// How far a gathered swarm bunches toward where it will go, as a share of
/// what spread it has left.
pub fn breed_swarm_lean() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSwarmLean))
}

/// How high a gathered swarm rises, metres.
pub fn breed_swarm_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSwarmRise))
}

/// How far a swarm's members wander, as a share of its spread.
pub fn breed_swarm_buzz() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSwarmBuzz))
}

/// Frames a lure's glow takes to brighten and dim once.
pub fn breed_lure_every() -> i32 {
    oven::scalar(Scalar::BreedLureEvery).max(2)
}

/// The share of its cycle a lure is bright.
pub fn breed_lure_lit() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedLureLit))
}

/// How bright a glow must burn to light its surroundings as a lamp does.
pub fn breed_glow_bright() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedGlowBright))
}

/// How many of its body lengths a spit flies.
pub fn breed_spit_lengths() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSpitLengths))
}

/// The least a spit flies, metres.
pub fn breed_spit_least() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedSpitLeast))
}

/// How many of its lengths a conjured slab, blink or spray reaches.
pub fn breed_conjure_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedConjureReach))
}

/// How many of its lengths wide a gust or a flash bursts.
pub fn breed_conjure_burst() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedConjureBurst))
}

/// The share of what a blood spray dealt that heals its caster.
pub fn breed_blood_heal() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedBloodHeal))
}

/// **A place's magic** (generator, `breed::habitat`): the share of a place's
/// kinds that are magical at all. Two in five: most of what a player meets
/// in a place is an animal, and magic is what some of them do -- but with
/// two thirds of those showing the place's school, two in five is a place
/// that reads as its school at a glance, which a quarter was not (design
/// section 3a, "a place reads as its school because most of what the player
/// meets there shows it"). Read by the search, never in a frame.
pub fn breed_magic_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedMagicShare))
}

/// Of a place's magical kinds, the share that are its dominant school: about
/// two thirds (design section 3a).
pub fn breed_magic_dominant() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedMagicDominant))
}

/// Of a place's magical kinds, the share that are its neighbour school (or
/// pair): about a quarter; the rest are rare (design section 3a).
pub fn breed_magic_neighbour() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedMagicNeighbour))
}

/// **The look spread** (design section 12): the most of one school's kinds in
/// a place that may share the look their genes chose, a third; the count is
/// rounded up, so three kinds may not repeat a look and nine may three times.
/// Read by the search and the test of the baked table, never in a frame.
pub fn breed_look_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedLookShare))
}

/// The most of one school's kinds in a place that may wear any one of its
/// looks, the part every body of the school also has beside its chosen look
/// counted: a body wears two of its school's looks, so this is larger than
/// [`breed_look_share`] and no more than every body can give.
pub fn breed_look_wear() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedLookWear))
}

/// How often the search grows a body toward the part its school's rarest
/// look needs, rather than only choosing among the looks it has room for.
pub fn breed_look_pull() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedLookPull))
}

/// **A stone creature's stamp** shivers a disc this many times the width of
/// its eruption (`breed::stone`).
pub fn stone_disc() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneDisc))
}

/// A creature with two stone attacks uses the nearer when its target is
/// within this share of its reach.
pub fn stone_near() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneNear))
}

/// A crack's half-width, as a share of the eruption's radius.
pub fn stone_crack_width() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneCrackWidth))
}

/// The share of its conjured damage a crack deals.
pub fn stone_crack_damage() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneCrackDamage))
}

/// The share of its conjured damage a hurled slab deals.
pub fn stone_hurl_damage() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneHurlDamage))
}

/// How long a hurled slab is in the air, frames.
pub fn stone_hurl_flight() -> i32 {
    oven::scalar(Scalar::StoneHurlFlight).max(2)
}

/// A hurled slab's radius, as a share of the eruption's radius.
pub fn stone_hurl_size() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneHurlSize))
}

/// **A stone creature fights from range** (design 2.1, behaviours): with its
/// target past this share of its stone's reach -- out of its bite, coming in
/// or backing off -- it reaches for the stone first.
pub fn stone_open_from() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneOpenFrom))
}

/// At range, the chance a stone creature's choice is its stone attack rather
/// than every move weighed alike.
pub fn stone_open_chance() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StoneOpenChance))
}

/// The share of the light a drinking eye takes.
pub fn breed_drink() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedDrink))
}

/// How many times as far a drinking eye drinks while it casts.
pub fn breed_drink_wide() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BreedDrinkWide))
}

// ---------------------------------------------------------------------------
// Bred creatures in the world (`sim::breed::world`)
// ---------------------------------------------------------------------------

/// **How a bred creature's chase ends** (`crate::pursuit`).
pub fn bred_pursuit() -> crate::pursuit::Terms {
    crate::pursuit::Terms {
        leash: Fx::from_raw(oven::scalar(Scalar::BredLeash)),
        stamina: oven::scalar(Scalar::BredStamina).max(1),
        memory: oven::scalar(Scalar::BredChaseMemory).max(1),
        cooldown: oven::scalar(Scalar::BredCooldown).max(1),
        ceiling: oven::scalar(Scalar::BredCeiling).max(1),
    }
}

/// How near a fighter has to come for a resting bred creature to wake.
pub fn bred_near() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredNear))
}

/// How far every fighter has to be for a waking creature to go back to rest.
pub fn bred_far() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFar))
}

/// A bred creature's health before its length is counted.
pub fn bred_health() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHealth))
}

/// The health a metre of its length adds.
pub fn bred_health_length() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredHealthLength))
}

/// Frames a bred creature's blow holds a fighter.
pub fn bred_stun() -> i32 {
    oven::scalar(Scalar::BredStun).max(0)
}

/// How much of its trunk's width a bred creature keeps out of rock
/// (`breed::girth`): nought and it walks through it.
pub fn bred_girth() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredGirth))
}

/// How much of its legs' stance a bred creature keeps out of rock, where it
/// has legs (`breed::girth`): nought and only its trunk is kept out.
pub fn bred_leg_room() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredLegRoom))
}

/// What a bred creature steps over, metres.
pub fn bred_kerb() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredKerb))
}

/// How far a frame rock pushes a bred creature clear of it, at most.
pub fn bred_shove() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredShove))
}

/// How far ahead of it a walking bred creature looks for rock to go round,
/// as a share of how far its nose is ahead of its middle.
pub fn bred_look_ahead() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredLookAhead))
}

/// How far a bred creature's blow pushes a fighter.
pub fn bred_knock() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredKnock))
}

/// How much of a running creature's throw goes along its run, rather than
/// aside out of its lane (`1` is all of it).
pub fn bred_lane_forward() -> Fx {
    Fx::ratio(oven::scalar(Scalar::BredLaneForward).clamp(0, 100), 100)
}

/// How much faster than its own pace a crossing hunter (4, 7, 22, 23) runs
/// while it chases: what makes a walker who ignores it still a walker it
/// catches.
pub fn route_pace() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoutePace))
}

/// How far from its post a crossing hunter's chase goes, metres.
pub fn route_leash() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RouteLeash))
}

/// How much of a shot's windup and flight the spitter leads a walker by.
pub fn route_lead() -> Fx {
    Fx::ratio(oven::scalar(Scalar::RouteLead).clamp(0, 200), 100)
}

/// How far inside its reach a crossing hunter wants a walker's lead point
/// before it rushes, metres.
pub fn route_slack() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RouteSlack))
}

/// How long a crossing hunter keeps a quarry it cannot sense, frames.
pub fn route_memory() -> i32 {
    oven::scalar(Scalar::RouteMemory).max(1)
}

/// Frames a flinch holds a bred creature, at least.
pub fn bred_flinch_base() -> i32 {
    oven::scalar(Scalar::BredFlinchBase).max(0)
}

/// Frames a blow worth the creature's whole health adds to a flinch.
pub fn bred_flinch_scale() -> i32 {
    oven::scalar(Scalar::BredFlinchScale).max(0)
}

/// The share of its health a blow must be worth to flinch a bred creature.
pub fn bred_flinch_least() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredFlinchLeast))
}

/// Frames a flinch holds a bred creature, at most.
pub fn bred_flinch_max() -> i32 {
    oven::scalar(Scalar::BredFlinchMax).max(0)
}

/// The least a thrown animal weighs, as a share of a fighter
/// (`breed::world::Pool::throw`): so a mite is not thrown by a breath.
pub fn bred_thrown_weight_min() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredThrownWeightMin))
}

/// How long an animal swept away unseen (`Pool::swept`) stays gone, frames:
/// it wakes afresh at home after this, with or without a fighter by.
pub fn bred_swept_return() -> i32 {
    oven::scalar(Scalar::BredSweptReturn).max(1)
}

/// How many times harder a small animal above the weight floor is to throw
/// than its weight alone says (`breed::world::Pool::throw`): a knockdown is the
/// answer to a heavy blow, not to a thrust.
pub fn bred_thrown_toughness() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredThrownToughness)).max(Fx::ONE)
}

/// Frames after a flinch in which a bred creature cannot be flinched again.
pub fn bred_flinch_grace() -> i32 {
    oven::scalar(Scalar::BredFlinchGrace).max(0)
}

// ---------------------------------------------------------------------------
// The morph (`sim::breed::morph`, `sim::breed::cross::feed`)
// ---------------------------------------------------------------------------

/// How far one trophy pulls a morph's sliders toward its donor, against a
/// lineage's graft: a fixed share, the trophy's pull times this.
pub fn morph_slider_gain() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphSliderGain))
}

/// How grown a morph is when an egg makes it young again, as a share.
pub fn morph_born() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphBorn))
}

/// How much it grows for every trophy, as a share.
pub fn morph_grows() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphGrows))
}

// ---------------------------------------------------------------------------
// What you carry (`crate::keep`)
// ---------------------------------------------------------------------------

/// Walking within this of an egg or a trophy picks it up.
pub fn pickup_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::KeepPickup))
}

/// How far behind its creature, from where the hunters came in, an egg
/// lies when the hunt begins.
pub fn egg_behind() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::KeepEggBehind))
}

/// Parts a creature's death leaves where its body fell (0 or 1).
pub fn kill_parts() -> i32 {
    oven::scalar(Scalar::KeepKillParts)
}

/// A death leaves its part only with a fighter this near to see it.
pub fn kill_witness() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::KeepKillWitness))
}

/// A dropped part is taken from within this (an egg is taken from
/// [`pickup_reach`]).
pub fn part_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::KeepPartReach))
}

/// What a grown morph's next stage adds to its size, as a share.
pub fn morph_elder() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphElder))
}

/// What a morph's meals swell it by at most, on the size slider.
pub fn morph_swell() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphSwell))
}

/// The metres of creature eaten at which it has half of that.
pub fn morph_swell_half() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphSwellHalf))
}

/// Stages a grown morph can pass.
pub fn morph_stages() -> i32 {
    oven::scalar(Scalar::MorphStages)
}

/// How many trophies a beaten creature drops.
pub fn trophies_dropped() -> i32 {
    oven::scalar(Scalar::KeepTrophies)
}

/// At peace a morph stays within this of its seat (its body aside).
pub fn morph_follow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::KeepFollow))
}

/// Hiding from a threat with no cover to be had, a morph goes this far
/// back from its seat, on the far side from it (`tend::walk`).
pub fn morph_follow_fight() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::KeepFollowFight))
}

// **The morph's moods** (`tend::walk`): what each knob is, `oven` says.
pub fn heel_tuck() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeelTuck))
}

pub fn heel_wary_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeelWaryReach))
}

pub fn heel_danger_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeelDangerReach))
}

pub fn heel_release() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeelRelease))
}

pub fn heel_hold() -> i32 {
    oven::scalar(Scalar::HeelHold)
}

pub fn heel_caution() -> i32 {
    oven::scalar(Scalar::HeelCaution)
}

pub fn heel_cover() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeelCover))
}

pub fn heel_leash() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeelLeash))
}

pub fn heel_threat_eye() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeelThreatEye))
}

pub fn heel_amble() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeelAmble))
}

pub fn heel_run() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeelRun))
}

pub fn heel_wander_every() -> i32 {
    oven::scalar(Scalar::HeelWanderEvery)
}

pub fn heel_wander_stay() -> i32 {
    oven::scalar(Scalar::HeelWanderStay)
}

pub fn heel_wander_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HeelWanderReach))
}

/// Frames before a morph eats again, so one choice in the bag is one
/// feeding.
pub fn feed_cool() -> i32 {
    oven::scalar(Scalar::KeepFeedCool)
}

/// A morph left further behind than this is put back beside its seat: a
/// jump down a cliff, a fall, a seam.
pub fn morph_catch_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::KeepCatchUp))
}

/// The fastest a morph hurries after its seat, as a share of its walk.
pub fn morph_hurry() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::KeepHurry))
}

/// **How a morph gets up and down** (`breed::climb::Rates`): shares of its
/// own shoulder, and frames.
pub fn morph_climb_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphClimbReach))
}

pub fn morph_climb_drop() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphClimbDrop))
}

pub fn morph_climb_step() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphClimbStep))
}

pub fn morph_climb_frames() -> i32 {
    oven::scalar(Scalar::MorphClimbFrames)
}

pub fn morph_climb_per_metre() -> i32 {
    oven::scalar(Scalar::MorphClimbPerMetre)
}

pub fn morph_climb_down() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphClimbDown))
}

pub fn morph_climb_clear() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphClimbClear))
}

pub fn morph_climb_dip() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphClimbDip))
}

// ---------------------------------------------------------------------------
// Roaming (exploration 0023, `valley::roam`)
// ---------------------------------------------------------------------------

/// **How far past its own edge a creature is far from home**: what giving up
/// counts the time spent beyond.
pub fn roam_far() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamFar)).max(Fx::ZERO)
}

/// **How long a creature after somebody, with no egg to get back, keeps at it
/// far from home** before it gives up and walks home, in frames -- for one
/// that hunts; [`roam_keeps_at_it`] scales it by temperament.
pub fn roam_give_up_frames() -> u32 {
    (oven::scalar(Scalar::RoamGiveUpTime).max(1) as u32).saturating_mul(crate::TICK_HZ)
}

/// **How far past its edge it gives up at once**, however long it has been.
pub fn roam_give_up_distance() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamGiveUpDistance)).max(Fx::ONE)
}

/// **How much of a hunting creature's persistence one of this temperament
/// has**, in percent: territorial and peaceful ones give up sooner.
pub fn roam_keeps_at_it(t: crate::valley::ranges::Temperament) -> i32 {
    use crate::valley::ranges::Temperament as T;
    match t {
        T::Hunting => 100,
        T::Territorial { .. } => oven::scalar(Scalar::RoamTerritorial).max(0),
        T::Peaceful => oven::scalar(Scalar::RoamPeaceful).max(0),
        T::Skittish => 0,
    }
}

/// **Its pace travelling after somebody**, times its gallop.
pub fn roam_pace() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamPace)).max(Fx::ratio(1, 10))
}

/// **The pull of home**: its pace walking back, times its gallop.
pub fn roam_home_pace() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamHomePace)).max(Fx::ratio(1, 20))
}

/// **Within this of whoever it is after, it fights as it does at home**:
/// its own brain picks where to stand. Further, it travels.
pub fn roam_engage() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamEngage)).max(Fx::ONE)
}

/// **Walking home, it is gone once nobody is within this**: its hunt calms.
pub fn roam_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamReach)).max(Fx::ONE)
}

/// **How far ahead it looks for a way through**: the probe its steering
/// tries each heading with.
pub fn roam_probe() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamProbe)).max(Fx::ONE)
}

/// **The highest step it walks up**, out of its bounds, between two points
/// its probe tries.
pub fn roam_step() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamStep)).max(Fx::ZERO)
}

/// **The deepest drop it walks down.**
pub fn roam_drop() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamDrop)).max(Fx::ZERO)
}

/// **Within this of a doorway it is going through, it is through**: it
/// heads for the far side.
pub fn roam_door() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamDoor)).max(Fx::ratio(1, 4))
}

/// **Out of its home, the world moves into a place nearer the fighters only
/// once it is this much nearer** than the one it is in: so it does not move
/// back and forth on a line between two.
pub fn roam_reframe() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RoamReframe)).max(Fx::ONE)
}

/// **A Black spike that lands erupts out of the blow** (2026-10-19), worth
/// this much of what the spike dealt: the finisher of a bleed starts its own
/// chain, so it never needs a stain under it to begin one.
pub fn spike_hit_erupts() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpikeHitErupts).max(0))
}

/// **An eruption spreads out over this many frames** (2026-10-19) rather than
/// appearing whole, and sets off each stain its edge reaches on the way: a
/// chain of blasts, one setting off the next.
pub fn erupt_spread() -> u16 {
    oven::scalar(Scalar::EruptSpread).max(1) as u16
}

/// **An eruption out of a stain is worth the blood in it** (2026-10-19),
/// times this: a bleed tick's small stain is a small blast, a big pool a big
/// one. Before, every stain erupted for the spike's row whatever its size,
/// and a bleed's scattered ticks went up as a minefield.
pub fn stain_erupts() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StainErupts).max(0))
}

// ---------------------------------------------------------------------------
// The Dual mage's magic is aimed at her (2026-11-04)
// ---------------------------------------------------------------------------
//
// See `docs/design/exploration/0037_dual_mage_the_razor_edge.md`.

/// How far behind her middle the beings strike from, along the line from what
/// she is aiming at through her. See `aim::behind`.
pub fn behind_back() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BehindBack)).max(Fx::ZERO)
}

/// How high over her middle they strike from: over her shoulder, so the line
/// narrowly misses her.
pub fn behind_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BehindRise)).max(Fx::ZERO)
}

/// How fast the spring out of an annihilation sends her up.
pub fn spring_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpringLift)).max(Fx::ZERO)
}

/// How fast it carries her the way she is holding.
pub fn spring_along() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpringAlong)).max(Fx::ZERO)
}

/// What each spring after the first in one airtime is worth of the one
/// before. The air gives less each time you ask, and a hit gives one back.
pub fn spring_falloff() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpringFalloff)).clamp(Fx::ZERO, Fx::ONE)
}

/// How fast she lunges clear of her own lance, the way she holds (back from
/// what she aimed at, holding nothing).
pub fn lance_lunge() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LanceLunge)).max(Fx::ZERO)
}

/// And how fast she rises as she lunges.
pub fn lance_lunge_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LanceLungeUp)).max(Fx::ZERO)
}

/// How fast the storm's dash carries her: in to the crosshair's spot, and out
/// again as the lightning comes down on it.
pub fn storm_dash() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StormDash)).max(Fx::ONE)
}

/// How fast the storm's carry-through sends her on: the way she holds, or the
/// way she came, holding nothing (2026-11-06; it dashed her back out before).
pub fn storm_out() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StormOut)).max(Fx::ZERO)
}

/// How fast Ascension's wave rises on its own, in bar units a second.
pub fn wave_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaveRise)).max(Fx::ZERO)
}

/// How far back each move she throws while ascending pushes it.
pub fn wave_vent() -> i32 {
    oven::scalar(Scalar::WaveVent).max(0)
}

/// Where the wave breaks: past this the beings strike at her unbidden.
pub fn wave_breaks() -> i32 {
    oven::scalar(Scalar::WaveBreaks).clamp(0, 100)
}

/// How often an unbidden strike comes with the wave just past its break; it
/// comes twice as often with the wave at the top.
pub fn unbidden_every() -> u32 {
    oven::scalar(Scalar::UnbiddenEvery).clamp(4, 240) as u32
}

/// How long between an unbidden strike being called down and it landing: the
/// time she has to leave.
pub fn unbidden_warn() -> u8 {
    oven::scalar(Scalar::UnbiddenWarn).clamp(1, 120) as u8
}

/// What an unbidden strike does to her if she is still there. The only thing
/// of hers that ever hurts her.
pub fn unbidden_damage() -> i32 {
    oven::scalar(Scalar::UnbiddenDamage).max(0)
}

/// How far from where it lands an unbidden strike reaches.
pub fn unbidden_radius() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::UnbiddenRadius)).max(Fx::ratio(1, 10))
}

/// How far to her side the being over that shoulder strikes from: the light
/// one over her right, the dark one over her left. See `aim::behind`.
pub fn behind_side() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BehindSide)).max(Fx::ZERO)
}

/// How long after one of her strikes lands a hold thrown is primed.
pub fn primed_for() -> u8 {
    oven::scalar(Scalar::PrimedFor).clamp(0, 120) as u8
}

/// What share of its wind-up a primed hold keeps: the rest is skipped.
pub fn primed_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PrimedShare)).clamp(Fx::ZERO, Fx::ONE)
}

/// How much of its own bar a big hold spends on the press: the lance her
/// light, the storm her dark.
pub fn lance_spends() -> i32 {
    oven::scalar(Scalar::LanceSpends).max(0)
}

/// How much bigger the grand annihilation is than an ordinary one.
pub fn grand_size() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GrandSize)).max(Fx::ONE)
}

/// What the grand annihilation is worth, as a multiple of an ordinary one.
pub fn grand_power() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GrandPower)).max(Fx::ONE)
}

// The world bleeds (2026-11-04, exploration 0038).

/// How fast the scythe's head flies out on its chain.
pub fn cast_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CastSpeed).max(0))
}

/// How long the head holds what it bit before it wrenches free.
pub fn cast_holds() -> u16 {
    oven::scalar(Scalar::CastHolds).clamp(0, u16::MAX as i32) as u16
}

/// What a fighter the head holds moves at.
pub fn cast_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CastSlow).max(0))
}

/// The shortest the chain is held at: the leash is the distance at the bite, never less than this.
pub fn cast_least_leash() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CastLeastLeash).max(0))
}

/// How long the wrench staggers a fighter it tears free of.
pub fn cast_stagger() -> u16 {
    oven::scalar(Scalar::CastStagger).clamp(0, u16::MAX as i32) as u16
}

/// How hard the wrench shoves that fighter toward her: not all the way.
pub fn cast_shove() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CastShove).max(0))
}

/// How fast the head drags home along the floor, reaping what is on its line.
pub fn cast_drag() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CastDrag).max(0))
}

/// How much a bite in terrain bleeds: the pool it leaves.
pub fn cast_bleeds() -> i32 {
    oven::scalar(Scalar::CastBleeds).max(0)
}

/// How fast the zip hauls her to the head.
pub fn zip_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ZipSpeed).max(0))
}

/// How much of the zip's speed she keeps on arrival.
pub fn zip_keeps() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ZipKeeps).max(0))
}

/// A jump pressed within this many frames of the zip's end is thrown on arrival, the Reaver's dash jump.
pub fn zip_jump_buffer() -> u16 {
    oven::scalar(Scalar::ZipJumpBuffer).clamp(0, u16::MAX as i32) as u16
}

/// What the third Rend of a string hits for.
pub fn rend_third() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RendThird).max(0))
}

/// How near a plant of hers has to be to the one she seized for her to throw them on to it.
pub fn seize_plant_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SeizePlantReach).max(0))
}

/// How far out round the slammed body its blood lands.
pub fn seize_ring() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SeizeRing).max(0))
}

/// How hard an air seize drives them down at what is below.
pub fn seize_drive() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SeizeDrive).max(0))
}

/// A pool this small or smaller rises fastest.
pub fn spike_small_pool() -> i32 {
    oven::scalar(Scalar::SpikeSmallPool).max(0)
}

/// A pool this big or bigger rises slowest.
pub fn spike_big_pool() -> i32 {
    oven::scalar(Scalar::SpikeBigPool).max(0)
}

/// How long a small pool takes to rise: a footprint, a cut in stone.
pub fn spike_rise_small() -> u16 {
    oven::scalar(Scalar::SpikeRiseSmall).clamp(0, u16::MAX as i32) as u16
}

/// How long a fighter's worth of blood (the pool full-sized at its volume) takes to rise.
pub fn spike_rise_body() -> u16 {
    oven::scalar(Scalar::SpikeRiseBody).clamp(0, u16::MAX as i32) as u16
}

/// How long a big pool takes to rise: a creature's.
pub fn spike_rise_big() -> u16 {
    oven::scalar(Scalar::SpikeRiseBig).clamp(0, u16::MAX as i32) as u16
}

/// How fast her own spike throws her up when it comes up under her: her way up.
pub fn spike_launches_her() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SpikeLaunchesHer).max(0))
}

/// How long a spike stands as a plant after it erupts.
pub fn plant_stands() -> u16 {
    oven::scalar(Scalar::PlantStands).clamp(0, u16::MAX as i32) as u16
}

/// How big a plant stands, as a share of the Elementalist's stone: its width and its height.
pub fn plant_scale() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PlantScale).max(0))
}

/// How near an enemy has to be to a plant's edge for it to lash them.
pub fn plant_lash_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PlantLashReach).max(0))
}

/// How often a plant lashes.
pub fn plant_lash_every() -> u16 {
    oven::scalar(Scalar::PlantLashEvery).clamp(0, u16::MAX as i32) as u16
}

/// What a lash slows its victim to.
pub fn plant_lash_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PlantLashSlow).max(0))
}

/// How far a reaped plant's thorns fly.
pub fn thorns_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThornsReach).max(0))
}

/// How wide the cone of thorns opens: the cosine of its half-angle.
pub fn thorns_cone() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThornsCone).max(0))
}

/// How much the floor a grounded Sweep cuts bleeds: the pool it leaves at the arc's middle.
pub fn sweep_bleeds() -> i32 {
    oven::scalar(Scalar::SweepBleeds).max(0)
}

/// How much the floor the Rising reap cuts as she leaves it bleeds.
pub fn rising_reap_bleeds() -> i32 {
    oven::scalar(Scalar::RisingReapBleeds).max(0)
}

/// How long the head holds the world -- a wall, the floor, a stone -- or a
/// creature before it comes home: long enough to choose the zip.
pub fn cast_holds_world() -> u16 {
    oven::scalar(Scalar::CastHoldsWorld).clamp(0, u16::MAX as i32) as u16
}

/// Does a second press while the head is still flying wait for it to bite,
/// and zip then? The alternative drops the press.
pub fn zip_queue() -> bool {
    oven::scalar(Scalar::ZipQueue) != 0
}

/// How long Seize holds what it caught up in the red hand before it brings
/// them down: the beat that says "caught".
pub fn seize_lift() -> u16 {
    oven::scalar(Scalar::SeizeLift).clamp(1, u16::MAX as i32) as u16
}

/// How high over her middle Seize lifts what it caught.
pub fn seize_lift_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SeizeLiftHeight).max(0))
}

/// How fast the scythe's head falls once thrown: it is a weight on a chain.
pub fn cast_gravity() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CastGravity).max(0))
}

/// How fast the head picks up speed reeled home, up to `cast_drag`.
pub fn reel_accel() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ReelAccel).max(1))
}

/// How hard the chain pulls her along it in a zip, up to `zip_speed`.
pub fn zip_pull() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ZipPull).max(1))
}

/// The tug that starts a zip: the speed she has along the chain at once.
pub fn zip_start() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ZipStart).max(0))
}

// Left click on the chain, the shrike, and the Red Hand (2026-11-07).

/// See the Oven's `ReelFull`.
pub fn reel_full() -> u16 {
    oven::scalar(Scalar::ReelFull).clamp(1, u16::MAX as i32) as u16
}

/// See the Oven's `ChainReel`.
pub fn chain_reel() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ChainReel).max(0))
}

/// See the Oven's `ImpaleFor`.
pub fn impale_for() -> u16 {
    oven::scalar(Scalar::ImpaleFor).clamp(1, u16::MAX as i32) as u16
}

/// See the Oven's `ShrikeSpeed`.
pub fn shrike_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ShrikeSpeed).max(0))
}

/// See the Oven's `ClawSlow`.
pub fn claw_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ClawSlow).max(0))
}

/// See the Oven's `ClawGrows`.
pub fn claw_grows() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ClawGrows).max(0))
}

/// See the Oven's `LeapFurther`.
pub fn leap_further() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeapFurther).max(0))
}

/// See the Oven's `LeapHigher`.
pub fn leap_higher() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeapHigher).max(0))
}

/// See the Oven's `LeapHold`.
pub fn leap_hold() -> u16 {
    oven::scalar(Scalar::LeapHold).clamp(1, u16::MAX as i32) as u16
}

/// See the Oven's `FeedGrows`.
pub fn feed_grows() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FeedGrows).max(0))
}

/// See the Oven's `FeedMost`.
pub fn feed_most() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FeedMost).max(0))
}

/// See the Oven's `RendSecond`.
pub fn rend_second() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RendSecond).max(0))
}

/// See the Oven's `RendThirdReach`.
pub fn rend_third_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RendThirdReach).max(0))
}

/// See the Oven's `RendThirdLaunch`.
pub fn rend_third_launch() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::RendThirdLaunch).max(0))
}

/// How long a reaped plant's breaking and its thorns' flight are drawn: the
/// blow was struck the frame it was reaped (`World::reap_the_plant`).
pub fn thorns_for() -> u16 {
    oven::scalar(Scalar::ThornsFor).clamp(1, u16::MAX as i32) as u16
}

/// How many frames more the charge-jump's claw stays out, held to its end:
/// it rides the leap with her. A tap is the row's own.
pub fn leap_rides() -> u16 {
    oven::scalar(Scalar::LeapRides).clamp(0, u16::MAX as i32) as u16
}

/// How long a head that bites nothing flies before it is reeled home.
pub fn head_flight() -> u16 {
    oven::scalar(Scalar::HeadFlight).clamp(1, u16::MAX as i32) as u16
}

/// How long a zip may pull before it gives up.
pub fn zip_limit() -> u16 {
    oven::scalar(Scalar::ZipLimit).clamp(1, u16::MAX as i32) as u16
}

/// The shortest a throw at something close takes to get there.
pub fn cast_quickest() -> u16 {
    oven::scalar(Scalar::CastQuickest).clamp(1, u16::MAX as i32) as u16
}

/// What a zip that ends beside a body keeps of her upward speed, at most.
pub fn zip_body_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ZipBodyRise).max(0))
}

/// How near her a fighter reeled in on the chain is let go, staggered.
pub fn reel_near() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ReelNear).max(0))
}

/// What a major needs of its own bar before it can be thrown: the energy it
/// vents. Full, by default.
pub fn major_needs() -> i32 {
    oven::scalar(Scalar::MajorNeeds).clamp(0, 100)
}

/// The fastest the storm's carry-through sends her upward: it keeps the
/// way she came, but never more lift than this.
pub fn storm_rise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StormRise)).max(Fx::ZERO)
}

/// How far the storm takes her in the air: straight toward the crosshair,
/// up as well as along.
pub fn storm_air() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::StormAir)).max(Fx::ZERO)
}

/// How long the chain stays out on whoever it bound: a second tap in this
/// time yanks them to her.
pub fn chain_out() -> u16 {
    oven::scalar(Scalar::ChainOut).clamp(0, 240) as u16
}

/// How fast the yank drags them to her.
pub fn yank_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::YankSpeed)).max(Fx::ONE)
}

/// The active frame of a strike on which she hops: as it passes her.
pub fn auto_hops_at() -> u16 {
    oven::scalar(Scalar::AutoHopsAt).clamp(0, 30) as u16
}

/// How far in front of her the yank drags them to.
pub fn yank_lands() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::YankLands)).max(Fx::ZERO)
}

/// How fast she dashes out of a major on the press: the strike is coming
/// down where she stood (2026-11-08).
pub fn major_dash() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MajorDash)).max(Fx::ZERO)
}

/// How fast she rises as she dashes out of a major.
pub fn major_dash_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MajorDashUp)).max(Fx::ZERO)
}

/// **The slope band's width**, in slope under `terrain_steepest`; nought
/// switches the band off.
pub fn slope_band() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SlopeBand)).max(Fx::ZERO)
}

/// Where the scramble starts, as a share of the band (0..1).
pub fn slope_scramble_at() -> Fx {
    Fx::ratio(oven::scalar(Scalar::SlopeScrambleAt).clamp(0, 100), 100)
}

/// The uphill pace in the scramble, as a share of a walk (0..1).
pub fn slope_scramble_pace() -> Fx {
    Fx::ratio(oven::scalar(Scalar::SlopeScramblePace).clamp(0, 100), 100)
}

/// How fast a body is slid back past the edge, while the band is on.
pub fn slope_slide_back() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SlopeSlideBack)).max(Fx::ZERO)
}

/// Is the steepness of the land judged by the whole length of its gradient
/// (the same in every direction) rather than per axis? See
/// `Scalar::SlopeRound`.
pub fn slope_round() -> bool {
    oven::scalar(Scalar::SlopeRound) != 0
}

// ---------------------------------------------------------------------------
// Salvage: the wreck's gear as the Novice carries it (`crate::salvage`)
// ---------------------------------------------------------------------------

/// Frames from one bare-handed swing sent to the next.
pub fn salvage_hand_rest() -> i32 {
    oven::scalar(Scalar::SalvageHandRest)
}
/// Percent of every hit a jerkin turns.
pub fn salvage_jerkin_soak() -> i32 {
    oven::scalar(Scalar::SalvageJerkinSoak)
}
/// Damage a jerkin turns before it splits.
pub fn salvage_jerkin_worth() -> i32 {
    oven::scalar(Scalar::SalvageJerkinWorth)
}
/// Percent of every hit a mail coat turns.
pub fn salvage_mail_soak() -> i32 {
    oven::scalar(Scalar::SalvageMailSoak)
}
/// Damage a mail coat turns before it gives.
pub fn salvage_mail_worth() -> i32 {
    oven::scalar(Scalar::SalvageMailWorth)
}
/// Frames after a dodge that mail keeps the next one away.
pub fn salvage_mail_lock() -> i32 {
    oven::scalar(Scalar::SalvageMailLock)
}
/// Health a salve heals.
pub fn salvage_salve_heals() -> i32 {
    oven::scalar(Scalar::SalvageSalveHeals)
}
/// Salves a Novice carries at most.
pub fn salvage_salve_carry() -> i32 {
    oven::scalar(Scalar::SalvageSalveCarry)
}
/// The share per cent of what a salve mends a seat must be missing before the
/// world will let it take one.
pub fn salvage_salve_floor() -> i32 {
    oven::scalar(Scalar::SalvageSalveFloor)
}

/// How near a piece of the wreck must be to be taken.
pub fn salvage_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SalvageReach))
}
/// How far off the wagon's creak is heard.
pub fn salvage_heard() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::SalvageHeard))
}

// ---------------------------------------------------------------------------
// The morph's appetite (`crate::appetite`)
// ---------------------------------------------------------------------------

/// Seconds of fighting creatures between one meal and the next.
pub fn morph_fight() -> i32 {
    oven::scalar(Scalar::MorphFight)
}
/// The steps its hunger is read in, from sated up to eating.
pub fn morph_steps() -> i32 {
    oven::scalar(Scalar::MorphSteps)
}
/// Frames a meal's virtue is lent.
pub fn morph_virtue() -> i32 {
    oven::scalar(Scalar::MorphVirtue)
}
/// Percent of every hit a hide part's ward turns.
pub fn morph_ward() -> i32 {
    oven::scalar(Scalar::MorphWard)
}
/// Percent added to every blow by another part's edge.
pub fn morph_edge() -> i32 {
    oven::scalar(Scalar::MorphEdge)
}
/// First offer by the wagon, before the companion has joined. The original
/// two-metre reach is shorter than collecting a loose part.
pub fn morph_offer_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphOfferReach))
}
/// Keep a hand on the landing from reaching through the tier above.
pub fn morph_offer_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphOfferHeight))
}
/// Both plate and witness use the original two-metre vertical allowance.
pub fn proof_height() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ProofHeight))
}
/// Three metres toward the witness leaves the plate clear of the frill.
pub fn proof_offset() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ProofOffset))
}
/// The first swell leads the breach by four minutes (intro script, scene 3).
/// Keep it inside the six-minute approach with time to wake before it starts.
pub fn pit_warning_lead() -> i32 {
    oven::scalar(Scalar::PitWarningLead)
}
/// How near a part, or the morph, must be to be taken up.
pub fn morph_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphReach))
}
/// How near a part must come for a caged morph to strain at it.
pub fn morph_sense() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::MorphSense))
}

// ---------------------------------------------------------------------------
// Water (`crate::water`)
// ---------------------------------------------------------------------------

/// Wading, no slowing in water shallower than this (the knee).
pub fn water_knee() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterKnee))
}

/// Wading, the slowing is full at this depth (the waist).
pub fn water_waist() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterWaist))
}

/// Wading, how fast a body walks at the waist, as a share of its walk.
pub fn water_waist_slow() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterWaistSlow))
}

/// Water this deep is over a body's head: it swims, and does not walk the bed.
pub fn water_swim_from() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterSwimFrom))
}

/// May a swimmer attack, cast and dodge?
pub fn water_fight() -> bool {
    oven::scalar(Scalar::WaterFight) != 0
}

/// A swimmer's dodge, as a share of the dodge's length.
pub fn water_dodge() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterDodge))
}

/// Swimming, how fast, as a share of the walk.
pub fn water_swim_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterSwimSpeed))
}

/// Swimming, how far under the surface the feet hang.
pub fn water_float() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterFloat))
}

/// Swimming, the fastest the body comes to its line at the surface (m/s).
pub fn water_buoy() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterBuoy))
}

/// Swimming, a bank this high over the surface can be climbed onto.
pub fn water_climb_out() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterClimbOut))
}

/// Climbing out of the water, how long on to a bank level with the surface.
pub fn water_out_quick() -> u8 {
    oven::scalar(Scalar::WaterOutQuick).clamp(1, 60) as u8
}

/// Climbing out of the water, how long on to the highest bank she can climb
/// (`water_climb_out` over the surface).
pub fn water_out_slow() -> u8 {
    oven::scalar(Scalar::WaterOutSlow).clamp(1, 90) as u8
}

/// Climbing out of the water, the share of it (%) after which a jump leaves it.
pub fn water_out_jump() -> u8 {
    oven::scalar(Scalar::WaterOutJump).clamp(1, 100) as u8
}

/// Swimming, how far one stroke of both arms carries her: the length of a
/// swimmer's `Player::stride`.
pub fn water_stroke() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterStroke)).max(Fx::ONE)
}

/// Landing in water, how much of a fall is left to pay, in hundredths.
pub fn fall_water() -> i32 {
    oven::scalar(Scalar::FallWater).clamp(0, 100)
}

/// How deep water has to be to take a fall ([`fall_water`]).
pub fn fall_water_from() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FallWaterFrom))
}

/// The most of a whole bar one fall takes in the Underfall, in hundredths.
pub fn fall_most() -> i32 {
    oven::scalar(Scalar::FallMost).clamp(1, 100)
}

/// Holding a pod (`crate::glide`), how fast it goes forward.
pub fn glide_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GlideSpeed))
}

/// Holding a pod, how fast it comes down.
pub fn glide_sink() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GlideSink))
}

/// Holding a pod, how fast it turns toward the look, degrees a second.
pub fn glide_turn() -> i32 {
    oven::scalar(Scalar::GlideTurn)
}

/// How near a pod hands take it.
pub fn glide_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GlideReach))
}

/// How many frames a pod draws a body up over.
pub fn glide_ease() -> u8 {
    oven::scalar(Scalar::GlideEase).clamp(1, 60) as u8
}

/// How long a taken pod is gone.
pub fn glide_regrow() -> u16 {
    oven::scalar(Scalar::GlideRegrow).clamp(1, 3600) as u16
}

/// The steepest a water's surface may be and still be swum, rise over run.
pub fn water_swim_slope() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterSwimSlope))
}

/// A creature on foot refuses a step into water deeper than this.
pub fn water_roam_deep() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterRoamDeep))
}

/// Swimming, how far past the body's width a bank is looked for.
pub fn water_climb_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterClimbReach))
}

/// A shot under water, how fast it travels, as a share of its speed in air.
pub fn water_shot_pace() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterShotPace))
}

/// How much of a shot's reach water lets it keep: at 1 it gets as far as in
/// air, only later; at 0 a metre of water spends as much more of it as the
/// shot is slower there (`crate::water`).
pub fn water_shot_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterShotReach))
}

/// The least of its damage a shot fades to under water.
pub fn water_shot_least() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterShotLeast))
}

/// Metres of water along its path after which a shot's damage is at its least.
pub fn water_shot_fade() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterShotFade))
}

/// What share of its damage fire burns at over water deeper than the knee.
pub fn water_fire_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::WaterFireShare))
}

/// How near a fighter is for a herd to mind him, metres.
pub fn herd_minds() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdMinds))
}

/// Half the lane a herd's members leave him, metres.
pub fn herd_lane() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdLane))
}

/// How far to either side of him they move aside at all, metres.
pub fn herd_wide() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdWide))
}

/// How far ahead of him and behind the lane runs, metres.
pub fn herd_long() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdLong))
}

/// How far one beside a blow bursts away from it, metres.
pub fn herd_burst() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdBurst))
}

/// Frames a struck herd takes to burst out.
pub fn herd_bursts() -> i32 {
    oven::scalar(Scalar::HerdBursts)
}

/// Frames it stays scattered.
pub fn herd_stays() -> i32 {
    oven::scalar(Scalar::HerdStays)
}

/// Frames it takes to come together again.
pub fn herd_gathers() -> i32 {
    oven::scalar(Scalar::HerdGathers)
}

/// The share of a blow's damage a scattered herd takes.
pub fn herd_scattered() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdScattered))
}

/// How far from a blow none of a herd moves at all, metres.
pub fn herd_burst_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdBurstReach))
}

/// How many animals a herd is.
pub fn herd_many() -> i32 {
    oven::scalar(Scalar::HerdMany)
}

/// How fast a herd fans out around an obstacle, metres back per metre along.
pub fn herd_fan() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdFan))
}

/// How far about its middle a herd stands, metres.
pub fn herd_spread() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdSpread))
}

/// How long one animal of a herd is, metres.
pub fn herd_long_each() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdLongEach))
}

/// How high a startled one bounds, metres.
pub fn herd_leap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdLeap))
}

/// Twice what one bound covers, metres.
pub fn herd_leap_long() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdLeapLong))
}

/// How far off its even place one of a herd may stand, a share.
pub fn herd_loose() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdLoose))
}

/// The share of the spread all but the stragglers keep within.
pub fn herd_core() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdCore))
}

/// One in this many of a herd is a straggler.
pub fn herd_stragglers() -> i32 {
    oven::scalar(Scalar::HerdStragglers)
}

/// How far round the middle one of a herd is nudged at the loosest (turns).
pub fn herd_round() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::HerdRound))
}

/// How long the teacher's flash gathers, frames.
pub fn teach_warning() -> i32 {
    oven::scalar(Scalar::TeachWarning)
}

/// How near somebody is when the teacher begins its flash, metres.
pub fn teach_from() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::TeachFrom))
}

/// The first hunt's small grazers' health, in times the teacher's.
pub fn first_small_health() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstSmallHealth))
}

/// The first small hunt's animal's health, as a multiple of the teacher's.
pub fn first_hunt_health() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstHuntHealth))
}

/// DEV: the length a stood body is brought to, metres, 0 its own.
pub fn bred_stand_length() -> i32 {
    oven::scalar(Scalar::BredStandLength)
}

/// SCAFFOLDING: the pick the quarry shows (`stand`), 0 none.
pub fn bred_stand() -> i32 {
    oven::scalar(Scalar::BredStand)
}

/// SCAFFOLDING: the pick the `i`th small one shows.
pub fn bred_stand_slot(i: usize) -> i32 {
    oven::scalar(match i {
        0 => Scalar::BredStand1,
        1 => Scalar::BredStand2,
        _ => Scalar::BredStand3,
    })
}

/// Extra frames under guard after each recovery of the first quarry.
pub fn first_hunt_rest() -> i32 {
    oven::scalar(Scalar::FirstHuntRest)
}

/// How near its mark somebody has to stand for it to keep its wounds, metres.
pub fn first_hunt_left() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstHuntLeft))
}

/// What the teacher's flash deals.
pub fn teach_damage() -> i32 {
    oven::scalar(Scalar::TeachDamage)
}

/// How far short of its whole stand a wide-legged body's room may be, metres.
pub fn bred_leg_slack() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BredLegSlack))
}

// **The cart** (`crate::cart`).
pub fn cart_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartReach))
}
pub fn cart_haul_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartHaulReach))
}
pub fn cart_haul_length() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartHaulLength))
}
pub fn cart_haul_stiff() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartHaulStiff))
}
pub fn cart_haul_damp() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartHaulDamp))
}
pub fn cart_haul_most() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartHaulMost))
}
pub fn cart_haul_walk() -> i32 {
    oven::scalar(Scalar::CartHaulWalk).max(1)
}
pub fn cart_haul_held() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartHaulHeld))
}
pub fn cart_haul_give() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartHaulGive))
}
pub fn cart_haul_snap() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartHaulSnap))
}
pub fn cart_skid_drag() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartSkidDrag))
}
pub fn cart_open_drag() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartOpenDrag))
}
pub fn cart_side_give() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartSideGive))
}
pub fn cart_grip() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartGrip))
}
pub fn cart_top_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartTopSpeed))
}
pub fn cart_turn_gain() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartTurnGain))
}
pub fn cart_turn_most() -> i32 {
    oven::scalar(Scalar::CartTurnMost).max(1)
}
pub fn cart_turn_ease() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartTurnEase))
}
pub fn cart_turn_still() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartTurnStill))
}
pub fn cart_open_frames() -> i32 {
    oven::scalar(Scalar::CartOpenFrames).max(1)
}
/// How quickly the cart comes up on to broken ground or down off it.
pub fn cart_rides() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartRides))
}
/// How quickly it tips on broken ground, slope a second.
pub fn cart_tips() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartTips))
}
/// Ground this much over an end of the cart stops it.
pub fn cart_step() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartStep))
}
pub fn cart_dev_ahead() -> i32 {
    oven::scalar(Scalar::CartDevAhead).max(1)
}
pub fn cart_open_turn_loss() -> i32 {
    oven::scalar(Scalar::CartOpenTurnLoss).clamp(0, 100)
}
pub fn cart_steepest() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartSteepest))
}
// The irons and their lines (`crate::irons`).
pub fn cart_engine_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartEngineReach))
}
pub fn cart_iron_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartIronSpeed))
}
pub fn cart_iron_range() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartIronRange))
}
pub fn cart_iron_girth() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartIronGirth))
}
pub fn cart_iron_damage() -> i32 {
    oven::scalar(Scalar::CartIronDamage)
}
pub fn cart_iron_body_damage() -> i32 {
    oven::scalar(Scalar::CartIronBodyDamage)
}
pub fn cart_iron_knock() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartIronKnock))
}
pub fn cart_iron_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartIronLift))
}
pub fn cart_iron_socket() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartIronSocket))
}
pub fn cart_iron_holds_size() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartIronHoldsSize))
}

/// How far from the lip the line begins to bear on the prow, in metres.
pub fn cart_tow_transfer() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartTowTransfer)).max(Fx::ratio(1, 2))
}

pub fn cart_line_out() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineOut))
}
pub fn cart_line_slack() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineSlack))
}
pub fn cart_line_stiff() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineStiff))
}
pub fn cart_line_damp() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineDamp))
}
pub fn cart_line_most() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineMost))
}
pub fn cart_line_loose() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineLoose))
}
pub fn cart_line_reel() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineReel))
}
pub fn cart_line_end() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineEnd))
}
pub fn cart_line_end_most() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineEndMost))
}
pub fn cart_lone_most() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLoneMost))
}
pub fn cart_lone_drag() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLoneDrag))
}
pub fn cart_line_give() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineGive))
}
pub fn cart_line_turn_most() -> i32 {
    oven::scalar(Scalar::CartLineTurnMost)
}
pub fn cart_jerk_share() -> i32 {
    oven::scalar(Scalar::CartJerkShare).clamp(0, 100)
}
pub fn cart_jerk_most() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartJerkMost))
}
pub fn cart_throw_jerk() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartThrowJerk))
}
pub fn cart_throw_back() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartThrowBack))
}
pub fn cart_throw_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartThrowUp))
}
pub fn cart_line_falls() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::CartLineFalls))
}
pub fn cart_fall_frames() -> i32 {
    oven::scalar(Scalar::CartFallFrames).max(1)
}
pub fn cart_load_frames() -> i32 {
    oven::scalar(Scalar::CartLoadFrames).max(1)
}

// ---------------------------------------------------------------- the quarry's tail

/// Half its thickness at the root (m).
pub fn quarry_thick() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryThick))
}

/// How much of that is gone at the tip (m).
pub fn quarry_tapers() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryTapers))
}

/// Its health.
pub fn quarry_health() -> i32 {
    oven::scalar(Scalar::QuarryHealth)
}

/// A plate breaks after this much on it.
pub fn quarry_plate() -> i32 {
    oven::scalar(Scalar::QuarryPlate)
}

/// A blow on a whole plate goes through it by (x).
pub fn quarry_through_whole() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryThroughWhole))
}

/// On a cracked one (x).
pub fn quarry_through_cracked() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryThroughCracked))
}

/// Where a plate is off (x).
pub fn quarry_through_off() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryThroughOff))
}

/// An opened plate closes over this many frames.
pub fn quarry_shuts() -> i32 {
    oven::scalar(Scalar::QuarryShuts)
}

/// It is held at most this long.
pub fn quarry_hold() -> i32 {
    oven::scalar(Scalar::QuarryHold)
}

/// And not again for.
pub fn quarry_held_again() -> i32 {
    oven::scalar(Scalar::QuarryHeldAgain)
}

/// It is under the ground at least.
pub fn quarry_stays_under() -> i32 {
    oven::scalar(Scalar::QuarryStaysUnder)
}

/// It goes under the ground at (m/s).
pub fn quarry_swims() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarrySwims))
}

/// It rises and sinks over broken ground at (m/s).
pub fn quarry_climbs() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryClimbs))
}

/// On a line, it goes this far past somebody before it comes up (m).
pub fn quarry_passes() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryPasses))
}

/// It comes up this far off somebody (m).
pub fn quarry_comes_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryComesUp))
}

/// The ground works this long before it breaks out.
pub fn quarry_warns() -> i32 {
    oven::scalar(Scalar::QuarryWarns)
}

/// Breaking out deals.
pub fn quarry_bursts() -> i32 {
    oven::scalar(Scalar::QuarryBursts)
}

/// It stands over them at least this long.
pub fn quarry_looms() -> i32 {
    oven::scalar(Scalar::QuarryLooms)
}

/// And this long more after a blow.
pub fn quarry_rests() -> i32 {
    oven::scalar(Scalar::QuarryRests)
}

/// It turns at (turns a second).
pub fn quarry_turns() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryTurns))
}

/// On the run, fresh, it goes at (m/s).
pub fn quarry_runs() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryRuns))
}

/// And spent (m/s).
pub fn quarry_runs_spent() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryRunsSpent))
}

/// It works up to its speed over.
pub fn quarry_runs_up() -> i32 {
    oven::scalar(Scalar::QuarryRunsUp)
}

/// Its wind gone, it runs on this long before it goes under.
pub fn quarry_runs_on() -> i32 {
    oven::scalar(Scalar::QuarryRunsOn)
}

/// Both lines cut, it pulls up over.
pub fn quarry_stops() -> i32 {
    oven::scalar(Scalar::QuarryStops)
}

/// The half circles of the lane on the plain are this wide round (m).
pub fn quarry_ring() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryRing))
}

/// Its run bends no tighter than a circle of (m).
pub fn quarry_bend() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryBend))
}

/// Its end comes round after the cart at (turns a second).
pub fn quarry_trails() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryTrails))
}

/// Running, it whips this far to each side (m).
pub fn quarry_whips() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryWhips))
}

/// A whip to one side and back takes.
pub fn quarry_whip_every() -> i32 {
    oven::scalar(Scalar::QuarryWhipEvery)
}

/// On the run it beats the ground every.
pub fn quarry_beats() -> i32 {
    oven::scalar(Scalar::QuarryBeats)
}

/// A taut line takes of its wind a second (x of all).
pub fn quarry_tires_line() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryTiresLine))
}

/// And running flat out on a line, a second (x).
pub fn quarry_tires_run() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryTiresRun))
}

/// With every line slack it gets back a second (x).
pub fn quarry_recovers() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryRecovers))
}

/// Pain inside its sockets that rouses it.
pub fn quarry_roused() -> i32 {
    oven::scalar(Scalar::QuarryRoused)
}

/// More health and plate worth for each hunter after the first (x).
pub fn quarry_more() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryMore))
}

/// It looms and rests the shorter for each hunter after the first (x).
pub fn quarry_hastes() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryHastes))
}

/// It lays itself down no further off than (m).
pub fn quarry_reach() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryReach))
}

/// It is reared this long before it comes down.
pub fn quarry_rear() -> i32 {
    oven::scalar(Scalar::QuarryRear)
}

/// And stops following him this long before.
pub fn quarry_commits() -> i32 {
    oven::scalar(Scalar::QuarryCommits)
}

/// It lies there for.
pub fn quarry_down() -> i32 {
    oven::scalar(Scalar::QuarryDown)
}

/// Coming down deals.
pub fn quarry_slam() -> i32 {
    oven::scalar(Scalar::QuarrySlam)
}

/// The ground it lands on shakes this far round its end (m).
pub fn quarry_shock() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryShock))
}

/// The shake of the ground where it lands deals.
pub fn quarry_shake() -> i32 {
    oven::scalar(Scalar::QuarryShake)
}

/// It is drawn back this long before it sweeps.
pub fn quarry_cocks() -> i32 {
    oven::scalar(Scalar::QuarryCocks)
}

/// A sweep deals.
pub fn quarry_sweep() -> i32 {
    oven::scalar(Scalar::QuarrySweep)
}

/// A plate coming off takes of its health.
pub fn quarry_plate_takes() -> i32 {
    oven::scalar(Scalar::QuarryPlateTakes)
}

/// A blow on a cracked plate opens it this far.
pub fn quarry_blow_opens() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryBlowOpens))
}

/// Vise, the ridge runs its whole reach in (frames).
pub fn vise_run() -> u16 {
    oven::scalar(Scalar::ViseRun).max(0) as u16
}

/// Vise, ridge speed off her feet, of its mean.
pub fn vise_starts_at() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ViseStartsAt))
}

/// Vise, the fingers close over (frames).
pub fn vise_close() -> u16 {
    oven::scalar(Scalar::ViseClose).max(0) as u16
}

/// Vise, stands on nothing for (frames).
pub fn vise_stand() -> u16 {
    oven::scalar(Scalar::ViseStand).max(0) as u16
}

/// Vise, crumbles over (frames).
pub fn vise_crumble() -> u16 {
    oven::scalar(Scalar::ViseCrumble).max(0) as u16
}

/// Vise, holds a fighter or a small animal (frames).
pub fn vise_pin() -> u16 {
    oven::scalar(Scalar::VisePin).max(0) as u16
}

/// Vise, ridge damage.
pub fn vise_ridge_damage() -> i32 {
    oven::scalar(Scalar::ViseRidgeDamage)
}

/// Vise, ridge hitstun.
pub fn vise_ridge_stun() -> u16 {
    oven::scalar(Scalar::ViseRidgeStun).max(0) as u16
}

/// Vise, ridge throws aside at.
pub fn vise_ridge_toss() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ViseRidgeToss))
}

/// Vise, ridge throws up at.
pub fn vise_ridge_lift() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ViseRidgeLift))
}

/// Vise, ridge half-width.
pub fn vise_ridge_half() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ViseRidgeHalf))
}

/// Vise, ridge strikes about this high.
pub fn vise_ridge_up() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ViseRidgeUp))
}

/// Vise, ridge climbs this far over its ends.
pub fn vise_climbs() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ViseClimbs))
}

/// Vise, fingers on a fighter stand.
pub fn vise_tall() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ViseTall))
}

/// Vise, fingers on something big stand.
pub fn vise_tall_big() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ViseTallBig))
}

/// Vise, fingers on a small animal stand.
pub fn vise_tall_small() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ViseTallSmall))
}

/// Thorns, the threads reach her hand and wind in.
pub fn thorns_draw() -> u16 {
    oven::scalar(Scalar::ThornsDraw).max(0) as u16
}

/// Thorns, everything stops for.
pub fn thorns_beat() -> u16 {
    oven::scalar(Scalar::ThornsBeat).max(0) as u16
}

/// Thorns, it goes back into the wound in.
pub fn thorns_back() -> u16 {
    oven::scalar(Scalar::ThornsBack).max(0) as u16
}

/// Thorns, between one step of the burst and the next.
pub fn thorns_step() -> u16 {
    oven::scalar(Scalar::ThornsStep).max(0) as u16
}

/// Thorns, stand for.
pub fn thorns_stand() -> u16 {
    oven::scalar(Scalar::ThornsStand).max(0) as u16
}

/// Thorns, crumble over.
pub fn thorns_crumble() -> u16 {
    oven::scalar(Scalar::ThornsCrumble).max(0) as u16
}

/// Thorns, recovery when her hand closes on nothing.
pub fn thorns_empty() -> u16 {
    oven::scalar(Scalar::ThornsEmpty).max(0) as u16
}

/// Thorns, force a cracked plate of the tail open.
pub fn thorns_opens() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::ThornsOpens))
}

/// Twin lance, thrusts out to its end in (frames).
pub fn twin_out() -> u16 {
    oven::scalar(Scalar::TwinOut).max(0) as u16
}

/// Twin lance, unravels over (frames).
pub fn twin_linger() -> u16 {
    oven::scalar(Scalar::TwinLinger).max(0) as u16
}

/// Lying, it rolls only for a crew this big.
pub fn quarry_roll_crew() -> i32 {
    oven::scalar(Scalar::QuarryRollCrew)
}

/// And with this many of them close.
pub fn quarry_roll_near() -> i32 {
    oven::scalar(Scalar::QuarryRollNear)
}

/// Close is this far off its side, metres.
pub fn quarry_roll_within() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryRollWithin))
}

/// It has lain this long when it rolls.
pub fn quarry_roll_after() -> i32 {
    oven::scalar(Scalar::QuarryRollAfter)
}

/// It gathers this long before it rolls.
pub fn quarry_roll_warns() -> i32 {
    oven::scalar(Scalar::QuarryRollWarns)
}

/// It rolls this far round its root, turns.
pub fn quarry_roll_turns() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarryRollTurns))
}

/// And this much more for each hunter after the third.
pub fn quarry_roll_more() -> i32 {
    oven::scalar(Scalar::QuarryRollMore)
}

/// Rolled on, it deals.
pub fn quarry_roll() -> i32 {
    oven::scalar(Scalar::QuarryRoll)
}

/// More health and plate worth for the second hunter.
pub fn quarry_second() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::QuarrySecond))
}

/// Lever, crosses to the body in (frames).
pub fn lever_go() -> u16 {
    oven::scalar(Scalar::LeverGo).max(0) as u16
}

/// Lever, the wrench after the blade is in (frames).
pub fn lever_pry() -> u16 {
    oven::scalar(Scalar::LeverPry).max(0) as u16
}

/// Lever, holds on it after the wrench (frames).
pub fn lever_hold() -> u16 {
    oven::scalar(Scalar::LeverHold).max(0) as u16
}

/// Lever, goes back off it in (frames).
pub fn lever_back() -> u16 {
    oven::scalar(Scalar::LeverBack).max(0) as u16
}

/// Lever, the shadow fades over (frames).
pub fn lever_linger() -> u16 {
    oven::scalar(Scalar::LeverLinger).max(0) as u16
}

/// Lever, the wrench's damage.
pub fn lever_wrench_damage() -> i32 {
    oven::scalar(Scalar::LeverWrenchDamage)
}

/// Lever, the wrench's impact freeze (frames).
pub fn lever_freeze() -> u16 {
    oven::scalar(Scalar::LeverFreeze).max(0) as u16
}

/// Lever, stands this close to what she is on (m).
pub fn lever_close() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeverClose))
}

/// Lever, crosses this far with nobody there (m).
pub fn lever_bare() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeverBare))
}

/// Lever, steps back off it this far (m).
pub fn lever_off() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeverOff))
}

/// Lever, the wrench levers a cracked plate open by (share).
pub fn lever_opens() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeverOpens))
}

/// Lever, the blade goes in this high up a body (share).
pub fn lever_high() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeverHigh))
}

/// Lever, goes to a cracked plate within (m) of the one met.
pub fn lever_seek() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::LeverSeek))
}

/// Wake the pasture within (m).
pub fn pasture_wake() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PastureWake))
}

/// Put the pasture to rest beyond (m).
pub fn pasture_sleep() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::PastureSleep))
}

/// Half width where grazers turn to the nearer side (m).
pub fn grazer_lane_centre() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::GrazerLaneCentre))
}

/// Frames to lower the frill after attacking.
pub fn first_sag() -> i32 {
    oven::scalar(Scalar::FirstSag)
}

/// Frames to rise at the end of recovery.
pub fn first_gather() -> i32 {
    oven::scalar(Scalar::FirstGather)
}

/// The first hunt's quarry's charge: its warning, in frames.
pub fn first_charge_warning() -> i32 {
    oven::scalar(Scalar::FirstChargeWarning)
}

/// How fast it runs, metres a second.
pub fn first_charge_speed() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstChargeSpeed))
}

/// How far it runs, metres.
pub fn first_charge_length() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstChargeLength))
}

/// What it deals.
pub fn first_charge_damage() -> i32 {
    oven::scalar(Scalar::FirstChargeDamage)
}

/// How near the fighter is when it begins, metres.
pub fn first_charge_from() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstChargeFrom))
}

/// How far from its mark the first hunt's animal follows anybody before it gives up.
pub fn first_hunt_leash() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstHuntLeash))
}

/// The share of its whole health the first hunt's animal loses in one rest
/// before it rouses.
pub fn first_rouse_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstRouseShare))
}

/// How far off the first hunt's animal steps back while it draws breath.
pub fn first_breath_out() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstBreathOut))
}

/// What the first hunt's animal takes of a blow in a recovery, in percent.
pub fn first_opening_bonus() -> i32 {
    oven::scalar(Scalar::FirstOpeningBonus)
}

/// What every recovery of the first hunt's animal is multiplied by.
pub fn first_recovery_scale() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstRecoveryScale))
}

/// Frames the first hunt's animal draws breath after a close move.
pub fn first_breath() -> i32 {
    oven::scalar(Scalar::FirstBreath)
}

/// How much of its health the first hunt's animal must have lost before it
/// uses its quick moves: the bite and the back kick, whose warnings barely
/// outlast a reaction.
pub fn first_quick_after() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstQuickAfter))
}

/// Health a left first-hunt animal regains in a second.
pub fn first_mend_hp() -> i32 {
    oven::scalar(Scalar::FirstMendHp)
}

/// How far from its mark every hunter must be for it to be whole at once, metres.
pub fn first_reset_far() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstResetFar))
}

/// How many times its build's turn the first hunt's animal turns at.
pub fn first_turn() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstTurn))
}

/// How far a fighter who stops is kept in mind once its fight has begun, in
/// the first hunt's animal's own lengths.
pub fn first_fight_notice() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstFightNotice))
}

/// How many of its own lengths off the first hunt's animal notices a fighter
/// standing still.
pub fn first_notice_lengths() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstNoticeLengths))
}

/// How far off the one who roused it must be for the first hunt's animal to
/// spit at once rather than shake.
pub fn first_rouse_range() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstRouseRange))
}

/// The basin fauna are set against the Recruit before the first job.
pub fn underfall_health_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::UnderfallHealthShare))
}

/// How fast the lake beast swims, as a share of a swimmer's own pace.
pub fn beast_pace() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BeastPace))
}

/// What the lake beast's blows deal, as a share of what its kit says.
pub fn beast_bite() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BeastBite))
}

/// How far the lake beast's lunge carries it, metres.
pub fn beast_lunge() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BeastLunge))
}

/// The frames of the lake beast's windup before its lunge.
pub fn beast_wind() -> i32 {
    oven::scalar(Scalar::BeastWind)
}

/// How fast the lake beast wanders its loop, metres a second.
pub fn beast_cruise() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BeastCruise))
}

/// How far ahead on its loop the lake beast aims, metres.
pub fn beast_lead() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BeastLead))
}

/// How far off its loop the lake beast swims back at full pace, metres.
pub fn beast_rejoin() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::BeastRejoin))
}

/// Ordinary plates while the quarry stands or walks between attacks.
pub fn first_guard_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstGuardShare))
}

/// The braced frill from the warning through the last active frame.
pub fn first_brace_share() -> Fx {
    Fx::from_raw(oven::scalar(Scalar::FirstBraceShare))
}
