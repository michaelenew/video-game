//! **The Underfall, as its own map** -- the Lip, for now.
//!
//! The Underfall is not on the valley's map and does not touch it
//! (`docs/world/decisions/0001_where_the_underfall_lives.md`, option B): it is a
//! second [`Atlas`](crate::atlas::Atlas), composed from [`plan`] and chosen by
//! arena id through [`crate::atlas::of`]. A world is on it when its
//! [`World::arena`](crate::state::World) is one of [`ids`].
//!
//! **What is here is the Lip** (decision 0005, `docs/world/lip/balcony.md`):
//! one place, [`ARENA`], the block of rock the fighters start on, 45 m over
//! the plain, with its rail; and on the map round it, from [`layout`], the way
//! down (a landing, three ledges and the chimney that is the way back up),
//! the land of the basin and the lake, and the Shelf overhead. The rest of the
//! Underfall is the lead's to add: another [`ArenaId`] in [`ids`] / [`is`], a
//! [`Place`] in [`place`], a line in [`plan`], and [`START`] if it begins there.
//!
//! Nothing here is the valley's content: no valley box, seam or table is used,
//! and the valley's atlas, hash and versus stages are untouched.

use crate::arena::{Arena, ArenaId, Bounds, Mark, Material, Solid, Spawns};
use crate::atlas::{Plan, PlanPlace};
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::{Kind, Place};

pub mod layout;
pub mod rent;
pub mod signs;

use Material::{Grass, Rock, Stone};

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

/// The Lip: a block of the rim, 260 m wide and 95 m deep (`x -130..130`,
/// `z -70..25`), its top 45 m over the plain, its front a sheer face -- and a
/// wall round its other three sides, ten metres high, so nobody walks off the
/// sides or the back (the mountain stands behind it).
static SOLIDS: [Solid; 4] = [
    Solid::cm(
        [-13000, -1000, -7000],
        [13000, layout::LIP_Y * 100, 2500],
        Grass,
    ),
    Solid::cm(
        [-13000, layout::LIP_Y * 100, -7000],
        [-12800, layout::LIP_Y * 100 + 1000, 2500],
        Rock,
    ),
    Solid::cm(
        [12800, layout::LIP_Y * 100, -7000],
        [13000, layout::LIP_Y * 100 + 1000, 2500],
        Rock,
    ),
    Solid::cm(
        [-13000, layout::LIP_Y * 100, -7000],
        [13000, layout::LIP_Y * 100 + 1000, -6800],
        Rock,
    ),
];

/// **The Lip.** Fighters start at the edge of its face, a metre and a quarter from it (nine free metres to the landing),
/// looking out over the basin.
pub static ARENA: Arena = Arena {
    id: ArenaId::UNDERFALL,
    name: "Underfall",
    creature: None,
    bounds: Bounds::cm((-13000, 13000), (-7000, 2500)),
    floor: Stone,
    regions: &[],
    solids: &SOLIDS,
    spawns: Spawns {
        versus: [
            Mark::up_cm(-300, layout::LIP_Y * 100, 2380, (0, 12500)),
            Mark::up_cm(300, layout::LIP_Y * 100, 2380, (0, 12500)),
        ],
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

/// **The Underfall's plan**: the Lip at the map's origin, which keeps the
/// land (a reach: no floor of its own), and on the map round it the way down
/// and the basin ([`layout`]). No doors.
pub fn plan() -> Plan {
    let land = layout::land();
    let (extras, unseen) = layout::parts(&land);
    let mut plan = Plan {
        extras,
        // The lid's collision is not drawn as boxes: one mesh is drawn from
        // the rent's outline (`game::forms`), hung from the last of them.
        hidden: vec![unseen],
        void: Fx::from_int(-200),
        ..Plan::default()
    };
    plan.places.push(PlanPlace {
        arena: ArenaId::UNDERFALL,
        at: V3::ZERO,
        apron: Fx::ZERO,
        pad: false,
        band: None,
    });
    plan.land = Some(land);
    plan
}

/// **The herd's home**: the middle of the Lakestilts in the near shallows
/// (`layout::land`), in map metres. The bowl is knee deep (0.7 m) from `z` 100
/// out to the lake, 70 m across at this middle, so a herd that stands twenty
/// metres round it, its sentinel thirty back, is in the water and out of the
/// deep. 101 m from the Lip's rail and 45 m under it (24 degrees below the
/// level), so it is seen as animals and not specks from the balcony; the way
/// down ends 60 m short of it.
pub const HERD_HOME: (i32, i32) = (0, 125);

/// **Put the Lakestilts on the rim** (`docs/world/creatures/notes/lakestilts-underfall.md`):
/// the place's herds go to the Meadow (`crate::meadow`, decision 0007), the
/// middle tier held outside the snapshot, and a herd comes into the world as
/// a pack homed in the shallows, facing the way down, when a fighter comes
/// within the Oven's near line of it. Called as a world is built on the
/// Underfall (`World::arrive`), so every way in -- `--underfall`, a restart,
/// the play tool -- starts with the herds where they live.
///
/// The pack's own mind wades, drinks, watches and bolts once it is in the
/// world; the world's hunt machinery does not own it (no den, no monster), so
/// it is the rim's, not a hunt's. **Nothing is mustered here**: a world with no
/// Meadow driving it (`regions::Ledger`, which every driver keeps) has no
/// herd, which is [`stock_whole`] for a test of the herd itself.
pub fn stock(w: &mut crate::state::World) {
    w.meadow = crate::meadow::Link { on: true, fed: 0 };
}

/// **The first herd as a pack in the world**, the way `stock` put it before
/// the Meadow: for a test of the near tier on its own, with no Meadow.
pub fn stock_whole(w: &mut crate::state::World) {
    let species = crate::species::SpeciesId::LAKESTILTS;
    let (x, z) = HERD_HOME;
    let (x, z) = (Fx::from_int(x), Fx::from_int(z));
    let ground = w.terrain();
    // The shallows are under `y` 0: the floor is the first thing below it.
    let home = V3::new(x, ground.ground_under(V3::new(x, Fx::ZERO, z)), z);
    // Facing the Lip: back toward the way down, the sentinel to the lake.
    let facing = V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE.neg());
    w.pack = crate::pack::muster(species, home, facing, &mut w.critters);
    w.lore = crate::lore::Lore::of(species);
}
