//! **The relief party's camp**, above the climb-out: its things and its
//! ground, as data. Map centimetres; heights over the floor (190 m). One
//! table ([`THINGS`]), from which the collision is made ([`put`]) and which
//! the renderer may draw from: a row with `solid` off is only drawn (rope,
//! rags, embers, the path). The marks are where people stand. Held by
//! `tests/campsite.rs`.

use crate::arena::{Material, Solid, cm};
use crate::atlas::Plan;
use crate::fixed::Fx;

/// The floor, centimetres (`bowl::DATUM`).
const FLOOR: i32 = super::bowl::DATUM;
/// How far a thing that stands on the ground is sunk into it.
const SINK: i32 = 15;

/// What a thing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    FramePost,
    Beam,
    RopePost,
    Rope,
    Rag,
    FireStone,
    Ember,
    Log,
    Flame,
    Tent,
    Ridge,
    Crate,
    Bench,
    Rack,
    Sword,
    Hammer,
    Spear,
    Pack,
    Roll,
    Stone,
    Table,
    Basin,
    Book,
    LampPost,
    Lamp,
    Path,
}

/// One thing: a turned box. `at` its middle, `half` along and across its turn,
/// `turn` whole degrees from `+x` toward `+z`, `y` its bottom and top over the
/// floor.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub kind: Kind,
    pub at: (i32, i32),
    pub half: (i32, i32),
    pub turn: i32,
    pub y: (i32, i32),
    pub material: Material,
    pub solid: bool,
}

/// A place to stand: `at` map centimetres, `facing` whole degrees from `+x`
/// toward `+z`, `radius` how near counts as walked up to, centimetres.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub at: (i32, i32),
    pub facing: i32,
    pub radius: i32,
}

const fn mark(at: (i32, i32), facing: i32) -> Mark {
    Mark {
        at,
        facing,
        radius: 250,
    }
}

/// The captain, at the near end, facing the climb-out.
pub const CAPTAIN: Mark = mark((-3700, 57910), 339);
/// The middle of the fire.
pub const FIRE: (i32, i32) = (-4500, 58200);
/// The five, in [`crate::class::MOVERS`]' order, each turned to the captain.
pub const HUNTERS: [Mark; 5] = [
    mark((-4434, 58832), 309),
    mark((-4842, 58747), 324),
    mark((-5115, 58424), 340),
    mark((-5094, 58007), 356),
    mark((-4863, 57661), 12),
];

use Kind::*;
use Material::{Ash, Crystal, Peat, Rock, Sand, Snow, Stone as Grey, Wood};

const fn row(
    kind: Kind,
    at: (i32, i32),
    half: (i32, i32),
    turn: i32,
    y: (i32, i32),
    material: Material,
    solid: bool,
) -> Thing {
    Thing {
        kind,
        at,
        half,
        turn,
        y,
        material,
        solid,
    }
}

