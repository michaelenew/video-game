//! Crossbreeding: a creature as a genome, and the builder that turns one into
//! a body, a move set and a verdict on whether it is a plausible animal.
//!
//! Every creature in the bestiary is a hand-written table
//! ([`crate::species`]). This module is the other way round: a creature is a
//! **genome** -- a handful of discrete choices about the body plan and a row
//! of sliders -- and what it looks like, how it moves and what it can do are
//! *derived* from that, deterministically. Two genomes can be crossed, a
//! genome can be pushed toward another by a trophy, and a lineage drifts over
//! generations. The litmus test of the builder is that it can rebuild the
//! existing cast closely ([`archetypes`], `tests/breed.rs`).
//!
//! ## Majors, minors and sliders
//!
//! Three kinds of gene, moving at three speeds:
//!
//! - **Majors** are the body plan: the stance the torso sits in, where the
//!   head is, whether there is a thorax, an abdomen, a tail; how many limb
//!   pairs there are, where each attaches, what each is *for* (walking,
//!   striking, both, flying) and what it is built like. Majors are discrete,
//!   and they change rarely -- a trophy flips one with a small chance, a
//!   mutation with a far smaller one.
//! - **Minors** graft onto any plan: what is at the end of a limb, what the
//!   jaw is, what grows out of the crown, what the tail ends in, what the
//!   hide is. Horns fit on any head. They move more easily.
//! - **Sliders** are the magnitudes: size, mass, how upright the torso is,
//!   every limb's length and girth, speed, reaction, aggression, tempo, guard.
//!   They move every generation, by a random share toward a donor and by a
//!   normally distributed mutation. Some have more inertia than others.
//!
//! ## Cohesion: every major wants things of the rest
//!
//! A major is not just a shape; it is a **preference** about the body it is
//! part of ([`plan::Wants`]). A horizontal torso wants heavy walking limbs,
//! at least two pairs on the ground, a level head. A raptorial fore pair
//! wants an upright torso, long thin limbs, a quick tempo. After every
//! crossing the sliders are **settled** toward the weighted mean of what the
//! plan's parts want, with the torso's say the strongest, and the plan is
//! **repaired** to the nearest body that stands up (at least one walking
//! pair on the ground unless it has no limbs at all; wings only at the
//! fore; a tail tip only on a tail). That is what keeps a cross between two
//! creatures a creature rather than a pile of parts: the Ridgeback given a
//! Mantis's arms comes out with mid-long limbs, walking but used to strike,
//! on a torso tilted a little up to carry them.
//!
//! ## What is here
//!
//! | File | What |
//! | --- | --- |
//! | [`mod.rs`] | [`Genome`] and its genes, the sliders, the deterministic [`Rng`] |
//! | [`plan`] | what every major wants, the settle, the repair, the plausibility verdict |
//! | [`posture`] | how a plan stands: balance over the feet, every foot on the floor, the head carried up |
//! | [`build`] | the genome as a body (bones, parts, legs in metres) and a move set |
//! | [`climb`] | getting up a ledge and down off one: the creatures' one motion, as a drive |
//! | [`cross`] | breeding two genomes, grafting a trophy, mutation |
//! | [`rear`] | an egg incubated, a hatchling fed and grown, the rebellion, the taming |
//! | [`archetypes`] | the eleven creatures of the bestiary as genomes, and the trophies they drop |
//!
//! Nothing here touches the `World` yet. It is the builder and the evaluator
//! the rest will be made from, measured by `tests/breed.rs` and printed by
//! `cargo run -p sim --bin breedcheck`. The design is
//! `docs/design/exploration/0022_crossbreeding.md`.

pub mod actor;
pub mod archetypes;
pub mod beast;
pub mod brain;
pub mod bred;
pub mod bred_surface;
pub mod build;
pub mod climb;
pub mod cross;
pub mod drive;
pub mod ecology;
pub mod ecology_bake;
pub mod ecology_baked;
pub mod ecology_place;
pub mod first_hunt;
pub mod girth;
pub mod habitat;
pub mod herd;
pub mod homes;
pub mod locomotion;
pub mod marks;
pub mod mind;
pub mod morph;
pub mod organ;
pub mod place;
pub mod plan;
pub mod posture;
pub mod quarry;
pub mod rear;
pub mod search;
pub mod senses;
pub mod shape;
pub mod stand;
pub mod stone;
pub mod strike;
pub mod surface;
pub mod swarm;
pub mod verdict;
pub mod world;

