//! **The ecology run, second half: where each kind dens and where it feeds**
//! (`docs/world/creatures/generator/ecology.md`).
//!
//! [`super::homes`] put a kind at the next free point of a table chosen by a
//! few gene rules, which is a lattice and not an ecology. This puts it where
//! its *life* is, from what [`super::ecology`] found:
//!
//! 1. **A feeding ground** ([`Placement::feed`]): where its food is.
//!    A grazer's is the best of the place's grazing -- the lake mat, the
//!    spill, the open grass or the litter under the crowns -- by a field
//!    over the ground ([`field`]), spread from the others that graze the same
//!    food ([`CROWD`]) so a herd of kinds does not stand on one spot. A
//!    hunter's is the middle of where its prey feeds, weighted by how
//!    easily it takes each and how much of it there is. A scavenger's is the
//!    middle of where things die: the carcass where there is one, and the
//!    feeding grounds of the kinds the hunters take, by how much they take.
//! 2. **A den** ([`Placement::den`]), a spot of the kind of ground its body
//!    suits -- its [`Haunt`], by the genes, as before (`homes::haunt`: the
//!    water, a wall's foot, the floor; `homes::wood_haunt`: the trees, soft
//!    open ground, the clearing, the rest) -- nearest its feeding ground,
//!    with cover for a hunter that lies in wait, away from the dens of what
//!    eats it, at least [`SPACING`] from every other den. A kind with the
//!    fewest places it could be is placed first.
//! 3. **The den rule** ([`WAY_OFF`], the Underfall's): no huge creature that
//!    [`fights_at_home`] dens within thirty metres of a way through the
//!    place. One the second step put there is moved, up the crossing to the
//!    open ground off the ways ([`Ground::wilds`]); nobody else moves for it.
//!
//! The ground it chooses among is **real**: [`Ground`] is a lattice of the
//! place read through [`crate::arena::Terrain`] and kept where the homes
//! tests keep a home (dry or wet by its haunt, level, walkable, clear of a
//! trunk and of the ways in), with the old tables' points added.
//!
//! Offline, allocating, deterministic, integer: like [`super::ecology`].

use super::ecology::{FLOOR, Model, Report, SCALE, WATER, isqrt};
use super::habitat::{Band, Feeding, FoodWhere, Mode};
use super::homes::{self, Haunt};
use super::place::Place;
use super::{Genome, Medium};
use crate::Class;
use crate::arena::wood::{GIANTS, WAY};
use crate::arena::{ArenaId, Terrain};
use crate::atlas::lower_land;
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::V3;
use crate::state::World;
use crate::underfall::{layout, stops};

/// The least two dens are apart, metres: the tests' [`homes::MIN_SPACING`]
/// and four more, so a kind has a clear few steps round it.
pub const SPACING: i32 = homes::MIN_SPACING + 4;

/// How hard a feeding ground is pushed off another kind's of the same food:
/// thousandths of a field at the same spot, falling to nothing at
/// [`CROWD_REACH`] metres.
pub const CROWD: i64 = 700;
pub const CROWD_REACH: i64 = 60;

/// **How hard a neighbour school's kind is pulled to the place's edge**, per
/// metre from the middle of its ground, in the units a den's worth is counted
/// in (a metre from its feeding ground costs ten): a soft preference that
/// only chooses among the spots its body suits and the rest of the rules
/// leave (the haunt, the spacing, the cover, away from what eats it). At 4
/// it moved nothing; at 9 a little; at 25, in the baked run, the Underfall's
/// dark dens about 50 m further out than its stone (its light hunter is
/// exempt, below, and its other light kind has no spot further out that its
/// body suits) and the wood's shape, among its oldest trees, about 40 m
/// further out than its air
/// (`docs/world/creatures/magic/design.md` section 3). A hunter the Underfall's
/// tests walk a fighter at is not pulled: its home is where that walk reaches.
pub const EDGE_PULL: i64 = 25;

/// **The den rule**: a huge creature that fights at home
/// ([`fights_at_home`]) dens further than this from every way through the
/// Underfall, metres. Measured, not felt (`docs/world/creatures/den-rule.md`):
/// with none of them inside thirty, a Novice who stops on the main way is
/// still hurt at as many places and killed at none; at twenty one place still
/// kills, and forty-five spares nothing more.
pub const WAY_OFF: i64 = 30;
/// Past [`WAY_OFF`] a moved den is still better further from the ways, up to
/// this, metres: `bred_near` (45, where a passer-by wakes it) and the longest
/// spit in the table (25, how far it hurts from where it stands).
pub const WAY_EASE: i64 = 70;
/// What a metre of that is worth, against ten for a metre from its feeding
/// ground.
const WAY_EASE_PULL: i64 = 40;
/// How far round a huge creature's den is looked at for room to be fought in,
/// metres: half as much again as the longest of them.
const ROOM: i32 = 14;
/// How many of the sixteen points looked at must be good ground ([`room`]).
const ROOM_LEAST: i64 = 14;
/// The least two huge fighters' dens are apart when one is moved, metres:
/// `bred_near`, so nobody at the one's den has the other's awake as well.
pub const HUGE_APART: i32 = 45;

/// A place the ground offers a kind to den or feed at.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub x: i32,
    pub z: i32,
    pub wet: bool,
    /// Water over the floor, centimetres.
    pub depth: i32,
    /// Metres from the nearest trunk's surface; 999 where there is no tree.
    pub gap: i32,
    /// How much there is to hide behind, thousandths.
    pub cover: i64,
    /// Which of [`homes::WALL`] it is, for a wall's foot.
    pub wall: Option<usize>,
    /// Water within twelve metres, though the spot is dry: a shore.
    pub shore: bool,
    /// A solid within three and a half metres: no room to be met in the open.
    pub tight: bool,
    /// **A clear lane out**: the twenty-four metres from the spot toward the
    /// middle of the plain have no prop within two metres of the line, so a
    /// fighter walking at the spot from there reaches it (`tests/bred_world.rs`
    /// walks a fighter at every hunter's home from that side).
    pub lane: bool,
}

