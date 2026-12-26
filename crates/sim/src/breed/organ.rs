//! **What a creature does that you see** (generator round 1, Pass C,
//! `docs/world/creatures/generator/cut-round-1.md`).
//!
//! Pass A said what a body is and Pass B what it knows. These are the
//! organs it shows: a light it carries, a spit it throws, and the animal's
//! way of doing what a class does with magic. Each is off in the cast
//! ([`Organ::NONE`]), so the eleven creatures are the creatures they were
//! and every fingerprint is the one it was.
//!
//! | Gene | Says |
//! | --- | --- |
//! | C1 [`Organ::glow`] | a lit part, and how bright it burns (nought is off). The light is read by [`super::senses`] through [`Lit`] and [`super::actor::Actor::subject`] |
//! | C1 [`super::Mind::lure`] | the glow is dangled -- brightened and dimmed on a clock -- to draw something in (a behaviour, so it is a mind gene) |
//! | C2 [`Organ::spit`] | a ranged spit: a windup the whole body shows, then a shot along the floor, stopped by the first solid thing ([`super::place::Place::room`]) |
//! | C3 [`Organ::magic`] | a kind, and the organ that shows it -- [`expression`] says what each does |
//!
//! **The magic gene follows the classes.** Every kind is a kind of magic a
//! class has (`docs/design/`), and its [`Expression`] cites the line it
//! follows. The Champion and the Bulwark have none, so there is no kind for
//! them; and the cut's "transformation" has no class behind it, so it is not
//! a kind (a creature that changes when it is hurt is metamorphosis, which
//! the cut kept for a later round).
//!
//! Nothing here allocates.

use super::fx;
use crate::fixed::Fx;
use crate::math::V3;

/// A kind of magic: which class's, and so what the organ does.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Magic {
    /// The cast: none.
    None,
    /// The Elementalist's stone: a patch of floor churns, and a slab comes up.
    Stone,
    /// The Elementalist's air: a gust that pushes.
    Air,
    /// The Elementalist's fire: cinders thrown, that light what they touch.
    Fire,
    /// The Blood mage's: a spray that spills the other and heals her.
    Blood,
    /// The Reaver's shadow: it is somewhere else, cloaked, and then there.
    Shadow,
    /// The Dual mage's light: a flash that lights everything round it.
    Light,
    /// The Dual mage's dark: an eye that drinks the light round it.
    Dark,
}

impl Magic {
    pub const ALL: [Magic; 8] = [
        Magic::None,
        Magic::Stone,
        Magic::Air,
        Magic::Fire,
        Magic::Blood,
        Magic::Shadow,
        Magic::Light,
        Magic::Dark,
    ];
}

/// The organs together.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Organ {
    /// **C1**: how bright the lit part burns, nought (no organ) to one.
    pub glow: Fx,
    /// **C2**: a ranged spit.
    pub spit: bool,
    /// **C3**.
    pub magic: Magic,
    /// **Schools** (`docs/world/creatures/magic/design.md`): a primary school,
    /// an accent, and the look each wears. Off ([`Schools::NONE`]) it adds
    /// nothing, to the body or to the fingerprint, so the cast and the
    /// examples are what they were; with a primary on, [`Organ::magic`] is
    /// that school's kind of magic ([`School::magic`]; shape has none).
    pub schools: Schools,
}

impl Organ {
    /// The cast: no organ.
    pub const NONE: Organ = Organ {
        glow: Fx::ZERO,
        spit: false,
        magic: Magic::None,
        schools: Schools::NONE,
    };

    /// The primary school: the genes' own if they are set, else the school of
    /// the kind of magic (an example's, with no look to wear).
    pub const fn primary(&self) -> School {
        match self.schools.primary {
            School::None => School::of(self.magic),
            s => s,
        }
    }

    /// The accent school, if there is one.
    pub const fn accent(&self) -> School {
        self.schools.accent
    }

    /// Whether this school is the creature's primary or its accent.
    pub fn has_school(&self, s: School) -> bool {
        s != School::None && (self.primary() == s || self.accent() == s)
    }

    /// Whether it has a lit part.
    pub fn glows(&self) -> bool {
        self.glow > Fx::ZERO
    }
}

/// The dimmest a glow burns, once it is a glow at all.
pub const GLOW_LEAST: Fx = fx(1, 10);

/// What a kind of magic is, as a creature: the part that shows it, the doc
/// line it follows, and what of it is not real yet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Expression {
    pub magic: Magic,
    /// The organ's part, named so a striker can name it by prefix.
    pub organ: &'static str,
    /// What the creature does, in a line.
    pub does: &'static str,
    /// The class doc line it follows: file, then the words.
    pub rule: &'static str,
    /// **What is stubbed**: empty if the whole expression is simulated, else
    /// what would need a system the world does not have.
    pub stub: &'static str,
}

