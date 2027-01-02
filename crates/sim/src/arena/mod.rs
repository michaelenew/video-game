//! Arenas, as data: where a fight happens and what it collides against.
//!
//! An [`Arena`] is a table, the way a [`crate::species::Species`] is: its
//! bounds, its solids (axis-aligned boxes, standable on top, any height,
//! hanging from a roof included), what its floor is made of where, and where
//! everybody stands when the fight starts. The world holds one byte of it, an
//! [`ArenaId`], in the snapshot -- so which arena is loaded changes on the same
//! frame for both peers and rolls back with everything else -- and reads the
//! rest through [`ArenaId::get`].
//!
//! The collision is not a general physics engine, and deliberately so:
//! capsule-versus-box and capsule-versus-capsule is all an arena fighter needs,
//! and writing it here is far less work than establishing cross-platform
//! determinism in someone else's solver.
//!
//! ## Why the registry has a line for every creature already
//!
//! Each creature after the Ridgeback fights in an arena of its own, and they
//! are built two at a time on separate branches. Every one of them has an id
//! below and a commented-out line in [`lookup`] and in the module list, one
//! blank line apart, exactly as `species/mod.rs` does it: a branch uncomments
//! its own two lines, and two branches doing that for two creatures merge
//! without conflicting. The recipe is `docs/design/arenas.md`.
//!
//! ## A ceiling is a solid
//!
//! A cave's vault is a box hanging from the roof: its underside is the ceiling.
//! Bodies are pushed down out from under it by the same resolve that lands them
//! on a platform, the crosshair's ray meets it the way it meets a wall, the
//! camera's arm is pulled in under it the way it is pulled in from a wall, and
//! [`Arena::ground_under`] does not count it as ground beneath anything below
//! it. There is no second mechanism to keep in step with the first.

use crate::atlas::Atlas;
use crate::fixed::Fx;
use crate::math::V3;
use crate::species::SpeciesId;
use crate::tuning as t;

// The body is a vertical cylinder -- capsule-ish is close enough when nothing
// rolls or ragdolls -- and its size lives in the Oven. It used to be a `const`
// here as well as a knob there, which meant tuning the body changed what
// attacks could reach but not what walls could stop.

// ---------------------------------------------------------------------------
// The registry
// ---------------------------------------------------------------------------

// One line per arena, each followed by a blank line. See the module docs for
// why every planned creature already has one.

pub mod relief;

pub mod rim;

pub mod proving_ground;

pub mod range;

pub mod gnawers;

pub mod hornback;

pub mod mireback;

pub mod sandmaw;

pub mod pair;

pub mod broodmother;

pub mod veilstalker;

pub mod mantis;

pub mod galewing;

pub mod siegeshell;

pub mod lab;

pub mod climb;

pub mod waterfall;

pub mod bench;

pub mod hearth;

pub mod ring;

pub mod mouth;

pub mod bank;

pub mod shelves;

pub mod pinewood;

pub mod saddle;

pub mod highlands;

pub mod wood;

pub mod spire;

pub mod deep;

pub mod heights;
/// The creatures of odd ground as the middles of jump sections.
pub mod stations;

pub mod gully;

pub mod stages;

pub mod hills;
pub mod kilnworks;

pub mod hall;

/// The opening's blockout (`docs/design/opening.md`): look, do not fight.
pub mod warden;

/// The stand-in yard the challenge courses are run in (`crate::targets`).
pub mod yard;

/// Which arena. The one byte of arena the world keeps in the snapshot.
///
/// The creature arenas share their creature's number, so nobody has to choose
/// one; the dev arenas sit after them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub struct ArenaId(pub u8);

impl ArenaId {
    /// The first arena: 28 m square, low walls, two platforms. Versus, the
    /// training dummy and the Ridgeback fight here.
    pub const PROVING_GROUND: ArenaId = ArenaId(0);
    pub const GNAWERS: ArenaId = ArenaId(1);
    pub const HORNBACK: ArenaId = ArenaId(2);
    pub const MIREBACK: ArenaId = ArenaId(3);
    pub const SANDMAW: ArenaId = ArenaId(4);
    pub const PAIR: ArenaId = ArenaId(5);
    pub const BROODMOTHER: ArenaId = ArenaId(6);
    pub const VEILSTALKER: ArenaId = ArenaId(7);
    pub const MANTIS: ArenaId = ArenaId(8);
    pub const GALEWING: ArenaId = ArenaId(9);
    pub const SIEGESHELL: ArenaId = ArenaId(10);
    /// A dev arena with one of everything an arena can have, at the largest
    /// size any creature asks for: see [`range`].
    pub const RANGE: ArenaId = ArenaId(11);
    /// The Hornback's second arena: the crossing, its defend variant (P7).
    pub const HORNBACK_CROSSING: ArenaId = ArenaId(12);
    /// A dev arena for measuring movement: see [`lab`] and `crate::envelope`.
    pub const LAB: ArenaId = ArenaId(13);
    /// **The jump courses** (`docs/design/courses.md`): no creature, the
    /// movement system is the challenge. Two or three at each tier, all in [`climb`],
    /// each with its own `crate::course::Course`.
    pub const CLIMB_STAIR: ArenaId = ArenaId(14);
    pub const CLIMB_CAUSEWAY: ArenaId = ArenaId(15);
    pub const CLIMB_SPIRAL: ArenaId = ArenaId(16);
    pub const CLIMB_FALLS: ArenaId = ArenaId(17);
    pub const CLIMB_SPIRE: ArenaId = ArenaId(18);
    pub const CLIMB_GULF: ArenaId = ArenaId(19);
    pub const CLIMB_SLALOM: ArenaId = ArenaId(20);
    pub const CLIMB_FORK: ArenaId = ArenaId(21);
    /// The proving ground of the jump courses: lanes and ledges at marked
    /// distances, one per class mechanic to try.
    pub const CLIMB_REACH: ArenaId = ArenaId(22);
    /// **The valley** (`docs/design/valley.md`, `crate::valley`): the town,
    /// its ring, and the five reaches of the climb.
    pub const HEARTH: ArenaId = ArenaId(23);
    pub const RING: ArenaId = ArenaId(24);
    pub const MOUTH: ArenaId = ArenaId(25);
    pub const BANK: ArenaId = ArenaId(26);
    pub const SHELVES: ArenaId = ArenaId(27);
    pub const PINEWOOD: ArenaId = ArenaId(28);
    pub const SADDLE: ArenaId = ArenaId(29);
    /// A dev arena of single hops, for measuring a kind of hop: see [`bench`].
    pub const BENCH: ArenaId = ArenaId(30);
    /// The Ridgeback's room in the valley: the proving ground's plan on a
    /// moor. The Ridgeback is still hunted in the proving ground by
    /// [`for_species`]; this is only where the valley meets it.
    pub const HIGHLANDS: ArenaId = ArenaId(31);
    /// **The Waterfall** as a jump course of its own (`waterfall`): the
    /// same cliff the valley's road climbs at the head of the Pinewood.
    pub const CLIMB_WATERFALL: ArenaId = ArenaId(32);
    /// **The Great Wood** (`wood`): the giant trees south of Hearth, the
    /// valley's playground.
    pub const WOOD: ArenaId = ArenaId(33);
    /// **The Spire** (`spire`): Hearth's tower, outside its south wall.
    pub const SPIRE: ArenaId = ArenaId(34);
    /// **The Deep** (`deep`): the caves under the Shelves, down to the
    /// Caverns.
    pub const DEEP: ArenaId = ArenaId(35);
    /// **The High Plane** (`heights`): the table mountain over the valley,
    /// and the stretch of the Sky Road over the mountains to it.
    pub const HIGH_PLANE: ArenaId = ArenaId(36);
    pub const SKY_ROAD: ArenaId = ArenaId(37);
    /// **Versus stages** (2026-10-21, `crate::versus`): four floating duel
    /// stages, in the two ids before the valley's ranges and the ones after
    /// them, and three King of the Hill maps.
    pub const ANVIL: ArenaId = ArenaId(38);
    pub const ZIGGURAT: ArenaId = ArenaId(39);
    pub const CALDERA: ArenaId = ArenaId(54);
    pub const TWIN_ISLES: ArenaId = ArenaId(55);
    pub const QUARRY: ArenaId = ArenaId(56);
    pub const GLACIER: ArenaId = ArenaId(57);
    pub const DELTA: ArenaId = ArenaId(58);
    /// Two more King of the Hill maps, with a walkway high over the point.
    /// Sixty is left unregistered: `tests/courses.rs` travels to it to see a
    /// trip to nowhere refused.
    pub const GORGE: ArenaId = ArenaId(59);
    pub const HENGE: ArenaId = ArenaId(61);
    /// **The tutorial halls** (`hall`, `crate::tutorial`): one per class on
    /// offer, after the valley's ranges.
    pub const HALL_CHAMPION: ArenaId = ArenaId(72);
    pub const HALL_REAVER: ArenaId = ArenaId(73);
    pub const HALL_ELEMENTALIST: ArenaId = ArenaId(74);
    pub const HALL_BLOOD: ArenaId = ArenaId(75);
    pub const HALL_DUAL: ArenaId = ArenaId(76);
    /// **The Warden's tower** (`warden`): a blockout of the opening, to be
    /// looked at.
    pub const WARDEN: ArenaId = ArenaId(77);
    /// **Every King of the Hill map, bigger and biggest** (`hills::sizes`,
    /// `docs/design/fight-spaces.md` §6): the same map stretched across the
    /// floor by five quarters and by three halves, every height kept.
    pub const QUARRY_BIGGER: ArenaId = ArenaId(80);
    pub const QUARRY_BIGGEST: ArenaId = ArenaId(81);
    pub const GLACIER_BIGGER: ArenaId = ArenaId(82);
    pub const GLACIER_BIGGEST: ArenaId = ArenaId(83);
    pub const DELTA_BIGGER: ArenaId = ArenaId(84);
    pub const DELTA_BIGGEST: ArenaId = ArenaId(85);
    pub const GORGE_BIGGER: ArenaId = ArenaId(86);
    pub const GORGE_BIGGEST: ArenaId = ArenaId(87);
    pub const HENGE_BIGGER: ArenaId = ArenaId(88);
    pub const HENGE_BIGGEST: ArenaId = ArenaId(89);
    /// **The Kilnworks** (`kilnworks`, `docs/design/versus.md` §3a): the
    /// first five-point map.
    pub const KILNWORKS: ArenaId = ArenaId(90);
    /// **The Underfall's stub place** (`crate::underfall`, the engine's
    /// placeholder for the Underfall lead's real plan): the only place on
    /// its own map, not the valley's.
    pub const UNDERFALL: ArenaId = ArenaId(91);
    /// **The yard of targets** ([`yard`], `crate::targets`): where the
    /// challenge courses are run.
    pub const YARD: ArenaId = ArenaId(92);

    /// The table. Every registered id has one; asking for an unregistered one
    /// gets the proving ground rather than a crash in the middle of a rollback.
    pub fn get(self) -> &'static Arena {
        lookup(self).unwrap_or(&proving_ground::ARENA)
    }
}

/// How many ids there are, registered or not: the valley's ranges are
/// numbered from forty (`valley::ranges::FIRST`), and past the first fourteen
/// from sixty-four (`valley::ranges::MORE`); the stretched hill maps from
/// eighty; the five-point maps from ninety.
pub const COUNT: usize = 96;

/// The most solids an arena **fought on alone** may have. Alone, every query
/// walks all of them, several times a frame per body, so this is what keeps a
/// large arena inside the frame budget; `tests/arena.rs` checks every such
/// arena against it and `tests/budget.rs` measures the largest.
///
/// A place that is only ever part of a map (`crate::atlas`) -- the valley's
/// town and reaches -- is not held to it: there a query reads the few tiles
/// near it, and the map can hold as many boxes as anybody draws.
pub const MAX_SOLIDS: usize = 64;

/// The most solids a **five-point map** may have (`versus::Kind::Front`,
/// 2026-11-03): a long map of buildings, catwalks and pillars, fought on
/// alone like any versus stage, and measured as the busiest fight there is
/// in `tests/budget.rs` (four on it). Raise it only with that scenario in
/// budget.
pub const MAX_SOLIDS_FRONT: usize = 160;

/// The most floor regions an arena may have, for the same reason.
pub const MAX_REGIONS: usize = 32;

/// The arena registered under an id, if one is.
pub const fn lookup(id: ArenaId) -> Option<&'static Arena> {
    match id {
        ArenaId::PROVING_GROUND => Some(&proving_ground::ARENA),

        ArenaId::RANGE => Some(&range::ARENA),

        ArenaId::GNAWERS => Some(&gnawers::ARENA),

        ArenaId::HORNBACK => Some(&hornback::ARENA),

        ArenaId::HORNBACK_CROSSING => Some(&hornback::CROSSING),

        ArenaId::MIREBACK => Some(&mireback::ARENA),

        ArenaId::SANDMAW => Some(&sandmaw::ARENA),

        ArenaId::PAIR => Some(&pair::ARENA),

        ArenaId::BROODMOTHER => Some(&broodmother::ARENA),

        ArenaId::VEILSTALKER => Some(&veilstalker::ARENA),

        ArenaId::MANTIS => Some(&mantis::ARENA),

        ArenaId::GALEWING => Some(&galewing::ARENA),
        ArenaId::SIEGESHELL => Some(&siegeshell::ARENA),

        ArenaId::LAB => Some(&lab::ARENA),

        ArenaId::BENCH => Some(&bench::ARENA),

        ArenaId::CLIMB_STAIR => Some(&climb::STAIR),
        ArenaId::CLIMB_CAUSEWAY => Some(&climb::CAUSEWAY),
        ArenaId::CLIMB_SPIRAL => Some(&climb::SPIRAL),
        ArenaId::CLIMB_FALLS => Some(&climb::FALLS),
        ArenaId::CLIMB_SLALOM => Some(&climb::SLALOM),
        ArenaId::CLIMB_FORK => Some(&climb::FORK),
        ArenaId::CLIMB_SPIRE => Some(&climb::SPIRE),
        ArenaId::CLIMB_GULF => Some(&climb::GULF),
        ArenaId::CLIMB_REACH => Some(&climb::REACH),
        ArenaId::CLIMB_WATERFALL => Some(&climb::WATERFALL),

        ArenaId::HEARTH => Some(&hearth::ARENA),
        ArenaId::RING => Some(&ring::ARENA),
        ArenaId::MOUTH => Some(&mouth::ARENA),
        ArenaId::BANK => Some(&bank::ARENA),
        ArenaId::SHELVES => Some(&shelves::ARENA),
        ArenaId::PINEWOOD => Some(&pinewood::ARENA),
        ArenaId::SADDLE => Some(&saddle::ARENA),
        ArenaId::HIGHLANDS => Some(&highlands::ARENA),
        ArenaId::WOOD => Some(&wood::ARENA),
        ArenaId::SPIRE => Some(&spire::ARENA),
        ArenaId::DEEP => Some(&deep::ARENA),
        ArenaId::HIGH_PLANE => Some(&heights::PLANE),
        ArenaId::SKY_ROAD => Some(&heights::SKY_ROAD),

        ArenaId::ANVIL => Some(&stages::ANVIL),
        ArenaId::ZIGGURAT => Some(&stages::ZIGGURAT),
        ArenaId::CALDERA => Some(&stages::CALDERA),
        ArenaId::TWIN_ISLES => Some(&stages::TWIN_ISLES),

        ArenaId::QUARRY => Some(&hills::QUARRY),
        ArenaId::GLACIER => Some(&hills::GLACIER),
        ArenaId::DELTA => Some(&hills::DELTA),
        ArenaId::GORGE => Some(&hills::GORGE),
        ArenaId::HENGE => Some(&hills::HENGE),
        ArenaId::QUARRY_BIGGER => Some(&hills::sizes::QUARRY_BIGGER),
        ArenaId::QUARRY_BIGGEST => Some(&hills::sizes::QUARRY_BIGGEST),
        ArenaId::GLACIER_BIGGER => Some(&hills::sizes::GLACIER_BIGGER),
        ArenaId::GLACIER_BIGGEST => Some(&hills::sizes::GLACIER_BIGGEST),
        ArenaId::DELTA_BIGGER => Some(&hills::sizes::DELTA_BIGGER),
        ArenaId::DELTA_BIGGEST => Some(&hills::sizes::DELTA_BIGGEST),
        ArenaId::GORGE_BIGGER => Some(&hills::sizes::GORGE_BIGGER),
        ArenaId::GORGE_BIGGEST => Some(&hills::sizes::GORGE_BIGGEST),
        ArenaId::HENGE_BIGGER => Some(&hills::sizes::HENGE_BIGGER),
        ArenaId::HENGE_BIGGEST => Some(&hills::sizes::HENGE_BIGGEST),
        ArenaId::KILNWORKS => Some(&kilnworks::ARENA),

        ArenaId::HALL_CHAMPION => Some(&hall::CHAMPION),
        ArenaId::HALL_REAVER => Some(&hall::REAVER),
        ArenaId::HALL_ELEMENTALIST => Some(&hall::ELEMENTALIST),
        ArenaId::HALL_BLOOD => Some(&hall::BLOOD),
        ArenaId::HALL_DUAL => Some(&hall::DUAL),
        ArenaId::WARDEN => Some(&warden::ARENA),
        ArenaId::UNDERFALL => Some(&crate::underfall::ARENA),
        ArenaId::YARD => Some(&yard::ARENA),
        id => match crate::valley::ranges::index(id) {
            Some(k) => Some(&crate::valley::ranges::ARENAS[k]),
            None => None,
        },
    }
}

/// Every registered arena, in id order.
pub fn all() -> impl Iterator<Item = &'static Arena> {
    (0..COUNT as u8).filter_map(|i| lookup(ArenaId(i)))
}

/// Find a registered arena by name or slug, ignoring case.
pub fn named(name: &str) -> Option<&'static Arena> {
    let wanted = name.to_lowercase().replace(['-', ' '], "_");
    all().find(|a| a.slug() == wanted)
}

/// Where a creature is fought: the arena that names it, or the proving ground
/// for a creature that has none yet. A creature is built before its arena is,
/// and until then it is hunted where the Ridgeback is.
pub fn for_species(species: SpeciesId) -> &'static Arena {
    all()
        .find(|a| a.creature == Some(species))
        .unwrap_or(&proving_ground::ARENA)
}

// ---------------------------------------------------------------------------
// The table
// ---------------------------------------------------------------------------

/// What a surface is made of.
///
/// Data the simulation can ask about -- the Sandmaw swims under sand and not
/// rock, the Veilstalker's floor keeps footprints -- and what the renderer
/// colours the floor by. Nothing reads it yet but the renderer; the questions
/// below are each a first guess for the creature that asks them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Material {
    /// Packed earth. The proving ground's floor.
    #[default]
    Ground,
    Grass,
    /// Bare rock: boulders, cliffs, the Sandmaw's islands.
    Rock,
    /// Dressed stone: walls, plinths, platforms.
    Stone,
    Sand,
    Snow,
    Ash,
    /// Marsh floor.
    Peat,
    /// Shallow water: a ford, a stream.
    Water,
    /// Timber: trunks, cordwood, a fallen tree.
    Wood,
    /// **Crystal**: the Caverns' columns and shards (`deep`).
    Crystal,
}