pub use mind::{Eyes, Fear, Mind, Senses, Swarm};
pub use organ::{Magic, Organ, School, Schools};

use crate::fixed::Fx;

/// A fixed-point value from a ratio, for the tables in this module.
pub(crate) const fn fx(num: i32, den: i32) -> Fx {
    Fx::ratio(num, den)
}

// ---------------------------------------------------------------------------
// Majors
// ---------------------------------------------------------------------------

/// How the torso sits: the first and heaviest decision in a body plan.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Stance {
    /// Horizontal on walking limbs: the Ridgeback, the Pair, the Hornback;
    /// the Galewing too, level on two legs with its wings at the fore.
    Level,
    /// Torso raised toward the vertical on the hind limbs, the fore limbs
    /// free: the Mantis.
    Upright,
    /// Belly close to the floor, limbs splayed to the sides: the Mireback,
    /// the Broodmother.
    Lowslung,
    /// No limbs at all; the body is the mover: the Sandmaw.
    Limbless,
}

impl Stance {
    pub const ALL: [Stance; 4] = [
        Stance::Level,
        Stance::Upright,
        Stance::Lowslung,
        Stance::Limbless,
    ];
}

/// Where the head is carried.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum HeadKind {
    /// Out in front on a neck, level with the back.
    Forward,
    /// Up on a raised neck, above the back: the Ridgeback, the Galewing.
    Raised,
    /// Hung low, under the line of the back: the Hornback bull's, a grazer.
    Low,
    /// No neck; the front of the body is the head: the Sandmaw.
    Merged,
}

impl HeadKind {
    pub const ALL: [HeadKind; 4] = [
        HeadKind::Forward,
        HeadKind::Raised,
        HeadKind::Low,
        HeadKind::Merged,
    ];
}

/// Whether there is a tail, and how it is carried.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Tail {
    None,
    /// Carried level off the hips: the Ridgeback's.
    Level,
    /// Dropping to the floor behind.
    Drooping,
    /// Held up over the back: a scorpion's, a cat's.
    Raised,
}

impl Tail {
    pub const ALL: [Tail; 4] = [Tail::None, Tail::Level, Tail::Drooping, Tail::Raised];
}

/// The body's segments past the torso. Each is a yes or a no.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Segments {
    /// A second body segment ahead of the one the hind limbs hang from, the
    /// fore limbs on it: the Mantis's, the Broodmother's cephalothorax.
    pub thorax: bool,
    /// A heavy segment behind the hips: the Broodmother's.
    pub abdomen: bool,
    pub tail: Tail,
}

/// Where a limb pair attaches along the body. Four stations, fore to hind;
/// a body has a pair at any of them or none.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Station {
    Fore = 0,
    MidFore = 1,
    MidHind = 2,
    Hind = 3,
}

impl Station {
    pub const ALL: [Station; STATIONS] = [
        Station::Fore,
        Station::MidFore,
        Station::MidHind,
        Station::Hind,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }
}

/// How many limb pairs a body can have.
pub const STATIONS: usize = 4;

/// What a limb pair is *for*. A major: changing it changes what the animal is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Role {
    /// It carries the body and nothing else.
    Walk,
    /// It is a weapon and does not touch the floor.
    Strike,
    /// It walks, and is swung too: a cat's forelegs, a stamping foot.
    Both,
    /// It flies.
    Wing,
}

impl Role {
    pub const ALL: [Role; 4] = [Role::Walk, Role::Strike, Role::Both, Role::Wing];

    /// Does it carry weight on the floor?
    pub const fn grounded(self) -> bool {
        matches!(self, Role::Walk | Role::Both)
    }
}

/// What a limb pair is built like: the **basis** a crossed limb keeps,
/// which decides its proportions, what it prefers of the body it is on, and
/// what it can be swung as.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Build {
    /// Straight and heavy, a pillar: the Ridgeback's, the Siegeshell's.
    Column,
    /// Bent and sprung, a jumper's: the Pair's, the Veilstalker's.
    Sprung,
    /// Folded blades, held up: the Mantis's forelimbs.
    Raptorial,
    /// Thin and many-jointed, splayed: the Broodmother's.
    Spindle,
    /// Short and squat, splayed out from the side: the Mireback's.
    Stub,
    /// A wing: the Galewing's.
    Wing,
    /// Short, broad and clawed, turned out to the side: a digger's, a
    /// mole's. A body that stands on a pair of these **burrows**, as a
    /// limbless one does -- the way the trait passes to a body that keeps
    /// its legs.
    Spade,
}