/// The one expression each kind has.
pub const fn expression(magic: Magic) -> Option<Expression> {
    let (organ, does, rule, stub) = match magic {
        Magic::None => return None,
        Magic::Stone => (
            "gland.stone",
            "the floor ahead churns through the windup, then a slab comes up there and hits what stands on it",
            "elementalist-v2.md, Quake: \"shakes through a slow, visible wind-up ... Then it erupts ... and leaves a stone at its centre\"",
            "the stone left standing: the world has no structure a creature raises (Cue::Slab says where it would be)",
        ),
        Magic::Air => (
            "gland.air",
            "a gust round the body, wide, with no more than a rap in it",
            "elementalist-v2.md, inputs: \"Gale -- more knockback; pushes stones\"",
            "the push: a hit here carries no knockback (Cue::Gust says how far it would shove)",
        ),
        Magic::Fire => (
            "gland.fire",
            "cinders thrown along the floor, a short spray",
            "elementalist-v2.md, inputs: \"M -- Cinder spray\"; mechanic: \"Fire on a stone lights it\"",
            "the burning: nothing here takes fire (Cue::Cinders marks where it would)",
        ),
        Magic::Blood => (
            "gland.blood",
            "a spray that spills the other, and the creature takes some of it back",
            "blood-mage.md, mechanic: \"Every cast is a cut ... every hit spills the other fighter onto the floor\"; \"the only heal in the class\"",
            "the pool and the healing: the world owns health, so only the share is named (tuning::breed_blood_heal)",
        ),
        Magic::Shadow => (
            "gland.shadow",
            "it clouds its outline and is a few metres on, in a straight line, short of a solid",
            "shadow-reaver-v2.md, identity: \"Then she crosses the gap in one invulnerable line, arrives at the shadow\"",
            "the invulnerable frames: nothing here makes a body untouchable (Cue::Veil says it is veiled)",
        ),
        Magic::Light => (
            "gland.light",
            "a flash of light-scale: it lights the place round it, and blinds eyes made for the dark",
            "dual-mage-v2.md, mechanic: \"Dark and Light, each from empty to full\" -- the light being",
            "",
        ),
        Magic::Dark => (
            "gland.dark",
            "an eye that drinks the light round it, dimming the place",
            "dual-mage-v2.md, mechanic: \"Dark and Light\" -- the dark being; the dark auto \"raises Dark\"",
            "",
        ),
    };
    Some(Expression {
        magic,
        organ,
        does,
        rule,
        stub,
    })
}

/// **Which part glows and how bright**: what the renderer draws.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GlowCue {
    /// The lit part's name on the body.
    pub part: &'static str,
    /// How bright it burns now, nought to one.
    pub level: Fx,
}

/// A source of light (or of the dark's drinking of it) in a place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lamp {
    pub at: V3,
    /// How bright at its middle, nought to one.
    pub level: Fx,
    /// How far it reaches, metres.
    pub radius: Fx,
    /// It takes light away rather than giving it.
    pub drinks: bool,
}

impl Lamp {
    /// How much of the light it gives (or takes) at a point on the floor:
    /// all of its level at its middle, none at its edge.
    pub fn at_point(&self, x: Fx, z: Fx) -> Fx {
        let d = crate::math::wide_flat_dist(self.at, V3::new(x, self.at.y, z));
        if self.radius <= Fx::ZERO || d >= self.radius {
            return Fx::ZERO;
        }
        self.level.mul(Fx::ONE.sub(d.div(self.radius)))
    }
}

/// **A place with creatures' lights in it** (C1): the place, and the lamps
/// that lie on it. Its light is the place's, brightened by every glow and
/// dimmed by every drinking eye; everything else is the place's own.
pub struct Lit<'a> {
    pub place: &'a dyn super::place::Place,
    pub lamps: &'a [Lamp],
}

impl super::place::Place for Lit<'_> {
    fn floor(&self, at: V3) -> Fx {
        self.place.floor(at)
    }
    fn water(&self, at: V3) -> Option<Fx> {
        self.place.water(at)
    }
    fn roof(&self, at: V3) -> Option<Fx> {
        self.place.roof(at)
    }
    fn upper(&self, x: Fx, z: Fx) -> Option<V3> {
        self.place.upper(x, z)
    }
    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx {
        self.place.wall(at, normal, height)
    }
    fn hems(&self, at: V3, reach: Fx, over: Fx, under: Fx, out: &mut [crate::arena::Hem]) -> usize {
        self.place.hems(at, reach, over, under, out)
    }
    fn clear(&self, from: V3, to: V3) -> bool {
        self.place.clear(from, to)
    }
    fn room(&self, from: V3, dir: V3, reach: Fx) -> Fx {
        self.place.room(from, dir, reach)
    }
    fn out_of(&self, body: &[super::girth::Disc]) -> super::girth::Out {
        self.place.out_of(body)
    }
    fn touches(&self, body: &[super::girth::Disc]) -> bool {
        self.place.touches(body)
    }
    fn unmoving(&self, at: V3, reach: Fx) -> Option<super::place::Ground> {
        self.place.unmoving(at, reach)
    }
    fn light(&self, at: V3) -> Fx {
        let (x, z) = (at.x, at.z);
        let mut light = self.place.light(at);
        for l in self.lamps.iter().filter(|l| !l.drinks) {
            light = light.max(l.at_point(x, z));
        }
        for l in self.lamps.iter().filter(|l| l.drinks) {
            light = light.sub(light.mul(l.at_point(x, z)));
        }
        light.clamp(Fx::ZERO, Fx::ONE)
    }
}

/// What a magic cast shows while it plays: the cue the renderer and the
/// world read. Where, how wide, and how far in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CastCue {
    pub magic: Magic,
    /// Where it is, in the world: the churning floor, the cloud.
    pub at: V3,
    pub radius: Fx,
    /// In its windup (the tell), or in the strike.
    pub striking: bool,
}