impl Material {
    /// Can a burrower move under it? Sand, and nothing else: a rock island is
    /// where the Sandmaw cannot reach you.
    pub const fn soft(self) -> bool {
        matches!(self, Material::Sand)
    }

    /// Does it keep a footprint? The Veilstalker's snow and ash, and sand.
    pub const fn takes_prints(self) -> bool {
        matches!(self, Material::Snow | Material::Ash | Material::Sand)
    }
}

/// **What shape a solid is** inside its box (`docs/design/exploration/0019`).
///
/// A solid's `min` and `max` are always the box that holds all of it, so the
/// tiles, a query's broad phase and whether it hangs read every shape alike;
/// the shape is what the narrow questions ask -- is a body in it, is a point
/// under its top, where does a ray meet it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Shape {
    /// The whole box. Every solid until 2026-10-15, and still almost all.
    #[default]
    Box,
    /// **Round in plan**, upright, about the box's middle: `bottom` across at
    /// the box's floor and `top` at its top, straight between -- a column
    /// where the two are equal, a trunk tapering up, a dome's slab widening
    /// -- and, with `hollow` above zero, **a ring**: a hole that wide (a
    /// radius, the same at every height) down its middle. A tube, a chimney,
    /// a cistern's wall.
    Round { bottom: Fx, top: Fx, hollow: Fx },
    /// **A box turned** about the upright through the box's middle: `half`
    /// long along its own length and `half_wide` across it, its length
    /// pointing `cos`, `sin` in the floor plane (x, z). A branch.
    Turned {
        half: Fx,
        half_wide: Fx,
        cos: Fx,
        sin: Fx,
    },
    /// **A turned box whose top slopes**: the cart's deck (`crate::cart`).
    /// Turned as [`Shape::Turned`] is, its top a plane that climbs `pitch` a
    /// metre along its length and `roll` a metre across, the box's `max.y`
    /// being its highest corner. Built by [`Shape::deck`]: the halves in
    /// 256ths of a metre and the slopes as raw fixed point shifted down two,
    /// so that a solid is no bigger for it.
    Deck {
        cos: Fx,
        sin: Fx,
        half: u16,
        half_wide: u16,
        pitch: i16,
        roll: i16,
    },
}

impl Shape {
    pub fn deck(half: Fx, half_wide: Fx, cos: Fx, sin: Fx, pitch: Fx, roll: Fx) -> Shape {
        Shape::Deck {
            cos,
            sin,
            half: (half.raw() >> 8) as u16,
            half_wide: (half_wide.raw() >> 8) as u16,
            pitch: (pitch.raw() >> 2) as i16,
            roll: (roll.raw() >> 2) as i16,
        }
    }

    /// What it is to a question asked flat: a deck is a turned box.
    pub fn level(self) -> Shape {
        match self {
            Shape::Deck {
                cos,
                sin,
                half,
                half_wide,
                ..
            } => {
                let (half, half_wide, _, _) = Shape::deck_sizes(half, half_wide, 0, 0);
                Shape::Turned {
                    half,
                    half_wide,
                    cos,
                    sin,
                }
            }
            other => other,
        }
    }

    /// A deck's halves and slopes: `(half, half_wide, pitch, roll)`.
    pub fn deck_sizes(half: u16, half_wide: u16, pitch: i16, roll: i16) -> (Fx, Fx, Fx, Fx) {
        (
            Fx::from_raw((half as i32) << 8),
            Fx::from_raw((half_wide as i32) << 8),
            Fx::from_raw((pitch as i32) << 2),
            Fx::from_raw((roll as i32) << 2),
        )
    }
}

/// An upright piece of the arena's geometry: an axis-aligned box, or a round
/// or turned shape inside one ([`Shape`]).
///
/// Every face stops a body; the top is a surface you can stand on, however
/// high it is; and one that hangs from the roof (its bottom above the floor)
/// is a ceiling over whatever is under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Solid {
    pub min: V3,
    pub max: V3,
    /// What its top is made of, for [`Arena::material_under`] and the renderer.
    pub material: Material,
    /// What shape it is inside its box.
    pub shape: Shape,
}

/// How a solid stands against a body beside it: the push that takes the body
/// out sideways by the shorter way, how far that is, and -- for a box -- which
/// axis it is along (0 for x, 2 for z), so a box keeps exactly the push it
/// always had.
///
/// **And the face's own direction, unit length** (`normal`, 2026-11-04).
/// It used to be read back off `push` by dividing it by its own length, and a
/// push is usually a millimetre or two: at 16.16 a direction worked out from
/// a vector that short came out as much as a fifth too long, which every
/// frame of a wall slide round a column then multiplied into the run (the
/// owner: "if you wall slide around a round object, you will keep
/// accelerating laterally"). A round solid's is now worked out from the body's
/// offset from its axis, metres long, and a turned box's from its bearing.
#[derive(Clone, Copy, Debug)]
pub struct SidePush {
    pub push: (Fx, Fx),
    pub depth: Fx,
    pub axis: Option<u8>,
    pub normal: (Fx, Fx),
}

/// **A solid as a body standing beside it sees it**, flat, from a point: the
/// half-plane that keeps off it. Every number changes smoothly as the point
/// moves, which is what a swarm's members are placed by ([`Solid::hem`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Hem {
    /// Unit, flat, from the point toward the solid's nearest face; for a
    /// ring round the point, the way to its middle (metres, not unit).
    pub nx: Fx,
    pub nz: Fx,
    /// How far off that face is.
    pub off: Fx,
    /// How far the solid reaches to either side of the way to it, along
    /// `(-nz, nx)`, from the point.
    pub from: Fx,
    pub to: Fx,
    /// Above nought: the point is in the hole of a ring this wide, and
    /// `nx`, `nz` are where its middle is.
    pub hole: Fx,
    pub bottom: Fx,
    pub top: Fx,
}

impl Solid {
    /// **Its [`Hem`] from (x, z)**: `None` inside its footprint, or further
    /// off than `reach`.
    pub fn hem(&self, x: Fx, z: Fx, reach: Fx) -> Option<Hem> {
        let (mx, mz) = self.middle();
        let base = Hem {
            bottom: self.min.y,
            top: self.max.y,
            ..Hem::default()
        };
        // A box of half sizes `hx`, `hz` about its middle, the point at
        // (px, pz) from it: the way to the nearest point of it, and its
        // corners' spread across that way.
        let boxed = |px: Fx, pz: Fx, hx: Fx, hz: Fx| {
            let dx = px.max(hx.neg()).min(hx).sub(px);
            let dz = pz.max(hz.neg()).min(hz).sub(pz);
            let v = V3::new(dx, Fx::ZERO, dz);
            let off = crate::math::wide_flat_len(v);
            if off <= Fx::ZERO || off >= reach {
                return None;
            }
            let n = crate::math::wide_normalized(v);
            let (mut from, mut to) = (Fx::ZERO, Fx::ZERO);
            for (cx, cz) in [
                (hx, hz),
                (hx.neg(), hz),
                (hx, hz.neg()),
                (hx.neg(), hz.neg()),
            ] {
                let side = cz.sub(pz).mul(n.x).sub(cx.sub(px).mul(n.z));
                from = from.min(side);
                to = to.max(side);
            }
            Some((n.x, n.z, off, from, to))
        };
        let (nx, nz, off, from, to) = match self.shape.level() {
            Shape::Box => {
                let hx = self.max.x.sub(mx);
                let hz = self.max.z.sub(mz);
                boxed(x.sub(mx), z.sub(mz), hx, hz)?
            }
            Shape::Turned {
                half,
                half_wide,
                cos,
                sin,
            } => {
                let (lx, lz) = self.local(x, z, cos, sin);
                let (nx, nz, off, from, to) = boxed(lx, lz, half, half_wide)?;
                (
                    nx.mul(cos).sub(nz.mul(sin)),
                    nx.mul(sin).add(nz.mul(cos)),
                    off,
                    from,
                    to,
                )
            }
            Shape::Round {
                bottom,
                top,
                hollow,
            } => {
                let r = bottom.max(top);
                let v = V3::new(mx.sub(x), Fx::ZERO, mz.sub(z));
                let far = crate::math::wide_flat_len(v);
                if far < hollow {
                    return Some(Hem {
                        nx: v.x,
                        nz: v.z,
                        hole: hollow,
                        ..base
                    });
                }
                let off = far.sub(r);
                if off <= Fx::ZERO || off >= reach {
                    return None;
                }
                let n = crate::math::wide_normalized(v);
                (n.x, n.z, off, r.neg(), r)
            }
            Shape::Deck { .. } => unreachable!("level() makes a deck a turned box"),
        };
        Some(Hem {
            nx,
            nz,
            off,
            from,
            to,
            ..base
        })
    }

    /// **Is this box big enough to hold the camera off** (2026-10-20, from
    /// play): at least `Camera held off by a box this thick` on its thinnest
    /// side and `... this broad` on its middle one -- a wall, a crag, a
    /// terrace, a cliff. The camera keeps out of those, as it always did.
    ///
    /// Anything smaller -- a platform, a step, a post, a rail, a branch -- it
    /// passes through, and the renderer draws it see-through round the line
    /// to the fighter instead (`game::window`). A camera pushed in by every
    /// small thing behind it jumps as you step on and off blocks, and between
    /// a ledge overhead and one underfoot it zoomed in and out with every
    /// small turn of the mouse. What holds it off wants to be large and
    /// plain, so that the camera moves rarely and smoothly when it does.
    pub fn holds_the_camera(&self) -> bool {
        use crate::oven::{ViewKnob as V, view};
        let mut e = [
            self.max.x.sub(self.min.x).raw(),
            self.max.y.sub(self.min.y).raw(),
            self.max.z.sub(self.min.z).raw(),
        ];
        e.sort_unstable();
        e[0] >= view(V::CameraHeldThick) && e[1] >= view(V::CameraHeldBroad)
    }

    pub const fn new(min: V3, max: V3) -> Solid {
        Solid {
            min,
            max,
            material: Material::Stone,
            shape: Shape::Box,
        }
    }

    /// **A round solid**: centred on (x, z), from `y0` up to `y1`, `bottom`
    /// across its foot and `top` across its top (radii, metres).
    pub fn round(x: Fx, z: Fx, y0: Fx, y1: Fx, bottom: Fx, top: Fx, material: Material) -> Solid {
        Solid::ring(x, z, y0, y1, (bottom, top), Fx::ZERO, material)
    }

    /// **A ring**: [`Solid::round`] with a hole `hollow` across (a radius)
    /// down its middle.
    pub fn ring(
        x: Fx,
        z: Fx,
        y0: Fx,
        y1: Fx,
        radii: (Fx, Fx),
        hollow: Fx,
        material: Material,
    ) -> Solid {
        let (bottom, top) = radii;
        let r = bottom.max(top);
        Solid {
            min: V3::new(x.sub(r), y0, z.sub(r)),
            max: V3::new(x.add(r), y1, z.add(r)),
            material,
            shape: Shape::Round {
                bottom,
                top,
                hollow,
            },
        }
    }

    /// **A turned box**: centred on (x, z), from `y0` up to `y1`, `half` long
    /// either way along `yaw` (turns, as `V3::from_turns`) and `half_wide`
    /// either way across it.
    #[allow(clippy::too_many_arguments)]
    pub fn turned(
        x: Fx,
        z: Fx,
        y0: Fx,
        y1: Fx,
        half: Fx,
        half_wide: Fx,
        yaw: Fx,
        material: Material,
    ) -> Solid {
        let d = V3::from_turns(yaw);
        Solid::lying(x, z, y0, y1, half, half_wide, d.x, d.z, material)
    }

    /// [`Solid::turned`], its length pointing `c`, `s` in the floor plane.
    #[allow(clippy::too_many_arguments)]
    pub fn lying(
        x: Fx,
        z: Fx,
        y0: Fx,
        y1: Fx,
        half: Fx,
        half_wide: Fx,
        c: Fx,
        s: Fx,
        material: Material,
    ) -> Solid {
        // The box round it: each corner of the turned rectangle.
        let ex = half.mul(c.abs()).add(half_wide.mul(s.abs()));
        let ez = half.mul(s.abs()).add(half_wide.mul(c.abs()));
        Solid {
            min: V3::new(x.sub(ex), y0, z.sub(ez)),
            max: V3::new(x.add(ex), y1, z.add(ez)),
            material,
            shape: Shape::Turned {
                half,
                half_wide,
                cos: c,
                sin: s,
            },
        }
    }

    /// **The height of its top at (x, z)**: a deck's plane, at the point of
    /// the deck nearest; the top of anything else.
    pub fn deck_top(&self, x: Fx, z: Fx) -> Fx {
        let Shape::Deck {
            cos,
            sin,
            half,
            half_wide,
            pitch,
            roll,
        } = self.shape
        else {
            return self.max.y;
        };
        let (half, half_wide, pitch, roll) = Shape::deck_sizes(half, half_wide, pitch, roll);
        let (lx, lz) = self.local(x, z, cos, sin);
        let middle = self
            .max
            .y
            .sub(pitch.abs().mul(half))
            .sub(roll.abs().mul(half_wide));
        middle
            .add(pitch.mul(lx.clamp(half.neg(), half)))
            .add(roll.mul(lz.clamp(half_wide.neg(), half_wide)))
    }

    /// A deck as it is stood on about (x, z): a turned box whose top is the
    /// plane's height there. A body is small beside a deck's slope, so what
    /// asks about the ground round a body asks this.
    pub fn levelled(&self, x: Fx, z: Fx) -> Solid {
        Solid {
            max: V3::new(self.max.x, self.deck_top(x, z), self.max.z),
            shape: self.shape.level(),
            ..*self
        }
    }

    /// The middle of its box in the floor plane.
    pub fn middle(&self) -> (Fx, Fx) {
        // Never half of each corner: see `math::midpoint`.
        (
            crate::math::midpoint(self.min.x, self.max.x),
            crate::math::midpoint(self.min.z, self.max.z),
        )
    }

    /// A round solid's radius at height `y` (clamped to its span).
    fn radius_at(&self, bottom: Fx, top: Fx, y: Fx) -> Fx {
        let span = self.max.y.sub(self.min.y);
        if span.raw() <= 0 || bottom == top {
            return top;
        }
        let t = y.sub(self.min.y).clamp(Fx::ZERO, span);
        let d = top.raw() as i64 - bottom.raw() as i64;
        let k = d * t.raw() as i64 / span.raw() as i64;
        Fx::from_raw((bottom.raw() as i64 + k) as i32)
    }

    /// A point in a turned solid's own frame: along its length, across it.
    fn local(&self, x: Fx, z: Fx, cos: Fx, sin: Fx) -> (Fx, Fx) {
        let (mx, mz) = self.middle();
        let (dx, dz) = (x.sub(mx), z.sub(mz));
        (dx.mul(cos).add(dz.mul(sin)), dz.mul(cos).sub(dx.mul(sin)))
    }

    /// **The point of its top nearest (x, z)**, flat: (x, z) itself when the
    /// top covers it. Where a hand reaching for this solid's rim from beside
    /// it would close (`Terrain::ledge_near`). A round solid's top is its
    /// disc at the top (a ring's hole is not an edge anybody hangs from), a
    /// turned box's its turned rectangle.
    pub fn nearest_on_top(&self, x: Fx, z: Fx) -> (Fx, Fx) {
        match self.shape.level() {
            Shape::Box => (
                x.clamp(self.min.x, self.max.x),
                z.clamp(self.min.z, self.max.z),
            ),
            Shape::Round { bottom, top, .. } => {
                let (mx, mz) = self.middle();
                let r = self.radius_at(bottom, top, self.max.y);
                let (dx, dz) = (x.sub(mx), z.sub(mz));
                let d = crate::math::wide_flat_len(V3::new(dx, Fx::ZERO, dz));
                if d.raw() <= r.raw() {
                    return (x, z);
                }
                let k =
                    |v: Fx| Fx::from_raw((v.raw() as i64 * r.raw() as i64 / d.raw() as i64) as i32);
                (mx.add(k(dx)), mz.add(k(dz)))
            }
            Shape::Turned {
                half,
                half_wide,
                cos,
                sin,
            } => {
                let (mx, mz) = self.middle();
                let (lx, lz) = self.local(x, z, cos, sin);
                let lx = lx.clamp(half.neg(), half);
                let lz = lz.clamp(half_wide.neg(), half_wide);
                (
                    mx.add(lx.mul(cos).sub(lz.mul(sin))),
                    mz.add(lx.mul(sin).add(lz.mul(cos))),
                )
            }
            Shape::Deck { .. } => unreachable!("level() makes a deck a turned box"),
        }
    }

    /// A round stone narrower at its foot than at its top.
    fn narrows_down(&self) -> bool {
        matches!(self.shape, Shape::Round { bottom, top, .. } if bottom.raw() < top.raw())
    }

    /// **Its rim as somebody at (x, z) meets it**: the nearest point of the
    /// top's outline, the way out of it there, and how far out of it (x, z)
    /// is -- less than nought under the top. `None` from a ring's hole and
    /// from the very middle of a disc, which have no nearest rim.
    fn rim_from(&self, x: Fx, z: Fx) -> Option<((Fx, Fx), V3, Fx)> {
        let (ex, ez) = self.nearest_on_top(x, z);
        let gap = V3::new(x.sub(ex), Fx::ZERO, z.sub(ez));
        let d = crate::math::wide_flat_len(gap);
        if d.raw() > 0 {
            let out = V3::new(gap.x.div(d), Fx::ZERO, gap.z.div(d));
            return Some(((ex, ez), out, d));
        }
        // Over (or under) the top: out by the nearest side.
        let side = |x: Fx, z: Fx, half: Fx, wide: Fx| {
            let sign = |v: Fx| if v.raw() < 0 { Fx::ONE.neg() } else { Fx::ONE };
            let (dx, dz) = (half.sub(x.abs()), wide.sub(z.abs()));
            if dx.raw() <= dz.raw() {
                (sign(x), Fx::ZERO, dx)
            } else {
                (Fx::ZERO, sign(z), dz)
            }
        };
        let (mx, mz) = self.middle();
        let (nx, nz, deep) = match self.shape.level() {
            Shape::Box => {
                let half = self.max.x.sub(mx);
                side(x.sub(mx), z.sub(mz), half, self.max.z.sub(mz))
            }
            Shape::Round {
                bottom,
                top,
                hollow,
            } => {
                let (dx, dz) = (x.sub(mx), z.sub(mz));
                let from = crate::math::wide_flat_len(V3::new(dx, Fx::ZERO, dz));
                if hollow.raw() > 0 || from.raw() <= SKIN.raw() {
                    return None;
                }
                let rim = self.radius_at(bottom, top, self.max.y);
                (dx.div(from), dz.div(from), rim.sub(from))
            }
            Shape::Turned {
                half,
                half_wide,
                cos,
                sin,
            } => {
                let (lx, lz) = self.local(x, z, cos, sin);
                let (nx, nz, deep) = side(lx, lz, half, half_wide);
                (
                    nx.mul(cos).sub(nz.mul(sin)),
                    nx.mul(sin).add(nz.mul(cos)),
                    deep,
                )
            }
            Shape::Deck { .. } => unreachable!("level() makes a deck a turned box"),
        };
        let at = (x.add(nx.mul(deep)), z.add(nz.mul(deep)));
        Some((at, V3::new(nx, Fx::ZERO, nz), deep.neg()))
    }

