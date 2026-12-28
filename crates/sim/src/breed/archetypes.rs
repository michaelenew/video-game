//! The bestiary as genomes: every creature a person can hunt, written as
//! the choices that make it, and the trophies each drops.
//!
//! These are the litmus test of the builder. `tests/breed.rs` builds each
//! one and lays it beside the hand-written species table: the same number
//! of legs, hips within a fifth of the table's, every one of its moves'
//! kinds in the derived set, the flyer the only one that flies. They are
//! also what a creature spawned in the world is **varied** from
//! ([`vary`]): the same plan with the sliders nudged, so no two Ridgebacks
//! are the same size and the biggest is worth breeding.

use super::build::MoveKind;
use super::cross::TrophyKind;
use super::{
    Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, LimbPair, Magic,
    Medium, Menace, Mind, Minors, Organ, Rng, Role, STATIONS, Segments, Senses, Sliders, Stance,
    Swarm, Tail, TailTip, Tip, fx,
};
use crate::species::SpeciesId;

const fn pair(
    role: Role,
    build: Build,
    tip: Tip,
    length: (i32, i32),
    girth: (i32, i32),
) -> Option<LimbPair> {
    Some(LimbPair {
        role,
        build,
        tip,
        length: fx(length.0, length.1),
        girth: fx(girth.0, girth.1),
    })
}

#[allow(clippy::too_many_arguments)]
const fn sliders(
    size: (i32, i32),
    mass: (i32, i32),
    pitch: (i32, i32),
    speed: (i32, i32),
    reaction: (i32, i32),
    aggression: (i32, i32),
    tempo: (i32, i32),
    guard: (i32, i32),
) -> Sliders {
    Sliders {
        size: fx(size.0, size.1),
        mass: fx(mass.0, mass.1),
        pitch: fx(pitch.0, pitch.1),
        speed: fx(speed.0, speed.1),
        reaction: fx(reaction.0, reaction.1),
        aggression: fx(aggression.0, aggression.1),
        tempo: fx(tempo.0, tempo.1),
        guard: fx(guard.0, guard.1),
    }
}

const NO_LIMBS: [Option<LimbPair>; STATIONS] = [None; STATIONS];