#[rustfmt::skip]
pub static THINGS: &[Thing] = &[
    row(FramePost, (-2440, 57190), (12, 12), 12, (0, 245), Peat, true),
    row(FramePost, (-2550, 57710), (12, 12), 31, (0, 245), Peat, true),
    row(Beam, (-2495, 57450), (272, 9), 102, (245, 262), Wood, false),
    row(RopePost, (-2880, 57850), (11, 9), 14, (0, 135), Peat, true),
    row(RopePost, (-3250, 58010), (9, 10), 62, (0, 118), Peat, true),
    row(RopePost, (-3620, 58180), (12, 10), 37, (0, 142), Peat, true),
    row(RopePost, (-4000, 58290), (10, 11), 80, (0, 110), Peat, true),
    row(Rope, (-2715, 57780), (179, 2), 157, (112, 118), Sand, false),
    row(Rope, (-3065, 57930), (202, 2), 157, (112, 118), Sand, false),
    row(Rope, (-3435, 58095), (204, 2), 155, (112, 118), Sand, false),
    row(Rope, (-3810, 58235), (198, 2), 164, (112, 118), Sand, false),
    row(Rope, (-4165, 58255), (169, 2), 192, (112, 118), Sand, false),
    row(Rag, (-2710, 57777), (16, 3), 30, (82, 112), Snow, false),
    row(Rag, (-3060, 57930), (11, 3), 95, (90, 112), Crystal, false),
    row(Rag, (-3430, 58092), (18, 3), 80, (76, 112), Sand, false),
    row(Rag, (-3815, 58238), (13, 3), 110, (88, 112), Snow, false),
    row(Rag, (-4165, 58258), (15, 3), 125, (80, 112), Crystal, false),
    row(FireStone, (-4395, 58209), (24, 18), 25, (0, 28), Rock, true),
    row(FireStone, (-4433, 58272), (19, 14), 122, (0, 22), Rock, true),
    row(FireStone, (-4506, 58312), (27, 20), 103, (0, 34), Rock, true),
    row(FireStone, (-4574, 58267), (21, 15), 193, (0, 24), Rock, true),
    row(FireStone, (-4608, 58198), (25, 18), 276, (0, 30), Rock, true),
    row(FireStone, (-4563, 58128), (18, 13), 259, (0, 20), Rock, true),
    row(FireStone, (-4492, 58090), (23, 17), 336, (0, 32), Rock, true),
    row(FireStone, (-4420, 58137), (22, 16), 327, (0, 25), Rock, true),
    row(Ember, (-4500, 58200), (62, 44), 23, (0, 9), Ash, false),
    row(Log, (-4508, 58205), (58, 11), 151, (0, 24), Wood, false),
    row(Flame, (-4496, 58197), (19, 14), 40, (0, 85), Crystal, false),
    row(Tent, (-4036, 59241), (165, 115), 154, (0, 41), Sand, true),
    row(Tent, (-4036, 59241), (156, 75), 154, (41, 83), Sand, true),
    row(Tent, (-4036, 59241), (147, 34), 154, (83, 125), Sand, true),
    row(Ridge, (-4036, 59241), (179, 7), 154, (125, 135), Wood, false),
    row(Tent, (-4542, 59389), (195, 130), 187, (0, 46), Sand, true),
    row(Tent, (-4542, 59389), (186, 85), 187, (46, 93), Sand, true),
    row(Tent, (-4542, 59389), (177, 39), 187, (93, 140), Sand, true),
    row(Ridge, (-4542, 59389), (209, 7), 187, (140, 150), Wood, false),
    row(Tent, (-3461, 59168), (140, 100), 128, (0, 37), Sand, true),
    row(Tent, (-3461, 59168), (131, 66), 128, (37, 74), Sand, true),
    row(Tent, (-3461, 59168), (122, 30), 128, (74, 112), Sand, true),
    row(Ridge, (-3461, 59168), (154, 7), 128, (112, 122), Wood, false),
    row(Crate, (-3880, 59130), (55, 44), 21, (0, 85), Wood, true),
    row(Crate, (-3755, 59165), (42, 33), 63, (0, 62), Wood, true),
    row(Bench, (-4360, 57912), (125, 23), 30, (0, 44), Wood, true),
    row(Bench, (-4263, 58429), (100, 23), 132, (0, 44), Wood, true),
    row(Rack, (-4473, 59046), (9, 9), 309, (0, 125), Peat, true),
    row(Rack, (-4309, 59178), (9, 9), 309, (0, 125), Peat, true),
    row(Rack, (-4391, 59112), (6, 112), 309, (105, 117), Peat, true),
    row(Sword, (-4435, 59058), (6, 11), 309, (0, 205), Snow, true),
    row(Sword, (-4435, 59058), (8, 26), 309, (153, 165), Snow, true),
    row(Hammer, (-4382, 59101), (6, 10), 309, (0, 190), Snow, true),
    row(Hammer, (-4382, 59101), (17, 30), 309, (154, 190), Rock, true),
    row(Spear, (-4328, 59145), (6, 8), 309, (0, 235), Snow, true),
    row(Spear, (-4328, 59145), (6, 13), 309, (201, 235), Snow, true),
    row(Pack, (-4873, 59029), (30, 44), 333, (0, 55), Peat, true),
    row(Pack, (-4866, 59039), (22, 27), 310, (55, 82), Peat, true),
    row(Roll, (-4809, 59081), (14, 38), 4, (0, 28), Sand, true),
    row(Stone, (-5251, 58607), (34, 25), 352, (0, 70), Rock, true),
    row(Stone, (-5217, 58701), (29, 21), 320, (0, 105), Rock, true),
    row(Stone, (-5188, 58782), (37, 27), 21, (0, 52), Rock, true),
    row(Table, (-5303, 57744), (32, 12), 356, (0, 74), Peat, true),
    row(Table, (-5295, 57868), (32, 12), 356, (0, 74), Peat, true),
    row(Table, (-5299, 57806), (44, 82), 356, (74, 86), Peat, true),
    row(Basin, (-5297, 57828), (25, 25), 31, (86, 104), Grey, true),
    row(Crate, (-5003, 57406), (34, 48), 18, (0, 68), Wood, true),
    row(Book, (-5003, 57406), (19, 28), 1, (68, 76), Snow, true),
    row(LampPost, (-4982, 57308), (12, 12), 272, (0, 215), Peat, true),
    row(Lamp, (-4982, 57308), (18, 18), 57, (215, 247), Snow, true),
    row(LampPost, (-5024, 57506), (12, 12), 114, (0, 195), Peat, true),
    row(Lamp, (-5024, 57506), (18, 18), 57, (195, 227), Ash, true),
    row(Path, (-2575, 57460), (210, 62), 167, (0, 3), Peat, false),
    row(Path, (-2925, 57560), (215, 75), 161, (0, 3), Peat, false),
    row(Path, (-3250, 57690), (196, 55), 155, (0, 3), Peat, false),
    row(Path, (-3550, 57835), (198, 80), 153, (0, 3), Peat, false),
    row(Path, (-3900, 57985), (244, 70), 159, (0, 3), Peat, false),
    row(Path, (-4225, 58110), (165, 66), 158, (0, 3), Peat, false),
];

/// A thing's box as the simulation holds it.
pub fn solid_of(t: &Thing) -> Solid {
    let foot = if t.y.0 == 0 { -SINK } else { t.y.0 };
    Solid::turned(
        cm(t.at.0),
        cm(t.at.1),
        cm(FLOOR + foot),
        cm(FLOOR + t.y.1),
        cm(t.half.0),
        cm(t.half.1),
        Fx::ratio(t.turn, 360),
        t.material,
    )
}

/// **Put the camp's solid things on the plan**: one call from
/// `underfall::plan`.
pub fn put(plan: &mut Plan) {
    plan.extras
        .extend(THINGS.iter().filter(|t| t.solid).map(solid_of));
}