    /// How far (x, z) is outside its footprint at height `y`, flat: zero
    /// inside. For a box, the larger of the two flat distances, as the
    /// ceilings always measured it.
    pub fn outside_at(&self, x: Fx, z: Fx, y: Fx) -> Fx {
        match self.shape.level() {
            Shape::Box => {
                let dx = self.min.x.sub(x).max(x.sub(self.max.x)).max(Fx::ZERO);
                let dz = self.min.z.sub(z).max(z.sub(self.max.z)).max(Fx::ZERO);
                dx.max(dz)
            }
            Shape::Round {
                bottom,
                top,
                hollow,
            } => {
                let (mx, mz) = self.middle();
                let d = crate::math::wide_flat_len(V3::new(x.sub(mx), Fx::ZERO, z.sub(mz)));
                d.sub(self.radius_at(bottom, top, y))
                    .max(hollow.sub(d))
                    .max(Fx::ZERO)
            }
            Shape::Turned {
                half,
                half_wide,
                cos,
                sin,
            } => {
                let (lx, lz) = self.local(x, z, cos, sin);
                let dx = lx.abs().sub(half).max(Fx::ZERO);
                let dz = lz.abs().sub(half_wide).max(Fx::ZERO);
                dx.max(dz)
            }
            Shape::Deck { .. } => unreachable!("level() makes a deck a turned box"),
        }
    }

    /// Does its footprint at height `y` cover (x, z), grown by `pad` all
    /// round? Strictly inside, as [`Solid::over`] has always been.
    pub fn covers_at(&self, x: Fx, z: Fx, y: Fx, pad: Fx) -> bool {
        match self.shape.level() {
            Shape::Box => {
                x.raw() > self.min.x.sub(pad).raw()
                    && x.raw() < self.max.x.add(pad).raw()
                    && z.raw() > self.min.z.sub(pad).raw()
                    && z.raw() < self.max.z.add(pad).raw()
            }
            Shape::Round {
                bottom,
                top,
                hollow,
            } => {
                let (mx, mz) = self.middle();
                let r = self.radius_at(bottom, top, y).add(pad);
                let dx = x.sub(mx).raw() as i64;
                let dz = z.sub(mz).raw() as i64;
                let r = r.raw() as i64;
                let d2 = dx * dx + dz * dz;
                let hole = hollow.sub(pad).raw().max(0) as i64;
                r > 0 && d2 < r * r && (hollow.raw() <= 0 || d2 > hole * hole)
            }
            Shape::Turned {
                half,
                half_wide,
                cos,
                sin,
            } => {
                let (lx, lz) = self.local(x, z, cos, sin);
                lx.abs().raw() < half.add(pad).raw() && lz.abs().raw() < half_wide.add(pad).raw()
            }
            Shape::Deck { .. } => unreachable!("level() makes a deck a turned box"),
        }
    }

    /// Does its **top** cover this point, grown by `pad` all round? What
    /// standing on it asks.
    pub fn over(&self, x: Fx, z: Fx, pad: Fx) -> bool {
        self.covers_at(x, z, self.max.y, pad)
    }

    /// Does its **underside** cover this point? What a ceiling asks.
    pub fn under(&self, x: Fx, z: Fx, pad: Fx) -> bool {
        self.covers_at(x, z, self.min.y, pad)
    }

    /// **The push out of its side** for an upright body at (x, z) of
    /// `radius`, overlapping it between heights `lo` and `hi`: `None` when
    /// the body is not in it. A box gives exactly the push it always gave
    /// (the shallower of x and z); a round solid pushes straight out from its
    /// axis, at its widest over the overlap; a turned box out of its nearer
    /// side, turned back into the floor plane.
    pub fn side_push(&self, x: Fx, z: Fx, radius: Fx, lo: Fx, hi: Fx) -> Option<SidePush> {
        match self.shape.level() {
            Shape::Box => {
                let (min_x, max_x) = (self.min.x.sub(radius), self.max.x.add(radius));
                let (min_z, max_z) = (self.min.z.sub(radius), self.max.z.add(radius));
                let inside = x.raw() > min_x.raw()
                    && x.raw() < max_x.raw()
                    && z.raw() > min_z.raw()
                    && z.raw() < max_z.raw();
                if !inside {
                    return None;
                }
                let px = min_penetration(x, min_x, max_x);
                let pz = min_penetration(z, min_z, max_z);
                let sign = |v: Fx| if v.raw() < 0 { Fx::ONE.neg() } else { Fx::ONE };
                Some(if px.abs().raw() <= pz.abs().raw() {
                    SidePush {
                        push: (px, Fx::ZERO),
                        depth: px.abs(),
                        axis: Some(0),
                        normal: (sign(px), Fx::ZERO),
                    }
                } else {
                    SidePush {
                        push: (Fx::ZERO, pz),
                        depth: pz.abs(),
                        axis: Some(2),
                        normal: (Fx::ZERO, sign(pz)),
                    }
                })
            }
            Shape::Round {
                bottom,
                top,
                hollow,
            } => {
                let (mx, mz) = self.middle();
                let lo = lo.max(self.min.y);
                let hi = hi.min(self.max.y);
                let r = self
                    .radius_at(bottom, top, lo)
                    .max(self.radius_at(bottom, top, hi))
                    .add(radius);
                let (dx, dz) = (x.sub(mx), z.sub(mz));
                let d = crate::math::wide_flat_len(V3::new(dx, Fx::ZERO, dz));
                if d.raw() >= r.raw() {
                    return None;
                }
                // In a ring's hole, clear of its inner wall: nothing.
                let inner = hollow.sub(radius);
                if hollow.raw() > 0 && d.raw() <= inner.raw() {
                    return None;
                }
                let out = r.sub(d);
                // A ring's wall pushes a body back into the hole when that
                // is the shorter way.
                let (depth, sign) = if hollow.raw() > 0 && d.sub(inner).raw() < out.raw() {
                    (d.sub(inner), -1)
                } else {
                    (out, 1)
                };
                let push = if d.raw() == 0 {
                    (depth, Fx::ZERO)
                } else if sign < 0 {
                    (
                        Fx::from_raw(
                            (-(dx.raw() as i64) * depth.raw() as i64 / d.raw() as i64) as i32,
                        ),
                        Fx::from_raw(
                            (-(dz.raw() as i64) * depth.raw() as i64 / d.raw() as i64) as i32,
                        ),
                    )
                } else {
                    (
                        Fx::from_raw(
                            (dx.raw() as i64 * depth.raw() as i64 / d.raw() as i64) as i32,
                        ),
                        Fx::from_raw(
                            (dz.raw() as i64 * depth.raw() as i64 / d.raw() as i64) as i32,
                        ),
                    )
                };
                // Out from the axis (or into the hole), from the offset
                // itself rather than the push: see `SidePush`.
                let out = crate::math::wide_normalized(V3::new(dx, Fx::ZERO, dz));
                let normal = if d.raw() == 0 {
                    (Fx::ONE, Fx::ZERO)
                } else if sign < 0 {
                    (out.x.neg(), out.z.neg())
                } else {
                    (out.x, out.z)
                };
                Some(SidePush {
                    push,
                    depth,
                    axis: None,
                    normal,
                })
            }
            Shape::Turned {
                half,
                half_wide,
                cos,
                sin,
            } => {
                let (lx, lz) = self.local(x, z, cos, sin);
                let (hx, hz) = (half.add(radius), half_wide.add(radius));
                if lx.abs().raw() >= hx.raw() || lz.abs().raw() >= hz.raw() {
                    return None;
                }
                let px = min_penetration(lx, hx.neg(), hx);
                let pz = min_penetration(lz, hz.neg(), hz);
                let sign = |v: Fx| if v.raw() < 0 { Fx::ONE.neg() } else { Fx::ONE };
                let (ux, uz, depth, nx, nz) = if px.abs().raw() <= pz.abs().raw() {
                    (px, Fx::ZERO, px.abs(), sign(px), Fx::ZERO)
                } else {
                    (Fx::ZERO, pz, pz.abs(), Fx::ZERO, sign(pz))
                };
                // Back into the floor plane: length along (cos, sin), across
                // along (-sin, cos).
                let turn = |a: Fx, b: Fx| (a.mul(cos).sub(b.mul(sin)), a.mul(sin).add(b.mul(cos)));
                Some(SidePush {
                    push: turn(ux, uz),
                    depth,
                    axis: None,
                    normal: turn(nx, nz),
                })
            }
            Shape::Deck { .. } => unreachable!("level() makes a deck a turned box"),
        }
    }

    /// A box in centimetres, its two opposite corners. Centimetres because an
    /// arena is drawn on a plan in metres to a couple of decimals, and integers
    /// keep a table of forty boxes readable.
    pub const fn cm(min: [i32; 3], max: [i32; 3], material: Material) -> Solid {
        Solid {
            min: V3::new(cm(min[0]), cm(min[1]), cm(min[2])),
            max: V3::new(cm(max[0]), cm(max[1]), cm(max[2])),
            material,
            shape: Shape::Box,
        }
    }

    /// Does it hang from the roof -- its bottom above the floor?
    pub const fn hangs(&self) -> bool {
        self.min.y.raw() > 0
    }
}

/// Centimetres, as fixed point.
pub const fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// A patch of floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    /// A rectangle, two opposite corners in the floor plane (x, z).
    Rect { lo: (Fx, Fx), hi: (Fx, Fx) },
    /// A disc: its centre (x, z) and radius.
    Disc { at: (Fx, Fx), radius: Fx },
}

impl Area {
    /// A rectangle in centimetres: x from `x.0` to `x.1`, z from `z.0` to `z.1`.
    pub const fn rect_cm(x: (i32, i32), z: (i32, i32)) -> Area {
        Area::Rect {
            lo: (cm(x.0), cm(z.0)),
            hi: (cm(x.1), cm(z.1)),
        }
    }

    /// A disc in centimetres.
    pub const fn disc_cm(x: i32, z: i32, radius: i32) -> Area {
        Area::Disc {
            at: (cm(x), cm(z)),
            radius: cm(radius),
        }
    }

    /// Is the floor point (x, z) in it? Edges count.
    ///
    /// The disc squares in 64 bits: a 240 m arena puts points further apart
    /// than 16.16 can square.
    pub fn contains(&self, x: Fx, z: Fx) -> bool {
        match *self {
            Area::Rect { lo, hi } => {
                x.raw() >= lo.0.raw()
                    && x.raw() <= hi.0.raw()
                    && z.raw() >= lo.1.raw()
                    && z.raw() <= hi.1.raw()
            }
            Area::Disc { at, radius } => {
                let dx = x.raw() as i64 - at.0.raw() as i64;
                let dz = z.raw() as i64 - at.1.raw() as i64;
                let r = radius.raw() as i64;
                dx * dx + dz * dz <= r * r
            }
        }
    }
}

/// A patch of floor made of something other than the arena's own floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub area: Area,
    pub material: Material,
}

/// Where a body stands when a fight starts, and which way it faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub at: V3,
    /// A unit vector in the floor plane.
    pub facing: V3,
}

impl Mark {
    /// Standing on the floor at (x, z) centimetres, facing the floor point
    /// (tx, tz). Worked out at compile time, so the table says what it means
    /// -- "face the creature" -- rather than an angle somebody computed.
    pub const fn cm(x: i32, z: i32, toward: (i32, i32)) -> Mark {
        let at = V3::new(cm(x), Fx::ZERO, cm(z));
        let to = V3::new(cm(toward.0), Fx::ZERO, cm(toward.1));
        Mark {
            at,
            facing: to.sub(at).normalized(),
        }
    }

    /// **A mark up off the floor**: standing on whatever top is at `y`
    /// centimetres at (x, z) -- a floating stage's island, which a mark on
    /// the floor would be under (`crate::versus`).
    pub const fn up_cm(x: i32, y: i32, z: i32, toward: (i32, i32)) -> Mark {
        let flat = Mark::cm(x, z, toward);
        Mark {
            at: V3::new(cm(x), cm(y), cm(z)),
            facing: flat.facing,
        }
    }

    /// **Where fighter `i` stands, given a place's two marks.** Every table
    /// names two marks -- an arena's, a seam's, a hunt's -- and a fight seats
    /// up to [`crate::state::MAX_PLAYERS`]. The first two stand on them; the
    /// third and fourth stand beside the first and second, `seat_flank` to the
    /// side, facing the same way. The side is the one away from the other mark,
    /// so two hunters side by side widen into a line of four rather than
    /// doubling up; facing each other (versus), the sides are each fighter's
    /// left, which puts the four on the corners of a square.
    ///
    /// Past the first two, each side's seats stand out along its flank in
    /// ranks: the first a flank to one side, the next a flank to the other,
    /// then two flanks out, and so on -- so no two seats are ever the same
    /// mark, however many there are. (Seats two and three are where they
    /// always were.)
    pub fn seat(marks: &[Mark; 2], i: usize) -> Mark {
        let own = marks[i % 2];
        if i < 2 {
            return own;
        }
        let other = marks[1 - i % 2];
        // The floor-plane left of the facing.
        let left = V3::new(own.facing.z, Fx::ZERO, own.facing.x.neg());
        let away = own.at.sub(other.at);
        let side = if away.dot(left).raw() < 0 {
            V3::ZERO.sub(left)
        } else {
            left
        };
        let rank = i / 2;
        let side = if rank % 2 == 1 {
            side
        } else {
            V3::ZERO.sub(side)
        };
        let out = crate::tuning::seat_flank().mul(Fx::from_int(rank.div_ceil(2) as i32));
        Mark {
            at: own.at.add(side.scale(out)),
            facing: own.facing,
        }
    }
}

/// Where everybody stands when a round starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spawns {
    /// The two fighters in a versus match, player one first.
    pub versus: [Mark; 2],
    /// The hunters and the creatures in a hunt, or `None` for the species'
    /// own spawn distances along the x axis -- `Common::HunterSpawn` and
    /// `Common::MonsterSpawn`, tuned in the Oven -- which is how the proving
    /// ground has always placed a hunt.
    pub hunt: Option<HuntMarks>,
}

/// A hunt's marks: two hunters, and a creature per slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HuntMarks {
    pub hunters: [Mark; 2],
    pub creatures: [Mark; 2],
}

/// The playable rectangle, in the floor plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub lo_x: Fx,
    pub hi_x: Fx,
    pub lo_z: Fx,
    pub hi_z: Fx,
}

impl Bounds {
    /// From centimetres: x from `x.0` to `x.1`, z from `z.0` to `z.1`.
    pub const fn cm(x: (i32, i32), z: (i32, i32)) -> Bounds {
        Bounds {
            lo_x: cm(x.0),
            hi_x: cm(x.1),
            lo_z: cm(z.0),
            hi_z: cm(z.1),
        }
    }

    /// Width (x) and depth (z), in metres.
    pub fn size(&self) -> (Fx, Fx) {
        (self.hi_x.sub(self.lo_x), self.hi_z.sub(self.lo_z))
    }
}

impl Bounds {
    /// The same bounds, moved by `d` (its x and z).
    pub fn moved(&self, d: V3) -> Bounds {
        Bounds {
            lo_x: self.lo_x.add(d.x),
            hi_x: self.hi_x.add(d.x),
            lo_z: self.lo_z.add(d.z),
            hi_z: self.hi_z.add(d.z),
        }
    }

    /// Is (x, z) inside, edges counting?
    pub fn holds(&self, x: Fx, z: Fx) -> bool {
        x.raw() >= self.lo_x.raw()
            && x.raw() <= self.hi_x.raw()
            && z.raw() >= self.lo_z.raw()
            && z.raw() <= self.hi_z.raw()
    }

    /// Its middle, on the floor plane.
    pub fn middle(&self) -> V3 {
        V3::new(
            crate::math::midpoint(self.lo_x, self.hi_x),
            Fx::ZERO,
            crate::math::midpoint(self.lo_z, self.hi_z),
        )
    }
}

/// **A hunt's home, seen from wherever the world is** (exploration 0023).
///
/// A creature's fight is written in its own arena's coordinates: its bounds,
/// its sites (a perch, a wall, braziers), its marks. In the valley the world
/// may move into another place's coordinates while its hunt goes on -- a
/// creature after its egg follows the carrier across the map -- so everything
/// a creature reads of its arena it reads through this: its own arena, and
/// how far its origin is from the world's. At home, and in every fight that
/// is not the valley, the offset is zero and `kept` is its own bounds, which
/// is every fight exactly as it was.
#[derive(Clone, Copy, Debug)]
pub struct Den {
    /// The hunt's own arena.
    pub arena: &'static Arena,
    /// Where its origin is in the world's coordinates: a point of the den is
    /// that point plus this.
    pub off: V3,
    /// Its own bounds, in the world's coordinates.
    pub home: Bounds,
    /// **Where its creatures are kept this frame**: its own bounds, or --
    /// while one is out of them or after somebody who is -- the whole map.
    pub kept: Bounds,
    /// It may leave its bounds: it is after somebody (`valley::roam`).
    pub roam: bool,
    /// It has given up and is walking home: it starts nothing.
    pub homing: bool,
}

impl Den {
    /// An arena's own: no offset, kept in its bounds.
    pub const fn of(arena: &'static Arena) -> Den {
        Den {
            arena,
            off: V3::ZERO,
            home: arena.bounds,
            kept: arena.bounds,
            roam: false,
            homing: false,
        }
    }

    /// A point written in the den's coordinates, in the world's.
    pub fn at(&self, p: V3) -> V3 {
        p.add(self.off)
    }

    /// Its middle, at its origin's height, in the world's coordinates.
    pub fn middle(&self) -> V3 {
        let m = self.home.middle();
        V3::new(m.x, self.off.y, m.z)
    }

    /// Is the creature out -- free of its bounds, on the map?
    pub fn out(&self) -> bool {
        self.kept != self.home
    }
}

/// One arena.
#[derive(Debug)]
pub struct Arena {
    pub id: ArenaId,
    pub name: &'static str,
    /// The creature this arena is for, if any: what [`for_species`] reads.
    pub creature: Option<SpeciesId>,
    /// Where things are allowed to be. Bodies are kept in by the solids --
    /// author walls, banks or cliffs along the edge -- and this is the bound a
    /// projectile leaves by and a creature is clamped to.
    pub bounds: Bounds,
    /// What the floor is made of where no region says otherwise.
    pub floor: Material,
    /// Patches of other floor, in order: a later one wins where two overlap.
    pub regions: &'static [Region],
    /// The geometry. Resolved one at a time in this order, which is part of
    /// what makes a resolve deterministic.
    pub solids: &'static [Solid],
    pub spawns: Spawns,
    /// Where a fight's defended things stand (bestiary P7): a wall's place, a
    /// cart's road. Geometry, so the arena's; what stands there and what it
    /// is worth is the species' (`objective::ObjectiveDecl`).
    pub sites: &'static [crate::objective::Site],
    /// **The ground behind its edge** ([`rim`]): a bank too steep to climb
    /// rising off the outside of its walls, and hills past it. `None` for
    /// the floor going on flat forever, which a dev arena and a jump course
    /// (whose floor is a drop) keep.
    pub rim: Option<rim::Rim>,
}

// ---------------------------------------------------------------------------
// The queries
// ---------------------------------------------------------------------------

