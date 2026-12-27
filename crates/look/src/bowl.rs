//! **The ground of the bowl over the Underfall's pit, by what it is**: meadow,
//! the trodden trail, the river's gravel and banks, bare ledged rock where it
//! is steep and scree at its foot. A pure function from a few numbers the land
//! and its tables have (`game::bowl_ground` asks them) to a colour. Nothing is
//! a texture and there is no snow.
//!
//! Colours are sRGB albedos judged lit, in the bowl's own day
//! (`skies::bowl`): a blue fill takes the yellow out of a green, so the grass
//! is written warmer than it is to be seen.

/// Meadow: the warm yellow green it mostly is, the straw of the dry drifts,
/// the darker clover, and the deeper green of the damp by the water.
pub const MEADOW: [f32; 3] = [0.42, 0.52, 0.11];
pub const STRAW: [f32; 3] = [0.60, 0.55, 0.17];
pub const CLOVER: [f32; 3] = [0.27, 0.41, 0.08];
pub const LUSH: [f32; 3] = [0.30, 0.48, 0.10];
/// The trail's trodden earth, and the darker patches in it.
pub const EARTH: [f32; 3] = [0.49, 0.34, 0.19];
pub const EARTH_DARK: [f32; 3] = [0.38, 0.26, 0.15];
/// **The hunters' camp's own ground** (`crate::camp`): the training yard's
/// packed earth, a dull dark grey brown so that every board on it stands
/// out, neither red nor orange; grass worn thin where people walk; and the
/// road's dry earth and its ruts.
pub const PACKED: [f32; 3] = [0.34, 0.29, 0.23];
pub const WORN: [f32; 3] = [0.47, 0.46, 0.17];
pub const ROAD: [f32; 3] = [0.45, 0.36, 0.24];
pub const ROAD_RUT: [f32; 3] = [0.33, 0.26, 0.17];
/// River gravel, the mud of a bank, the bed under the water.
pub const GRAVEL: [f32; 3] = [0.70, 0.63, 0.49];
pub const MUD: [f32; 3] = [0.45, 0.35, 0.20];
pub const BED: [f32; 3] = [0.36, 0.35, 0.27];
/// Rock: a face in three close tones, the lit top of a ledge, the shadow
/// under it, and what grows on the ledge.
pub const ROCK: [f32; 3] = [0.42, 0.39, 0.37];
pub const ROCK_WARM: [f32; 3] = [0.46, 0.41, 0.36];
pub const ROCK_COOL: [f32; 3] = [0.37, 0.36, 0.38];
pub const ROCK_TOP: [f32; 3] = [0.64, 0.58, 0.47];
pub const ROCK_UNDER: [f32; 3] = [0.25, 0.23, 0.24];
pub const LEDGE_GREEN: [f32; 3] = [0.34, 0.43, 0.11];
/// The earth turned up round a hole.
pub const TORN: [f32; 3] = [0.46, 0.31, 0.18];
/// The same turned up in clods: the dark of the topsoil, a paler subsoil,
/// and the damp next to the edge.
pub const TORN_DARK: [f32; 3] = [0.30, 0.19, 0.11];
pub const TORN_PALE: [f32; 3] = [0.56, 0.41, 0.24];
pub const DAMP: [f32; 3] = [0.21, 0.135, 0.09];
/// A root hanging from the turf.
pub const ROOT: [f32; 3] = [0.72, 0.58, 0.38];
/// The light a long way down a hole, and its glints.
pub const DROP_GLOW: [f32; 3] = [0.10, 0.28, 0.52];
pub const DROP_GLINT: [f32; 3] = [0.35, 0.70, 0.95];
/// The cut face of a hole, top down: the turf's edge, the black topsoil,
/// brown earth, a damp seam, clay, and on into the dark. One to each of the
/// wall's bands (`game::bowl_holes`).
pub const CUT: [[f32; 3]; 8] = [
    [0.22, 0.17, 0.08],
    [0.36, 0.23, 0.12],
    [0.17, 0.11, 0.08],
    [0.30, 0.19, 0.11],
    [0.17, 0.14, 0.14],
    [0.10, 0.09, 0.12],
    [0.045, 0.045, 0.075],
    [0.012, 0.016, 0.035],
];
/// Moss on the wall of a hole, near the day.
pub const WALL_MOSS: [f32; 3] = [0.20, 0.31, 0.07];
/// The rock of a hole's wall under its earth, at so many metres down: brown
/// where the soil has stained it, then grey, then dark and wet.
const WALL_ROCK: [(f32, [f32; 3]); 6] = [
    (2.0, [0.27, 0.18, 0.11]),
    (6.0, [0.25, 0.20, 0.17]),
    (12.0, [0.20, 0.18, 0.18]),
    (22.0, [0.12, 0.12, 0.15]),
    (36.0, [0.055, 0.070, 0.105]),
    (56.0, [0.020, 0.030, 0.055]),
];
/// How far down the sun reaches into a hole, metres.
pub const WALL_SUN: f32 = 20.0;

