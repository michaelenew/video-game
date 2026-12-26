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
pub const CAPTAIN: Mark = mark((-3920, 58070), 336);
/// The middle of the fire.
pub const FIRE: (i32, i32) = (-4700, 58400);
/// The five, in [`crate::class::MOVERS`]' order, each turned to the captain.
pub const HUNTERS: [Mark; 5] = [
    mark((-4601, 59027), 305),
    mark((-5013, 58964), 321),
    mark((-5303, 58656), 337),
    mark((-5304, 58238), 353),
    mark((-5091, 57881), 9),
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
    row(FramePost, (-2440, 57190), (11, 11), 12, (0, 245), Wood, true),
    row(FramePost, (-2550, 57710), (11, 11), 31, (0, 245), Wood, true),
    row(Beam, (-2495, 57450), (272, 9), 102, (245, 262), Wood, false),
    row(RopePost, (-2900, 57890), (11, 9), 14, (0, 135), Wood, true),
    row(RopePost, (-3290, 58100), (9, 10), 62, (0, 118), Wood, true),
    row(RopePost, (-3700, 58330), (12, 10), 37, (0, 142), Wood, true),
    row(RopePost, (-4180, 58480), (10, 11), 80, (0, 110), Wood, true),
    row(Rope, (-2725, 57800), (197, 2), 153, (112, 118), Sand, false),
    row(Rope, (-3095, 57995), (221, 2), 152, (112, 118), Sand, false),
    row(Rope, (-3495, 58215), (235, 2), 151, (112, 118), Sand, false),
    row(Rope, (-3940, 58405), (251, 2), 163, (112, 118), Sand, false),
    row(Rope, (-4350, 58460), (171, 2), 187, (112, 118), Sand, false),
    row(Rag, (-2720, 57800), (16, 3), 30, (82, 112), Snow, false),
    row(Rag, (-3075, 57985), (11, 3), 95, (90, 112), Crystal, false),
    row(Rag, (-3450, 58190), (18, 3), 80, (76, 112), Sand, false),
    row(Rag, (-3925, 58400), (13, 3), 110, (88, 112), Snow, false),
    row(Rag, (-4320, 58465), (15, 3), 125, (80, 112), Crystal, false),
    row(FireStone, (-4595, 58409), (24, 18), 25, (0, 28), Rock, true),
    row(FireStone, (-4633, 58472), (19, 14), 122, (0, 22), Rock, true),
    row(FireStone, (-4706, 58512), (27, 20), 103, (0, 34), Rock, true),
    row(FireStone, (-4774, 58467), (21, 15), 193, (0, 24), Rock, true),
    row(FireStone, (-4808, 58398), (25, 18), 276, (0, 30), Rock, true),
    row(FireStone, (-4763, 58328), (18, 13), 259, (0, 20), Rock, true),
    row(FireStone, (-4692, 58290), (23, 17), 336, (0, 32), Rock, true),
    row(FireStone, (-4620, 58337), (22, 16), 327, (0, 25), Rock, true),
    row(Ember, (-4700, 58400), (62, 44), 23, (0, 9), Ash, false),
    row(Log, (-4708, 58405), (58, 11), 151, (0, 24), Wood, false),
    row(Flame, (-4696, 58397), (19, 14), 40, (0, 85), Crystal, false),
    row(Tent, (-4236, 59441), (165, 115), 154, (0, 68), Sand, true),
    row(Tent, (-4236, 59441), (147, 59), 154, (68, 125), Sand, true),
    row(Ridge, (-4236, 59441), (179, 7), 154, (125, 135), Wood, false),
    row(Tent, (-4742, 59589), (195, 130), 187, (0, 77), Sand, true),
    row(Tent, (-4742, 59589), (177, 67), 187, (77, 140), Sand, true),
    row(Ridge, (-4742, 59589), (209, 7), 187, (140, 150), Wood, false),
    row(Tent, (-3661, 59368), (140, 100), 128, (0, 61), Sand, true),
    row(Tent, (-3661, 59368), (122, 52), 128, (61, 112), Sand, true),
    row(Ridge, (-3661, 59368), (154, 7), 128, (112, 122), Wood, false),
    row(Crate, (-4080, 59330), (55, 44), 21, (0, 85), Wood, true),
    row(Crate, (-3955, 59365), (42, 33), 63, (0, 62), Wood, true),
    row(Bench, (-4560, 58112), (125, 23), 30, (0, 44), Wood, true),
    row(Bench, (-4463, 58629), (100, 23), 132, (0, 44), Wood, true),
    row(Rack, (-4624, 59243), (9, 9), 305, (0, 125), Wood, true),
    row(Rack, (-4452, 59363), (9, 9), 305, (0, 125), Wood, true),
    row(Rack, (-4538, 59303), (6, 112), 305, (105, 117), Wood, true),
    row(Sword, (-4586, 59253), (4, 7), 305, (0, 205), Grey, true),
    row(Sword, (-4586, 59253), (6, 22), 305, (157, 167), Grey, false),
    row(Hammer, (-4530, 59292), (4, 6), 305, (0, 190), Grey, true),
    row(Hammer, (-4530, 59292), (17, 27), 305, (156, 190), Grey, false),
    row(Spear, (-4473, 59332), (4, 4), 305, (0, 235), Grey, true),
    row(Spear, (-4473, 59332), (3, 11), 305, (205, 235), Grey, false),
    row(Pack, (-5029, 59247), (30, 44), 330, (0, 55), Peat, true),
    row(Pack, (-5021, 59256), (22, 27), 307, (55, 82), Peat, true),
    row(Roll, (-4963, 59295), (14, 38), 1, (0, 28), Sand, true),
    row(Stone, (-5429, 58846), (34, 25), 349, (0, 70), Rock, true),
    row(Stone, (-5390, 58938), (29, 21), 317, (0, 105), Rock, true),
    row(Stone, (-5356, 59018), (37, 27), 18, (0, 52), Rock, true),
    row(Table, (-5527, 57986), (32, 7), 353, (0, 74), Wood, true),
    row(Table, (-5511, 58110), (32, 7), 353, (0, 74), Wood, true),
    row(Table, (-5519, 58048), (44, 82), 353, (74, 86), Wood, true),
    row(Basin, (-5516, 58070), (25, 25), 28, (86, 104), Grey, true),
    row(Crate, (-5245, 57634), (34, 48), 15, (0, 68), Wood, true),
    row(Book, (-5245, 57634), (19, 28), 358, (68, 76), Snow, true),
    row(LampPost, (-5229, 57535), (8, 8), 269, (0, 215), Wood, true),
    row(Lamp, (-5229, 57535), (18, 18), 54, (215, 247), Snow, true),
    row(LampPost, (-5261, 57735), (8, 8), 111, (0, 195), Wood, true),
    row(Lamp, (-5261, 57735), (18, 18), 54, (195, 227), Ash, true),
    row(Path, (-2575, 57475), (213, 62), 163, (0, 3), Peat, false),
    row(Path, (-2940, 57605), (234, 75), 158, (0, 3), Peat, false),
    row(Path, (-3330, 57780), (254, 55), 153, (0, 3), Peat, false),
    row(Path, (-3725, 57975), (247, 80), 154, (0, 3), Peat, false),
    row(Path, (-4110, 58165), (242, 70), 153, (0, 3), Peat, false),
    row(Path, (-4410, 58305), (149, 66), 158, (0, 3), Peat, false),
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