/// Result of resolving a body against the arena.
#[derive(Clone, Copy, Debug)]
pub struct Resolved {
    pub pos: V3,
    pub vel: V3,
    pub grounded: bool,
    /// A solid stopped this body along a horizontal axis this call -- a wall,
    /// or the side of a platform, as opposed to landing on or under one.
    ///
    /// Only the axis driving into the solid is zeroed below, by design (see
    /// `resolve_sized`): a fighter walking diagonally into a wall keeps
    /// sliding along it, which is the feel every wall in the game has always
    /// had. A stone caller wants to know a hard contact happened at all, so it
    /// can decide what happens to the speed that is *not* zeroed -- see
    /// `stones::step`.
    pub wall: bool,
    /// Which way the last solid that stopped a body sideways faces, out of
    /// it and level: a unit vector, or zero when nothing did. Only a solid's
    /// side is a face -- ground too steep to climb is a slope, not a wall --
    /// because this is what a wall slide clings to and a wall jump leaves
    /// (`state::cling_to_the_wall`).
    pub wall_normal: V3,
    /// **Sliding down a bank**: the flat way down it, on ground too steep to
    /// stand on and no steeper than a cliff (`tuning::terrain_cliff`), and zero
    /// otherwise.
    pub bank: V3,
}

/// How finely a clear spot is felt for, out from a face ([`Terrain::lean_out`]).
const FEEL_ALONG: Fx = Fx::ratio(1, 10);

/// How far to one side of a crack a plate is asked about.
const PAST_A_CRACK: Fx = Fx::ratio(1, 16);

/// **An edge a body can hang from** (2026-10-16, `state::catch_a_ledge`):
/// where the hands close -- on the rim of a solid's top, at its height -- and
/// which way the face under it looks, level and out of the solid, a unit
/// vector. Found by [`Terrain::ledge_near`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub at: V3,
    pub normal: V3,
    /// How much further out than a sheer face would hold it the body hangs,
    /// where the rock under the rim comes out past it.
    pub out: Fx,
}

/// **The `out` of an edge that is a plate's** (`crate::heave`) rather than a
/// box's: a plate has no rock under its rim to hang out from, so the field is
/// free to say which the hold is -- a hair under nothing, a 65536th of a
/// metre, so it moves no body. No byte of the snapshot more.
const PLATE_EDGE: Fx = Fx::from_raw(-1);

impl Edge {
    /// Is this the edge of a plate of broken ground, which moves?
    pub fn of_a_plate(self) -> bool {
        self.out.raw() == PLATE_EDGE.raw()
    }

    /// Where a body hanging from it stands in the air: a body's radius and
    /// two skins out from the face (and [`Edge::out`]), its feet `depth`
    /// under the top.
    pub fn hang(self, depth: Fx) -> V3 {
        let out = t::body_radius().add(SKIN).add(SKIN).add(self.out);
        V3::new(
            self.at.x.add(self.normal.x.mul(out)),
            self.at.y.sub(depth),
            self.at.z.add(self.normal.z.mul(out)),
        )
    }

    /// Where a body that climbs up it stands: on the top, a body's radius in
    /// from the rim, so all of it is over the top.
    pub fn stand(self) -> V3 {
        let r = t::body_radius();
        V3::new(
            self.at.x.sub(self.normal.x.mul(r)),
            self.at.y,
            self.at.z.sub(self.normal.z.mul(r)),
        )
    }
}

/// How far a body is held off a surface before it counts as standing on it.
///
/// Shared with [`crate::stones`], which needs the same tolerance: a fighter
/// resolved exactly on to a surface has nothing left to collide with next
/// frame, so without a skin they read as airborne every other frame.
pub(crate) const SKIN: Fx = Fx::ratio(1, 32);

impl Arena {
    /// The solids. An arena fought on alone is held to [`MAX_SOLIDS`] by
    /// `tests/arena.rs`, because alone every query walks all of them; one that
    /// is only ever a place on a map (`crate::atlas`) is not, because there a
    /// query reads the tiles near it.
    pub fn solids(&self) -> &'static [Solid] {
        self.solids
    }

    /// **The floor's height here**, before anything standing on it: zero on a
    /// flat floor, a hill's on a hill ([`relief`]). Every floor the
    /// simulation finds -- collision, the aiming ray, a creature's fence --
    /// starts from this.
    pub fn relief_at(&self, x: Fx, z: Fx) -> Fx {
        if let Some(h) = self.rim.as_ref().and_then(|r| r.height(x, z)) {
            return h;
        }
        relief::height_at(self.id, x, z)
    }

    /// **Is the floor one plane here**: inside the rim (or with none), the
    /// arena's relief is flat; on the rim, never. What keeps a flat fight
    /// playing exactly as it did before it had a rim.
    pub fn is_flat_at(&self, x: Fx, z: Fx) -> bool {
        relief::is_flat(self.id) && !self.on_rim(x, z)
    }

    /// Is a point on the rim's ground, outside the arena's own floor?
    pub fn on_rim(&self, x: Fx, z: Fx) -> bool {
        self.rim.as_ref().is_some_and(|r| r.outside(x, z))
    }

    /// A name for flags and URLs: lower case, underscores.
    pub fn slug(&self) -> String {
        self.name.to_lowercase().replace([' ', '-'], "_")
    }

    /// The arena alone, as ground: [`Terrain::bare`]. Every query below is
    /// the terrain's, asked of nothing but this table.
    fn alone(&'static self) -> Terrain {
        Terrain::bare(self)
    }

    /// Push a fighter out of the arena geometry.
    pub fn resolve(&'static self, pos: V3, vel: V3, was_grounded: bool) -> Resolved {
        self.alone().resolve(pos, vel, was_grounded)
    }

    /// Push a body of any size out of the arena geometry.
    ///
    /// Resolves along the axis of least penetration, one solid at a time, in a
    /// fixed order. Order matters for determinism, which is why the solids are
    /// a slice in a table rather than anything with unstable iteration.
    ///
    /// Sized rather than fixed to the fighter, because the Elementalist's
    /// stones are solids too and they have to stop at the same walls. A second
    /// copy of this with different numbers in it is a second thing to get
    /// wrong -- and the last time a body size was written twice, attacks and
    /// walls disagreed about how wide a fighter was.
    pub fn resolve_sized(
        &'static self,
        pos: V3,
        vel: V3,
        was_grounded: bool,
        radius: Fx,
        height: Fx,
    ) -> Resolved {
        self.alone()
            .resolve_sized(pos, vel, was_grounded, radius, height)
    }

    /// Height of the highest surface under a point, for spawning, for planting
    /// things on the floor and for the renderer's shadow projection.
    ///
    /// A solid that hangs from the roof above the point is a ceiling, not
    /// ground beneath it. Every solid that stands on the floor counts however
    /// high the point is, which is what lets a spawn ask from anywhere.
    pub fn ground_under(&'static self, pos: V3) -> Fx {
        self.alone().ground_under(pos)
    }

    /// What the surface under a point is made of: the top of the solid it is
    /// standing on (within the skin), or the floor's region there.
    pub fn material_under(&'static self, pos: V3) -> Material {
        self.alone().material_under(pos)
    }

    /// **The lowest ceiling near a point, sloped**: [`Terrain::ceiling_near`].
    pub fn ceiling_near(&'static self, x: Fx, z: Fx, above: Fx, slope: Fx) -> Option<Fx> {
        self.alone().ceiling_near(x, z, above, slope)
    }

    /// **The lowest ceiling over a point**: [`Terrain::ceiling_over`].
    pub fn ceiling_over(&'static self, x: Fx, z: Fx, above: Fx) -> Option<Fx> {
        self.alone().ceiling_over(x, z, above)
    }
}

/// How far past a body's own box the resolve looks for solids. A push out of
/// one box can move a body into the next, and that one has to be a candidate
/// too; nothing a frame does pushes further than this.
const RESOLVE_REACH: Fx = Fx::from_int(2);

/// How far round a point a sloped ceiling is looked for. Further than this,
/// a ceiling sloped away by `camera_ceiling_slope` is above anything the eye
/// would be held under.
const CEILING_REACH: Fx = Fx::from_int(16);

/// The resolve, against the ground as it stands: the arena's own solids (or
/// the map's near the body), then the ones raised in this fight, in that
/// order.
fn resolve_among(
    ground: &Terrain,
    pos: V3,
    vel: V3,
    was_grounded: bool,
    radius: Fx,
    height: Fx,
    step: Fx,
) -> Resolved {
    resolve_asking::<true>(ground, pos, vel, was_grounded, radius, height, step, false)
}

/// [`resolve_among`]; with `ASK` off, the walk through the boxes is always
/// taken, which must come to the same (`tests::a_resolve_that_asks_first`).
#[allow(clippy::too_many_arguments)] // what a resolve is of, and who for
fn resolve_asking<const ASK: bool>(
    ground: &Terrain,
    mut pos: V3,
    mut vel: V3,
    was_grounded: bool,
    radius: Fx,
    height: Fx,
    step: Fx,
    slides: bool,
) -> Resolved {
    {
        let mut grounded = false;
        let mut wall = false;
        let mut wall_normal = V3::ZERO;
        let mut bank = V3::ZERO;

        // On land, ground too steep to walk up is a wall: the step that
        // would climb it is taken back, or slid along.
        let mut known = Known::NOTHING;
        if ground.on_land(pos) {
            wall |= too_steep_to_climb(ground, &mut pos, &mut vel, &mut known);
        } else if ground.on_map() {
            wall |= into_a_rooms_side(ground, &mut pos, &mut vel, &known);
        }

        // The floor first: its relief under this point ([`relief`]), zero on
        // a flat floor.
        let floor = known.floor(ground, pos);
        if pos.y.raw() <= floor.raw() {
            pos.y = floor;
            if vel.y.raw() < 0 {
                vel.y = Fx::ZERO;
            }
            // **Lifted by the floor is not landing on it while still
            // rising**, for the reason a box's top below is not: a jump
            // taken running up a slope meets the ground rising under it on
            // its first frame, and counted as standing there, a held jump
            // fired a second takeoff stacked on the first. The Reaver's dash
            // jump across a hill left at 39 m/s straight up (2026-10-13,
            // `tests/slopes.rs`). She is kept on the floor and keeps rising.
            if vel.y.raw() <= 0 {
                grounded = true;
            }
        }

        // **Most frames touch nothing**, and are told so by the boxes at the
        // body's own height alone. The walk below hands on the first box that
        // moves the body, and until one does the body is where it was asked
        // from -- so if none of these would, none of the rest does either, and
        // the walk through every height is not taken.
        let reach = radius.add(RESOLVE_REACH);
        let (feet, head) = (pos.y, pos.y.add(height));
        let touched = !ASK
            || ground
                .near_between(
                    V3::new(pos.x.sub(reach), feet, pos.z.sub(reach)),
                    V3::new(pos.x.add(reach), head, pos.z.add(reach)),
                )
                .any(|s| {
                    head.raw() > s.min.y.raw()
                        && feet.raw() < s.max.y.raw()
                        && s.side_push(pos.x, pos.z, radius, feet, head).is_some()
                });
        let meets = touched.then(|| ground.around(pos, reach));
        for solid in meets.into_iter().flatten() {
            let feet = pos.y;
            let head = pos.y.add(height);
            if head.raw() <= solid.min.y.raw() || feet.raw() >= solid.max.y.raw() {
                continue;
            }
            // The body as a point in X and Z against the solid grown by its
            // radius (`Solid::side_push`): a box exactly as it always was.
            let Some(side) = solid.side_push(pos.x, pos.z, radius, feet, head) else {
                continue;
            };

            // Penetration depth on each axis; resolve the shallowest.
            let py_up = solid.max.y.sub(feet); // push up onto the top
            let py_down = head.sub(solid.min.y); // push down out from under

            let ay = py_up.min(py_down).abs();

            // **A step is walked up, not into** (2026-10-13, from play: a
            // snow cap two hands high on a rock stopped a fighter dead). A
            // body that was standing, and is not rising, put into the side
            // of a box whose top is no more than a step above its feet is
            // put on the top. Only a top it fits under the next thing over:
            // a step into a gap too low to stand in is still a wall.
            let steps_up = step.raw() > 0
                && was_grounded
                && vel.y.raw() <= 0
                && py_up.raw() > 0
                && py_up.raw() <= step.raw()
                && py_up.raw() < py_down.raw()
                && headroom(ground, V3::new(pos.x, solid.max.y, pos.z), radius, height);
            // **Coming down on a lip is landing on it** (the owner,
            // 2026-11-03, from play: "appears to catch the lip of a platform
            // then doesn't stand on it"). The shallower push used to decide
            // it alone, and a fall moves a quarter of a metre a frame: any
            // body less than that far over the edge was put off the side of
            // the box, however much of it was over the top. Feet that were
            // at or above the top a frame ago, coming down, came from above,
            // and are put on it.
            let came_down = vel.y.raw() <= 0
                && feet.sub(vel.y.mul(crate::DT)).raw() >= solid.max.y.sub(SKIN).raw()
                && py_up.raw() < py_down.raw();
            if steps_up || came_down || ay.raw() <= side.depth.raw() {
                if py_up.raw() <= py_down.raw() {
                    pos.y = solid.max.y;
                    if vel.y.raw() < 0 {
                        vel.y = Fx::ZERO;
                    }
                    // **Lifted onto a top is not landing on it while still
                    // rising.** A jump that clips a ledge's near corner on
                    // the way up is pushed up onto the top here -- the
                    // vertical overlap is the shallowest -- and counted as
                    // standing, it let a still-held jump fire a second
                    // takeoff stacked on the first's speed (about 27 m/s up;
                    // `tests/corner.rs`). She is put on the top and keeps
                    // rising; she lands when she stops.
                    if vel.y.raw() <= 0 {
                        grounded = true;
                    }
                } else {
                    pos.y = solid.min.y.sub(height);
                    if vel.y.raw() > 0 {
                        vel.y = Fx::ZERO;
                    }
                }
            } else {
                pos.x = pos.x.add(side.push.0);
                pos.z = pos.z.add(side.push.1);
                match side.axis {
                    Some(0) => vel.x = Fx::ZERO,
                    Some(_) => vel.z = Fx::ZERO,
                    // Round or turned: only the part of the velocity into
                    // the face is taken off, so a body slides round a trunk.
                    None => vel = off_the_face(vel, side),
                }
                wall = true;
                wall_normal = face_of(side);
            }
        }

        // Put out of a clod or a log, on broken ground, may be on to the
        // next plate, which stands higher.
        if wall && ground.heave.line != 0 {
            pos.y = pos.y.max(ground.relief_at(pos));
        }

        // On land, ground too steep to stand on is no footing: the body slides
        // down it, and cannot jump from it.
        // Standing within a skin of it counts, as it does below for being
        // grounded at all: otherwise a body that came to rest a hair above
        // a mountainside stood on it and never slid.
        let on_it = grounded || (was_grounded && vel.y.raw() <= 0);
        if on_it && ground.on_land(pos) && pos.y.raw() <= floor.add(SKIN).raw() {
            if let Some(down) = known.downhill(ground, pos) {
                // **A fighter goes down it at one pace, feet on it**
                // (2026-12-24): `slide_pace` along the ground, however steep.
                // It used to be `terrain_slide` along the flat, which then
                // left the body over the ground, to fall from rest till it met
                // it again: a sixth of the pace, for as long as half a
                // minute. Everything but a fighter's own step on the map
                // ([`Terrain::resolve_a_step`]) still goes that way.
                let (pace, slope, cliff) = if slides {
                    let pace = t::slide_pace().mul(crate::DT);
                    let start = known.floor(ground, pos);
                    let ahead = ground.relief_beside(
                        pos,
                        pos.x.add(down.x.mul(pace)),
                        pos.z.add(down.z.mul(pace)),
                    );
                    let slope = start.sub(ahead).max(Fx::ZERO).div(pace);
                    let cliff = slope.raw() > t::terrain_cliff().raw();
                    let slope = slope.min(t::terrain_cliff());
                    let along = crate::math::wide_len(V3::new(Fx::ONE, slope, Fx::ZERO));
                    (pace.div(along), slope, cliff)
                } else {
                    (t::terrain_slide().mul(crate::DT), Fx::ZERO, true)
                };
                // **A slide that comes back to where it began is footing**
                // ([`slides_nowhere`]).
                if slides_nowhere(ground, pos, down, pace, radius, height)
                    || ground.slides_into_a_plate(pos, down, pace, step)
                {
                    grounded = true;
                } else {
                    let from = pos;
                    pos.x = pos.x.add(down.x.mul(pace));
                    pos.z = pos.z.add(down.z.mul(pace));
                    // Over a hole she is still level with where she slid
                    // from, and falls from there on the next frame.
                    let under = ground.relief_beside(from, pos.x, pos.z);
                    if !cliff || pos.y.raw() < under.raw() {
                        pos.y = under;
                    }
                    // A plate carried on past its edge is under the next one
                    // by up to a step: she ends on that, not inside it.
                    if ground.heave.line != 0 {
                        pos.y = pos.y.max(ground.relief_at(pos));
                    }
                    if !cliff {
                        bank = down;
                    }
                    // Off the end of it she goes on down as she was going.
                    if slides {
                        vel.y = vel.y.min(slope.mul(pace).div(crate::DT).neg());
                    }
                    grounded = false;
                }
            }
        }

        // Standing exactly on a surface reads as grounded even when the
        // resolver did not have to move anything this tick.
        if !grounded && was_grounded && vel.y.raw() <= 0 {
            if supported_among(ground, pos, radius) {
                grounded = true;
            } else {
                // **Feet follow a floor that falls away gently.** Walking
                // down a hill puts the feet on the floor below rather than
                // leaving them in the air for gravity to find: without this
                // a body walked down every slope in a stutter of tiny falls.
                // Only onto the open floor, only by `tuning::step_down` and
                // **the steepest slope over the ground this frame covered**
                // (2026-10-13: a fixed eight centimetres is one frame of a
                // walk down a slope of 0.7, so anything steeper, or the same
                // slope at a run or a dash, came down it in hops), and only
                // where there is relief at all: a flat arena has nothing
                // that falls away gently, and plays exactly as it did before
                // there were hills (the pair's fight changed when this ran
                // everywhere). Anything further down is a drop, and a drop
                // is a fall.
                let floor = known.floor(ground, pos);
                let under = ground_among(ground, pos);
                let gap = pos.y.sub(under);
                let run = crate::math::wide_len(V3::new(vel.x, Fx::ZERO, vel.z)).mul(crate::DT);
                let follows = t::step_down().add(t::terrain_steepest().mul(run));
                let on_deck = ground.deck().is_some_and(|d| {
                    d.levelled(pos.x, pos.z).over(pos.x, pos.z, Fx::ZERO)
                        && d.deck_top(pos.x, pos.z) == under
                });
                if (on_deck || !ground.is_flat_at(pos) && under.raw() == floor.raw())
                    && gap.raw() > 0
                    && gap.raw() <= follows.raw()
                {
                    pos.y = under;
                    grounded = true;
                }
            }
        }

        Resolved {
            pos,
            vel,
            grounded,
            wall,
            wall_normal,
            bank,
        }
    }
}

