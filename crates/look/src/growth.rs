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

/// **The great trunk of the Underfall** (`game::forms::stem`), from the
/// floor up into the underside of the lid: how far it is drawn into the lid
/// (hidden by the lid's own mesh, so it never stops short of an underside
/// that is lifted).
pub const STEM_EMBED: f32 = 16.0;

/// The colour of its bark by height in metres over the lake: near black and
/// wet at the water, brown by two metres over it (a root's crest, where a
/// body walks, is not dark), then greyer and paler to the head. Everything
/// between two is mixed, so there is no edge.
const BARK: [(f32, [f32; 3]); 6] = [
    (0.0, [0.12, 0.13, 0.09]),
    (2.0, [0.40, 0.30, 0.19]),
    (24.0, [0.50, 0.36, 0.23]),
    (52.0, [0.56, 0.43, 0.30]),
    (88.0, [0.66, 0.59, 0.48]),
    (130.0, [0.80, 0.77, 0.69]),
];

/// Where a limb of it is broken off: the pale heart.
pub const BARK_HEART: [f32; 3] = [0.62, 0.48, 0.30];
/// The palest of torn wood, where it has newly split.
pub const SPLINTER_PALE: [f32; 3] = [0.80, 0.68, 0.46];

/// A shelf of fungus on it: `ring` 0..1 from one band of growth to the next,
/// `up` its face's normal: buff and grey above, cream gills under. Never
/// above 1.
pub fn shelf(ring: f32, up: f32) -> [f32; 3] {
    let top = tint::mix([0.34, 0.27, 0.19], [0.70, 0.63, 0.48], ring);
    tint::mix([0.78, 0.72, 0.56], top, up + 0.6)
}

/// The wet foot of it.
pub const BARK_WET: [f32; 3] = [0.07, 0.09, 0.06];

pub fn bark_at(y: f32) -> [f32; 3] {
    let k = BARK.partition_point(|&(at, _)| at <= y);
    if k == 0 {
        return BARK[0].1;
    }
    let Some(&(y1, hi)) = BARK.get(k) else {
        return BARK[k - 1].1;
    };
    let (y0, lo) = BARK[k - 1];
    tint::mix(lo, hi, (y - y0) / (y1 - y0))
}

/// One plate of bark: `tone` 0..1 from one plate and streak to the next,
/// `warm` 0..1 from a greyer patch to a redder one. Never above 1.
pub fn bark_plate(base: [f32; 3], tone: f32, warm: f32) -> [f32; 3] {
    let t = tone.clamp(0.0, 1.0);
    let w = warm.clamp(0.0, 1.0) - 0.5;
    let cast = [1.0 + 0.14 * w, 1.0, 1.0 - 0.14 * w];
    let k = 0.7 + 0.6 * t;
    [
        (base[0] * k * cast[0]).clamp(0.0, 1.0),
        (base[1] * k * cast[1]).clamp(0.0, 1.0),
        (base[2] * k * cast[2]).clamp(0.0, 1.0),
    ]
}

/// The floor of a furrow in it: dark and warm, so that a furrow is a line
/// the eye can size from across the lake.
pub fn bark_furrow(base: [f32; 3]) -> [f32; 3] {
    [base[0] * 0.34, base[1] * 0.29, base[2] * 0.26]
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
            assert!(within(bark_plate(bark_at(t * 150.0 - 10.0), t, t)));
            assert!(within(bark_furrow(bark_at(t * 150.0))));
            assert!(within(shelf(t, t * 2.0 - 1.0)));
            assert!(within(stratum(rock, t)));
            assert!(within(canopy_tone([1.0, 1.0, 1.0], t)));
        }
    }

    #[test]
    fn a_trunks_bark_is_dark_at_the_water_and_pale_high_up() {
        let light = |y| bark_at(y).iter().sum::<f32>();
        for k in 0..30 {
            assert!(light(k as f32 * 5.0 + 5.0) >= light(k as f32 * 5.0));
        }
        assert!(light(130.0) > 4.0 * light(0.0));
    }
}
