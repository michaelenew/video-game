//! **The Underfall, as its own map** -- the engine's STUB.
//!
//! The Underfall is not on the valley's map and does not touch it
//! (`docs/world/decisions/0001_where_the_underfall_lives.md`, option B): it is a
//! second [`Atlas`](crate::atlas::Atlas), composed from [`plan`] and chosen by
//! arena id through [`crate::atlas::of`]. A world is on it when its
//! [`World::arena`](crate::state::World) is one of [`ids`].
//!
//! **What is here is a placeholder, for the Underfall's lead to replace.** One
//! flat place, 120 m by 80 m, a lip along its east edge and four boxes. It
//! exists so the routing, `--underfall`, the stream and `camcheck` have
//! something to load and walk on. To replace it:
//!
//! 1. Write the real places as `arena::Arena` tables (or reuse this module's
//!    [`ARENA`] as the first of them) and give each an [`ArenaId`] in
//!    [`ids`] / [`is`], with a [`Place`] in [`place`] -- [`crate::valley::place`]
//!    reads that, so the world knows it is on a map.
//! 2. Make [`plan`] return the Underfall's whole `Plan`: places, its `Land`,
//!    doors and extras. Nothing else in the engine names the stub.
//! 3. Set [`START`] to where `--underfall` begins.
//!
//! Nothing here is the valley's content: no valley box, seam or table is used,
//! and the valley's atlas, hash and versus stages are untouched.

use crate::arena::{Arena, ArenaId, Bounds, Mark, Material, Solid, Spawns};
use crate::atlas::{Plan, PlanPlace};
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::land::{Land, Pad};
use crate::valley::{Kind, Place};

use Material::{Rock, Stone};

/// Where `--underfall` starts: the stub's only place.
pub const START: ArenaId = ArenaId::UNDERFALL;

/// Every arena id that is on the Underfall's map rather than the valley's.
pub const fn ids() -> &'static [ArenaId] {
    &[ArenaId::UNDERFALL]
}

/// Is this arena on the Underfall's map? What [`crate::atlas::of`] decides by.
pub const fn is(id: ArenaId) -> bool {
    id.0 == ArenaId::UNDERFALL.0
}

/// The stub's solids: a lip along the east edge, a step up onto it, and three
/// boxes to stand on and walk round.
static SOLIDS: [Solid; 5] = [
    // The lip: a ledge two metres up along the whole east edge.
    Solid::cm([4400, 0, -4000], [6000, 200, 4000], Rock),
    // A step to it, one metre up.
    Solid::cm([3600, 0, -400], [4400, 100, 400], Stone),
    // Three boxes on the floor.
    Solid::cm([-2000, 0, -1500], [-1000, 150, -500], Stone),
    Solid::cm([-3000, 0, 1000], [-2000, 300, 2000], Rock),
    Solid::cm([500, 0, 1800], [1500, 100, 2800], Stone),
];

/// **The stub place.** A flat floor with walls round it, a lip and boxes.
pub static ARENA: Arena = Arena {
    id: ArenaId::UNDERFALL,
    name: "Underfall",
    creature: None,
    bounds: Bounds::cm((-6000, 6000), (-4000, 4000)),
    floor: Stone,
    regions: &[],
    solids: &SOLIDS,
    spawns: Spawns {
        versus: [Mark::cm(-4000, -200, (0, 0)), Mark::cm(-4000, 200, (0, 0))],
        hunt: None,
    },
    sites: &[],
    rim: None,
};

/// The stub's place record: a reach (peaceful, nobody fights) with no seams,
/// so it is on a map with nowhere to go.
pub static PLACE: Place = Place {
    arena: ArenaId::UNDERFALL,
    kind: Kind::Reach,
    seams: &[],
    vents: &[],
};

/// The Underfall's place record for an arena id, if it is one of its own.
pub fn place(id: ArenaId) -> Option<&'static Place> {
    is(id).then_some(&PLACE)
}

/// **The Underfall's plan**: one place at the map's origin, on a pad of its
/// own with level ground round it, and no doors.
pub fn plan() -> Plan {
    let mut plan = Plan {
        void: Fx::from_int(-200),
        ..Plan::default()
    };
    plan.places.push(PlanPlace {
        arena: ArenaId::UNDERFALL,
        at: V3::ZERO,
        apron: Fx::ZERO,
        pad: true,
        band: None,
    });
    // The land is what the renderer streams and draws: one pad, the place's
    // own floor with level ground round it, as the town's.
    let apron = crate::arena::cm(2000);
    let b = ARENA.bounds;
    plan.land = Some(Land::new(
        &[],
        vec![Pad {
            lo: (b.lo_x.sub(apron), b.lo_z.sub(apron)),
            hi: (b.hi_x.add(apron), b.hi_z.add(apron)),
            y: Fx::ZERO,
            rim: None,
            door: (Fx::ZERO, Fx::ZERO),
            ledge: false,
        }],
    ));
    plan
}