impl Build {
    pub const ALL: [Build; 7] = [
        Build::Column,
        Build::Sprung,
        Build::Raptorial,
        Build::Spindle,
        Build::Stub,
        Build::Wing,
        Build::Spade,
    ];
}

/// What is at the end of a limb. A minor.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Tip {
    Pad,
    Hoof,
    Claw,
    Talon,
    /// A blade's edge: the Mantis's.
    Blade,
    /// Feathers, for a wing.
    Feather,
    /// **A fin or a paddle** (generator A3): the limb ends in a broad blade
    /// that pushes water. On land it is a flipper, and the body that has
    /// them walks badly. What makes a swimmer's limbs read as a swimmer's.
    Fin,
    /// **A sucker** (A4): the foot holds a wall or a roof by suction, as a
    /// gecko's or a tree frog's does. Any grounded pair with it clings.
    Sucker,
    /// **A hook** (A4): the foot holds by a hooked claw, as a bat's or a
    /// sloth's does. Clings the way a sucker does; a hooked foot lets go
    /// the instant it is lifted, a sucker's lingers.
    Hook,
}

impl Tip {
    pub const ALL: [Tip; 9] = [
        Tip::Pad,
        Tip::Hoof,
        Tip::Claw,
        Tip::Talon,
        Tip::Blade,
        Tip::Feather,
        Tip::Fin,
        Tip::Sucker,
        Tip::Hook,
    ];

    /// Does a foot with this tip hold to a wall or a roof?
    pub const fn clings(self) -> bool {
        matches!(self, Tip::Sucker | Tip::Hook)
    }
}

/// One pair of limbs.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct LimbPair {
    pub role: Role,
    pub build: Build,
    pub tip: Tip,
    /// Length, as a share of the body's length: `0` is a stump, `1` is as
    /// long as the body. Slider.
    pub length: Fx,
    /// Thickness, nought to one. Slider.
    pub girth: Fx,
}

// ---------------------------------------------------------------------------
// Minors
// ---------------------------------------------------------------------------

/// What the jaw is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Jaw {
    /// A grinding mouth: a grazer's.
    Grinder,
    Teeth,
    Fangs,
    Beak,
    Mandibles,
    /// A mouth big enough to swallow a body: the Sandmaw's.
    Maw,
}

impl Jaw {
    pub const ALL: [Jaw; 6] = [
        Jaw::Grinder,
        Jaw::Teeth,
        Jaw::Fangs,
        Jaw::Beak,
        Jaw::Mandibles,
        Jaw::Maw,
    ];

    /// What it eats. A grinder eats grass; teeth, fangs and a beak eat meat;
    /// mandibles and a maw eat anything.
    pub const fn diet(self) -> Diet {
        match self {
            Jaw::Grinder => Diet::Grazer,
            Jaw::Teeth | Jaw::Fangs | Jaw::Beak => Diet::Carnivore,
            Jaw::Mandibles | Jaw::Maw => Diet::Omnivore,
        }
    }
}

/// What a creature eats, from its jaw.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Diet {
    Grazer,
    Carnivore,
    Omnivore,
}

/// What grows out of the top of the head.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Crown {
    None,
    Horns,
    Crest,
    /// Eyes on stalks, or feelers: a creature that senses more than it sees.
    Feelers,
    /// **A frill** (vocabulary round): one flat plate standing behind the
    /// skull, as wide as the torso -- wide at the top in the front view.
    /// Not in [`Crown::ALL`], which the cast's lineages roll from: a frill
    /// is bred only where the forms' rate is on ([`Crown::EVERY`]).
    Frill,
}

impl Crown {
    pub const ALL: [Crown; 4] = [Crown::None, Crown::Horns, Crown::Crest, Crown::Feelers];
    /// [`Crown::ALL`] and the frill: what the generator's search draws from.
    pub const EVERY: [Crown; 5] = [
        Crown::None,
        Crown::Horns,
        Crown::Crest,
        Crown::Feelers,
        Crown::Frill,
    ];
}

/// What the tail ends in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum TailTip {
    Plain,
    Club,
    Blade,
    Sting,
}