/// How much of what a blood spray dealt heals the one who threw it
/// (generator C3). The world owns health, so this only names the share.
pub fn blood_heal(dealt: i32) -> i32 {
    Fx::from_int(dealt)
        .mul(crate::tuning::breed_blood_heal())
        .to_int()
}

// ---------------------------------------------------------------------------
// Schools (`docs/world/creatures/magic/design.md`)
// ---------------------------------------------------------------------------

/// **A school of magic**: the eight the design cuts the classes into, and
/// none. Seven are the classes' own; shape is an animal's reading of the
/// Champion's one shifting weapon (a part that reforms mid-strike).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum School {
    None,
    Stone,
    Fire,
    Air,
    Light,
    Dark,
    Blood,
    Shadow,
    Shape,
}

impl School {
    pub const COUNT: usize = 9;
    pub const ALL: [School; School::COUNT] = [
        School::None,
        School::Stone,
        School::Fire,
        School::Air,
        School::Light,
        School::Dark,
        School::Blood,
        School::Shadow,
        School::Shape,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    /// The kind of magic the creature conjures with when this is its
    /// primary: the class's own. Shape has no class rule for a whole body, so
    /// it conjures nothing (this round gives it a look and no attack).
    pub const fn magic(self) -> Magic {
        match self {
            School::None | School::Shape => Magic::None,
            School::Stone => Magic::Stone,
            School::Fire => Magic::Fire,
            School::Air => Magic::Air,
            School::Light => Magic::Light,
            School::Dark => Magic::Dark,
            School::Blood => Magic::Blood,
            School::Shadow => Magic::Shadow,
        }
    }

    /// The school a kind of magic belongs to.
    pub const fn of(m: Magic) -> School {
        match m {
            Magic::None => School::None,
            Magic::Stone => School::Stone,
            Magic::Air => School::Air,
            Magic::Fire => School::Fire,
            Magic::Blood => School::Blood,
            Magic::Shadow => School::Shadow,
            Magic::Light => School::Light,
            Magic::Dark => School::Dark,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            School::None => "none",
            School::Stone => "stone",
            School::Fire => "fire",
            School::Air => "air",
            School::Light => "light",
            School::Dark => "dark",
            School::Blood => "blood",
            School::Shadow => "shadow",
            School::Shape => "shape",
        }
    }

    /// The school's looks, in the order of the design's section 2 (a look's
    /// index in a genome is its place in this list).
    pub const fn looks(self) -> &'static [Look] {
        match self {
            School::None => &[],
            School::Stone => &STONE,
            School::Fire => &FIRE,
            School::Air => &AIR,
            School::Light => &LIGHT,
            School::Dark => &DARK,
            School::Blood => &BLOOD,
            School::Shadow => &SHADOW,
            School::Shape => &SHAPE,
        }
    }

    /// The school's "chosen by" order: a look and what the body must have for
    /// it to be the one preferred.
    pub const fn order(self) -> &'static [(u8, Prefer)] {
        match self {
            School::None => &[],
            School::Stone => &STONE_ORDER,
            School::Fire => &FIRE_ORDER,
            School::Air => &AIR_ORDER,
            School::Light => &LIGHT_ORDER,
            School::Dark => &DARK_ORDER,
            School::Blood => &BLOOD_ORDER,
            School::Shadow => &SHADOW_ORDER,
            School::Shape => &SHAPE_ORDER,
        }
    }
}

/// **The schools of a creature**: one primary and at most one accent, and the
/// index of the look each wears (into [`School::looks`]). A creature with a
/// primary has two looks of it and one of the accent, at most three parts
/// ([`indicators`]). Off, it is [`Schools::NONE`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Schools {
    pub primary: School,
    pub accent: School,
    /// A look for each school; only the primary's and the accent's mean
    /// anything and every other is nought, so two equal creatures are equal.
    pub look: [u8; School::COUNT],
    /// **The primary's second look**: [`SECOND_DERIVED`] is the old rule (the
    /// first look the body has room for outside the regions already taken,
    /// [`choose_look`]); [`SECOND_NONE`] is no second look; any other is the
    /// look the search chose, so that a school's second part is spread
    /// across its looks too (design section 12) and not always the ridge.
    pub second: u8,
}

/// A body's second look is the one the rule finds ([`Schools::second`]).
pub const SECOND_DERIVED: u8 = 0xFF;
/// A body wears no second look.
pub const SECOND_NONE: u8 = 0xFE;
/// The most looks any school has: a look's index fits in this many.
pub const MAX_LOOKS: usize = 5;

impl Schools {
    pub const NONE: Schools = Schools {
        primary: School::None,
        accent: School::None,
        look: [0; School::COUNT],
        second: SECOND_DERIVED,
    };

    /// A primary and an accent, each with its look.
    pub const fn new(
        primary: School,
        accent: School,
        primary_look: u8,
        accent_look: u8,
    ) -> Schools {
        let mut look = [0; School::COUNT];
        look[primary as usize] = primary_look;
        if !matches!(accent, School::None) {
            look[accent as usize] = accent_look;
        }
        if matches!(primary, School::None) {
            return Schools::NONE;
        }
        Schools {
            primary,
            accent,
            look,
            second: SECOND_DERIVED,
        }
    }

