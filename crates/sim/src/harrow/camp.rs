//! **The camp and the forecourt**: stand-ins, as tables the renderer draws the
//! real things from. Centimetres. The camp is level ground round its fire at
//! (-46, 0), between the road and the yard: tents with their mouths to the
//! fire, and what hunters keep by it.

use crate::arena::{Material, Shape, Solid};
use crate::fixed::Fx;
use crate::harrow::{Kind, Row};
use crate::math::V3;

use Material::{Ash, Rock, Sand, Wood};

/// A thing standing turned: its middle, half its length and half its width,
/// from and to what height, and the way its length points in degrees from +x
/// toward +z. A barrel is round.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    pub half: i32,
    pub wide: i32,
    pub y: (i32, i32),
    pub yaw: i32,
    pub material: Material,
}

#[allow(clippy::too_many_arguments)]
const fn thing(
    kind: Kind,
    (x, z): (i32, i32),
    (half, wide): (i32, i32),
    y: (i32, i32),
    yaw: i32,
    material: Material,
) -> Thing {
    Thing {
        kind,
        x,
        z,
        half,
        wide,
        y,
        yaw,
        material,
    }
}

/// **One of the five hunters of the camp**, whom a Recruit holding the plate
/// walks up to and hands it to: that is the choice of class (the owner,
/// 2027-01-02: "the first hunt being how you earn the first class"). Not
/// fighters and not solids: pictures, drawn by `game::camp`.
#[derive(Clone, Copy, Debug)]
pub struct Hunter {
    pub class: crate::class::Class,
    /// Where to stand to hand over the plate: map centimetres, the way the
    /// hunter faces (toward the fire) and the radius of the mark (2.4 m: the marks are about 6 m apart, so
    /// one stands inside one only).
    pub mark: super::Spot,
    /// Where the person is, map centimetres `(x, z)`: 1.5 m to the side of
    /// the mark, so a Recruit at the mark has them beside, never behind.
    pub body: (i32, i32),
}

const fn hunter(
    class: crate::class::Class,
    (x, z): (i32, i32),
    facing: i32,
    body: (i32, i32),
) -> Hunter {
    Hunter {
        class,
        mark: super::Spot {
            x,
            z,
            facing,
            radius: 240,
        },
        body,
    }
}

/// **The five, in `class::MOVERS` order**, staged on the camp's west side
/// (where the road from the hunt comes in), not in a line: each at its own
/// work, 6 m or more from the next, at different depths from the road and
/// each turned toward what it does (`game::camp::pose`): the Champion's
/// drill at a post to the north-east, the Reaver with her shadow by the tent
/// in the south-west, the Elementalist's stones toward the fire (the middle
/// one: the return light walks to her mark), the Blood mage over her own
/// arm and pool, the Dual mage reading, her face to the road. Each on level
/// bare ground (`tests/harrow_proof.rs`), the body 1.5 m to the left of the
/// mark.
pub const HUNTERS: [Hunter; 5] = [
    hunter(
        crate::class::Class::Champion,
        (-5400, 1150),
        50,
        (-5285, 1054),
    ),
    hunter(
        crate::class::Class::ShadowReaver,
        (-5850, -1050),
        20,
        (-5799, -1191),
    ),
    hunter(
        crate::class::Class::Elementalist,
        (-5350, 100),
        -6,
        (-5366, -49),
    ),
    hunter(
        crate::class::Class::BloodMage,
        (-5450, -560),
        140,
        (-5354, -445),
    ),
    hunter(
        crate::class::Class::DualMage,
        (-5900, 350),
        180,
        (-5900, 500),
    ),
];

/// The hunter of a class.
pub fn hunter_of(class: crate::class::Class) -> Option<&'static Hunter> {
    HUNTERS.iter().find(|h| h.class == class)
}