impl TailTip {
    pub const ALL: [TailTip; 4] = [
        TailTip::Plain,
        TailTip::Club,
        TailTip::Blade,
        TailTip::Sting,
    ];
}

/// What the skin is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Hide {
    Skin,
    Fur,
    /// Armour plates, with soft places between: the Ridgeback's.
    Plates,
    /// A shell over the whole back: the Siegeshell's.
    Shell,
    Chitin,
    Feathers,
    /// A wet, soft hide: the Mireback's.
    Slick,
}

impl Hide {
    pub const ALL: [Hide; 7] = [
        Hide::Skin,
        Hide::Fur,
        Hide::Plates,
        Hide::Shell,
        Hide::Chitin,
        Hide::Feathers,
        Hide::Slick,
    ];
}

/// What is carried on the back.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Back {
    Plain,
    /// A ridge of spines along the spine.
    Ridge,
    /// Egg sacs, or a throat sac: something soft that can be torn.
    Sacs,
    /// A load carried: the Siegeshell's siege works.
    Burden,
    /// **A sail** (vocabulary round): one thin plate standing tall over the
    /// spine -- tall and narrow in the side view. Not in [`Back::ALL`], as
    /// [`Crown::Frill`] is not ([`Back::EVERY`] has it).
    Sail,
}

impl Back {
    pub const ALL: [Back; 4] = [Back::Plain, Back::Ridge, Back::Sacs, Back::Burden];
    /// [`Back::ALL`] and the sail: what the generator's search draws from.
    pub const EVERY: [Back; 5] = [
        Back::Plain,
        Back::Ridge,
        Back::Sacs,
        Back::Burden,
        Back::Sail,
    ];
}

// ---------------------------------------------------------------------------
// Forms: the ways a body is built and moves that the stations cannot say
// ---------------------------------------------------------------------------

/// The most leg-bearing segments a trunk has ([`Form::trunk`]). What the
/// bone budget allows: one bone a segment and one a leg is
/// `13 + 26 + head = 40`. With two-boned legs (a knee) it is seven.
pub const MAX_TRUNK: usize = 13;

/// The most segments a trunk has with a knee in every leg (two bones a
/// leg, five a segment, `7 * 5 + head = 36`).
pub const KNEED_TRUNK: usize = 7;

/// Whether a body goes under the ground, as a choice (generator A2, A5).
/// Today's rule -- a limbless body burrows, and a legged one that stands on
/// spades -- is [`Burrow::Auto`], which is every creature in the cast.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Burrow {
    /// Whatever the plan implies: limbless or spades.
    Auto,
    /// Never: a limbless body keeps to the surface and undulates over it, a
    /// snake's way (A2); a body on spades only digs claws in.
    Never,
    /// It goes under whatever it stands on: it travels beneath the floor,
    /// the ground swelling over it, and surfaces to bite (A5).
    Always,
}

impl Burrow {
    pub const ALL: [Burrow; 3] = [Burrow::Auto, Burrow::Never, Burrow::Always];
}

/// What a body lives in (generator A3).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Medium {
    /// On the ground. Water is a place it wades or avoids.
    Land,
    /// In water and out of it: an otter's, a crocodile's.
    Both,
    /// **In water only**: it holds a depth, and a place with no water under
    /// it is a place it never goes ([`place::Place`]).
    Water,
}

impl Medium {
    pub const ALL: [Medium; 3] = [Medium::Land, Medium::Both, Medium::Water];
}

/// The genes that say a body is built or moves in a way the four stations
/// and the minors cannot (generator round 1, Pass A,
/// `docs/world/creatures/generator/cut-round-1.md`). Every one is free to
/// combine with every other gene; [`plan::repair`] settles the ones that
/// cannot stand together. [`Form::NONE`] is the cast: all of them off.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Form {
    /// **A1, the many-legged trunk.** Leg-bearing segments in a chain, one
    /// pair each, walking in a metachronal wave down the body; `0` is off.
    /// Their legs are built like the first walking pair the stations hold
    /// (the template: length, girth, tip). Up to [`MAX_TRUNK`].
    pub trunk: u8,
    /// **A2 and A5**: surface or under.
    pub burrow: Burrow,
    /// **A3**: where it lives.
    pub medium: Medium,
    /// **A6, the ball defence.** It rolls up, armoured on the outside, and
    /// rolls downhill.
    pub ball: bool,
    /// **A long neck, the head carried high** (vocabulary round): `0` is
    /// off, the head kind's own neck; `1` to [`MAX_NECK`] a neck of 0.30,
    /// 0.45 or 0.60 of the body's length, held up at 56, 68 or 79 degrees.
    /// Tall and narrow in the side view: a heron's, a giraffe's.
    pub neck: u8,
    /// **A lean** (vocabulary round): [`Lean::Off`] is the cast's, whose
    /// pitch the posture holds to a hyena's back; a lean releases the cap
    /// for this body alone.
    pub lean: Lean,
}

