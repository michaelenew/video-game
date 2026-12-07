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

/// **The rent's face is a book of thin layers**, 55 m of them: a band is
/// between `STRATUM_MIN` and `STRATUM_MAX` metres thick, so the face reads
/// as the height it is (a stranger counts the bands, and a band is a size
/// the eye knows) rather than as three stripes of blue. Below the turf and
/// the soil (`SOIL_DEPTH` metres) it is strata all the way down.
pub const STRATUM_MIN: f32 = 1.1;
pub const STRATUM_MAX: f32 = 3.4;
pub const TURF_DEPTH: f32 = 2.4;
pub const SOIL_DEPTH: f32 = 8.0;

/// One band of the face, from its own colour (`Palette::rent_strata` at its
/// depth) and a tone in 0..1: pale beds and dark ones alternate, with an
/// occasional black seam (`tone` near 0), the way a cut through laid rock
/// is read from far off. Never above 1.
pub fn stratum(rgb: [f32; 3], tone: f32) -> [f32; 3] {
    let t = tone.clamp(0.0, 1.0);
    let k = if t < 0.08 { 0.55 } else { 0.7 + 0.3 * t };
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

/// How much a small tree's leaves may wander: a canopy of hundreds is a
/// field of tones, not one.
pub const SPREAD_CANOPY: f32 = 0.24;

/// A small tree's leaves, `tone` 0..1: the crowns on top catch the sky, the
/// ones in the lee are dark. Never above 1.
pub fn canopy_tone(rgb: [f32; 3], tone: f32) -> [f32; 3] {
    let k = 0.72 + 0.42 * tone.clamp(0.0, 1.0);
    rgb.map(|v| (v * k).clamp(0.0, 1.0))
}

/// A fine root or a rootlet: the root colour darkened a little, `tone`
/// 0..1, so that hundreds of them are not one tint. Never above 1.
pub fn rootlet(root: [f32; 3], tone: f32) -> [f32; 3] {
    let k = 0.7 + 0.4 * tone.clamp(0.0, 1.0);
    root.map(|v| (v * k).clamp(0.0, 1.0))
}