/// The ground of a place: its spots.
pub struct Ground {
    pub place: usize,
    pub spots: Vec<Spot>,
    /// **The builder's den** (the Underfall's only): the good ground nearest
    /// the foot of its way ([`crate::underfall::spray::BUILDER_DEN`]), found by
    /// the same tests a home is. It is on the hill, 200 m and more from the
    /// lattice, and so is not one of `spots`.
    pub builder: Option<(i32, i32)>,
    /// **The open ground up the crossing** (the Underfall's only): the same
    /// lattice carried on from the basin to the apron, each spot with nothing
    /// standing near it, no water by it, [`room`] round it to be fought in, and
    /// more than [`WAY_OFF`] from every way. Where the den rule moves a huge
    /// creature to; kept apart from `spots`, so having it moves nobody else.
    pub wilds: Vec<Spot>,
}

/// How far a point is from the nearest way through the Underfall, metres
/// (rounded down): the main way from the wake spot to the fall, the other way
/// and the west way, each read from the place's own layout.
pub fn off_the_ways(p: (i32, i32)) -> i64 {
    let at = (p.0 * 100, p.1 * 100);
    [
        &stops::ways()[..],
        &layout::OTHER_WAY[..],
        &layout::WEST_WAY[..],
    ]
    .iter()
    .map(|line| stops::from_way(line, at).0 / 100)
    .min()
    .expect("three ways")
}

/// **Whether a creature fights a fighter who comes by its den**: not what it
/// eats (a browser with no fear in it is as deadly as a hunter). A hunter by
/// [`super::Mind::hunts`] does; so does a scavenger that guards a den, and so
/// does a *huge* one of any fear, since what it flees is what outmatches it
/// and no fighter does (`brain.rs`, B3 and B5). What is left is the scavenger
/// with no den, which slips away. Asked of the huge.
pub fn fights_at_home(g: &Genome) -> bool {
    g.mind.hunts() || !g.mind.scavenger || g.mind.den > Fx::ZERO
}

/// Whether the den rule is about this creature.
pub fn keeps_off_the_ways(g: &Genome) -> bool {
    Band::of(g) == Band::Huge && fights_at_home(g)
}

/// One kind's place: where it dens and where it feeds.
#[derive(Clone, Debug)]
pub struct Placement {
    pub member: usize,
    pub haunt: Haunt,
    pub den: (i32, i32),
    pub feed: (i32, i32),
    pub radius: i32,
    /// In words, for the report.
    pub feeds_on: String,
    pub dens_at: String,
}

fn dist_m(a: (i32, i32), b: (i32, i32)) -> i64 {
    isqrt(((a.0 - b.0) as i64).pow(2) + ((a.1 - b.1) as i64).pow(2))
}

// ---------------------------------------------------------------------------
// The ground
// ---------------------------------------------------------------------------

/// The kinds of food the fields are of, per place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    /// The lake mat of the herd's bowl.
    Mat,
    /// What the falls throw down, drifted to the shallows' far end.
    Spill,
    /// The Wood's grass: open ground under open sky.
    Grass,
    /// The Wood's litter: under the crowns, about the trunks.
    Litter,
}

/// The Underfall's bowl, where the herd's mat is (`mod.rs` `HERD_HOME`).
pub const MAT: (i32, i32) = (0, 125);
/// Where what the falls throw down comes to rest: the shallows' far end.
pub const SPILL: (i32, i32) = (0, 160);
/// **The bred hunters keep to the east of the basin**: the Brackenmaw holds
/// the west bank (its den is at about (-44, 85), `underfall::DEN`), and a hunter
/// woken by a fighter walking out from the middle faces the middle, so a
/// hunter east of it meets the fighter it woke for (`tests/chase_ends.rs`
/// stands one beside its home and asks it to take the fight up again).
pub const EAST: i32 = 4;
/// **Which of [`homes::WALL`] a clinger keeps first**: the first two. A fighter
/// stood under one of the east flank's three is not met by what hangs there
/// (`tests/bred_world.rs`, the clinger's drop), as one under the west's is.
pub const CLINGER_WALLS: [usize; 2] = [0, 1];
/// The way down's own wall point, the last of [`homes::WALL`]: no clinger
/// hangs over it, or it drops on the first fighter to walk down the terraces
/// (`tests/underfall.rs`).
pub const WAY_DOWN_WALL: usize = 5;
/// How far from the wreck (metres) nobody sleeps: `bred_near` is 45.
pub const WRECK_CLEAR: i32 = 50;
/// The Underfall's carcass (`layout::carcass`, x 8 to 14, z 78).
pub const CARCASS: (i32, i32) = (11, 78);

/// **How much of a food there is at a spot**, thousandths: falling off with
/// the distance from where the food is.
pub fn field(s: Source, at: &Spot) -> i64 {
    let near = |c: (i32, i32), reach: i64| (1000 - dist_m((at.x, at.z), c) * 1000 / reach).max(0);
    match s {
        Source::Mat => near(MAT, 90),
        Source::Spill => near(SPILL, 70),
        // Grass wants light: the further from a crown, the more.
        // And richest toward the clearing's middle, where the sun is longest.
        Source::Grass => {
            ((at.gap as i64).min(60) * 1000 / 60 - dist_m((at.x, at.z), (0, -340)) * 3).max(0)
        }
        // Litter falls under the crown and lies at the trunk's foot.
        Source::Litter => (1000 - ((at.gap as i64) - 10).max(0) * 25).clamp(0, 1000),
    }
}

/// The source a base food is in a place.
fn source_of(place: usize, food: usize) -> Source {
    match (place, food) {
        (0, WATER) => Source::Mat,
        (0, _) => Source::Spill,
        (_, FLOOR) => Source::Grass,
        _ => Source::Litter,
    }
}

