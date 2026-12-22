//! **A place as a few numbers, and what a creature must be to live in it**
//! (generator first proof, `docs/world/creatures/generator/first-proof.md`).
//!
//! The generator does not choose a creature and then find it a home. It
//! takes a place, written as eight numbers ([`Habitat`]), and a grid of
//! kinds of creature ([`Cell`]: size band, how it feeds, how it fights), and
//! asks which genome is the best of each kind *there*. This file is the three
//! things that need no search: the places, the grid, and the score.
//!
//! The score has three parts, each a function that stands on its own
//! ([`fit`], [`plausible`], [`reads`]), and [`Judged`] is the two of them
//! that do not depend on the place, worked out once for a genome that is
//! then scored in every place.
//!
//! | Part | Asks | Built from |
//! | --- | --- | --- |
//! | (a) [`fit`] | do its senses, medium, grip, footing, light, size and mouth suit the place | the genes and the [`Habitat`] |
//! | (b) [`plausible`] | is it an animal: the plan's own plausibility, less a penalty for each of the [`RULES`] it breaks (round 2: a gene brings its body, and [`slab`]) | [`super::plan::assess`], [`super::shape`] and the rules below |
//! | (c) [`reads`] | does it fight in a way a player can read: tells at least a human reaction long, none unanswerable, a kit of a readable size, its moves not all one question; round 2: a spread of tell lengths, a kit of different kinds, a silhouette not the cast's | [`super::verdict::judge`] (M2 of `docs/design/monster-design.md`) and [`super::shape`] |
//!
//! Everything here is integer arithmetic on [`Fx`], and nothing allocates.
//! The numbers in the tables are creature and place data, judged by
//! `tests/generate.rs` and by looking at the sheets, not feel numbers.

use super::archetypes::CAST;
use super::build::{self, MoveKind, length_m};
use super::plan::assess;
use super::posture::posture;
use super::shape::{self, Shape};
use super::strike::Delivery;
use super::verdict;
use super::{Eyes, Fear, Genome, Hide, Jaw, Magic, Medium, School, Stance, Tip, fx};
use crate::fixed::Fx;
use crate::tuning::HUMAN_REACTION_FRAMES;

// ---------------------------------------------------------------------------
// The place
// ---------------------------------------------------------------------------

/// Where a place's food is. A set, because a place has more than one source:
/// the Underfall's lake mat, its carcass and what its falls throw down.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FoodWhere(pub u8);

impl FoodWhere {
    /// On the ground: grass, litter, a floor to graze.
    pub const FLOOR: FoodWhere = FoodWhere(1);
    /// In and on the water: a mat, a shallows, what drifts.
    pub const WATER: FoodWhere = FoodWhere(2);
    /// A fallen body, in one place.
    pub const CARCASS: FoodWhere = FoodWhere(4);
    /// What comes down from above: a fall's throw, a crown's debris.
    pub const ALOFT: FoodWhere = FoodWhere(8);

    pub const fn with(self, o: FoodWhere) -> FoodWhere {
        FoodWhere(self.0 | o.0)
    }

    pub const fn has(self, o: FoodWhere) -> bool {
        self.0 & o.0 != 0
    }
}

/// **A place as a few numbers**, each nought to one. The scales are
/// `docs/world/creatures/generator/places.md`'s, divided by a hundred, and
/// every number there cites the code or the page it was read from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Habitat {
    pub name: &'static str,
    /// Nought is dark, one is open sky.
    pub light: Fx,
    /// Nought is none, one is open water.
    pub water: Fx,
    /// Nought is bare, one is dense.
    pub cover: Fx,
    /// Nought is flat, one is sheer walls, ceilings and trunks: how much
    /// there is to cling to and to drop from.
    pub height: Fx,
    /// How rich the food is, nought to one.
    pub food: Fx,
    pub food_where: FoodWhere,
    /// **Round 3.** Clear air over the floor, in metres: how high a flier has
    /// before it meets a roof. [`OPEN`] for a place with sky over it.
    pub roof: Fx,
    /// Nought is hard rock, one is deep soft soil: the burrower's end.
    pub footing: Fx,
    /// **The magic in the ground** (`docs/world/creatures/magic/design.md`
    /// section 3a): a place has a theme, so a magic that is not its own is a
    /// little out of place and one it forbids is never kept.
    pub magic: PlaceMagic,
}

/// A set of schools, a bit each.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SchoolSet(pub u16);

impl SchoolSet {
    pub const NONE: SchoolSet = SchoolSet(0);

    pub const fn of(schools: &[School]) -> SchoolSet {
        let mut bits = 0;
        let mut i = 0;
        while i < schools.len() {
            bits |= 1 << schools[i] as u16;
            i += 1;
        }
        SchoolSet(bits)
    }

    pub const fn has(self, s: School) -> bool {
        self.0 & (1 << s as u16) != 0
    }

    pub fn schools(self) -> impl Iterator<Item = School> {
        School::ALL.into_iter().filter(move |s| self.has(*s))
    }
}

/// How a school stands in a place.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Kin {
    /// The place's own school: about two thirds of its magical kinds.
    Dominant,
    /// The neighbour school (or the pair): about a quarter, denning at the
    /// place's edges.
    Neighbour,
    /// A school the place allows and seldom shows: one or two kinds.
    Rare,
    /// A school the place names nowhere: it is allowed, and a little out of
    /// place.
    Stray,
    /// A school the place's own rules forbid: never kept.
    Forbidden,
}

/// **A place's magic** (design section 3a): the dominant school, the
/// neighbour school or pair, the rare set and the forbidden set.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlaceMagic {
    pub dominant: School,
    pub neighbour: SchoolSet,
    pub rare: SchoolSet,
    pub forbidden: SchoolSet,
}

impl PlaceMagic {
    /// A place with no theme: nothing is its own, nothing forbidden.
    pub const NONE: PlaceMagic = PlaceMagic {
        dominant: School::None,
        neighbour: SchoolSet::NONE,
        rare: SchoolSet::NONE,
        forbidden: SchoolSet::NONE,
    };

    pub fn kin(&self, s: School) -> Kin {
        if s == School::None {
            Kin::Stray
        } else if self.forbidden.has(s) {
            Kin::Forbidden
        } else if self.dominant == s {
            Kin::Dominant
        } else if self.neighbour.has(s) {
            Kin::Neighbour
        } else if self.rare.has(s) {
            Kin::Rare
        } else {
            Kin::Stray
        }
    }

    /// How a creature stands here: the worst of its primary school and its
    /// accent, or nothing for one that has none.
    pub fn kin_of(&self, g: &Genome) -> Option<Kin> {
        let p = g.organ.primary();
        if p == School::None {
            return None;
        }
        let a = g.organ.accent();
        Some(if a == School::None {
            self.kin(p)
        } else {
            self.kin(p).max(self.kin(a))
        })
    }

    /// **Which class of the place's kinds a creature is in**: its primary
    /// school's. An accent changes how well it fits ([`PlaceMagic::kin_of`])
    /// and may not be forbidden, and does not move it from one class to
    /// another.
    pub fn class_of(&self, g: &Genome) -> Option<Kin> {
        let p = g.organ.primary();
        (p != School::None).then(|| self.kin(p))
    }

    /// Whether a school of this creature is one the place forbids.
    pub fn forbids(&self, g: &Genome) -> bool {
        self.kin_of(g) == Some(Kin::Forbidden)
    }
}

