//! **The ground of the hunters' camp under Harrowgate's wall, by what it is**:
//! the training yard's packed earth, grass worn thin round the camp, the
//! road's ruts, the stream's banks, and past them meadow gone dry and gold.
//! A pure function from a few distances (`game::country` asks the camp's own
//! tables) to the bowl's kinds of ground ([`crate::bowl`]), whose colours
//! these are and whose rock the ridges are.

use crate::bowl::{self, Kind};

/// Where the camp's ground is rock and no longer turf, as a slope (rise over
/// run). Its ridges' faces run from 1.2 to 1.9: turf holds on the gentler
/// half of them.
pub const ROCK_AT: f32 = 1.45;

/// **A rock face of the camp's ridges**: the bowl's, its beds drawn toward one
/// grey so that they are quiet behind the targets.
pub fn rock(c: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|i| c[i] + (bowl::ROCK[i] - c[i]) * 0.6)
}

/// How far inside the road's own half width its trodden earth is drawn,
/// metres, and where its ruts run from its middle.
pub const ROAD_HALF: f32 = 3.0;
pub const RUT_AT: f32 = 0.95;

/// **What is asked of one point of the camp's ground.**
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// Rise over run of the face.
    pub slope: f32,
    /// Metres outside the training yard's fence, negative inside it.
    pub yard: f32,
    /// Metres outside the camp's own ground, negative inside it.
    pub camp: f32,
    /// Metres outside what is trodden bare: round the fire and the tents, and
    /// the paths between them.
    pub bare: f32,
    /// Metres from the middle of the road.
    pub road: f32,
    /// Metres outside the stream's edge, negative inside it, and under it?
    pub bank: f32,
    pub wet: bool,
    /// How far the ground stands over this within ten metres: a wall's foot.
    pub under: f32,
    /// How far above the valley's floor, metres.
    pub rise: f32,
    /// What moves an edge, and smooth noise at several sizes, as the bowl's
    /// (`crate::bowl::Point`).
    pub wobble: [f32; 2],
    pub broad: f32,
    pub mid: f32,
    pub fine: f32,
    pub tuft: f32,
    /// How far into a stone lying in the road, 0 outside one.
    pub stone: f32,
}

/// **The camp's own things**, albedos: timber, its pale sawn top, cut stone
/// and its top, canvas in two tones, the dark of a tent's mouth, charred wood,
/// flame, iron, a stretched hide, and the hunters' banner.
pub const TIMBER: [f32; 3] = [0.42, 0.30, 0.18];
pub const SAWN: [f32; 3] = [0.74, 0.62, 0.42];
pub const BARK: [f32; 3] = [0.31, 0.23, 0.16];
pub const STONE: [f32; 3] = [0.55, 0.53, 0.49];
pub const STONE_TOP: [f32; 3] = [0.76, 0.73, 0.66];
pub const CANVAS: [f32; 3] = [0.66, 0.58, 0.42];
pub const CANVAS_GREEN: [f32; 3] = [0.44, 0.47, 0.30];
pub const MOUTH: [f32; 3] = [0.13, 0.10, 0.08];
pub const CHAR: [f32; 3] = [0.16, 0.12, 0.10];
pub const FLAME: [f32; 3] = [1.0, 0.55, 0.10];
pub const FLAME_CORE: [f32; 3] = [1.0, 0.85, 0.30];
pub const IRON: [f32; 3] = [0.34, 0.35, 0.38];
pub const HIDE: [f32; 3] = [0.58, 0.42, 0.28];
pub const BANNER: [f32; 3] = [0.20, 0.35, 0.45];

/// **The city's wall**: warm light stone in three tones, its tops and caps,
/// the older round tower's browner stone, the doors' dark timber, the houses'
/// plaster and roofs behind, the forecourt's flags and the screens' weathered
/// planks.
pub const WALL: [[f32; 3]; 3] = [[0.74, 0.69, 0.59], [0.68, 0.64, 0.56], [0.79, 0.72, 0.60]];
pub const WALL_TOP: [f32; 3] = [0.84, 0.79, 0.68];
pub const OLD: [[f32; 3]; 3] = [[0.66, 0.57, 0.40], [0.59, 0.51, 0.37], [0.71, 0.61, 0.43]];
pub const DOOR: [f32; 3] = [0.42, 0.29, 0.17];
pub const PLASTER: [f32; 3] = [0.80, 0.72, 0.58];
pub const ROOF: [[f32; 3]; 3] = [[0.66, 0.36, 0.24], [0.54, 0.29, 0.22], [0.58, 0.43, 0.28]];
pub const PAVING: [[f32; 3]; 3] = [[0.58, 0.54, 0.47], [0.52, 0.49, 0.43], [0.62, 0.57, 0.48]];
pub const WEATHERED: [f32; 3] = [0.50, 0.45, 0.36];

