//! **The valley** (`docs/design/valley.md`): a world to walk through, made
//! of arenas.
//!
//! One long climb from Hearth's gate to the far end, **one map**
//! (`crate::atlas`, laid out by [`layout`]), with the creatures' own arenas
//! as rooms off it. Every place is an arena, as it always was; what this
//! module adds is how they join, and [`open`] is how the world walks across
//! them.
//!
//! - **A seam** is a box at the edge of a place -- a notch in a wall, a gate,
//!   the mouth of a passage -- that leads to a seam of another place. Seams
//!   come in pairs: this one's `to` and `at` name the seam on the other side,
//!   and that one's name this. On the map a pair is a doorway you walk
//!   through; the world moves into the next place's coordinates as you do.
//! - **A waystone** gates a seam that leads on: it is lit when enough of a
//!   tier's creatures have been beaten, counted from the journey, and an unlit
//!   one's doorway is a wall. Going back down is never gated.
//! - **A cairn** is a top that is a checkpoint: a fighter who touches one is
//!   rested there (health back), and one who dies anywhere in a reach is stood
//!   on the last cairn they touched, or where they came in. A fall costs
//!   what the fall rule says; it never ends anything.
//! - **Peace**: in the town and the reaches the two cannot hurt each other.
//!   The Ring is the one place for that, and plays as versus does.
//! - **A room** is a creature's own arena, and walking into it starts the
//!   hunt. Win it and the place goes quiet: walk out the way you came. Lose it
//!   and you wake outside, at the seam you went in by. Leave it and its
//!   creature follows you, until it gives up and goes home ([`roam`]).
//!
//! The journey -- [`Journey`] -- is a few bytes of the snapshot: whether the
//! world is the valley at all, which creatures have been beaten (from fights
//! won on the way, and from each player's trophies, sent on the wire as
//! [`crate::input::Destination::Credit`] so both peers agree), which seam you
//! came in by, and each fighter's last cairn. Outside the valley it is all
//! zero and not hashed, so every fight that is not in it hashes as it did.

use crate::arena::{ArenaId, Mark, Solid};
use crate::fixed::Fx;
use crate::math::V3;
use crate::species::SpeciesId;
use crate::state::MAX_PLAYERS;

pub mod dragon;
pub mod land;
pub mod layout;
pub mod open;
pub mod ranges;
pub mod roam;
pub mod sight;
pub mod trees;

/// A box of the world a body's feet can be in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zone {
    pub min: V3,
    pub max: V3,
}

impl Zone {
    /// From centimetres: two opposite corners.
    pub const fn cm(min: [i32; 3], max: [i32; 3]) -> Zone {
        let s = Solid::cm(min, max, crate::arena::Material::Ground);
        Zone {
            min: s.min,
            max: s.max,
        }
    }

    /// Are these feet in it?
    pub fn holds(&self, feet: V3) -> bool {
        feet.x.raw() >= self.min.x.raw()
            && feet.x.raw() <= self.max.x.raw()
            && feet.z.raw() >= self.min.z.raw()
            && feet.z.raw() <= self.max.z.raw()
            && feet.y.raw() >= self.min.y.raw()
            && feet.y.raw() <= self.max.y.raw()
    }

    /// The middle of its floor plane, at its bottom.
    pub fn middle(&self) -> V3 {
        V3::new(
            crate::math::midpoint(self.min.x, self.max.x),
            self.min.y,
            crate::math::midpoint(self.min.z, self.max.z),
        )
    }
}

/// What lets a seam fire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    Open,
    /// A waystone: lit once `need` of these creatures have been beaten.
    Waystone {
        need: u8,
        of: &'static [SpeciesId],
        /// What the HUD calls the tier.
        tier: &'static str,
    },
}

impl Gate {
    /// How many of its creatures have been beaten.
    pub fn count(&self, beaten: u32) -> u8 {
        match self {
            Gate::Open => 0,
            Gate::Waystone { of, .. } => of
                .iter()
                .filter(|s| beaten & (1 << s.0.min(31)) != 0)
                .count() as u8,
        }
    }

