//! **The Brackenmaw, posed** (`docs/world/creatures/brackenmaw.md`): the
//! simulation's own pose (the hit boxes follow it, so the body must) with the
//! little the drawing adds on top, all from the monster's snapshot.
//!
//! The simulation solves a walk, a creep, a head carried low or high and each
//! move's wind-up and strike (`species::brackenmaw::pose`), so a telegraph is
//! already in the skeleton. What it leaves to the drawing is what the hit
//! test cannot see and must not move: the fan on the shoulders **lifts and
//! rattles through a wind-up** (the page: "a dry rattle in the ferns, the fan
//! lifting, half a second before a strike"), the tail's knob sways as it walks,
//! and a dead body is laid on its side (the sim's dead clip is the rest pose).
//!
//! A pure function of one `Monster`; nothing reads a clock of the renderer's.
//! Clocks run on powers of two. Nothing here allocates.

use sim::beast::Pose;
use sim::family::hound::b;
use sim::fixed::Fx;
use sim::math::V3;
use sim::monster::{Doing, Monster};

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

/// A sine of `period` frames (a power of two) with a share-of-period offset.
fn wave(tick: f32, period: f32, offset: f32) -> f32 {
    ((tick / period + offset).fract() * std::f32::consts::TAU).sin()
}

/// What the body is doing, as plain numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// Flat speed, metres a second.
    pub speed: f32,
    /// The free-running clock (`Monster::beat`), frames.
    pub clock: f32,
    /// How far through a move's wind-up it is: nought outside one, rising to
    /// one as the strike lands.
    pub wind: f32,
    /// In a move's strike or recovery, or the rush: the fan is up and loud.
    pub loud: bool,
    /// Head carried low and flat to the ground (frozen, feeding).
    pub flat: bool,
    pub down: bool,
    /// How far over it is, dead: nought standing, one on its side.
    pub over: f32,
}

/// The cue of a monster, whose species is the Brackenmaw.
pub fn cue(m: &Monster) -> Cue {
    let sp = m.sp();
    let looks = sim::species::brackenmaw::looks(m);
    let mut wind = 0.0;
    let mut loud = matches!(looks, Some("rushing") | Some("head up, facing you"));
    match m.doing {
        Doing::Startup { kind, left } => {
            let span = sp.attack(kind).startup.max(1) as f32;
            wind = ((span - left as f32) / span).clamp(0.0, 1.0);
        }
        Doing::Active { .. } | Doing::Recovery { .. } => loud = true,
        _ => {}
    }
    Cue {
        speed: m.speed.abs().to_f32_for_render(),
        clock: m.beat as f32,
        wind,
        loud,
        flat: matches!(looks, Some("frozen flat") | Some("feeding")),
        down: matches!(m.doing, Doing::Dead),
        over: m
            .died()
            .map_or(0.0, |d| crate::wild::toppled(d as f32, 2.4)),
    }
}

/// **The pose**: the simulation's, and the fan, the knob and the dead.
pub fn pose(m: &Monster) -> Pose {
    pose_of(m.pose(), &cue(m))
}

/// The drawing's additions to a pose, from a cue.
pub fn pose_of(mut p: Pose, c: &Cue) -> Pose {
    // The fan: leaning a little back at rest, forward as a wind-up gathers,
    // and shivering (period 8 frames) through it. Small: the fan's box is a
    // soft place and stays where the hit test has it.
    let lean = -0.02 + 0.05 * c.wind + if c.loud { 0.03 } else { 0.0 };
    let shiver = if c.wind > 0.0 || c.loud {
        0.012 * wave(c.clock, 8.0, 0.0) * (0.4 + c.wind.max(if c.loud { 0.6 } else { 0.0 }))
    } else {
        0.004 * wave(c.clock, 128.0, 0.0)
    };
    let f = p.bone[b::FAN];
    p.bone[b::FAN] = V3::new(f.x.add(fx(lean + shiver)), f.y, f.z);
    // The knob swings from side to side as it walks, and hangs when it stands.
    let sway = if c.speed > 0.2 {
        0.03 * wave(c.clock, 64.0, 0.0)
    } else {
        0.008 * wave(c.clock, 256.0, 0.3)
    };
    let (t1, t2) = (p.bone[b::TAIL1], p.bone[b::TAIL2]);
    p.bone[b::TAIL1] = V3::new(t1.x, t1.y.add(fx(sway)), t1.z);
    p.bone[b::TAIL2] = V3::new(t2.x, t2.y.add(fx(sway * 1.4)), t2.z);
    // Dead: on its side, the neck let go.
    if c.down {
        // Over from as it stood, by the death clock.
        let mut lain = p;
        lain.bone[b::ROOT] = V3::new(Fx::ZERO, Fx::ZERO, fx(0.25));
        lain.hips = V3::new(Fx::ZERO, fx(-1.1), Fx::ZERO);
        for bone in [b::NECK1, b::NECK2, b::HEAD] {
            lain.bone[bone] = V3::new(fx(-0.05), Fx::ZERO, Fx::ZERO);
        }
        p = p.blend(&lain, fx(c.over));
    }
    p
}

/// The far shape's poses (`game::far_brackenmaw`): a hunter past seventy
/// metres is one unskinned shape, and a few fixed poses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Far {
    /// Standing, head carried low and level.
    Stand,
    /// Belly flat, head to the ground (frozen, feeding).
    Flat,
    /// A walk's two beats: the diagonal pairs.
    WalkA,
    WalkB,
    /// The rush: plates up, neck out.
    Rush,
    /// On its side.
    Down,
}

pub const FAR_POSES: usize = 6;

impl Far {
    pub const ALL: [Far; FAR_POSES] = [
        Far::Stand,
        Far::Flat,
        Far::WalkA,
        Far::WalkB,
        Far::Rush,
        Far::Down,
    ];
}

/// The far pose for a cue.
pub fn far(c: &Cue) -> Far {
    if c.down {
        return Far::Down;
    }
    if c.flat {
        return Far::Flat;
    }
    if c.speed > 3.0 || c.loud && c.speed > 0.5 {
        return Far::Rush;
    }
    if c.speed > 0.2 {
        return if (c.clock / 32.0).fract() < 0.5 {
            Far::WalkA
        } else {
            Far::WalkB
        };
    }
    Far::Stand
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wind_up_lifts_the_fan_and_a_pose_is_a_function_of_its_cue() {
        let calm = Cue {
            speed: 0.0,
            clock: 5.0,
            wind: 0.0,
            loud: false,
            flat: false,
            down: false,
            over: 0.0,
        };
        let wind = Cue { wind: 1.0, ..calm };
        let base = Pose::rest(b::COUNT);
        assert!(
            pose_of(base, &wind).bone[b::FAN].x.raw() > pose_of(base, &calm).bone[b::FAN].x.raw()
        );
        assert_eq!(pose_of(base, &wind), pose_of(base, &wind));
        let a = Cue { clock: 0.0, ..calm };
        let w = Cue {
            clock: 65536.0,
            ..calm
        };
        assert_eq!(pose_of(base, &a), pose_of(base, &w));
    }
}