/// **The Underfall**: a roofed, dark, wet pit under a waterfall, where the
/// roof lets daylight in at two holes and cave dwellers are blind or
/// half-blind. places.md section 1.
pub const UNDERFALL: Habitat = Habitat {
    name: "Underfall",
    light: fx(10, 100),
    water: fx(75, 100),
    cover: fx(45, 100),
    height: fx(85, 100),
    food: fx(35, 100),
    food_where: FoodWhere::WATER
        .with(FoodWhere::CARCASS)
        .with(FoodWhere::ALOFT),
    // The roof's underside is `SHELF_UNDER` = `LIP_Y` + 90 = 135 m over the
    // lake (`sim::underfall::layout`). Light stays 10: the roof is closed and
    // the sun gets in only down the two holes (`look::cave`: ambient 40 against
    // the open sky's 130, daylight only in the shafts), plus the crystals.
    roof: fx(135, 1),
    footing: fx(25, 100),
    // Stone: the pit is the ground giving way, and its way up is stalagmites,
    // boulders and floating stones. Light and dark are its neighbours at the
    // edges, by the roof's crystals; fire (the pit is wet) and air (it is
    // roofed) are rare (section 3a).
    magic: PlaceMagic {
        dominant: School::Stone,
        neighbour: SchoolSet::of(&[School::Light, School::Dark]),
        rare: SchoolSet::of(&[School::Fire, School::Air]),
        forbidden: SchoolSet::NONE,
    },
};

/// **The Great Wood**: open sky over a 400 m clearing, giants a hundred
/// metres and more tall, a floor of moss and roots, no water. places.md
/// section 2.
pub const GREAT_WOOD: Habitat = Habitat {
    name: "Great Wood",
    light: fx(70, 100),
    water: Fx::ZERO,
    cover: fx(65, 100),
    height: fx(95, 100),
    food: fx(30, 100),
    food_where: FoodWhere::FLOOR.with(FoodWhere::ALOFT),
    roof: OPEN,
    footing: fx(60, 100),
    // Air: tall, open-canopied, with updrafts. Shape is its neighbour among
    // the oldest trees; stone and light and dark are rare; fire is forbidden
    // (a wood would burn).
    magic: PlaceMagic {
        dominant: School::Air,
        neighbour: SchoolSet::of(&[School::Shape]),
        rare: SchoolSet::of(&[School::Stone, School::Light, School::Dark]),
        forbidden: SchoolSet::of(&[School::Fire]),
    },
};

/// A place with sky over it: no roof to meet.
pub const OPEN: Fx = fx(1000, 1);

/// A flier needs this many of its own lengths of clear air over the floor to
/// get off it and use its wings: 40, so a 3.4 m flier fills the Underfall's
/// 135 m. (A guess, in the units of the rest of this file: judged by
/// `tests/generate.rs` and by looking.)
pub const FLIGHT_ROOM: i32 = 40;

/// Below this much clear air a place is roofed: wings have no sky to range
/// over, no thermals and no distance, so a flier there is a short-haul
/// creature and the dozen keeps at most one.
pub const ROOFED_BELOW: Fx = fx(300, 1);

/// Whether a creature that flies has the height to, here: [`FLIGHT_ROOM`] of
/// its own lengths of clear air. A walker always has. A flier that does not is
/// never one of a place's dozen, though it may score (the air term only
/// lowers its fit).
pub fn room_to_fly(g: &Genome, h: &Habitat) -> bool {
    !assess(g).caps.flies || length_m(g.sliders.size).mul(Fx::from_int(FLIGHT_ROOM)) <= h.roof
}

/// The two places, in the order the baked table indexes them.
pub const PLACES: [Habitat; 2] = [UNDERFALL, GREAT_WOOD];

// ---------------------------------------------------------------------------
// The grid
// ---------------------------------------------------------------------------

/// How big, by body length. places.md's bands, with one change: the
/// builder's smallest body is 0.4 m (`build::length_m` of a size of
/// nothing), so "tiny, under 0.3 m" cannot be built and tiny here is under
/// 0.6 m. A tiny creature is in practice a swarm's member.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Band {
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
}

impl Band {
    pub const ALL: [Band; 5] = [
        Band::Tiny,
        Band::Small,
        Band::Medium,
        Band::Large,
        Band::Huge,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Band::Tiny => "tiny",
            Band::Small => "small",
            Band::Medium => "medium",
            Band::Large => "large",
            Band::Huge => "huge",
        }
    }

    /// The band of a body of this length in metres.
    pub fn of_length(len: Fx) -> Band {
        if len < fx(3, 5) {
            Band::Tiny
        } else if len < Fx::ONE {
            Band::Small
        } else if len < Fx::from_int(3) {
            Band::Medium
        } else if len < Fx::from_int(6) {
            Band::Large
        } else {
            Band::Huge
        }
    }

    pub fn of(g: &Genome) -> Band {
        Band::of_length(length_m(g.sliders.size))
    }
}

/// What it eats. A label the generator assigns from the genes
/// ([`feeding`]); the simulation reads little of it today (the jaw's own
/// [`super::Diet`] and the scavenger gene), but the grid and the food term
/// of the score do.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Feeding {
    /// Eats what grows on the ground, head low.
    Graze,
    /// Eats what is held up: a raised head, an upright body.
    Browse,
    /// Takes living prey.
    Hunt,
    /// Eats the fallen.
    Scavenge,
    /// Strains the water.
    Filter,
}

impl Feeding {
    pub const ALL: [Feeding; 5] = [
        Feeding::Graze,
        Feeding::Browse,
        Feeding::Hunt,
        Feeding::Scavenge,
        Feeding::Filter,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Feeding::Graze => "graze",
            Feeding::Browse => "browse",
            Feeding::Hunt => "hunt",
            Feeding::Scavenge => "scavenge",
            Feeding::Filter => "filter",
        }
    }
}

/// How it fights: places.md's six.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Mode {
    /// Runs from what outmatches it.
    Flees,
    /// Lies still, then strikes.
    Ambush,
    /// Closes and strikes: the body's own weapons, at close range.
    Charge,
    /// Throws something: a spit, a fire.
    Ranged,
    /// One record drawn as many.
    Swarm,
    /// Armour, or a ball: it does not so much fight as not be hurt.
    Armour,
}

impl Mode {
    pub const ALL: [Mode; 6] = [
        Mode::Flees,
        Mode::Ambush,
        Mode::Charge,
        Mode::Ranged,
        Mode::Swarm,
        Mode::Armour,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Mode::Flees => "flees",
            Mode::Ambush => "ambush",
            Mode::Charge => "charge",
            Mode::Ranged => "ranged",
            Mode::Swarm => "swarm",
            Mode::Armour => "armour",
        }
    }
}

/// One cell of the grid: size band, how it feeds, how it fights.
/// 5 x 5 x 6 = 150 of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub band: Band,
    pub feeding: Feeding,
    pub mode: Mode,
}

/// How many cells there are.
pub const CELLS: usize = 150;

impl Cell {
    pub const fn index(self) -> usize {
        (self.band as usize * 5 + self.feeding as usize) * 6 + self.mode as usize
    }

    pub fn name(self) -> String {
        format!(
            "{}/{}/{}",
            self.band.name(),
            self.feeding.name(),
            self.mode.name()
        )
    }
}

/// **How it feeds**, from its genes. A scavenger gene wins; a creature in
/// the water with a grinding or mandibled mouth and a mild temper is a
/// filter feeder; a grinder grazes (browses, with a raised head or an upright
/// body); anything else hunts.
pub fn feeding(g: &Genome) -> Feeding {
    if g.mind.scavenger {
        return Feeding::Scavenge;
    }
    if g.form.medium != Medium::Land
        && matches!(g.minors.jaw, Jaw::Grinder | Jaw::Mandibles)
        && g.sliders.aggression < fx(2, 5)
    {
        return Feeding::Filter;
    }
    if g.minors.jaw == Jaw::Grinder {
        if g.head == super::HeadKind::Raised || g.stance == Stance::Upright || g.form.neck > 0 {
            return Feeding::Browse;
        }
        return Feeding::Graze;
    }
    Feeding::Hunt
}

