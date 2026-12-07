//! **What grows on and hangs from the Underfall's lid**, as colours and
//! spreads: the shading of a crown, how a strata band darkens, how much a
//! colour may wander. `game::forms` lays the shapes and asks here for every
//! number that is a colour.

use crate::tint;

/// A crown of leaves: darker under than over. `up` is the surface normal's
/// `y`, -1..1. Never above 1.
pub fn crown_shade(rgb: [f32; 3], up: f32) -> [f32; 3] {
    let k = 0.66 + 0.34 * (0.5 + 0.5 * up.clamp(-1.0, 1.0));
    rgb.map(|v| (v * k).clamp(0.0, 1.0))
}

/// The underside of a conifer's tier: the needles in their own shade.
pub fn tier_floor(rgb: [f32; 3]) -> [f32; 3] {
    rgb.map(|v| (v * 0.7).clamp(0.0, 1.0))
}

/// How far down the rent's face each row of it is, 0 (soil) to 1 (the rock
/// the lid is made of): turf, soil, then three bands of strata.
pub const STRATA_DEPTH: [f32; 5] = [0.0, 0.0, 0.35, 0.6, 0.85];

/// The strata lighten a little as they go down, from row 2.
pub fn strata_light(rgb: [f32; 3], row: usize) -> [f32; 3] {
    let k = 0.78 + 0.07 * row as f32;
    rgb.map(|v| (v * k).clamp(0.0, 1.0))
}

/// How much a colour may wander about its own, by what it is.
pub const SPREAD_TURF: f32 = 0.08;
pub const SPREAD_SOIL: f32 = 0.16;
pub const SPREAD_STRATA: f32 = 0.18;
pub const SPREAD_LEAF: f32 = 0.16;
pub const SPREAD_NEEDLE: f32 = 0.14;
pub const SPREAD_BARK: f32 = 0.2;

/// Roots and a hanging lump's earth: the soil, a little lighter, so that
/// they read against a dark ceiling.
pub fn root(soil: [f32; 3]) -> [f32; 3] {
    tint::mix(soil, [0.66, 0.42, 0.24], 0.4).map(|v| v.clamp(0.0, 1.0))
}

/// How much of the horizon's colour reaches the underside of the lid, which
/// is lit from below and not by the sky: the haze on it is the horizon's,
/// dimmed by this.
pub const UNDERSIDE_HAZE: f32 = 0.3;
