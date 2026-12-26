//! What the other classes' tables are written with: a target that breaks to
//! one blow, and the handful of other shapes of them. Level data, in
//! centimetres.

use crate::targets::{Click, Mark, Target, Use};

pub(super) const L: Click = Click::Left;
pub(super) const M: Click = Click::Middle;
pub(super) const R: Click = Click::Right;

pub(super) const LEFT: &[Mark] = &[Mark::of(L, Use::Any)];
pub(super) const LEFT_HELD: &[Mark] = &[Mark::of(L, Use::Held)];
pub(super) const LEFT_AIR: &[Mark] = &[Mark::of(L, Use::Air)];
pub(super) const LEFT_UP: &[Mark] = &[Mark::of(L, Use::Takeoff)];
pub(super) const MID: &[Mark] = &[Mark::of(M, Use::Any)];
pub(super) const MID_TAP: &[Mark] = &[Mark::of(M, Use::Tap)];
pub(super) const MID_HELD: &[Mark] = &[Mark::of(M, Use::Held)];
pub(super) const MID_AIR: &[Mark] = &[Mark::of(M, Use::Air)];
pub(super) const MID_UP: &[Mark] = &[Mark::of(M, Use::Takeoff)];
pub(super) const RIGHT: &[Mark] = &[Mark::of(R, Use::Any)];
pub(super) const RIGHT_TAP: &[Mark] = &[Mark::of(R, Use::Tap)];
pub(super) const RIGHT_HELD: &[Mark] = &[Mark::of(R, Use::Held)];
pub(super) const RIGHT_AIR: &[Mark] = &[Mark::of(R, Use::Air)];
pub(super) const RIGHT_UP: &[Mark] = &[Mark::of(R, Use::Takeoff)];
/// Only wind that has caught fire.
pub(super) const BURNING: &[Mark] = &[Mark::of(R, Use::Lit)];

/// One blow of `marks`, standing or hanging at `(x, y, z)`.
pub(super) const fn one(marks: &'static [Mark], x: i32, y: i32, z: i32) -> Target {
    Target {
        at: [x, y, z],
        size: [80, 120],
        marks,
        blows: 1,
        mend: 0,
        wave: 0,
    }
}

/// A big one, for the first course of a class.
pub(super) const fn big(marks: &'static [Mark], x: i32, y: i32, z: i32) -> Target {
    Target {
        size: [120, 160],
        ..one(marks, x, y, z)
    }
}

/// One that takes `marks` in turn, and is whole again if left `mend` frames.
pub(super) const fn chain(marks: &'static [Mark], x: i32, z: i32, mend: u16) -> Target {
    Target {
        at: [x, 0, z],
        size: [110, 150],
        marks,
        blows: marks.len() as u8,
        mend,
        wave: 0,
    }
}

/// The same target, up only when the waves before it are broken.
pub(super) const fn then(wave: u8, target: Target) -> Target {
    Target { wave, ..target }
}