/// **How it fights**, from its genes, the first that applies of: a swarm,
/// a thrown weapon (a spit, or fire), lying still, armour (a shell or plates
/// held up by a guard, or a ball), running from the large, and otherwise
/// closing to strike.
pub fn mode(g: &Genome) -> Mode {
    if g.mind.swarm.count > 0 {
        return Mode::Swarm;
    }
    if g.organ.spit || g.organ.magic == Magic::Fire {
        return Mode::Ranged;
    }
    if g.mind.ambush || g.mind.lure {
        return Mode::Ambush;
    }
    if g.form.ball
        || (matches!(g.minors.hide, Hide::Shell | Hide::Plates) && g.sliders.guard >= fx(1, 2))
    {
        return Mode::Armour;
    }
    if g.mind.fear != Fear::Fight {
        return Mode::Flees;
    }
    Mode::Charge
}

/// The cell a genome is in.
pub fn cell_of(g: &Genome) -> Cell {
    Cell {
        band: Band::of(g),
        feeding: feeding(g),
        mode: mode(g),
    }
}

// ---------------------------------------------------------------------------
// (a) Fits the place
// ---------------------------------------------------------------------------

/// How well it perceives, by day (`lit`) or in the dark, nought to one. By
/// day the eyes count and the dark-sighted are blinded; in the dark only the
/// dark-sighted have eyes, and what is left is the floor's tremor, the ear
/// and the nose. A creature with no senses gene has the cast's omniscient
/// glance, which suits nothing in particular.
pub fn perceives(g: &Genome, lit: bool) -> Fx {
    let s = &g.mind.senses;
    let others = [s.vibration, s.hearing, s.smell]
        .iter()
        .filter(|b| **b)
        .count() as i32;
    if s.eyes == Eyes::Perfect && others == 0 {
        return fx(2, 5);
    }
    let eyes = match s.eyes {
        Eyes::Perfect | Eyes::None => Fx::ZERO,
        Eyes::Poor => fx(1, 3),
        Eyes::Sharp => Fx::ONE,
    };
    let eyes = match (lit, s.dark) {
        (true, true) => eyes.mul(fx(1, 5)),
        (true, false) => {
            if s.motion {
                eyes.mul(fx(3, 4))
            } else {
                eyes
            }
        }
        (false, true) => eyes,
        (false, false) => Fx::ZERO,
    };
    let rest = if others == 0 {
        Fx::ZERO
    } else {
        fx(2, 5).add(fx(1, 5).mul(Fx::from_int(others)))
    };
    let rest = if lit { rest.mul(fx(3, 4)) } else { rest };
    let (hi, lo) = (eyes.max(rest), eyes.min(rest));
    hi.add(lo.mul(fx(1, 4))).min(Fx::ONE)
}

/// One term of the fit: its name, how much it counts, how well it is met.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Term {
    pub name: &'static str,
    pub weight: i32,
    pub value: Fx,
}

/// How many terms the fit has.
pub const TERMS: usize = 10;

/// The terms of the fit, each nought to one:
///
/// - **senses**: [`perceives`], blended by the light, so a dark place wants
///   the blind, the dark-sighted and the feeling, and a lit place eyes;
/// - **water**: a water-only body wants water, a body at home in both a
///   little; a land body is fine anywhere;
/// - **grip**: a clinger wants walls or a roof (mostly the height, a little
///   the cover);
/// - **burrow**: a digger wants soft footing, which hard rock is not;
/// - **glow**: a lit part suits the dark and is a beacon in the day;
/// - **shy**: a light-shy body suits the dark;
/// - **size**: a body longer than the cover lets it is hemmed in, and a
///   small one in the bare is exposed;
/// - **food**: its feeding against where the place's food is, and a big
///   mouth against how rich the food is;
/// - **magic**: a school the place does not have is a little out of place, and
///   one it forbids does not fit at all ([`PlaceMagic`]);
/// - **air** (round 3): a flier needs [`FLIGHT_ROOM`] of its own lengths of
///   clear air, and half again of its reach is lost under a roof.
pub fn terms(g: &Genome, h: &Habitat) -> [Term; TERMS] {
    let caps = assess(g).caps;
    let len = length_m(g.sliders.size);
    let one = Fx::ONE;

    // Senses.
    let senses = h
        .light
        .mul(perceives(g, true))
        .add(one.sub(h.light).mul(perceives(g, false)));

    // Water.
    let water = match g.form.medium {
        Medium::Land => one,
        Medium::Both => fx(1, 2).add(h.water.mul(fx(1, 2))),
        Medium::Water => h.water.mul(fx(3, 2)).min(one),
    };

    // Grip.
    let grip = if caps.clings {
        h.height.mul(fx(3, 4)).add(h.cover.mul(fx(1, 4)))
    } else {
        one
    };

    // Burrow.
    let burrow = if caps.burrows {
        h.footing.mul(fx(3, 2)).min(one)
    } else {
        one
    };

    // Glow and shyness: both read the light.
    let glow = one.sub(g.organ.glow.mul(h.light));
    let shy = if g.mind.shy {
        one.sub(h.light.mul(fx(4, 5)))
    } else {
        one
    };

    // Size against the cover: comfortable up to 4 m, plus 16 m of bare.
    let comfort = Fx::from_int(4).add(one.sub(h.cover).mul(Fx::from_int(16)));
    let mut size = if len > comfort {
        comfort.div(len).max(fx(3, 10))
    } else {
        one
    };
    if len < one {
        size = size.min(fx(2, 5).add(h.cover.mul(fx(13, 10))).min(one));
    }

    // Food: the best its feeding can do of what the place offers, then a
    // big mouth against a poor table.
    let fw = h.food_where;
    let pick = |floor: i32, water: i32, carcass: i32, aloft: i32| -> Fx {
        let mut best = 0;
        if fw.has(FoodWhere::FLOOR) {
            best = best.max(floor);
        }
        if fw.has(FoodWhere::WATER) {
            best = best.max(water);
        }
        if fw.has(FoodWhere::CARCASS) {
            best = best.max(carcass);
        }
        if fw.has(FoodWhere::ALOFT) {
            best = best.max(aloft);
        }
        fx(best, 10)
    };
    let kind = match feeding(g) {
        Feeding::Graze => pick(10, 6, 0, 2),
        Feeding::Browse => pick(8, 4, 0, 8),
        Feeding::Hunt => pick(7, 7, 4, 4),
        Feeding::Scavenge => pick(3, 3, 10, 6),
        Feeding::Filter => pick(0, 10, 0, 0),
    };
    let hunger = len
        .div(Fx::from_int(12))
        .min(one)
        .mul(one.sub(h.food.mul(Fx::from_int(2)).min(one)))
        .mul(fx(1, 2));
    let food = kind.mul(one.sub(hunger));

    // Magic: the place's own schools suit it, the rare ones a little less, a
    // school it does not name less again, and one it forbids not at all.
    let magic = match h.magic.kin_of(g) {
        None | Some(Kin::Dominant) | Some(Kin::Neighbour) => one,
        Some(Kin::Rare) => fx(9, 10),
        Some(Kin::Stray) => fx(3, 5),
        Some(Kin::Forbidden) => Fx::ZERO,
    };

    // Air: only a flier asks it.
    let air = if super::plan::assess(g).caps.flies {
        let room = h.roof.div(len.mul(Fx::from_int(FLIGHT_ROOM))).min(one);
        let open = h.roof.div(ROOFED_BELOW).min(one);
        room.mul(fx(1, 2).add(open.mul(fx(1, 2))))
    } else {
        one
    };

    [
        Term {
            name: "senses",
            weight: 6,
            value: senses,
        },
        Term {
            name: "water",
            weight: 3,
            value: water,
        },
        Term {
            name: "grip",
            weight: 2,
            value: grip,
        },
        Term {
            name: "burrow",
            weight: 2,
            value: burrow,
        },
        Term {
            name: "glow",
            weight: 1,
            value: glow,
        },
        Term {
            name: "shy",
            weight: 1,
            value: shy,
        },
        Term {
            name: "size",
            weight: 3,
            value: size,
        },
        Term {
            name: "food",
            weight: 2,
            value: food,
        },
        Term {
            name: "magic",
            weight: 2,
            value: magic,
        },
        Term {
            name: "air",
            weight: 3,
            value: air,
        },
    ]
}