impl Ground {
    /// The Underfall's ground: a six-metre lattice of the basin read through
    /// the terrain, kept where the homes tests keep a home (dry or wet, on
    /// the floor, level, walkable, roofless, far from where fighters arrive),
    /// and the old tables' points, which are known to pass.
    pub fn underfall() -> Ground {
        let w = World::arrive(
            [Class::Champion; 2],
            crate::valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            2,
        );
        let t = w.terrain();
        let starts: Vec<V3> = w.players.iter().take(2).map(|p| p.pos).collect();
        let mut spots: Vec<Spot> = Vec::new();
        let near = crate::tuning::bred_near().mul(Fx::ratio(3, 2));
        for x in (-108..=108).step_by(6) {
            for z in (84..=204).step_by(6) {
                if let Some(mut s) = probe(&t, Fx::ZERO, Fx::ZERO, x, z, &starts, near, 3) {
                    s.cover = crowd_of_solids(&t, x, z);
                    spots.push(s);
                }
            }
        }
        let table = homes::SHALLOWS
            .iter()
            .chain(homes::FLOOR.iter())
            .map(|p| (*p, None))
            .chain(homes::WALL.iter().enumerate().map(|(i, p)| (*p, Some(i))));
        for ((x, z), wall) in table {
            if wall.is_none() && spots.iter().any(|s| s.x == x && s.z == z) {
                continue;
            }
            let (fx, fz) = (Fx::from_int(x), Fx::from_int(z));
            let depth = Place::water(&t, lower_land(fx, fz));
            spots.push(Spot {
                x,
                z,
                wet: depth.is_some(),
                depth: depth.map_or(0, |d| ((d.raw() as i64 * 100) >> 16) as i32),
                gap: 999,
                cover: crowd_of_solids(&t, x, z),
                wall,
                shore: near_water(&t, Fx::ZERO, Fx::ZERO, x, z),
                tight: tight(&t, x, z),
                lane: lane(&t, x, z),
            });
        }
        // **Nobody sleeps within reach of the wreck**: the hulk and its cage at
        // about (-38, 82) are where a fighter goes first to feed a morph
        // (`crates/play/tests/morph.rs` walks round it), and what wakes there
        // is a fight in the way of that. A wall's foot is the table's own.
        spots.retain(|s| {
            s.wall.is_some()
                || (s.x as i64 + 38).pow(2) + (s.z as i64 - 82).pow(2)
                    >= (WRECK_CLEAR as i64).pow(2)
        });
        // A wall's foot is the table's six, and nothing else.
        spots.retain(|s| s.wall.is_some() || !homes::WALL.contains(&(s.x, s.z)));
        spots.sort_by_key(|s| (s.x, s.z, s.wall.is_some()));
        // The builder's den: the nearest spot to the foot of its way, within
        // twelve metres, that is a home by the tests' rules.
        let (bx, bz) = crate::underfall::spray::BUILDER_DEN;
        let mut builder: Option<(i64, (i32, i32))> = None;
        for x in (bx - 12..=bx + 12).step_by(1) {
            for z in (bz - 12..=bz + 12).step_by(1) {
                if let Some(s) = probe(&t, Fx::ZERO, Fx::ZERO, x, z, &starts, near, 3)
                    && !s.wet
                {
                    let d = dist_m((x, z), (bx, bz));
                    if builder.is_none_or(|(b, p)| (d, (x, z)) < (b, p)) {
                        builder = Some((d, (x, z)));
                    }
                }
            }
        }
        // The open ground up the crossing: the lattice carried on.
        let mut wilds: Vec<Spot> = Vec::new();
        for x in (-240..=240).step_by(6) {
            for z in (210..=534).step_by(6) {
                if off_the_ways((x, z)) > WAY_OFF
                    && let Some(mut s) = probe(&t, Fx::ZERO, Fx::ZERO, x, z, &starts, near, 3)
                {
                    s.cover = crowd_of_solids(&t, x, z);
                    if s.cover == 0 && (s.wet || (!s.shore && room(&t, x, z) >= ROOM_LEAST)) {
                        wilds.push(s);
                    }
                }
            }
        }
        Ground {
            place: 0,
            spots,
            wilds,
            builder: builder.map(|b| b.1),
        }
    }

    /// **The ground beside the main way**: every good spot no further than
    /// `far` metres from it, from the plain to the apron, with how far off it
    /// is. What a lair put by hand (`homes::SETTLED`) is chosen from; nothing
    /// is placed by it.
    pub fn wayside(far: i64) -> Vec<(Spot, i64)> {
        let w = World::arrive(
            [Class::Champion; 2],
            crate::valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            2,
        );
        let t = w.terrain();
        let starts: Vec<V3> = w.players.iter().take(2).map(|p| p.pos).collect();
        let near = crate::tuning::bred_near().mul(Fx::ratio(3, 2));
        let way = stops::ways();
        let mut out = Vec::new();
        for z in (78..=534).step_by(4) {
            for x in (-60..=120).step_by(4) {
                let off = stops::from_way(&way, (x * 100, z * 100)).0 / 100;
                if off <= far
                    && let Some(s) = probe(&t, Fx::ZERO, Fx::ZERO, x, z, &starts, near, 3)
                {
                    out.push((s, off));
                }
            }
        }
        out
    }