/// The most a long neck steps up ([`Form::neck`]).
pub const MAX_NECK: u8 = 3;

/// Which way a level body leans, when it is let to ([`Form::lean`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Lean {
    /// The cast's: the pitch slider moves the torso a hyena's back at most.
    Off,
    /// Front high: the pitch slider tips the nose up, a sixth of a turn
    /// at the most on two legs and a tenth on four.
    Up,
    /// Rear high: the pitch slider tips the nose down, a hunch.
    Down,
}

impl Lean {
    pub const ALL: [Lean; 3] = [Lean::Off, Lean::Up, Lean::Down];
}

impl Form {
    pub const NONE: Form = Form {
        trunk: 0,
        burrow: Burrow::Auto,
        medium: Medium::Land,
        ball: false,
        neck: 0,
        lean: Lean::Off,
    };
}

/// The minors together.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Minors {
    pub jaw: Jaw,
    pub crown: Crown,
    pub tail_tip: TailTip,
    pub hide: Hide,
    pub back: Back,
}

// ---------------------------------------------------------------------------
// Sliders
// ---------------------------------------------------------------------------

/// The body's magnitudes, each nought to one. What each means in metres
/// and frames is the builder's business ([`build`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Sliders {
    /// Overall size: `0` is a gnawer, `1` the Siegeshell. Heavy inertia.
    pub size: Fx,
    /// Bone density and bulk at a given size: `0` is a bird, `1` is stone.
    /// Heavy inertia. Flight needs it low.
    pub mass: Fx,
    /// How upright the torso is: `0` level, `1` vertical. Heavy inertia.
    pub pitch: Fx,
    /// Top speed for its size.
    pub speed: Fx,
    /// How quickly it reacts: `1` is instant.
    pub reaction: Fx,
    /// How readily it attacks rather than waits.
    pub aggression: Fx,
    /// Its preference for quick moves over slow heavy ones.
    pub tempo: Fx,
    /// Its tendency to guard, parry and wait for an opening.
    pub guard: Fx,
}

/// Which slider, for anything that walks them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Slider {
    Size,
    Mass,
    Pitch,
    Speed,
    Reaction,
    Aggression,
    Tempo,
    Guard,
}

impl Slider {
    pub const ALL: [Slider; 8] = [
        Slider::Size,
        Slider::Mass,
        Slider::Pitch,
        Slider::Speed,
        Slider::Reaction,
        Slider::Aggression,
        Slider::Tempo,
        Slider::Guard,
    ];

    /// How much of a push reaches it, nought to one: the heavy sliders are
    /// the ones a body cannot change without becoming another body.
    pub const fn inertia(self) -> Fx {
        match self {
            Slider::Size | Slider::Mass | Slider::Pitch => fx(1, 3),
            Slider::Speed | Slider::Reaction => fx(2, 3),
            Slider::Aggression | Slider::Tempo | Slider::Guard => fx(1, 1),
        }
    }
}

impl Sliders {
    pub fn get(&self, s: Slider) -> Fx {
        match s {
            Slider::Size => self.size,
            Slider::Mass => self.mass,
            Slider::Pitch => self.pitch,
            Slider::Speed => self.speed,
            Slider::Reaction => self.reaction,
            Slider::Aggression => self.aggression,
            Slider::Tempo => self.tempo,
            Slider::Guard => self.guard,
        }
    }

    pub fn set(&mut self, s: Slider, v: Fx) {
        let v = unit(v);
        match s {
            Slider::Size => self.size = v,
            Slider::Mass => self.mass = v,
            Slider::Pitch => self.pitch = v,
            Slider::Speed => self.speed = v,
            Slider::Reaction => self.reaction = v,
            Slider::Aggression => self.aggression = v,
            Slider::Tempo => self.tempo = v,
            Slider::Guard => self.guard = v,
        }
    }
}