/// **Does a slide off steep ground come straight back?** (2026-12-24, from a
/// Champion in the Underfall held for good, shaking, where a steep bank runs
/// down into the face of a rock: ground too steep to stand on gives no jump,
/// the bank slid them into the rock, and the rock put them back.) Looked at
/// one move further on: what is solid where the slide ends puts the body out
/// again, or the bank there slides it back. If that leaves it less than half a
/// step from where it was, it is going nowhere, and it stands and can jump. A
/// gutter that falls away still carries a body down it, and is no ladder; the
/// foot of an open cliff still slides one off.
fn slides_nowhere(ground: &Terrain, pos: V3, down: V3, step: Fx, radius: Fx, height: Fx) -> bool {
    let x = pos.x.add(down.x.mul(step));
    let z = pos.z.add(down.z.mul(step));
    let (feet, head) = (pos.y, pos.y.add(height));
    let (mut nx, mut nz) = (x, z);
    for solid in ground.around(V3::new(x, feet, z), radius.add(RESOLVE_REACH)) {
        if head.raw() <= solid.min.y.raw() || feet.raw() >= solid.max.y.raw() {
            continue;
        }
        if let Some(side) = solid.side_push(nx, nz, radius, feet, head) {
            nx = nx.add(side.push.0);
            nz = nz.add(side.push.1);
        }
    }
    if (nx, nz) == (x, z) {
        let Some(on) = ground.downhill(V3::new(x, pos.y, z)) else {
            return false;
        };
        // Told by the way it points before the ground is asked anything more:
        // most banks go on as they began.
        if on.x.mul(down.x).add(on.z.mul(down.z)).raw() >= 0 {
            return false;
        }
        nx = x.add(on.x.mul(step));
        nz = z.add(on.z.mul(step));
    }
    let got = V3::new(nx.sub(pos.x), Fx::ZERO, nz.sub(pos.z));
    crate::math::wide_len(got).raw() < step.raw() / 2
}

/// How the ground reads at a point: [`Terrain::footing_at`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Footing {
    /// Ground a body walks on.
    Walk,
    /// Too steep to walk: a wall of land. Climbing is jumping and dashing.
    Wall,
}

/// **What a body's resolve already asked of the ground at its point**: the
/// floor, and which way is down, each with the point it was asked at. The
/// step onto the land asks both of the arrival, and the rules after it ask
/// both again of the same point if nothing has moved the body since -- each
/// being five samples of the land. Kept for as long as the point is the
/// same, and worked out as it would have been when it is not: a sample is a
/// function of the point, so the answer is the same either way.
struct Known {
    floor: Option<(Spot, Fx)>,
    down: Option<(Spot, Option<V3>)>,
}

/// What an answer about the ground depends on: the point, and which land
/// answers from its height.
type Spot = (Fx, Fx, bool);

fn spot(ground: &Terrain, at: V3) -> Spot {
    (at.x, at.z, ground.on_upper(at))
}

impl Known {
    const NOTHING: Known = Known {
        floor: None,
        down: None,
    };

    /// [`Terrain::relief_at`] at `at`.
    fn floor(&self, ground: &Terrain, at: V3) -> Fx {
        match self.floor {
            Some((k, h)) if k == spot(ground, at) => h,
            _ => ground.relief_at(at),
        }
    }

    /// [`Terrain::downhill`] at `at`.
    fn downhill(&self, ground: &Terrain, at: V3) -> Option<V3> {
        match self.down {
            Some((k, d)) if k == spot(ground, at) => d,
            _ => ground.downhill(at),
        }
    }
}

/// **Walking up ground too steep to walk up**: a body on the land whose step
/// this frame (`pos` less `vel` a frame) arrives on ground with no footing --
/// [`Terrain::downhill`], steeper than `tuning::terrain_steepest` across a
/// metre -- and goes up it, keeps only the part of the step that runs along
/// the slope, or none of it. Only for a body at or under the floor where it
/// arrived: in the air nothing is climbing anything. True if the step was
/// changed, which is a wall.
///
/// **Judged by the footing, not by the frame's rise** (2026-10-13). This used
/// to compare the height one frame's step gained -- twelve centimetres of
/// walking -- with the steepest slope, and a hair of slack on top. The slack
/// let a walk up ground too steep to stand on, which then slid her back
/// down, so a bank was a stutter of steps and slides; and a seam a hand high
/// in the land was a cliff to it, which stopped her dead. Now the two rules
/// are one: where there is footing she walks, wherever her step goes; where
/// there is none she may cross it and come down it, never go up it.
fn too_steep_to_climb(ground: &Terrain, pos: &mut V3, vel: &mut V3, known: &mut Known) -> bool {
    let arrived = ground.relief_at(*pos);
    known.floor = Some((spot(ground, *pos), arrived));
    if pos.y.raw() > arrived.add(SKIN).raw() {
        return false;
    }
    let was = V3::new(
        pos.x.sub(vel.x.mul(crate::DT)),
        pos.y,
        pos.z.sub(vel.z.mul(crate::DT)),
    );
    let step_len = crate::math::wide_len(V3::new(pos.x.sub(was.x), Fx::ZERO, pos.z.sub(was.z)));
    // **A ledge in the land** -- a seam, where one shape of ground meets
    // another a little above it -- is a step like a box's: walked up when no
    // higher than `tuning::step_over` over what the steepest slope would
    // rise across the step, and a wall when higher, slid along if half the
    // step does not climb it. The footing below only sees a ledge as a slope
    // across a metre, which is how a seam a hand high stopped a fighter
    // dead (2026-10-13) and how one waist high would be walked up.
    // **Out of a hole onto the upper land** (`atlas::Upper`) there is no
    // ground behind the step to judge it from: the height it came from is
    // its own feet. Off the hole's rim boxes that is level; a body falling
    // down the hole, below the land, meets it as a wall and is not lifted.
    let out_of_a_hole = ground.on_upper(*pos) && ground.in_hole(was.x, was.z);
    let start = if out_of_a_hole {
        pos.y.min(arrived)
    } else {
        ground.relief_at(was)
    };
    // **The slope band** (`tuning::slope_band`): the last of the slope under
    // the steepest is slower going up, and its last part a scramble at a
    // fixed pace, so the edge is felt before it is a wall. Judged on the
    // slope the step itself climbs, and only on the ground, never a launch.
    if t::slope_band().raw() > 0 && vel.y.raw() <= 0 && ground.on_map() {
        let run = crate::math::wide_len(V3::new(pos.x.sub(was.x), Fx::ZERO, pos.z.sub(was.z)));
        let rise = arrived.sub(start);
        // **A plate's lip is not a slope to scramble up**: across a crack the
        // band would raise a body to the top of a step too high for it, and
        // the ledge rule below would then hold it there, taken back every
        // frame and never falling. Only where ground is breaking, so no
        // other ground moves.
        let a_step = ground.heave.line == 0
            || rise.raw() <= t::terrain_steepest().mul(run).add(t::step_over()).raw();
        if run.raw() > 0 && rise.raw() > 0 && a_step {
            // The same measure the footing is judged by: the ground's own
            // gradient where it is judged whole, the step's rise over run
            // where it is not.
            let slope = if t::slope_round() {
                ground.grade(*pos).0
            } else {
                rise.div(run)
            };
            let top = t::terrain_steepest();
            let band = t::slope_band().min(top);
            let from = top.sub(band);
            if slope.raw() > from.raw() && slope.raw() <= top.raw() {
                let scramble = from.add(band.mul(t::slope_scramble_at()));
                let pace = t::slope_scramble_pace();
                let share = if slope.raw() >= scramble.raw() || scramble.raw() <= from.raw() {
                    pace
                } else {
                    Fx::ONE.sub(
                        Fx::ONE
                            .sub(pace)
                            .mul(slope.sub(from).div(scramble.sub(from))),
                    )
                };
                pos.x = was.x.add(pos.x.sub(was.x).mul(share));
                pos.z = was.z.add(pos.z.sub(was.z).mul(share));
                vel.x = vel.x.mul(share);
                vel.z = vel.z.mul(share);
                pos.y = pos.y.min(ground.relief_at(*pos).add(SKIN));
                known.floor = None;
                if pos.y.raw() < ground.relief_at(*pos).raw() {
                    pos.y = ground.relief_at(*pos);
                }
            }
        }
    }
    // `height` is the floor at (x, z), which the arrival already knows.
    let ledge_over = |x: Fx, z: Fx, height: Fx| {
        let run = crate::math::wide_len(V3::new(x.sub(was.x), Fx::ZERO, z.sub(was.z)));
        let rise = height.sub(start);
        rise.raw() > t::terrain_steepest().mul(run).add(t::step_over()).raw()
    };
    let feet = pos.y;
    let ledge = |x: Fx, z: Fx| ledge_over(x, z, ground.relief_at(V3::new(x, feet, z)));
    if ledge_over(pos.x, pos.z, arrived) {
        if !ledge(pos.x, was.z) {
            pos.z = was.z;
            vel.z = Fx::ZERO;
        } else if !ledge(was.x, pos.z) {
            pos.x = was.x;
            vel.x = Fx::ZERO;
        } else {
            pos.x = was.x;
            pos.z = was.z;
            vel.x = Fx::ZERO;
            vel.z = Fx::ZERO;
        }
        return true;
    }
    // How far the step from `was` to (x, z) goes up the ground there, if it
    // has no footing; nothing if it has.
    let climbs_down = |x: Fx, z: Fx, down: Option<V3>| -> Option<(V3, Fx)> {
        let down = down?;
        let up = x.sub(was.x).mul(down.x).add(z.sub(was.z).mul(down.z)).neg();
        (up.raw() > 0).then_some((down, up))
    };
    let climbs = |x: Fx, z: Fx| climbs_down(x, z, ground.downhill(V3::new(x, feet, z)));
    // Where the step arrived, and what its footing is, is kept for whoever
    // asks next about this same point (`resolve_among` asks both again).
    let here = ground.downhill(*pos);
    known.down = Some((spot(ground, *pos), here));
    let Some((down, up)) = climbs_down(pos.x, pos.z, here) else {
        return false;
    };
    // Along the slope: the step less its part up it.
    let along = V3::new(pos.x.add(down.x.mul(up)), pos.y, pos.z.add(down.z.mul(up)));
    // The slope turns a little from one point to the next, so the step
    // along it at the first may climb a hair at the second: that is still
    // along it.
    let still = climbs(along.x, along.z).map_or(Fx::ZERO, |(_, up)| up);
    if still.raw() <= up.mul(Fx::ratio(1, 4)).raw() {
        let into = vel.x.mul(down.x).add(vel.z.mul(down.z)).neg().max(Fx::ZERO);
        vel.x = vel.x.add(down.x.mul(into));
        vel.z = vel.z.add(down.z.mul(into));
        pos.x = along.x;
        pos.z = along.z;
    } else {
        pos.x = was.x;
        pos.z = was.z;
        vel.x = Fx::ZERO;
        vel.z = Fx::ZERO;
    }
    // **Pushed back off the edge** (`tuning::slope_band`): a body that walks
    // straight at ground it cannot climb -- more than half its step going up
    // it, not one crossing a bank -- is slid back down it, so the edge is felt
    // as a slope that gives way rather than a wall that stops.
    if t::slope_band().raw() > 0
        && t::slope_slide_back().raw() > 0
        && ground.on_map()
        && up.raw() * 2 >= step_len.raw()
    {
        let back = t::terrain_slide().mul(crate::DT);
        let from = *pos;
        pos.x = pos.x.add(down.x.mul(back));
        pos.z = pos.z.add(down.z.mul(back));
        let floor = ground.relief_beside(from, pos.x, pos.z);
        pos.y = pos.y.min(floor.add(SKIN)).max(floor);
    }
    true
}

/// **A room's floor is a wall where it ends high over what is beside it.** A
/// room on the map keeps its own floor, and the edge of that may be a sheer
/// drop to the land with no box on it: the back of the Cliffs, from the
/// Saddle, is up to twenty-four metres. The land's own rules are asked only of
/// a step that ends on land, so one that ended on such a floor put the body on
/// top of it (2026-12-26). Higher over the feet than a step and the steepest
/// slope would rise, it is a ledge as the land's are, slid along if half the
/// step does not climb it.
fn into_a_rooms_side(ground: &Terrain, pos: &mut V3, vel: &mut V3, known: &Known) -> bool {
    let arrived = known.floor(ground, *pos);
    if pos.y.raw() >= arrived.raw() {
        return false;
    }
    let was = V3::new(
        pos.x.sub(vel.x.mul(crate::DT)),
        pos.y,
        pos.z.sub(vel.z.mul(crate::DT)),
    );
    let feet = pos.y.max(ground.relief_at(was));
    let over = |x: Fx, z: Fx| {
        let run = crate::math::wide_len(V3::new(x.sub(was.x), Fx::ZERO, z.sub(was.z)));
        let rise = ground.relief_at(V3::new(x, pos.y, z)).sub(feet);
        rise.raw() > t::terrain_steepest().mul(run).add(t::step_over()).raw()
    };
    if !over(pos.x, pos.z) {
        return false;
    }
    let (along_x, along_z) = (!over(pos.x, was.z), !over(was.x, pos.z));
    if !along_x {
        pos.x = was.x;
        vel.x = Fx::ZERO;
    }
    if along_x || !along_z {
        pos.z = was.z;
        vel.z = Fx::ZERO;
    }
    true
}

/// **Which way a side push faces**: out of the solid and level, as a unit
/// vector. Exact on a box's face, radial off a round one.
fn face_of(side: SidePush) -> V3 {
    V3::new(side.normal.0, Fx::ZERO, side.normal.1)
}

/// The velocity with its part into a side push's face taken off: what a body
/// keeps sliding round a round or turned solid.
fn off_the_face(vel: V3, side: SidePush) -> V3 {
    let (nx, nz) = side.normal;
    let into = vel.x.mul(nx).add(vel.z.mul(nz));
    if into.raw() >= 0 {
        return vel;
    }
    V3::new(vel.x.sub(nx.mul(into)), vel.y, vel.z.sub(nz.mul(into)))
}

/// Is there room for a body standing at `at`: nothing solid between its feet
/// and its head? What a step up asks of the top it would put the body on.
fn headroom(ground: &Terrain, at: V3, radius: Fx, height: Fx) -> bool {
    let feet = at.y.add(SKIN);
    let head = at.y.add(height);
    let (lo, hi) = (
        V3::new(at.x.sub(radius), feet, at.z.sub(radius)),
        V3::new(at.x.add(radius), head, at.z.add(radius)),
    );
    !ground.near_between(lo, hi).any(|s| {
        s.min.y.raw() < head.raw()
            && s.max.y.raw() > feet.raw()
            && match s.shape {
                Shape::Box => s.over(at.x, at.z, radius),
                _ => s.side_push(at.x, at.z, radius, feet, head).is_some(),
            }
    })
}

fn supported_among(ground: &Terrain, pos: V3, radius: Fx) -> bool {
    if pos.y.sub(ground.relief_at(pos)).abs().raw() <= SKIN.raw() {
        return true;
    }
    // Only a top within a skin of the feet holds them up.
    let (lo, hi) = (
        V3::new(pos.x.sub(radius), pos.y.sub(SKIN), pos.z.sub(radius)),
        V3::new(pos.x.add(radius), pos.y.add(SKIN), pos.z.add(radius)),
    );
    ground
        .near_between(lo, hi)
        .any(|s| s.over(pos.x, pos.z, radius) && pos.y.sub(s.max.y).abs().raw() <= SKIN.raw())
}

fn ground_among(ground: &Terrain, pos: V3) -> Fx {
    let mut best = ground.relief_at(pos);
    // The deck is ground to whoever is on it or above it, a step's reach
    // under it counted, and to nobody else.
    if let Some(top) = ground.deck_under(pos, t::step_over()) {
        best = best.max(top);
    }
    for s in ground.around(pos, Fx::ZERO) {
        if ground.is_deck(&s) || !s.over(pos.x, pos.z, Fx::ZERO) || s.max.y.raw() <= best.raw() {
            continue;
        }
        // **Whether it hangs is asked last**: on the map it is a sample of
        // the land under the box -- every way, rim and octave of noise near
        // it -- and asked of every box around the point first, it was most
        // of a frame on the valley's cliffs. Only a box that starts above the
        // feet can be over the head, and only one that would raise the floor
        // needs asking at all.
        let overhead = s.min.y.raw() > pos.y.raw() && ground.hangs_from(&s, pos.y);
        if !overhead {
            best = s.max.y;
        }
    }
    best
}

fn material_among(ground: &Terrain, pos: V3) -> Material {
    let top = ground_among(ground, pos);
    let floor = ground.relief_at(pos);
    if top.raw() > floor.raw() && pos.y.sub(top).abs().raw() <= SKIN.raw() {
        // The last solid in order that tops out here: the arena's own, then
        // the raised ones, searched from the end.
        let mut found = None;
        for s in ground.around(pos, Fx::ZERO) {
            if s.over(pos.x, pos.z, Fx::ZERO) && s.max.y == top {
                found = Some(s.material);
            }
        }
        if let Some(m) = found {
            return m;
        }
    }
    ground.floor_at(pos)
}

impl Arena {
    /// What the floor is made of at (x, z), ignoring every solid.
    pub fn floor_at(&self, x: Fx, z: Fx) -> Material {
        self.regions[..self.regions.len().min(MAX_REGIONS)]
            .iter()
            .rev()
            .find(|r| r.area.contains(x, z))
            .map_or(self.floor, |r| r.material)
    }

    /// Is this point still in the arena at all?
    ///
    /// Flat bounds and a ceiling of nothing: anything below the floor or
    /// outside the bounds has left, which is what a projectile needs in order
    /// to stop existing. Bodies never ask -- they are resolved against the
    /// walls instead -- so this is deliberately a *bound* rather than a
    /// collision.
    pub fn inside(&self, pos: V3) -> bool {
        let b = &self.bounds;
        pos.y.raw() >= 0
            && pos.x.raw() >= b.lo_x.raw()
            && pos.x.raw() <= b.hi_x.raw()
            && pos.z.raw() >= b.lo_z.raw()
            && pos.z.raw() <= b.hi_z.raw()
    }

    /// Where the hunt's marks are, if the arena places them itself.
    pub fn hunt_marks(&self) -> Option<&HuntMarks> {
        self.spawns.hunt.as_ref()
    }
}

/// Signed push needed to leave the span by the nearer edge.
fn min_penetration(v: Fx, lo: Fx, hi: Fx) -> Fx {
    let out_lo = lo.sub(v); // negative: push toward lo
    let out_hi = hi.sub(v); // positive: push toward hi
    if out_hi.abs().raw() < out_lo.abs().raw() {
        out_hi
    } else {
        out_lo
    }
}

// ---------------------------------------------------------------------------
// The ground as it stands this frame
// ---------------------------------------------------------------------------

/// The most solids a fight can raise at runtime: the Mireback's six slag
/// mounds and two objectives -- and, in the valley, the waystone doors that
/// are shut.
pub const MAX_RAISED: usize = 32;

