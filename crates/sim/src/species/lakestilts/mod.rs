//! The Lakestilts: a herd of tall pale waders, adults and young, living
//! before they are fought (`docs/world/creatures/lakestilts.md`, stage 2).
//!
//! **A pack is a species** (the Hornback herd is the precedent): one species,
//! id 14, two kinds in one pack -- the adult and the young -- and the
//! **sentinel** is not a third kind but the first adult mustered, the pack's
//! leader: an adult with a job. Seven adults and three young are the near
//! herd; the far herd is drawn from the frame number and is not here.
//!
//! This is the *living* half only: the herd stands, wades a step now and then,
//! drinks with its head down in turns (the sentinel's head on an irregular
//! rhythm that cannot be pinned), keeps its young inside, and can be
//! startled. A startle is: seen by an adult with its head up within 16 m, a
//! blow on a wader, or a loud move within 10 m. It is **Alert** (every head
//! up, all turned to the startler: the first sign), then two seconds of leg
//! ripple, then it **bolts** away from whoever startled it. Its defences are a
//! first pass (the page's C6): the kick, the jab and the charge. The
//! shove-back, the lane's shove and the hunter's reading of the heads are
//! later stages.
//!
//! - **The table** (this file): kinds, the pack, the knobs, the species.
//! - **The mind** ([`mind`]): where each body stands, steps and runs, how tall
//!   its box is as its head goes down and up (the box's top *is* the head),
//!   and what a blow does to the herd's mood.
//! - **The rules** ([`rules`]): the species' frame over the world -- who is
//!   seen, who is loud, the heads' rhythm, the moods and their clocks.
//! - **The defences** ([`defence`]): an adult cornered kicks; adults near a
//!   threatened young mob, jabbing; the sentinel charges a fighter who stays
//!   near the young. And **mourning**, in the rules: a Lakestilt that dies is
//!   fled from, and then the herd comes back to stand round it, heads low.
//!
//! Its own state is the pack's memo ([`mind::word`]) and each fighter's
//! `Pack::per` word: nothing is added to the world.

mod defence;
mod mind;
pub mod rules;
mod tuned;

pub use mind::{
    Duty, Mood, at_rim, bolting, duty, head_is_down, mood, mourning_at, note_body_at, sentinel,
    startler,
};
pub use rules::alarm;

use crate::critter::{CritterKind, CritterMove, pose};
use crate::oven::KnobDecl;
use crate::pack::PackDecl;
use crate::species::{FightDecl, MoveDecl, Species, SpeciesId};

/// The kinds, by index. The sentinel is an adult: the first one mustered.
pub const ADULT: u8 = 0;
pub const YOUNG: u8 = 1;

/// The first row of the move table: **the bolt**. Nobody throws it -- no kind
/// lists it, and its damage is nought -- because a bolt is a mood and not a
/// move; it is here because the shared machinery reads a move row for any
/// critter's windup (`Critter::telegraph`) and a species with none would have
/// nothing to read. It is also what a body's `act` is when it has thrown
/// nothing for its duty yet ([`defence`]).
pub const BOLT: u8 = 0;
/// **The kick** (the page's stamp): a cornered adult lifts a leg, 42 frames,
/// and a ring round it knocks off the feet. Out of the ring, or over it.
pub const KICK: u8 = 1;
/// **The jab**: the adults that mob a threatened young. The neck coils with
/// the beak lowered at the fighter, 36 frames; the beak reaches 3.5 m.
pub const JAB: u8 = 2;
/// **The charge**: the sentinel at a fighter who stays near the young. Head
/// down and pawing, 48 frames; then it runs the line it faced.
pub const CHARGE: u8 = 3;

pub const MOVES: [MoveDecl; 4] = [
    MoveDecl::new("Bolt", pose::GALLOP),
    MoveDecl::new("Kick", pose::KICK),
    MoveDecl::new("Jab", pose::HOOK),
    MoveDecl::new("Charge", pose::PAW),
];

/// No kind lists a move: the herd's defences are thrown by its own rules
/// ([`defence`]), not chosen by a body, so they take no token and no
/// appetite.
pub const KINDS: [CritterKind; 2] = [
    CritterKind {
        name: "Adult",
        moves: &[] as &[CritterMove],
        role: 0,
        yields: false,
        mountable: false,
    },
    CritterKind {
        name: "Young",
        moves: &[] as &[CritterMove],
        role: 0,
        yields: false,
        mountable: false,
    },
];