    pub fn lit(&self, beaten: u32) -> bool {
        match self {
            Gate::Open => true,
            Gate::Waystone { need, .. } => self.count(beaten) >= *need,
        }
    }
}

/// **The tiers** (`docs/design/world.md` §3), as the waystones read them.
pub mod tier {
    use super::Gate;
    use crate::species::SpeciesId as S;

    /// The Commons: the herd, the den. One of two opens the Shelves.
    pub const ONE: Gate = Gate::Waystone {
        need: 1,
        of: &[S::HORNBACK, S::GNAWERS],
        tier: "the Commons",
    };
    /// The lowlands: the Pan, the Mire. One of two opens the Pinewood.
    pub const TWO: Gate = Gate::Waystone {
        need: 1,
        of: &[S::SANDMAW, S::MIREBACK],
        tier: "the lowlands",
    };
    /// The heights and the woods. Two of three opens the Saddle.
    pub const THREE: Gate = Gate::Waystone {
        need: 2,
        of: &[S::RIDGEBACK, S::PAIR, S::BROODMOTHER],
        tier: "the heights and the woods",
    };
    /// The edges: the Cliffs, the Ashwood. One of two opens the Shrine.
    pub const FOUR: Gate = Gate::Waystone {
        need: 1,
        of: &[S::GALEWING, S::VEILSTALKER],
        tier: "the edges",
    };
    /// The Shrine's: the Mantis opens the Long Valley, where the
    /// Siegeshell walks.
    pub const FIVE: Gate = Gate::Waystone {
        need: 1,
        of: &[S::MANTIS],
        tier: "the Shrine",
    };
}

/// One way out of a place.
#[derive(Clone, Copy, Debug)]
pub struct Seam {
    /// Where your feet have to be.
    pub zone: Zone,
    /// The place it leads to...
    pub to: ArenaId,
    /// ...and which of that place's seams you come out of.
    pub at: u8,
    /// Where the two of you stand when you come *in* through this seam,
    /// facing into the place.
    pub marks: [Mark; 2],
    pub gate: Gate,
    /// The solid that is its waystone, if it has one: drawn lit or dark.
    pub waystone: Option<u8>,
    /// What the HUD says it leads to.
    pub says: &'static str,
}

/// A cylinder of rising air: anybody in the air inside it is carried up, to
/// its top. What courses.md §4 called an updraft vent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vent {
    pub at: (Fx, Fx),
    pub radius: Fx,
    /// The height it lets go at.
    pub top: Fx,
    /// The height it starts at (2026-10-22): a column over a ledge rises from
    /// the ledge, not from the floor under it. The floor's for one from the
    /// ground.
    pub from: Fx,
}

impl Vent {
    /// From centimetres: a column from the floor.
    pub const fn cm(x: i32, z: i32, radius: i32, top: i32) -> Vent {
        Vent {
            at: (Fx::ratio(x, 100), Fx::ratio(z, 100)),
            radius: Fx::ratio(radius, 100),
            top: Fx::ratio(top, 100),
            from: Fx::from_raw(i32::MIN),
        }
    }

    /// Is a body at `p` in its column, between its foot and its top?
    pub fn carries(&self, p: V3) -> bool {
        let dx = p.x.sub(self.at.0);
        let dz = p.z.sub(self.at.1);
        if dx.abs().raw() > self.radius.raw() || dz.abs().raw() > self.radius.raw() {
            return false;
        }
        dx.mul(dx).add(dz.mul(dz)).raw() <= self.radius.mul(self.radius).raw()
            && p.y.raw() < self.top.raw()
            && p.y.raw() >= self.from.raw()
    }
}

/// What kind of place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Hearth: nobody fights.
    Town,
    /// The one place in the valley where the two of you may fight each other:
    /// versus, round by round.
    Ring,
    /// A stretch of the climb: nobody fights, and a death is a cairn.
    Reach,
    /// A creature's arena: walking in starts its hunt.
    Room(SpeciesId),
    /// **A tutorial hall** (`crate::tutorial`): nobody fights but the hall's
    /// dummy, and nobody is knocked out. Reached by a trip, alone.
    Hall,
}

