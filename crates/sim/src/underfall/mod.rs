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

pub mod bowl;
pub mod cart_trail;
pub mod columns;
pub mod course;
pub mod cover;
pub mod crag;
pub mod crossing;
pub mod crystals;
pub mod debris;
pub mod geology;
pub mod growth;
pub mod layout;
pub mod ledge;
pub mod lip;
pub mod lures;
pub mod orders;
pub mod perch;
pub mod rent;
pub mod roof;
pub mod root;
pub mod scramble;
pub mod seam;
pub mod signs;
pub mod spray;
pub mod step_up;
pub mod stops;
pub mod summit;
pub mod trail;
pub mod wreck;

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
///
/// **This table holds the back of it**, to `z` [`lip::BACK_Z`] (the whole
/// height, the carrier the renderer draws the whole Lip from); from there to
/// the face the block and the broken edge of its top tier are
/// [`lip::pieces`], in `layout::extras`, tiled to [`lip::EDGE`].
static SOLIDS: [Solid; 4] = [
    Solid::cm(
        [-13000, -1000, -7000],
        [13000, layout::LIP_Y * 100, lip::BACK_Z * 100],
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

/// **The Lip.** Fighters start on the spur at the edge of its face ([`lip::SPAWN_X`]), a metre and a quarter from it (nine free metres to the landing),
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
        versus: if bowl::BOWL_ALONE {
            // The climb-out, facing west.
            [
                Mark::up_cm(-2400, bowl::DATUM, 57400, (-30000, 57400)),
                Mark::up_cm(-2400, bowl::DATUM, 57600, (-30000, 57600)),
            ]
        } else {
            [
                Mark::up_cm(lip::SPAWN_X[0] * 100, layout::LIP_Y * 100, 2380, (0, 12500)),
                Mark::up_cm(lip::SPAWN_X[1] * 100, layout::LIP_Y * 100, 2380, (0, 12500)),
            ]
        },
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
    if bowl::BOWL_ALONE {
        return bowl::alone();
    }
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
    wreck::put(&mut plan, &land);
    debris::put(&mut plan);
    spray::put(&mut plan);
    course::put(&mut plan);
    columns::put(&mut plan);
    stops::put(&mut plan);
    crossing::put(&mut plan, &land);
    cart_trail::put(&mut plan, &land);
    roof::put(&mut plan);
    summit::put(&mut plan);
    perch::put(&mut plan);
    crate::shelf::put(&mut plan);
    scramble::put(&mut plan, &land);
    root::put(&mut plan);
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

/// **The Brackenmaw's den**, as an offset from [`HERD_HOME`] in map metres:
/// at the back of the fern edge, on the dry bank above the shore (the bank
/// is 1.1 m up from `z` 318 back; it runs down into the shallows by 328, which
/// the herd wades, `z` 332-372), 44 m along the shore from the herd's middle
/// line and 40 m behind it, clear of the outcrops and reeds
/// ([`layout::shore`]). It is an offset so that moving the herd moves the
/// hunter with it.
pub const DEN: (i32, i32) = (-44, -40);

/// **Its loop along the fern edge**, offsets from [`HERD_HOME`], walked in
/// order from the den and back to it: the dry bank behind the outcrops,
/// east along the shore and home again by the same line.
pub const LOOP: [(i32, i32); 5] = [(-30, -36), (-10, -35), (10, -35), (30, -36), (12, -35)];

/// **The way home**, offsets from [`HERD_HOME`] like [`LOOP`] and [`DEN`], in
/// the order it is walked and ending at the den: what a hurt hunter takes back
/// from the fight (`species::brackenmaw`, `home`). From the shallows off the
/// herd's western rim, up the shore to where the bank begins (the reed beds
/// shut the shore east of it), along the dry bank and into the den; every leg
/// is open ground for a body its size and for a fighter on foot
/// (`tests/thread.rs` walks both).
pub const WAY_HOME: [(i32, i32); 5] = [(-16, -7), (-30, -13), (-38, -22), (-42, -31), DEN];

/// The lake's surface over the plain, in metres: the hunter in the shallows
/// is under it to the knee (`layout::land`).
pub const SURFACE: i32 = 0;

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
    // **The dozen sleep at their homes** (`crate::breed::homes`), and wake
    // as a fighter comes. Their bodies are built now, not in a frame.
    w.bred.on = true;
    crate::breed::world::warm();
    // The hunter is one body, in the world from the start: its loop and its
    // den are the shore's whether or not a fighter is near the herds.
    brackenmaw(w);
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
    brackenmaw(w);
}

/// **Put the Brackenmaw in its den**, asleep to the world: it is on its loop
/// until a fighter comes near or a blow lands
/// ([`crate::species::brackenmaw::frame`]). The slot after the herd's: the
/// herd is a pack, not a body, so the first slot is free.
fn brackenmaw(w: &mut crate::state::World) {
    let species = crate::species::SpeciesId::BRACKENMAW;
    let (hx, hz) = HERD_HOME;
    let (x, z) = (Fx::from_int(hx + DEN.0), Fx::from_int(hz + DEN.1));
    let mut m = crate::monster::Monster::new(species);
    // **The first take is under way as the place begins**
    // (`Knob::FirstOut`): the hunter stands that far from the herd's home on
    // the line to its den, so it is already creeping at the herd when a
    // fighter comes down the way. Later takes begin from the loop as ever.
    let out = Fx::from_raw(
        species
            .get()
            .own_raw(crate::species::brackenmaw::Knob::FirstOut as usize),
    );
    let (x, z) = if out.raw() > 0 {
        let dir = V3::new(Fx::from_int(DEN.0), Fx::ZERO, Fx::from_int(DEN.1)).normalized();
        (
            Fx::from_int(hx).add(dir.x.mul(out)),
            Fx::from_int(hz).add(dir.z.mul(out)),
        )
    } else {
        (x, z)
    };
    let ground = w.terrain();
    m.pos = V3::new(x, ground.ground_under(V3::new(x, Fx::ZERO, z)), z);
    // Facing the first of its loop.
    let (lx, lz) = LOOP[0];
    m.yaw = crate::math::atan2_turns(Fx::from_int(hz + lz).sub(z), Fx::from_int(hx + lx).sub(x));
    m.brain.seen = m.pos;
    if let Some(slot) = species
        .get()
        .break_slot(crate::family::hound::p::FOREFOOT_L)
    {
        m.breaks[slot] = 0;
    }
    crate::species::brackenmaw::arm(&mut m);
    w.monsters[0] = Some(m);
}