/// **Whose mark is this** (map metres, a body's feet): the nearest hunter
/// whose radius it is within, on the flat.
pub fn hunter_at(feet: V3) -> Option<crate::class::Class> {
    let gap = |h: &Hunter| {
        V3::new(
            feet.x.sub(crate::arena::cm(h.mark.x)),
            Fx::ZERO,
            feet.z.sub(crate::arena::cm(h.mark.z)),
        )
        .len()
    };
    HUNTERS
        .iter()
        .filter(|h| gap(h) <= crate::arena::cm(h.mark.radius))
        .min_by_key(|h| gap(h).raw())
        .map(|h| h.class)
}

/// A tent: its middle, half its ridge's length, half its width, its ridge's
/// height, and the way its ridge points -- at the fire.
#[derive(Clone, Copy, Debug)]
pub struct Tent {
    pub x: i32,
    pub z: i32,
    pub half: i32,
    pub wide: i32,
    pub high: i32,
    pub yaw: i32,
}

const fn tent((x, z): (i32, i32), (half, wide): (i32, i32), high: i32, yaw: i32) -> Tent {
    Tent {
        x,
        z,
        half,
        wide,
        high,
        yaw,
    }
}

pub const TENTS: [Tent; 8] = [
    // Across the cart road the expeditions pack for the high pastures.
    // Leave the south end open to riders coming in with the herd.
    tent((-7680, -1850), (420, 300), 450, 74),
    tent((-7970, -780), (310, 235), 315, 9),
    tent((-7760, 690), (345, 235), 350, -48),
    tent((-5250, -1180), (260, 230), 300, 61),
    tent((-4350, -1350), (330, 260), 370, 101),
    tent((-3680, -920), (230, 210), 280, 135),
    tent((-3850, 1000), (300, 250), 340, -127),
    tent((-4780, 1200), (250, 220), 290, -82),
];
/// A tent's steps up to its ridge: `(share of its width, share of its
/// height at the step's top)`, percent.
pub const TENT_STEPS: [(i32, i32); 4] = [(100, 30), (74, 55), (48, 80), (20, 100)];