    /// The same, with the primary's second look given ([`Schools::second`]).
    pub const fn with_second(mut self, second: u8) -> Schools {
        if !matches!(self.primary, School::None) {
            self.second = second;
        }
        self
    }

    /// The look a school wears here.
    pub fn look_of(&self, s: School) -> u8 {
        self.look[s.index()]
    }
}

/// A part of the body a school shows in. **One school to a region.**
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Region {
    Head,
    Throat,
    Back,
    Limbs,
    Tail,
}

impl Region {
    pub const fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// A set of regions.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Regions(pub u8);

impl Regions {
    pub const NONE: Regions = Regions(0);

    pub const fn with(self, r: Region) -> Regions {
        Regions(self.0 | r.bit())
    }

    pub const fn has(self, r: Region) -> bool {
        self.0 & r.bit() != 0
    }
}

/// **What a body has room for**, read off its genes: the one thing a look is
/// chosen from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Parts {
    pub tail: bool,
    /// A tail that ends in a club.
    pub club: bool,
    pub blade: bool,
    /// A pair that walks and is swung too, or a weapon that does not walk
    /// (not a wing).
    pub strike: bool,
    /// A pair that carries the body.
    pub walk: bool,
    /// Limbs that dig: spades, or a body that goes under on legs.
    pub dig: bool,
    pub fins: bool,
    pub wings: bool,
    /// Armour plates or a shell.
    pub plates: bool,
    /// A head out in front on a neck.
    pub forward: bool,
    /// Room above the head: a raised head or a long neck.
    pub neck: bool,
    pub horns: bool,
    pub crest: bool,
    pub frill: bool,
    pub feelers: bool,
    pub eyes: bool,
    /// A torso long enough to carry a row of something along its flank.
    pub long: bool,
    pub water: bool,
}

impl Parts {
    pub fn of(g: &super::Genome) -> Parts {
        use super::{Build, Crown, Eyes, HeadKind, Hide, Medium, Role, Stance, Tail, TailTip, Tip};
        // A chain of leg-bearing segments has a body of its own: its limbs
        // are not stations, and it has no tail, neck or plates.
        let trunk = g.form.trunk > 0;
        let pairs = || g.limbs.iter().flatten().filter(move |_| !trunk);
        let tail = g.segments.tail != Tail::None && !trunk;
        Parts {
            tail,
            club: tail && g.minors.tail_tip == TailTip::Club,
            blade: tail && g.minors.tail_tip == TailTip::Blade,
            strike: pairs().any(|p| matches!(p.role, Role::Both | Role::Strike)),
            walk: pairs().any(|p| matches!(p.role, Role::Walk | Role::Both)),
            dig: pairs().any(|p| p.build == Build::Spade && p.role.grounded())
                || (g.form.burrow == super::Burrow::Always && pairs().any(|p| p.role.grounded())),
            fins: pairs().any(|p| p.tip == Tip::Fin),
            wings: !trunk && g.has_wings(),
            plates: !trunk && matches!(g.minors.hide, Hide::Plates | Hide::Shell),
            forward: !trunk && g.head == HeadKind::Forward,
            neck: !trunk && (g.form.neck > 0 || g.head == HeadKind::Raised),
            horns: !trunk && g.minors.crown == Crown::Horns,
            crest: !trunk && g.minors.crown == Crown::Crest,
            frill: !trunk && g.minors.crown == Crown::Frill,
            feelers: !trunk && g.minors.crown == Crown::Feelers,
            eyes: matches!(g.mind.senses.eyes, Eyes::Poor | Eyes::Sharp),
            long: trunk || g.stance == Stance::Limbless || g.segments.thorax || g.segments.abdomen,
            water: g.form.medium != Medium::Land,
        }
    }

    /// Any crown at all.
    pub fn crown(&self) -> bool {
        self.horns || self.crest || self.frill
    }
}

/// What the body must have for a look to be the preferred one.
pub type Prefer = fn(&Parts) -> bool;

/// **Where a look's part goes**: an existing part of the body, which the
/// indicator is cut from (see `build::organs`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    /// A swung or striking limb's lower part.
    StrikeLimb,
    /// A walking limb's lower part.
    WalkLimb,
    /// The foot of a digging pair, or of any pair on the ground.
    DigFoot,
    /// A wing.
    Wing,
    /// The last of the tail.
    Tail,
    /// The head, and under it the jaw.
    Head,
    Jaw,
    /// What grows out of the top of the head, or the head without one.
    Crown,
    /// A fin's foot, else the crown.
    CrownOrFin,
    /// The torso at its middle, and at the shoulders.
    Back,
    Shoulders,
}

/// How an indicator is cut from its target, in eighths of the target's own
/// half-extents along its axes (along, across, up): the size is
/// `scale / 8` of it, and the centre moves `shift / 8` of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Style {
    pub scale: [i8; 3],
    pub shift: [i8; 3],
}

const fn cut(scale: [i8; 3], shift: [i8; 3]) -> Style {
    Style { scale, shift }
}

/// **One look**: a part that shows a school, with the region it is in, what
/// the body must have to wear it, and where it is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// The part's name on the body: `look.<school>.<look>`.
    pub name: &'static str,
    pub region: Region,
    pub holds: Prefer,
    pub target: Target,
    pub style: Style,
}