/// **(a) Does it fit the place**, nought to one: the weighted mean of the
/// [`terms`], scaled by half plus half the worst of them, so a creature that
/// fails one term outright (a swimmer in a dry place) cannot be rescued by
/// passing the rest.
pub fn fit(g: &Genome, h: &Habitat) -> Fx {
    let t = terms(g, h);
    let (mut sum, mut weights, mut worst) = (Fx::ZERO, 0, Fx::ONE);
    for term in t.iter() {
        sum = sum.add(term.value.mul(Fx::from_int(term.weight)));
        weights += term.weight;
        worst = worst.min(term.value);
    }
    let mean = sum.div(Fx::from_int(weights));
    mean.mul(fx(1, 2).add(worst.mul(fx(1, 2))))
}

// ---------------------------------------------------------------------------
// (b) Plausible
// ---------------------------------------------------------------------------

/// One way a combination of genes is incoherent: a name, the sentence that
/// says why, how much it costs, and the test.
#[derive(Clone, Copy)]
pub struct Rule {
    pub name: &'static str,
    pub why: &'static str,
    pub penalty: Fx,
    pub broken: fn(&Genome) -> bool,
}

fn has_fin(g: &Genome) -> bool {
    g.limbs.iter().flatten().any(|p| p.tip == Tip::Fin)
}

/// The rules, few and written down (`first-proof.md`). Each is a
/// combination that is a pile of parts and not an animal, which the plan's
/// own plausibility (how far the sliders are from what the body wants)
/// cannot see because it knows nothing of minds and organs.
pub const RULES: [Rule; 15] = [
    Rule {
        name: "filter-hunter",
        why: "a filter feeder does not stalk, spit or hold a den",
        penalty: fx(1, 4),
        broken: |g| {
            feeding(g) == Feeding::Filter
                && (g.organ.spit || g.mind.ambush || g.mind.den > Fx::ZERO)
        },
    },
    Rule {
        name: "huge-swarm",
        why: "a swarm is many small things: its members' lengths together are under 120 m",
        penalty: fx(3, 10),
        broken: |g| {
            g.mind.swarm.count > 0
                && length_m(g.sliders.size).mul(Fx::from_int(g.mind.swarm.count as i32))
                    > Fx::from_int(120)
        },
    },
    Rule {
        name: "scavenger-brawler",
        why: "a scavenger keeps out of fights: it is not a fierce one and does not lie in wait",
        penalty: fx(1, 5),
        broken: |g| g.mind.scavenger && (g.sliders.aggression >= fx(3, 4) || g.mind.ambush),
    },
    Rule {
        name: "ball-swimmer",
        why: "a ball that lives only in water has nothing to roll on",
        penalty: fx(1, 4),
        broken: |g| g.form.ball && g.form.medium == Medium::Water,
    },
    Rule {
        name: "burrow-aloft",
        why: "a digger does not fly, and does not live only in water",
        penalty: fx(1, 4),
        broken: |g| assess(g).caps.burrows && (g.has_wings() || g.form.medium == Medium::Water),
    },
    Rule {
        name: "clinger-giant",
        why: "nothing over four metres long hangs from a roof by a foot",
        penalty: fx(1, 4),
        broken: |g| assess(g).caps.clings && length_m(g.sliders.size) > Fx::from_int(4),
    },
    Rule {
        name: "finless-swimmer",
        why: "a body that lives only in water is limbless, or its limbs end in fins",
        penalty: fx(3, 20),
        broken: |g| g.form.medium == Medium::Water && g.stance != Stance::Limbless && !has_fin(g),
    },
    Rule {
        name: "blind-moth",
        why: "a creature drawn to light has to see it",
        penalty: fx(1, 5),
        broken: |g| g.mind.curious && g.mind.senses.eyes == Eyes::None,
    },
    Rule {
        name: "clinger-body",
        why: "a clinger is low and flat, and every walking foot holds: suckers or hooks",
        penalty: fx(1, 4),
        broken: |g| {
            assess(g).caps.clings && {
                let s = Shape::of(g);
                let holds = g
                    .pairs()
                    .filter(|(_, p)| p.role.grounded())
                    .all(|(_, p)| p.tip.clings());
                !(holds && s.tall <= fx(9, 20) && s.wide >= s.tall)
            }
        },
    },
    Rule {
        name: "swimmer-body",
        why: "a swimmer is an eel, or finned with a long tail; a wader, in water and out, may stand on legs half its length instead",
        penalty: fx(1, 5),
        broken: |g| {
            g.form.medium != Medium::Land && g.stance != Stance::Limbless && {
                let s = Shape::of(g);
                !(has_fin(g) && s.tail >= fx(3, 10)
                    || g.form.medium == Medium::Both && s.leg >= fx(1, 2))
            }
        },
    },
    Rule {
        name: "burrower-wide",
        why: "a burrower is narrow: a body wider than nine twentieths of its length does not go underground",
        penalty: fx(1, 5),
        broken: |g| assess(g).caps.burrows && Shape::of(g).wide > fx(9, 20),
    },
    Rule {
        name: "ball-body",
        why: "a ball is a trunk, or a short, wide, armoured body",
        penalty: fx(1, 5),
        broken: |g| {
            g.form.ball
                && g.form.trunk == 0
                && !(matches!(g.minors.hide, Hide::Shell | Hide::Plates)
                    && Shape::of(g).wide >= fx(1, 2))
        },
    },
    Rule {
        name: "huge-legs",
        why: "a huge body has legs to match: over six metres they are a fifth of its length at least",
        penalty: fx(1, 5),
        broken: |g| {
            length_m(g.sliders.size) > Fx::from_int(6)
                && g.stance != Stance::Limbless
                && g.form.trunk == 0
                && Shape::of(g).leg < fx(1, 5)
        },
    },
    Rule {
        name: "long-neck-low",
        why: "a neck over two fifths of the body's length is carried by a body that stands: a low-slung or limbless one cannot hold it up",
        penalty: fx(1, 5),
        broken: |g| {
            matches!(g.stance, Stance::Lowslung | Stance::Limbless) && Shape::of(g).neck > fx(2, 5)
        },
    },
    Rule {
        name: "shy-glower",
        why: "a creature that shuns light does not carry one, unless it is a lure",
        penalty: fx(3, 20),
        broken: |g| g.mind.shy && g.organ.glows() && !g.mind.lure,
    },
];

/// Which rules a genome breaks, as a bit for each in [`RULES`].
pub fn broken(g: &Genome) -> u32 {
    let mut bits = 0;
    for (i, r) in RULES.iter().enumerate() {
        if (r.broken)(g) {
            bits |= 1 << i;
        }
    }
    bits
}

/// How many of the new genes a creature has on: each sense, the eyes if it
/// has them, the form genes, a grip, the behaviours and the organs. A
/// creature is built to a few ideas, and one with every trick is a pile of
/// them: the search would otherwise give everything every sense, since
/// nothing in the fit charges for a gene.
pub fn tricks(g: &Genome) -> usize {
    let s = &g.mind.senses;
    let m = &g.mind;
    [
        s.eyes != Eyes::Perfect,
        s.dark,
        s.motion,
        s.hearing,
        s.vibration,
        s.smell,
        g.form.trunk > 0,
        g.form.burrow != super::Burrow::Auto,
        g.form.medium != Medium::Land,
        g.form.ball,
        g.limbs.iter().flatten().any(|p| p.tip.clings()),
        m.ambush,
        m.fear != Fear::Fight,
        m.den > Fx::ZERO,
        m.scavenger,
        m.shy,
        m.swarm.count > 0,
        m.curious,
        m.lure,
        g.organ.glows(),
        g.organ.spit,
        g.organ.primary() != School::None,
        g.organ.accent() != School::None,
    ]
    .iter()
    .filter(|b| **b)
    .count()
}

