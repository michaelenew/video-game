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
pub const ROCK: [f32; 3] = [0.40, 0.37, 0.35];
pub const ROCK_TOP: [f32; 3] = [0.66, 0.59, 0.47];
pub const ROCK_UNDER: [f32; 3] = [0.26, 0.23, 0.23];
pub const LEDGE_GREEN: [f32; 3] = [0.34, 0.43, 0.11];
/// Broken stone at a wall's foot.
pub const SCREE: [f32; 3] = [0.50, 0.46, 0.39];
/// A stone worn pale in the trail.
pub const TRAIL_STONE: [f32; 3] = [0.62, 0.56, 0.45];

/// Where the ground is rock rather than turf, as a slope (rise over run).
/// The simulation's steepest walkable is above it.
pub const ROCK_AT: f32 = 0.78;

/// Half the trail's width, and where its two ruts run from its middle, metres.
pub const TRAIL_HALF: f32 = 2.4;
pub const RUT_AT: f32 = 0.75;

/// The heights of the walls' beds (ledge to ledge), metres, in the order they are laid: no two
/// that lie together are alike.
const BEDS: [f32; 6] = [7.0, 11.0, 5.0, 14.0, 8.0, 6.0];

/// How far up its bed a height of wall is, 0 at the bed's foot to 1 at its
/// top. `up` is metres over the datum, `broad` and `mid` noise that lifts and
/// drops the beds along the wall.
pub fn bed(up: f32, broad: f32, mid: f32) -> f32 {
    let all: f32 = BEDS.iter().sum();
    let mut h = (up + 8.0 * broad + 1.5 * mid).rem_euclid(all);
    for high in BEDS {
        if h < high {
            return h / high;
        }
        h -= high;
    }
    1.0
}

/// **How far out of the land a wall is drawn**, metres, along the way it
/// faces: each bed leans out to its top and the next begins set back, so
/// there is a ledge between them; buttresses stand out of it and cracks cut
/// into it. Half a metre at most where a body can reach, more above that.
/// `t` is [`bed`], `buttress` and `crack` noise at a dozen metres and at six.
pub fn proud(up: f32, t: f32, buttress: f32, crack: f32) -> f32 {
    let most = 0.5 + 2.2 * ((up - 8.0) / 12.0).clamp(0.0, 1.0);
    let cut = if cracked(crack) { 0.9 } else { 0.0 };
    most * (1.3 * (t - 0.5) + 1.8 * (buttress - 0.5) - cut).clamp(-1.0, 1.0)
}

/// Is a crack here?
pub fn cracked(crack: f32) -> bool {
    (crack - 0.5).abs() < 0.025
}

/// **What is asked of one point of the bowl's ground.** The kind of ground is
/// decided where the point is, from how far it is from each thing's own line,
/// so an edge is crisp and as ragged as the noise that moves it, whatever the
/// mesh under it.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// Rise over run of the face.
    pub slope: f32,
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
    /// What moves an edge, metres either way: two, at a couple of metres and
    /// at less than one.
    pub wobble: [f32; 2],
    /// Smooth noise, 0 to 1, at tens of metres and at a dozen, each asked a
    /// wobble off, so their edges are ragged too.
    pub broad: f32,
    pub mid: f32,
    /// Smooth noise under a metre across, 0 to 1: the tufts.
    pub tuft: f32,
    /// How far into a stone lying in the trail, 0 outside one.
    pub stone: f32,
}

/// What the ground is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bed,
    Rock,
    Trail,
    Rut,
    Stone,
    Gravel,
    Mud,
    Scree,
    Straw,
    Clover,
    Meadow,
    Lush,
}

/// **What the ground is at a point.**
pub fn kind(p: &Point) -> Kind {
    let [big, small] = p.wobble;
    if p.wet {
        return if p.ford < 7.0 {
            Kind::Gravel
        } else {
            Kind::Bed
        };
    }
    // Bare rock where it is steep, over all of it.
    if p.slope + 0.12 * big > ROCK_AT {
        return Kind::Rock;
    }
    // The trail: trodden earth, two ruts, tufts of grass breaking its edges,
    // and stones worn pale.
    let off = p.trail + 0.8 * big + 0.6 * small;
    if off < TRAIL_HALF {
        let tuft = off > TRAIL_HALF - 1.1 && p.tuft > 0.62;
        if !tuft {
            return if p.stone > 0.0 {
                Kind::Stone
            } else if (p.trail + 0.5 * small - RUT_AT).abs() < 0.32 {
                Kind::Rut
            } else {
                Kind::Trail
            };
        }
    } else if off < TRAIL_HALF + 0.6 && p.tuft < 0.30 {
        // Earth breaking out into the grass.
        return Kind::Trail;
    }
    // The banks: gravel at the water's lip and round the fords, then mud.
    let ragged = p.bank + big + small;
    if ragged < 1.4 || (p.ford < 14.0 && ragged < 5.0) {
        return Kind::Gravel;
    }
    if ragged < 3.0 {
        return Kind::Mud;
    }
    // Scree: broken stone spilt out from a wall's foot, in tongues.
    if p.under + 3.0 * big + 2.0 * small + 6.0 * (p.mid - 0.5) > 5.5 {
        return Kind::Scree;
    }
    if p.bank < 10.0 + 3.0 * big {
        Kind::Lush
    } else if p.broad > 0.66 && p.mid > 0.58 {
        // Meadow first: straw only where a dry drift breaks into patches.
        Kind::Straw
    } else if p.mid > 0.74 {
        Kind::Clover
    } else {
        Kind::Meadow
    }
}