    /// The Great Wood's ground: the clearing's level ground, a six-metre
    /// lattice kept clear of every trunk (nine metres for the grove,
    /// fifteen for the rest) and of the ways in, and the old tables' points.
    pub fn wood() -> Ground {
        let w = World::arrive(
            [Class::Champion; 2],
            crate::valley::Journey::default(),
            ArenaId::WOOD,
            Some(0),
            2,
        );
        let t = w.terrain();
        let origin = w.map_origin();
        let near = crate::tuning::bred_near().mul(Fx::ratio(3, 2));
        let mut ways: Vec<V3> = w
            .players
            .iter()
            .take(2)
            .map(|p| p.pos.add(origin))
            .collect();
        ways.push(V3::new(
            crate::arena::cm(1400),
            Fx::ZERO,
            crate::arena::cm(-14250),
        ));
        ways.extend(
            WAY.iter()
                .map(|p| V3::new(crate::arena::cm(p.x), Fx::ZERO, crate::arena::cm(p.z))),
        );
        let mut spots: Vec<Spot> = Vec::new();
        let mut pts: Vec<(i32, i32)> = Vec::new();
        for x in (-170..=170).step_by(6) {
            for z in (-440..=-236).step_by(6) {
                pts.push((x, z));
            }
        }
        pts.extend(
            homes::GROVE
                .iter()
                .chain(homes::BURROW.iter())
                .chain(homes::CLEARING.iter())
                .chain(homes::WILD.iter())
                .copied(),
        );
        for (x, z) in pts {
            if spots.iter().any(|s| s.x == x && s.z == z) {
                continue;
            }
            // The gap: metres from the nearest trunk's surface.
            let mut gap_cm = i64::MAX;
            for g in GIANTS.iter() {
                let d = isqrt(
                    (x as i64 * 100 - g.x as i64).pow(2) + (z as i64 * 100 - g.z as i64).pow(2),
                ) - g.radius as i64;
                gap_cm = gap_cm.min(d);
            }
            // Trunks first: only 9 m and more is a home (the grove is nine
            // off), and 15 for the rest (eligibility says which).
            if gap_cm < 850 {
                continue;
            }
            // The Great Tree's foot is where fighters gather and the busiest
            // column of the map (`tests/budget.rs` stands there): nobody
            // sleeps within reach of it (`bred_near` is 45 m), so a fight
            // there is not made dearer by what it wakes.
            if (x as i64).pow(2) + ((z + 335) as i64).pow(2) < 50 * 50 {
                continue;
            }
            if let Some(mut s) = probe(&t, origin.x, origin.z, x, z, &ways, near, 1) {
                s.gap = (gap_cm / 100) as i32;
                s.cover = (1000 - (s.gap as i64 * 20)).clamp(0, 1000);
                spots.push(s);
            }
        }
        spots.sort_by_key(|s| (s.x, s.z));
        Ground {
            place: 1,
            spots,
            wilds: Vec::new(),
            builder: None,
        }
    }
}

/// Whether there is water within twelve metres of a spot, in eight
/// directions: a shore.
fn near_water(t: &Terrain, ox: Fx, oz: Fx, x: i32, z: i32) -> bool {
    let (fx, fz) = (Fx::from_int(x).sub(ox), Fx::from_int(z).sub(oz));
    [
        (12, 0),
        (-12, 0),
        (0, 12),
        (0, -12),
        (8, 8),
        (-8, -8),
        (8, -8),
        (-8, 8),
        (5, 0),
        (-5, 0),
        (0, 5),
        (0, -5),
    ]
    .iter()
    .any(|(dx, dz)| {
        Place::water(
            t,
            lower_land(fx.add(Fx::from_int(*dx)), fz.add(Fx::from_int(*dz))),
        )
        .is_some()
    })
}

/// Whether a box is a thing standing on the ground (a boulder, a log, a
/// rib), not the ground itself or a wall: higher than eighty centimetres and
/// under twenty metres either way.
fn is_prop(s: &crate::arena::Solid) -> bool {
    s.max.y.sub(s.min.y) > Fx::ratio(4, 5)
        && s.max.x.sub(s.min.x) < Fx::from_int(20)
        && s.max.z.sub(s.min.z) < Fx::from_int(20)
}

/// Whether a solid stands within three and a half metres of a spot.
fn tight(t: &Terrain, x: i32, z: i32) -> bool {
    let at = V3::new(Fx::from_int(x), Fx::ZERO, Fx::from_int(z));
    t.around(at, Fx::ratio(7, 2)).any(|s| is_prop(&s))
}

/// How much stands on the ground near a spot: boxes within eight metres, a
/// seventh of the cover each.
fn crowd_of_solids(t: &Terrain, x: i32, z: i32) -> i64 {
    let at = V3::new(Fx::from_int(x), Fx::ZERO, Fx::from_int(z));
    let n = t.around(at, Fx::from_int(8)).filter(is_prop).count() as i64;
    (n * 150).min(1000)
}

/// Whether a spot is a home by the tests' rules: floor within `rise` metres
/// of nought, level a few metres every way, walkable, not buried, nothing
/// roofing it low, and further than `near` from every arrival. The world's
/// coordinates are the map's less `(ox, oz)`.
#[allow(clippy::too_many_arguments)]
fn probe(
    t: &Terrain,
    ox: Fx,
    oz: Fx,
    x: i32,
    z: i32,
    arrivals: &[V3],
    near: Fx,
    rise: i32,
) -> Option<Spot> {
    let (fx, fz) = (Fx::from_int(x).sub(ox), Fx::from_int(z).sub(oz));
    let floor = Place::floor(t, lower_land(fx, fz));
    if floor.abs() >= Fx::from_int(rise) {
        return None;
    }
    for (dx, dz) in [(3, 0), (-3, 0), (0, 3), (0, -3)] {
        let e = Place::floor(
            t,
            lower_land(fx.add(Fx::from_int(dx)), fz.add(Fx::from_int(dz))),
        );
        if e.sub(floor).abs() >= Fx::ratio(1, 2) {
            return None;
        }
    }
    let feet = V3::new(fx, floor.add(Fx::ratio(1, 4)), fz);
    let stood = t
        .resolve_sized(
            feet,
            V3::ZERO,
            true,
            crate::tuning::body_radius(),
            crate::tuning::body_height(),
        )
        .pos;
    let moved = crate::math::wide_len(V3::new(stood.x.sub(feet.x), Fx::ZERO, stood.z.sub(feet.z)));
    if moved >= Fx::ratio(1, 4) {
        return None;
    }
    // Room to stand and be met: a body can stand three metres off every way.
    for (dx, dz) in [(3, 0), (-3, 0), (0, 3), (0, -3)] {
        let (ax, az) = (fx.add(Fx::from_int(dx)), fz.add(Fx::from_int(dz)));
        let f = V3::new(
            ax,
            Place::floor(t, lower_land(ax, az)).add(Fx::ratio(1, 4)),
            az,
        );
        let s = t
            .resolve_sized(
                f,
                V3::ZERO,
                true,
                crate::tuning::body_radius(),
                crate::tuning::body_height(),
            )
            .pos;
        if crate::math::wide_len(V3::new(s.x.sub(f.x), Fx::ZERO, s.z.sub(f.z))) >= Fx::ratio(1, 4) {
            return None;
        }
    }
    for up in [3, 6, 12] {
        if Place::buried(t, V3::new(fx, floor.add(Fx::ratio(up, 2)), fz)) {
            return None;
        }
    }
    for a in arrivals {
        if crate::math::wide_len(V3::new(fx.sub(a.x), Fx::ZERO, fz.sub(a.z))) <= near {
            return None;
        }
    }
    let depth = Place::water(t, lower_land(fx, fz));
    Some(Spot {
        x,
        z,
        wet: depth.is_some(),
        depth: depth.map_or(0, |d| ((d.raw() as i64 * 100) >> 16) as i32),
        gap: 999,
        cover: 0,
        wall: None,
        shore: near_water(t, ox, oz, x, z),
        tight: tight(t, x, z),
        lane: lane(t, x, z),
    })
}