/// Tricks a creature may have before each one costs it.
pub const TRICKS_FREE: usize = 4;

/// What each trick past [`TRICKS_FREE`] costs the plausibility.
pub const TRICK_COST: Fx = fx(1, 16);

/// What a slab costs the plausibility, at the least and at the worst.
pub const SLAB_PENALTY: Fx = fx(3, 10);
pub const SLAB_WORST: Fx = fx(7, 10);

/// **The slab** (round 3): a body as wide as it is long and a fifth as deep
/// or more. Measured as `wide x deep`, both shares of the length
/// ([`Shape::bulk`]); over [`SLAB_FROM`] it is a slab, and the cost grows to
/// [`SLAB_WORST`] by twice that. A ball is allowed to be short and wide, up to
/// [`SLAB_FROM_BALL`] (the Pillbug's 0.31 is under it); a ball past that is a
/// brick. Not one of the [`RULES`], which the cast breaks none of: the
/// Mireback (0.32) and the Siegeshell (0.41), drawn by hand, are slabs.
pub fn slab(g: &Genome) -> bool {
    Shape::of(g).bulk() > slab_from(g)
}

/// Where a body's slab begins: [`SLAB_FROM`], and [`SLAB_FROM_BALL`] for a ball.
pub fn slab_from(g: &Genome) -> Fx {
    if g.form.ball {
        SLAB_FROM_BALL
    } else {
        SLAB_FROM
    }
}

/// A ball's own threshold: 0.32.
pub const SLAB_FROM_BALL: Fx = fx(8, 25);

/// How slab-like a body must be to count as one: 0.20. The slabs the sheets
/// showed in round 2 were 0.21 to 0.29; the unslabby cast is under 0.18
/// (the Gecko's flat body is 0.17) and a flier or a walker on long legs 0.12 at most.
pub const SLAB_FROM: Fx = fx(1, 5);

/// What the slab costs this body: nothing, or from [`SLAB_PENALTY`] up to
/// [`SLAB_WORST`] as it passes twice [`SLAB_FROM`].
pub fn slab_cost(g: &Genome) -> Fx {
    if !slab(g) {
        return Fx::ZERO;
    }
    let from = slab_from(g);
    let past = Shape::of(g).bulk().sub(from).div(from).min(Fx::ONE);
    SLAB_PENALTY.add(SLAB_WORST.sub(SLAB_PENALTY).mul(past))
}

/// What each [`CONTRADICTIONS`] pair costs the plausibility.
pub const CONTRADICTION_COST: Fx = fx(3, 10);

/// The most of a long neck, a lean, a sail and a frill one body shows.
pub const MAX_DISPLAYS: u32 = 2;

/// The most kinds of foot a body has: one walking kind and one other.
pub const MAX_TIP_KINDS: u32 = 2;

fn has_tip(g: &Genome, t: Tip) -> bool {
    g.limbs.iter().flatten().any(|p| p.tip == t)
}

fn armoured_hide(g: &Genome) -> bool {
    matches!(g.minors.hide, Hide::Shell | Hide::Plates)
}

/// **Pairs of genes that contradict each other** (round 3): a gene stack such as
/// "eight-legged, finned, talons, hooves, armoured" reads as noise, because
/// each gene is one idea and two of them on one body say opposite things. A
/// pair costs [`CONTRADICTION_COST`] plausibility each, and the search keeps
/// no creature that has one (a creature is not a pile of parts). Written
/// down, with the reason, in `first-proof.md`; the cast breaks none. Three
/// more pairs are in [`RULES`] already: a filter feeder with a spitter
/// (`filter-hunter`), a swarm too big for its members (`huge-swarm`) and a
/// blind creature drawn to light (`blind-moth`).
pub const CONTRADICTIONS: [Rule; 26] = [
    Rule {
        name: "hoof-grip",
        why: "a hoof is for running and a talon, sucker or hook is for holding: one body has one",
        penalty: CONTRADICTION_COST,
        broken: |g| {
            has_tip(g, Tip::Hoof)
                && (has_tip(g, Tip::Talon) || has_tip(g, Tip::Sucker) || has_tip(g, Tip::Hook))
        },
    },
    Rule {
        name: "fins-on-land",
        why: "a fin pushes water: a body with no water medium has nothing to push",
        penalty: CONTRADICTION_COST,
        broken: |g| has_fin(g) && g.form.medium == Medium::Land,
    },
    Rule {
        name: "fin-hoof",
        why: "a fin and a hoof are a swimmer's foot and a runner's: neither is both",
        penalty: CONTRADICTION_COST,
        broken: |g| has_fin(g) && has_tip(g, Tip::Hoof),
    },
    Rule {
        name: "heavy-wings",
        why: "wings lift a light body: armour on one over a metre long is too heavy to fly",
        penalty: CONTRADICTION_COST,
        broken: |g| {
            g.has_wings() && armoured_hide(g) && length_m(g.sliders.size) >= Fx::from_int(1)
        },
    },
    Rule {
        name: "swarm-den",
        why: "a swarm is spread over a place and has no home to hold",
        penalty: CONTRADICTION_COST,
        broken: |g| g.mind.swarm.count > 0 && g.mind.den > Fx::ZERO,
    },
    Rule {
        name: "ball-wings",
        why: "a ball rolls up and a flier spreads: it is not both",
        penalty: CONTRADICTION_COST,
        broken: |g| g.form.ball && g.has_wings(),
    },
    Rule {
        name: "swimmer-wings",
        why: "a body that lives only in water has no air to open its wings in",
        penalty: CONTRADICTION_COST,
        broken: |g| g.form.medium == Medium::Water && g.has_wings(),
    },
    Rule {
        name: "trunk-wings",
        why: "a chain of leg-bearing segments is carried on its legs: it does not fly",
        penalty: CONTRADICTION_COST,
        broken: |g| g.form.trunk > 0 && g.has_wings(),
    },
    Rule {
        name: "shy-curious",
        why: "a creature cannot both shun light and be drawn to it",
        penalty: CONTRADICTION_COST,
        broken: |g| g.mind.shy && g.mind.curious,
    },
    Rule {
        name: "hooved-flier",
        why: "a hoof is for the ground; a flier's feet are for perching or holding",
        penalty: CONTRADICTION_COST,
        broken: |g| g.has_wings() && has_tip(g, Tip::Hoof),
    },
    Rule {
        name: "armoured-clinger",
        why: "a body that hangs from a roof by a foot does not carry a shell or plates",
        penalty: CONTRADICTION_COST,
        broken: |g| assess(g).caps.clings && armoured_hide(g),
    },
    Rule {
        name: "digger-hoof",
        why: "a burrower digs with claws, not a hoof or a fin",
        penalty: CONTRADICTION_COST,
        broken: |g| assess(g).caps.burrows && (has_tip(g, Tip::Hoof) || has_fin(g)),
    },
    Rule {
        name: "display-medley",
        why: "a body shows at most two of a long neck, a lean, a sail and a frill: all of them are a pile of parts, not an animal",
        penalty: CONTRADICTION_COST,
        broken: |g| {
            (g.form.neck > 0) as u32
                + (g.form.lean != super::Lean::Off) as u32
                + (g.minors.back == super::Back::Sail) as u32
                + (g.minors.crown == super::Crown::Frill) as u32
                > MAX_DISPLAYS
        },
    },
    Rule {
        name: "neck-ball",
        why: "a ball tucks everything in: a long neck is the opposite of curling up",
        penalty: CONTRADICTION_COST,
        broken: |g| g.form.ball && g.form.neck > 0,
    },
    Rule {
        name: "sail-burrower",
        why: "a sail stands over the back: a body that goes under the ground carries nothing that catches on the roof of its tunnel",
        penalty: CONTRADICTION_COST,
        broken: |g| g.minors.back == super::Back::Sail && assess(g).caps.burrows,
    },
    Rule {
        name: "sail-ball",
        why: "a ball rolls: a plate standing on its back has nowhere to go when it curls",
        penalty: CONTRADICTION_COST,
        broken: |g| g.minors.back == super::Back::Sail && g.form.ball,
    },
    Rule {
        name: "frill-ball",
        why: "a ball rolls: a plate standing out behind the head does not curl up",
        penalty: CONTRADICTION_COST,
        broken: |g| g.minors.crown == super::Crown::Frill && g.form.ball,
    },
    Rule {
        name: "foot-medley",
        why: "a body has one kind of walking foot and at most one other, not three kinds",
        penalty: CONTRADICTION_COST,
        broken: |g| Shape::of(g).tips.count_ones() > MAX_TIP_KINDS,
    },
    Rule {
        name: "clinger-den",
        why: "a clinger hangs from its wall and drops on what passes under it: a den is ground to hold, and one that guards it climbs back to it instead of dropping (`tests/bred_world.rs` walks a fighter under every clinger of the table)",
        penalty: CONTRADICTION_COST,
        broken: |g| assess(g).caps.clings && g.mind.den > Fx::ZERO,
    },
    // The magic round (`docs/world/creatures/magic/design.md` section 4):
    // one primary and one accent, one school to a body region, and the
    // pairs that are refused. Light and dark together are not among them: the
    // world pairs them and so does the Dual mage.
    Rule {
        name: "accent-repeats",
        why: "an animal has one primary school and at most one accent: the accent is another school, and there is no accent without a primary",
        penalty: CONTRADICTION_COST,
        broken: |g| {
            let s = &g.organ.schools;
            s.accent != School::None
                && (s.accent == g.organ.primary() || g.organ.primary() == School::None)
        },
    },
    Rule {
        name: "school-region",
        why: "one school to a region of the body: the primary and the accent never show in the same part",
        penalty: CONTRADICTION_COST,
        broken: |g| {
            let s = &g.organ.schools;
            s.primary != School::None
                && s.accent != School::None
                && s.accent != s.primary
                && school_region(g, s.primary)
                    .is_some_and(|r| school_region(g, s.accent) == Some(r))
        },
    },
    Rule {
        name: "shadow-dark",
        why: "shadow and dark both read as a dark outline: the player cannot tell which attack is coming, so a body has one or the other",
        penalty: CONTRADICTION_COST,
        broken: |g| g.organ.has_school(School::Shadow) && g.organ.has_school(School::Dark),
    },
    Rule {
        name: "shape-shadow",
        why: "shape and shadow both break the outline: a part that reforms and a copy that lags cannot be told apart",
        penalty: CONTRADICTION_COST,
        broken: |g| g.organ.has_school(School::Shape) && g.organ.has_school(School::Shadow),
    },
    Rule {
        name: "fire-in-water",
        why: "a fire animal does not live in the water: its glow goes out",
        penalty: CONTRADICTION_COST,
        broken: |g| g.organ.has_school(School::Fire) && g.form.medium == Medium::Water,
    },
    Rule {
        name: "blood-fire-part",
        why: "blood and fire on one part: both want the throat sac, and a part shows one school",
        penalty: CONTRADICTION_COST,
        broken: |g| {
            g.organ.has_school(School::Blood)
                && g.organ.has_school(School::Fire)
                && school_region(g, School::Blood)
                    .is_some_and(|r| school_region(g, School::Fire) == Some(r))
        },
    },
    Rule {
        name: "stone-flier",
        why: "stone is too heavy to fly: a body with wings does not carry it (the heavy-wings rule)",
        penalty: CONTRADICTION_COST,
        broken: |g| g.organ.has_school(School::Stone) && g.has_wings(),
    },
];

