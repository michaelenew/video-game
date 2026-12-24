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
pub const STRATUM_MIN: f32 = 1.8;
pub const STRATUM_MAX: f32 = 4.2;
pub const TURF_DEPTH: f32 = 2.4;
pub const SOIL_DEPTH: f32 = 8.0;

/// One band of the face, from its own colour (`Palette::rent_strata` at its
/// depth) and a tone in 0..1: pale beds and dark ones alternate, with an
/// occasional black seam (`tone` near 0), the way a cut through laid rock
/// is read from far off. Never above 1.
pub fn stratum(rgb: [f32; 3], tone: f32) -> [f32; 3] {
    let t = tone.clamp(0.0, 1.0);
    // Calm: beds a step apart, not black and white. The outline ink already
    // draws every step between two beds, so a wide spread of tone on top of
    // it read as zebra stripes (docs/world/lip/built/r4_*.png).
    let k = if t < 0.08 { 0.74 } else { 0.84 + 0.16 * t };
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

/// How much of the haze the lid's trees and roots take on, against the
/// lid's own underside: a green crown seen through a kilometre of air is
/// still green. The full haze turned every tree to the horizon's blue-teal.
pub const GROWTH_HAZE: f32 = 0.45;

/// **A stem of the lid** (`sim::underfall::layout::extras`'s rock
/// pillars), from the floor up into the underside: how many metres of its top
/// are the head, darker and ribbed by colour, and how far it is drawn into
/// the lid (past its box, hidden by the lid's own mesh, so it never stops
/// short of an underside that is lifted).
pub const STEM_HEAD: f32 = 80.0;
pub const STEM_EMBED: f32 = 16.0;
/// **The great trunk's solid flare**, `(y, radius)` in metres: the Underfall
/// lead's `layout::heads()` on `claude/world-underfall` (e251e706), three
/// tapers round the shaft, not on this branch yet. The drawing is held to
/// it; when it merges, these go and `heads()` is read.
pub const STEM_SOLID_HEAD: [(f32, f32); 4] =
    [(65.0, 67.0), (85.0, 69.5), (110.0, 75.5), (135.0, 84.0)];

/// One bed of a stem, `tone` 0..1 from the rock's own colour, `head` 0..1
/// how far into the flare it is. Beds a step apart so the column reads as
/// laid rock from far off; the head darker, because the lid shuts the sky
/// out of it. Never above 1.
pub fn stem_bed(rock: [f32; 3], tone: f32, head: f32) -> [f32; 3] {
    let k = (0.5 + 0.8 * tone.clamp(0.0, 1.0)) * (1.0 - 0.42 * head.clamp(0.0, 1.0));
    rock.map(|v| (v * k).clamp(0.0, 1.0))
}

/// The face of a rib or a flute against the groove between two: `rib`
/// 0..1 is how far out it stands. Never above 1.
pub fn stem_groove(rgb: [f32; 3], rib: f32) -> [f32; 3] {
    let k = 0.48 + 0.52 * rib.clamp(0.0, 1.0);
    rgb.map(|v| (v * k).clamp(0.0, 1.0))
}

/// **The bark of the giant that is stood against** (`game::forms::stem`):
/// a plate of it, `tone` 0..1 from one plate to the next, from a grey-brown
/// to a warm red one. Pale, because nothing but the ambient lights it. Never
/// above 1.
pub fn stem_plate(rock: [f32; 3], tone: f32) -> [f32; 3] {
    let t = tone.clamp(0.0, 1.0);
    let grey = tint::mix(rock, [0.74, 0.68, 0.58], 0.7);
    let red = tint::mix(rock, [0.80, 0.44, 0.24], 0.6);
    let c = tint::mix(red, grey, t);
    c.map(|v| (v * (0.82 + 0.3 * t)).clamp(0.0, 1.0))
}

/// **The floor of a furrow** in it, from the plate beside it: dark and warm,
/// so that a furrow is a line the eye can size from across the lake.
pub fn stem_furrow(plate: [f32; 3]) -> [f32; 3] {
    [plate[0] * 0.36, plate[1] * 0.27, plate[2] * 0.22]
}

/// A fine root or a rootlet: the root colour darkened a little, `tone`
/// 0..1, so that hundreds of them are not one tint. Never above 1.
pub fn rootlet(root: [f32; 3], tone: f32) -> [f32; 3] {
    let k = 0.7 + 0.4 * tone.clamp(0.0, 1.0);
    root.map(|v| (v * k).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn within(c: [f32; 3]) -> bool {
        c.iter().all(|v| (0.0..=1.0).contains(v))
    }

    #[test]
    fn nothing_the_lid_grows_or_stands_on_is_brighter_than_white() {
        let rock = [0.95, 0.9, 0.85];
        for k in 0..=10 {
            let t = k as f32 / 10.0;
            assert!(within(stem_bed(rock, t, t)));
            assert!(within(stem_groove(rock, t)));
            assert!(within(stem_plate(rock, t)));
            assert!(within(stem_furrow(stem_plate(rock, t))));
            assert!(within(stratum(rock, t)));
            assert!(within(canopy_tone([1.0, 1.0, 1.0], t)));
        }
    }

    #[test]
    fn a_stems_head_is_darker_than_its_shaft() {
        let rock = [0.6, 0.55, 0.5];
        let (shaft, head) = (stem_bed(rock, 0.5, 0.0), stem_bed(rock, 0.5, 1.0));
        assert!(head.iter().sum::<f32>() < shaft.iter().sum::<f32>() * 0.7);
    }
}