/// The tutorial halls, as places of the valley, in `tutorial::ALL`'s order.
static HALLS: [Place; crate::tutorial::ALL.len()] = {
    let mut out = [const {
        Place {
            arena: ArenaId(0),
            kind: Kind::Hall,
            seams: &[],
            vents: &[],
        }
    }; crate::tutorial::ALL.len()];
    let mut k = 0;
    while k < out.len() {
        out[k].arena = crate::tutorial::ALL[k].arena;
        k += 1;
    }
    out
};

/// One place of the valley.
#[derive(Debug)]
pub struct Place {
    pub arena: ArenaId,
    pub kind: Kind,
    pub seams: &'static [Seam],
    pub vents: &'static [Vent],
}

impl Place {
    pub fn seam(&self, i: u8) -> Option<&'static Seam> {
        self.seams.get(i as usize)
    }

    /// **Its cairns**: every solid whose top is snow, by index -- the same
    /// reading the jump courses give snow, where it is a checkpoint. Only a
    /// reach's or the town's count; a room's snow is a creature's floor.
    pub fn cairns(&self) -> impl Iterator<Item = (usize, &'static Solid)> {
        let counts = matches!(self.kind, Kind::Reach | Kind::Town);
        self.arena
            .get()
            .solids()
            .iter()
            .enumerate()
            .filter(move |(_, s)| counts && s.material == crate::arena::Material::Snow)
    }

    /// Is the world peaceful here: the town, a reach -- anywhere but the Ring
    /// and a room with its creature still in it.
    pub fn peaceful(&self) -> bool {
        !matches!(self.kind, Kind::Ring)
    }
}

/// Are these feet on this top: over it, and no higher above it than three
/// bodies -- a hop on the spot is still on a cairn.
pub fn on_top(s: &Solid, feet: V3) -> bool {
    let body = crate::tuning::body_height();
    s.over(feet.x, feet.z, Fx::ZERO)
        && feet.y.raw() >= s.max.y.sub(crate::arena::SKIN).raw()
        && feet.y.raw() <= s.max.y.add(body).add(body).add(body).raw()
}

/// Where the valley starts: Hearth's square.
pub const START: ArenaId = ArenaId::HEARTH;

/// The place an arena is, if it is one.
pub fn place(id: ArenaId) -> Option<&'static Place> {
    use crate::arena;
    if let Some(p) = crate::underfall::place(id) {
        return Some(p);
    }
    if crate::harrow::is(id) {
        return Some(&crate::harrow::PLACE);
    }
    Some(match id {
        ArenaId::HEARTH => &arena::hearth::PLACE,
        ArenaId::RING => &arena::ring::PLACE,
        ArenaId::MOUTH => &arena::mouth::PLACE,
        ArenaId::BANK => &arena::bank::PLACE,
        ArenaId::SHELVES => &arena::shelves::PLACE,
        ArenaId::PINEWOOD => &arena::pinewood::PLACE,
        ArenaId::SADDLE => &arena::saddle::PLACE,
        ArenaId::WOOD => &arena::wood::PLACE,
        ArenaId::SPIRE => &arena::spire::PLACE,
        ArenaId::DEEP => &arena::deep::PLACE,
        ArenaId::HIGH_PLANE => &arena::heights::PLANE_PLACE,
        ArenaId::SKY_ROAD => &arena::heights::SKY_ROAD_PLACE,
        ArenaId::MIREBACK => &rooms::MIRE,
        ArenaId::SANDMAW => &rooms::PAN,
        ArenaId::BROODMOTHER => &rooms::HOLLOWS,
        ArenaId::GALEWING => &rooms::CLIFFS,
        ArenaId::VEILSTALKER => &rooms::ASHWOOD,
        ArenaId::MANTIS => &rooms::SHRINE,
        ArenaId::SIEGESHELL => &rooms::LONG_VALLEY,
        id if crate::tutorial::of(id).is_some() => {
            &HALLS[crate::tutorial::ALL.iter().position(|t| t.arena == id)?]
        }
        id => &ranges::PLACES[ranges::index(id)?],
    })
}

