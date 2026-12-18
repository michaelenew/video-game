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
    Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, Lean, LimbPair,
    Magic, Medium, Mind, Minors, Organ, Role, Segments, Senses, Sliders, Stance, Swarm, Tail,
    TailTip, Tip,
};
use crate::fixed::Fx;

#[rustfmt::skip]
pub const TABLE: &[Bred] = &[
    // Underfall | tiny/scavenge/swarm | tiny, a swarm of 64, sees in the dark, hears you move, four-legged, long-legged, long tail, eats the fallen | fit 0.961 plausible 0.846 reads 0.776 total 0.867
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "carcass-fed mite swarm, in the carcass's lee",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48214), girth: Fx::from_raw(17767) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39620), girth: Fx::from_raw(16534) }),
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(2039), mass: Fx::from_raw(32344), pitch: Fx::from_raw(1698), speed: Fx::from_raw(45483), reaction: Fx::from_raw(31578), aggression: Fx::from_raw(36728), tempo: Fx::from_raw(40898), guard: Fx::from_raw(4436) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 64, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62985, plausible: 55424, reads: 50864, total: 56852,
        description: "tiny, a swarm of 64, sees in the dark, hears you move, four-legged, long-legged, long tail, eats the fallen",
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
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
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
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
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
                form: Form { trunk: 13, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 46074, plausible: 44238, reads: 61399, total: 50978,
        description: "medium, sharp-eyed, sees only what moves, feels the floor, 13 legged segments, low and flat, sucker feet, clings to walls and roof, rolls into a ball, drops on prey",
    },
    // Underfall | large/hunt/ambush | large, sees in the dark, eight-legged, long-legged, talons, swims and wades, lies in wait | fit 0.782 plausible 0.963 reads 0.912 total 0.873
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "deep-pool ambusher that pulls a body off the bank",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47255), girth: Fx::from_raw(8380) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52739), girth: Fx::from_raw(7824) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(51219), girth: Fx::from_raw(4403) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49299), girth: Fx::from_raw(6163) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(33097), mass: Fx::from_raw(36383), pitch: Fx::from_raw(1026), speed: Fx::from_raw(19612), reaction: Fx::from_raw(29407), aggression: Fx::from_raw(33969), tempo: Fx::from_raw(28534), guard: Fx::from_raw(16876) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51262, plausible: 63107, reads: 59777, total: 57203,
        description: "large, sees in the dark, eight-legged, long-legged, talons, swims and wades, lies in wait",
    },
    // Underfall | small/filter/swarm | small, a swarm of 70, sharp-eyed, feels the floor, hears you move, two-legged, long-legged, swims and wades, armoured, drawn to light | fit 0.855 plausible 0.632 reads 0.856 total 0.799
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Filter, mode: Mode::Swarm },
        want: "shallow-water filter feeder in the spray",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40469), girth: Fx::from_raw(8527) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(12359), mass: Fx::from_raw(40877), pitch: Fx::from_raw(1845), speed: Fx::from_raw(19656), reaction: Fx::from_raw(26955), aggression: Fx::from_raw(16979), tempo: Fx::from_raw(33379), guard: Fx::from_raw(7200) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 70, spread: Fx::from_raw(393216) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56001, plausible: 41402, reads: 56128, total: 52395,
        description: "small, a swarm of 70, sharp-eyed, feels the floor, hears you move, two-legged, long-legged, swims and wades, armoured, drawn to light",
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
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62574, plausible: 57503, reads: 61545, total: 60946,
        description: "large, sees in the dark, hears you move, broad, long tail, rolls into a ball, armoured, eats the fallen",
    },
    // Underfall | huge/scavenge/charge | huge, sees in the dark, hears you move, six-legged, long-legged, long tail, glows, eats the fallen | fit 0.940 plausible 0.892 reads 0.937 total 0.927
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47858), girth: Fx::from_raw(5449) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(54319), girth: Fx::from_raw(8033) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45951), girth: Fx::from_raw(7202) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(40313), mass: Fx::from_raw(35381), pitch: Fx::from_raw(0), speed: Fx::from_raw(22060), reaction: Fx::from_raw(26264), aggression: Fx::from_raw(34013), tempo: Fx::from_raw(24677), guard: Fx::from_raw(6792) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(46785), spit: false, magic: Magic::None },
            },
        fit: 61579, plausible: 58458, reads: 61379, total: 60728,
        description: "huge, sees in the dark, hears you move, six-legged, long-legged, long tail, glows, eats the fallen",
    },
    // Underfall | medium/scavenge/charge | medium, sees in the dark, feels the floor, hears you move, eight-legged, long tail, eats the fallen | fit 0.973 plausible 0.880 reads 0.859 total 0.910
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Claw, length: Fx::from_raw(22610), girth: Fx::from_raw(41094) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18415), girth: Fx::from_raw(35770) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16557), girth: Fx::from_raw(34677) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(21812), girth: Fx::from_raw(33141) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(16667), mass: Fx::from_raw(32953), pitch: Fx::from_raw(0), speed: Fx::from_raw(30705), reaction: Fx::from_raw(32405), aggression: Fx::from_raw(17317), tempo: Fx::from_raw(32311), guard: Fx::from_raw(11502) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 63766, plausible: 57673, reads: 56314, total: 59634,
        description: "medium, sees in the dark, feels the floor, hears you move, eight-legged, long tail, eats the fallen",
    },
    // Underfall | large/scavenge/ranged | large, sees in the dark, hears you move, 2 legged segments, long-legged, rolls into a ball, armoured, spits, eats the fallen | fit 0.945 plausible 0.771 reads 0.958 total 0.906
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51477), girth: Fx::from_raw(4326) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(39342), mass: Fx::from_raw(38719), pitch: Fx::from_raw(1169), speed: Fx::from_raw(19984), reaction: Fx::from_raw(24455), aggression: Fx::from_raw(42360), tempo: Fx::from_raw(19986), guard: Fx::from_raw(10954) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 61950, plausible: 50543, reads: 62812, total: 59399,
        description: "large, sees in the dark, hears you move, 2 legged segments, long-legged, rolls into a ball, armoured, spits, eats the fallen",
    },
    // Underfall | large/scavenge/charge | large, sharp-eyed, feels the floor, follows scent, four-legged, long-legged, flies, eats the fallen | fit 0.794 plausible 0.978 reads 0.951 total 0.895
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48967), girth: Fx::from_raw(5760) }),
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(62355), girth: Fx::from_raw(17399) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48100), girth: Fx::from_raw(10812) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30266), mass: Fx::from_raw(31976), pitch: Fx::from_raw(207), speed: Fx::from_raw(27487), reaction: Fx::from_raw(26678), aggression: Fx::from_raw(42421), tempo: Fx::from_raw(26933), guard: Fx::from_raw(5834) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52034, plausible: 64089, reads: 62331, total: 58651,
        description: "large, sharp-eyed, feels the floor, follows scent, four-legged, long-legged, flies, eats the fallen",
    },
    // Underfall | medium/scavenge/ranged | medium, sees in the dark, sees only what moves, four-legged, long tail, hooves, spits, eats the fallen | fit 0.940 plausible 0.899 reads 0.876 total 0.907
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23302), girth: Fx::from_raw(36661) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27177), girth: Fx::from_raw(42396) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20156), mass: Fx::from_raw(46213), pitch: Fx::from_raw(489), speed: Fx::from_raw(44561), reaction: Fx::from_raw(18220), aggression: Fx::from_raw(29067), tempo: Fx::from_raw(22661), guard: Fx::from_raw(26445) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 61604, plausible: 58932, reads: 57397, total: 59463,
        description: "medium, sees in the dark, sees only what moves, four-legged, long tail, hooves, spits, eats the fallen",
    },
    // Underfall | small/hunt/charge | small, sees in the dark, blade tail, limbless | fit 0.808 plausible 0.995 reads 0.910 total 0.890
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Blade, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(11132), mass: Fx::from_raw(31946), pitch: Fx::from_raw(440), speed: Fx::from_raw(30669), reaction: Fx::from_raw(26181), aggression: Fx::from_raw(41967), tempo: Fx::from_raw(33750), guard: Fx::from_raw(2805) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52929, plausible: 65214, reads: 59641, total: 58349,
        description: "small, sees in the dark, blade tail, limbless",
    },
    // Underfall | huge/hunt/armour | huge, sees in the dark, broad, long tail, rolls into a ball, armoured, drawn to light | fit 0.757 plausible 0.969 reads 0.979 total 0.888
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17112), girth: Fx::from_raw(30165) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14886), girth: Fx::from_raw(37263) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(49230), mass: Fx::from_raw(47430), pitch: Fx::from_raw(0), speed: Fx::from_raw(16884), reaction: Fx::from_raw(26045), aggression: Fx::from_raw(28668), tempo: Fx::from_raw(10178), guard: Fx::from_raw(20963) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49628, plausible: 63490, reads: 64148, total: 58175,
        description: "huge, sees in the dark, broad, long tail, rolls into a ball, armoured, drawn to light",
    },
    // Underfall | large/filter/charge | large, sees in the dark, four-legged, swims and wades | fit 0.903 plausible 0.901 reads 0.805 total 0.868
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Filter, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33265), girth: Fx::from_raw(17065) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26312), girth: Fx::from_raw(22166) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29615), mass: Fx::from_raw(30708), pitch: Fx::from_raw(18188), speed: Fx::from_raw(52749), reaction: Fx::from_raw(39517), aggression: Fx::from_raw(18081), tempo: Fx::from_raw(46181), guard: Fx::from_raw(8001) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59149, plausible: 59040, reads: 52730, total: 56875,
        description: "large, sees in the dark, four-legged, swims and wades",
    },
    // Underfall | tiny/hunt/ambush | tiny, sees in the dark, low and flat, rolls into a ball, armoured, lies in wait | fit 0.809 plausible 0.892 reads 0.865 total 0.849
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(10568), girth: Fx::from_raw(29967) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(7118), girth: Fx::from_raw(29967) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(8496), girth: Fx::from_raw(31992) }),
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(5174), mass: Fx::from_raw(46008), pitch: Fx::from_raw(0), speed: Fx::from_raw(21191), reaction: Fx::from_raw(34107), aggression: Fx::from_raw(13635), tempo: Fx::from_raw(34490), guard: Fx::from_raw(35705) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 53019, plausible: 58447, reads: 56681, total: 55657,
        description: "tiny, sees in the dark, low and flat, rolls into a ball, armoured, lies in wait",
    },
    // Underfall | huge/hunt/ambush | huge, sharp-eyed, feels the floor, 6 legged segments, low and flat, hooves, rolls into a ball, armoured, lies in wait | fit 0.726 plausible 0.892 reads 0.947 total 0.845
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(18624), girth: Fx::from_raw(37307) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(39889), mass: Fx::from_raw(42133), pitch: Fx::from_raw(360), speed: Fx::from_raw(20811), reaction: Fx::from_raw(27259), aggression: Fx::from_raw(28955), tempo: Fx::from_raw(20097), guard: Fx::from_raw(10337) },
                form: Form { trunk: 6, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 47571, plausible: 58441, reads: 62069, total: 55362,
        description: "huge, sharp-eyed, feels the floor, 6 legged segments, low and flat, hooves, rolls into a ball, armoured, lies in wait",
    },
    // Underfall | huge/filter/armour | huge, sharp-eyed, feels the floor, hears you move, 5 legged segments, long-legged, swims and wades, rolls into a ball, armoured | fit 0.849 plausible 0.851 reads 0.863 total 0.854
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Filter, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44365), girth: Fx::from_raw(10858) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(44860), mass: Fx::from_raw(42604), pitch: Fx::from_raw(0), speed: Fx::from_raw(20934), reaction: Fx::from_raw(25631), aggression: Fx::from_raw(15876), tempo: Fx::from_raw(32490), guard: Fx::from_raw(13164) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Both, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55643, plausible: 55778, reads: 56550, total: 55994,
        description: "huge, sharp-eyed, feels the floor, hears you move, 5 legged segments, long-legged, swims and wades, rolls into a ball, armoured",
    },
    // Underfall | large/graze/flees | large, sees in the dark, two-legged, long tail, shuns light, bolts with its herd | fit 0.733 plausible 0.781 reads 0.943 total 0.818
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Feather, length: Fx::from_raw(21139), girth: Fx::from_raw(38949) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(39069), mass: Fx::from_raw(40975), pitch: Fx::from_raw(0), speed: Fx::from_raw(39437), reaction: Fx::from_raw(26892), aggression: Fx::from_raw(17423), tempo: Fx::from_raw(19368), guard: Fx::from_raw(28206) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48032, plausible: 51162, reads: 61809, total: 53636,
        description: "large, sees in the dark, two-legged, long tail, shuns light, bolts with its herd",
    },
    // Underfall | medium/filter/charge | medium, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, long tail, lives in the water, armoured | fit 0.991 plausible 0.568 reads 0.811 total 0.822
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Filter, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30488), girth: Fx::from_raw(25147) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31584), girth: Fx::from_raw(24871) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22387), girth: Fx::from_raw(35234) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(16555), mass: Fx::from_raw(33642), pitch: Fx::from_raw(92), speed: Fx::from_raw(42650), reaction: Fx::from_raw(28833), aggression: Fx::from_raw(16571), tempo: Fx::from_raw(44548), guard: Fx::from_raw(21399) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Water, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 64943, plausible: 37231, reads: 53175, total: 53896,
        description: "medium, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, long tail, lives in the water, armoured",
    },
    // Underfall | large/hunt/armour | large, sees in the dark, follows scent, two-legged, long-legged, armoured, glows | fit 0.796 plausible 0.718 reads 0.901 total 0.813
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(46468), girth: Fx::from_raw(7720) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(35361), mass: Fx::from_raw(32596), pitch: Fx::from_raw(8712), speed: Fx::from_raw(20181), reaction: Fx::from_raw(56604), aggression: Fx::from_raw(42923), tempo: Fx::from_raw(57594), guard: Fx::from_raw(40301) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(31105), spit: false, magic: Magic::None },
            },
        fit: 52165, plausible: 47062, reads: 59078, total: 53308,
        description: "large, sees in the dark, follows scent, two-legged, long-legged, armoured, glows",
    },
    // Underfall | large/browse/ambush | large, sharp-eyed, sees only what moves, feels the floor, follows scent, eight-legged, long-legged, long tail, hooves, lies in wait, drawn to light | fit 0.824 plausible 0.768 reads 0.905 total 0.839
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41484), girth: Fx::from_raw(21896) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37131), girth: Fx::from_raw(20677) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38178), girth: Fx::from_raw(17371) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(19569), girth: Fx::from_raw(37551) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(32598), mass: Fx::from_raw(36348), pitch: Fx::from_raw(1983), speed: Fx::from_raw(43214), reaction: Fx::from_raw(24118), aggression: Fx::from_raw(16970), tempo: Fx::from_raw(19419), guard: Fx::from_raw(13089) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 54017, plausible: 50357, reads: 59331, total: 54961,
        description: "large, sharp-eyed, sees only what moves, feels the floor, follows scent, eight-legged, long-legged, long tail, hooves, lies in wait, drawn to light",
    },
    // Underfall | medium/browse/flees | medium, sees in the dark, feels the floor, follows scent, two-legged, long tail, armoured, bolts with its herd | fit 0.865 plausible 0.755 reads 0.827 total 0.824
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31625), girth: Fx::from_raw(17119) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(25576), mass: Fx::from_raw(28028), pitch: Fx::from_raw(22776), speed: Fx::from_raw(35053), reaction: Fx::from_raw(33733), aggression: Fx::from_raw(35865), tempo: Fx::from_raw(44624), guard: Fx::from_raw(11190) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56692, plausible: 49483, reads: 54225, total: 54026,
        description: "medium, sees in the dark, feels the floor, follows scent, two-legged, long tail, armoured, bolts with its herd",
    },
    // Underfall | medium/scavenge/armour | medium, sees in the dark, feels the floor, hears you move, two-legged, long tail, armoured, glows, guards a den, eats the fallen, runs from the large | fit 0.951 plausible 0.691 reads 0.738 total 0.811
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Raptorial, tip: Tip::Blade, length: Fx::from_raw(34425), girth: Fx::from_raw(11923) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(17560), girth: Fx::from_raw(22714) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17875), mass: Fx::from_raw(23392), pitch: Fx::from_raw(37467), speed: Fx::from_raw(45402), reaction: Fx::from_raw(37523), aggression: Fx::from_raw(45650), tempo: Fx::from_raw(46155), guard: Fx::from_raw(46015) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(327680), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(48661), spit: false, magic: Magic::None },
            },
        fit: 62298, plausible: 45257, reads: 48367, total: 53161,
        description: "medium, sees in the dark, feels the floor, hears you move, two-legged, long tail, armoured, glows, guards a den, eats the fallen, runs from the large",
    },
    // Underfall | medium/filter/ambush | medium, sees in the dark, feels the floor, six-legged, long-legged, swims and wades, lies in wait | fit 0.910 plausible 0.520 reads 0.888 total 0.805
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Filter, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41782), girth: Fx::from_raw(17499) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45946), girth: Fx::from_raw(20947) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31964), girth: Fx::from_raw(25751) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(21779), mass: Fx::from_raw(33905), pitch: Fx::from_raw(1289), speed: Fx::from_raw(41358), reaction: Fx::from_raw(26224), aggression: Fx::from_raw(17396), tempo: Fx::from_raw(23687), guard: Fx::from_raw(7689) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59670, plausible: 34063, reads: 58168, total: 52742,
        description: "medium, sees in the dark, feels the floor, six-legged, long-legged, swims and wades, lies in wait",
    },
    // Underfall | tiny/graze/swarm | tiny, a swarm of 220, sees in the dark, follows scent, six-legged, long tail, burrows | fit 0.621 plausible 0.908 reads 0.887 total 0.786
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17250), girth: Fx::from_raw(38163) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16521), girth: Fx::from_raw(40690) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27156), girth: Fx::from_raw(31231) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(1417), mass: Fx::from_raw(39120), pitch: Fx::from_raw(235), speed: Fx::from_raw(31862), reaction: Fx::from_raw(19472), aggression: Fx::from_raw(16962), tempo: Fx::from_raw(45017), guard: Fx::from_raw(31649) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 220, spread: Fx::from_raw(262144) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 40726, plausible: 59501, reads: 58150, total: 51518,
        description: "tiny, a swarm of 220, sees in the dark, follows scent, six-legged, long tail, burrows",
    },
    // Underfall | medium/browse/ranged | medium, sees in the dark, two-legged, low and flat, stinging tail, spits, lies in wait, runs from the large | fit 0.855 plausible 0.595 reads 0.802 total 0.771
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25337), girth: Fx::from_raw(27480) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Sting, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(26566), mass: Fx::from_raw(24292), pitch: Fx::from_raw(1293), speed: Fx::from_raw(42969), reaction: Fx::from_raw(39839), aggression: Fx::from_raw(19889), tempo: Fx::from_raw(43384), guard: Fx::from_raw(7437) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 56004, plausible: 39023, reads: 52552, total: 50550,
        description: "medium, sees in the dark, two-legged, low and flat, stinging tail, spits, lies in wait, runs from the large",
    },
    // Underfall | tiny/graze/ranged | tiny, sharp-eyed, feels the floor, hears you move, two-legged, blade tail, hooves, armoured, spits, bolts with its herd | fit 0.737 plausible 0.651 reads 0.888 total 0.768
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20452), girth: Fx::from_raw(40260) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(1383), mass: Fx::from_raw(42303), pitch: Fx::from_raw(800), speed: Fx::from_raw(19109), reaction: Fx::from_raw(30161), aggression: Fx::from_raw(25297), tempo: Fx::from_raw(23043), guard: Fx::from_raw(3194) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 48276, plausible: 42684, reads: 58205, total: 50353,
        description: "tiny, sharp-eyed, feels the floor, hears you move, two-legged, blade tail, hooves, armoured, spits, bolts with its herd",
    },
    // Underfall | large/browse/charge | large, two-legged, long tail, armoured | fit 0.586 plausible 0.933 reads 0.891 total 0.780
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(21489), girth: Fx::from_raw(25593) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30376), mass: Fx::from_raw(30792), pitch: Fx::from_raw(27940), speed: Fx::from_raw(43620), reaction: Fx::from_raw(34036), aggression: Fx::from_raw(18073), tempo: Fx::from_raw(45765), guard: Fx::from_raw(10311) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Perfect, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 38414, plausible: 61154, reads: 58408, total: 51096,
        description: "large, two-legged, long tail, armoured",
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
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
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
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59311, plausible: 63380, reads: 56258, total: 59259,
        description: "huge, sharp-eyed, feels the floor, 4 legged segments, low and flat, rolls into a ball, armoured",
    },
    // Great Wood | small/hunt/ranged | small, sharp-eyed, feels the floor, follows scent, six-legged, long-legged, long tail, spits | fit 0.813 plausible 0.922 reads 0.898 total 0.870
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "branch-dwelling spitter that hits a body on a limb from above",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37179), girth: Fx::from_raw(18333) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42352), girth: Fx::from_raw(20250) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37143), girth: Fx::from_raw(13688) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(9028), mass: Fx::from_raw(33191), pitch: Fx::from_raw(6), speed: Fx::from_raw(28045), reaction: Fx::from_raw(33426), aggression: Fx::from_raw(39124), tempo: Fx::from_raw(30710), guard: Fx::from_raw(10304) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 53252, plausible: 60446, reads: 58844, total: 57007,
        description: "small, sharp-eyed, feels the floor, follows scent, six-legged, long-legged, long tail, spits",
    },
    // Great Wood | small/scavenge/swarm | small, a swarm of 96, sharp-eyed, follows scent, long tail, limbless, armoured, eats the fallen | fit 0.742 plausible 0.979 reads 0.884 total 0.851
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "leaf-litter and deadwood swarm on fallen crown debris",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(6264), mass: Fx::from_raw(34494), pitch: Fx::from_raw(0), speed: Fx::from_raw(21388), reaction: Fx::from_raw(25052), aggression: Fx::from_raw(46195), tempo: Fx::from_raw(45233), guard: Fx::from_raw(3311) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 96, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48606, plausible: 64154, reads: 57958, total: 55766,
        description: "small, a swarm of 96, sharp-eyed, follows scent, long tail, limbless, armoured, eats the fallen",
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
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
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
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 59446, plausible: 63702, reads: 61155, total: 61108,
        description: "large, sharp-eyed, follows scent, four-legged, long tail, hooves, spits",
    },
    // Great Wood | medium/graze/flees | medium, sharp-eyed, feels the floor, hears you move, six-legged, long-legged, runs from the large | fit 0.953 plausible 0.930 reads 0.880 total 0.922
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46263), girth: Fx::from_raw(14566) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(44933), girth: Fx::from_raw(13080) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43788), girth: Fx::from_raw(13936) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(27754), mass: Fx::from_raw(35148), pitch: Fx::from_raw(1183), speed: Fx::from_raw(20645), reaction: Fx::from_raw(29601), aggression: Fx::from_raw(13882), tempo: Fx::from_raw(33556), guard: Fx::from_raw(19549) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62424, plausible: 60971, reads: 57667, total: 60395,
        description: "medium, sharp-eyed, feels the floor, hears you move, six-legged, long-legged, runs from the large",
    },
    // Great Wood | medium/graze/charge | medium, sharp-eyed, feels the floor, hears you move, 5 legged segments, long-legged, burrows | fit 0.925 plausible 0.903 reads 0.919 total 0.917
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51542), girth: Fx::from_raw(5334) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(27893), mass: Fx::from_raw(39339), pitch: Fx::from_raw(685), speed: Fx::from_raw(18868), reaction: Fx::from_raw(24280), aggression: Fx::from_raw(17057), tempo: Fx::from_raw(43775), guard: Fx::from_raw(7464) },
                form: Form { trunk: 5, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 60636, plausible: 59183, reads: 60200, total: 60120,
        description: "medium, sharp-eyed, feels the floor, hears you move, 5 legged segments, long-legged, burrows",
    },
    // Great Wood | large/graze/ambush | large, sharp-eyed, follows scent, 2 legged segments, rolls into a ball, armoured, lies in wait | fit 0.907 plausible 0.875 reads 0.941 total 0.911
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32525), girth: Fx::from_raw(25207) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(36453), mass: Fx::from_raw(42478), pitch: Fx::from_raw(193), speed: Fx::from_raw(21908), reaction: Fx::from_raw(26264), aggression: Fx::from_raw(28114), tempo: Fx::from_raw(27314), guard: Fx::from_raw(23605) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59425, plausible: 57375, reads: 61691, total: 59705,
        description: "large, sharp-eyed, follows scent, 2 legged segments, rolls into a ball, armoured, lies in wait",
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
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52567, plausible: 62556, reads: 61312, total: 58125,
        description: "tiny, sharp-eyed, feels the floor, broad, long tail, hooves, rolls into a ball, armoured, drawn to light",
    },
    // Great Wood | small/graze/charge | small, sharp-eyed, feels the floor, hears you move, four-legged, flies, drawn to light | fit 0.955 plausible 0.852 reads 0.831 total 0.886
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Blade, length: Fx::from_raw(38383), girth: Fx::from_raw(21119) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35067), girth: Fx::from_raw(21072) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38840), girth: Fx::from_raw(17606) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(12336), mass: Fx::from_raw(29515), pitch: Fx::from_raw(549), speed: Fx::from_raw(36997), reaction: Fx::from_raw(26857), aggression: Fx::from_raw(18209), tempo: Fx::from_raw(39310), guard: Fx::from_raw(4912) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62573, plausible: 55809, reads: 54445, total: 58037,
        description: "small, sharp-eyed, feels the floor, hears you move, four-legged, flies, drawn to light",
    },
    // Great Wood | large/graze/charge | large, sharp-eyed, feels the floor, follows scent, two-legged, long-legged, long tail, drawn to light | fit 0.948 plausible 0.658 reads 0.955 total 0.878
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50175), girth: Fx::from_raw(5028) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33436), mass: Fx::from_raw(34608), pitch: Fx::from_raw(695), speed: Fx::from_raw(23740), reaction: Fx::from_raw(22591), aggression: Fx::from_raw(19027), tempo: Fx::from_raw(31748), guard: Fx::from_raw(12298) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62107, plausible: 43154, reads: 62597, total: 57540,
        description: "large, sharp-eyed, feels the floor, follows scent, two-legged, long-legged, long tail, drawn to light",
    },
    // Great Wood | huge/graze/ranged | huge, sharp-eyed, feels the floor, broad, hooves, rolls into a ball, armoured, spits | fit 0.833 plausible 0.872 reads 0.940 total 0.880
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(28790), girth: Fx::from_raw(32083) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(28043), girth: Fx::from_raw(51542) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(49615), mass: Fx::from_raw(35380), pitch: Fx::from_raw(473), speed: Fx::from_raw(32737), reaction: Fx::from_raw(33250), aggression: Fx::from_raw(18862), tempo: Fx::from_raw(31691), guard: Fx::from_raw(21021) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 54606, plausible: 57118, reads: 61603, total: 57682,
        description: "huge, sharp-eyed, feels the floor, broad, hooves, rolls into a ball, armoured, spits",
    },
    // Great Wood | tiny/graze/ambush | tiny, sharp-eyed, follows scent, two-legged, long-legged, burrows, lies in wait, drawn to light | fit 0.905 plausible 0.721 reads 0.925 total 0.866
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(48663), girth: Fx::from_raw(6817) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(4407), mass: Fx::from_raw(40486), pitch: Fx::from_raw(0), speed: Fx::from_raw(19106), reaction: Fx::from_raw(27679), aggression: Fx::from_raw(17298), tempo: Fx::from_raw(28677), guard: Fx::from_raw(7538) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59290, plausible: 47224, reads: 60613, total: 56736,
        description: "tiny, sharp-eyed, follows scent, two-legged, long-legged, burrows, lies in wait, drawn to light",
    },
    // Great Wood | small/hunt/ambush | small, sharp-eyed, follows scent, 13 legged segments, long-legged, lies in wait | fit 0.800 plausible 0.965 reads 0.865 total 0.864
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49668), girth: Fx::from_raw(9159) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(8755), mass: Fx::from_raw(40176), pitch: Fx::from_raw(0), speed: Fx::from_raw(20292), reaction: Fx::from_raw(32024), aggression: Fx::from_raw(39471), tempo: Fx::from_raw(30011), guard: Fx::from_raw(18014) },
                form: Form { trunk: 13, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52460, plausible: 63272, reads: 56681, total: 56640,
        description: "small, sharp-eyed, follows scent, 13 legged segments, long-legged, lies in wait",
    },
    // Great Wood | huge/graze/charge | huge, sharp-eyed, follows scent, two-legged, long tail, talons, flies | fit 0.905 plausible 0.762 reads 0.870 total 0.857
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(60126), girth: Fx::from_raw(16457) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(24830), girth: Fx::from_raw(31788) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(39741), mass: Fx::from_raw(29573), pitch: Fx::from_raw(0), speed: Fx::from_raw(44234), reaction: Fx::from_raw(34492), aggression: Fx::from_raw(16749), tempo: Fx::from_raw(45802), guard: Fx::from_raw(18531) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59322, plausible: 49930, reads: 57040, total: 56175,
        description: "huge, sharp-eyed, follows scent, two-legged, long tail, talons, flies",
    },
    // Great Wood | medium/hunt/ranged | medium, sharp-eyed, hears you move, low and flat, long tail, rolls into a ball, armoured, spits | fit 0.791 plausible 0.918 reads 0.869 total 0.850
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(11590), girth: Fx::from_raw(33623) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(9959), girth: Fx::from_raw(32647) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(24938), mass: Fx::from_raw(38467), pitch: Fx::from_raw(85), speed: Fx::from_raw(29034), reaction: Fx::from_raw(31134), aggression: Fx::from_raw(32872), tempo: Fx::from_raw(39252), guard: Fx::from_raw(25412) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 51845, plausible: 60192, reads: 56972, total: 55726,
        description: "medium, sharp-eyed, hears you move, low and flat, long tail, rolls into a ball, armoured, spits",
    },
    // Great Wood | tiny/hunt/ambush | tiny, sharp-eyed, feels the floor, 5 legged segments, broad, hooves, rolls into a ball, armoured, lies in wait | fit 0.802 plausible 0.885 reads 0.865 total 0.845
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22218), girth: Fx::from_raw(36217) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(3741), mass: Fx::from_raw(42056), pitch: Fx::from_raw(0), speed: Fx::from_raw(20931), reaction: Fx::from_raw(26638), aggression: Fx::from_raw(31033), tempo: Fx::from_raw(19711), guard: Fx::from_raw(5079) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52548, plausible: 58016, reads: 56681, total: 55361,
        description: "tiny, sharp-eyed, feels the floor, 5 legged segments, broad, hooves, rolls into a ball, armoured, lies in wait",
    },
    // Great Wood | tiny/graze/swarm | tiny, a swarm of 220, sees in the dark, follows scent, six-legged, long tail, burrows | fit 0.749 plausible 0.908 reads 0.887 total 0.837
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17250), girth: Fx::from_raw(38163) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16521), girth: Fx::from_raw(40690) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27156), girth: Fx::from_raw(31231) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(1417), mass: Fx::from_raw(39120), pitch: Fx::from_raw(235), speed: Fx::from_raw(31862), reaction: Fx::from_raw(19472), aggression: Fx::from_raw(16962), tempo: Fx::from_raw(45017), guard: Fx::from_raw(31649) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 220, spread: Fx::from_raw(262144) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49059, plausible: 59501, reads: 58150, total: 54851,
        description: "tiny, a swarm of 220, sees in the dark, follows scent, six-legged, long tail, burrows",
    },
    // Great Wood | tiny/graze/ranged | tiny, sharp-eyed, feels the floor, hears you move, two-legged, blade tail, hooves, armoured, spits, bolts with its herd | fit 0.955 plausible 0.651 reads 0.888 total 0.856
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20452), girth: Fx::from_raw(40260) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(1383), mass: Fx::from_raw(42303), pitch: Fx::from_raw(800), speed: Fx::from_raw(19109), reaction: Fx::from_raw(30161), aggression: Fx::from_raw(25297), tempo: Fx::from_raw(23043), guard: Fx::from_raw(3194) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 62615, plausible: 42684, reads: 58205, total: 56088,
        description: "tiny, sharp-eyed, feels the floor, hears you move, two-legged, blade tail, hooves, armoured, spits, bolts with its herd",
    },
    // Great Wood | large/hunt/ranged | large, sharp-eyed, follows scent, broad, long tail, hooves, rolls into a ball, armoured, spits | fit 0.768 plausible 0.885 reads 0.967 total 0.867
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Feather, length: Fx::from_raw(29845), girth: Fx::from_raw(25159) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(17963), girth: Fx::from_raw(42101) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(39123), mass: Fx::from_raw(38779), pitch: Fx::from_raw(99), speed: Fx::from_raw(23971), reaction: Fx::from_raw(31443), aggression: Fx::from_raw(36630), tempo: Fx::from_raw(22142), guard: Fx::from_raw(13463) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 50336, plausible: 57991, reads: 63351, total: 56805,
        description: "large, sharp-eyed, follows scent, broad, long tail, hooves, rolls into a ball, armoured, spits",
    },
    // Great Wood | medium/hunt/ambush | medium, sharp-eyed, feels the floor, 2 legged segments, long-legged, hooves, armoured, lies in wait | fit 0.797 plausible 0.984 reads 0.863 total 0.866
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(46266), girth: Fx::from_raw(8387) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17809), mass: Fx::from_raw(41727), pitch: Fx::from_raw(0), speed: Fx::from_raw(19501), reaction: Fx::from_raw(27099), aggression: Fx::from_raw(18360), tempo: Fx::from_raw(33566), guard: Fx::from_raw(13958) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52200, plausible: 64459, reads: 56548, total: 56786,
        description: "medium, sharp-eyed, feels the floor, 2 legged segments, long-legged, hooves, armoured, lies in wait",
    },
    // Great Wood | huge/browse/charge | huge, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, low and flat, long tail, sucker feet, talons, flies | fit 0.835 plausible 0.688 reads 0.904 total 0.822
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Sucker, length: Fx::from_raw(65536), girth: Fx::from_raw(15850) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(22238), girth: Fx::from_raw(27948) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(41258), mass: Fx::from_raw(25098), pitch: Fx::from_raw(1531), speed: Fx::from_raw(36647), reaction: Fx::from_raw(44426), aggression: Fx::from_raw(16650), tempo: Fx::from_raw(45810), guard: Fx::from_raw(8244) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 54693, plausible: 45072, reads: 59225, total: 53873,
        description: "huge, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, low and flat, long tail, sucker feet, talons, flies",
    },
    // Great Wood | large/browse/ambush | large, sharp-eyed, hears you move, two-legged, stinging tail, lies in wait | fit 0.832 plausible 0.749 reads 0.833 total 0.812
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25023), girth: Fx::from_raw(29891) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Sting, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32729), mass: Fx::from_raw(35810), pitch: Fx::from_raw(251), speed: Fx::from_raw(47080), reaction: Fx::from_raw(18708), aggression: Fx::from_raw(16690), tempo: Fx::from_raw(44063), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 54523, plausible: 49119, reads: 54605, total: 53200,
        description: "large, sharp-eyed, hears you move, two-legged, stinging tail, lies in wait",
    },
    // Great Wood | tiny/hunt/swarm | tiny, a swarm of 63, sharp-eyed, follows scent, four-legged, long-legged, spits, lies in wait | fit 0.802 plausible 0.907 reads 0.836 total 0.840
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46407), girth: Fx::from_raw(9471) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49671), girth: Fx::from_raw(6299) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(4578), mass: Fx::from_raw(37545), pitch: Fx::from_raw(1853), speed: Fx::from_raw(17957), reaction: Fx::from_raw(33940), aggression: Fx::from_raw(23288), tempo: Fx::from_raw(32135), guard: Fx::from_raw(6713) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 63, spread: Fx::from_raw(262144) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 52537, plausible: 59456, reads: 54812, total: 55063,
        description: "tiny, a swarm of 63, sharp-eyed, follows scent, four-legged, long-legged, spits, lies in wait",
    },
    // Great Wood | large/scavenge/ranged | large, sharp-eyed, hears you move, six-legged, stinging tail, hooves, glows, spits, eats the fallen | fit 0.687 plausible 0.910 reads 0.950 total 0.835
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22845), girth: Fx::from_raw(38254) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18875), girth: Fx::from_raw(36225) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22030), girth: Fx::from_raw(34806) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Sting, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33075), mass: Fx::from_raw(41749), pitch: Fx::from_raw(0), speed: Fx::from_raw(37287), reaction: Fx::from_raw(27244), aggression: Fx::from_raw(18155), tempo: Fx::from_raw(32693), guard: Fx::from_raw(22836) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(46817), spit: true, magic: Magic::None },
            },
        fit: 45025, plausible: 59647, reads: 62231, total: 54702,
        description: "large, sharp-eyed, hears you move, six-legged, stinging tail, hooves, glows, spits, eats the fallen",
    },
    // Great Wood | small/browse/flees | small, sharp-eyed, follows scent, four-legged, long tail, drawn to light, bolts with its herd | fit 0.853 plausible 0.938 reads 0.725 total 0.829
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(27911), girth: Fx::from_raw(25126) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26286), girth: Fx::from_raw(29951) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(12003), mass: Fx::from_raw(23799), pitch: Fx::from_raw(1891), speed: Fx::from_raw(47772), reaction: Fx::from_raw(43048), aggression: Fx::from_raw(19129), tempo: Fx::from_raw(47678), guard: Fx::from_raw(5469) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55899, plausible: 61475, reads: 47523, total: 54361,
        description: "small, sharp-eyed, follows scent, four-legged, long tail, drawn to light, bolts with its herd",
    },
    // Great Wood | large/hunt/armour | large, sharp-eyed, follows scent, two-legged, long-legged, armoured, glows | fit 0.765 plausible 0.672 reads 0.899 total 0.789
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(46784), girth: Fx::from_raw(8668) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(35466), mass: Fx::from_raw(27147), pitch: Fx::from_raw(13154), speed: Fx::from_raw(22564), reaction: Fx::from_raw(55591), aggression: Fx::from_raw(41195), tempo: Fx::from_raw(54185), guard: Fx::from_raw(39847) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(31105), spit: false, magic: Magic::None },
            },
        fit: 50156, plausible: 44058, reads: 58904, total: 51693,
        description: "large, sharp-eyed, follows scent, two-legged, long-legged, armoured, glows",
    },
    // Great Wood | small/scavenge/ambush | small, sharp-eyed, follows scent, four-legged, hooves, armoured, lies in wait, eats the fallen | fit 0.747 plausible 0.720 reads 0.854 total 0.778
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Claw, length: Fx::from_raw(28906), girth: Fx::from_raw(35633) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Stub, tip: Tip::Hoof, length: Fx::from_raw(16141), girth: Fx::from_raw(36948) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9239), mass: Fx::from_raw(41281), pitch: Fx::from_raw(0), speed: Fx::from_raw(19711), reaction: Fx::from_raw(26946), aggression: Fx::from_raw(32519), tempo: Fx::from_raw(21895), guard: Fx::from_raw(20336) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48976, plausible: 47194, reads: 55999, total: 50988,
        description: "small, sharp-eyed, follows scent, four-legged, hooves, armoured, lies in wait, eats the fallen",
    },
    // Great Wood | medium/scavenge/ambush | medium, sharp-eyed, hears you move, two-legged, long tail, burrows, lies in wait, eats the fallen, bolts with its herd | fit 0.737 plausible 0.590 reads 0.887 total 0.753
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29610), girth: Fx::from_raw(16312) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18951), mass: Fx::from_raw(26927), pitch: Fx::from_raw(12143), speed: Fx::from_raw(47342), reaction: Fx::from_raw(39588), aggression: Fx::from_raw(40216), tempo: Fx::from_raw(45405), guard: Fx::from_raw(5285) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48310, plausible: 38685, reads: 58138, total: 49343,
        description: "medium, sharp-eyed, hears you move, two-legged, long tail, burrows, lies in wait, eats the fallen, bolts with its herd",
    },
    // Great Wood | medium/hunt/armour | medium, sharp-eyed, sees only what moves, four-legged, armoured, guards a den | fit 0.656 plausible 0.918 reads 0.769 total 0.761
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Raptorial, tip: Tip::Blade, length: Fx::from_raw(40001), girth: Fx::from_raw(11096) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(19501), girth: Fx::from_raw(19126) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(23316), girth: Fx::from_raw(13353) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(25611), mass: Fx::from_raw(21406), pitch: Fx::from_raw(49221), speed: Fx::from_raw(44441), reaction: Fx::from_raw(63731), aggression: Fx::from_raw(44234), tempo: Fx::from_raw(47456), guard: Fx::from_raw(44441) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(917504), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 42965, plausible: 60172, reads: 50395, total: 49867,
        description: "medium, sharp-eyed, sees only what moves, four-legged, armoured, guards a den",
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
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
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
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(524288), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51983, plausible: 56035, reads: 58129, total: 55147,
        description: "large, sees in the dark, follows scent, four-legged, club tail, lies in wait, guards a den",
    },
];