/// The body region a creature's look of a school is in, if it has one.
fn school_region(g: &Genome, s: School) -> Option<super::organ::Region> {
    let l = g.organ.schools.look_of(s);
    s.looks().get(l as usize).map(|l| l.region)
}

/// Which contradictions a genome has, as a bit for each in [`CONTRADICTIONS`].
pub fn contradictions(g: &Genome) -> u32 {
    let mut bits = 0;
    for (i, r) in CONTRADICTIONS.iter().enumerate() {
        if (r.broken)(g) {
            bits |= 1 << i;
        }
    }
    bits
}

/// **(b) Is it an animal**, nought to one: the plan's plausibility
/// ([`assess`]: how far its sliders are from what its parts want) less the
/// penalty of every rule it breaks, and of every trick past the fourth.
pub fn plausible(g: &Genome) -> Fx {
    let mut p = assess(g).plausibility;
    let bits = broken(g);
    for (i, r) in RULES.iter().enumerate() {
        if bits & (1 << i) != 0 {
            p = p.sub(r.penalty);
        }
    }
    let over = tricks(g).saturating_sub(TRICKS_FREE);
    p = p.sub(TRICK_COST.mul(Fx::from_int(over as i32)));
    let bad = contradictions(g);
    for (i, r) in CONTRADICTIONS.iter().enumerate() {
        if bad & (1 << i) != 0 {
            p = p.sub(r.penalty);
        }
    }
    p = p.sub(slab_cost(g));
    super::unit(p)
}

// ---------------------------------------------------------------------------
// (c) Fights and reads well
// ---------------------------------------------------------------------------

/// The pieces of how a kit reads, each nought to one. Measured by
/// [`verdict::judge`], which is the bestiary contract's own (M2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reads {
    /// Every damaging move's tell is at least a human reaction long.
    pub reaction: Fx,
    /// None of them unanswerable.
    pub answerable: Fx,
    /// A readable number of damaging moves: three to six is full marks.
    pub kit: Fx,
    /// Not all the same question; no two cocked alike.
    pub different: Fx,
    /// Every one of them can be punished after it lands.
    pub punishable: Fx,
    /// A threat at more than one range.
    pub ranges: Fx,
    /// **Round 2.** The damaging moves' tells are not all the same length: a
    /// fast one and a slow one, so the fight has a rhythm. Nought for a kit
    /// of one, a full mark at three reaction times between the shortest and
    /// the longest.
    pub spread: Fx,
    /// **Round 2.** A kit of different kinds of move (a bite, a stomp, a
    /// throw), arriving different ways (swept, an area, thrown): distinct
    /// kinds up to five and distinct deliveries up to three.
    pub variety: Fx,
    /// **Round 2.** The silhouette is not the cast's: the body's shape
    /// ([`Shape`]) at least [`SILHOUETTE_APART`] from the nearest of the
    /// cast's, or a share of it.
    pub silhouette: Fx,
    /// How many damaging moves it has.
    pub damaging: usize,
}

/// The weights of [`Reads`]' parts, in twentieths, in the order of its
/// fields. M1, a tell a human can react to, is still the heaviest.
pub const READS_WEIGHTS: [i32; 9] = [6, 3, 2, 2, 1, 1, 2, 2, 1];

/// How far from the nearest of the cast a body's shape has to be to be
/// wholly its own: a body that differs in a limb count and a proportion.
pub const SILHOUETTE_APART: Fx = fx(7, 2);

/// How distinct a shape is from the cast's, nought to one.
pub fn distinct_from_cast(g: &Genome) -> Fx {
    let me = Shape::of(g);
    let mut nearest = Fx::from_int(100);
    for (_, _, c, _) in CAST.iter() {
        nearest = nearest.min(shape::distance(&me, &Shape::of(c)));
    }
    nearest.div(SILHOUETTE_APART).min(Fx::ONE)
}

