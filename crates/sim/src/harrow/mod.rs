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
pub mod trees;
pub mod wall;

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
    /// None stands now; the drawing still names it.
    FallenBlock,
    // The city.
    Wall,
    Lintel,
    Doors,
    Batter,
    Buttress,
    Tower,
    RoundTower,
    BrokenTower,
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

/// Arriving: on the road where it turns straight at the doors, facing them.
pub const ARRIVAL: Spot = Spot {
    x: -6200,
    z: 2400,
    facing: -90,
    radius: 300,
};
/// The teacher: behind the start, out of the runner's way, facing up the run.
pub const TEACHER: Spot = Spot {
    x: -2750,
    z: -850,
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