/// Every place of the valley, in id order. The Underfall's are on a map of
/// their own ([`crate::underfall`]) and not here.
pub fn all() -> impl Iterator<Item = &'static Place> {
    (0..crate::arena::COUNT as u8)
        .filter(|&i| !crate::underfall::is(ArenaId(i)) && !crate::harrow::is(ArenaId(i)))
        .filter_map(|i| place(ArenaId(i)))
}

/// The vents an arena has, for the movement that reads them -- whether or
/// not the world is the valley, since they are part of the ground.
///
/// A versus stage is not a place of the valley, and keeps its own
/// (`crate::versus::Stage::vents`).
pub fn vents(id: ArenaId) -> &'static [Vent] {
    place(id).map_or_else(|| crate::versus::vents(id), |p| p.vents)
}

/// **Is a body in an updraft's column**, on whatever ground it is.
pub fn vent_on(ground: &crate::arena::Terrain, feet: V3) -> bool {
    vent_middle(ground, feet).is_some()
}

/// **The column a body is in**: its middle, in the world's own coordinates,
/// and its radius -- `(x, z, radius)` -- or `None` outside every updraft.
/// What draws a body in a column toward its axis (`state::ride_the_air`).
pub fn vent_middle(ground: &crate::arena::Terrain, feet: V3) -> Option<(Fx, Fx, Fx)> {
    match ground.atlas() {
        None => vent_at(ground.id, feet).map(|v| (v.at.0, v.at.1, v.radius)),
        Some(a) => {
            let origin = ground.origin();
            let m = feet.add(origin);
            if let Some(v) = a.vents.iter().find(|v| v.carries(m)) {
                return Some((v.at.0.sub(origin.x), v.at.1.sub(origin.z), v.radius));
            }
            let p = a.place_at(m.x, m.z)?;
            let v = vent_at(p.arena, p.from_map(m))?;
            let mid = p.to_map(V3::new(v.at.0, Fx::ZERO, v.at.1)).sub(origin);
            Some((mid.x, mid.z, v.radius))
        }
    }
}

/// **Is a body in a waterfall's falling water**, on whatever ground it is:
/// a jump course's own (`arena::waterfall`), or on the valley's map the
/// place's under it.
pub fn sheet_on(ground: &crate::arena::Terrain, feet: V3) -> bool {
    use crate::arena::waterfall::sheet_at;
    match ground.atlas() {
        None => sheet_at(ground.id, feet),
        Some(a) => {
            let m = feet.add(ground.origin());
            a.place_at(m.x, m.z)
                .is_some_and(|p| sheet_at(p.arena, p.from_map(m)))
        }
    }
}

/// **The cairn under these feet**, on the map: a snow top of a reach, a
/// range or the town, by its index among the map's boxes. A room's snow is
/// a creature's floor, not a cairn.
pub fn cairn_at(atlas: &crate::atlas::Atlas, feet: V3) -> Option<usize> {
    atlas
        .near((feet.x, feet.z), (feet.x, feet.z))
        .map(|i| i as usize)
        .find(|&i| {
            let s = &atlas.solids[i];
            let src = atlas.sources[i];
            // A place's own snow, or one the land's layout made (a crag's
            // top), where the place it stands in is a reach or the town.
            let owner = if src.place == crate::atlas::EXTRA {
                atlas.place_at(feet.x, feet.z)
            } else {
                atlas.places.get(src.place as usize)
            };
            // A range is open land, and a herd's territory takes in the road
            // and the crags beside it (2026-10-22): a cairn there counts.
            let counts = owner.is_some_and(|p| {
                ranges::of(p.arena).is_some()
                    || place(p.arena).is_some_and(|p| matches!(p.kind, Kind::Reach | Kind::Town))
            });
            counts && s.material == crate::arena::Material::Snow && on_top(s, feet)
        })
}

/// **Every cairn on the map**, by its index among the map's boxes, ascending:
/// each snow top that [`cairn_at`] says is a cairn when stood on. What fast
/// travel names a cairn by (`Destination::Cairn`, its place in this), and
/// so the same on every machine with the same map. Worked out once, the
/// first time it is asked, like the map itself.
pub fn cairns() -> &'static [u32] {
    static CAIRNS: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();
    crate::lazy::table(&CAIRNS, || {
        let atlas = crate::atlas::valley();
        (0..atlas.solids.len())
            .filter(|&i| {
                let s = &atlas.solids[i];
                s.material == crate::arena::Material::Snow && cairn_at(atlas, top_of(s)) == Some(i)
            })
            .map(|i| i as u32)
            .collect()
    })
}

