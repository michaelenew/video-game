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
    // Underfall | tiny/scavenge/swarm | tiny, a swarm of 168, sees in the dark, armoured, eats the fallen | fit 0.936 plausible 0.960 reads 1.000 total 0.965
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "carcass-fed mite swarm, in the carcass's lee",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Talon, length: Fx::from_raw(18974), girth: Fx::from_raw(42687) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(18974), girth: Fx::from_raw(41611) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(18588), girth: Fx::from_raw(40590) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(3956), mass: Fx::from_raw(52440), pitch: Fx::from_raw(720), speed: Fx::from_raw(18885), reaction: Fx::from_raw(7535), aggression: Fx::from_raw(15805), tempo: Fx::from_raw(20221), guard: Fx::from_raw(27077) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 168, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61374, plausible: 62916, reads: 65536, total: 63216,
        description: "tiny, a swarm of 168, sees in the dark, armoured, eats the fallen",
    },
    // Underfall | small/scavenge/flees | small, sees in the dark, armoured, eats the fallen, bolts with its herd | fit 0.936 plausible 0.923 reads 1.000 total 0.955
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "blind floor scavenger that works by touch and water",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Talon, length: Fx::from_raw(15020), girth: Fx::from_raw(37888) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(12887), girth: Fx::from_raw(35118) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(10423), mass: Fx::from_raw(48368), pitch: Fx::from_raw(260), speed: Fx::from_raw(19711), reaction: Fx::from_raw(34365), aggression: Fx::from_raw(26909), tempo: Fx::from_raw(19871), guard: Fx::from_raw(19871) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61353, plausible: 60494, reads: 65536, total: 62602,
        description: "small, sees in the dark, armoured, eats the fallen, bolts with its herd",
    },
    // Underfall | small/hunt/ambush | small, sees in the dark, hears you move, clings to walls and roof, drops on prey | fit 0.790 plausible 0.816 reads 0.940 total 0.849
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "wall clinger: holds the Lip face, ledges and chimney, drops on a passer-by",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(13366), girth: Fx::from_raw(32750) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(11088), girth: Fx::from_raw(32464) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(9733), mass: Fx::from_raw(34851), pitch: Fx::from_raw(83), speed: Fx::from_raw(20619), reaction: Fx::from_raw(39548), aggression: Fx::from_raw(38664), tempo: Fx::from_raw(36074), guard: Fx::from_raw(4909) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51801, plausible: 53465, reads: 61603, total: 55647,
        description: "small, sees in the dark, hears you move, clings to walls and roof, drops on prey",
    },
    // Underfall | medium/hunt/ambush | medium, sees in the dark, hears you move, clings to walls and roof, drops on prey | fit 0.785 plausible 0.902 reads 1.000 total 0.890
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "ceiling ambusher: hangs from the roof's crystals and drops",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(13330), girth: Fx::from_raw(35119) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(10642), girth: Fx::from_raw(31588) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(25174), mass: Fx::from_raw(40084), pitch: Fx::from_raw(171), speed: Fx::from_raw(19215), reaction: Fx::from_raw(40512), aggression: Fx::from_raw(37154), tempo: Fx::from_raw(47330), guard: Fx::from_raw(1843) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51454, plausible: 59116, reads: 65536, total: 58298,
        description: "medium, sees in the dark, hears you move, clings to walls and roof, drops on prey",
    },
    // Underfall | large/hunt/ambush | large, sharp-eyed, follows scent, lives in the water, lies in wait, drawn to light | fit 0.715 plausible 0.916 reads 1.000 total 0.865
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "deep-pool ambusher that pulls a body off the bank",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Fin, length: Fx::from_raw(23581), girth: Fx::from_raw(33512) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24075), girth: Fx::from_raw(28672) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32355), mass: Fx::from_raw(37831), pitch: Fx::from_raw(566), speed: Fx::from_raw(49508), reaction: Fx::from_raw(36425), aggression: Fx::from_raw(32053), tempo: Fx::from_raw(34812), guard: Fx::from_raw(16330) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Water, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 46837, plausible: 60017, reads: 65536, total: 56676,
        description: "large, sharp-eyed, follows scent, lives in the water, lies in wait, drawn to light",
    },
    // Underfall | small/filter/swarm | small, a swarm of 61, sees in the dark, feels the floor, swims and wades, rolls into a ball, armoured | fit 0.906 plausible 0.835 reads 1.000 total 0.921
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
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(19231), girth: Fx::from_raw(38913) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(21704), girth: Fx::from_raw(29952) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(12530), mass: Fx::from_raw(45860), pitch: Fx::from_raw(2008), speed: Fx::from_raw(28900), reaction: Fx::from_raw(25753), aggression: Fx::from_raw(15589), tempo: Fx::from_raw(32940), guard: Fx::from_raw(34518) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 61, spread: Fx::from_raw(327680) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59362, plausible: 54750, reads: 65536, total: 60369,
        description: "small, a swarm of 61, sees in the dark, feels the floor, swims and wades, rolls into a ball, armoured",
    },
    // Underfall | small/scavenge/charge | small, sees in the dark, hears you move, eats the fallen | fit 0.959 plausible 0.985 reads 1.000 total 0.980
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21086), girth: Fx::from_raw(36795) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25912), girth: Fx::from_raw(33553) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11591), mass: Fx::from_raw(36619), pitch: Fx::from_raw(0), speed: Fx::from_raw(49291), reaction: Fx::from_raw(34423), aggression: Fx::from_raw(42997), tempo: Fx::from_raw(32631), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62829, plausible: 64531, reads: 65536, total: 64201,
        description: "small, sees in the dark, hears you move, eats the fallen",
    },
    // Underfall | medium/filter/charge | medium, sees in the dark, follows scent, lives in the water | fit 0.959 plausible 0.981 reads 1.000 total 0.979
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Filter, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Fin, length: Fx::from_raw(21345), girth: Fx::from_raw(39292) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Talon, length: Fx::from_raw(17340), girth: Fx::from_raw(34929) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23291), girth: Fx::from_raw(44064) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(27268), mass: Fx::from_raw(47459), pitch: Fx::from_raw(524), speed: Fx::from_raw(25209), reaction: Fx::from_raw(28607), aggression: Fx::from_raw(16646), tempo: Fx::from_raw(19688), guard: Fx::from_raw(5520) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Water, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62836, plausible: 64290, reads: 65536, total: 64144,
        description: "medium, sees in the dark, follows scent, lives in the water",
    },
    // Underfall | medium/scavenge/charge | medium, sharp-eyed, feels the floor, hears you move, follows scent, armoured, eats the fallen | fit 0.992 plausible 0.910 reads 1.000 total 0.974
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Fin, length: Fx::from_raw(16277), girth: Fx::from_raw(35145) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(13354), girth: Fx::from_raw(26935) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(14257), mass: Fx::from_raw(45516), pitch: Fx::from_raw(1040), speed: Fx::from_raw(18412), reaction: Fx::from_raw(30371), aggression: Fx::from_raw(28665), tempo: Fx::from_raw(20973), guard: Fx::from_raw(11683) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 65019, plausible: 59612, reads: 65536, total: 63848,
        description: "medium, sharp-eyed, feels the floor, hears you move, follows scent, armoured, eats the fallen",
    },
    // Underfall | huge/filter/armour | huge, sees in the dark, swims and wades, rolls into a ball, armoured | fit 0.891 plausible 0.968 reads 1.000 total 0.949
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Filter, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14269), girth: Fx::from_raw(24711) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13109), girth: Fx::from_raw(32797) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Burden },
                sliders: Sliders { size: Fx::from_raw(45875), mass: Fx::from_raw(46284), pitch: Fx::from_raw(319), speed: Fx::from_raw(18734), reaction: Fx::from_raw(27413), aggression: Fx::from_raw(19115), tempo: Fx::from_raw(26252), guard: Fx::from_raw(36881) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 58396, plausible: 63470, reads: 65536, total: 62163,
        description: "huge, sees in the dark, swims and wades, rolls into a ball, armoured",
    },
    // Underfall | tiny/browse/flees | tiny, sees in the dark, follows scent, armoured, runs from the large | fit 0.867 plausible 0.987 reads 1.000 total 0.943
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22994), girth: Fx::from_raw(38241) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24903), girth: Fx::from_raw(40463) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(3091), mass: Fx::from_raw(47272), pitch: Fx::from_raw(260), speed: Fx::from_raw(20721), reaction: Fx::from_raw(34796), aggression: Fx::from_raw(16309), tempo: Fx::from_raw(19701), guard: Fx::from_raw(2986) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56800, plausible: 64655, reads: 65536, total: 61821,
        description: "tiny, sees in the dark, follows scent, armoured, runs from the large",
    },
    // Underfall | tiny/browse/ambush | tiny, sees in the dark, hears you move, armoured, lies in wait | fit 0.867 plausible 0.969 reads 1.000 total 0.939
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(15353), girth: Fx::from_raw(34765) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(10002), girth: Fx::from_raw(35953) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(2712), mass: Fx::from_raw(45753), pitch: Fx::from_raw(762), speed: Fx::from_raw(19103), reaction: Fx::from_raw(36666), aggression: Fx::from_raw(16762), tempo: Fx::from_raw(21633), guard: Fx::from_raw(16172) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56805, plausible: 63516, reads: 65536, total: 61538,
        description: "tiny, sees in the dark, hears you move, armoured, lies in wait",
    },
    // Great Wood | large/graze/flees | large, sharp-eyed, feels the floor, follows scent, bolts with its herd | fit 0.946 plausible 0.983 reads 1.000 total 0.974
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "fast grazer of the clearing grass, bolts to the trunks",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20315), girth: Fx::from_raw(37645) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23896), girth: Fx::from_raw(40445) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33056), mass: Fx::from_raw(45712), pitch: Fx::from_raw(529), speed: Fx::from_raw(45180), reaction: Fx::from_raw(20470), aggression: Fx::from_raw(27744), tempo: Fx::from_raw(19834), guard: Fx::from_raw(27621) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62003, plausible: 64408, reads: 65536, total: 63840,
        description: "large, sharp-eyed, feels the floor, follows scent, bolts with its herd",
    },
    // Great Wood | huge/graze/armour | huge, sharp-eyed, feels the floor, hears you move, rolls into a ball, armoured | fit 0.923 plausible 0.963 reads 1.000 total 0.960
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Graze, mode: Mode::Armour },
        want: "slow browser on the root-buttresses, turtle-shelled",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24569), girth: Fx::from_raw(40580) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27733), girth: Fx::from_raw(43338) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(40042), mass: Fx::from_raw(46046), pitch: Fx::from_raw(826), speed: Fx::from_raw(21763), reaction: Fx::from_raw(21571), aggression: Fx::from_raw(28139), tempo: Fx::from_raw(19526), guard: Fx::from_raw(17177) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 60498, plausible: 63129, reads: 65536, total: 62919,
        description: "huge, sharp-eyed, feels the floor, hears you move, rolls into a ball, armoured",
    },
    // Great Wood | small/hunt/ranged | small, sharp-eyed, hears you move, follows scent, limbless, spits | fit 0.799 plausible 0.986 reads 1.000 total 0.916
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "branch-dwelling spitter that hits a body on a limb from above",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(12346), mass: Fx::from_raw(33184), pitch: Fx::from_raw(0), speed: Fx::from_raw(24986), reaction: Fx::from_raw(29579), aggression: Fx::from_raw(39231), tempo: Fx::from_raw(21743), guard: Fx::from_raw(3314) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 52374, plausible: 64590, reads: 65536, total: 60034,
        description: "small, sharp-eyed, hears you move, follows scent, limbless, spits",
    },
    // Great Wood | small/scavenge/swarm | small, a swarm of 175, sharp-eyed, follows scent, limbless, eats the fallen | fit 0.741 plausible 0.920 reads 1.000 total 0.876
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "leaf-litter and deadwood swarm on fallen crown debris",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(7166), mass: Fx::from_raw(28209), pitch: Fx::from_raw(86), speed: Fx::from_raw(36204), reaction: Fx::from_raw(31883), aggression: Fx::from_raw(38973), tempo: Fx::from_raw(31087), guard: Fx::from_raw(1623) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 175, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48574, plausible: 60280, reads: 65536, total: 57437,
        description: "small, a swarm of 175, sharp-eyed, follows scent, limbless, eats the fallen",
    },
    // Great Wood | large/hunt/ambush | large, sharp-eyed, feels the floor, follows scent, armoured, lies in wait | fit 0.792 plausible 0.970 reads 1.000 total 0.909
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "stalks from a trunk or prop roots, drops on a body in the open",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14589), girth: Fx::from_raw(36033) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14964), girth: Fx::from_raw(37889) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(30643), mass: Fx::from_raw(48965), pitch: Fx::from_raw(1232), speed: Fx::from_raw(19450), reaction: Fx::from_raw(23406), aggression: Fx::from_raw(30591), tempo: Fx::from_raw(16657), guard: Fx::from_raw(14228) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51880, plausible: 63544, reads: 65536, total: 59575,
        description: "large, sharp-eyed, feels the floor, follows scent, armoured, lies in wait",
    },
    // Great Wood | tiny/graze/charge | tiny, sharp-eyed, feels the floor, hears you move, follows scent | fit 0.996 plausible 0.955 reads 1.000 total 0.987
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Fin, length: Fx::from_raw(17850), girth: Fx::from_raw(34289) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(14887), girth: Fx::from_raw(30078) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(0), mass: Fx::from_raw(42256), pitch: Fx::from_raw(121), speed: Fx::from_raw(20077), reaction: Fx::from_raw(29819), aggression: Fx::from_raw(28226), tempo: Fx::from_raw(20979), guard: Fx::from_raw(6954) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 65278, plausible: 62579, reads: 65536, total: 64693,
        description: "tiny, sharp-eyed, feels the floor, hears you move, follows scent",
    },
    // Great Wood | medium/graze/charge | medium, sharp-eyed, feels the floor, hears you move, follows scent | fit 0.986 plausible 0.957 reads 1.000 total 0.984
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Fin, length: Fx::from_raw(16963), girth: Fx::from_raw(37038) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(14230), girth: Fx::from_raw(30794) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17957), mass: Fx::from_raw(41886), pitch: Fx::from_raw(0), speed: Fx::from_raw(21781), reaction: Fx::from_raw(28958), aggression: Fx::from_raw(29893), tempo: Fx::from_raw(20730), guard: Fx::from_raw(6137) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 64649, plausible: 62729, reads: 65536, total: 64479,
        description: "medium, sharp-eyed, feels the floor, hears you move, follows scent",
    },
    // Great Wood | tiny/browse/charge | tiny, sharp-eyed, feels the floor, hears you move, drawn to light | fit 0.866 plausible 0.986 reads 1.000 total 0.943
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22391), girth: Fx::from_raw(42799) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24126), girth: Fx::from_raw(44055) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(0), mass: Fx::from_raw(45148), pitch: Fx::from_raw(142), speed: Fx::from_raw(19333), reaction: Fx::from_raw(21478), aggression: Fx::from_raw(27517), tempo: Fx::from_raw(20230), guard: Fx::from_raw(33617) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56746, plausible: 64607, reads: 65536, total: 61787,
        description: "tiny, sharp-eyed, feels the floor, hears you move, drawn to light",
    },
    // Great Wood | medium/browse/swarm | medium, a swarm of 31, sharp-eyed, hears you move, follows scent, armoured | fit 0.858 plausible 0.975 reads 1.000 total 0.937
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22607), girth: Fx::from_raw(40477) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20183), girth: Fx::from_raw(40368) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18804), mass: Fx::from_raw(45587), pitch: Fx::from_raw(634), speed: Fx::from_raw(20407), reaction: Fx::from_raw(26915), aggression: Fx::from_raw(17280), tempo: Fx::from_raw(19962), guard: Fx::from_raw(24005) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 31, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56226, plausible: 63921, reads: 65536, total: 61408,
        description: "medium, a swarm of 31, sharp-eyed, hears you move, follows scent, armoured",
    },
    // Great Wood | tiny/browse/flees | tiny, sharp-eyed, follows scent, armoured, bolts with its herd | fit 0.851 plausible 0.983 reads 1.000 total 0.936
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20990), girth: Fx::from_raw(41988) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23325), girth: Fx::from_raw(42838) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(1468), mass: Fx::from_raw(45628), pitch: Fx::from_raw(1264), speed: Fx::from_raw(19551), reaction: Fx::from_raw(36993), aggression: Fx::from_raw(16037), tempo: Fx::from_raw(19622), guard: Fx::from_raw(5801) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55763, plausible: 64401, reads: 65536, total: 61343,
        description: "tiny, sharp-eyed, follows scent, armoured, bolts with its herd",
    },
    // Great Wood | small/browse/ambush | small, sharp-eyed, feels the floor, hears you move, armoured, lies in wait | fit 0.862 plausible 0.963 reads 1.000 total 0.936
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Talon, length: Fx::from_raw(24911), girth: Fx::from_raw(38809) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22273), girth: Fx::from_raw(42138) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11016), mass: Fx::from_raw(46112), pitch: Fx::from_raw(260), speed: Fx::from_raw(24533), reaction: Fx::from_raw(21140), aggression: Fx::from_raw(28096), tempo: Fx::from_raw(19173), guard: Fx::from_raw(29329) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56522, plausible: 63135, reads: 65536, total: 61330,
        description: "small, sharp-eyed, feels the floor, hears you move, armoured, lies in wait",
    },
    // Great Wood | small/hunt/ambush | small, sharp-eyed, hears you move, follows scent, armoured, lies in wait | fit 0.809 plausible 0.979 reads 1.000 total 0.918
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49409), girth: Fx::from_raw(9468) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46503), girth: Fx::from_raw(6607) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(6139), mass: Fx::from_raw(38780), pitch: Fx::from_raw(386), speed: Fx::from_raw(19080), reaction: Fx::from_raw(34110), aggression: Fx::from_raw(37650), tempo: Fx::from_raw(30474), guard: Fx::from_raw(15913) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 53014, plausible: 64134, reads: 65536, total: 60176,
        description: "small, sharp-eyed, hears you move, follows scent, armoured, lies in wait",
    },
    // Underfall | Lakestilts (stand-in) (medium/filter/flees) | medium, sharp-eyed, hears you move, swims and wades, bolts with its herd | fit 0.724 plausible 0.642 reads 0.750 total 0.713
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
        fit: 47459, plausible: 42055, reads: 49152, total: 46700,
        description: "medium, sharp-eyed, hears you move, swims and wades, bolts with its herd",
    },
    // Underfall | Brackenmaw (stand-in) (large/hunt/ambush) | large, sees in the dark, follows scent, lies in wait, guards a den | fit 0.789 plausible 0.855 reads 1.000 total 0.879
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
        fit: 51689, plausible: 56035, reads: 65536, total: 57621,
        description: "large, sees in the dark, follows scent, lies in wait, guards a den",
    },
];
