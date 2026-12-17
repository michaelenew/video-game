//! Baked creatures: the generator's best of each kind, for each place. GENERATED -- do not edit by hand.
//!
//! Written by `cargo run --release -p sim --bin generate`, which runs the search
//! (`breed::search`, seed and rounds in `search::CONFIG`) and scores each creature
//! with `breed::habitat`. `tests/generate.rs` fails if this is not what it writes.
//! Each row's score is raw 16.16 bits, with the decimal in the comment.
//!
//! The place is an index into `habitat::PLACES` (0 the Underfall, 1 the Great Wood).

use super::habitat::{Band, Cell, Feeding, Mode};
use super::search::Bred;
use super::{
    Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, LimbPair, Magic,
    Medium, Mind, Minors, Organ, Role, Segments, Senses, Sliders, Stance, Swarm, Tail, TailTip,
    Tip,
};
use crate::fixed::Fx;

#[rustfmt::skip]
pub const TABLE: &[Bred] = &[
    // Underfall | tiny/scavenge/swarm | tiny, a swarm of 77, sees in the dark, 4 legged segments, eats the fallen | fit 0.939 plausible 0.860 reads 0.729 total 0.846
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "carcass-fed mite swarm, in the carcass's lee",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35603), girth: Fx::from_raw(17347) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(4530), mass: Fx::from_raw(35989), pitch: Fx::from_raw(0), speed: Fx::from_raw(22857), reaction: Fx::from_raw(24689), aggression: Fx::from_raw(47657), tempo: Fx::from_raw(62933), guard: Fx::from_raw(921) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 77, spread: Fx::from_raw(196608) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61557, plausible: 56391, reads: 47778, total: 55442,
        description: "tiny, a swarm of 77, sees in the dark, 4 legged segments, eats the fallen",
    },
    // Underfall | small/scavenge/flees | small, sees in the dark, 3 legged segments, long-legged, talons, armoured, eats the fallen, runs from the large | fit 0.939 plausible 0.886 reads 0.860 total 0.898
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "blind floor scavenger that works by touch and water",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(45179), girth: Fx::from_raw(11161) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11747), mass: Fx::from_raw(40038), pitch: Fx::from_raw(543), speed: Fx::from_raw(24843), reaction: Fx::from_raw(24254), aggression: Fx::from_raw(39595), tempo: Fx::from_raw(29402), guard: Fx::from_raw(1311) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61535, plausible: 58065, reads: 56375, total: 58861,
        description: "small, sees in the dark, 3 legged segments, long-legged, talons, armoured, eats the fallen, runs from the large",
    },
    // Underfall | small/hunt/ambush | small, sees in the dark, hears you move, four-legged, long tail, sucker feet, clings to walls and roof, drops on prey, drawn to light | fit 0.797 plausible 0.528 reads 0.875 total 0.757
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "wall clinger: holds the Lip face, ledges and chimney, drops on a passer-by",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(19169), girth: Fx::from_raw(33277) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(17506), girth: Fx::from_raw(36210) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11361), mass: Fx::from_raw(26070), pitch: Fx::from_raw(210), speed: Fx::from_raw(29694), reaction: Fx::from_raw(35527), aggression: Fx::from_raw(38221), tempo: Fx::from_raw(34986), guard: Fx::from_raw(4169) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52214, plausible: 34619, reads: 57327, total: 49604,
        description: "small, sees in the dark, hears you move, four-legged, long tail, sucker feet, clings to walls and roof, drops on prey, drawn to light",
    },
    // Underfall | medium/hunt/ambush | medium, sharp-eyed, sees only what moves, feels the floor, 13 legged segments, low and flat, sucker feet, clings to walls and roof, rolls into a ball, drops on prey | fit 0.703 plausible 0.675 reads 0.937 total 0.778
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "ceiling ambusher: hangs from the roof's crystals and drops",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(12097), girth: Fx::from_raw(33184) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(25854), mass: Fx::from_raw(26841), pitch: Fx::from_raw(0), speed: Fx::from_raw(29909), reaction: Fx::from_raw(31818), aggression: Fx::from_raw(41184), tempo: Fx::from_raw(39315), guard: Fx::from_raw(4908) },
                form: Form { trunk: 13, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 46074, plausible: 44238, reads: 61399, total: 50978,
        description: "medium, sharp-eyed, sees only what moves, feels the floor, 13 legged segments, low and flat, sucker feet, clings to walls and roof, rolls into a ball, drops on prey",
    },
    // Underfall | large/hunt/ambush | large, sees in the dark, four-legged, long-legged, swims and wades, lies in wait | fit 0.782 plausible 0.948 reads 0.920 total 0.872
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "deep-pool ambusher that pulls a body off the bank",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51818), girth: Fx::from_raw(9625) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49474), girth: Fx::from_raw(3346) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33056), mass: Fx::from_raw(36405), pitch: Fx::from_raw(1841), speed: Fx::from_raw(20925), reaction: Fx::from_raw(29772), aggression: Fx::from_raw(48909), tempo: Fx::from_raw(28826), guard: Fx::from_raw(12942) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51265, plausible: 62108, reads: 60268, total: 57126,
        description: "large, sees in the dark, four-legged, long-legged, swims and wades, lies in wait",
    },
    // Underfall | small/filter/swarm | small, a swarm of 56, sees in the dark, hears you move, four-legged, long tail, swims and wades, armoured, drawn to light, runs from the large | fit 0.910 plausible 0.729 reads 0.831 total 0.837
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Filter, mode: Mode::Swarm },
        want: "shallow-water filter feeder in the spray",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36457), girth: Fx::from_raw(25596) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33652), girth: Fx::from_raw(24136) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(8238), mass: Fx::from_raw(39424), pitch: Fx::from_raw(0), speed: Fx::from_raw(30198), reaction: Fx::from_raw(26775), aggression: Fx::from_raw(15621), tempo: Fx::from_raw(28394), guard: Fx::from_raw(4245) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 56, spread: Fx::from_raw(393216) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59626, plausible: 47744, reads: 54460, total: 54847,
        description: "small, a swarm of 56, sees in the dark, hears you move, four-legged, long tail, swims and wades, armoured, drawn to light, runs from the large",
    },
    // Underfall | large/scavenge/armour | large, sees in the dark, hears you move, broad, long tail, rolls into a ball, armoured, eats the fallen | fit 0.955 plausible 0.877 reads 0.939 total 0.930
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50727), girth: Fx::from_raw(9102) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18914), girth: Fx::from_raw(26626) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46423), girth: Fx::from_raw(7567) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(35655), mass: Fx::from_raw(38591), pitch: Fx::from_raw(846), speed: Fx::from_raw(19728), reaction: Fx::from_raw(27729), aggression: Fx::from_raw(23241), tempo: Fx::from_raw(41816), guard: Fx::from_raw(7915) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62574, plausible: 57503, reads: 61545, total: 60946,
        description: "large, sees in the dark, hears you move, broad, long tail, rolls into a ball, armoured, eats the fallen",
    },
    // Underfall | tiny/filter/charge | tiny, sees in the dark, sees only what moves, limbless, lives in the water | fit 0.939 plausible 0.892 reads 0.919 total 0.920
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Filter, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(3268), mass: Fx::from_raw(32723), pitch: Fx::from_raw(0), speed: Fx::from_raw(22587), reaction: Fx::from_raw(21660), aggression: Fx::from_raw(18753), tempo: Fx::from_raw(16566), guard: Fx::from_raw(17859) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Water, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61560, plausible: 58466, reads: 60196, total: 60309,
        description: "tiny, sees in the dark, sees only what moves, limbless, lives in the water",
    },
    // Underfall | tiny/scavenge/charge | tiny, sees in the dark, hears you move, long tail, limbless, guards a den, eats the fallen | fit 0.961 plausible 0.864 reads 0.878 total 0.908
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(2823), mass: Fx::from_raw(30898), pitch: Fx::from_raw(0), speed: Fx::from_raw(47497), reaction: Fx::from_raw(25125), aggression: Fx::from_raw(42178), tempo: Fx::from_raw(44276), guard: Fx::from_raw(4690) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(720896), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62983, plausible: 56606, reads: 57515, total: 59474,
        description: "tiny, sees in the dark, hears you move, long tail, limbless, guards a den, eats the fallen",
    },
    // Underfall | small/browse/charge | small, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, long tail, hooves, drawn to light | fit 0.880 plausible 0.903 reads 0.848 total 0.874
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26259), girth: Fx::from_raw(35162) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16152), girth: Fx::from_raw(30364) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27038), girth: Fx::from_raw(32726) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9244), mass: Fx::from_raw(38804), pitch: Fx::from_raw(692), speed: Fx::from_raw(37356), reaction: Fx::from_raw(37006), aggression: Fx::from_raw(17298), tempo: Fx::from_raw(33104), guard: Fx::from_raw(8254) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 57652, plausible: 59168, reads: 55583, total: 57306,
        description: "small, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, long tail, hooves, drawn to light",
    },
    // Underfall | huge/hunt/ambush | huge, sharp-eyed, follows scent, eight-legged, long-legged, long tail, lies in wait | fit 0.721 plausible 0.976 reads 0.936 total 0.860
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47773), girth: Fx::from_raw(3328) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51330), girth: Fx::from_raw(7413) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48088), girth: Fx::from_raw(5652) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Feather, length: Fx::from_raw(50299), girth: Fx::from_raw(5810) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(43359), mass: Fx::from_raw(36180), pitch: Fx::from_raw(292), speed: Fx::from_raw(19924), reaction: Fx::from_raw(31085), aggression: Fx::from_raw(30944), tempo: Fx::from_raw(32700), guard: Fx::from_raw(8183) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 47247, plausible: 63995, reads: 61368, total: 56376,
        description: "huge, sharp-eyed, follows scent, eight-legged, long-legged, long tail, lies in wait",
    },
    // Underfall | medium/graze/ranged | medium, sees in the dark, hears you move, four-legged, long-legged, club tail, flies, spits, runs from the large | fit 0.733 plausible 0.907 reads 0.940 total 0.849
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(63987), girth: Fx::from_raw(18642) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44494), girth: Fx::from_raw(6414) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48742), girth: Fx::from_raw(6754) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17704), mass: Fx::from_raw(32747), pitch: Fx::from_raw(260), speed: Fx::from_raw(26335), reaction: Fx::from_raw(27875), aggression: Fx::from_raw(16470), tempo: Fx::from_raw(38486), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 48041, plausible: 59418, reads: 61603, total: 55631,
        description: "medium, sees in the dark, hears you move, four-legged, long-legged, club tail, flies, spits, runs from the large",
    },
    // Great Wood | large/graze/flees | large, sharp-eyed, hears you move, four-legged, long-legged, long tail, flies, guards a den, runs from the large | fit 0.906 plausible 0.915 reads 0.919 total 0.913
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "fast grazer of the clearing grass, bolts to the trunks",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(60305), girth: Fx::from_raw(16204) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51317), girth: Fx::from_raw(4115) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48309), girth: Fx::from_raw(7462) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(37998), mass: Fx::from_raw(30927), pitch: Fx::from_raw(743), speed: Fx::from_raw(32895), reaction: Fx::from_raw(28943), aggression: Fx::from_raw(18369), tempo: Fx::from_raw(40379), guard: Fx::from_raw(2441) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(851968), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59379, plausible: 59968, reads: 60234, total: 59825,
        description: "large, sharp-eyed, hears you move, four-legged, long-legged, long tail, flies, guards a den, runs from the large",
    },
    // Great Wood | huge/graze/armour | huge, sharp-eyed, feels the floor, 4 legged segments, low and flat, rolls into a ball, armoured | fit 0.905 plausible 0.967 reads 0.858 total 0.904
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Graze, mode: Mode::Armour },
        want: "slow browser on the root-buttresses, turtle-shelled",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(13886), girth: Fx::from_raw(33207) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(40080), mass: Fx::from_raw(43598), pitch: Fx::from_raw(534), speed: Fx::from_raw(19416), reaction: Fx::from_raw(27303), aggression: Fx::from_raw(17350), tempo: Fx::from_raw(32427), guard: Fx::from_raw(31831) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59311, plausible: 63380, reads: 56258, total: 59259,
        description: "huge, sharp-eyed, feels the floor, 4 legged segments, low and flat, rolls into a ball, armoured",
    },
    // Great Wood | small/hunt/ranged | small, sharp-eyed, follows scent, limbless, spits, lies in wait | fit 0.793 plausible 0.997 reads 0.945 total 0.897
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "branch-dwelling spitter that hits a body on a limb from above",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(9932), mass: Fx::from_raw(29779), pitch: Fx::from_raw(390), speed: Fx::from_raw(30550), reaction: Fx::from_raw(27465), aggression: Fx::from_raw(30730), tempo: Fx::from_raw(41833), guard: Fx::from_raw(3541) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 51991, plausible: 65367, reads: 61944, total: 58818,
        description: "small, sharp-eyed, follows scent, limbless, spits, lies in wait",
    },
    // Great Wood | small/scavenge/swarm | small, a swarm of 119, sharp-eyed, hears you move, six-legged, long-legged, long tail, eats the fallen | fit 0.747 plausible 0.951 reads 0.856 total 0.836
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "leaf-litter and deadwood swarm on fallen crown debris",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50486), girth: Fx::from_raw(8812) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51385), girth: Fx::from_raw(6230) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49968), girth: Fx::from_raw(8073) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11203), mass: Fx::from_raw(35463), pitch: Fx::from_raw(239), speed: Fx::from_raw(21272), reaction: Fx::from_raw(28507), aggression: Fx::from_raw(37652), tempo: Fx::from_raw(35932), guard: Fx::from_raw(3071) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 119, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48937, plausible: 62333, reads: 56079, total: 54785,
        description: "small, a swarm of 119, sharp-eyed, hears you move, six-legged, long-legged, long tail, eats the fallen",
    },
    // Great Wood | large/hunt/ambush | large, sharp-eyed, hears you move, eight-legged, burrows, lies in wait, bolts with its herd | fit 0.773 plausible 0.881 reads 0.969 total 0.869
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "stalks from a trunk or prop roots, drops on a body in the open",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30918), girth: Fx::from_raw(26227) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37904), girth: Fx::from_raw(22881) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37070), girth: Fx::from_raw(22989) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26193), girth: Fx::from_raw(36037) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(33381), mass: Fx::from_raw(32257), pitch: Fx::from_raw(50), speed: Fx::from_raw(52236), reaction: Fx::from_raw(33076), aggression: Fx::from_raw(44365), tempo: Fx::from_raw(47522), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 50690, plausible: 57726, reads: 63497, total: 56931,
        description: "large, sharp-eyed, hears you move, eight-legged, burrows, lies in wait, bolts with its herd",
    },
    // Great Wood | large/graze/ranged | large, sharp-eyed, follows scent, four-legged, long tail, hooves, spits | fit 0.907 plausible 0.972 reads 0.933 total 0.932
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25713), girth: Fx::from_raw(36202) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23278), girth: Fx::from_raw(38195) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(35649), mass: Fx::from_raw(44876), pitch: Fx::from_raw(0), speed: Fx::from_raw(46563), reaction: Fx::from_raw(19429), aggression: Fx::from_raw(19539), tempo: Fx::from_raw(19662), guard: Fx::from_raw(26423) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 59446, plausible: 63702, reads: 61155, total: 61108,
        description: "large, sharp-eyed, follows scent, four-legged, long tail, hooves, spits",
    },
    // Great Wood | medium/graze/charge | medium, sharp-eyed, feels the floor, follows scent, long tail, limbless | fit 0.953 plausible 0.978 reads 0.871 total 0.931
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(26335), mass: Fx::from_raw(28928), pitch: Fx::from_raw(946), speed: Fx::from_raw(39350), reaction: Fx::from_raw(26582), aggression: Fx::from_raw(16916), tempo: Fx::from_raw(35323), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62445, plausible: 64114, reads: 57075, total: 60982,
        description: "medium, sharp-eyed, feels the floor, follows scent, long tail, limbless",
    },
    // Great Wood | huge/hunt/charge | huge, sharp-eyed, hears you move, 2 legged segments, long-legged, burrows | fit 0.758 plausible 0.961 reads 0.982 total 0.887
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39960), girth: Fx::from_raw(17672) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(40628), mass: Fx::from_raw(35992), pitch: Fx::from_raw(0), speed: Fx::from_raw(18302), reaction: Fx::from_raw(26084), aggression: Fx::from_raw(45569), tempo: Fx::from_raw(25842), guard: Fx::from_raw(13878) },
                form: Form { trunk: 2, burrow: Burrow::Always, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49645, plausible: 63004, reads: 64370, total: 58138,
        description: "huge, sharp-eyed, hears you move, 2 legged segments, long-legged, burrows",
    },
    // Great Wood | tiny/hunt/armour | tiny, sharp-eyed, feels the floor, broad, long tail, hooves, rolls into a ball, armoured, drawn to light | fit 0.802 plausible 0.955 reads 0.936 total 0.887
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25073), girth: Fx::from_raw(42755) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49415), girth: Fx::from_raw(2262) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(2437), mass: Fx::from_raw(44440), pitch: Fx::from_raw(728), speed: Fx::from_raw(19779), reaction: Fx::from_raw(27627), aggression: Fx::from_raw(34577), tempo: Fx::from_raw(20149), guard: Fx::from_raw(11639) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52567, plausible: 62556, reads: 61312, total: 58125,
        description: "tiny, sharp-eyed, feels the floor, broad, long tail, hooves, rolls into a ball, armoured, drawn to light",
    },
    // Great Wood | small/browse/charge | small, sharp-eyed, feels the floor, eight-legged, long tail, hooves | fit 0.854 plausible 0.909 reads 0.894 total 0.882
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38060), girth: Fx::from_raw(24217) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37682), girth: Fx::from_raw(22892) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39011), girth: Fx::from_raw(22281) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22278), girth: Fx::from_raw(38895) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(10266), mass: Fx::from_raw(35027), pitch: Fx::from_raw(1725), speed: Fx::from_raw(45228), reaction: Fx::from_raw(27908), aggression: Fx::from_raw(17584), tempo: Fx::from_raw(19456), guard: Fx::from_raw(21422) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55950, plausible: 59594, reads: 58602, total: 57789,
        description: "small, sharp-eyed, feels the floor, eight-legged, long tail, hooves",
    },
    // Great Wood | large/scavenge/ranged | large, sharp-eyed, four-legged, flies, spits, eats the fallen, drawn to light | fit 0.701 plausible 0.984 reads 0.935 total 0.854
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31887), girth: Fx::from_raw(28198) }),
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(65536), girth: Fx::from_raw(12614) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30061), girth: Fx::from_raw(25774) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29476), mass: Fx::from_raw(25962), pitch: Fx::from_raw(648), speed: Fx::from_raw(39545), reaction: Fx::from_raw(32703), aggression: Fx::from_raw(33335), tempo: Fx::from_raw(42119), guard: Fx::from_raw(11401) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 45958, plausible: 64482, reads: 61287, total: 55954,
        description: "large, sharp-eyed, four-legged, flies, spits, eats the fallen, drawn to light",
    },
    // Great Wood | tiny/scavenge/swarm | tiny, a swarm of 97, sharp-eyed, feels the floor, eight-legged, long-legged, eats the fallen, drawn to light | fit 0.748 plausible 0.917 reads 0.871 total 0.833
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(47529), girth: Fx::from_raw(5171) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48050), girth: Fx::from_raw(11017) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51950), girth: Fx::from_raw(6737) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48117), girth: Fx::from_raw(5471) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(5169), mass: Fx::from_raw(36749), pitch: Fx::from_raw(1215), speed: Fx::from_raw(19585), reaction: Fx::from_raw(31742), aggression: Fx::from_raw(31237), tempo: Fx::from_raw(19895), guard: Fx::from_raw(18236) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 97, spread: Fx::from_raw(393216) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49040, plausible: 60127, reads: 57064, total: 54620,
        description: "tiny, a swarm of 97, sharp-eyed, feels the floor, eight-legged, long-legged, eats the fallen, drawn to light",
    },
    // Underfall | Lakestilts (stand-in) (medium/filter/flees) | medium, sharp-eyed, hears you move, two-legged, long-legged, swims and wades, bolts with its herd | fit 0.736 plausible 0.642 reads 0.623 total 0.673
    Bred {
        place: 0,
        name: "Lakestilts (stand-in)",
        cell: Cell { band: Band::Medium, feeding: Feeding::Filter, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52428), girth: Fx::from_raw(13107) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18350), mass: Fx::from_raw(13107), pitch: Fx::from_raw(0), speed: Fx::from_raw(39321), reaction: Fx::from_raw(39321), aggression: Fx::from_raw(13107), tempo: Fx::from_raw(32768), guard: Fx::from_raw(19660) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48213, plausible: 42055, reads: 40801, total: 44079,
        description: "medium, sharp-eyed, hears you move, two-legged, long-legged, swims and wades, bolts with its herd",
    },
    // Underfall | Brackenmaw (stand-in) (large/hunt/ambush) | large, sees in the dark, follows scent, four-legged, club tail, lies in wait, guards a den | fit 0.793 plausible 0.855 reads 0.887 total 0.841
    Bred {
        place: 0,
        name: "Brackenmaw (stand-in)",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Claw, length: Fx::from_raw(26214), girth: Fx::from_raw(32768) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Pad, length: Fx::from_raw(26214), girth: Fx::from_raw(32768) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Skin, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(38010), mass: Fx::from_raw(32768), pitch: Fx::from_raw(0), speed: Fx::from_raw(32768), reaction: Fx::from_raw(32768), aggression: Fx::from_raw(39321), tempo: Fx::from_raw(22937), guard: Fx::from_raw(19660) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(524288), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51983, plausible: 56035, reads: 58129, total: 55147,
        description: "large, sees in the dark, follows scent, four-legged, club tail, lies in wait, guards a den",
    },
];