/// Clamp to nought..one.
pub fn unit(v: Fx) -> Fx {
    v.clamp(Fx::ZERO, Fx::ONE)
}

// ---------------------------------------------------------------------------
// The genome
// ---------------------------------------------------------------------------

/// One creature, as the choices that make it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Genome {
    pub stance: Stance,
    pub head: HeadKind,
    pub segments: Segments,
    pub limbs: [Option<LimbPair>; STATIONS],
    pub minors: Minors,
    pub sliders: Sliders,
    /// The forms (generator Pass A): [`Form::NONE`] for the cast.
    pub form: Form,
    /// How it senses and decides (generator Pass B): [`Mind::NONE`] for
    /// the cast.
    pub mind: Mind,
    /// What it shows (generator Pass C): [`Organ::NONE`] for the cast.
    pub organ: Organ,
    /// How threatening it is built (the menace pass, `docs/world/creatures/
    /// generator/menace.md`): [`Menace::NONE`] for the cast and every baked
    /// row, which are bodies exactly as they were.
    pub menace: Menace,
}

/// **A genome prints as it did before the menace pass**: the field is left out
/// while it is [`Menace::NONE`]. Every baked body's file is held to a hash of
/// this print (`game::bredskin::hash_of`), so a new gene that is off must not
/// change what a row prints, or nine files that were never touched read as
/// "bred again since baked".
impl std::fmt::Debug for Genome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("Genome");
        s.field("stance", &self.stance)
            .field("head", &self.head)
            .field("segments", &self.segments)
            .field("limbs", &self.limbs)
            .field("minors", &self.minors)
            .field("sliders", &self.sliders)
            .field("form", &self.form)
            .field("mind", &self.mind)
            .field("organ", &self.organ);
        if self.menace != Menace::NONE {
            s.field("menace", &self.menace);
        }
        s.finish()
    }
}

/// **The menace pass**: genes that make a body read as dangerous from the
/// front of it -- a long heavy head carried low, a deep narrow trunk with
/// a hump over the shoulders, horns that rise up and forward, tusks that
/// curve out past the snout, a row of spines, a beak. Every field is a small
/// step and nought is off, so [`Menace::NONE`] builds the body the other
/// genes build, byte for byte, and hashes to nothing. The horns, tusks,
/// spines and beak are **decoration** ([`strike::decoration`]): drawn,
/// never hit.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Menace {
    /// A deep narrow trunk: `0` is the rule as it was (a low body four times
    /// as wide as it is deep); `1` to `3` narrower, and a little longer.
    pub narrow: u8,
    /// A hump: the shoulders stand `hump` quarters of the body's depth over
    /// the hips (`0` level, at most 3).
    pub hump: u8,
    /// The head carried low and heavy: down on its neck, the neck longer
    /// and thicker, the head bigger (`0` as it was, at most 3).
    pub carry: u8,
    /// A longer head, a quarter of its length a step (at most 3).
    pub long_head: u8,
    /// A jaw that shows: deeper and longer (`0` as it was, at most 3).
    pub jaw: u8,
    /// Horn pairs, at most two.
    pub horns: u8,
    /// How long a horn is, `1` to `3` (about a head's length at `2`).
    pub horn_len: u8,
    /// How steeply horns rise, `0` to `3`.
    pub horn_rise: u8,
    /// How far horns spread out, `0` to `3`.
    pub horn_out: u8,
    /// Tusk length, `0` none to `3` long.
    pub tusks: u8,
    /// How far a tusk curves up, `0` to `3`.
    pub tusk_curve: u8,
    /// Spines along the back, at most eight.
    pub spines: u8,
    /// How tall they are, `1` to `3`.
    pub spine_height: u8,
    /// A beak plate on the front of the head, `0` none to `3` long.
    pub beak: u8,
    /// **Flesh** (`build::flesh`): the body wears the taper the 24 fleshed
    /// rows do -- haunches, shoulders, a muzzle, a neck that narrows -- read off
    /// its own genes. Off for every baked row (the rows that wear it are a list,
    /// `flesh::FLESHED`); on for what the surface search breeds.
    pub flesh: bool,
}

