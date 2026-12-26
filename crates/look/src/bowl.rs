//! **The ground of the bowl over the Underfall's pit, by what it is**: meadow,
//! the trodden trail, the river's gravel and banks, bare ledged rock where it
//! is steep and scree at its foot. A pure function from a few numbers the land
//! and its tables have (`game::bowl_ground` asks them) to a colour. Nothing is
//! a texture and there is no snow.
//!
//! Colours are sRGB albedos judged lit, in the bowl's own day
//! (`skies::bowl`): a blue fill takes the yellow out of a green, so the grass
//! is written warmer than it is to be seen.

use crate::tint::mix;

/// Meadow: the warm yellow green it mostly is, the straw of the dry drifts,
/// the darker clover, and the deeper green of the damp by the water.
pub const MEADOW: [f32; 3] = [0.42, 0.52, 0.11];
pub const STRAW: [f32; 3] = [0.60, 0.55, 0.17];
pub const CLOVER: [f32; 3] = [0.27, 0.41, 0.08];
pub const LUSH: [f32; 3] = [0.30, 0.48, 0.10];
/// The trail's trodden earth, and the darker patches in it.
pub const EARTH: [f32; 3] = [0.49, 0.34, 0.19];
pub const EARTH_DARK: [f32; 3] = [0.38, 0.26, 0.15];
/// River gravel, the mud of a bank, the bed under the water.
pub const GRAVEL: [f32; 3] = [0.70, 0.63, 0.49];
pub const MUD: [f32; 3] = [0.45, 0.35, 0.20];
pub const BED: [f32; 3] = [0.36, 0.35, 0.27];
/// Rock: a face, the lit top of a ledge, the shadow under it, and what grows
/// on the ledge.
pub const ROCK: [f32; 3] = [0.46, 0.43, 0.41];
pub const ROCK_TOP: [f32; 3] = [0.60, 0.55, 0.47];
pub const ROCK_UNDER: [f32; 3] = [0.31, 0.29, 0.28];
pub const LEDGE_GREEN: [f32; 3] = [0.34, 0.43, 0.11];
/// Broken stone at a wall's foot.
pub const SCREE: [f32; 3] = [0.64, 0.57, 0.45];

/// Where the ground is rock rather than turf, as a slope (rise over run).
/// The simulation's steepest walkable is above it.
pub const ROCK_AT: f32 = 0.78;

/// The height of one bed of the walls, metres, ledge and face.
const BED_HIGH: f32 = 14.0;

/// **What is asked of one face of the bowl's ground.** The ground is faceted:
/// each face is one colour, and what it is made of has a crisp edge.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// Rise over run of the face.
    pub slope: f32,
    /// Metres over the floor's datum, for the beds of the walls.
    pub up: f32,
    /// Metres from the middle of the trail.
    pub trail: f32,
    /// Metres outside the river's edge, negative inside it.
    pub bank: f32,
    /// Is it under the river?
    pub wet: bool,
    /// Metres from the middle of the nearer ford.
    pub ford: f32,
    /// How far the ground stands over this within ten metres: a wall's foot.
    pub under: f32,
    /// Metres between the mesh's vertices here: a band finer than this is
    /// given its mean instead, or it shimmers.
    pub grain: f32,
    /// Of the patch this face lies in, a few metres across: smooth noise at
    /// tens of metres and at a dozen, and its own number, all 0 to 1.
    pub patch: [f32; 3],
    /// Of the face itself: smooth noise at a few metres, and its own number.
    pub face: [f32; 2],
}

fn times(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| (v * k).clamp(0.0, 1.0))
}