/// Thirteen metres of armoured animal on four pillars, a level tail with a
/// club of a tip, a ridge of spines along its back, and two soft places on
/// top.
pub const RIDGEBACK: Genome = Genome {
    stance: Stance::Level,
    head: HeadKind::Raised,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Level,
    },
    limbs: [
        pair(Role::Both, Build::Column, Tip::Hoof, (19, 50), (7, 10)),
        None,
        None,
        pair(Role::Both, Build::Column, Tip::Hoof, (19, 50), (3, 4)),
    ],
    minors: Minors {
        jaw: Jaw::Teeth,
        crown: Crown::None,
        tail_tip: TailTip::Club,
        hide: Hide::Plates,
        back: Back::Ridge,
    },
    sliders: sliders(
        (39, 50),
        (4, 5),
        (0, 1),
        (1, 2),
        (1, 2),
        (3, 5),
        (7, 20),
        (1, 10),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// A duellist: an upright thorax on a trailing abdomen, two folded blades
/// at the fore, four sprung legs under it, chitin, mandibles.
pub const MANTIS: Genome = Genome {
    stance: Stance::Upright,
    head: HeadKind::Forward,
    segments: Segments {
        thorax: true,
        abdomen: true,
        tail: Tail::None,
    },
    limbs: [
        pair(Role::Strike, Build::Raptorial, Tip::Blade, (3, 5), (3, 25)),
        pair(Role::Walk, Build::Sprung, Tip::Claw, (6, 25), (3, 25)),
        None,
        pair(Role::Walk, Build::Sprung, Tip::Claw, (6, 25), (3, 25)),
    ],
    minors: Minors {
        jaw: Jaw::Mandibles,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Chitin,
        back: Back::Plain,
    },
    sliders: sliders(
        (27, 50),
        (1, 4),
        (17, 20),
        (11, 20),
        (19, 20),
        (11, 20),
        (4, 5),
        (4, 5),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// A raptor: level on two taloned legs, wings as long as the body at the
/// fore, a beak, a crest, feathers, light bones.
pub const GALEWING: Genome = Genome {
    stance: Stance::Level,
    head: HeadKind::Raised,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Level,
    },
    limbs: [
        pair(Role::Wing, Build::Wing, Tip::Feather, (1, 1), (1, 4)),
        None,
        None,
        pair(Role::Both, Build::Sprung, Tip::Talon, (23, 50), (7, 20)),
    ],
    minors: Minors {
        jaw: Jaw::Beak,
        crown: Crown::Crest,
        tail_tip: TailTip::Plain,
        hide: Hide::Feathers,
        back: Back::Plain,
    },
    sliders: sliders(
        (117, 200),
        (1, 5),
        (1, 20),
        (7, 10),
        (3, 5),
        (3, 5),
        (3, 5),
        (1, 10),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// A spider: low on eight spindle legs, the fore pair stabbing, a huge
/// abdomen behind the hips carrying her sacs, fangs.
pub const BROODMOTHER: Genome = Genome {
    stance: Stance::Lowslung,
    head: HeadKind::Forward,
    segments: Segments {
        thorax: false,
        abdomen: true,
        tail: Tail::None,
    },
    limbs: [
        pair(Role::Both, Build::Spindle, Tip::Claw, (4, 5), (1, 10)),
        pair(Role::Walk, Build::Spindle, Tip::Claw, (4, 5), (1, 10)),
        pair(Role::Walk, Build::Spindle, Tip::Claw, (4, 5), (1, 10)),
        pair(Role::Walk, Build::Spindle, Tip::Claw, (4, 5), (1, 10)),
    ],
    minors: Minors {
        jaw: Jaw::Fangs,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Chitin,
        back: Back::Sacs,
    },
    sliders: sliders(
        (133, 200),
        (1, 2),
        (0, 1),
        (7, 20),
        (1, 2),
        (1, 2),
        (2, 5),
        (1, 5),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// A walking hill: six pillars splayed out from under a shell, a load on
/// its back, a grinding mouth that ploughs, slow as stone.
pub const SIEGESHELL: Genome = Genome {
    stance: Stance::Lowslung,
    head: HeadKind::Forward,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::None,
    },
    limbs: [
        pair(Role::Both, Build::Column, Tip::Hoof, (1, 2), (9, 10)),
        pair(Role::Walk, Build::Column, Tip::Hoof, (1, 2), (9, 10)),
        None,
        pair(Role::Walk, Build::Column, Tip::Hoof, (1, 2), (9, 10)),
    ],
    minors: Minors {
        jaw: Jaw::Grinder,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Shell,
        back: Back::Burden,
    },
    sliders: sliders(
        (47, 50),
        (1, 1),
        (0, 1),
        (1, 10),
        (1, 10),
        (3, 10),
        (1, 10),
        (3, 10),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// One of the two cats: level, sprung, clawed at the fore, fanged, furred,
/// quick, and a tail for tripping.
pub const PAIR: Genome = Genome {
    stance: Stance::Level,
    head: HeadKind::Forward,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Level,
    },
    limbs: [
        pair(Role::Both, Build::Sprung, Tip::Claw, (3, 5), (7, 20)),
        None,
        None,
        pair(Role::Walk, Build::Sprung, Tip::Pad, (3, 5), (2, 5)),
    ],
    minors: Minors {
        jaw: Jaw::Fangs,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Fur,
        back: Back::Plain,
    },
    sliders: sliders(
        (19, 50),
        (7, 20),
        (0, 1),
        (17, 20),
        (7, 10),
        (7, 10),
        (17, 20),
        (1, 10),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// The animal you never see: a bigger cat with a raised tail that ends in
/// a spear, quills along its back.
pub const VEILSTALKER: Genome = Genome {
    stance: Stance::Level,
    head: HeadKind::Forward,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Raised,
    },
    limbs: [
        pair(Role::Both, Build::Sprung, Tip::Claw, (1, 2), (7, 20)),
        None,
        None,
        pair(Role::Walk, Build::Sprung, Tip::Pad, (1, 2), (2, 5)),
    ],
    minors: Minors {
        jaw: Jaw::Fangs,
        crown: Crown::None,
        tail_tip: TailTip::Blade,
        hide: Hide::Fur,
        back: Back::Ridge,
    },
    sliders: sliders(
        (19, 40),
        (2, 5),
        (0, 1),
        (4, 5),
        (3, 5),
        (1, 2),
        (3, 4),
        (1, 5),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// A toad: low and wide on four stubs, no neck, a maw with a tongue in it,
/// a slick hide and a throat sac.
pub const MIREBACK: Genome = Genome {
    stance: Stance::Lowslung,
    head: HeadKind::Merged,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::None,
    },
    limbs: [
        pair(Role::Walk, Build::Stub, Tip::Pad, (11, 50), (1, 2)),
        None,
        None,
        pair(Role::Walk, Build::Stub, Tip::Pad, (11, 50), (3, 5)),
    ],
    minors: Minors {
        jaw: Jaw::Maw,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Slick,
        back: Back::Sacs,
    },
    sliders: sliders(
        (147, 200),
        (3, 4),
        (0, 1),
        (3, 20),
        (3, 10),
        (9, 20),
        (1, 5),
        (3, 10),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// A worm: no limbs, a column of segments with a maw at the front and a
/// tail behind, hunting by ear.
pub const SANDMAW: Genome = Genome {
    stance: Stance::Limbless,
    head: HeadKind::Merged,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Level,
    },
    limbs: NO_LIMBS,
    minors: Minors {
        jaw: Jaw::Maw,
        crown: Crown::Feelers,
        tail_tip: TailTip::Plain,
        hide: Hide::Skin,
        back: Back::Plain,
    },
    sliders: sliders(
        (4, 5),
        (1, 2),
        (0, 1),
        (11, 20),
        (1, 2),
        (7, 10),
        (1, 2),
        (0, 1),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// The herd's bull: a level grazer with a low head and horns, hooves,
/// heavy, and a kick behind.
pub const HORNBACK: Genome = Genome {
    stance: Stance::Level,
    head: HeadKind::Low,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Drooping,
    },
    limbs: [
        pair(Role::Walk, Build::Column, Tip::Hoof, (2, 5), (11, 20)),
        None,
        None,
        pair(Role::Both, Build::Column, Tip::Hoof, (2, 5), (3, 5)),
    ],
    minors: Minors {
        jaw: Jaw::Grinder,
        crown: Crown::Horns,
        tail_tip: TailTip::Plain,
        hide: Hide::Fur,
        back: Back::Plain,
    },
    sliders: sliders(
        (1, 2),
        (7, 10),
        (0, 1),
        (13, 20),
        (3, 10),
        (1, 2),
        (1, 2),
        (2, 5),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// One gnawer: knee-high, sprung, toothed, quick and aggressive.
pub const GNAWER: Genome = Genome {
    stance: Stance::Level,
    head: HeadKind::Forward,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Level,
    },
    limbs: [
        pair(Role::Both, Build::Sprung, Tip::Claw, (2, 5), (3, 10)),
        None,
        None,
        pair(Role::Walk, Build::Sprung, Tip::Pad, (2, 5), (7, 20)),
    ],
    minors: Minors {
        jaw: Jaw::Teeth,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Fur,
        back: Back::Plain,
    },
    sliders: sliders(
        (6, 25),
        (2, 5),
        (0, 1),
        (7, 10),
        (3, 5),
        (4, 5),
        (9, 10),
        (0, 1),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// The genome of a species the bestiary has, if it is one of the eleven.
pub const fn of(id: SpeciesId) -> Option<&'static Genome> {
    match id {
        SpeciesId::RIDGEBACK => Some(&RIDGEBACK),
        SpeciesId::GNAWERS => Some(&GNAWER),
        SpeciesId::HORNBACK => Some(&HORNBACK),
        SpeciesId::MIREBACK => Some(&MIREBACK),
        SpeciesId::SANDMAW => Some(&SANDMAW),
        SpeciesId::PAIR => Some(&PAIR),
        SpeciesId::BROODMOTHER => Some(&BROODMOTHER),
        SpeciesId::VEILSTALKER => Some(&VEILSTALKER),
        SpeciesId::MANTIS => Some(&MANTIS),
        SpeciesId::GALEWING => Some(&GALEWING),
        SpeciesId::SIEGESHELL => Some(&SIEGESHELL),
        _ => None,
    }
}

/// Every creature with a genome, with its name and the kind of moves its
/// species table has, in the terms of [`MoveKind`]. The litmus test reads
/// this: every kind here must come out of the builder.
pub const CAST: [(SpeciesId, &str, &Genome, &[MoveKind]); 11] = [
    (
        SpeciesId::RIDGEBACK,
        "Ridgeback",
        &RIDGEBACK,
        &[
            MoveKind::Bite,
            MoveKind::Stomp,
            MoveKind::TailSweep,
            MoveKind::Charge,
            MoveKind::RearSlam,
            MoveKind::Shake,
            MoveKind::BackKick,
            MoveKind::SpikeSpray,
        ],
    ),
    (
        SpeciesId::MANTIS,
        "Mantis",
        &MANTIS,
        &[
            MoveKind::Scythe,
            MoveKind::Lunge,
            MoveKind::Guard,
            MoveKind::Parry,
            MoveKind::Leap,
            MoveKind::WingFlare,
        ],
    ),
    (
        SpeciesId::GALEWING,
        "Galewing",
        &GALEWING,
        &[
            MoveKind::Stoop,
            MoveKind::TalonPass,
            MoveKind::Downwash,
            MoveKind::FeatherVolley,
            MoveKind::Screech,
            MoveKind::Buffet,
            MoveKind::Leap,
        ],
    ),
    (
        SpeciesId::BROODMOTHER,
        "Broodmother",
        &BROODMOTHER,
        &[
            MoveKind::LegStab,
            MoveKind::Bite,
            MoveKind::SacSlam,
            MoveKind::Screech,
            MoveKind::WebShot,
        ],
    ),
    (
        SpeciesId::SIEGESHELL,
        "Siegeshell",
        &SIEGESHELL,
        &[
            MoveKind::Stomp,
            MoveKind::Shed,
            MoveKind::Plough,
            MoveKind::Shrug,
        ],
    ),
    (
        SpeciesId::PAIR,
        "The Pair",
        &PAIR,
        &[
            MoveKind::Pounce,
            MoveKind::Rake,
            MoveKind::Ambush,
            MoveKind::TailTrip,
            MoveKind::Leap,
        ],
    ),
    (
        SpeciesId::VEILSTALKER,
        "Veilstalker",
        &VEILSTALKER,
        &[
            MoveKind::Ambush,
            MoveKind::TailSpear,
            MoveKind::Rake,
            MoveKind::Pounce,
            MoveKind::QuillFling,
        ],
    ),
    (
        SpeciesId::MIREBACK,
        "Mireback",
        &MIREBACK,
        &[
            MoveKind::Spew,
            MoveKind::BellyFlop,
            MoveKind::Tongue,
            MoveKind::Swallow,
            MoveKind::Inflate,
            MoveKind::Wallow,
        ],
    ),
    (
        SpeciesId::SANDMAW,
        "Sandmaw",
        &SANDMAW,
        &[
            MoveKind::RiseBite,
            MoveKind::BreachDive,
            MoveKind::Spit,
            MoveKind::Lash,
            MoveKind::Swallow,
        ],
    ),
    (
        SpeciesId::HORNBACK,
        "Hornback",
        &HORNBACK,
        &[
            MoveKind::Charge,
            MoveKind::Gore,
            MoveKind::RearSlam,
            MoveKind::Guard,
            MoveKind::BackKick,
        ],
    ),
    (
        SpeciesId::GNAWERS,
        "Gnawers",
        &GNAWER,
        &[MoveKind::Bite, MoveKind::Pounce],
    ),
];

// ---------------------------------------------------------------------------
// The forms, one creature each (generator round 1, Pass A)
// ---------------------------------------------------------------------------
//
// Not in the cast: nothing in the world is one of these, and the cast's
// species ids pin what `CAST` is. Each is the smallest body that shows its
// gene, for the contact sheet and for `tests/breed.rs`, which builds every
// one within budget and walks, swims, clings, burrows or rolls it.

/// **A1**: thirteen leg-bearing segments, a leg pair on each, the legs
/// stepping in a wave down the body: a centipede, two metres of it.
pub const CENTIPEDE: Genome = Genome {
    stance: Stance::Lowslung,
    head: HeadKind::Merged,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::None,
    },
    limbs: [
        None,
        None,
        None,
        pair(Role::Walk, Build::Spindle, Tip::Claw, (1, 8), (1, 2)),
    ],
    minors: Minors {
        jaw: Jaw::Fangs,
        crown: Crown::Feelers,
        tail_tip: TailTip::Plain,
        hide: Hide::Chitin,
        back: Back::Plain,
    },
    sliders: sliders(
        (7, 20),
        (3, 10),
        (0, 1),
        (7, 10),
        (1, 2),
        (7, 10),
        (3, 5),
        (1, 10),
    ),
    form: Form {
        trunk: 13,
        ..Form::NONE
    },
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// **A2**: a snake. No limbs, and it keeps to the surface, throwing its
/// wave over the ground; the same body, put in water, swims as an eel.
pub const ADDER: Genome = Genome {
    stance: Stance::Limbless,
    head: HeadKind::Merged,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Level,
    },
    limbs: NO_LIMBS,
    minors: Minors {
        jaw: Jaw::Fangs,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Skin,
        back: Back::Plain,
    },
    sliders: sliders(
        (2, 5),
        (1, 4),
        (0, 1),
        (3, 5),
        (3, 5),
        (3, 5),
        (3, 5),
        (1, 10),
    ),
    form: Form {
        burrow: Burrow::Never,
        medium: Medium::Both,
        ..Form::NONE
    },
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// **A3**: a paddler. Four fins on a low body and a tail to drive it: it
/// lives in water, holds a depth, and does not leave it.
pub const PADDLER: Genome = Genome {
    stance: Stance::Lowslung,
    head: HeadKind::Forward,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Level,
    },
    limbs: [
        pair(Role::Walk, Build::Stub, Tip::Fin, (1, 5), (1, 2)),
        None,
        None,
        pair(Role::Walk, Build::Stub, Tip::Fin, (1, 5), (1, 2)),
    ],
    minors: Minors {
        jaw: Jaw::Teeth,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Slick,
        back: Back::Plain,
    },
    sliders: sliders(
        (2, 5),
        (2, 5),
        (0, 1),
        (3, 5),
        (1, 2),
        (3, 5),
        (1, 2),
        (1, 5),
    ),
    form: Form {
        medium: Medium::Water,
        ..Form::NONE
    },
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// **A4**: a gecko. Suckered feet that hold a wall or a roof; it hangs
/// from the roof and drops onto what passes under.
pub const GECKO: Genome = Genome {
    stance: Stance::Lowslung,
    head: HeadKind::Forward,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Level,
    },
    limbs: [
        pair(Role::Walk, Build::Stub, Tip::Sucker, (1, 5), (1, 2)),
        None,
        None,
        pair(Role::Walk, Build::Stub, Tip::Sucker, (1, 5), (1, 2)),
    ],
    minors: Minors {
        jaw: Jaw::Teeth,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Skin,
        back: Back::Plain,
    },
    sliders: sliders(
        (2, 5),
        (3, 10),
        (0, 1),
        (3, 5),
        (3, 5),
        (3, 5),
        (3, 5),
        (1, 10),
    ),
    form: Form::NONE,
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// **A5**: a borer. It does not need spades: it goes under the ground when
/// it chooses, travels beneath it with the floor swelling over it, and comes
/// up under what it was after.
pub const BORER: Genome = Genome {
    stance: Stance::Lowslung,
    head: HeadKind::Merged,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::None,
    },
    limbs: [
        pair(Role::Walk, Build::Stub, Tip::Claw, (1, 5), (1, 2)),
        None,
        None,
        pair(Role::Walk, Build::Stub, Tip::Claw, (1, 5), (1, 2)),
    ],
    minors: Minors {
        jaw: Jaw::Mandibles,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Chitin,
        back: Back::Plain,
    },
    sliders: sliders(
        (2, 5),
        (2, 5),
        (0, 1),
        (1, 2),
        (1, 2),
        (3, 5),
        (1, 2),
        (1, 5),
    ),
    form: Form {
        burrow: Burrow::Always,
        ..Form::NONE
    },
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// **A6**: a pill-bug. Plates on its back and a ball when it is hurt: it
/// rolls up, nothing showing but armour, and rolls away downhill.
pub const PILLBUG: Genome = Genome {
    stance: Stance::Lowslung,
    head: HeadKind::Low,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::None,
    },
    limbs: [
        pair(Role::Walk, Build::Stub, Tip::Claw, (1, 6), (1, 2)),
        None,
        None,
        pair(Role::Walk, Build::Stub, Tip::Claw, (1, 6), (1, 2)),
    ],
    minors: Minors {
        jaw: Jaw::Grinder,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Plates,
        back: Back::Plain,
    },
    sliders: sliders(
        (7, 20),
        (7, 10),
        (0, 1),
        (2, 5),
        (1, 2),
        (1, 5),
        (1, 2),
        (3, 5),
    ),
    form: Form {
        ball: true,
        ..Form::NONE
    },
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

// ---------------------------------------------------------------------------
// The minds' examples (generator Pass B): one gnawer's body each, so the
// body is the one the cast already rebuilds, and the gene is the only thing
// that is different. Each is a mind and nothing else.
// ---------------------------------------------------------------------------

/// **B1**: a blind gnawer that feels the floor. It finds a fighter who
/// walks on the ground, from anywhere within feeling, and loses one who
/// stands still.
pub const TREMBLER: Genome = Genome {
    mind: Mind {
        senses: Senses {
            eyes: Eyes::None,
            vibration: true,
            ..Senses::NONE
        },
        ..Mind::NONE
    },
    ..GNAWER
};

/// **B2**: a gnawer that lies still until prey is within a bite, then
/// strikes.
pub const LURKER: Genome = Genome {
    mind: Mind {
        ambush: true,
        ..Mind::NONE
    },
    ..GNAWER
};

/// **B3**: a gnawer that flees what is bigger than it is, and bolts with
/// its kin.
pub const SKITTER: Genome = Genome {
    mind: Mind {
        fear: Fear::Flock,
        ..Mind::NONE
    },
    ..GNAWER
};

/// **B4**: a gnawer that holds a home, chases to a leash of ten lengths
/// and goes back.
pub const DENNER: Genome = Genome {
    mind: Mind {
        den: fx(10, 1),
        ..Mind::NONE
    },
    ..GNAWER
};

/// **B5**: a gnawer that is drawn to a fallen body over live prey, and
/// keeps out of fights.
pub const CARRIONER: Genome = Genome {
    mind: Mind {
        scavenger: true,
        senses: Senses {
            eyes: Eyes::Poor,
            smell: true,
            ..Senses::NONE
        },
        ..Mind::NONE
    },
    ..GNAWER
};

/// **B6**: a gnawer that retreats from light and from a lit fighter, and
/// sees in the dark.
pub const GLOOMER: Genome = Genome {
    mind: Mind {
        shy: true,
        senses: Senses {
            eyes: Eyes::Sharp,
            dark: true,
            ..Senses::NONE
        },
        ..Mind::NONE
    },
    ..GNAWER
};

/// **B7**: a gnawer drawn as two hundred: one record, one body.
pub const MOTES: Genome = Genome {
    mind: Mind {
        swarm: Swarm {
            count: 200,
            spread: fx(6, 1),
        },
        ..Mind::NONE
    },
    ..GNAWER
};

// ---------------------------------------------------------------------------
// The organs' examples (generator Pass C): the same gnawer's body, so the
// gene is the only thing that is different.
// ---------------------------------------------------------------------------

/// **C1**: a blind gnawer with a lit bead on its back, that lies still and
/// dangles it -- brightening and dimming it on a clock -- for anything
/// curious to come to. It feels the floor for what comes.
pub const ANGLER: Genome = Genome {
    organ: Organ {
        glow: fx(4, 5),
        ..Organ::NONE
    },
    menace: Menace::NONE,
    mind: Mind {
        ambush: true,
        lure: true,
        senses: Senses {
            eyes: Eyes::None,
            vibration: true,
            ..Senses::NONE
        },
        ..Mind::NONE
    },
    ..GNAWER
};

/// **C1**: a gnawer that goes to a light and stops by it. Sharp eyes: what
/// it goes to it has to see.
pub const MOTH: Genome = Genome {
    mind: Mind {
        curious: true,
        senses: Senses {
            eyes: Eyes::Sharp,
            ..Senses::NONE
        },
        ..Mind::NONE
    },
    ..GNAWER
};

/// **C2**: a gnawer that spits: a telegraphed windup, then a shot along the
/// floor, stopped by the first solid thing.
pub const SPITTER: Genome = Genome {
    organ: Organ {
        spit: true,
        ..Organ::NONE
    },
    menace: Menace::NONE,
    ..GNAWER
};

const fn gifted(magic: Magic) -> Genome {
    Genome {
        organ: Organ {
            magic,
            ..Organ::NONE
        },
        menace: Menace::NONE,
        ..GNAWER
    }
}

/// **C3**, the Elementalist's stone: the floor ahead churns, a slab comes up.
pub const SLABBER: Genome = gifted(Magic::Stone);
/// **C3**, the Elementalist's air: a gust round the body.
pub const GUSTER: Genome = gifted(Magic::Air);
/// **C3**, the Elementalist's fire: cinders thrown.
pub const EMBERER: Genome = gifted(Magic::Fire);
/// **C3**, the Blood mage's: a spray that heals the one who throws it.
pub const BLEEDER: Genome = gifted(Magic::Blood);
/// **C3**, the Reaver's shadow: it veils itself and is further on.
pub const SHADE: Genome = gifted(Magic::Shadow);
/// **C3**, the Dual mage's light: a flash that blinds the dark's eyes.
pub const FLASHER: Genome = gifted(Magic::Light);
/// **C3**, the Dual mage's dark: an eye that drinks the light.
pub const DRINKER: Genome = gifted(Magic::Dark);

/// The forms' example creatures, by the gene each shows.
pub const EXAMPLES: [(&str, &Genome); 23] = [
    ("A1 trunk: Centipede", &CENTIPEDE),
    ("A2 surface limbless: Adder", &ADDER),
    ("A3 swimmer: Paddler", &PADDLER),
    ("A4 clinger: Gecko", &GECKO),
    ("A5 burrow as a choice: Borer", &BORER),
    ("A6 ball: Pillbug", &PILLBUG),
    ("B1 senses: Trembler", &TREMBLER),
    ("B2 ambush: Lurker", &LURKER),
    ("B3 prey drives: Skitter", &SKITTER),
    ("B4 den guard: Denner", &DENNER),
    ("B5 scavenger: Carrioner", &CARRIONER),
    ("B6 light-shy: Gloomer", &GLOOMER),
    ("B7 swarm: Motes", &MOTES),
    ("C1 glow and lure: Angler", &ANGLER),
    ("C1 curious: Moth", &MOTH),
    ("C2 spitter: Spitter", &SPITTER),
    ("C3 stone: Slabber", &SLABBER),
    ("C3 air: Guster", &GUSTER),
    ("C3 fire: Emberer", &EMBERER),
    ("C3 blood: Bleeder", &BLEEDER),
    ("C3 shadow: Shade", &SHADE),
    ("C3 light: Flasher", &FLASHER),
    ("C3 dark: Drinker", &DRINKER),
];

// ---------------------------------------------------------------------------
// Stand-ins (generator first proof): the two hand-written creatures of the
// Underfall, as close as the vocabulary allows. Not in `CAST` or `EXAMPLES`
// (their counts are pinned): the generator's table carries them as entries
// of their own, and `docs/world/creatures/generator/first-proof.md` says what
// each one cannot be.
// ---------------------------------------------------------------------------

/// The Lakestilts' adult (`docs/world/creatures/lakestilts.md`): a pale egg
/// of a body, 1.4 m long, riding on two thin long legs with a raised head, a
/// grazer that wades knee-deep, with sharp eyes and ears, that bolts with its
/// herd and kicks when cornered.
pub const LAKESTILT: Genome = Genome {
    stance: Stance::Level,
    head: HeadKind::Raised,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::None,
    },
    limbs: [
        None,
        None,
        None,
        pair(Role::Both, Build::Spindle, Tip::Claw, (4, 5), (1, 5)),
    ],
    minors: Minors {
        jaw: Jaw::Grinder,
        crown: Crown::None,
        tail_tip: TailTip::Plain,
        hide: Hide::Skin,
        back: Back::Plain,
    },
    sliders: sliders(
        (14, 50),
        (1, 5),
        (0, 1),
        (3, 5),
        (3, 5),
        (1, 5),
        (1, 2),
        (3, 10),
    ),
    form: Form {
        medium: Medium::Both,
        ..Form::NONE
    },
    mind: Mind {
        senses: Senses {
            eyes: Eyes::Sharp,
            hearing: true,
            ..Senses::NONE
        },
        fear: Fear::Flock,
        ..Mind::NONE
    },
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// The Brackenmaw (`docs/world/creatures/brackenmaw.md`): 5.5 m of long, low
/// hunter, a stretched hound with a heron's neck, four legs with strong
/// hooked forepaws, a club of bone at the end of the tail and a ridge of
/// plates down the spine; it lies still at the fern edge, hunts by scent and
/// by what light there is, and goes back to its den at the lake.
pub const BRACKENMAW: Genome = Genome {
    stance: Stance::Level,
    head: HeadKind::Low,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: Tail::Level,
    },
    limbs: [
        pair(Role::Both, Build::Column, Tip::Claw, (2, 5), (1, 2)),
        None,
        None,
        pair(Role::Walk, Build::Column, Tip::Pad, (2, 5), (1, 2)),
    ],
    minors: Minors {
        jaw: Jaw::Fangs,
        crown: Crown::None,
        tail_tip: TailTip::Club,
        hide: Hide::Skin,
        back: Back::Ridge,
    },
    sliders: sliders(
        (29, 50),
        (1, 2),
        (0, 1),
        (1, 2),
        (1, 2),
        (3, 5),
        (7, 20),
        (3, 10),
    ),
    form: Form::NONE,
    mind: Mind {
        senses: Senses {
            eyes: Eyes::Sharp,
            dark: true,
            smell: true,
            ..Senses::NONE
        },
        ambush: true,
        den: fx(8, 1),
        ..Mind::NONE
    },
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// A species' genome, by its id: what its egg is and its trophies come
/// from. None for one with no genome (a dev pack).
pub fn of_species(id: SpeciesId) -> Option<&'static Genome> {
    CAST.iter()
        .find(|(s, _, _, _)| *s == id)
        .map(|(_, _, g, _)| *g)
}

/// What a creature drops, by its genome: the trophies its parts are.
pub fn drops(g: &Genome) -> [Option<TrophyKind>; 6] {
    let mut out = [None; 6];
    let mut n = 0;
    let mut push = |k: TrophyKind| {
        if n < out.len() {
            out[n] = Some(k);
            n += 1;
        }
    };
    match g.minors.jaw {
        Jaw::Fangs => push(TrophyKind::Fang),
        Jaw::Beak => push(TrophyKind::Beak),
        Jaw::Teeth | Jaw::Maw | Jaw::Mandibles => push(TrophyKind::Tooth),
        Jaw::Grinder => {}
    }
    if g.minors.crown == Crown::Horns {
        push(TrophyKind::Horn);
    }
    match g.minors.hide {
        Hide::Feathers => push(TrophyKind::Feather),
        Hide::Plates => push(TrophyKind::Plate),
        Hide::Shell => push(TrophyKind::Shell),
        Hide::Fur => push(TrophyKind::Pelt),
        Hide::Chitin => push(TrophyKind::Chitin),
        Hide::Skin | Hide::Slick => {}
    }
    if g.minors.back == Back::Ridge {
        push(TrophyKind::Quill);
    }
    if g.minors.back == Back::Sacs {
        push(TrophyKind::Sac);
    }
    if g.minors.tail_tip != TailTip::Plain {
        push(TrophyKind::TailTip);
    }
    let mut tips = g.limbs.iter().flatten().map(|p| p.tip);
    if let Some(t) = tips.find(|t| matches!(t, Tip::Claw | Tip::Hoof | Tip::Talon)) {
        push(match t {
            Tip::Claw => TrophyKind::Claw,
            Tip::Hoof => TrophyKind::Hoof,
            _ => TrophyKind::Talon,
        });
    }
    out
}

/// A creature of the species as it spawns in the world: the archetype with
/// its sliders nudged by a seed, so a herd has a biggest bull and a
/// quickest cow. Majors never move here; the plan is the species.
pub fn vary(archetype: &Genome, seed: u64) -> Genome {
    let mut rng = Rng::new(seed);
    let mut g = *archetype;
    for s in super::Slider::ALL {
        let v = g.sliders.get(s);
        g.sliders
            .set(s, v.add(rng.normal(VARIETY.mul(s.inertia()))));
    }
    for p in g.limbs.iter_mut().flatten() {
        p.length = super::unit(p.length.add(rng.normal(VARIETY.mul(fx(1, 2)))));
        p.girth = super::unit(p.girth.add(rng.normal(VARIETY.mul(fx(1, 2)))));
    }
    g
}

/// The spread of a wild population's sliders: a standard deviation of a
/// twentieth, times each slider's inertia.
pub const VARIETY: crate::fixed::Fx = fx(1, 20);