/// **The ground as it stands this frame**: the arena's table -- or, in the
/// valley, the whole map around it -- the solids a fight has raised on it
/// (slag hardened out of burnt tar, a wall or a cart that is a solid, a shut
/// door), and the floor hazards lying on it.
///
/// What every query that used to take an `&Arena` takes now, because a solid
/// that appears in the middle of a fight has to stop bodies, hold up the
/// people standing on it and meet the aiming ray exactly as a table's own
/// solid does, or the overlay rule breaks on the first mound. It **derefs to
/// the [`Arena`]**, so its bounds, regions, name and marks read as before;
/// the queries that walk solids are its own and walk both lists, the arena's
/// first. Built once a frame by `World::terrain`; with nothing raised it
/// answers every question bit for bit as the arena alone does.
///
/// **On a map** ([`crate::atlas`]) the arena is the place the world is in,
/// everything is in that place's coordinates as always, and the solids are
/// the map's: a query reads the tiles near it, and every box comes back moved
/// into the place's coordinates. The neighbours are as solid as the place
/// itself, which is what makes the valley one piece.
#[derive(Clone, Copy, Debug)]
pub struct Terrain {
    pub arena: &'static Arena,
    /// The map the arena is a place on, if it is on one.
    atlas: Option<&'static Atlas>,
    /// Where the arena's own origin is on that map.
    origin: V3,
    raised: [Solid; MAX_RAISED],
    raised_len: u8,
    /// Where the raised list's earth and trees begin (`crate::heave`); the
    /// list's end where there are none.
    scenery_from: u8,
    /// Which of the raised solids are drifts (`crate::drift`), a bit each.
    moving: u32,
    /// **A sloping deck** standing on the ground (`crate::cart`): asked as a
    /// height, not as boxes, so that it can lie at any heading.
    deck: Option<Solid>,
    /// The floor hazards, placed: `crate::hazard`.
    pub floor: crate::hazard::Floor,
    /// **Broken ground** (`crate::heave`): the record, and the frame it is
    /// read on. Part of the floor's height, so of everything built on it.
    pub heave: crate::heave::Heave,
    pub now: u32,
    /// **The hunt's home**, as seen from here: what a creature reads of its
    /// own arena -- its bounds, its sites -- through. [`Den::of`] the arena
    /// itself everywhere but a valley hunt that has left home.
    pub den: Den,
}

impl std::ops::Deref for Terrain {
    type Target = Arena;
    fn deref(&self) -> &Arena {
        self.arena
    }
}

/// The solids a query reads, in order: the table's or the map's near it,
/// moved into the place's coordinates, then the raised ones.
pub struct Solids<'a> {
    own: Own<'a>,
    deck: Option<Solid>,
    raised: std::slice::Iter<'a, Solid>,
    /// Broken ground's earth and trees, and the box (x and z) asked about:
    /// there are many, and only those in it are given.
    scenery: std::slice::Iter<'a, Solid>,
    within: (V3, V3),
    /// Leave out what the camera passes through ([`Terrain::seen_around`]).
    seen: bool,
}

// The map's arm carries a few hundred bytes of tile cursors. It lives on the
// stack for one query and is never boxed: a frame does not allocate.
#[allow(clippy::large_enum_variant)]
enum Own<'a> {
    /// A table's own solids, by index; `town` is whether it is the town's,
    /// some of whose boxes the town draws whole (`hearth::drawn_whole`).
    Table {
        solids: std::iter::Enumerate<std::slice::Iter<'static, Solid>>,
        town: bool,
    },
    Map {
        atlas: &'static Atlas,
        near: crate::atlas::Near<'static>,
        origin: V3,
        _ground: std::marker::PhantomData<&'a ()>,
    },
}

impl Iterator for Solids<'_> {
    type Item = Solid;

    fn next(&mut self) -> Option<Solid> {
        let seen = self.seen;
        let own = match &mut self.own {
            Own::Table { solids, town } => solids
                .find(|(k, s)| !seen || holds_the_camera(s, *town && hearth::drawn_whole(*k)))
                .map(|(_, s)| *s),
            Own::Map {
                atlas,
                near,
                origin,
                ..
            } => {
                let mut i = near.next();
                while i.is_some_and(|k| seen && !atlas.holds_the_camera(k as usize)) {
                    i = near.next();
                }
                i
            }
            .map(|i| {
                let s = atlas.solids[i as usize];
                Solid {
                    min: s.min.sub(*origin),
                    max: s.max.sub(*origin),
                    material: s.material,
                    shape: s.shape,
                }
            }),
        };
        let (lo, hi) = self.within;
        own.or_else(|| self.deck.take())
            .or_else(|| self.raised.next().copied())
            .or_else(|| {
                // The camera passes through these, as through the map's own trees.
                self.scenery
                    .find(|s| {
                        !seen
                            && s.max.x.raw() >= lo.x.raw()
                            && s.min.x.raw() <= hi.x.raw()
                            && s.max.z.raw() >= lo.z.raw()
                            && s.min.z.raw() <= hi.z.raw()
                    })
                    .copied()
            })
    }
}

/// Whether a box keeps the camera out ([`Solid::holds_the_camera`]), or is
/// one the town draws `whole` and so cannot draw see-through: a building, a
/// prop. Those hold it off as they always did.
fn holds_the_camera(s: &Solid, whole: bool) -> bool {
    whole || s.holds_the_camera()
}

impl Atlas {
    /// **Does the map's box `k` hold the camera off**
    /// ([`Solid::holds_the_camera`])? Never a grown tree's wood
    /// (`Atlas::cut_away`), which is cut away round the line to the fighter by
    /// the tree's own drawing; always a box the town draws whole.
    pub fn holds_the_camera(&self, k: usize) -> bool {
        if self.cut_away[k] {
            return false;
        }
        // Drawn as one piece of rock from another box: nothing cuts a hole in
        // it, so a sliver at its end holds the camera as the rest does.
        if self.hidden[k] {
            return true;
        }
        let src = self.sources[k];
        let whole = self
            .places
            .get(src.place as usize)
            .is_some_and(|p| p.arena == ArenaId::HEARTH && hearth::drawn_whole(src.index as usize));
        holds_the_camera(&self.solids[k], whole)
    }
}

impl Terrain {
    /// The arena alone: nothing raised, no hazards. What a test or a tool that
    /// holds no `World` stands on.
    pub const fn bare(arena: &'static Arena) -> Terrain {
        Terrain {
            arena,
            atlas: None,
            origin: V3::ZERO,
            raised: [Solid::new(V3::ZERO, V3::ZERO); MAX_RAISED],
            raised_len: 0,
            scenery_from: u8::MAX,
            moving: 0,
            deck: None,
            floor: crate::hazard::Floor::NONE,
            heave: crate::heave::Heave::NONE,
            now: 0,
            den: Den::of(arena),
        }
    }

    /// **A place on a map**: the arena as it sits on `atlas`, with every
    /// other place on the map around it. An arena the map does not have is
    /// the arena alone.
    pub fn placed(atlas: &'static Atlas, arena: &'static Arena) -> Terrain {
        match atlas.placed(arena.id) {
            Some(p) => Terrain {
                atlas: Some(atlas),
                origin: p.at,
                ..Terrain::bare(arena)
            },
            None => Terrain::bare(arena),
        }
    }