impl Reads {
    pub fn score(&self) -> Fx {
        let parts = [
            self.reaction,
            self.answerable,
            self.kit,
            self.different,
            self.punishable,
            self.ranges,
            self.spread,
            self.variety,
            self.silhouette,
        ];
        let mut sum = Fx::ZERO;
        for (p, w) in parts.iter().zip(READS_WEIGHTS) {
            sum = sum.add(p.mul(Fx::from_int(w)));
        }
        sum.div(Fx::from_int(20))
    }
}

/// How a kit reads, measured on the built body. A creature that runs
/// ([`Mode::Flees`]) is allowed a kit of one, or of none.
pub fn read_kit(g: &Genome) -> Reads {
    read_kit_in(g, &posture(g))
}

/// [`read_kit`] for a posture already solved.
pub fn read_kit_in(g: &Genome, q: &super::posture::Posture) -> Reads {
    let (kit, n) = super::strike::kit(g, q);
    read_kit_with(g, q, &kit, n)
}

/// [`read_kit`] for a posture and a kit already worked out.
pub fn read_kit_with(
    g: &Genome,
    q: &super::posture::Posture,
    kit: &[Option<(super::build::MoveSpec, super::strike::Motion)>; build::MAX_MOVES],
    n: usize,
) -> Reads {
    let v = verdict::judge_kit(g, q, kit, n);
    let n = v.damaging;
    let one = Fx::ONE;
    let share = |bad: usize| -> Fx {
        if n == 0 {
            Fx::ZERO
        } else {
            one.sub(Fx::ratio(bad as i32, n as i32))
        }
    };
    let slow = v
        .iter()
        .filter(|r| r.damaging && (r.tell as i64) < HUMAN_REACTION_FRAMES as i64)
        .count();
    let runs = mode(g) == Mode::Flees;
    let kit = match n {
        0 => {
            if runs {
                fx(3, 5)
            } else {
                Fx::ZERO
            }
        }
        1 => {
            if runs {
                one
            } else {
                fx(2, 5)
            }
        }
        2 => fx(7, 10),
        3..=6 => one,
        7 => fx(4, 5),
        _ => fx(3, 5),
    };
    let three = n.min(3);
    let different = if n <= 1 {
        one
    } else {
        let spread = Fx::ratio(v.questions.min(three) as i32, three as i32);
        let alike = Fx::ratio(v.lookalikes.min(4) as i32, 10);
        spread.sub(alike).max(Fx::ZERO)
    };
    let ranged = [v.close, v.mid, v.long].iter().filter(|b| **b).count() as i32;
    // The tells' spread, and the kit's variety, over the damaging moves.
    let (mut lo, mut hi) = (i32::MAX, 0);
    let mut kinds = 0usize;
    let mut seen = [None::<MoveKind>; build::MAX_MOVES];
    let mut deliveries = 0u8;
    for r in v.iter().filter(|r| r.damaging) {
        lo = lo.min(r.tell);
        hi = hi.max(r.tell);
        if !seen.contains(&Some(r.kind)) {
            seen[kinds] = Some(r.kind);
            kinds += 1;
        }
        deliveries |= match r.delivery {
            Delivery::Swept => 1,
            Delivery::Area(_) => 2,
            Delivery::Thrown => 4,
            Delivery::None => 0,
        };
    }
    let spread = if n < 2 {
        Fx::ZERO
    } else {
        Fx::ratio(
            (hi - lo).min(3 * HUMAN_REACTION_FRAMES as i32),
            3 * HUMAN_REACTION_FRAMES as i32,
        )
    };
    let variety = Fx::ratio(kinds.min(5) as i32, 5)
        .mul(fx(3, 5))
        .add(Fx::ratio((deliveries.count_ones() as i32 - 1).clamp(0, 2), 2).mul(fx(2, 5)));
    Reads {
        reaction: share(slow),
        answerable: share(v.unanswerable),
        kit,
        different,
        punishable: share(v.safe),
        ranges: Fx::ratio(ranged, 3),
        spread,
        variety,
        silhouette: distinct_from_cast(g),
        damaging: n,
    }
}

/// **(c) Does it fight and read well**, nought to one.
pub fn reads(g: &Genome) -> Fx {
    read_kit(g).score()
}

// ---------------------------------------------------------------------------
// The three together
// ---------------------------------------------------------------------------

/// The score of one genome in one place: the three parts and their
/// weighted sum (two fifths fit, a quarter plausible, the rest reads).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Score {
    pub fit: Fx,
    pub plausible: Fx,
    pub reads: Fx,
    pub total: Fx,
}

/// The weights, in twentieths: fit, plausible, reads.
pub const SCORE_WEIGHTS: [i32; 3] = [8, 5, 7];

impl Score {
    pub fn of(fit: Fx, plausible: Fx, reads: Fx) -> Score {
        let sum = fit
            .mul(Fx::from_int(SCORE_WEIGHTS[0]))
            .add(plausible.mul(Fx::from_int(SCORE_WEIGHTS[1])))
            .add(reads.mul(Fx::from_int(SCORE_WEIGHTS[2])));
        Score {
            fit,
            plausible,
            reads,
            total: sum.div(Fx::from_int(20)),
        }
    }
}

/// What a genome is, apart from where it is: its cell, and the two parts of
/// the score that do not depend on the place. The expensive ones
/// ([`verdict::judge`] builds the body and measures every move) are worked
/// out once here and the cheap one ([`fit`]) for each place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Judged {
    pub cell: Cell,
    pub plausible: Fx,
    pub reads: Fx,
}

/// **The cheap half of a judgement**: the cell and the plausibility, which
/// cost microseconds. The rest ([`measure`]) builds the body and every move,
/// milliseconds, so a search asks it only of what could win.
pub fn glance(g: &Genome) -> (Cell, Fx) {
    (cell_of(g), plausible(g))
}

/// **Whether a creature may be a winner at all** (round 3): it has no
/// contradicting pair of genes ([`CONTRADICTIONS`]) and is no slab ([`slab`]).
/// Both also cost plausibility; this is what the search keeps no creature
/// without, since a creature that costs can still win a cell no clean one
/// reaches.
pub fn presentable(g: &Genome) -> bool {
    contradictions(g) == 0 && !slab(g)
}

/// **The dear half**: how well it reads, or `None` if the genome overflows
/// the builder's caps ([`build::budget`]): a body that silently lost a leg
/// is never judged.
pub fn measure(g: &Genome) -> Option<Fx> {
    // The budget and the reads both want the kit, which is most of the cost
    // of either: work it out once.
    let q = posture(g);
    let body = build::body_in(g, &q);
    let (kit, n, kit_over) = super::strike::kit_checked(g, &q);
    if body.overflow || kit_over {
        return None;
    }
    Some(read_kit_with(g, &q, &kit, n).score())
}

/// The most a genome can score, if it reads perfectly: what a search checks
/// against what is already held before it pays for [`measure`].
pub fn ceiling(fit: Fx, plausible: Fx) -> Fx {
    Score::of(fit, plausible, Fx::ONE).total
}

/// Judge a genome, or `None` if it overflows the builder's caps.
pub fn judge(g: &Genome) -> Option<Judged> {
    let (cell, plausible) = glance(g);
    measure(g).map(|reads| Judged {
        cell,
        plausible,
        reads,
    })
}

impl Judged {
    pub fn in_place(&self, g: &Genome, h: &Habitat) -> Score {
        Score::of(fit(g, h), self.plausible, self.reads)
    }
}

/// A genome's score in a place, from nothing.
pub fn score(g: &Genome, h: &Habitat) -> Option<Score> {
    judge(g).map(|j| j.in_place(g, h))
}

