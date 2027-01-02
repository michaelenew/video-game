//! **The hunters' camp under Harrowgate's wall**, as its own map
//! (`docs/world/first-hour/harrow/README.md`): one huge wall with a shut
//! gate, a camp at its foot, the training yard beside it (`arena::yard`,
//! where the challenge courses are run), a stream, and steep wooded ridges as
//! the edge. A second small [`Atlas`](crate::atlas::Atlas) beside the valley's
//! and the Underfall's, composed from [`plan`] and chosen by arena id through
//! [`crate::atlas::of`].
//!
//! **Metres in the yard's own frame**: x along the run, z to the runner's
//! right, y up; map coordinates and the yard's are the same, and tables are in
//! centimetres. Everything a person looks at is a table with a [`Kind`] on
//! each row, for the renderer to draw from: [`camp`], [`wall`], [`land`],
//! [`trees`] and the yard's `ROWS`. The collision is made from the same rows.

use crate::arena::{ArenaId, Material, Solid};
use crate::atlas::{Plan, PlanPlace};
use crate::fixed::Fx;
use crate::math::V3;
use crate::state::World;
use crate::valley::{Kind as PlaceKind, Place};

pub mod camp;
pub mod fence;
pub mod land;
pub mod proof;
pub mod span;
pub mod start;
pub mod trees;
pub mod wall;
pub mod way;

pub use wall::past_the_edge;

/// Is this arena on the camp's map? What [`crate::atlas::of`] decides by.
pub const fn is(id: ArenaId) -> bool {
    id.0 == ArenaId::YARD.0
}

/// The yard's place record: peaceful, with no seams, so it is on a map with
/// nowhere else to go.
pub static PLACE: Place = Place {
    arena: ArenaId::YARD,
    kind: PlaceKind::Reach,
    seams: &[],
    vents: &[],
};

/// **What a thing is**: what the renderer draws it as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    // The yard.
    Fence,
    Screen,
    Top,
    Post,
    Board,
    BoardPost,
    SittingLog,
    // The camp.
    Fire,
    FireStone,
    Log,
    Tent,
    Rack,
    Table,
    Crate,
    Barrel,
    Woodpile,
    Banner,
    // Before the gate.
    Forecourt,
    LowWall,
    Pier,
    // The city.
    Wall,
    Lintel,
    Doors,
    Batter,
    Buttress,
    Tower,
    RoundTower,
    BrokenTower,
    // The Span.
    Span,
    SpanSlab,
    SpanPier,
}

/// A box of a table: what it is, its two corners in centimetres, and what it
/// is made of.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub kind: Kind,
    pub min: [i32; 3],
    pub max: [i32; 3],
    pub material: Material,
}

impl Row {
    pub const fn cm(kind: Kind, min: [i32; 3], max: [i32; 3], material: Material) -> Row {
        Row {
            kind,
            min,
            max,
            material,
        }
    }

    pub const fn solid(&self) -> Solid {
        Solid::cm(self.min, self.max, self.material)
    }
}

/// **A marked spot**: map centimetres, the way somebody there faces in whole
/// degrees from +x toward +z, and how near counts as there, in centimetres.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub x: i32,
    pub z: i32,
    pub facing: i32,
    pub radius: i32,
}

/// **Arriving, the first time**: on the rise at the camp's east end, facing
/// west down over the camp, the yard and the wall (the owner, 2027-01-02:
/// "From the east over the ridge, looking down on the camp"). The through road
/// ([`land::EAST`]) begins here and runs west past everything to the bend.
/// `facing` is in degrees from +x toward +z: 180 is west.
pub const ARRIVAL: Spot = Spot {
    x: 8600,
    z: -1700,
    facing: 180,
    radius: 300,
};
/// **The road's bend**, where the hunt road leaves the camp road, facing west
/// down it: a defeat, a restart and a reload from a saved camp stand up here
/// so the camp is not walked again. (Until 2027-01-02 this was the arrival.)
pub const ROAD: Spot = Spot {
    x: -6200,
    z: 2400,
    facing: 180,
    radius: 300,
};
/// The teacher: behind the start, out of the runner's way, facing up the run.
/// South of the time board's foot (2027-01-02: from the through road the board
/// stood between the road and the captain at z -8.5, so he was seen only once
/// past it), in the middle of the yard's open mouth.
pub const TEACHER: Spot = Spot {
    x: -2750,
    z: -600,
    facing: 0,
    radius: 200,
};
/// **The captain stands 1.2 m west of the teacher's mark**, in the yard's open
/// mouth, 3 m south of the time board: a Recruit on the through road walks
/// straight up to him and sees him all the way (`tests/harrow.rs`), and the
/// mark's 2 m box holds him. (Only the drawing reads it: he is not a body.)
pub const CAPTAIN: Spot = Spot {
    x: -2870,
    z: -600,
    facing: 0,
    radius: 200,
};
/// By the camp's fire, facing it.
pub const BY_FIRE: Spot = Spot {
    x: -4600,
    z: 230,
    facing: -90,
    radius: 200,
};

/// **Nobody leaves over the ridges or gets on the city's wall**
/// ([`wall::past_the_edge`], [`crate::edge`]).
pub(crate) fn hold_the_edge(w: &mut World) {
    if !is(w.arena) {
        return;
    }
    crate::edge::hold(w, past_the_edge, |_, _| true);
}

/// **The camp's plan**: the yard at the map's origin, with its own level
/// floor, and round it the land and everything in the tables.
pub fn plan() -> Plan {
    let ground = land::land();
    let mut extras = Vec::new();
    // The fence's walls first: they are not drawn.
    fence::walls(&mut extras);
    let unseen = 0..extras.len();
    fence::put(&mut extras);
    wall::put(&mut extras);
    camp::put(&mut extras);
    span::put(&mut extras);
    trees::put(&mut extras, &ground);
    let mut plan = Plan {
        extras,
        hidden: vec![unseen],
        land: Some(ground),
        void: Fx::from_int(-200),
        ..Plan::default()
    };
    plan.places.push(PlanPlace {
        arena: ArenaId::YARD,
        at: V3::ZERO,
        apron: Fx::ZERO,
        pad: true,
        band: None,
    });
    plan
}