impl Menace {
    /// Off: the cast, and every baked row.
    pub const NONE: Menace = Menace {
        narrow: 0,
        hump: 0,
        carry: 0,
        long_head: 0,
        jaw: 0,
        horns: 0,
        horn_len: 0,
        horn_rise: 0,
        horn_out: 0,
        tusks: 0,
        tusk_curve: 0,
        spines: 0,
        spine_height: 0,
        beak: 0,
        flesh: false,
    };

    /// The weapon parts it adds: horns (a pair is two), tusks, spines, a beak.
    pub const fn parts(&self) -> usize {
        self.horns as usize * 2
            + (self.tusks > 0) as usize * 2
            + self.spines as usize
            + (self.beak > 0) as usize
    }
}

impl Genome {
    pub fn pair(&self, s: Station) -> Option<&LimbPair> {
        self.limbs[s.index()].as_ref()
    }

    pub fn pairs(&self) -> impl Iterator<Item = (Station, &LimbPair)> {
        Station::ALL
            .iter()
            .filter_map(move |s| self.limbs[s.index()].as_ref().map(|p| (*s, p)))
    }

    pub fn pair_count(&self) -> usize {
        self.limbs.iter().flatten().count()
    }

    pub fn grounded_pairs(&self) -> usize {
        self.limbs
            .iter()
            .flatten()
            .filter(|p| p.role.grounded())
            .count()
    }

    pub fn has_wings(&self) -> bool {
        self.limbs.iter().flatten().any(|p| p.role == Role::Wing)
    }

    pub fn diet(&self) -> Diet {
        self.minors.jaw.diet()
    }

    /// A number that changes with any gene: for a quick "is it the same
    /// creature" and for seeding anything that is its *doing* (its brain's
    /// rolls). A body's own idle and its posture are seeded by
    /// [`Genome::body_fingerprint`], which a mind does not move: what a
    /// creature knows and decides is not what it looks like.
    pub fn fingerprint(&self) -> u64 {
        let mut h = self.frame_hasher();
        self.hash_organ(&mut h);
        self.hash_mind(&mut h);
        h.finish()
    }

    /// [`Genome::fingerprint`] of the body alone: every gene but the mind.
    pub fn body_fingerprint(&self) -> u64 {
        let mut h = self.frame_hasher();
        self.hash_organ(&mut h);
        h.finish()
    }

    /// **What a body's own stance and idle are seeded by**: every gene of
    /// its frame -- the plan, the limbs, the minors, the sliders, the forms
    /// -- and none of what is added to it. A lit part, a gland and a spit
    /// are parts and a move on a body that stands as it stood
    /// ([`Genome::body_fingerprint`] has them; this does not), so giving a
    /// creature an organ never changes how it holds itself.
    pub fn frame_fingerprint(&self) -> u64 {
        self.frame_hasher().finish()
    }

    fn frame_hasher(&self) -> Hasher {
        let mut h = Hasher::new();
        h.word(self.stance as u32);
        h.word(self.head as u32);
        h.word(self.segments.thorax as u32);
        h.word(self.segments.abdomen as u32);
        h.word(self.segments.tail as u32);
        for pair in self.limbs.iter() {
            match pair {
                None => h.word(u32::MAX),
                Some(p) => {
                    h.word(p.role as u32);
                    h.word(p.build as u32);
                    h.word(p.tip as u32);
                    h.word(p.length.raw() as u32);
                    h.word(p.girth.raw() as u32);
                }
            }
        }
        h.word(self.minors.jaw as u32);
        h.word(self.minors.crown as u32);
        h.word(self.minors.tail_tip as u32);
        h.word(self.minors.hide as u32);
        h.word(self.minors.back as u32);
        for s in Slider::ALL {
            h.word(self.sliders.get(s).raw() as u32);
        }
        // A form that is off hashes to nothing, so the cast's fingerprints
        // (which seed each body's own idle) are what they always were.
        if self.form != Form::NONE {
            h.word(self.form.trunk as u32);
            h.word(self.form.burrow as u32);
            h.word(self.form.medium as u32);
            h.word(self.form.ball as u32);
        }
        // The menace pass hashes only when on, so the cast and every baked
        // row are what they were.
        if self.menace != Menace::NONE {
            h.word(0x0c00_0020);
            for v in [
                self.menace.narrow,
                self.menace.hump,
                self.menace.carry,
                self.menace.long_head,
                self.menace.jaw,
                self.menace.horns,
                self.menace.horn_len,
                self.menace.horn_rise,
                self.menace.horn_out,
                self.menace.tusks,
                self.menace.tusk_curve,
                self.menace.spines,
                self.menace.spine_height,
                self.menace.beak,
                self.menace.flesh as u8,
            ] {
                h.word(v as u32);
            }
        }
        // The vocabulary round's two form genes hash only when on, so a row
        // that has neither is the row it was.
        if self.form.neck != 0 || self.form.lean != Lean::Off {
            h.word(0x0c00_0010);
            h.word(self.form.neck as u32);
            h.word(self.form.lean as u32);
        }
        h
    }