/// Grass: a patchwork, each patch one shade -- meadow, straw on the dry
/// drifts, clover in its own places, lush by the water.
fn meadow(p: &Point) -> [f32; 3] {
    let [broad, mid, own] = p.patch;
    let c = if p.bank < 10.0 {
        LUSH
    } else if broad + 0.2 * (own - 0.5) > 0.66 && mid > 0.60 {
        // Meadow first: straw only where a dry drift breaks into patches.
        STRAW
    } else if mid + 0.2 * (own - 0.5) > 0.72 {
        CLOVER
    } else {
        mix(MEADOW, STRAW, ((broad - 0.6) * 1.5).clamp(0.0, 0.18))
    };
    times(c, 0.90 + 0.19 * own + 0.02 * p.face[1])
}

/// A rock face: broken into facets, with ledges across the steep -- a lit
/// top, green on some of them, and the dark underside beneath.
fn rock(p: &Point) -> [f32; 3] {
    let [broad, mid, own] = p.patch;
    let face = p.face[1];
    let h = p.up + 16.0 * broad + 5.0 * mid;
    let bed = h / BED_HIGH;
    let f = bed - bed.floor();
    let tone = 0.86 + 0.20 * own + 0.07 * face;
    let c = if p.grain > 4.5 {
        // Too coarse a mesh for the bands: their mean.
        mix(mix(ROCK, ROCK_UNDER, 0.15), LEDGE_GREEN, 0.14)
    } else if broad + 0.5 * (mid - 0.5) < 0.27 {
        // A stretch of clean face: the ledges are broken.
        ROCK
    } else if f > 0.80 {
        if mid + 0.6 * (face - 0.5) > 0.46 {
            LEDGE_GREEN
        } else {
            ROCK_TOP
        }
    } else if f > 0.62 {
        ROCK_UNDER
    } else {
        ROCK
    };
    times(c, tone)
}

/// **The colour of one face of the bowl's ground.**
pub fn ground(p: &Point) -> [f32; 3] {
    let [mid, own] = p.face;
    let jitter = 0.91 + 0.15 * p.patch[2] + 0.03 * own;
    if p.wet {
        let c = if p.ford < 7.0 { GRAVEL } else { BED };
        return times(c, jitter);
    }
    // Bare rock where it is steep, over all of it.
    if p.slope + 0.3 * (mid - 0.5) > ROCK_AT {
        return rock(p);
    }
    // The trail: trodden earth with a ragged crisp edge, darker in patches.
    let off = p.trail + 1.6 * (mid - 0.5) + 0.7 * (p.patch[2] - 0.5);
    if off < 2.4 {
        let dark = p.patch[2] > 0.72;
        return times(if dark { EARTH_DARK } else { EARTH }, jitter);
    }
    // The banks: gravel at the water's lip and round the fords, then mud.
    let ragged = p.bank + 2.4 * (mid - 0.5);
    if ragged < 1.4 || (p.ford < 14.0 && ragged < 5.0) {
        return times(GRAVEL, 0.84 + 0.28 * p.patch[2] + 0.06 * own);
    }
    if ragged < 3.0 {
        return times(MUD, jitter);
    }
    // Scree: broken stone spilt out from a wall's foot, in tongues.
    if p.under + 7.0 * (mid - 0.5) > 5.0 {
        return times(SCREE, 0.80 + 0.28 * p.patch[2] + 0.1 * own);
    }
    meadow(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat() -> Point {
        Point {
            slope: 0.0,
            up: 0.0,
            trail: 100.0,
            bank: 100.0,
            wet: false,
            ford: 100.0,
            under: 0.0,
            grain: 1.0,
            patch: [0.5; 3],
            face: [0.5; 2],
        }
    }

    #[test]
    fn grass_trail_and_rock_are_told_apart() {
        let grass = ground(&flat());
        let trail = ground(&Point {
            trail: 0.0,
            ..flat()
        });
        let wall = ground(&Point {
            slope: 1.4,
            up: 20.0,
            ..flat()
        });
        assert!(grass[1] > grass[0] * 0.9 && grass[1] > grass[2] * 2.0);
        assert!(trail[0] > trail[1], "the trail is earth, not grass");
        assert!((wall[0] - wall[2]).abs() < 0.2, "rock is near grey");
    }
}