/// Seven adults, the first of them the sentinel, and three young.
pub static PACK: PackDecl = PackDecl {
    kinds: &KINDS,
    muster: &[(ADULT, 7), (YOUNG, 3)],
    leader: Some(ADULT),
    mind: &mind::Mind,
};

/// Raw helper for the knob bounds below.
const fn fx(num: i32, den: i32) -> i32 {
    crate::fixed::Fx::ratio(num, den).raw()
}

crate::species_knobs! {
    /// The herd's own numbers: what the page's life and startle name that is
    /// not already a pack knob or a body's.
    pub enum Knob;
    SeeRadius,      "sight",    "An adult sees a fighter within",          Fixed,   0,  fx(40,1);
    FieldHalf,      "sight",    "Its field, half-angle in turns",          Fixed,   0,  fx(1,2);
    BlindFrames,    "sight",    "A flank approach is seen after",          Frames,  0,  300;
    SightEvery,     "sight",    "Sight is looked for every",               Frames,  1,  60;
    LoudRadius,     "sight",    "A loud move is heard within",             Fixed,   0,  fx(40,1);
    DropLoud,       "sight",    "A landing from more than this is loud",   Fixed,   0,  fx(20,1);
    LoudSpeed,      "sight",    "A fighter faster than this is loud",      Fixed,   0,  fx(60,1);
    RippleFrames,   "startle",  "Alert, then the legs ripple for",         Frames,  0,  600;
    AlertFrames,    "startle",  "An alarm with no startler holds",         Frames,  0,  900;
    UneasyFrames,   "startle",  "Uneasy after, for",                       Frames,  0,  3600;
    BoltRun,        "startle",  "The bolt runs this far",                  Fixed,   0,  fx(120,1);
    BoltFrames,     "startle",  "The bolt lasts at most",                  Frames,  0,  3600;
    BoltArrive,     "startle",  "A body is there within",                  Fixed,   0,  fx(10,1);
    ReturnRadius,   "startle",  "Comes back when nobody is within",        Fixed,   0,  fx(80,1);
    ReturnFrames,   "startle",  "...for this long",                        Frames,  0,  7200;
    ReturnSpeed,    "startle",  "Walks back at",                           Fixed,   0,  fx(30,1);
    AdultRing,      "herd",     "Adults stand this far from the middle",   Fixed,   0,  fx(20,1);
    YoungRing,      "herd",     "Young stand this far from it",            Fixed,   0,  fx(10,1);
    SentinelBack,   "herd",     "The sentinel stands apart by",            Fixed,   0,  fx(30,1);
    WanderEvery,    "herd",     "A slow step every",                       Frames,  60, 1800;
    WanderRange,    "herd",     "...of up to",                             Fixed,   0,  fx(6,1);
    FaceTurn,       "herd",     "The herd faces this far off the hunters", Fixed,   0,  fx(1,1);
    HeadFrames,     "heads",    "The head rises or drops in",              Frames,  1,  60;
    SentinelExtra,  "heads",    "The sentinel stands taller by",           Fixed,   0,  fx(2,1);
    DownAdult,      "heads",    "An adult's crown, head down",             Fixed,   0,  fx(4,1);
    DownYoung,      "heads",    "A young one's crown, head down",          Fixed,   0,  fx(4,1);
    DownShare,      "heads",    "Adults down at once, calm",               Percent, 0,  100;
    UneasyShare,    "heads",    "Adults down at once, uneasy",             Percent, 0,  100;
    DownLo,         "heads",    "Head down, at the least",                 Frames,  0,  3600;
    DownHi,         "heads",    "Head down, at the most",                  Frames,  0,  3600;
    UpLo,           "heads",    "Head up, at the least",                   Frames,  0,  3600;
    UpHi,           "heads",    "Head up, at the most",                    Frames,  0,  3600;
    SentinelDownLo, "sentinel", "Head down, at the least",                 Frames,  0,  3600;
    SentinelDownHi, "sentinel", "Head down, at the most",                  Frames,  0,  3600;
    SentinelUpLo,   "sentinel", "Head up, at the least",                   Frames,  0,  3600;
    SentinelUpHi,   "sentinel", "Head up, at the most",                    Frames,  0,  3600;
    RayLift,        "sight",    "A run's ray starts this far off the floor", Fixed, 0,  fx(2,1);
    BoltStraight,   "startle",  "Straight away if it has this share of the run", Percent, 0, 100;
    ReturnFar,      "startle",  "Walks back at its pace when farther than", Fixed,  0,  fx(20,1);
    RetryFrames,    "heads",    "A head waiting its turn looks again in",  Frames,  1,  600;
    KickNear,       "kick",     "A cornered adult kicks a fighter within", Fixed,   0,  fx(8,1);
    CornerRoom,     "kick",     "Cornered: no room behind it for",         Fixed,   0,  fx(10,1);
    YoungThreat,    "mob",      "A fighter this near a young is a threat", Fixed,   0,  fx(20,1);
    MobReach,       "mob",      "Adults this near the young answer",       Fixed,   0,  fx(40,1);
    MobFrames,      "mob",      "A threat is answered for",                Frames,  0,  3600;
    MobLeash,       "mob",      "A fighter this far from every young is let go", Fixed, 0, fx(60,1);
    MobSpeed,       "mob",      "A mobbing adult closes at",               Fixed,   0,  fx(20,1);
    MobHold,        "mob",      "...and stops this short of the fighter",  Fixed,   0,  fx(8,1);
    JabFrom,        "mob",      "It jabs a fighter within",                Fixed,   0,  fx(8,1);
    DefenceMost,    "mob",      "Attacks out at once, at most",            Int,     0,  4;
    DefenceGap,     "mob",      "Between one attack's start and the next", Frames,  0,  600;
    ChargeNear,     "charge",   "A fighter this near a young...",          Fixed,   0,  fx(30,1);
    ChargeAfter,    "charge",   "...for this long draws the sentinel",     Frames,  0,  240;
    ChargeLeash,    "charge",   "It lets go a fighter this far from it",   Fixed,   0,  fx(60,1);
    ChargeSpeed,    "charge",   "It closes at",                            Fixed,   0,  fx(20,1);
    ChargeFrom,     "charge",   "...and winds up within",                  Fixed,   0,  fx(20,1);
    MournClear,     "mourn",    "It goes back to a body nobody is within", Fixed,   0,  fx(80,1);
    MournQuiet,     "mourn",    "...for this long, calm",                  Frames,  0,  3600;
    MournNear,      "mourn",    "It is round the body within",             Fixed,   0,  fx(20,1);
    MournStay,      "mourn",    "It stands round the body for",            Frames,  0,  7200;
    MournLimit,     "mourn",    "It gives up getting there after",         Frames,  0,  14400;
    CornerPress,    "kick",     "...or another of the herd pressed this near", Fixed, 0, fx(4,1);
    ChargeHold,     "charge",   "It runs to this far from a fighter and stops", Fixed, 0, fx(20,1);
    EaseShare,      "ease",     "Adults down at once, at ease",            Percent, 0,  100;
    EaseWatch,      "ease",     "A sentinel at ease keeps its head up for (% of usual)", Percent, 0, 100;
    SawReach,       "ease",     "A fighter within this of the herd when the hunter fell was there", Fixed, 0, fx(120,1);
    SawSight,       "ease",     "...and is then seen only within (% of the sight)", Percent, 0, 100;
}

const OWN: &[KnobDecl] = Knob::DECLS;

/// One of the herd's own knobs, live.
pub fn knob(k: Knob) -> i32 {
    SPECIES.own_raw(k as usize)
}

/// The same, as fixed point.
pub fn knob_fx(k: Knob) -> crate::fixed::Fx {
    SPECIES.own_fx(k as usize)
}

/// What the herd brings to the fight besides its bodies: the frame hook that
/// reads the fighters, and the shift that moves its remembered points.
pub static FIGHT: FightDecl = FightDecl {
    frame: Some(rules::frame),
    shift: Some(rules::shift),
    ..FightDecl::PLAIN
};

pub static SPECIES: Species = Species::pack_only(
    SpeciesId::LAKESTILTS,
    "Lakestilts",
    &MOVES,
    OWN,
    &tuned::KNOBS,
    "crates/sim/src/species/lakestilts/tuned.rs",
    &PACK,
)
.fighting(&FIGHT);