const fn look(
    name: &'static str,
    region: Region,
    holds: Prefer,
    target: Target,
    style: Style,
) -> Look {
    Look {
        name,
        region,
        holds,
        target,
        style,
    }
}

// The looks, in the design's order (section 2). A look's `holds` is what the
// body must have to wear it at all; the `ORDER` of each school is what makes
// it the one chosen.

const STONE: [Look; 5] = [
    look(
        "look.stone.crusted_forelimb",
        Region::Limbs,
        |p| p.strike,
        Target::StrikeLimb,
        cut([9, 14, 14], [0, 0, 0]),
    ),
    look(
        "look.stone.tail_club",
        Region::Tail,
        |p| p.tail,
        Target::Tail,
        cut([8, 16, 14], [4, 0, 6]),
    ),
    look(
        "look.stone.dorsal_ridge",
        Region::Back,
        |_| true,
        Target::Back,
        cut([10, 4, 9], [0, 0, 17]),
    ),
    look(
        "look.stone.burrowing_spades",
        Region::Limbs,
        |p| p.dig,
        Target::DigFoot,
        cut([12, 15, 12], [2, 0, 4]),
    ),
    look(
        "look.stone.shoulder_plates",
        Region::Back,
        |p| p.plates,
        Target::Shoulders,
        cut([6, 10, 6], [0, 0, 14]),
    ),
];
const STONE_ORDER: [(u8, Prefer); 5] = [
    (1, |p| p.club),
    (3, |p| p.dig),
    (0, |p| p.strike),
    (2, |_| true),
    (4, |p| p.plates),
];

const FIRE: [Look; 5] = [
    look(
        "look.fire.throat_sac",
        Region::Throat,
        |p| p.forward,
        Target::Head,
        cut([7, 8, 8], [0, 0, -9]),
    ),
    look(
        "look.fire.flank_vents",
        Region::Back,
        |p| p.long || p.walk,
        Target::Back,
        cut([8, 10, 4], [0, 0, 2]),
    ),
    look(
        "look.fire.shimmer_horns",
        Region::Head,
        |p| p.crown(),
        Target::Crown,
        cut([9, 9, 12], [1, 0, 4]),
    ),
    look(
        "look.fire.cinder_tail",
        Region::Tail,
        |p| p.tail,
        Target::Tail,
        cut([10, 10, 12], [4, 0, 4]),
    ),
    look(
        "look.fire.gill_slits",
        Region::Head,
        |_| true,
        Target::Head,
        cut([4, 10, 7], [-5, 0, 0]),
    ),
];
const FIRE_ORDER: [(u8, Prefer); 5] = [
    (0, |p| p.forward),
    (3, |p| p.tail),
    (2, |p| p.crown()),
    (1, |p| p.long),
    (4, |_| true),
];

const AIR: [Look; 4] = [
    look(
        "look.air.wing_fans",
        Region::Limbs,
        |p| p.wings,
        Target::Wing,
        cut([10, 12, 12], [0, 0, 0]),
    ),
    look(
        "look.air.bellows_throat",
        Region::Throat,
        |p| p.forward,
        Target::Head,
        cut([7, 8, 8], [0, 0, -8]),
    ),
    look(
        "look.air.vane_tail",
        Region::Tail,
        |p| p.tail,
        Target::Tail,
        cut([10, 8, 16], [3, 0, 8]),
    ),
    look(
        "look.air.lifting_frill",
        Region::Head,
        |p| p.frill || p.crest,
        Target::Crown,
        cut([8, 9, 12], [0, 0, 4]),
    ),
];
const AIR_ORDER: [(u8, Prefer); 4] = [
    (0, |p| p.wings),
    (2, |p| p.tail),
    (3, |p| p.frill || p.crest),
    (1, |p| p.forward),
];

const LIGHT: [Look; 5] = [
    look(
        "look.light.halo",
        Region::Head,
        |p| p.neck || p.crest,
        Target::Head,
        cut([10, 10, 2], [0, 0, 17]),
    ),
    look(
        "look.light.lure_stalk",
        Region::Head,
        |p| p.forward,
        Target::Head,
        cut([3, 2, 10], [4, 0, 16]),
    ),
    look(
        "look.light.lantern_sacs",
        Region::Back,
        |_| true,
        Target::Back,
        cut([8, 10, 5], [0, 0, -3]),
    ),
    look(
        "look.light.crystal_crest",
        Region::Head,
        |p| p.crown(),
        Target::Crown,
        cut([8, 8, 14], [0, 0, 6]),
    ),
    look(
        "look.light.facet_plates",
        Region::Back,
        |p| p.plates,
        Target::Back,
        cut([10, 10, 5], [0, 0, 12]),
    ),
];
const LIGHT_ORDER: [(u8, Prefer); 5] = [
    (0, |p| p.neck || p.crest),
    (1, |p| p.forward),
    (3, |p| p.crown()),
    (4, |p| p.plates),
    (2, |_| true),
];