// ---------------------------------------------------------------------------
// What each place should fill
// ---------------------------------------------------------------------------

/// A niche inside a cell: what a wanted creature must also be. places.md
/// names a clinger, a ceiling ambusher and a water ambusher inside cells of
/// the same shape as ones with none of that.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Niche {
    Any,
    /// Its feet hold: a wall or a roof, **it hunts** (it fights what it hangs
    /// over) **and it finds a body in the dark**
    /// ([`perceives`] in the dark at all): a clinger drops on what passes under
    /// it, and the Underfall is dark (round 6: a sight-only clinger hung over
    /// a fighter it could not see, and `tests/bred_world.rs` stood one under it).
    Clings,
    /// It lives in water or can.
    Swims,
}

impl Niche {
    pub fn holds(self, g: &Genome) -> bool {
        match self {
            Niche::Any => true,
            Niche::Clings => {
                assess(g).caps.clings && g.mind.hunts() && perceives(g, false) > Fx::ZERO
            }
            Niche::Swims => g.form.medium != Medium::Land,
        }
    }
}

// ---------------------------------------------------------------------------
// The builder
// ---------------------------------------------------------------------------

/// **The shortest the builder may be**, metres of body: the Underfall's one
/// sign of intent is an ordered spiral of stones as long as a way is high
/// (`underfall::spray`, a tread a body-length and more across and two to three
/// metres over the one before), set by something that can raise a slab its
/// own size. The Large band begins at three metres.
pub const BUILDER_LENGTH: Fx = fx(3, 1);

/// **How much longer than the work's farthest tread its leash is**, metres:
/// the maker's home is the nearest good ground to the den's foot, not the foot.
pub const BUILDER_SLACK: i32 = 6;

/// **Whether a creature is the kind that built the Underfall's spiral**
/// (`docs/world/creatures/magic/stone.md`, "The builder"): a stone animal
/// that sets stones with its crusted forelimb (its first look is the Hurl's),
/// big enough to raise one the size of a tread, that fights what it meets
/// rather than running from it, on land, and no scavenger or swarm. Read off
/// the genes, so a re-bake that moves the table's rows finds it again.
pub fn builds(g: &Genome) -> bool {
    g.organ.magic == Magic::Stone
        && super::stone::attacks(g)[0] == Some(super::stone::Attack::Hurl)
        && g.mind.fear == Fear::Fight
        && !g.mind.scavenger
        && g.mind.swarm.count == 0
        && g.form.medium == Medium::Land
        && length_m(g.sliders.size) >= BUILDER_LENGTH
}

/// **The builder's leash**, in its own body lengths (the den gene): enough to
/// reach the farthest tread of the way beside its den from its home, and no
/// more. It lies inside the leash a den guard may keep
/// ([`super::mind::LEASH_LEAST`] to [`super::mind::LEASH_MOST`]).
pub fn builder_leash(g: &Genome) -> Fx {
    let metres =
        crate::underfall::spray::work_reach(crate::underfall::spray::BUILDER_DEN) + BUILDER_SLACK;
    let len = length_m(g.sliders.size).raw().max(1) as i64;
    let lengths = (metres as i64 * 65536 + len - 1) / len;
    Fx::from_int(lengths.clamp(
        super::mind::LEASH_LEAST.to_int() as i64,
        super::mind::LEASH_MOST.to_int() as i64,
    ) as i32)
}

/// One cell a place is asked to fill, from places.md section 3.
#[derive(Clone, Copy, Debug)]
pub struct Want {
    pub band: Band,
    /// Any of these (places.md's "plant" is graze or browse).
    pub feedings: &'static [Feeding],
    pub mode: Mode,
    pub niche: Niche,
    /// places.md's creature idea.
    pub idea: &'static str,
}

impl Want {
    pub fn matches(&self, g: &Genome, cell: Cell) -> bool {
        cell.band == self.band
            && cell.mode == self.mode
            && self.feedings.contains(&cell.feeding)
            && self.niche.holds(g)
    }
}

/// What the Underfall fills: the roof makes the demand.
pub const UNDERFALL_WANTS: [Want; 6] = [
    Want {
        band: Band::Tiny,
        feedings: &[Feeding::Scavenge],
        mode: Mode::Swarm,
        niche: Niche::Any,
        idea: "carcass-fed mite swarm, in the carcass's lee",
    },
    Want {
        band: Band::Small,
        feedings: &[Feeding::Scavenge],
        mode: Mode::Flees,
        niche: Niche::Any,
        idea: "blind floor scavenger that works by touch and water",
    },
    Want {
        band: Band::Small,
        feedings: &[Feeding::Hunt],
        mode: Mode::Ambush,
        niche: Niche::Clings,
        idea: "wall clinger: holds the Lip face, ledges and chimney, drops on a passer-by",
    },
    Want {
        band: Band::Medium,
        feedings: &[Feeding::Hunt],
        mode: Mode::Ambush,
        niche: Niche::Clings,
        idea: "ceiling ambusher: hangs from the roof's crystals and drops",
    },
    Want {
        band: Band::Large,
        feedings: &[Feeding::Hunt],
        mode: Mode::Ambush,
        niche: Niche::Swims,
        idea: "deep-pool ambusher that pulls a body off the bank",
    },
    Want {
        band: Band::Small,
        feedings: &[Feeding::Filter],
        mode: Mode::Swarm,
        niche: Niche::Any,
        idea: "shallow-water filter feeder in the spray",
    },
];

/// What the Great Wood fills: the trees and the clearing make the demand.
pub const WOOD_WANTS: [Want; 5] = [
    Want {
        band: Band::Large,
        feedings: &[Feeding::Graze, Feeding::Browse],
        mode: Mode::Flees,
        niche: Niche::Any,
        idea: "fast grazer of the clearing grass, bolts to the trunks",
    },
    Want {
        band: Band::Huge,
        feedings: &[Feeding::Graze, Feeding::Browse],
        mode: Mode::Armour,
        niche: Niche::Any,
        idea: "slow browser on the root-buttresses, turtle-shelled",
    },
    Want {
        band: Band::Small,
        feedings: &[Feeding::Hunt],
        mode: Mode::Ranged,
        niche: Niche::Any,
        idea: "branch-dwelling spitter that hits a body on a limb from above",
    },
    Want {
        band: Band::Small,
        feedings: &[Feeding::Scavenge],
        mode: Mode::Swarm,
        niche: Niche::Any,
        idea: "leaf-litter and deadwood swarm on fallen crown debris",
    },
    Want {
        band: Band::Large,
        feedings: &[Feeding::Hunt],
        mode: Mode::Ambush,
        niche: Niche::Any,
        idea: "stalks from a trunk or prop roots, drops on a body in the open",
    },
];

/// What each place is asked to fill, by its index in [`PLACES`].
pub fn wants(place: usize) -> &'static [Want] {
    match place {
        0 => &UNDERFALL_WANTS,
        _ => &WOOD_WANTS,
    }
}

/// How many creatures a place's baked table holds, at most (round 4: about
/// forty; a place whose search cannot find that many coherent, distinct
/// ones keeps fewer, and `tests/generate.rs` says how few it may).
pub const PER_PLACE: usize = 40;
/// **The most kinds the two places' tables hold together**: the pool's slain
/// bits are a `u64` and its wound bits two a row in two words of thirty-two
/// ([`super::world::ALL`] is asserted under it). A search that finds more
/// than a share of it a place keeps the first of them in the order it chose
/// them ([`super::search::run_on`]): the wants, then the best of the rest,
/// each worth most when it was picked.
pub const MAX_KINDS: usize = 64;
/// The fewest a place's table may hold: what the committed search found
/// (29 and 31) less a few for a re-run that finds a little less.
pub const LEAST_PER_PLACE: usize = 24;
/// What a place held before round 4.
pub const DOZEN: usize = 12;