pub const THINGS: [Thing; 45] = [
    // The packers' workbench, half-loaded stores and drying frame.
    thing(Kind::Table, (-7210, -920), (205, 68), (0, 96), -12, Wood),
    thing(Kind::Crate, (-7275, -904), (39, 39), (96, 165), -10, Wood),
    thing(Kind::Barrel, (-6960, -1090), (48, 48), (0, 126), 0, Wood),
    thing(Kind::Barrel, (-6950, -980), (42, 42), (0, 106), 0, Wood),
    thing(Kind::Rack, (-8090, -262), (10, 10), (0, 250), 0, Wood),
    thing(Kind::Rack, (-8090, 62), (10, 10), (0, 250), 0, Wood),
    thing(Kind::Rack, (-8090, -100), (152, 8), (50, 236), 90, Sand),
    thing(Kind::Crate, (-7060, 840), (64, 64), (0, 126), 5, Wood),
    thing(Kind::Crate, (-7070, 980), (58, 58), (0, 100), -4, Wood),
    thing(Kind::Crate, (-7060, 837), (45, 45), (126, 200), 12, Wood),
    // Matching pennants connect the stores to the old watch above the herd.
    thing(Kind::Banner, (-7140, 1320), (10, 10), (0, 670), 0, Wood),
    thing(Kind::Banner, (-7065, 1320), (65, 5), (390, 640), 0, Ash),
    // Hang the cloth out over the north edge, behind the approach.
    // A pole in the middle puts it between the camera and the herd.
    thing(
        Kind::Banner,
        (-16500, 2965),
        (10, 10),
        (1200, 1920),
        0,
        Wood,
    ),
    thing(
        Kind::Banner,
        (-16500, 2855),
        (100, 5),
        (1560, 1890),
        90,
        Ash,
    ),
    thing(
        Kind::Barrel,
        (-16820, 3150),
        (38, 38),
        (1200, 1295),
        0,
        Wood,
    ),
    thing(Kind::Log, (-17010, 3300), (148, 24), (1200, 1243), 90, Wood),
    thing(
        Kind::Crate,
        (-17380, 3120),
        (43, 43),
        (1200, 1275),
        -7,
        Wood,
    ),
    // The fire, the spit over it, and the logs round it.
    thing(Kind::Fire, (-4600, 0), (45, 45), (0, 40), 20, Ash),
    thing(Kind::Rack, (-4600, -110), (8, 8), (0, 150), 0, Wood),
    thing(Kind::Rack, (-4600, 110), (8, 8), (0, 150), 0, Wood),
    thing(Kind::Rack, (-4600, 0), (118, 5), (142, 152), 90, Wood),
    thing(Kind::Log, (-4590, 370), (170, 28), (0, 45), 4, Wood),
    thing(Kind::Log, (-4960, 40), (150, 28), (0, 45), 96, Wood),
    thing(Kind::Log, (-4510, -360), (150, 28), (0, 45), -11, Wood),
    // Two weapon racks.
    thing(Kind::Rack, (-4050, -460), (10, 10), (0, 210), 0, Wood),
    thing(Kind::Rack, (-3990, -200), (10, 10), (0, 210), 0, Wood),
    thing(Kind::Rack, (-4020, -330), (160, 8), (150, 168), 77, Wood),
    thing(Kind::Rack, (-5150, -420), (10, 10), (0, 210), 0, Wood),
    thing(Kind::Rack, (-5230, -170), (10, 10), (0, 210), 0, Wood),
    thing(Kind::Rack, (-5190, -295), (155, 8), (150, 168), 108, Wood),
    // The table and its benches.
    thing(Kind::Table, (-5080, 520), (190, 75), (0, 95), 28, Wood),
    thing(Kind::Log, (-5020, 400), (160, 20), (0, 40), 28, Wood),
    // Stores.
    thing(Kind::Crate, (-5380, 700), (55, 55), (0, 105), 12, Wood),
    thing(Kind::Crate, (-5300, 820), (45, 45), (0, 80), -20, Wood),
    thing(Kind::Crate, (-5385, 705), (40, 40), (105, 180), 38, Wood),
    thing(Kind::Crate, (-3560, 450), (60, 50), (0, 90), 70, Wood),
    thing(Kind::Crate, (-3600, 580), (40, 40), (0, 110), 15, Wood),
    thing(Kind::Barrel, (-4290, 640), (40, 40), (0, 110), 0, Wood),
    thing(Kind::Barrel, (-4200, 700), (38, 38), (0, 100), 0, Wood),
    thing(Kind::Barrel, (-4880, -830), (42, 42), (0, 115), 0, Wood),
    // The woodpile.
    thing(Kind::Woodpile, (-4180, 390), (130, 55), (0, 90), -35, Wood),
    thing(
        Kind::Woodpile,
        (-4180, 390),
        (100, 35),
        (90, 135),
        -35,
        Wood,
    ),
    // The hunters' banner.
    thing(Kind::Banner, (-4820, -760), (10, 10), (0, 750), 0, Wood),
    thing(Kind::Banner, (-4745, -760), (65, 5), (470, 720), 0, Ash),
    // A hide frame.
    thing(Kind::Rack, (-3650, -300), (130, 8), (40, 220), 95, Sand),
];

const fn row(kind: Kind, min: [i32; 3], max: [i32; 3], material: Material) -> Row {
    Row::cm(kind, min, max, material)
}