const DARK: [Look; 4] = [
    look(
        "look.dark.void_plates",
        Region::Back,
        |p| p.plates,
        Target::Back,
        cut([10, 10, 5], [0, 0, 11]),
    ),
    look(
        "look.dark.ink_sac_and_fins",
        Region::Tail,
        |p| p.fins || p.water,
        Target::Tail,
        cut([9, 12, 12], [-4, 0, -4]),
    ),
    look(
        "look.dark.hollow_head",
        Region::Head,
        |_| true,
        Target::Head,
        cut([8, 10, 8], [3, 0, 0]),
    ),
    look(
        "look.dark.tendril_feelers",
        Region::Head,
        |p| p.feelers,
        Target::Head,
        cut([16, 3, 3], [16, 0, 6]),
    ),
];
const DARK_ORDER: [(u8, Prefer); 4] = [
    (0, |p| p.plates),
    (1, |p| (p.fins || p.water) && p.tail),
    (3, |p| p.feelers),
    (2, |_| true),
];

const BLOOD: [Look; 5] = [
    look(
        "look.blood.weeping_seams",
        Region::Back,
        |_| true,
        Target::Back,
        cut([10, 10, 4], [0, 0, 5]),
    ),
    look(
        "look.blood.throat_pouch",
        Region::Throat,
        |p| p.forward,
        Target::Head,
        cut([6, 7, 7], [0, 0, -9]),
    ),
    look(
        "look.blood.veined_fins",
        Region::Head,
        |p| p.frill || p.fins,
        Target::CrownOrFin,
        cut([9, 10, 10], [0, 0, 2]),
    ),
    look(
        "look.blood.blood_groove_tail",
        Region::Tail,
        |p| p.tail,
        Target::Tail,
        cut([9, 5, 5], [0, 0, 3]),
    ),
    look(
        "look.blood.eye_sinuses",
        Region::Head,
        |p| p.eyes,
        Target::Head,
        cut([5, 10, 6], [4, 0, 3]),
    ),
];
const BLOOD_ORDER: [(u8, Prefer); 5] = [
    (3, |p| p.blade),
    (1, |p| p.forward),
    (2, |p| p.frill || p.fins),
    (4, |p| p.eyes),
    (0, |_| true),
];

const SHADOW: [Look; 4] = [
    look(
        "look.shadow.lagging_limbs",
        Region::Limbs,
        |p| p.walk,
        Target::WalkLimb,
        cut([9, 9, 9], [-3, 0, 0]),
    ),
    look(
        "look.shadow.ghost_flank",
        Region::Back,
        |_| true,
        Target::Back,
        cut([10, 10, 9], [-4, 0, 0]),
    ),
    look(
        "look.shadow.shadow_tail",
        Region::Tail,
        |p| p.tail,
        Target::Tail,
        cut([10, 8, 8], [-5, 0, -2]),
    ),
    look(
        "look.shadow.smoke_frills",
        Region::Head,
        |p| p.frill || p.crest,
        Target::Crown,
        cut([10, 9, 10], [-4, 0, 2]),
    ),
];
const SHADOW_ORDER: [(u8, Prefer); 4] = [
    (2, |p| p.tail),
    (0, |p| p.walk),
    (3, |p| p.frill || p.crest),
    (1, |_| true),
];

const SHAPE: [Look; 4] = [
    look(
        "look.shape.gold_forelimbs",
        Region::Limbs,
        |p| p.strike,
        Target::StrikeLimb,
        cut([11, 11, 11], [0, 0, 0]),
    ),
    look(
        "look.shape.gold_tail",
        Region::Tail,
        |p| p.tail,
        Target::Tail,
        cut([11, 10, 10], [2, 0, 2]),
    ),
    look(
        "look.shape.liquid_crest",
        Region::Head,
        |p| p.crown(),
        Target::Crown,
        cut([9, 9, 14], [0, 0, 6]),
    ),
    look(
        "look.shape.gold_veins",
        Region::Back,
        |_| true,
        Target::Back,
        cut([10, 10, 4], [0, 0, 4]),
    ),
];
const SHAPE_ORDER: [(u8, Prefer); 4] = [
    (0, |p| p.strike),
    (1, |p| p.tail),
    (2, |p| p.crown()),
    (3, |_| true),
];

/// **How likely the second choice is** (design section 3, step 3): two
/// animals of one school and one body plan can still differ.
pub const SECOND_CHOICE: Fx = fx(1, 4);

/// **The look of a school on a body: the one rule.** The looks are tried in
/// the school's order ([`School::order`]); the first the body has room for
/// wins -- or, `second`, the next one -- and a look in a region in `avoid`
/// is never chosen. `None` if the body has room for no look of this school
/// outside those regions: the school is not for this body.
pub fn choose_look(school: School, parts: &Parts, avoid: Regions, second: bool) -> Option<u8> {
    let looks = school.looks();
    let mut first = None;
    for (i, prefer) in school.order() {
        let l = &looks[*i as usize];
        if avoid.has(l.region) || !prefer(parts) || !(l.holds)(parts) {
            continue;
        }
        match first {
            None => first = Some(*i),
            Some(_) => return if second { Some(*i) } else { first },
        }
        if !second {
            return first;
        }
    }
    first
}

/// [`choose_look`] with the second choice drawn from the die at
/// [`SECOND_CHOICE`].
pub fn pick_look(
    school: School,
    parts: &Parts,
    avoid: Regions,
    rng: &mut super::Rng,
) -> Option<u8> {
    choose_look(school, parts, avoid, rng.chance(SECOND_CHOICE))
}

/// Whether this look of this school is one the body can wear.
pub fn look_fits(school: School, look: u8, parts: &Parts) -> bool {
    school
        .looks()
        .get(look as usize)
        .is_some_and(|l| (l.holds)(parts))
}