/// **How much room there is to be fought in**, out of sixteen: the points
/// round a spot at [`ROOM`] metres and at half that, eight ways, that are dry
/// ground within a metre and a half of its own height.
fn room(t: &Terrain, x: i32, z: i32) -> i64 {
    let (fx, fz) = (Fx::from_int(x), Fx::from_int(z));
    let floor = Place::floor(t, lower_land(fx, fz));
    let dry = |k: i32, r: i32| {
        let a = Fx::ratio(k, 8);
        let px = fx.add(cos_turns(a).mul(Fx::from_int(r)));
        let pz = fz.add(sin_turns(a).mul(Fx::from_int(r)));
        Place::water(t, lower_land(px, pz)).is_none()
            && Place::floor(t, lower_land(px, pz)).sub(floor).abs() < Fx::ratio(3, 2)
    };
    [ROOM / 2, ROOM]
        .iter()
        .map(|r| (0..8).filter(|k| dry(*k, *r)).count() as i64)
        .sum()
}

/// Whether the twenty-four metres from a spot toward the middle of the
/// Underfall's plain, (0, 96), are open: no prop within two metres of the line.
fn lane(t: &Terrain, x: i32, z: i32) -> bool {
    let (dx, dz) = (-(x as i64), 96 - z as i64);
    let len = ((dx * dx + dz * dz) as u64).isqrt().max(1) as i64;
    (1..=12i64).all(|k| {
        let d = 2 * k;
        let at = V3::new(
            Fx::from_int((x as i64 + dx * d / len) as i32),
            Fx::ZERO,
            Fx::from_int((z as i64 + dz * d / len) as i32),
        );
        !t.around(at, Fx::from_int(2)).any(|s| is_prop(&s))
    })
}

// ---------------------------------------------------------------------------
// The placing
// ---------------------------------------------------------------------------

/// Whether a spot is a den of this kind of ground. The Underfall's: the
/// shallows (wet, knee deep), a wall's foot (the table's), the floor (dry).
/// The Wood's: the grove (9 to 16 m off a trunk), soft open ground and the
/// clearing (40 m and more), the rest (15 to 70 m).
pub fn suits(place: usize, h: Haunt, s: &Spot) -> bool {
    suits_for(place, h, s, false)
}

/// [`suits`], for a hunter or not: **a hunter does not den on the shore, hard by a solid, or west of the basin's middle**
/// (a fight with a land hunter is not at the water's edge, where the bank, the
/// reeds and the wet ground take the room it needs to close; `tests/chase_ends.rs`
/// stands a fighter beside row 12's den and asks it to take the fight up again).
pub fn suits_for(place: usize, h: Haunt, s: &Spot, hunter: bool) -> bool {
    match (place, h) {
        (0, Haunt::Shallows) => s.wet,
        (0, Haunt::Wall) => s.wall.is_some_and(|w| w != WAY_DOWN_WALL),
        (0, _) => !s.wet && !(hunter && (s.shore || s.tight || s.x < EAST)) && s.wall.is_none(),
        (_, Haunt::Grove) => (9..=16).contains(&s.gap),
        (_, Haunt::Burrow) | (_, Haunt::Clearing) => s.gap >= 40,
        (_, _) => (15..=70).contains(&s.gap),
    }
}

/// Whether a kind can feed at a spot: a swimmer in the wet, a walker on the
/// dry, an amphibian where it likes.
fn feeds_at(m: Medium, s: &Spot) -> bool {
    match m {
        Medium::Water => s.wet,
        Medium::Land => !s.wet,
        Medium::Both => true,
    }
}