/// **The wall of a hole**, `down` metres under its edge: `sunny` 0 to 1 by how
/// far the face turns to the sun (which only reaches the top of the drop),
/// `facet` 0 to 1 of the face's own, `moss` 0 to 1.
pub fn wall(down: f32, sunny: f32, facet: f32, moss: f32) -> [f32; 3] {
    let k = WALL_ROCK
        .iter()
        .position(|r| r.0 > down)
        .unwrap_or(WALL_ROCK.len());
    let (a, b) = (
        WALL_ROCK[k.saturating_sub(1)],
        WALL_ROCK[k.min(WALL_ROCK.len() - 1)],
    );
    let t = ((down - a.0) / (b.0 - a.0).max(1.0)).clamp(0.0, 1.0);
    let damp = 1.0 - (down / 14.0).clamp(0.0, 1.0);
    let green = (moss * damp * 1.4).clamp(0.0, 1.0);
    let sun = sunny.clamp(0.0, 1.0) * (1.0 - down / WALL_SUN).clamp(0.0, 1.0);
    let tone = 0.72 + 0.56 * facet;
    let warm = [1.15, 0.95, 0.65];
    std::array::from_fn(|c| {
        let rock = a.1[c] + (b.1[c] - a.1[c]) * t;
        let own = rock + (WALL_MOSS[c] - rock) * green;
        (own * tone * (0.85 + warm[c] * 1.1 * sun)).min(1.0)
    })
}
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

/// The heights of the walls' great beds, metres, in the order they are laid:
/// three to five of them stand over one another on a ridge, no two alike.
const GREATS: [f32; 5] = [19.0, 31.0, 23.0, 36.0, 27.0];

/// **The height a wall's beds are laid at**: level, with a slight tilt, and
/// nothing of the mesh or its noise in it. `up` is metres over the datum at
/// the map point (`x`, `z`).
pub fn level(up: f32, x: f32, z: f32) -> f32 {
    up + 0.035 * x + 0.015 * z
}

/// How far up its great bed a level is, 0 at the foot to 1 at the top, and
/// which bed it is.
pub fn great(level: f32) -> (f32, i32) {
    let all: f32 = GREATS.iter().sum();
    let mut h = level.rem_euclid(all);
    let first = (level / all).floor() as i32 * GREATS.len() as i32;
    for (i, high) in GREATS.into_iter().enumerate() {
        if h < high {
            return (h / high, first + i as i32);
        }
        h -= high;
    }
    (1.0, first + GREATS.len() as i32 - 1)
}

/// Is a level in the shadow under a great bed's lip (-1), on its lit top (1)
/// or on its face (0)?
pub fn line(level: f32) -> i8 {
    match great(level).0 {
        f if f > 0.91 => 1,
        f if f < 0.10 => -1,
        _ => 0,
    }
}

/// **How deep in a gully a point is**, 0 outside one to 1 along its bed.
/// `noise` is smooth, 0 to 1, many tens of metres across.
pub fn gully(noise: f32) -> f32 {
    (1.0 - (noise - 0.5).abs() / 0.09).max(0.0)
}

/// **How far out of the land a wall is drawn**, metres, along the way it
/// faces: broad buttresses stand out of it, deep gullies cut into it, each
/// great bed leans out to its top, and near the eye it is broken into large
/// tilted facets (`crag`, -0.5 to 0.5) with a few deep cracks. Half a metre
/// at most where a body can reach, several above that.
pub fn proud(up: f32, bed: f32, buttress: f32, gully: f32, crag: f32, cracked: bool) -> f32 {
    let most = 0.5 + 5.5 * ((up - 6.0) / 14.0).clamp(0.0, 1.0);
    let broad = (2.2 * (buttress - 0.5) + 0.45 * (bed - 0.5) - 1.6 * gully).clamp(-1.0, 1.0);
    let cut: f32 = if cracked { 1.8 } else { 0.0 };
    (most * broad * 0.75 + 3.2 * most.min(3.0) * crag - cut.min(most)).clamp(-most, most)
}

