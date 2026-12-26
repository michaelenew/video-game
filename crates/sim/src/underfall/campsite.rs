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
pub const CAPTAIN: Mark = mark((-3170, 59330), 292);
/// The middle of the fire.
pub const FIRE: (i32, i32) = (-3400, 60200);
/// The five, in [`crate::class::MOVERS`]' order, each turned to the captain.
pub const HUNTERS: [Mark; 5] = [
    mark((-2831, 60515), 254),
    mark((-3158, 60771), 270),
    mark((-3573, 60847), 285),
    mark((-3903, 60579), 300),
    mark((-4060, 60177), 316),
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
    row(FramePost, (-2330, 57230), (11, 11), 12, (0, 330), Wood, true),
    row(FramePost, (-2350, 57630), (11, 11), 31, (0, 330), Wood, true),
    row(Beam, (-2340, 57430), (205, 9), 93, (330, 348), Wood, false),
    row(RopePost, (-2760, 57800), (11, 9), 14, (0, 260), Wood, true),
    row(RopePost, (-2745, 58260), (9, 10), 62, (0, 135), Wood, true),
    row(RopePost, (-2790, 58730), (12, 10), 37, (0, 150), Wood, true),
    row(RopePost, (-2900, 59200), (10, 11), 80, (0, 128), Wood, true),
    row(RopePost, (-3170, 59640), (9, 9), 23, (0, 140), Wood, true),
    row(Rope, (-2555, 57715), (222, 2), 157, (112, 118), Sand, false),
    row(Rope, (-2753, 58030), (230, 2), 88, (112, 118), Sand, false),
    row(Rope, (-2768, 58495), (236, 2), 95, (112, 118), Sand, false),
    row(Rope, (-2845, 58965), (241, 2), 103, (112, 118), Sand, false),
    row(Rope, (-3035, 59420), (258, 2), 122, (112, 118), Sand, false),
    row(Rope, (-3250, 59845), (220, 2), 111, (112, 118), Sand, false),
    row(Rag, (-2615, 57680), (16, 3), 30, (82, 112), Snow, false),
    row(Rag, (-2752, 58030), (11, 3), 95, (90, 112), Crystal, false),
    row(Rag, (-2768, 58500), (18, 3), 80, (76, 112), Sand, false),
    row(Rag, (-2845, 58965), (13, 3), 110, (88, 112), Snow, false),
    row(Rag, (-3035, 59420), (15, 3), 125, (80, 112), Crystal, false),
    row(FireStone, (-3295, 60209), (24, 18), 25, (0, 28), Rock, true),
    row(FireStone, (-3333, 60272), (19, 14), 122, (0, 22), Rock, true),
    row(FireStone, (-3406, 60312), (27, 20), 103, (0, 34), Rock, true),
    row(FireStone, (-3474, 60267), (21, 15), 193, (0, 24), Rock, true),
    row(FireStone, (-3508, 60198), (25, 18), 276, (0, 30), Rock, true),
    row(FireStone, (-3463, 60128), (18, 13), 259, (0, 20), Rock, true),
    row(FireStone, (-3392, 60090), (23, 17), 336, (0, 32), Rock, true),
    row(FireStone, (-3320, 60137), (22, 16), 327, (0, 25), Rock, true),
    row(Ember, (-3400, 60200), (62, 44), 23, (0, 9), Ash, false),
    row(Log, (-3408, 60205), (58, 11), 151, (0, 24), Wood, false),
    row(Flame, (-3396, 60197), (19, 14), 40, (0, 85), Crystal, false),
    row(Tent, (-2551, 61020), (170, 120), 128, (0, 74), Sand, true),
    row(Tent, (-2551, 61020), (152, 62), 128, (74, 135), Sand, true),
    row(Ridge, (-2551, 61020), (184, 7), 128, (135, 145), Wood, false),
    row(Tent, (-3610, 61392), (200, 135), 194, (0, 88), Sand, true),
    row(Tent, (-3610, 61392), (182, 70), 194, (88, 160), Sand, true),
    row(Ridge, (-3610, 61392), (214, 7), 194, (160, 170), Wood, false),
    row(Tent, (-4481, 60593), (150, 105), 246, (0, 66), Sand, true),
    row(Tent, (-4481, 60593), (132, 54), 246, (66, 120), Sand, true),
    row(Ridge, (-4481, 60593), (164, 7), 246, (120, 130), Wood, false),
    row(Crate, (-2620, 61090), (55, 44), 21, (0, 85), Wood, true),
    row(Crate, (-2610, 61215), (42, 33), 63, (0, 62), Wood, true),
    row(Bench, (-3585, 59926), (125, 23), 148, (0, 44), Wood, true),
    row(Bench, (-3156, 59956), (100, 23), 38, (0, 44), Wood, true),
    row(Rack, (-3082, 60785), (9, 9), 254, (0, 125), Wood, true),
    row(Rack, (-2880, 60727), (9, 9), 254, (0, 125), Wood, true),
    row(Rack, (-2981, 60756), (6, 112), 254, (105, 117), Wood, true),
    row(Sword, (-3050, 60762), (4, 7), 254, (0, 205), Grey, true),
    row(Sword, (-3050, 60762), (6, 22), 254, (157, 167), Grey, false),
    row(Hammer, (-2985, 60743), (4, 6), 254, (0, 190), Grey, true),
    row(Hammer, (-2985, 60743), (17, 27), 254, (156, 190), Grey, false),
    row(Spear, (-2918, 60724), (4, 4), 254, (0, 235), Grey, true),
    row(Spear, (-2918, 60724), (3, 11), 254, (205, 235), Grey, false),
    row(Pack, (-2948, 60961), (30, 44), 279, (0, 55), Peat, true),
    row(Pack, (-2936, 60961), (22, 27), 256, (55, 82), Peat, true),
    row(Roll, (-2869, 60940), (14, 38), 310, (0, 28), Sand, true),
    row(Stone, (-3501, 61063), (34, 25), 297, (0, 70), Rock, true),
    row(Stone, (-3404, 61089), (29, 21), 265, (0, 105), Rock, true),
    row(Stone, (-3320, 61112), (37, 27), 326, (0, 52), Rock, true),
    row(Table, (-4238, 60605), (32, 7), 300, (0, 74), Wood, true),
    row(Table, (-4130, 60667), (32, 7), 300, (0, 74), Wood, true),
    row(Table, (-4184, 60636), (44, 82), 300, (74, 86), Wood, true),
    row(Basin, (-4165, 60647), (25, 25), 335, (86, 104), Grey, true),
    row(Crate, (-4044, 60467), (34, 48), 322, (0, 68), Wood, true),
    row(Book, (-4044, 60467), (19, 28), 305, (68, 76), Snow, true),
    row(LampPost, (-4113, 60395), (8, 8), 216, (0, 215), Wood, true),
    row(Lamp, (-4113, 60395), (18, 18), 1, (215, 247), Snow, true),
    row(LampPost, (-3973, 60540), (8, 8), 58, (0, 195), Wood, true),
    row(Lamp, (-3973, 60540), (18, 18), 1, (195, 227), Ash, true),
    row(Path, (-2645, 57535), (215, 62), 142, (0, 3), Peat, false),
    row(Path, (-2820, 57925), (307, 75), 96, (0, 3), Peat, false),
    row(Path, (-2875, 58475), (306, 55), 95, (0, 3), Peat, false),
    row(Path, (-2955, 58965), (252, 80), 104, (0, 3), Peat, false),
    row(Path, (-3090, 59255), (140, 70), 137, (0, 3), Peat, false),
    row(Path, (-3270, 59680), (394, 66), 106, (0, 3), Peat, false),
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