    fn hash_organ(&self, h: &mut Hasher) {
        // So is an organ: a lit part, a spit and a gland are a body and a
        // kit, not a decision, so they are in the body's fingerprint.
        if self.organ != Organ::NONE {
            h.word(0x0c00_0001);
            h.word(self.organ.glow.raw() as u32);
            h.word(self.organ.spit as u32);
            h.word(self.organ.magic as u32);
            // The schools hash only when on, so an organ from before them
            // is the organ it was.
            let s = &self.organ.schools;
            if *s != Schools::NONE {
                h.word(0x0c00_0020);
                h.word(s.primary as u32);
                h.word(s.accent as u32);
                h.word(s.look_of(s.primary) as u32);
                h.word(s.look_of(s.accent) as u32);
                // A second look the search chose; the derived one adds
                // nothing, so a table from before it is what it was.
                if s.second != organ::SECOND_DERIVED {
                    h.word(0x0c00_0021);
                    h.word(s.second as u32);
                }
            }
        }
    }

    fn hash_mind(&self, h: &mut Hasher) {
        // So is a mind: off, it adds nothing.
        if self.mind != Mind::NONE {
            let m = &self.mind;
            h.word(m.senses.eyes as u32);
            h.word(m.senses.dark as u32);
            h.word(m.senses.motion as u32);
            h.word(m.senses.hearing as u32);
            h.word(m.senses.vibration as u32);
            h.word(m.senses.smell as u32);
            h.word(m.ambush as u32);
            h.word(m.fear as u32);
            h.word(m.den.raw() as u32);
            h.word(m.scavenger as u32);
            h.word(m.shy as u32);
            h.word(m.swarm.count as u32);
            h.word(m.swarm.spread.raw() as u32);
            // Pass C's behaviours hash only when on, so a mind from before
            // them is the mind it was.
            if m.curious {
                h.word(0x0c00_0002);
            }
            if m.lure {
                h.word(0x0c00_0003);
            }
        }
    }
}

/// FNV-1a over words, the way the snapshot hashes.
struct Hasher(u64);

impl Hasher {
    fn new() -> Hasher {
        Hasher(0xcbf2_9ce4_8422_2325)
    }
    fn word(&mut self, v: u32) {
        for b in v.to_le_bytes() {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x100_0000_01b3);
        }
    }
    fn finish(self) -> u64 {
        self.0
    }
}

// ---------------------------------------------------------------------------
// The deterministic die
// ---------------------------------------------------------------------------

/// Splitmix64: a seed in, the same numbers out on every machine. Breeding
/// has to be reproducible -- an egg's outcome is decided by the seed the
/// world gives it and nothing else, so two peers agree on the hatchling.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Rng(pub u64);

impl Rng {
    pub const fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in nought..one.
    pub fn unit(&mut self) -> Fx {
        Fx::from_raw((self.next_u64() >> 48) as i32)
    }

    /// `true` with this probability.
    pub fn chance(&mut self, p: Fx) -> bool {
        self.unit() < p
    }

    /// One of `n`.
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.next_u64() % n as u64) as usize
    }

    /// Normally distributed about zero with this standard deviation: the
    /// sum of four uniforms, which is near enough a bell and needs no
    /// transcendental function. The sum of four has a standard deviation
    /// of `sqrt(1/3)`, so it is scaled by `sqrt(3)`.
    pub fn normal(&mut self, sigma: Fx) -> Fx {
        let sum = self
            .unit()
            .add(self.unit())
            .add(self.unit())
            .add(self.unit());
        sum.sub(Fx::from_int(2)).mul(fx(1732, 1000)).mul(sigma)
    }

    /// A share: mostly near zero, sometimes most of the way. The square of
    /// a uniform -- the proportion a crossed limb keeps of the donor.
    pub fn share(&mut self) -> Fx {
        let u = self.unit();
        u.mul(u)
    }
}