    /// The map this ground is part of, if any.
    pub fn atlas(&self) -> Option<&'static Atlas> {
        self.atlas
    }

    /// Where the place's own origin is on the map: zero off a map.
    pub fn origin(&self) -> V3 {
        self.origin
    }

    /// The same ground with one more solid raised on it, if there is room.
    pub fn raise(&mut self, s: Solid) {
        if (self.raised_len as usize) < MAX_RAISED {
            self.raised[self.raised_len as usize] = s;
            self.raised_len += 1;
        }
    }

    /// The same ground with a [`Shape::Deck`] standing on it. There is room
    /// for one.
    pub fn set_deck(&mut self, deck: Solid) {
        self.deck = Some(deck);
    }

    /// **The deck's top under (x, z), answered only to someone asking from
    /// on it or above** -- no more than `below` under it. Somebody beside it
    /// below its edge, or beneath it, is asking about the ground.
    pub fn deck_under(&self, at: V3, below: Fx) -> Option<Fx> {
        let d = self.deck?.levelled(at.x, at.z);
        (d.over(at.x, at.z, Fx::ZERO) && at.y.add(below).raw() >= d.max.y.raw()).then_some(d.max.y)
    }

    /// Is this the deck, as a query hands it out?
    fn is_deck(&self, s: &Solid) -> bool {
        self.deck
            .is_some_and(|d| d.min == s.min && d.max.x == s.max.x && d.max.z == s.max.z)
    }

    /// The deck standing on this ground, as it lies.
    pub fn deck(&self) -> Option<&Solid> {
        self.deck.as_ref()
    }

    /// The same ground with a drift's box raised on it as it stands this
    /// frame (`crate::drift`), if there is room: a solid like any other, and
    /// -- if it is on its way between its stops this frame -- one
    /// [`Terrain::moving_face`] knows moves.
    pub fn raise_moving(&mut self, s: Solid, on_its_way: bool) {
        if (self.raised_len as usize) < MAX_RAISED {
            if on_its_way {
                self.moving |= 1 << self.raised_len;
            }
            self.raise(s);
        }
    }

    /// **Is a body at `at` against the side of a drift on its way**, the
    /// face looking `normal`? What the wall jump asks before its two rules
    /// against a ladder (`state::may_wall_jump`): a wall that is carrying you
    /// is a lift, and is climbed for as long as it goes. Waiting at a stop it
    /// is a wall like any other.
    pub fn moving_face(&self, at: V3, normal: V3) -> bool {
        let reach = t::body_radius().add(SKIN).add(SKIN).add(SKIN);
        self.raised()
            .iter()
            .enumerate()
            .filter(|(k, _)| self.moving & (1 << k) != 0)
            .any(|(_, s)| {
                let probe = at.sub(normal.scale(reach));
                s.over(probe.x, probe.z, Fx::ZERO)
                    && at.y.raw() < s.max.y.raw()
                    && at.y.add(t::body_height()).raw() > s.min.y.raw()
            })
    }

    /// What is raised from here on is broken ground's earth and trees.
    pub(crate) fn scenery_begins(&mut self) {
        self.scenery_from = self.raised_len;
    }

    /// The raised solids that are broken ground's: clods, logs, stumps.
    pub(crate) fn scenery(&self) -> &[Solid] {
        &self.raised()[(self.scenery_from as usize).min(self.raised_len as usize)..]
    }

    /// The solids raised this fight.
    pub fn raised(&self) -> &[Solid] {
        &self.raised[..self.raised_len as usize]
    }

    /// **The solids near a box** (its x and z; every height): every solid
    /// that overlaps it and possibly some that do not, in order. On a table,
    /// all of them.
    pub fn near(&self, lo: V3, hi: V3) -> Solids<'_> {
        self.near_in(lo, hi, (None, None), false)
    }

    /// [`Terrain::near`], and **only the solids that overlap the heights
    /// too**: `lo.y` to `hi.y` (a place's own, as every height here is).
    /// What a line or a body asks where it knows how high it goes -- the
    /// foot of a great tree stacks a trunk of boxes in a few tiles, and a
    /// query a few metres up wants none of the rest. On a table, all of
    /// them, as `near`.
    pub fn near_between(&self, lo: V3, hi: V3) -> Solids<'_> {
        self.near_in(lo, hi, (Some(lo.y), Some(hi.y)), false)
    }

    fn near_in(&self, lo: V3, hi: V3, y: (Option<Fx>, Option<Fx>), seen: bool) -> Solids<'_> {
        let own = match self.atlas {
            None => Own::Table {
                solids: self.arena.solids().iter().enumerate(),
                town: self.arena.id == ArenaId::HEARTH,
            },
            Some(atlas) => Own::Map {
                atlas,
                near: {
                    let near = atlas.near_between(
                        (lo.x.add(self.origin.x), lo.z.add(self.origin.z)),
                        (hi.x.add(self.origin.x), hi.z.add(self.origin.z)),
                        (
                            y.0.map_or(Fx::from_raw(i32::MIN), |v| v.add(self.origin.y)),
                            y.1.map_or(Fx::from_raw(i32::MAX), |v| v.add(self.origin.y)),
                        ),
                    );
                    if seen { near.held() } else { near }
                },
                origin: self.origin,
                _ground: std::marker::PhantomData,
            },
        };
        // The deck, as it is stood on about the middle of what is asked.
        let deck = self
            .deck
            .filter(|d| {
                d.max.x.raw() >= lo.x.raw()
                    && d.min.x.raw() <= hi.x.raw()
                    && d.max.z.raw() >= lo.z.raw()
                    && d.min.z.raw() <= hi.z.raw()
            })
            .map(|d| {
                d.levelled(
                    crate::math::midpoint(lo.x, hi.x),
                    crate::math::midpoint(lo.z, hi.z),
                )
            });
        let kept = self.raised().len() - self.scenery().len();
        Solids {
            own,
            deck,
            raised: self.raised()[..kept].iter(),
            scenery: self.scenery().iter(),
            within: (lo, hi),
            seen,
        }
    }

    /// **The solids within `reach` of a point that hold the camera off**:
    /// [`Terrain::around`] with only the boxes
    /// [`Solid::holds_the_camera`] -- large ones -- and never a grown tree's
    /// wood (`Atlas::cut_away`). What the camera keeps out of: everything else
    /// is drawn see-through round the line to the fighter instead
    /// (`game::window`, `game::grove`), because a camera shoved in by every
    /// branch and platform it passes jerks. The raised solids are all here,
    /// as they always were.
    pub fn seen_around(&self, at: V3, reach: Fx) -> Solids<'_> {
        let r = V3::new(reach, Fx::ZERO, reach);
        self.near_in(at.sub(r), at.add(r), (None, None), true)
    }

    /// [`Terrain::seen_around`], and only the solids whose top is above
    /// `above`: what a ceiling is looked for among, so the boxes at and
    /// below a fighter's head are not read.
    pub fn seen_above(&self, at: V3, reach: Fx, above: Fx) -> Solids<'_> {
        self.near_in(
            V3::new(at.x.sub(reach), above, at.z.sub(reach)),
            V3::new(at.x.add(reach), above, at.z.add(reach)),
            (Some(above), None),
            true,
        )
    }

    /// The solids within `reach` of a point, sideways.
    pub fn around(&self, at: V3, reach: Fx) -> Solids<'_> {
        let r = V3::new(reach, Fx::ZERO, reach);
        self.near(at.sub(r), at.add(r))
    }

    /// The solids near a straight line from `from`, `length` along `dir`
    /// (a unit vector), grown by `pad`.
    pub fn along(&self, from: V3, dir: V3, length: Fx, pad: Fx) -> Solids<'_> {
        let to = from.add(dir.scale(length));
        // Its heights too: the line is no taller than it climbs, grown by the
        // same pad every way, so a box above or below all of it is not near.
        let lo = V3::new(from.x.min(to.x), from.y.min(to.y), from.z.min(to.z))
            .sub(V3::new(pad, pad, pad));
        let hi = V3::new(from.x.max(to.x), from.y.max(to.y), from.z.max(to.z))
            .add(V3::new(pad, pad, pad));
        let mut near = self.near_between(lo, hi);
        // A line meets the deck as it lies, slope and all.
        if near.deck.is_some() {
            near.deck = self.deck;
        }
        near
    }

    /// **Every solid of this place**: the arena's own table and the raised
    /// ones -- or, on a map, every solid near the place's footprint. What
    /// a question about the whole place reads (a creature's planning, a
    /// tool); anything about one body or one line asks [`Terrain::near`].
    pub fn solids(&self) -> Solids<'_> {
        match self.atlas.and_then(|a| a.placed(self.arena.id)) {
            Some(p) => {
                let pad = Fx::from_int(crate::atlas::TILE_M);
                self.near(
                    V3::new(p.lo.0.sub(pad), Fx::ZERO, p.lo.1.sub(pad)).sub(self.origin),
                    V3::new(p.hi.0.add(pad), Fx::ZERO, p.hi.1.add(pad)).sub(self.origin),
                )
            }
            None => self.near(V3::ZERO, V3::ZERO),
        }
    }

    /// **Does a solid hang** -- its bottom above the floor under it? A cave's
    /// vault, a bridge: a ceiling over whatever is under it, and not ground
    /// beneath anything below it. Alone, the floor is at zero
    /// ([`Solid::hangs`]); on a map with land a tree or a crag stands on
    /// ground metres up, and is not a ceiling for being there.
    ///
    /// As it is from its own foot. **What asks about a body asks
    /// [`Terrain::hangs_from`]**, which knows where the body is.
    pub fn hangs(&self, s: &Solid) -> bool {
        self.hangs_from(s, s.min.y)
    }

    /// **Does a solid hang, to a thing at height `y`?** Where one land lies
    /// over another (`atlas::Upper`) that is a matter of which it is on. From
    /// the lower, all that stands on the upper is over its head. From the
    /// upper, a box that comes up out of the rock between them -- the rim of
    /// a hole -- stands, though there is no land where it is.
    pub fn hangs_from(&self, s: &Solid, y: Fx) -> bool {
        let Some(a) = self.atlas else {
            return s.hangs();
        };
        let x = crate::math::midpoint(s.min.x, s.max.x);
        let z = crate::math::midpoint(s.min.z, s.max.z);
        let floor = match a.upper.as_ref().map(|u| u.above.sub(self.origin.y)) {
            Some(above) if y.raw() >= above.raw() => {
                let over = V3::new(x, above, z);
                if self.on_upper(over) {
                    self.relief_at(over)
                } else {
                    above
                }
            }
            _ => self.relief_at(crate::atlas::lower_land(x, z)),
        };
        s.min.y.raw() > floor.raw()
    }

    /// A point of this place's, on the map. Off a map it is itself.
    fn on_the_map(&self, p: V3) -> V3 {
        p.add(self.origin)
    }

    /// [`Arena::relief_at`]: the floor itself, with nothing on it -- on a
    /// map, whichever place's floor is under the point, or the upper land's
    /// where that answers from `at`'s height (`atlas::Upper`). Every question
    /// about the ground is asked from the height of the thing asking; a
    /// caller with none asks from [`crate::atlas::lower_land`].
    pub fn relief_at(&self, at: V3) -> Fx {
        let still = self.still_at(at);
        if self.heave.line == 0 {
            return still;
        }
        let lift = self
            .plate_at(at)
            .map_or(Fx::ZERO, |m| self.lift_of(&m, at.x, at.z));
        still.add(self.dug(at, at.x, at.z, lift))
    }

    /// The shell fails outwards from the strike. Until the crack reaches
    /// a point it can still take weight, even after the atlas has changed.
    fn atlas_at(&self, x: Fx, z: Fx) -> Option<&'static Atlas> {
        use crate::underfall::bowl;
        let a = self.atlas?;
        if let Some(hit) = self.heave.breach() {
            let age = self.now.wrapping_sub(hit);
            let (x, z) = (x.add(self.origin.x), z.add(self.origin.z));
            if age < crate::heave::Heave::LAST_FALL
                && a.in_hole(x, z)
                && age < bowl::failure_delay(self.heave.impact()?, x, z)
            {
                return Some(bowl::intact());
            }
        }
        Some(a)
    }

    /// [`Terrain::relief_at`] with no plate of it lifted (`crate::heave`).
    pub fn still_at(&self, at: V3) -> Fx {
        match self.atlas_at(at.x, at.z) {
            None => self.arena.relief_at(at.x, at.z),
            Some(a) => a.relief_at(self.on_the_map(at)).sub(self.origin.y),
        }
    }

    /// **The plate of broken ground under a point** that has begun to move, if
    /// there is one, on the land that answers there (`crate::heave`).
    pub fn plate_at(&self, at: V3) -> Option<crate::heave::Moving> {
        if self.heave.line == 0 || self.on_upper(at) != self.heave.upper() {
            return None;
        }
        let p = self.on_the_map(at);
        self.heave.under(self.now, p.x, p.z)
    }

    /// The lift at (x, z), with what a hole does to it there
    /// (`heave::Heave::hole_at`), on the land that answers at `from`.
    fn dug(&self, from: V3, x: Fx, z: Fx, lift: Fx) -> Fx {
        if self.on_upper(from) != self.heave.upper() {
            return lift;
        }
        self.heave
            .hole_at(self.now, x.add(self.origin.x), z.add(self.origin.z))
            .map_or(lift, |hole| hole.over(lift))
    }

    /// **Has the ground at a point moved**: a plate that has begun to, or a
    /// hole?
    pub fn breaks_at(&self, at: V3) -> bool {
        self.heave.line != 0
            && (self.plate_at(at).is_some()
                || self.on_upper(at) == self.heave.upper() && {
                    let p = self.on_the_map(at);
                    self.heave.hole_at(self.now, p.x, p.z).is_some()
                })
    }

    /// How far broken ground has moved the floor under a point, up or down:
    /// nought where none has.
    pub fn plate_lift(&self, at: V3) -> Fx {
        if self.heave.line == 0 {
            return Fx::ZERO;
        }
        self.relief_at(at).sub(self.still_at(at))
    }

    /// Would a slide of `pace` along `down` end under a plate more than a
    /// step over the feet? Then it stops at its foot, rather than putting the
    /// body on its top the frame after.
    fn slides_into_a_plate(&self, pos: V3, down: V3, pace: Fx, step: Fx) -> bool {
        self.heave.line != 0 && {
            let on = pos.add(down.scale(pace));
            self.relief_at(on).sub(pos.y).raw() > step.raw()
        }
    }

    /// **Is a point inside broken ground**: under a plate that has moved, or
    /// in a clod, a log or a trunk of it? What stops a shot that flies where
    /// the land is not asked about.
    pub fn inside_a_plate(&self, at: V3) -> bool {
        (self.breaks_at(at) && at.y.raw() < self.relief_at(at).sub(SKIN).raw())
            || self.scenery().iter().any(|s| {
                at.y.raw() < s.max.y.raw()
                    && at.y.raw() > s.min.y.raw()
                    && s.over(at.x, at.z, Fx::ZERO)
            })
    }

    /// A plate's lift at (x, z) of this place, its plane carried on past its
    /// edges.
    fn lift_of(&self, plate: &crate::heave::Moving, x: Fx, z: Fx) -> Fx {
        plate.at(x.add(self.origin.x), z.add(self.origin.z))
    }

    /// [`crate::atlas::Atlas::relief_beside`]: the floor at (x, z) of the
    /// land under `from`, a hole in the upper land counting as `from`'s own.
    pub fn relief_beside(&self, from: V3, x: Fx, z: Fx) -> Fx {
        // **The plate under the asker**, carried on to the point asked about:
        // a step between two plates is a step, and never a slope.
        let lift = self
            .plate_at(from)
            .map_or(Fx::ZERO, |m| self.lift_of(&m, x, z));
        let lift = if self.heave.line == 0 {
            lift
        } else {
            self.dug(from, x, z, lift)
        };
        lift.add(match self.atlas_at(from.x, from.z) {
            Some(_)
                if self.heave.breach().is_some() && self.on_upper(from) && self.in_hole(x, z) =>
            {
                self.still_at(from)
            }
            None => self.arena.relief_at(x, z),
            Some(a) => a
                .relief_beside(
                    self.on_the_map(from),
                    x.add(self.origin.x),
                    z.add(self.origin.z),
                )
                .sub(self.origin.y),
        })
    }

    /// **The point over (x, z) a spawn is dropped onto the floor from**
    /// ([`Terrain::floor_below`]): high over everything, and under any upper
    /// land's dividing height. A mark in a place's table is on the lower land.
    pub fn over_the_lower(&self, x: Fx, z: Fx) -> V3 {
        let mut y = Fx::from_int(1000);
        if let Some(u) = self.atlas.and_then(|a| a.upper.as_ref()) {
            y = y.min(u.above.sub(self.origin.y).sub(SKIN));
        }
        V3::new(x, y, z)
    }

    /// Does the upper land answer from `at` ([`crate::atlas::Upper`])?
    pub fn on_upper(&self, at: V3) -> bool {
        self.atlas_at(at.x, at.z)
            .is_some_and(|a| a.on_upper(self.on_the_map(at)))
    }

    /// Is the upper land absent over (x, z)? Never, where there is none.
    pub fn in_hole(&self, x: Fx, z: Fx) -> bool {
        self.atlas_at(x, z)
            .is_some_and(|a| a.in_hole(x.add(self.origin.x), z.add(self.origin.z)))
    }

    /// **The lowest a floor can be**, in this place's coordinates: zero for
    /// an arena alone, whose floor is at zero; on a map, its void, which is
    /// under every place on it. What the fall rule measures a drop down to,
    /// so a fall into a place lower than this one costs what it should.
    pub fn lowest(&self) -> Fx {
        match self.atlas {
            None => Fx::ZERO,
            Some(a) => a.void.sub(self.origin.y),
        }
    }

    /// Is this a map, with land, rather than an arena fought on alone? What
    /// the slope band and the camera's floor behind are asked on: an arena's
    /// own rim is not a hillside to walk up.
    pub fn on_map(&self) -> bool {
        matches!(self.atlas, Some(a) if a.land.is_some() || a.upper.is_some())
    }

    /// **Is this point on land** -- a map's open ground, not a place's own
    /// floor? Where the steepness of the ground is a wall.
    pub fn on_land(&self, at: V3) -> bool {
        // A plate that has moved is land, wherever it was: a pad's floor too.
        if self.breaks_at(at) {
            return true;
        }
        match self.atlas {
            Some(a) if self.on_upper(at) || a.land.is_some() => {
                a.pad_at(self.on_the_map(at)).is_none()
            }
            Some(_) => false,
            // Alone, an arena's rim is land.
            None => self.arena.on_rim(at.x, at.z),
        }
    }

    /// **How steep a gradient is**, from its slope across a metre in x and in
    /// z: its whole length when `tuning::slope_round` is on, so the limit is
    /// the same whichever way the ground faces, else the larger of the two
    /// axes, which let a diagonal bank through at about 1.4 times the limit.
    pub fn steep_by(gx: Fx, gz: Fx) -> Fx {
        if t::slope_round() {
            crate::math::wide_len(V3::new(gx, Fx::ZERO, gz))
        } else {
            gx.abs().max(gz.abs())
        }
    }

    /// The rise across a metre in x and in z, of the land under `at`
    /// ([`Terrain::relief_beside`]).
    fn rises(&self, at: V3) -> (Fx, Fx) {
        let e = Fx::ratio(1, 2);
        let h = |x: Fx, z: Fx| self.relief_beside(at, x, z);
        (
            h(at.x.add(e), at.z).sub(h(at.x.sub(e), at.z)),
            h(at.x, at.z.add(e)).sub(h(at.x, at.z.sub(e))),
        )
    }

    /// **How steep the land is here and which way it rises**: the slope
    /// across a metre (the larger of the two axes, as [`Terrain::downhill`]
    /// judges it) and the flat direction up it, if there is any.
    pub fn grade(&self, at: V3) -> (Fx, Option<V3>) {
        let (gx, gz) = self.rises(at);
        let s = Self::steep_by(gx, gz);
        if gx.raw() == 0 && gz.raw() == 0 {
            return (s, None);
        }
        (
            s,
            Some(crate::math::wide_normalized(V3::new(gx, Fx::ZERO, gz))),
        )
    }

    /// Is this a place on a map, with land round it? An arena fought on
    /// alone has a floor of its own and a rim, not land.
    pub fn on_a_map(&self) -> bool {
        self.atlas.is_some()
    }

    /// **How the ground reads at a point, to whoever draws it**: [`Footing::Walk`]
    /// where a body stands, [`Footing::Wall`] where the land is steeper than
    /// the live limit (`tuning::terrain_steepest`, whole-length with
    /// `SlopeRound`). The same question the walk asks ([`Terrain::downhill`]),
    /// so what is drawn is what holds. Climbing a wall is jumping and dashing.
    pub fn footing_at(&self, at: V3) -> Footing {
        if self.downhill(at).is_none() {
            Footing::Walk
        } else {
            Footing::Wall
        }
    }

    /// **Which way is down**, flat, if the land here is too steep to stand
    /// on: a unit vector down the slope. `None` where it is walkable.
    pub fn downhill(&self, at: V3) -> Option<V3> {
        let (gx, gz) = self.rises(at);
        if Self::steep_by(gx, gz).raw() <= t::terrain_steepest().raw() {
            return None;
        }
        let down = V3::new(gx.neg(), Fx::ZERO, gz.neg());
        Some(crate::math::wide_normalized(down))
    }

    /// Is the floor one plane here? [`relief::is_flat`], for whichever place
    /// is under the point.
    pub fn is_flat_at(&self, at: V3) -> bool {
        let p = self.on_the_map(at);
        if self.heave.line != 0 && self.heave.near(p.x, p.z) {
            return false;
        }
        match self.atlas {
            None => self.arena.is_flat_at(at.x, at.z),
            Some(a) => a.is_flat_at(self.on_the_map(at)),
        }
    }

    /// [`Arena::floor_at`]: what the floor is made of, ignoring every solid.
    pub fn floor_at(&self, at: V3) -> Material {
        match self.atlas {
            None => self.arena.floor_at(at.x, at.z),
            Some(a) => a.floor_at(self.on_the_map(at)),
        }
    }

    /// **How deep the water is over the ground here** (`Atlas::water_depth_at`),
    /// in this place's coordinates: `None` on dry ground and in an arena
    /// fought on alone, whose water is a box to stand on and not a depth.
    pub fn water_depth_at(&self, at: V3) -> Option<Fx> {
        self.atlas
            .and_then(|a| a.water_depth_at(self.on_the_map(at)))
    }

    /// **The water's surface over a point**, in this place's coordinates:
    /// `None` on dry ground and in an arena fought on alone, as
    /// [`Terrain::water_depth_at`] (`Atlas::water_surface_at`).
    pub fn water_surface_at(&self, at: V3) -> Option<Fx> {
        let a = self.atlas?;
        a.water_surface_at(self.on_the_map(at))
            .map(|s| s.sub(self.origin.y))
    }

    /// **The surface of water a thing can be in**, in this place's
    /// coordinates (`Atlas::swim_surface_at`).
    pub fn swim_surface_at(&self, at: V3) -> Option<Fx> {
        let a = self.atlas?;
        a.swim_surface_at(self.on_the_map(at))
            .map(|s| s.sub(self.origin.y))
    }

    /// [`Arena::inside`]: is a point still in the world at all? On a map,
    /// anywhere over the map and above its void.
    pub fn inside(&self, pos: V3) -> bool {
        match self.atlas {
            None => self.arena.inside(pos),
            Some(a) => {
                let p = pos.add(self.origin);
                p.y.raw() >= a.void.raw()
                    && p.x.raw() >= a.lo.0.raw()
                    && p.x.raw() <= a.hi.0.raw()
                    && p.z.raw() >= a.lo.1.raw()
                    && p.z.raw() <= a.hi.1.raw()
            }
        }
    }

    /// [`Arena::resolve`], against the raised solids too. A fighter's: it
    /// walks up a step (`tuning::step_over`), which nothing else does.
    pub fn resolve(&self, pos: V3, vel: V3, was_grounded: bool) -> Resolved {
        resolve_among(
            self,
            pos,
            vel,
            was_grounded,
            t::body_radius(),
            t::body_height(),
            t::step_over(),
        )
    }

    /// **A fighter's own step**: [`Terrain::resolve`], and down ground too
    /// steep to stand on, on the map, a slide at `tuning::slide_pace` with the
    /// feet on it ([`Resolved::bank`]). An arena fought on alone keeps what its
    /// fights were measured on; so does everything else that asks where a
    /// fighter's body fits.
    pub fn resolve_a_step(&self, pos: V3, vel: V3, was_grounded: bool) -> Resolved {
        resolve_asking::<true>(
            self,
            pos,
            vel,
            was_grounded,
            t::body_radius(),
            t::body_height(),
            t::step_over(),
            self.on_map(),
        )
    }

    /// [`Arena::resolve_sized`], against the raised solids too.
    pub fn resolve_sized(
        &self,
        pos: V3,
        vel: V3,
        was_grounded: bool,
        radius: Fx,
        height: Fx,
    ) -> Resolved {
        resolve_among(self, pos, vel, was_grounded, radius, height, Fx::ZERO)
    }

    /// [`Arena::ground_under`], with the raised solids standing on the floor.
    ///
    /// **From high over the Underfall's pit this is the roof's top**, 180 m up,
    /// for the roof stands from under the height the two lands are parted at.
    /// To put somebody on the pit's floor ask [`Terrain::floor_below`] from
    /// [`Terrain::over_the_lower`].
    pub fn ground_under(&self, pos: V3) -> Fx {
        ground_among(self, pos)
    }

    /// **The floor a point is over**: the highest top under it that is no
    /// higher than the point itself (a skin's slack), or the floor. Unlike
    /// [`Terrain::ground_under`] a tower beside you is not under a point at
    /// your feet. What a floor marker is drawn on: the Cliffs' plateau, not the
    /// shelf twelve metres under it.
    pub fn floor_below(&self, pos: V3) -> Fx {
        let mut best = self.relief_at(pos);
        if let Some(top) = self.deck_under(pos, SKIN) {
            best = best.max(top);
        }
        for s in self.around(pos, Fx::ZERO) {
            let top = s.max.y;
            // Whether it hangs last: on the map it is a sample of the land.
            if !self.is_deck(&s)
                && s.over(pos.x, pos.z, Fx::ZERO)
                && top.raw() <= pos.y.add(SKIN).raw()
                && top.raw() > best.raw()
                && !self.hangs_from(&s, pos.y)
            {
                best = top;
            }
        }
        best
    }

    /// **Is `y` under the floor [`Terrain::floor_below`] finds at `pos`, less
    /// `over`?** The same answer as `y < floor_below(pos) + over`, asked
    /// without the scan of boxes where the land alone settles it: the floor
    /// is never under the land's relief, and a box or the deck counts only at
    /// or under `pos.y + SKIN`, so it is never over the larger of the two.
    pub fn floor_holds(&self, pos: V3, y: Fx, over: Fx) -> bool {
        let relief = self.relief_at(pos);
        if y.raw() < relief.add(over).raw() {
            return true;
        }
        if y.raw() >= relief.max(pos.y.add(SKIN)).add(over).raw() {
            return false;
        }
        y.raw() < self.floor_below(pos).add(over).raw()
    }

    /// [`Terrain::near`] (or [`Terrain::seen_around`], `seen`) for a box that
    /// holds a point `reach` either way, **and only the solids that overlap
    /// `reach` up and down from `y` too**: what a query about one point asks
    /// (`camera::eye_under`). The same boxes as `near` gives that a point at
    /// `y` can be inside.
    pub fn near_point(&self, at: V3, reach: Fx, seen: bool) -> Solids<'_> {
        let r = V3::new(reach, reach, reach);
        let (lo, hi) = (at.sub(r), at.add(r));
        self.near_in(lo, hi, (Some(lo.y), Some(hi.y)), seen)
    }

    /// [`Arena::material_under`], with the raised solids' tops.
    pub fn material_under(&self, pos: V3) -> Material {
        material_among(self, pos)
    }

    /// **How much of a wall stands behind a body** (2026-10-20): the height
    /// of face, from `feet` up to `feet + height`, that solids cover just
    /// behind a body at `at` against a face looking along `normal` -- the
    /// shortest of three columns, at the body's middle and `half_wide`
    /// either side along the face. Several solids stacked up one face are
    /// counted together. What `state::cling_to_the_wall` asks before a face
    /// is slid on or jumped off: the side of a thin slab covers a hand's
    /// height of the body, and a post's side is narrow.
    pub fn wall_face(&self, at: V3, normal: V3, radius: Fx, height: Fx, half_wide: Fx) -> Fx {
        let (feet, head) = (at.y, at.y.add(height));
        let mid = feet.add(height.mul(Fx::ratio(1, 2)));
        let depth = radius.add(SKIN).add(SKIN);
        let behind = V3::new(
            at.x.sub(normal.x.mul(depth)),
            at.y,
            at.z.sub(normal.z.mul(depth)),
        );
        let across = V3::new(normal.z.neg(), Fx::ZERO, normal.x);
        let mut least = height;
        for k in [-1, 0, 1] {
            let side = half_wide.mul(Fx::from_int(k));
            let (x, z) = (
                behind.x.add(across.x.mul(side)),
                behind.z.add(across.z.mul(side)),
            );
            let mut covered = Fx::ZERO;
            for s in self.around(V3::new(x, at.y, z), SKIN) {
                if !s.covers_at(x, z, mid, Fx::ZERO) {
                    continue;
                }
                let lo = s.min.y.max(feet);
                let hi = s.max.y.min(head);
                if hi.raw() > lo.raw() {
                    covered = covered.add(hi.sub(lo));
                }
            }
            least = least.min(covered);
        }
        least.min(height)
    }

    /// **What a wall is made of**, at a point on its face: the material of
    /// the solid whose side covers that point within `pad`, or `None` where
    /// the wall is the land's own (a rim, a crag's slope), which is rock.
    /// Read-only, and asked only by what draws and sounds a wall slide
    /// (2026-10-20): the simulation never needs to know.
    pub fn material_of_face(&self, at: V3, pad: Fx) -> Option<Material> {
        let mut found = None;
        for s in self.around(at, pad) {
            if s.covers_at(at.x, at.z, at.y, pad)
                && at.y.raw() >= s.min.y.sub(pad).raw()
                && at.y.raw() <= s.max.y.add(pad).raw()
            {
                found = Some(s.material);
            }
        }
        found
    }

    /// **The lowest ceiling near a point, sloped**: for every solid hanging
    /// from the roof whose underside is above `above`, its underside plus
    /// `slope` for each metre the point stands outside its footprint (the
    /// larger of the two flat distances). Directly under a solid it is the
    /// underside, as [`Terrain::ceiling_over`] says; walking out from under an
    /// edge it rises away instead of vanishing. That is what keeps the eye
    /// (`camera::eye_under`) from jumping as it or the fighter crosses an
    /// edge: on a course every island hangs, and a hard footprint test popped
    /// the eye down and up again as you passed under one (2026-10-04, from
    /// play: "the camera jumped on me").
    ///
    /// The arena's own solids only, as it always was: a raised solid stands
    /// on the floor and is never a ceiling.
    pub fn ceiling_near(&self, x: Fx, z: Fx, above: Fx, slope: Fx) -> Option<Fx> {
        let mut best: Option<Fx> = None;
        let at = V3::new(x, Fx::ZERO, z);
        // Not a grown tree's limb: the eye is not held under every branch
        // overhead, which in the Wood shoved it down at each one it passed
        // under (2026-10-16, from play); the tree is cut away round the eye's
        // line instead (`game::grove`).
        for s in self.without_raised(self.seen_above(at, CEILING_REACH, above)) {
            if s.min.y.raw() <= above.raw() {
                continue;
            }
            let at = s.min.y.add(s.outside_at(x, z, s.min.y).mul(slope));
            // Whether it hangs last: it is the dearer question, and a solid
            // that is no lower than the best so far changes nothing.
            if best.is_none_or(|b| at.raw() < b.raw()) && self.hangs_from(&s, above) {
                best = Some(at);
            }
        }
        best
    }

    /// **The lowest ceiling over a point**: the underside of the lowest solid
    /// hanging from the roof whose footprint covers it and whose underside is
    /// above `above`. What keeps the eye inside a cave (`camera::eye_under`).
    pub fn ceiling_over(&self, x: Fx, z: Fx, above: Fx) -> Option<Fx> {
        let mut best: Option<Fx> = None;
        let at = V3::new(x, Fx::ZERO, z);
        for s in self.without_raised(self.seen_above(at, Fx::ZERO, above)) {
            if s.min.y.raw() <= above.raw()
                || !s.under(x, z, Fx::ZERO)
                || !self.hangs_from(&s, above)
            {
                continue;
            }
            if best.is_none_or(|b| s.min.y.raw() < b.raw()) {
                best = Some(s.min.y);
            }
        }
        best
    }

    /// A query's own solids, leaving off the raised ones.
    fn without_raised<'a>(&self, mut solids: Solids<'a>) -> Solids<'a> {
        solids.raised = [].iter();
        solids
    }

    /// **The edge a fighter at `pos` could take hold of** (2026-10-16,
    /// `state::catch_a_ledge`): the rim of a solid's top whose height above
    /// the feet is between `lo` and `hi`, no further from the body than its
    /// radius and `reach`. The nearest such rim wins, the first in order among
    /// equals.
    ///
    /// **An edge is a hold because it is an edge** (2026-12-23, the owner: "a
    /// ledge can be grabbed because it's a ledge"): a top with a face under it.
    /// Whether the hanging body has room beside the rock is not asked. Until
    /// then it was, and a stone that widened downward, had a second rock
    /// locked into it or a lump under its rim refused in silence. So:
    ///
    /// - **Where the rock comes out under the rim, she hangs out from it**, as
    ///   far as `tuning::ledge_lean` and no further than she must
    ///   ([`Edge::out`]). Where not even that is clear she hangs all the same,
    ///   her body against the rock and into it: a hold is never refused.
    /// - **Held off by the rock, she reaches in as far** as she would hang out.
    /// - **Under an overhang** the rim is over or behind her: it is taken from
    ///   up to `tuning::ledge_under` inside it.
    ///
    /// The last two are holds for the top they lead to, so only where there is
    /// room to stand on it ([`Terrain::room_on_top`]). A sheer edge a body fits
    /// beside is one whatever is over it, to go along hand over hand.
    ///
    /// What is not an edge: a seam between two tops within a step of each
    /// other; and one with somewhere to stand less than a hang below it, which
    /// is a step down.
    /// Only a solid's top is a ledge: land too steep to climb is a slope, as
    /// it is to the wall slide.
    pub fn ledge_near(&self, pos: V3, lo: Fx, hi: Fx, reach: Fx, depth: Fx) -> Option<Edge> {
        let radius = t::body_radius();
        let height = t::body_height();
        let near = radius.add(reach);
        let far = near.add(t::ledge_lean());
        let mut best: Option<(Fx, Edge)> = None;
        for s in self.around(pos, far) {
            let top = s.max.y;
            let rel = top.sub(pos.y);
            if rel.raw() < lo.raw() || rel.raw() > hi.raw() {
                continue;
            }
            let Some(((ex, ez), normal, d)) = s.rim_from(pos.x, pos.z) else {
                continue;
            };
            if d.raw() > far.raw() || d.raw() < t::ledge_under().neg().raw() {
                continue;
            }
            // Inside the rim only where it is the stone itself that goes in
            // under it: a slab she is under is a ceiling.
            // (A body pressed against a turned slab is left a hair inside a
            // radius of it by the rounding: that is beside it. Read as over
            // the top, holding into a ledge was what refused it.)
            let inside = d.raw() < radius.sub(SKIN).raw();
            if inside && !s.narrows_down() {
                continue;
            }
            // How far from where she would hang.
            let off = d.sub(radius).abs();
            if best.is_some_and(|(b, _)| b.raw() <= off.raw()) {
                continue;
            }
            let mut edge = Edge {
                at: V3::new(ex, top, ez),
                normal,
                out: Fx::ZERO,
            };
            // **A face under it**: a body's radius out from the rim the
            // ground is more than a step down. Two boxes side by side are one
            // floor.
            let beyond = edge
                .at
                .add(normal.scale(radius))
                .sub(V3::new(Fx::ZERO, SKIN, Fx::ZERO));
            if self.ground_under(beyond).raw() > top.sub(t::step_over()).raw() {
                continue;
            }
            // **Somewhere to stand right there is a step down**, not a hang.
            let hang = edge.hang(depth);
            if self.stands_under(hang) {
                continue;
            }
            // On broken ground a low log or clod is no hold: hanging from it
            // would put the feet under the ground.
            if self.heave.line != 0 && self.relief_at(hang).raw() > hang.y.raw() {
                continue;
            }
            let fits = headroom(self, hang, radius, height);
            // Further than an arm's reach only for a body the rock holds off:
            // one that could come no nearer.
            if d.raw() > near.raw()
                && (fits || headroom(self, pos.sub(normal.scale(FEEL_ALONG)), radius, height))
            {
                continue;
            }
            // Beside the rock, or in under the rim, it is a hold for the top
            // it leads to: a strip with no room to stand on is none. (A sheer
            // edge with no room over it is hung from and gone along.)
            if (!fits || inside) && !self.room_on_top(edge) {
                continue;
            }
            if !fits {
                edge.out = self.lean_out(edge, depth);
                if self.stands_under(edge.hang(depth)) {
                    continue;
                }
            }
            best = Some((off, edge));
        }
        if self.heave.line != 0 {
            self.plate_edge_near(pos, lo, hi, near, depth, &mut best);
        }
        best.map(|(_, e)| e)
    }

    /// **The edges of broken ground** (`crate::heave`), by the rules of a
    /// box's: a plate that stands over its neighbour, or over ground that
    /// never moved, has its rim along the straight crack between them. The
    /// body is on the lower side, so its own cell is the lower one and the
    /// cracks round it are asked, each for the higher ground past it.
    fn plate_edge_near(
        &self,
        pos: V3,
        lo: Fx,
        hi: Fx,
        near: Fx,
        depth: Fx,
        best: &mut Option<(Fx, Edge)>,
    ) {
        let radius = t::body_radius();
        let p = pos.add(self.origin);
        if !self.heave.near(p.x, p.z) {
            return;
        }
        crate::heave::cracks(p.x, p.z, near, |at, normal, far| {
            let off = far.sub(radius).abs();
            if best.is_some_and(|(b, _)| b.raw() <= off.raw()) {
                return;
            }
            let (x, z) = (at.x.sub(self.origin.x), at.z.sub(self.origin.z));
            let rim = V3::new(x, pos.y, z);
            let (inside, outside) = (
                rim.sub(normal.scale(PAST_A_CRACK)),
                rim.add(normal.scale(PAST_A_CRACK)),
            );
            if self.plate_at(inside).is_none() && self.plate_at(outside).is_none() {
                return;
            }
            let top = self.relief_beside(inside, x, z);
            let rel = top.sub(pos.y);
            if rel.raw() < lo.raw() || rel.raw() > hi.raw() {
                return;
            }
            let edge = Edge {
                at: V3::new(x, top, z),
                normal,
                out: PLATE_EDGE,
            };
            if !self.plate_edge_holds(edge, depth) {
                return;
            }
            // Something solid where she would hang: a hold only for the top
            // it leads to, as a box's is.
            if !headroom(self, edge.hang(depth), radius, t::body_height())
                && !self.room_on_top(edge)
            {
                return;
            }
            *best = Some((off, edge));
        });
    }

    /// **Is a plate's edge still an edge**: the ground a body's radius out from
    /// it more than a step under it, and nowhere to stand at or over the feet
    /// of a body hanging there.
    pub fn plate_edge_holds(&self, edge: Edge, depth: Fx) -> bool {
        let beyond = edge
            .at
            .add(edge.normal.scale(t::body_radius()))
            .sub(V3::new(Fx::ZERO, SKIN, Fx::ZERO));
        let hang = edge.hang(depth);
        self.ground_under(beyond).raw() <= edge.at.y.sub(t::step_over()).raw()
            && self.relief_at(hang).raw() < hang.y.raw()
            && !self.stands_under(hang)
    }

    /// **How high a held plate edge's rim stands**: the plate just inside it,
    /// carried out to the rim.
    pub(crate) fn plate_rim(&self, edge: Edge) -> Fx {
        let inside = edge.at.sub(edge.normal.scale(PAST_A_CRACK));
        self.relief_beside(inside, edge.at.x, edge.at.z)
    }

    /// Is there a floor at or over the feet of a body hanging at `hang`, with
    /// room to stand on it?
    fn stands_under(&self, hang: V3) -> bool {
        let floor = self.floor_below(hang);
        floor.raw() >= hang.y.raw()
            && headroom(
                self,
                V3::new(hang.x, floor, hang.z),
                t::body_radius(),
                t::body_height(),
            )
    }

    /// Has a body hanging from `edge` clear air to hang in?
    pub fn hangs_clear(&self, edge: Edge, depth: Fx) -> bool {
        headroom(self, edge.hang(depth), t::body_radius(), t::body_height())
    }

    /// How far out from a sheer face's hang a body has to be to hang from
    /// `edge` clear of the rock, up to `tuning::ledge_lean`; nought, against the
    /// face, where that is not enough.
    fn lean_out(&self, edge: Edge, depth: Fx) -> Fx {
        let radius = t::body_radius();
        let height = t::body_height();
        let mut out = FEEL_ALONG;
        while out.raw() <= t::ledge_lean().raw() {
            if headroom(self, Edge { out, ..edge }.hang(depth), radius, height) {
                return out;
            }
            out = out.add(FEEL_ALONG);
        }
        Fx::ZERO
    }

    /// **Where a body that lets go of `edge` starts to fall**: where it hung,
    /// or, if there was rock there, the first clear spot out from the face --
    /// so nothing has to push it out of a stone.
    pub fn let_go_at(&self, edge: Edge, depth: Fx) -> V3 {
        let hang = edge.hang(depth);
        let radius = t::body_radius();
        (0..30)
            .map(|k| hang.add(edge.normal.scale(FEEL_ALONG.mul(Fx::from_int(k)))))
            .find(|at| headroom(self, *at, radius, t::body_height()))
            .unwrap_or(hang)
    }

    /// **Where a body that climbs `edge` ends up standing**: on its top, or on
    /// one no more than a step over it that covers the same spot (a stone's
    /// second rock a hand under the first), if there is room to stand there.
    pub fn foothold(&self, edge: Edge) -> Option<V3> {
        let radius = t::body_radius();
        let mut stand = edge.stand();
        if edge.of_a_plate() {
            // A plate's top is a tilted plane: the floor is asked where she
            // would stand, within a step of the rim.
            let inside = edge.at.sub(edge.normal.scale(PAST_A_CRACK));
            let floor = self.relief_beside(inside, stand.x, stand.z);
            let here = self.relief_at(V3::new(stand.x, floor, stand.z));
            if here.sub(floor).abs().raw() > t::step_over().raw() {
                return None;
            }
            stand.y = here;
        }
        let most = stand.y.add(t::step_over());
        if !supported_among(self, stand, radius) {
            return None;
        }
        for s in self.around(stand, radius) {
            if s.max.y.raw() > stand.y.raw()
                && s.max.y.raw() <= most.raw()
                && s.over(stand.x, stand.z, radius)
            {
                stand.y = s.max.y;
            }
        }
        headroom(self, stand, radius, t::body_height()).then_some(stand)
    }

    /// **Can a body climb up on to this edge's top**: is there a top under
    /// where it would stand (`Edge::stand`), and room to stand there? What
    /// the climb asks before it starts; an edge with no room over it -- a
    /// shelf under a roof, a lip in a wall -- is hung from and gone along,
    /// never climbed.
    pub fn room_on_top(&self, edge: Edge) -> bool {
        self.foothold(edge).is_some()
    }

    /// **Is something hung over where a body would stand** on this edge's
    /// top: a ceiling over it, or a solid that starts at the top or above it, in the way of its head? A shelf under
    /// a vault is hung from on purpose and gone along; a wall standing on the
    /// floor beside a rim (the next tread of a heap) is not a roof, and a hold
    /// with no room under open sky has nowhere to go (`state::hang_on`).
    pub fn roofed(&self, edge: Edge) -> bool {
        let stand = edge.stand();
        let radius = t::body_radius();
        let feet = stand.y.add(SKIN);
        let head = stand.y.add(t::body_height());
        // A ceiling within reach of the hold, not a cavern's lid a hundred
        // metres up, which is open sky to somebody on a rim.
        let near = head.add(t::body_height());
        if self
            .ceiling_over(stand.x, stand.z, stand.y)
            .is_some_and(|c| c.raw() < near.raw())
        {
            return true;
        }
        self.around(stand, radius).any(|s| {
            s.min.y.raw() < head.raw()
                && s.max.y.raw() > feet.raw()
                && match s.shape {
                    Shape::Box => s.over(stand.x, stand.z, radius),
                    _ => s.side_push(stand.x, stand.z, radius, feet, head).is_some(),
                }
                // Over the top, not standing up through it: a wall beside a
                // rim runs down past it.
                && s.min.y.raw() >= stand.y.sub(SKIN).raw()
                // And over the hands: a rock standing back from the rim is a
                // wall on a strip, with the sky over it.
                && s.outside_at(edge.at.x, edge.at.z, head.min(s.max.y)).raw() <= SKIN.raw()
        })
    }

    /// **A creature against the solids** (for a species that `collides`): an
    /// upright cylinder of `radius`, pushed out sideways only, along the
    /// shallower axis, of every solid standing on the floor whose top is at
    /// least `step` above its feet. It never stands on a solid and is never
    /// pushed down from under one -- a creature steps over what is low, walks
    /// into what is not, and passes under a vault, whose lintels are a cave's
    /// business to make tall enough.
    ///
    /// Returns where it ends up and the push that got it there, which is zero
    /// when it touched nothing: the species' `bumped` hook reads it.
    pub fn fence(&self, mut pos: V3, radius: Fx, step: Fx) -> (V3, V3) {
        let start = pos;
        for solid in self.around(pos, radius.add(RESOLVE_REACH)) {
            if solid.max.y.raw() <= pos.y.add(step).raw() || self.hangs_from(&solid, pos.y) {
                continue;
            }
            if let Some(side) = solid.side_push(pos.x, pos.z, radius, pos.y, solid.max.y) {
                pos.x = pos.x.add(side.push.0);
                pos.z = pos.z.add(side.push.1);
            }
        }
        (pos, pos.sub(start))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Asking first whether anything is touched changes nothing**: bodies
    /// put in, on, under and beside boxes all over the two maps and in arenas
    /// alone, resolved both ways, and the two queries that read only the boxes
    /// at a body's height against reading them all.
    #[test]
    fn a_resolve_that_asks_first() {
        let grounds = [
            Terrain::placed(crate::atlas::underfall(), ArenaId::UNDERFALL.get()),
            Terrain::placed(crate::atlas::valley(), ArenaId::HEARTH.get()),
            Terrain::placed(crate::atlas::valley(), ArenaId::SPIRE.get()),
            Terrain::placed(crate::atlas::valley(), ArenaId::WOOD.get()),
            Terrain::bare(ArenaId::PROVING_GROUND.get()),
            Terrain::bare(ArenaId::KILNWORKS.get()),
        ];
        let (radius, height, step) = (t::body_radius(), t::body_height(), t::step_over());
        let mut seed = 1u64;
        let mut roll = move |span: Fx| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let r = (seed >> 33) as i64 % (2 * span.raw() as i64 + 1);
            Fx::from_raw((r - span.raw() as i64) as i32)
        };
        let (mut moved, mut free) = (0u32, 0u32);
        for g in &grounds {
            let solids: Vec<Solid> = match g.atlas() {
                Some(a) => a.solids.to_vec(),
                None => g.arena.solids().to_vec(),
            };
            let tries = 60_000 / solids.len() + 1;
            let stride = solids.len() / 60_000 + 1;
            for s in solids.iter().step_by(stride) {
                for k in 0..tries {
                    let half = |a: Fx, b: Fx| Fx::from_raw((b.raw() - a.raw()) / 2);
                    let out = Fx::ratio(1, 2);
                    let (hx, hz) = (half(s.min.x, s.max.x), half(s.min.z, s.max.z));
                    let at = V3::new(
                        s.min.x.add(hx).add(roll(hx.add(out))),
                        // Its top, its foot, or anywhere up it.
                        match k % 3 {
                            0 => s.max.y.add(roll(out)),
                            1 => s.min.y.sub(height).add(roll(out)),
                            _ => s.max.y.sub(roll(Fx::from_int(4)).abs()),
                        },
                        s.min.z.add(hz).add(roll(hz.add(out))),
                    )
                    .sub(g.origin());
                    let vel = V3::new(
                        roll(Fx::from_int(12)),
                        roll(Fx::from_int(20)),
                        roll(Fx::from_int(12)),
                    );
                    for was in [false, true] {
                        let a =
                            resolve_asking::<true>(g, at, vel, was, radius, height, step, false);
                        let b =
                            resolve_asking::<false>(g, at, vel, was, radius, height, step, false);
                        assert_eq!(
                            (a.pos, a.vel, a.grounded, a.wall, a.wall_normal),
                            (b.pos, b.vel, b.grounded, b.wall, b.wall_normal),
                            "{} at {at:?} going {vel:?}",
                            g.arena.name
                        );
                        if a.pos == at { free += 1 } else { moved += 1 }
                    }
                    let holds = pos_held(g, at, radius);
                    assert_eq!(supported_among(g, at, radius), holds, "held at {at:?}");
                    assert_eq!(headroom(g, at, radius, height), room(g, at, radius, height));
                }
            }
        }
        assert!(
            moved > 50_000 && free > 50_000,
            "{moved} moved, {free} free"
        );
    }

    /// [`supported_among`], reading every box round the body.
    fn pos_held(g: &Terrain, pos: V3, radius: Fx) -> bool {
        pos.y.sub(g.relief_at(pos)).abs().raw() <= SKIN.raw()
            || g.around(pos, radius).any(|s| {
                s.over(pos.x, pos.z, radius) && pos.y.sub(s.max.y).abs().raw() <= SKIN.raw()
            })
    }

    /// [`headroom`], reading every box round the body.
    fn room(g: &Terrain, at: V3, radius: Fx, height: Fx) -> bool {
        let (feet, head) = (at.y.add(SKIN), at.y.add(height));
        !g.around(at, radius).any(|s| {
            s.min.y.raw() < head.raw()
                && s.max.y.raw() > feet.raw()
                && match s.shape {
                    Shape::Box => s.over(at.x, at.z, radius),
                    _ => s.side_push(at.x, at.z, radius, feet, head).is_some(),
                }
        })
    }
}