fn times(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| (v * k).clamp(0.0, 1.0))
}

/// **The colour of a face of the ground.** `own` is the number of the patch
/// it lies in, `face` its own, both 0 to 1: a patch is one shade, and its
/// neighbours are close to it. Rock has its own ([`rock`]).
pub fn ground(k: Kind, own: f32, face: f32) -> [f32; 3] {
    let base = match k {
        Kind::Bed => BED,
        Kind::Rock => ROCK,
        Kind::Trail => EARTH,
        Kind::Rut => EARTH_DARK,
        Kind::Stone => TRAIL_STONE,
        Kind::Gravel => GRAVEL,
        Kind::Mud => MUD,
        Kind::Scree => SCREE,
        Kind::Straw => STRAW,
        Kind::Clover => CLOVER,
        Kind::Meadow => MEADOW,
        Kind::Lush => LUSH,
    };
    // How far the patches' shades stand apart.
    let apart = match k {
        Kind::Gravel | Kind::Scree => 0.30,
        Kind::Stone => 0.20,
        _ => 0.09,
    };
    times(base, 1.0 + apart * (own - 0.5) + 0.02 * (face - 0.5))
}

/// **A rock face**: broken into facets, coloured by which way the stood-out
/// face looks: a ledge's top is lit and pale, green on some; what leans out
/// over is in shadow; a crack is dark. `lies` is the face's normal's height
/// (1 a floor, 0 a plumb wall), `t` is [`bed`] at the face, `grain` the
/// metres between the mesh's vertices, `mid` the patch's noise, `own` and
/// `face` as in [`ground`].
pub fn rock(lies: f32, t: f32, grain: f32, crack: bool, mid: f32, own: f32, face: f32) -> [f32; 3] {
    let tone = 0.88 + 0.18 * own + 0.06 * face;
    let c = if grain > 4.5 {
        // Too coarse a mesh for the beds: their mean.
        mix(mix(ROCK, ROCK_UNDER, 0.2), LEDGE_GREEN, 0.14)
    } else if crack {
        ROCK_UNDER
    } else if lies > 0.58 {
        if mid + 0.3 * (face - 0.5) > 0.45 {
            LEDGE_GREEN
        } else {
            ROCK_TOP
        }
    } else if lies < 0.2 || t < 0.14 {
        ROCK_UNDER
    } else {
        ROCK
    };
    times(c, tone)
}

/// **A standing rock of the bowl** (a knoll, the tower): the walls' grey,
/// moss on what faces up. `light` is how light its own painting made this
/// vertex (0 to 1), `up` its normal's height, `moss` a number 0 to 1 that
/// varies across a top.
pub fn stone(light: f32, up: f32, moss: f32) -> [f32; 3] {
    let light = light.clamp(0.0, 1.0);
    let c = if light < 0.5 {
        mix(ROCK_UNDER, ROCK, light * 2.0)
    } else {
        mix(ROCK, ROCK_TOP, (light - 0.5) * 1.4)
    };
    let green = ((up - 0.62) / 0.2).clamp(0.0, 1.0) * ((moss - 0.3) * 4.0).clamp(0.0, 1.0);
    mix(c, LEDGE_GREEN, green)
}

/// The bark of the bowl's trees: grey brown on the broad ones, a darker
/// brown on the pines.
pub const BARK: [f32; 3] = [0.31, 0.31, 0.30];
pub const PINE_BARK: [f32; 3] = [0.21, 0.17, 0.14];

#[cfg(test)]
mod tests {
    use super::*;

    fn flat() -> Point {
        Point {
            slope: 0.0,
            trail: 100.0,
            bank: 100.0,
            wet: false,
            ford: 100.0,
            under: 0.0,
            wobble: [0.0; 2],
            broad: 0.5,
            mid: 0.5,
            tuft: 0.5,
            stone: 0.0,
        }
    }

    #[test]
    fn grass_trail_and_rock_are_told_apart() {
        assert_eq!(kind(&flat()), Kind::Meadow);
        let trail = Point {
            trail: 0.0,
            ..flat()
        };
        assert_eq!(kind(&trail), Kind::Trail);
        let rut = Point {
            trail: RUT_AT,
            ..flat()
        };
        assert_eq!(kind(&rut), Kind::Rut);
        let wall = Point {
            slope: 1.4,
            ..flat()
        };
        assert_eq!(kind(&wall), Kind::Rock);
        let grass = ground(Kind::Meadow, 0.5, 0.5);
        let earth = ground(Kind::Trail, 0.5, 0.5);
        let stone = rock(0.4, 0.5, 1.0, false, 0.5, 0.5, 0.5);
        assert!(grass[1] > grass[0] * 0.9 && grass[1] > grass[2] * 2.0);
        assert!(earth[0] > earth[1], "the trail is earth, not grass");
        assert!((stone[0] - stone[2]).abs() < 0.2, "rock is near grey");
    }
}