/// One indicator the body wears: a school and the look of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Indicator {
    pub school: School,
    pub look: u8,
}

impl Indicator {
    pub fn look(&self) -> &'static Look {
        &self.school.looks()[self.look as usize]
    }
}

/// The most indicator parts a body wears: two of the primary, one of the
/// accent.
pub const MAX_INDICATORS: usize = 3;

/// **What a body wears to show its schools** (design section 4): the
/// primary's look, the accent's if it is in a region the primary's is not,
/// and a second look of the primary's in a region neither has. At most
/// [`MAX_INDICATORS`]; none with no primary.
pub fn indicators(s: &Schools, parts: &Parts) -> [Option<Indicator>; MAX_INDICATORS] {
    let mut out = [None; MAX_INDICATORS];
    if s.primary == School::None || !look_fits(s.primary, s.look_of(s.primary), parts) {
        return out;
    }
    let first = Indicator {
        school: s.primary,
        look: s.look_of(s.primary),
    };
    let mut used = Regions::NONE.with(first.look().region);
    out[0] = Some(first);
    if s.accent != School::None && look_fits(s.accent, s.look_of(s.accent), parts) {
        let a = Indicator {
            school: s.accent,
            look: s.look_of(s.accent),
        };
        if !used.has(a.look().region) {
            used = used.with(a.look().region);
            out[1] = Some(a);
        }
    }
    let second = match s.second {
        SECOND_NONE => None,
        l if (l as usize) < s.primary.looks().len()
            && !used.has(s.primary.looks()[l as usize].region)
            && look_fits(s.primary, l, parts) =>
        {
            Some(l)
        }
        _ => choose_look(s.primary, parts, used, false),
    };
    if let Some(l) = second {
        out[2] = Some(Indicator {
            school: s.primary,
            look: l,
        });
    }
    out
}

/// How many indicators a body wears.
pub fn indicator_count(s: &Schools, parts: &Parts) -> usize {
    indicators(s, parts).iter().flatten().count()
}

// ---------------------------------------------------------------------------
// The spread (design section 12)
// ---------------------------------------------------------------------------

/// **Every look a body of this school has room for**, outside the regions in
/// `avoid`, as a bit for each look's index: exactly the looks [`choose_look`]
/// chooses among (a look in the school's order whose preference and whose
/// holding the body meets).
pub fn candidates(school: School, parts: &Parts, avoid: Regions) -> u8 {
    let looks = school.looks();
    let mut bits = 0;
    for (i, prefer) in school.order() {
        let l = &looks[*i as usize];
        if !avoid.has(l.region) && prefer(parts) && (l.holds)(parts) {
            bits |= 1 << *i;
        }
    }
    bits
}

/// **The least-worn look the body has room for**, with the second choice
/// at [`SECOND_CHOICE`] as in [`pick_look`]: of the looks in `candidates`
/// the one `worn` counts fewest (the school's own order breaks a tie), or,
/// on the die, the next. `None` if the body has room for no look outside
/// `avoid`.
pub fn pick_spread(
    school: School,
    parts: &Parts,
    avoid: Regions,
    worn: &dyn Fn(u8) -> u32,
    rng: &mut super::Rng,
) -> Option<u8> {
    let bits = candidates(school, parts, avoid);
    let mut ranked: [(u32, usize, u8); MAX_LOOKS] = [(0, 0, 0); MAX_LOOKS];
    let mut n = 0;
    for (at, (i, _)) in school.order().iter().enumerate() {
        if bits & (1 << *i) != 0 {
            ranked[n] = (worn(*i), at, *i);
            n += 1;
        }
    }
    let second = rng.chance(SECOND_CHOICE);
    if n == 0 {
        return None;
    }
    ranked[..n].sort();
    Some(ranked[if second && n > 1 { 1 } else { 0 }].2)
}

/// The most kinds of one school a look may be worn by, of `n` kinds that wear
/// the school: `share` of them, rounded up, and at least one.
pub fn look_cap(n: usize, share: Fx) -> usize {
    let raw = Fx::from_int(n as i32).mul(share).raw() as i64;
    (((raw + 0xffff) >> 16) as usize).max(1)
}

/// One look a body wears: the school, the look's index, and whether it is the
/// look the genes chose (the primary's or the accent's) and not the primary's
/// second part.
pub type Worn = (School, u8, bool);

/// **What a body wears**, as the spread counts it.
pub fn worn_by(s: &Schools, parts: &Parts) -> [Option<Worn>; MAX_INDICATORS] {
    let mut out = [None; MAX_INDICATORS];
    for (i, ind) in indicators(s, parts).iter().enumerate() {
        if let Some(ind) = ind {
            out[i] = Some((
                ind.school,
                ind.look,
                ind.look == s.look_of(ind.school) && i < 2,
            ));
        }
    }
    out
}

/// What a school's look needs of a body that has not got it: the part it
/// grows (design section 12).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grow {
    Strike,
    Walk,
    Club,
    Blade,
    Tail,
    Dig,
    Plates,
    Wings,
    Forward,
    Neck,
    Horns,
    FrillOrCrest,
    Feelers,
    Long,
    Eyes,
    Fins,
}