pub const ROWS: [Row; 22] = [
    // A hunter can take the high line to watch the grazing ground before
    // committing. The east lip meets the slope. The west parapet is broken
    // open for a drop to the flank, and too far away to lock the herd here.
    row(
        Kind::LowWall,
        [-17600, 550, 2940],
        [-16400, 1185, 3740],
        Rock,
    ),
    row(
        Kind::Forecourt,
        [-17600, 1185, 2940],
        [-16400, 1200, 3740],
        Rock,
    ),
    row(Kind::Pier, [-17600, 1200, 2940], [-17520, 1360, 3020], Rock),
    row(
        Kind::LowWall,
        [-17520, 1200, 2940],
        [-16800, 1280, 2980],
        Rock,
    ),
    row(
        Kind::LowWall,
        [-17600, 1200, 3020],
        [-17560, 1270, 3240],
        Rock,
    ),
    row(
        Kind::LowWall,
        [-17600, 1200, 3570],
        [-17560, 1250, 3740],
        Rock,
    ),
    row(Kind::Pier, [-17600, 1200, 3660], [-17520, 1240, 3740], Rock),
    // The stones round the fire.
    row(Kind::FireStone, [-4690, 0, -80], [-4650, 22, -30], Rock),
    row(Kind::FireStone, [-4690, 0, 30], [-4655, 18, 80], Rock),
    row(Kind::FireStone, [-4545, 0, -80], [-4505, 18, -35], Rock),
    row(Kind::FireStone, [-4550, 0, 35], [-4510, 24, 75], Rock),
    // The forecourt before the doors, its two low walls and their piers.
    row(
        Kind::Forecourt,
        [-7450, -50, -4000],
        [-4950, 4, -2500],
        Rock,
    ),
    row(
        Kind::LowWall,
        [-7500, -50, -3900],
        [-7400, 250, -2550],
        Rock,
    ),
    row(
        Kind::LowWall,
        [-5000, -50, -3900],
        [-4900, 250, -2550],
        Rock,
    ),
    row(Kind::Pier, [-7570, -50, -2550], [-7330, 480, -2310], Rock),
    row(Kind::Pier, [-5070, -50, -2550], [-4830, 480, -2310], Rock),
    // Logs to sit on along the yard's right.
    row(Kind::SittingLog, [-2000, 0, 1750], [-900, 45, 1810], Wood),
    row(Kind::SittingLog, [-650, 0, 1780], [500, 40, 1840], Wood),
    row(Kind::SittingLog, [800, 0, 1740], [2200, 45, 1800], Wood),
    row(Kind::SittingLog, [-1700, 0, 1920], [-500, 85, 1980], Wood),
    row(Kind::SittingLog, [-100, 0, 1940], [900, 80, 2000], Wood),
    row(Kind::SittingLog, [1200, 0, 1900], [2000, 90, 1960], Wood),
];

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// A turned box, its yaw in degrees.
fn turned(x: i32, z: i32, half: i32, wide: i32, y: (i32, i32), yaw: i32, m: Material) -> Solid {
    Solid::turned(
        cm(x),
        cm(z),
        cm(y.0),
        cm(y.1),
        cm(half),
        cm(wide),
        Fx::ratio(yaw, 360),
        m,
    )
}

pub(crate) fn put(out: &mut Vec<Solid>) {
    out.extend(ROWS.iter().map(Row::solid));
    for t in THINGS {
        if t.kind == Kind::Barrel {
            let r = cm(t.half);
            out.push(Solid {
                min: V3::new(cm(t.x).sub(r), cm(t.y.0), cm(t.z).sub(r)),
                max: V3::new(cm(t.x).add(r), cm(t.y.1), cm(t.z).add(r)),
                material: t.material,
                shape: Shape::Round {
                    bottom: r,
                    top: r,
                    hollow: Fx::ZERO,
                },
            });
        } else {
            out.push(turned(t.x, t.z, t.half, t.wide, t.y, t.yaw, t.material));
        }
    }
    for t in TENTS {
        let mut low = 0;
        for (wide, high) in TENT_STEPS {
            let top = t.high * high / 100;
            out.push(turned(
                t.x,
                t.z,
                t.half,
                t.wide * wide / 100,
                (low, top),
                t.yaw,
                Sand,
            ));
            low = top;
        }
    }
}