/// Place every kind of a run.
pub fn place(rep: &Report, ground: &Ground) -> Vec<Placement> {
    let m = &rep.model;
    let k = m.members.len();
    let hab = &m.hab;
    let heads: Vec<i64> = (0..k).map(|i| rep.settled(i)).collect();
    // Who is placed first: the most numerous choose their feeding grounds
    // first, the rest take what is left; hunters follow their prey.
    let mut feed: Vec<Option<(i32, i32)>> = vec![None; k];
    let mut why_feed: Vec<String> = vec![String::new(); k];
    let primary: Vec<Option<usize>> = (0..k)
        .map(|i| {
            (0..3)
                .filter(|&f| m.base[i][f] > 0)
                .max_by_key(|&f| (m.base[i][f], std::cmp::Reverse(f)))
        })
        .collect();
    let mut order: Vec<usize> = (0..k)
        .filter(|&i| m.members[i].traits.cell.feeding != Feeding::Hunt)
        .collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(heads[i]), i));
    // Grazers, browsers, filter feeders: where their food is.
    for &i in &order {
        let t = &m.members[i].traits;
        if t.cell.feeding == Feeding::Scavenge && primary[i].is_none() {
            continue;
        }
        let Some(pf) = primary[i] else { continue };
        let mut best: Option<(i64, (i32, i32))> = None;
        for s in ground.spots.iter().filter(|s| feeds_at(t.medium, s)) {
            let mut v = 0;
            for (f, e) in m.base[i].iter().enumerate() {
                if *e > 0 {
                    v = v.max(m.base[i][f] * field(source_of(ground.place, f), s) / 1000);
                }
            }
            for j in 0..k {
                if j != i
                    && let (Some(pj), Some(a)) = (primary[j], feed[j])
                    && pj == pf
                    && m.members[j].traits.cell.feeding != Feeding::Scavenge
                {
                    let d = dist_m((s.x, s.z), a);
                    v -= CROWD * (CROWD_REACH - d).max(0) / CROWD_REACH;
                }
            }
            if best
                .is_none_or(|(b, p)| (v, std::cmp::Reverse((s.x, s.z))) > (b, std::cmp::Reverse(p)))
            {
                best = Some((v, (s.x, s.z)));
            }
        }
        if let Some((_, p)) = best {
            feed[i] = Some(p);
            why_feed[i] = format!(
                "{} the {}",
                match t.cell.feeding {
                    Feeding::Filter => "filters",
                    Feeding::Browse => "browses",
                    Feeding::Scavenge => "picks over",
                    _ => "grazes",
                },
                match source_of(ground.place, pf) {
                    Source::Mat => "lake mat of the bowl",
                    Source::Spill => "spill drifted to the far shallows",
                    Source::Grass => "open grass, away from the crowns",
                    Source::Litter => "litter under the crowns",
                }
            );
        }
    }
    // Hunters, the smaller first so a hunter of hunters finds its prey placed:
    // the middle of where the prey feeds, by ease and by how much there is.
    let mut hunters: Vec<usize> = (0..k)
        .filter(|&i| m.members[i].traits.cell.feeding == Feeding::Hunt)
        .collect();
    hunters.sort_by_key(|&i| (m.members[i].traits.len, i));
    for &i in &hunters {
        let (mut sx, mut sz, mut sw) = (0i64, 0i64, 0i64);
        let mut preys: Vec<(i64, usize)> = Vec::new();
        for j in 0..k {
            if m.bite[i][j] < super::ecology::EDGE {
                continue;
            }
            let Some(a) = feed[j] else { continue };
            // A prey that is gone still marks where the food was, lightly.
            let amount = if rep.lives(j) {
                (heads[j].max(1) * m.members[j].traits.mass.max(1)).min(1 << 30)
            } else {
                1000
            };
            let w = m.bite[i][j] * isqrt(amount) / 10 + 1;
            sx += a.0 as i64 * w;
            sz += a.1 as i64 * w;
            sw += w;
            preys.push((w, j));
        }
        if sw > 0 {
            let c = ((sx / sw) as i32, (sz / sw) as i32);
            feed[i] = Some(snap(ground, c, m.members[i].traits.medium));
            preys.sort_by(|a, b| b.cmp(a));
            let names: Vec<String> = preys
                .iter()
                .take(3)
                .map(|(_, j)| kind_name(m, *j))
                .collect();
            why_feed[i] = format!("hunts where its prey feeds ({})", names.join(", "));
        }
    }
    // Scavengers: where things die.
    let mut scav: Vec<usize> = (0..k)
        .filter(|&i| m.members[i].traits.cell.feeding == Feeding::Scavenge)
        .collect();
    scav.sort();
    for &i in &scav {
        let (mut sx, mut sz, mut sw) = (0i64, 0i64, 0i64);
        let mut note = Vec::new();
        if hab.food_where.has(FoodWhere::CARCASS) && m.carrion[i] > 0 {
            let w = 400;
            sx += CARCASS.0 as i64 * w;
            sz += CARCASS.1 as i64 * w;
            sw += w;
            note.push("the carcass".to_string());
        }
        // What the hunters kill, and what starves, dies where it fed.
        let mut dead: Vec<(i64, usize)> = Vec::new();
        for j in 0..k {
            let win = &rep.window[j];
            if let Some(a) = feed[j] {
                let died = (win.eaten + win.starved + win.aged) * m.members[j].traits.mass
                    / SCALE.max(1)
                    / win.seasons.max(1);
                let w = isqrt(died.max(0)) + 1;
                if died > 0 {
                    sx += a.0 as i64 * w;
                    sz += a.1 as i64 * w;
                    sw += w;
                    dead.push((w, j));
                }
            }
        }
        dead.sort_by(|a, b| b.cmp(a));
        for (_, j) in dead.iter().take(2) {
            note.push(format!("where {} dies", kind_name(m, *j)));
        }
        if sw > 0 {
            let c = ((sx / sw) as i32, (sz / sw) as i32);
            feed[i] = Some(snap(ground, c, m.members[i].traits.medium));
            if why_feed[i].is_empty() {
                why_feed[i] = format!("scavenges {}", note.join(" and "));
            } else {
                why_feed[i] = format!("{}, and scavenges {}", why_feed[i], note.join(" and "));
            }
        }
    }
    // Whoever has nothing to eat in the web still has a place: the middle.
    for i in 0..k {
        if feed[i].is_none() {
            feed[i] = Some(snap(ground, (0, 0), m.members[i].traits.medium));
            why_feed[i] = "nothing here is its food: it keeps where it fell".to_string();
        }
    }
    // The dens: by kind of ground, the fewest choices first.
    let haunts: Vec<Haunt> = (0..k)
        .map(|i| {
            if ground.place == 0 {
                homes::haunt(&m.members[i].genome)
            } else {
                homes::wood_haunt(&m.members[i].genome)
            }
        })
        .collect();
    let choices: Vec<usize> = (0..k)
        .map(|i| {
            ground
                .spots
                .iter()
                .filter(|s| suits(ground.place, haunts[i], s))
                .count()
        })
        .collect();
    let mut dens_order: Vec<usize> = (0..k).collect();
    // Alive first within a group: a kind that is gone is placed last, so it
    // never costs a survivor its place.
    dens_order.sort_by_key(|&i| {
        let group = if !rep.lives(i) {
            3
        } else if choices[i] <= 8 {
            0
        } else if m.members[i].traits.cell.feeding == Feeding::Hunt {
            1
        } else {
            2
        };
        // The game's rows first: a mutant is not in the table, so it never
        // costs a row its place.
        (m.members[i].row.is_none(), group, choices[i], i)
    });
    let mut dens: Vec<Option<(i32, i32)>> = vec![None; k];
    let mut why_den: Vec<String> = vec![String::new(); k];
    // The middle of the ground, and which kinds are the place's neighbours.
    let mid = {
        let n = ground.spots.len().max(1) as i64;
        (
            ground.spots.iter().map(|s| s.x as i64).sum::<i64>() / n,
            ground.spots.iter().map(|s| s.z as i64).sum::<i64>() / n,
        )
    };
    let mid = (mid.0 as i32, mid.1 as i32);
    let pm = super::habitat::PLACES[ground.place].magic;
    let at_the_edge: Vec<bool> = (0..k)
        .map(|i| pm.class_of(&m.members[i].genome) == Some(super::habitat::Kin::Neighbour))
        .collect();
    // **The wreck keeps who slept there**: the table rows whose lattice home is
    // within reach of the hulk at about (-38, 82) stay where they were put.
    // `crates/play/tests/morph.rs` walks the fighter round the cage and its
    // parts there, and the walk is only as it was with those creatures awake;
    // moving them is the one change here that broke it.
    if ground.place == 0 {
        for i in 0..k {
            if let Some(row) = m.members[i].row {
                let h = homes::lattice_home(row);
                // **Only what runs from a fighter keeps the hulk**: a hunter,
                // a den guard or a scavenger that stands and fights is moved
                // with the rest (round 6: two of them by the hulk met every
                // mover walking down the terraces, and `tests/underfall.rs`
                // walks every mover down them unhurt).
                let g = &super::bred::TABLE[row].genome;
                let runs = matches!(g.mind.fear, super::Fear::Flee | super::Fear::Flock);
                // **Nor what throws something** (the magic round: a light flier
                // that spits, kept by the hulk, kept `crates/play/tests/novice_morph.rs`'s
                // novice from the guard's spear): the hulk is where the
                // novice's first walk goes, and it is walked unharassed.
                let throws = super::habitat::mode(g) == Mode::Ranged;
                if runs
                    && !throws
                    && !g.mind.hunts()
                    && (h.0 as i64 + 38).pow(2) + (h.1 as i64 - 82).pow(2)
                        < (WRECK_CLEAR as i64).pow(2)
                {
                    dens[i] = Some(h);
                    why_den[i] = "where the first slice put it, by the wreck".to_string();
                }
            }
        }
    }
    // **The builder dens by its work**: the living kind that
    // [`super::habitat::builds`] (a stone animal of the crusted forelimb, big
    // enough, that fights) holds the den by the Underfall's spiral, on the hill
    // 200 m from the basin, where it set its stones. By trait: a re-bake that
    // moves the rows finds it again.
    if let Some(den) = ground.builder
        && ground.place == 0
        && let Some(i) = (0..k).find(|&i| {
            rep.lives(i)
                && m.members[i].row.is_some()
                && super::habitat::builds(&m.members[i].genome)
        })
    {
        dens[i] = Some(den);
        why_den[i] = "the builder's den, by its spiral of stones on the hill".to_string();
    }
    // **Somebody lives by the way in.** A place's creatures are to be met
    // on the way through it, not only after crossing it (the Wood's road
    // runs down the clearing's middle: `tests/bred_wood.rs` walks it). The
    // living kind of open or wooded ground whose feeding ground is nearest
    // the way dens at the suitable spot nearest it.
    if ground.place == 1 {
        let route = (0, -262);
        let greeter = (0..k)
            .filter(|&i| {
                rep.lives(i)
                    && m.members[i].row.is_some()
                    && matches!(haunts[i], Haunt::Wild | Haunt::Clearing)
            })
            .min_by_key(|&i| (dist_m(feed[i].unwrap_or((0, 0)), route), i));
        if let Some(i) = greeter
            && let Some(s) = ground
                .spots
                .iter()
                .filter(|s| suits(1, haunts[i], s))
                .min_by_key(|s| (dist_m((s.x, s.z), route), s.x, s.z))
        {
            dens[i] = Some((s.x, s.z));
            why_den[i] = format!("{}, by the way in", den_words(1, haunts[i], s, false));
        }
    }
    for &i in &dens_order {
        if dens[i].is_some() {
            continue;
        }
        let t = &m.members[i].traits;
        let fd = feed[i].unwrap_or((0, 0));
        let hides =
            t.cell.mode == Mode::Ambush || t.clings || t.burrows || t.cell.feeding == Feeding::Hunt;
        let fights = ground.place == 0
            && m.members[i]
                .row
                .is_some_and(|r| super::bred::TABLE[r].genome.mind.hunts());
        let pick = |spacing: i32, strict: bool| -> Option<(i64, usize)> {
            let mut best: Option<(i64, usize)> = None;
            for (si, s) in ground.spots.iter().enumerate() {
                if !suits_for(
                    ground.place,
                    haunts[i],
                    s,
                    strict && t.cell.feeding == Feeding::Hunt && m.members[i].row.is_some(),
                ) {
                    continue;
                }
                if dens
                    .iter()
                    .flatten()
                    .any(|d| dist_m(*d, (s.x, s.z)) < spacing as i64)
                {
                    continue;
                }
                let mut v = 1000 - 10 * dist_m((s.x, s.z), fd);
                // Not a hunter that is fought in the Underfall: its home has to
                // be one a fighter can walk at (`Spot::lane`), and the edge is
                // where the walls and the rocks are (a light hunter at the edge
                // was walled off from the straight walk `tests/bred_world.rs`
                // makes at every hunter's home).
                if at_the_edge[i] && !fights {
                    v += EDGE_PULL * dist_m((s.x, s.z), mid);
                }
                if hides {
                    v += s.cover / 4;
                }
                // A hunter whose home has a clear lane out is met by a fighter
                // who walks at it from the middle of the plain: the lane
                // is worth more than the cover (`Spot::lane`).
                if fights && s.lane {
                    v += 5000;
                }
                // A clinger hangs five metres up the face, so a fighter in
                // the basin's middle is further from it than from its home:
                // the flanks of the terrace are where it is out of the way
                // of the wake order (`tests/bred_world.rs` asserts the four
                // nearest homes are the four awake).
                if haunts[i] == Haunt::Wall {
                    v += dist_m((s.x, s.z), (0, 99)) * 40;
                    if s.wall.is_some_and(|w| CLINGER_WALLS.contains(&w)) {
                        v += 100_000;
                    }
                }
                if haunts[i] == Haunt::Burrow {
                    v += (s.gap as i64).min(120);
                }
                // Away from what eats it.
                for p in 0..k {
                    if let (true, Some(d)) = (m.bite[p][i] >= super::ecology::EDGE, dens[p]) {
                        v -= m.bite[p][i] * (80 - dist_m(d, (s.x, s.z))).max(0) * 4 / 1000;
                    }
                }
                if best.is_none_or(|(b, bs)| {
                    (v, std::cmp::Reverse((s.x, s.z)))
                        > (
                            b,
                            std::cmp::Reverse((ground.spots[bs].x, ground.spots[bs].z)),
                        )
                }) {
                    best = Some((v, si));
                }
            }
            best
        };
        // The hunters' own rules ([`suits_for`]) leave the east of the plain, and
        // there are only so many dens in it: a hunter past them takes any
        // spot the rest of the rules allow (round 6: eleven hunters in the
        // Underfall's table, nine before).
        let chosen = pick(SPACING, true)
            .or_else(|| pick(homes::MIN_SPACING, true))
            .or_else(|| pick(homes::MIN_SPACING, false))
            // A mutant is not in the game's table and costs nobody a place: with
            // every spot of its haunt taken (the wall has six) it shares one.
            .or_else(|| m.members[i].row.is_none().then(|| pick(0, false)).flatten());
        let si = chosen.map(|c| c.1).unwrap_or_else(|| {
            panic!(
                "no den for {} ({:?}): {} spots suit",
                m.name(i),
                haunts[i],
                choices[i]
            )
        });
        let s = ground.spots[si];
        dens[i] = Some((s.x, s.z));
        why_den[i] = den_words(ground.place, haunts[i], &s, hides);
    }
    // **The den rule**, last: a huge creature that fights at home and was put
    // by a way is moved, and only it. Last, so that what was placed round it
    // keeps its own den, and the ground it leaves is not taken by the next.
    if ground.place == 0 {
        let huge: Vec<bool> = (0..k)
            .map(|i| keeps_off_the_ways(&m.members[i].genome))
            .collect();
        // The game's rows first, as above.
        for &i in &dens_order {
            let den = dens[i].expect("every kind has a den by now");
            if !huge[i] || off_the_ways(den) > WAY_OFF {
                continue;
            }
            let fd = feed[i].unwrap_or((0, 0));
            let free = |s: &&Spot, apart: i32| {
                (0..k).filter(|&j| j != i).all(|j| {
                    let d = dist_m(dens[j].expect("placed"), (s.x, s.z));
                    d >= if huge[j] { apart } else { SPACING } as i64
                })
            };
            let worth = |s: &&Spot| {
                let lane = if s.lane { 5000 } else { 0 };
                lane + WAY_EASE_PULL * off_the_ways((s.x, s.z)).min(WAY_EASE)
                    - 10 * dist_m((s.x, s.z), fd)
            };
            // A hunter keeps the hunters' own rules here too, [`EAST`] with
            // them, while there is ground that does.
            let hunts = m.members[i].traits.cell.feeding == Feeding::Hunt;
            let pick = |apart: i32, strict: bool| {
                ground
                    .wilds
                    .iter()
                    .filter(|s| suits_for(0, haunts[i], s, strict && hunts) && free(s, apart))
                    .max_by_key(|s| (worth(s), std::cmp::Reverse((s.x, s.z))))
            };
            // A mutant is not in the game's table: it shares, if it must.
            let s = pick(HUGE_APART, true)
                .or_else(|| pick(HUGE_APART, false))
                .or_else(|| m.members[i].row.is_none().then(|| pick(0, false)).flatten())
                .unwrap_or_else(|| panic!("nowhere off the ways for {}", m.name(i)));
            dens[i] = Some((s.x, s.z));
            why_den[i] = format!(
                "open ground up the crossing, {} m off the nearest way (the den rule)",
                off_the_ways((s.x, s.z))
            );
        }
    }
    (0..k)
        .map(|i| Placement {
            member: i,
            haunt: haunts[i],
            den: dens[i].expect("every kind has a den"),
            feed: feed[i].expect("every kind has a feeding ground"),
            radius: (6 + isqrt(heads[i])).min(30) as i32,
            feeds_on: std::mem::take(&mut why_feed[i]),
            dens_at: std::mem::take(&mut why_den[i]),
        })
        .collect()
}