/// What each look of a school needs grown, for a body that has not got it.
/// Looks that need nothing (the ridge, the seams, the veins) are empty.
pub const fn growth(school: School, look: u8) -> &'static [Grow] {
    match (school, look) {
        (School::Stone, 0) | (School::Shape, 0) => &[Grow::Strike],
        (School::Stone, 1) => &[Grow::Club],
        (School::Stone, 3) => &[Grow::Dig],
        (School::Stone, 4) | (School::Light, 4) | (School::Dark, 0) => &[Grow::Plates],
        (School::Fire, 0) | (School::Air, 1) | (School::Light, 1) | (School::Blood, 1) => {
            &[Grow::Forward]
        }
        (School::Fire, 1) => &[Grow::Long],
        (School::Fire, 2) | (School::Light, 3) | (School::Shape, 2) => &[Grow::Horns],
        (School::Fire, 3) | (School::Air, 2) | (School::Shadow, 2) | (School::Shape, 1) => {
            &[Grow::Tail]
        }
        (School::Air, 0) => &[Grow::Wings],
        (School::Air, 3) | (School::Shadow, 3) | (School::Blood, 2) => &[Grow::FrillOrCrest],
        (School::Light, 0) => &[Grow::Neck],
        (School::Dark, 1) => &[Grow::Tail, Grow::Fins],
        (School::Dark, 3) => &[Grow::Feelers],
        (School::Blood, 3) => &[Grow::Blade],
        (School::Blood, 4) => &[Grow::Eyes],
        (School::Shadow, 0) => &[Grow::Walk],
        _ => &[],
    }
}

/// **Grow what a look needs** on a body that has not got it, the least that
/// will do: a tail where there is none (a club on its tip for stone), a
/// walking pair's build turned to spades, the hide turned to plates, a
/// crown or a head raised. `false` if the body cannot take it (a trunk or a
/// limbless body has no limbs, tail, neck or plates). The body is then
/// settled by the generator's repair and judged like any other: this only
/// moves where the search starts, never what it keeps.
pub fn grow(g: &mut super::Genome, what: Grow) -> bool {
    use super::{Build, Crown, Eyes, HeadKind, Hide, LimbPair, Role, Station, Tail, TailTip, Tip};
    if g.form.trunk > 0 {
        return false;
    }
    let ground = |g: &super::Genome| {
        Station::ALL
            .iter()
            .find(|s| g.pair(**s).is_some_and(|p| p.role.grounded()))
            .copied()
    };
    match what {
        Grow::Strike => {
            if g.limbs
                .iter()
                .flatten()
                .any(|p| matches!(p.role, Role::Both | Role::Strike))
            {
                return true;
            }
            match ground(g) {
                Some(s) => {
                    g.limbs[s.index()].as_mut().unwrap().role = Role::Both;
                    true
                }
                None => false,
            }
        }
        Grow::Walk => {
            if g.limbs.iter().flatten().any(|p| p.role.grounded()) {
                return true;
            }
            match Station::ALL
                .iter()
                .find(|s| g.pair(**s).is_some_and(|p| p.role == Role::Strike))
            {
                Some(s) => {
                    g.limbs[s.index()].as_mut().unwrap().role = Role::Both;
                    true
                }
                None => false,
            }
        }
        Grow::Club | Grow::Blade | Grow::Tail => {
            if g.segments.tail == Tail::None {
                g.segments.tail = Tail::Level;
            }
            match what {
                Grow::Club => g.minors.tail_tip = TailTip::Club,
                Grow::Blade => g.minors.tail_tip = TailTip::Blade,
                _ => {}
            }
            true
        }
        Grow::Dig => match ground(g) {
            Some(s) => {
                g.limbs[s.index()].as_mut().unwrap().build = Build::Spade;
                true
            }
            None => false,
        },
        Grow::Plates => {
            g.minors.hide = Hide::Plates;
            true
        }
        Grow::Wings => {
            if g.limbs.iter().flatten().any(|p| p.role == Role::Wing) {
                return true;
            }
            let Some(donor) = g.limbs.iter().flatten().next().copied() else {
                return false;
            };
            let Some(free) = Station::ALL.iter().find(|s| g.pair(**s).is_none()) else {
                return false;
            };
            g.limbs[free.index()] = Some(LimbPair {
                role: Role::Wing,
                build: Build::Wing,
                tip: Tip::Feather,
                length: donor.length,
                girth: donor.girth,
            });
            true
        }
        Grow::Forward => {
            g.head = HeadKind::Forward;
            true
        }
        Grow::Neck => {
            g.head = HeadKind::Raised;
            true
        }
        Grow::Horns => {
            g.minors.crown = Crown::Horns;
            true
        }
        Grow::FrillOrCrest => {
            // Whichever the body has, or a frill.
            if !matches!(g.minors.crown, Crown::Frill | Crown::Crest) {
                g.minors.crown = Crown::Frill;
            }
            true
        }
        Grow::Feelers => {
            g.minors.crown = Crown::Feelers;
            true
        }
        Grow::Long => {
            g.segments.abdomen = true;
            true
        }
        Grow::Eyes => {
            if !matches!(g.mind.senses.eyes, Eyes::Poor | Eyes::Sharp) {
                g.mind.senses.eyes = Eyes::Sharp;
            }
            true
        }
        Grow::Fins => match ground(g) {
            Some(s) => {
                g.limbs[s.index()].as_mut().unwrap().tip = Tip::Fin;
                true
            }
            None => false,
        },
    }
}