/// The middle of a box's top, where a body stands on it.
pub fn top_of(s: &Solid) -> V3 {
    V3::new(
        crate::math::midpoint(s.min.x, s.max.x),
        s.max.y,
        crate::math::midpoint(s.min.z, s.max.z),
    )
}

/// The vent carrying a body, if any.
pub fn vent_at(id: ArenaId, feet: V3) -> Option<&'static Vent> {
    vents(id).iter().find(|v| v.carries(feet))
}

/// **A crag**: a pillar of rock standing on the land, with ledges up one face
/// a jump apart, and a cairn on its top. The climbs the
/// valley used to be made of, kept as something to climb off the path: a
/// view, a checkpoint, and a jump every class makes (`tests/valley.rs`).
///
/// Its boxes stand on whatever the land is under it, so they are made where
/// the land is (`layout`); what is here is where it is and how tall.
#[derive(Clone, Copy, Debug)]
pub struct Crag {
    /// Its middle on the map, in centimetres.
    pub x: i32,
    pub z: i32,
    /// Ledges up its west face: the pillar is a ledge's rise taller than the
    /// last of them.
    pub ledges: u8,
}

impl Crag {
    /// Half the pillar's side, in centimetres.
    pub const HALF: i32 = 400;
    /// How far each ledge is above the last, in centimetres: past the
    /// Bulwark's landing, inside its catch (2026-10-16, from 2.2 m when a
    /// ledge did not catch) -- the plainest jump hangs from each and climbs.
    pub const RISE: i32 = 360;
    /// How far apart the two halves of the face its ledges zig-zag on are.
    pub const ACROSS: i32 = 150;
    /// How far a ledge stands out from the face.
    pub const OUT: i32 = 160;
}

/// "No seam" and "no cairn", in the journey's bytes.
pub const NONE: u8 = 0;

/// **The journey**: what the valley keeps as you walk it. A few bytes of the
/// snapshot; all zero, and not hashed, outside the valley.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Journey {
    /// The world is the valley.
    pub on: bool,
    /// The creatures beaten, by species id: a bit each.
    pub beaten: u32,
    /// The seam of this place you came in by, plus one; [`NONE`] for the
    /// place's own start.
    pub came: u8,
    /// Each fighter's last cairn, plus one: a box of the valley's map, by
    /// its index there (`crate::atlas`).
    pub cairn: [u16; MAX_PLAYERS],
    /// **When each range was last beaten**, a frame of the world (zero:
    /// never): it rests for `tuning::range_rest` after (`ranges`).
    pub rested: [u32; ranges::COUNT],
    /// The live range's creature has been roused -- hurt, or come too close
    /// to -- and its temperament no longer holds it.
    pub roused: bool,
    /// The live range's creatures' health, all of it, last frame: what
    /// noticing a hurt reads. Zero before the first frame of a hunt.
    pub stock: i32,
    /// What every seat carries, and its morph (`crate::keep`).
    pub keep: crate::keep::Keep,
    /// **The live hunt's home** (`valley::roam`): the room or range it began
    /// in, which the world may have left since -- a creature after its egg
    /// follows the carrier across the map. `None` with no hunt.
    pub den: Option<ArenaId>,
    /// Frames its creature has been far from home with nobody carrying its
    /// egg: what giving up counts.
    pub away: u16,
    /// It has given up and is walking home.
    pub homing: bool,
    /// A hunt ended away from home, in somebody else's room or range: that
    /// one wakes on the next frame, as if it had just been walked into.
    pub wake: bool,
}

impl Journey {
    /// Has this creature been beaten on the way, or credited from a trophy?
    pub fn has_beaten(&self, s: SpeciesId) -> bool {
        self.beaten & (1 << s.0.min(31)) != 0
    }

    pub fn credit(&mut self, s: SpeciesId) {
        self.beaten |= 1 << s.0.min(31);
    }
}