/// The spot of the ground nearest a point that a kind of that medium can
/// stand at.
fn snap(ground: &Ground, c: (i32, i32), medium: Medium) -> (i32, i32) {
    ground
        .spots
        .iter()
        .filter(|s| feeds_at(medium, s))
        .min_by_key(|s| (dist_m((s.x, s.z), c), s.x, s.z))
        .map_or(c, |s| (s.x, s.z))
}

/// A kind's short name for the report: its place in the run and its cell.
pub fn kind_name(m: &Model, i: usize) -> String {
    let t = &m.members[i];
    format!(
        "{}{} {}",
        if m.place == 0 { "U" } else { "W" },
        i,
        t.traits.cell.name()
    )
}

fn den_words(place: usize, h: Haunt, s: &Spot, hides: bool) -> String {
    let base = match (place, h) {
        (0, Haunt::Shallows) => "the near shallows, in the water".to_string(),
        (0, Haunt::Wall) => "the foot of the last terrace, under its wall".to_string(),
        (0, _) => "the dry basin floor".to_string(),
        (_, Haunt::Grove) => format!("{} m off a giant's trunk, in the trees", s.gap),
        (_, Haunt::Burrow) => format!("soft open ground, {} m from any root", s.gap),
        (_, Haunt::Clearing) => format!("the open clearing, {} m from the trees", s.gap),
        (_, _) => format!("{} m from the trunks, among them", s.gap),
    };
    if hides && s.cover > 300 {
        format!("{base}, in cover")
    } else {
        base
    }
}