/// **What is asked of one point of the bowl's ground.** The kind of ground is
/// decided where the point is, from how far it is from each thing's own line,
/// so an edge is crisp and as ragged as the noise that moves it, whatever the
/// mesh under it.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// Rise over run of the face.
    pub slope: f32,
    /// Metres outside a hole's torn edge (`game::bowl_holes`).
    pub hole: f32,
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
    /// Smooth noise at five metres, 0 to 1: it breaks the straw up.
    pub fine: f32,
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
    /// Broken earth round a hole.
    Torn,
    /// The camp's ([`crate::camp`]): packed earth, worn grass, the road and
    /// its ruts.
    Packed,
    Worn,
    Road,
    RoadRut,
}

/// **What the ground is at a point.**
pub fn kind(p: &Point) -> Kind {
    let [big, small] = p.wobble;
    // The ground broken round a hole, over everything.
    if p.hole < 2.4 + 1.4 * big + small || (p.hole < 6.0 && p.fine > 0.7 && p.tuft > 0.55) {
        return Kind::Torn;
    }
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
    } else if p.broad > 0.64 && p.mid > 0.55 && p.fine > 0.56 {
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
        Kind::Torn => TORN,
        Kind::Packed => PACKED,
        Kind::Worn => WORN,
        Kind::Road => ROAD,
        Kind::RoadRut => ROAD_RUT,
    };
    // How far the patches' shades stand apart.
    let apart = match k {
        Kind::Gravel | Kind::Scree => 0.30,
        Kind::Torn => 0.55,
        Kind::Stone => 0.20,
        Kind::Packed => 0.12,
        _ => 0.09,
    };
    times(base, 1.0 + apart * (own - 0.5) + 0.02 * (face - 0.5))
}

/// **The earth round a hole**, under its clods: one brown, damp and dark
/// toward the edge, `off` metres outside it.
pub fn torn(off: f32) -> [f32; 3] {
    let damp = 1.0 - ((off - 0.6) / 1.4).clamp(0.0, 1.0);
    blend(TORN, DAMP, 0.7 * damp)
}

/// **A clod of it**, `back` metres from the edge: one of three browns by its
/// number `n` (0 to 1), damp near the lip.
pub fn clod(back: f32, n: f32) -> [f32; 3] {
    let c = if n < 0.34 {
        TORN_DARK
    } else if n < 0.76 {
        TORN
    } else {
        TORN_PALE
    };
    let damp = 1.0 - ((back - 0.3) / 1.0).clamp(0.0, 1.0);
    blend(c, DAMP, 0.6 * damp)
}

/// **A colour kept wet by falling water**: darkened and a little cooled,
/// wholly at `wet` 1.
pub fn soaked(c: [f32; 3], wet: f32) -> [f32; 3] {
    let k = wet.clamp(0.0, 1.0);
    [
        c[0] * (1.0 - 0.52 * k),
        c[1] * (1.0 - 0.47 * k),
        c[2] * (1.0 - 0.40 * k),
    ]
}

/// What is asked of a face of the walls.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    /// The stood-out face's normal's height: 1 a floor, 0 a plumb wall.
    pub lies: f32,
    /// How far the face is turned from the sun, 0 to 1.
    pub away: f32,
    /// [`level`] at the face.
    pub level: f32,
    /// [`gully`] there.
    pub gully: f32,
    /// The buttresses' noise there, 0 to 1: more stands further out.
    pub buttress: f32,
    /// In one of the deep cracks, seen near.
    pub cracked: bool,
    /// Near, the number of the great facet the face is part of.
    pub facet: Option<f32>,
    /// Smooth noise at a dozen metres, the patch's number and the face's.
    pub mid: f32,
    pub own: f32,
    pub face: f32,
}