/// The creatures' rooms: each one's arena as it is, with one seam out of it
/// where the hunters stand when it starts -- the way you came in.
pub mod rooms {
    use super::{Kind, Place, Seam, Zone};
    use crate::arena::{ArenaId, Mark};
    use crate::species::SpeciesId;

    const fn out(zone: Zone, to: ArenaId, at: u8, marks: [Mark; 2], says: &'static str) -> Seam {
        Seam {
            zone,
            to,
            at,
            marks,
            gate: super::Gate::Open,
            waystone: None,
            says,
        }
    }

    const fn room(arena: ArenaId, species: SpeciesId, seams: &'static [Seam]) -> Place {
        Place {
            arena,
            kind: Kind::Room(species),
            seams,
            vents: &[],
        }
    }

    pub static MIRE: Place = room(
        ArenaId::MIREBACK,
        SpeciesId::MIREBACK,
        &[out(
            Zone::cm([-1700, -100, -400], [-1100, 600, 400]),
            ArenaId::SHELVES,
            1,
            [
                Mark::cm(-1200, -200, (0, -200)),
                Mark::cm(-1200, 200, (0, 200)),
            ],
            "the Shelves",
        )],
    );

    pub static PAN: Place = room(
        ArenaId::SANDMAW,
        SpeciesId::SANDMAW,
        &[out(
            Zone::cm([-1750, -100, -400], [-1200, 600, 400]),
            ArenaId::SHELVES,
            2,
            [
                Mark::cm(-1300, -200, (0, -200)),
                Mark::cm(-1300, 200, (0, 200)),
            ],
            "the Shelves",
        )],
    );

    pub static HOLLOWS: Place = room(
        ArenaId::BROODMOTHER,
        SpeciesId::BROODMOTHER,
        &[out(
            Zone::cm([-1450, -100, -400], [-1050, 600, 400]),
            ArenaId::PINEWOOD,
            1,
            [
                Mark::cm(-1150, -200, (0, -200)),
                Mark::cm(-1150, 200, (0, 200)),
            ],
            "the Pinewood",
        )],
    );

    /// The Cliffs: the hunters start on the plateau, twelve metres up.
    pub static CLIFFS: Place = room(
        ArenaId::GALEWING,
        SpeciesId::GALEWING,
        &[out(
            Zone::cm([-400, 1100, -1950], [400, 1800, -1350]),
            ArenaId::SADDLE,
            1,
            [
                Mark::cm(-150, -1500, (0, 900)),
                Mark::cm(150, -1500, (0, 900)),
            ],
            "the Saddle",
        )],
    );

    pub static ASHWOOD: Place = room(
        ArenaId::VEILSTALKER,
        SpeciesId::VEILSTALKER,
        &[out(
            Zone::cm([-1640, -100, -400], [-1100, 600, 400]),
            ArenaId::SADDLE,
            2,
            [
                Mark::cm(-1200, -150, (0, -150)),
                Mark::cm(-1200, 150, (0, 150)),
            ],
            "the Saddle",
        )],
    );

    pub static SHRINE: Place = room(
        ArenaId::MANTIS,
        SpeciesId::MANTIS,
        &[out(
            Zone::cm([-1600, -100, -400], [-1000, 600, 400]),
            ArenaId::SADDLE,
            3,
            [
                Mark::cm(-1100, -150, (0, -150)),
                Mark::cm(-1100, 150, (0, 150)),
            ],
            "the Saddle",
        )],
    );

    /// The Long Valley runs west from Hearth's wall, through the west gate
    /// under the fifth waystone. The Siegeshell walks it toward the town.
    /// (It ran back from the Saddle too while the valley was rooms joined by
    /// teleports; on one map the climb runs east and this runs west, and
    /// they cannot meet.)
    pub static LONG_VALLEY: Place = room(
        ArenaId::SIEGESHELL,
        SpeciesId::SIEGESHELL,
        &[out(
            Zone::cm([13700, -100, -300], [14300, 600, 300]),
            ArenaId::HEARTH,
            2,
            [
                Mark::cm(13400, -200, (0, -200)),
                Mark::cm(13400, 200, (0, 200)),
            ],
            "Hearth",
        )],
    );
}