/// **What the camp's ground is at a point.**
pub fn kind(p: &Point) -> Kind {
    let [big, small] = p.wobble;
    if p.wet {
        return if p.bank > -1.2 {
            Kind::Gravel
        } else {
            Kind::Bed
        };
    }
    if p.slope + 0.12 * big > ROCK_AT {
        return Kind::Rock;
    }
    // The yard first: nothing else lies on its floor, and its edge is
    // trodden grass, not a line.
    let yard = p.yard + 0.6 * big + 0.5 * small;
    if yard < 0.0 {
        return Kind::Packed;
    }
    let road = p.road + 0.6 * big + 0.5 * small;
    if road < ROAD_HALF {
        // Grass down the middle and breaking in at the sides.
        if (road > ROAD_HALF - 0.9 && p.tuft > 0.62) || (p.road < 0.3 && p.tuft > 0.55) {
            return Kind::Worn;
        }
        return if p.stone > 0.0 {
            Kind::Stone
        } else if (p.road + 0.4 * small - RUT_AT).abs() < 0.34 {
            Kind::RoadRut
        } else {
            Kind::Road
        };
    }
    // Trodden bare: a few broad patches, moved only by the slow noise, so
    // their edges are soft.
    if p.bare + 0.5 * big < 0.0 {
        return Kind::Packed;
    }
    let ragged = p.bank + big + small;
    if ragged < 1.2 {
        return Kind::Gravel;
    }
    if ragged < 2.6 {
        return Kind::Mud;
    }
    // Worn grass: round the yard and the road, and through the camp.
    let worn = yard < 3.0 + 2.0 * big + small
        || road < ROAD_HALF + 1.0
        || p.camp + 2.5 * big + small < 0.0;
    if worn {
        return Kind::Worn;
    }
    // Scree lies where the ground has eased at a face's foot; on the slopes
    // themselves turf, in the two quiet greens.
    if p.slope < 0.5 && p.under + 3.0 * big + 2.0 * small + 6.0 * (p.mid - 0.5) > 8.0 {
        return Kind::Scree;
    }
    if p.slope > 0.6 {
        return if p.mid > 0.55 {
            Kind::Clover
        } else {
            Kind::Meadow
        };
    }
    if p.bank < 8.0 + 3.0 * big {
        Kind::Lush
    } else if (p.broad > 0.46 && p.mid > 0.42) || (p.rise > 0.5 && p.mid > 0.38 && p.fine > 0.3) {
        // Dry gold, in broad drifts and on the rises.
        Kind::Straw
    } else if p.mid > 0.70 {
        Kind::Clover
    } else {
        Kind::Meadow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_yard_is_dull_earth_and_the_field_is_grass() {
        let field = Point {
            slope: 0.0,
            yard: 100.0,
            camp: 100.0,
            bare: 100.0,
            road: 100.0,
            bank: 100.0,
            wet: false,
            under: 0.0,
            rise: 0.0,
            wobble: [0.0; 2],
            broad: 0.3,
            mid: 0.5,
            fine: 0.5,
            tuft: 0.5,
            stone: 0.0,
        };
        assert_eq!(kind(&field), Kind::Meadow);
        assert_eq!(
            kind(&Point {
                yard: -5.0,
                ..field
            }),
            Kind::Packed
        );
        assert_eq!(kind(&Point { road: 2.0, ..field }), Kind::Road);
        // A board of orange or straw stands on the packed earth.
        let [r, g, b] = crate::bowl::PACKED;
        assert!(r - b < 0.15 && r < g * 1.25, "neither red nor orange");
        assert!(r < 0.4, "dark");
    }
}