/// One colour into another, a channel at a time: two greys and a green mixed
/// round the wheel of hues pass through orange.
fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// **A rock face**: the great beds in two or three close tones, a shadow
/// under each and a pale top with green on it, gullies and cracks dark, and
/// near the eye each great facet a shade of its own.
pub fn rock(f: &Face) -> [f32; 3] {
    let tones = [ROCK, ROCK_WARM, ROCK_COOL];
    let base = tones[great(f.level).1.rem_euclid(3) as usize];
    let mut c = match line(f.level) {
        1 if f.mid > 0.5 => blend(base, LEDGE_GREEN, 0.75),
        1 => blend(base, ROCK_TOP, 0.65),
        -1 => blend(base, ROCK_UNDER, 0.45),
        _ => base,
    };
    // A buttress catches the light and what lies back between two does not.
    let out = ((f.buttress - 0.5) * 3.0).clamp(-1.0, 1.0);
    c = if out > 0.0 {
        blend(c, ROCK_TOP, 0.3 * out)
    } else {
        blend(c, ROCK_UNDER, -0.25 * out)
    };
    c = blend(c, ROCK_UNDER, (0.9 * f.gully).min(0.5));
    if f.cracked {
        c = blend(c, ROCK_UNDER, 0.35);
    }
    let shade = match f.facet {
        // A facet turned up is paler, whatever the sun does.
        Some(n) => 0.88 + 0.24 * n + 0.3 * (f.lies - 0.35).clamp(-0.2, 0.4) + 0.02 * (f.face - 0.5),
        None => 1.0 + 0.05 * (f.own - 0.5) + 0.02 * (f.face - 0.5),
    };
    // A face the sun does not reach is painted paler, so that in its shade
    // it is a grey and never a black hole.
    times(c, shade * (1.0 + 0.4 * f.away))
}

/// **A standing rock of the bowl** (a knoll, the tower): the walls' grey,
/// moss on what faces up. `light` is how light its own painting made this
/// vertex (0 to 1), `up` its normal's height, `moss` a number 0 to 1 that
/// varies across a top.
pub fn stone(light: f32, up: f32, moss: f32) -> [f32; 3] {
    let light = light.clamp(0.0, 1.0);
    let c = if light < 0.5 {
        blend(ROCK_UNDER, ROCK, light * 2.0)
    } else {
        blend(ROCK, ROCK_TOP, (light - 0.5) * 1.4)
    };
    let green = ((up - 0.62) / 0.2).clamp(0.0, 1.0) * ((moss - 0.3) * 4.0).clamp(0.0, 1.0);
    blend(c, LEDGE_GREEN, green)
}

/// The bark of the bowl's trees: grey brown on the broad ones, a darker
/// brown on the pines.
pub const BARK: [f32; 3] = [0.31, 0.31, 0.30];
pub const PINE_BARK: [f32; 3] = [0.21, 0.17, 0.14];

/// The heads of the flowers, a colour to a drift: white, yellow, and a
/// little violet.
pub const BLOOMS: [[f32; 3]; 3] = [[0.96, 0.96, 0.90], [1.0, 0.90, 0.16], [0.62, 0.42, 0.90]];

/// The colours of a tuft of grass on ground of this kind: root, tip, and the
/// head of a flower in it. The root is the ground's own shade, so a tuft
/// grows out of its patch, and the tip a step lighter.
pub fn blade(k: Kind, own: f32, bloom: usize) -> [[f32; 3]; 3] {
    let soil = ground(k, own, 0.5);
    [soil, times(soil, 1.28), BLOOMS[bloom % 3]]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat() -> Point {
        Point {
            slope: 0.0,
            trail: 100.0,
            bank: 100.0,
            wet: false,
            hole: 100.0,
            ford: 100.0,
            under: 0.0,
            wobble: [0.0; 2],
            broad: 0.5,
            mid: 0.5,
            fine: 0.5,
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
        let stone = rock(&Face {
            lies: 0.4,
            away: 0.0,
            level: 12.0,
            gully: 0.0,
            buttress: 0.5,
            cracked: false,
            facet: None,
            mid: 0.5,
            own: 0.5,
            face: 0.5,
        });
        assert!(grass[1] > grass[0] * 0.9 && grass[1] > grass[2] * 2.0);
        assert!(earth[0] > earth[1], "the trail is earth, not grass");
        assert!((stone[0] - stone[2]).abs() < 0.2, "rock is near grey");
    }
}
