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
    Magic, Medium, Menace, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance,
    Swarm, Tail, TailTip, Tip,
};
use crate::fixed::Fx;

#[rustfmt::skip]
pub const TABLE: &[Bred] = &[
    // Underfall | tiny/scavenge/swarm | tiny, a swarm of 224, sees in the dark, a frill behind the head, long tail, limbless, eats the fallen, drawn to light, bolts with its herd | fit 0.939 plausible 0.806 reads 0.895 total 0.891
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "carcass-fed mite swarm, in the carcass's lee",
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
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(692), mass: Fx::from_raw(32925), pitch: Fx::from_raw(1424), speed: Fx::from_raw(46046), reaction: Fx::from_raw(26038), aggression: Fx::from_raw(31811), tempo: Fx::from_raw(40160), guard: Fx::from_raw(3270) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 224, spread: Fx::from_raw(393216) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 61566, plausible: 52810, reads: 58662, total: 58360,
        description: "tiny, a swarm of 224, sees in the dark, a frill behind the head, long tail, limbless, eats the fallen, drawn to light, bolts with its herd",
    },
    // Underfall | small/scavenge/flees | small, sees in the dark, sees only what moves, hears you move, four-legged, long-legged, eats the fallen, bolts with its herd | fit 0.961 plausible 0.847 reads 0.798 total 0.875
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "blind floor scavenger that works by touch and water",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(45485), girth: Fx::from_raw(7712) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45998), girth: Fx::from_raw(8602) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(6488), mass: Fx::from_raw(36415), pitch: Fx::from_raw(72), speed: Fx::from_raw(20340), reaction: Fx::from_raw(29886), aggression: Fx::from_raw(35684), tempo: Fx::from_raw(44309), guard: Fx::from_raw(5370) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 62974, plausible: 55504, reads: 52271, total: 57360,
        description: "small, sees in the dark, sees only what moves, hears you move, four-legged, long-legged, eats the fallen, bolts with its herd",
    },
    // Underfall | small/hunt/ambush | small, sharp-eyed, feels the floor, follows scent, 5 legged segments, long-legged, sucker feet, clings to walls and roof, drops on prey | fit 0.770 plausible 0.605 reads 0.931 total 0.785
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "wall clinger: holds the Lip face, ledges and chimney, drops on a passer-by",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Sucker, length: Fx::from_raw(46828), girth: Fx::from_raw(7768) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11361), mass: Fx::from_raw(39408), pitch: Fx::from_raw(0), speed: Fx::from_raw(19125), reaction: Fx::from_raw(24629), aggression: Fx::from_raw(39175), tempo: Fx::from_raw(24835), guard: Fx::from_raw(13439) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 50484, plausible: 39662, reads: 61033, total: 51470,
        description: "small, sharp-eyed, feels the floor, follows scent, 5 legged segments, long-legged, sucker feet, clings to walls and roof, drops on prey",
    },
    // Underfall | medium/hunt/ambush | medium, sees in the dark, four-legged, long tail, sucker feet, clings to walls and roof, drops on prey | fit 0.787 plausible 0.562 reads 0.937 total 0.783
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "ceiling ambusher: hangs from the roof's crystals and drops",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(12376), girth: Fx::from_raw(31711) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(16552), girth: Fx::from_raw(32718) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(23152), mass: Fx::from_raw(29488), pitch: Fx::from_raw(1076), speed: Fx::from_raw(29544), reaction: Fx::from_raw(38159), aggression: Fx::from_raw(34796), tempo: Fx::from_raw(36073), guard: Fx::from_raw(2657) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 51580, plausible: 36852, reads: 61397, total: 51333,
        description: "medium, sees in the dark, four-legged, long tail, sucker feet, clings to walls and roof, drops on prey",
    },
    // Underfall | large/hunt/ambush | large, sharp-eyed, hears you move, six-legged, long-legged, a sail on its back, hooves, swims and wades, armoured, lies in wait, drawn to light | fit 0.715 plausible 0.876 reads 0.939 total 0.834
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "deep-pool ambusher that pulls a body off the bank",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25684), girth: Fx::from_raw(37575) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39393), girth: Fx::from_raw(17519) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35874), girth: Fx::from_raw(19269) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(33017), mass: Fx::from_raw(39473), pitch: Fx::from_raw(822), speed: Fx::from_raw(21432), reaction: Fx::from_raw(34801), aggression: Fx::from_raw(42241), tempo: Fx::from_raw(20298), guard: Fx::from_raw(10228) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 46853, plausible: 57402, reads: 61545, total: 54632,
        description: "large, sharp-eyed, hears you move, six-legged, long-legged, a sail on its back, hooves, swims and wades, armoured, lies in wait, drawn to light",
    },
    // Underfall | small/filter/swarm | small, a swarm of 57, sees in the dark, eight-legged, long-legged, club tail, swims and wades, glows | fit 0.900 plausible 0.897 reads 0.884 total 0.894
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Filter, mode: Mode::Swarm },
        want: "shallow-water filter feeder in the spray",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45698), girth: Fx::from_raw(10289) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48138), girth: Fx::from_raw(6154) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47633), girth: Fx::from_raw(12949) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44174), girth: Fx::from_raw(5870) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(6496), mass: Fx::from_raw(36485), pitch: Fx::from_raw(1471), speed: Fx::from_raw(22584), reaction: Fx::from_raw(38718), aggression: Fx::from_raw(16320), tempo: Fx::from_raw(27089), guard: Fx::from_raw(14107) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 57, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(49010), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 59005, plausible: 58816, reads: 57923, total: 58579,
        description: "small, a swarm of 57, sees in the dark, eight-legged, long-legged, club tail, swims and wades, glows",
    },
    // Underfall | medium/scavenge/ranged | medium, sees in the dark, feels the floor, four-legged, leans back, front high, a frill behind the head, long tail, hooves, armoured, spits, eats the fallen | fit 0.962 plausible 0.854 reads 0.968 total 0.937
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23944), girth: Fx::from_raw(39444) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(17324), girth: Fx::from_raw(38988) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18188), mass: Fx::from_raw(42150), pitch: Fx::from_raw(26646), speed: Fx::from_raw(22681), reaction: Fx::from_raw(29212), aggression: Fx::from_raw(18140), tempo: Fx::from_raw(20321), guard: Fx::from_raw(23006) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 63039, plausible: 55968, reads: 63410, total: 61401,
        description: "medium, sees in the dark, feels the floor, four-legged, leans back, front high, a frill behind the head, long tail, hooves, armoured, spits, eats the fallen",
    },
    // Underfall | large/scavenge/charge | large, sees in the dark, sees only what moves, follows scent, eight-legged, long-legged, a frill behind the head, guards a den, eats the fallen | fit 0.956 plausible 0.838 reads 0.917 total 0.913
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46008), girth: Fx::from_raw(8192) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43528), girth: Fx::from_raw(10542) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47458), girth: Fx::from_raw(7716) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50076), girth: Fx::from_raw(10419) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(35229), mass: Fx::from_raw(35845), pitch: Fx::from_raw(0), speed: Fx::from_raw(20685), reaction: Fx::from_raw(22905), aggression: Fx::from_raw(36487), tempo: Fx::from_raw(31700), guard: Fx::from_raw(3762) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(393216), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 62638, plausible: 54926, reads: 60111, total: 59825,
        description: "large, sees in the dark, sees only what moves, follows scent, eight-legged, long-legged, a frill behind the head, guards a den, eats the fallen",
    },
    // Underfall | small/scavenge/swarm | small, a swarm of 57, sees in the dark, broad, club tail, rolls into a ball, armoured, eats the fallen | fit 0.939 plausible 0.843 reads 0.793 total 0.864
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(26416), girth: Fx::from_raw(23499) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41062), girth: Fx::from_raw(14612) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9226), mass: Fx::from_raw(31353), pitch: Fx::from_raw(0), speed: Fx::from_raw(28969), reaction: Fx::from_raw(38725), aggression: Fx::from_raw(34728), tempo: Fx::from_raw(41556), guard: Fx::from_raw(2195) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 57, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 61545, plausible: 55245, reads: 51991, total: 56626,
        description: "small, a swarm of 57, sees in the dark, broad, club tail, rolls into a ball, armoured, eats the fallen",
    },
    // Underfall | tiny/graze/charge | tiny, sees in the dark, four-legged, long tail, hooves, guards a den | fit 0.756 plausible 0.977 reads 0.866 total 0.850
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26505), girth: Fx::from_raw(41289) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23329), girth: Fx::from_raw(39385) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(2773), mass: Fx::from_raw(44872), pitch: Fx::from_raw(716), speed: Fx::from_raw(45172), reaction: Fx::from_raw(17865), aggression: Fx::from_raw(28203), tempo: Fx::from_raw(19787), guard: Fx::from_raw(26543) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(655360), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 49520, plausible: 64023, reads: 56759, total: 55679,
        description: "tiny, sees in the dark, four-legged, long tail, hooves, guards a den",
    },
    // Underfall | tiny/scavenge/armour | tiny, sharp-eyed, feels the floor, hears you move, 3 legged segments, long-legged, rolls into a ball, eats the fallen | fit 0.869 plausible 0.846 reads 0.854 total 0.858
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52394), girth: Fx::from_raw(5235) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(1413), mass: Fx::from_raw(39599), pitch: Fx::from_raw(1419), speed: Fx::from_raw(19001), reaction: Fx::from_raw(26068), aggression: Fx::from_raw(42085), tempo: Fx::from_raw(28242), guard: Fx::from_raw(14062) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 56926, plausible: 55449, reads: 55952, total: 56215,
        description: "tiny, sharp-eyed, feels the floor, hears you move, 3 legged segments, long-legged, rolls into a ball, eats the fallen",
    },
    // Underfall | tiny/hunt/charge | tiny, sees in the dark, four-legged, head high on a long neck, hunched, rear high, long tail, flies | fit 0.781 plausible 0.946 reads 0.854 total 0.848
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(56862), girth: Fx::from_raw(17520) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17227), girth: Fx::from_raw(32425) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25540), girth: Fx::from_raw(38062) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(3301), mass: Fx::from_raw(29294), pitch: Fx::from_raw(29420), speed: Fx::from_raw(36895), reaction: Fx::from_raw(43249), aggression: Fx::from_raw(36187), tempo: Fx::from_raw(44540), guard: Fx::from_raw(8707) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 51206, plausible: 62020, reads: 55935, total: 55564,
        description: "tiny, sees in the dark, four-legged, head high on a long neck, hunched, rear high, long tail, flies",
    },
    // Underfall | tiny/scavenge/flees | tiny, sees in the dark, sees only what moves, two-legged, long-legged, a sail on its back, guards a den, eats the fallen, shuns light, runs from the large | fit 0.936 plausible 0.583 reads 0.758 total 0.786
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44892), girth: Fx::from_raw(13782) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(0), mass: Fx::from_raw(39001), pitch: Fx::from_raw(50), speed: Fx::from_raw(21793), reaction: Fx::from_raw(25646), aggression: Fx::from_raw(43068), tempo: Fx::from_raw(45663), guard: Fx::from_raw(16635) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(720896), scavenger: true, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 61365, plausible: 38196, reads: 49690, total: 51486,
        description: "tiny, sees in the dark, sees only what moves, two-legged, long-legged, a sail on its back, guards a den, eats the fallen, shuns light, runs from the large",
    },
    // Underfall | small/hunt/ranged | small, sees in the dark, follows scent, four-legged, head high on a long neck, a frill behind the head, spits, bolts with its herd | fit 0.813 plausible 0.830 reads 0.910 total 0.851
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37888), girth: Fx::from_raw(12376) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39133), girth: Fx::from_raw(18928) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(12664), mass: Fx::from_raw(33220), pitch: Fx::from_raw(1412), speed: Fx::from_raw(26021), reaction: Fx::from_raw(32564), aggression: Fx::from_raw(38836), tempo: Fx::from_raw(33497), guard: Fx::from_raw(14024) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 53297, plausible: 54367, reads: 59652, total: 55788,
        description: "small, sees in the dark, follows scent, four-legged, head high on a long neck, a frill behind the head, spits, bolts with its herd",
    },
    // Underfall | huge/hunt/charge | huge, sees in the dark, four-legged, a frill behind the head, drawn to light | fit 0.771 plausible 0.967 reads 0.975 total 0.891
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17127), girth: Fx::from_raw(36765) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19899), girth: Fx::from_raw(32553) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(45207), mass: Fx::from_raw(40935), pitch: Fx::from_raw(0), speed: Fx::from_raw(19805), reaction: Fx::from_raw(28091), aggression: Fx::from_raw(16867), tempo: Fx::from_raw(19128), guard: Fx::from_raw(19971) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 50509, plausible: 63378, reads: 63899, total: 58412,
        description: "huge, sees in the dark, four-legged, a frill behind the head, drawn to light",
    },
    // Underfall | medium/filter/charge | medium, sees in the dark, sees only what moves, feels the floor, eight-legged, head high on a long neck, a frill behind the head, blade tail, swims and wades | fit 0.910 plausible 0.870 reads 0.909 total 0.900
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35174), girth: Fx::from_raw(27046) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38047), girth: Fx::from_raw(22542) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34713), girth: Fx::from_raw(21134) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33319), girth: Fx::from_raw(31599) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Blade, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(22369), mass: Fx::from_raw(31746), pitch: Fx::from_raw(0), speed: Fx::from_raw(37920), reaction: Fx::from_raw(27032), aggression: Fx::from_raw(18036), tempo: Fx::from_raw(27267), guard: Fx::from_raw(1279) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 59666, plausible: 56988, reads: 59564, total: 58960,
        description: "medium, sees in the dark, sees only what moves, feels the floor, eight-legged, head high on a long neck, a frill behind the head, blade tail, swims and wades",
    },
    // Underfall | tiny/scavenge/ambush | tiny, sees in the dark, feels the floor, six-legged, long tail, lies in wait, eats the fallen | fit 0.961 plausible 0.681 reads 0.784 total 0.829
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(25841), girth: Fx::from_raw(28896) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31293), girth: Fx::from_raw(20694) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31255), girth: Fx::from_raw(28328) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30609), girth: Fx::from_raw(25430) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(3456), mass: Fx::from_raw(31994), pitch: Fx::from_raw(5228), speed: Fx::from_raw(48250), reaction: Fx::from_raw(31946), aggression: Fx::from_raw(41798), tempo: Fx::from_raw(45479), guard: Fx::from_raw(4431) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 62982, plausible: 44658, reads: 51407, total: 54349,
        description: "tiny, sees in the dark, feels the floor, six-legged, long tail, lies in wait, eats the fallen",
    },
    // Underfall | medium/hunt/ranged | medium, sharp-eyed, hears you move, four-legged, a sail on its back, long tail, spits | fit 0.729 plausible 0.970 reads 0.782 total 0.808
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(25371), girth: Fx::from_raw(24633) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25390), girth: Fx::from_raw(26338) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(16094), mass: Fx::from_raw(27341), pitch: Fx::from_raw(0), speed: Fx::from_raw(48930), reaction: Fx::from_raw(40099), aggression: Fx::from_raw(55769), tempo: Fx::from_raw(49998), guard: Fx::from_raw(1536) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 47760, plausible: 63538, reads: 51237, total: 52921,
        description: "medium, sharp-eyed, hears you move, four-legged, a sail on its back, long tail, spits",
    },
    // Underfall | medium/scavenge/ambush | medium, sees in the dark, feels the floor, 3 legged segments, low and flat, rolls into a ball, armoured, lies in wait, eats the fallen | fit 0.961 plausible 0.589 reads 0.867 total 0.835
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(13804), girth: Fx::from_raw(32187) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(26802), mass: Fx::from_raw(43334), pitch: Fx::from_raw(0), speed: Fx::from_raw(19004), reaction: Fx::from_raw(26511), aggression: Fx::from_raw(41898), tempo: Fx::from_raw(38462), guard: Fx::from_raw(536) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 62968, plausible: 38612, reads: 56826, total: 54729,
        description: "medium, sees in the dark, feels the floor, 3 legged segments, low and flat, rolls into a ball, armoured, lies in wait, eats the fallen",
    },
    // Underfall | small/hunt/swarm | small, a swarm of 94, sharp-eyed, feels the floor, hears you move, follows scent, eight-legged, hunched, rear high, talons, glows | fit 0.823 plausible 0.758 reads 0.907 total 0.836
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(30883), girth: Fx::from_raw(26747) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(27836), girth: Fx::from_raw(24782) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31007), girth: Fx::from_raw(24082) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33945), girth: Fx::from_raw(27768) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(9236), mass: Fx::from_raw(33719), pitch: Fx::from_raw(24810), speed: Fx::from_raw(28008), reaction: Fx::from_raw(40071), aggression: Fx::from_raw(36860), tempo: Fx::from_raw(30591), guard: Fx::from_raw(24149) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 94, spread: Fx::from_raw(524288) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(22872), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 53949, plausible: 49657, reads: 59411, total: 54787,
        description: "small, a swarm of 94, sharp-eyed, feels the floor, hears you move, follows scent, eight-legged, hunched, rear high, talons, glows",
    },
    // Underfall | medium/scavenge/charge | medium, sees in the dark, a sail on its back, long tail, limbless, swims and wades, glows, stone magic, eats the fallen | fit 0.902 plausible 0.804 reads 0.969 total 0.901
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(27181), mass: Fx::from_raw(30782), pitch: Fx::from_raw(1177), speed: Fx::from_raw(18426), reaction: Fx::from_raw(31410), aggression: Fx::from_raw(34738), tempo: Fx::from_raw(39311), guard: Fx::from_raw(6205) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(22771), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0).with_second(254) },
                menace: Menace::NONE,
            },
        fit: 59093, plausible: 52669, reads: 63497, total: 59028,
        description: "medium, sees in the dark, a sail on its back, long tail, limbless, swims and wades, glows, stone magic, eats the fallen",
    },
    // Underfall | small/scavenge/ranged | small, sees in the dark, feels the floor, two-legged, a sail on its back, armoured, spits, stone magic, eats the fallen, drawn to light | fit 0.961 plausible 0.621 reads 0.806 total 0.822
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Raptorial, tip: Tip::Blade, length: Fx::from_raw(33006), girth: Fx::from_raw(9536) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spade, tip: Tip::Pad, length: Fx::from_raw(23663), girth: Fx::from_raw(21609) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(13211), mass: Fx::from_raw(23760), pitch: Fx::from_raw(39477), speed: Fx::from_raw(45745), reaction: Fx::from_raw(39102), aggression: Fx::from_raw(46167), tempo: Fx::from_raw(45913), guard: Fx::from_raw(46019) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 3, 0).with_second(4) },
                menace: Menace::NONE,
            },
        fit: 62951, plausible: 40723, reads: 52844, total: 53856,
        description: "small, sees in the dark, feels the floor, two-legged, a sail on its back, armoured, spits, stone magic, eats the fallen, drawn to light",
    },
    // Underfall | medium/hunt/armour | medium, sees in the dark, sees only what moves, long-legged, long tail, finned, swims and wades, rolls into a ball, armoured, stone magic | fit 0.794 plausible 0.660 reads 0.947 total 0.814
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Fin, length: Fx::from_raw(46949), girth: Fx::from_raw(12592) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47848), girth: Fx::from_raw(4841) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18450), mass: Fx::from_raw(40508), pitch: Fx::from_raw(1677), speed: Fx::from_raw(19626), reaction: Fx::from_raw(40320), aggression: Fx::from_raw(34960), tempo: Fx::from_raw(38371), guard: Fx::from_raw(35657) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0).with_second(2) },
                menace: Menace::NONE,
            },
        fit: 52023, plausible: 43254, reads: 62040, total: 53336,
        description: "medium, sees in the dark, sees only what moves, long-legged, long tail, finned, swims and wades, rolls into a ball, armoured, stone magic",
    },
    // Underfall | large/graze/charge | large, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, leans back, front high, long tail, stone magic | fit 0.761 plausible 0.630 reads 0.964 total 0.799
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spade, tip: Tip::Claw, length: Fx::from_raw(30677), girth: Fx::from_raw(32028) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(30519), mass: Fx::from_raw(30673), pitch: Fx::from_raw(27955), speed: Fx::from_raw(41795), reaction: Fx::from_raw(27907), aggression: Fx::from_raw(15987), tempo: Fx::from_raw(35176), guard: Fx::from_raw(3515) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 3, 0).with_second(2) },
                menace: Menace::NONE,
            },
        fit: 49872, plausible: 41305, reads: 63165, total: 52382,
        description: "large, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, leans back, front high, long tail, stone magic",
    },
    // Underfall | large/browse/charge | large, blind, feels the floor, four-legged, head high on a long neck, a sail on its back, hooves, armoured, stone magic, guards a den | fit 0.699 plausible 0.969 reads 0.951 total 0.855
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(29129), girth: Fx::from_raw(25141) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(17046), girth: Fx::from_raw(30223) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(30168), mass: Fx::from_raw(35800), pitch: Fx::from_raw(23598), speed: Fx::from_raw(18909), reaction: Fx::from_raw(33953), aggression: Fx::from_raw(16797), tempo: Fx::from_raw(33388), guard: Fx::from_raw(30603) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::None, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(720896), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0).with_second(4) },
                menace: Menace::NONE,
            },
        fit: 45799, plausible: 63495, reads: 62331, total: 56009,
        description: "large, blind, feels the floor, four-legged, head high on a long neck, a sail on its back, hooves, armoured, stone magic, guards a den",
    },
    // Underfall | large/scavenge/flees | large, dim-eyed, sees in the dark, sees only what moves, feels the floor, hears you move, follows scent, six-legged, leans back, front high, armoured, stone magic, eats the fallen, drawn to light, bolts with its herd | fit 0.961 plausible 0.573 reads 0.847 total 0.824
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Stub, tip: Tip::Feather, length: Fx::from_raw(24801), girth: Fx::from_raw(34482) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36090), girth: Fx::from_raw(26678) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30618), girth: Fx::from_raw(29438) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(35847), mass: Fx::from_raw(37017), pitch: Fx::from_raw(32603), speed: Fx::from_raw(16816), reaction: Fx::from_raw(38657), aggression: Fx::from_raw(14961), tempo: Fx::from_raw(42191), guard: Fx::from_raw(17203) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Poor, dark: true, motion: true, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 4, 0).with_second(0) },
                menace: Menace::NONE,
            },
        fit: 62951, plausible: 37576, reads: 55530, total: 54009,
        description: "large, dim-eyed, sees in the dark, sees only what moves, feels the floor, hears you move, follows scent, six-legged, leans back, front high, armoured, stone magic, eats the fallen, drawn to light, bolts with its herd",
    },
    // Underfall | huge/graze/ambush | huge, blind, feels the floor, follows scent, six-legged, a sail on its back, club tail, stone magic, with a touch of fire, lies in wait | fit 0.701 plausible 0.789 reads 0.870 total 0.782
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(23918), girth: Fx::from_raw(32591) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35816), girth: Fx::from_raw(22268) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15079), girth: Fx::from_raw(33649) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Club, hide: Hide::Feathers, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(40297), mass: Fx::from_raw(32154), pitch: Fx::from_raw(9471), speed: Fx::from_raw(36083), reaction: Fx::from_raw(28715), aggression: Fx::from_raw(16234), tempo: Fx::from_raw(45408), guard: Fx::from_raw(5902) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::None, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::Fire, 1, 4).with_second(0) },
                menace: Menace::NONE,
            },
        fit: 45943, plausible: 51719, reads: 57006, total: 51259,
        description: "huge, blind, feels the floor, follows scent, six-legged, a sail on its back, club tail, stone magic, with a touch of fire, lies in wait",
    },
    // Underfall | tiny/hunt/ranged | tiny, sees in the dark, 4 legged segments, low and flat, talons, rolls into a ball, armoured, spits, stone magic | fit 0.810 plausible 0.814 reads 0.918 total 0.849
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(20591), girth: Fx::from_raw(29157) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(921), mass: Fx::from_raw(32573), pitch: Fx::from_raw(2014), speed: Fx::from_raw(30961), reaction: Fx::from_raw(27353), aggression: Fx::from_raw(46978), tempo: Fx::from_raw(46416), guard: Fx::from_raw(7452) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0).with_second(254) },
                menace: Menace::NONE,
            },
        fit: 53064, plausible: 53336, reads: 60147, total: 55611,
        description: "tiny, sees in the dark, 4 legged segments, low and flat, talons, rolls into a ball, armoured, spits, stone magic",
    },
    // Underfall | huge/scavenge/charge | huge, sharp-eyed, hears you move, follows scent, two-legged, head high on a long neck, long tail, talons, stone magic, eats the fallen, drawn to light | fit 0.865 plausible 0.639 reads 0.781 total 0.779
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Raptorial, tip: Tip::Blade, length: Fx::from_raw(38550), girth: Fx::from_raw(13114) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Spade, tip: Tip::Talon, length: Fx::from_raw(22412), girth: Fx::from_raw(22226) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(39632), mass: Fx::from_raw(21875), pitch: Fx::from_raw(24228), speed: Fx::from_raw(51473), reaction: Fx::from_raw(33870), aggression: Fx::from_raw(37486), tempo: Fx::from_raw(44860), guard: Fx::from_raw(44903) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 3, 0).with_second(2) },
                menace: Menace::NONE,
            },
        fit: 56695, plausible: 41872, reads: 51200, total: 51066,
        description: "huge, sharp-eyed, hears you move, follows scent, two-legged, head high on a long neck, long tail, talons, stone magic, eats the fallen, drawn to light",
    },
    // Underfall | large/graze/ambush | large, sees in the dark, sees only what moves, follows scent, six-legged, leans back, front high, long tail, hooves, light magic, lies in wait | fit 0.746 plausible 0.811 reads 0.928 total 0.826
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24369), girth: Fx::from_raw(43390) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Blade, length: Fx::from_raw(21563), girth: Fx::from_raw(35179) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22937), girth: Fx::from_raw(41889) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(35248), mass: Fx::from_raw(44587), pitch: Fx::from_raw(23456), speed: Fx::from_raw(16902), reaction: Fx::from_raw(21247), aggression: Fx::from_raw(27825), tempo: Fx::from_raw(17489), guard: Fx::from_raw(31304) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Light, schools: Schools::new(super::School::Light, super::School::None, 3, 0).with_second(2) },
                menace: Menace::NONE,
            },
        fit: 48921, plausible: 53134, reads: 60824, total: 54140,
        description: "large, sees in the dark, sees only what moves, follows scent, six-legged, leans back, front high, long tail, hooves, light magic, lies in wait",
    },
    // Underfall | medium/browse/ambush | medium, sharp-eyed, sees only what moves, hears you move, follows scent, broad, rolls into a ball, armoured, light magic, lies in wait | fit 0.833 plausible 0.754 reads 0.954 total 0.856
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(16521), girth: Fx::from_raw(26503) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(12899), girth: Fx::from_raw(39063) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(24146), mass: Fx::from_raw(46218), pitch: Fx::from_raw(562), speed: Fx::from_raw(28738), reaction: Fx::from_raw(24237), aggression: Fx::from_raw(17893), tempo: Fx::from_raw(40989), guard: Fx::from_raw(19054) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Light, schools: Schools::new(super::School::Light, super::School::None, 0, 0).with_second(4) },
                menace: Menace::NONE,
            },
        fit: 54602, plausible: 49433, reads: 62547, total: 56090,
        description: "medium, sharp-eyed, sees only what moves, hears you move, follows scent, broad, rolls into a ball, armoured, light magic, lies in wait",
    },
    // Underfall | huge/browse/ranged | huge, sees in the dark, feels the floor, hears you move, six-legged, head high on a long neck, club tail, hooves, armoured, fire magic, lies in wait | fit 0.836 plausible 0.731 reads 0.979 total 0.860
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(33482), girth: Fx::from_raw(26338) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19500), girth: Fx::from_raw(30880) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(30602), girth: Fx::from_raw(34849) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Shell, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(40144), mass: Fx::from_raw(40959), pitch: Fx::from_raw(4325), speed: Fx::from_raw(22350), reaction: Fx::from_raw(24463), aggression: Fx::from_raw(17277), tempo: Fx::from_raw(25812), guard: Fx::from_raw(8106) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Fire, schools: Schools::new(super::School::Fire, super::School::None, 0, 0).with_second(3) },
                menace: Menace::NONE,
            },
        fit: 54778, plausible: 47889, reads: 64152, total: 56336,
        description: "huge, sees in the dark, feels the floor, hears you move, six-legged, head high on a long neck, club tail, hooves, armoured, fire magic, lies in wait",
    },
    // Underfall | huge/hunt/ranged | huge, sharp-eyed, hears you move, broad, rolls into a ball, spits, dark magic, with a touch of light | fit 0.726 plausible 0.628 reads 0.980 total 0.790
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48810), girth: Fx::from_raw(4897) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(49174), girth: Fx::from_raw(7198) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17701), girth: Fx::from_raw(18884) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(39422), mass: Fx::from_raw(38140), pitch: Fx::from_raw(2166), speed: Fx::from_raw(18078), reaction: Fx::from_raw(25091), aggression: Fx::from_raw(39186), tempo: Fx::from_raw(29198), guard: Fx::from_raw(6411) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Dark, schools: Schools::new(super::School::Dark, super::School::Light, 3, 2).with_second(254) },
                menace: Menace::NONE,
            },
        fit: 47579, plausible: 41162, reads: 64225, total: 51800,
        description: "huge, sharp-eyed, hears you move, broad, rolls into a ball, spits, dark magic, with a touch of light",
    },
    // Great Wood | large/graze/flees | large, sharp-eyed, sees only what moves, feels the floor, a frill behind the head, limbless, drawn to light, bolts with its herd | fit 0.835 plausible 0.909 reads 0.951 total 0.894
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "fast grazer of the clearing grass, bolts to the trunks",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29331), mass: Fx::from_raw(42022), pitch: Fx::from_raw(0), speed: Fx::from_raw(27093), reaction: Fx::from_raw(31006), aggression: Fx::from_raw(17544), tempo: Fx::from_raw(39062), guard: Fx::from_raw(8776) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 54712, plausible: 59592, reads: 62328, total: 58597,
        description: "large, sharp-eyed, sees only what moves, feels the floor, a frill behind the head, limbless, drawn to light, bolts with its herd",
    },
    // Great Wood | huge/graze/armour | huge, sharp-eyed, hears you move, 3 legged segments, broad, hooves, rolls into a ball, armoured | fit 0.904 plausible 0.924 reads 0.934 total 0.919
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25848), girth: Fx::from_raw(24401) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(42076), mass: Fx::from_raw(46300), pitch: Fx::from_raw(1351), speed: Fx::from_raw(21789), reaction: Fx::from_raw(27832), aggression: Fx::from_raw(30844), tempo: Fx::from_raw(20957), guard: Fx::from_raw(21493) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 59223, plausible: 60537, reads: 61207, total: 60245,
        description: "huge, sharp-eyed, hears you move, 3 legged segments, broad, hooves, rolls into a ball, armoured",
    },
    // Great Wood | small/hunt/ranged | small, sharp-eyed, follows scent, 13 legged segments, long-legged, armoured, spits | fit 0.801 plausible 0.959 reads 0.950 total 0.893
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "branch-dwelling spitter that hits a body on a limb from above",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41706), girth: Fx::from_raw(8885) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(6439), mass: Fx::from_raw(39887), pitch: Fx::from_raw(160), speed: Fx::from_raw(18843), reaction: Fx::from_raw(27136), aggression: Fx::from_raw(34964), tempo: Fx::from_raw(30977), guard: Fx::from_raw(8290) },
                form: Form { trunk: 13, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 52505, plausible: 62873, reads: 62273, total: 58515,
        description: "small, sharp-eyed, follows scent, 13 legged segments, long-legged, armoured, spits",
    },
    // Great Wood | small/scavenge/swarm | small, a swarm of 54, sharp-eyed, follows scent, six-legged, long-legged, long tail, burrows, eats the fallen, drawn to light, runs from the large | fit 0.741 plausible 0.775 reads 0.945 total 0.821
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "leaf-litter and deadwood swarm on fallen crown debris",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49437), girth: Fx::from_raw(7772) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52497), girth: Fx::from_raw(8561) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49573), girth: Fx::from_raw(4581) }),
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(10586), mass: Fx::from_raw(36228), pitch: Fx::from_raw(0), speed: Fx::from_raw(21784), reaction: Fx::from_raw(34394), aggression: Fx::from_raw(39390), tempo: Fx::from_raw(33776), guard: Fx::from_raw(8891) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 54, spread: Fx::from_raw(196608) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 48533, plausible: 50808, reads: 61939, total: 53793,
        description: "small, a swarm of 54, sharp-eyed, follows scent, six-legged, long-legged, long tail, burrows, eats the fallen, drawn to light, runs from the large",
    },
    // Great Wood | large/hunt/ambush | large, sharp-eyed, hears you move, six-legged, long-legged, a sail on its back, hooves, armoured, lies in wait, drawn to light | fit 0.781 plausible 0.921 reads 0.939 total 0.871
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "stalks from a trunk or prop roots, drops on a body in the open",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27762), girth: Fx::from_raw(40056) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41962), girth: Fx::from_raw(14910) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34722), girth: Fx::from_raw(17246) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(33022), mass: Fx::from_raw(40674), pitch: Fx::from_raw(300), speed: Fx::from_raw(22071), reaction: Fx::from_raw(33607), aggression: Fx::from_raw(41656), tempo: Fx::from_raw(20228), guard: Fx::from_raw(9736) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 51164, plausible: 60360, reads: 61545, total: 57096,
        description: "large, sharp-eyed, hears you move, six-legged, long-legged, a sail on its back, hooves, armoured, lies in wait, drawn to light",
    },
    // Great Wood | large/graze/charge | large, sharp-eyed, hears you move, follows scent, four-legged, a frill behind the head, flies | fit 0.952 plausible 0.942 reads 0.928 total 0.941
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(62710), girth: Fx::from_raw(13563) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36040), girth: Fx::from_raw(18491) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37637), girth: Fx::from_raw(21478) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(30290), mass: Fx::from_raw(28392), pitch: Fx::from_raw(0), speed: Fx::from_raw(39536), reaction: Fx::from_raw(38567), aggression: Fx::from_raw(17026), tempo: Fx::from_raw(44762), guard: Fx::from_raw(9720) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 62380, plausible: 61761, reads: 60817, total: 61678,
        description: "large, sharp-eyed, hears you move, follows scent, four-legged, a frill behind the head, flies",
    },
    // Great Wood | large/graze/ranged | large, sharp-eyed, follows scent, four-legged, hunched, rear high, a sail on its back, blade tail, hooves, spits | fit 0.908 plausible 0.922 reads 0.965 total 0.931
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25473), girth: Fx::from_raw(39357) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25673), girth: Fx::from_raw(41226) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(34439), mass: Fx::from_raw(46020), pitch: Fx::from_raw(21844), speed: Fx::from_raw(43768), reaction: Fx::from_raw(21552), aggression: Fx::from_raw(29357), tempo: Fx::from_raw(21224), guard: Fx::from_raw(26040) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 59477, plausible: 60423, reads: 63248, total: 61033,
        description: "large, sharp-eyed, follows scent, four-legged, hunched, rear high, a sail on its back, blade tail, hooves, spits",
    },
    // Great Wood | large/graze/armour | large, sharp-eyed, hears you move, follows scent, broad, blade tail, rolls into a ball, armoured, drawn to light | fit 0.949 plausible 0.904 reads 0.875 total 0.912
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(14089), girth: Fx::from_raw(31850) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Blade, length: Fx::from_raw(19221), girth: Fx::from_raw(33416) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32879), mass: Fx::from_raw(42612), pitch: Fx::from_raw(650), speed: Fx::from_raw(30593), reaction: Fx::from_raw(37401), aggression: Fx::from_raw(17269), tempo: Fx::from_raw(45041), guard: Fx::from_raw(28559) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 62201, plausible: 59244, reads: 57358, total: 59766,
        description: "large, sharp-eyed, hears you move, follows scent, broad, blade tail, rolls into a ball, armoured, drawn to light",
    },
    // Great Wood | large/browse/charge | large, sharp-eyed, hears you move, follows scent, four-legged, head high on a long neck, club tail, hooves | fit 0.844 plausible 0.981 reads 0.923 total 0.906
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26172), girth: Fx::from_raw(38674) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Claw, length: Fx::from_raw(23102), girth: Fx::from_raw(41493) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33188), mass: Fx::from_raw(46491), pitch: Fx::from_raw(0), speed: Fx::from_raw(45871), reaction: Fx::from_raw(15309), aggression: Fx::from_raw(27407), tempo: Fx::from_raw(20892), guard: Fx::from_raw(23342) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 55287, plausible: 64284, reads: 60522, total: 59368,
        description: "large, sharp-eyed, hears you move, follows scent, four-legged, head high on a long neck, club tail, hooves",
    },
    // Great Wood | medium/graze/charge | medium, sharp-eyed, feels the floor, follows scent, eight-legged, long-legged, armoured | fit 0.954 plausible 0.901 reads 0.852 total 0.905
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39849), girth: Fx::from_raw(18016) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52741), girth: Fx::from_raw(9374) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50958), girth: Fx::from_raw(6789) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(53204), girth: Fx::from_raw(7888) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(17578), mass: Fx::from_raw(41164), pitch: Fx::from_raw(4890), speed: Fx::from_raw(21284), reaction: Fx::from_raw(23713), aggression: Fx::from_raw(16478), tempo: Fx::from_raw(33250), guard: Fx::from_raw(20562) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 62539, plausible: 59035, reads: 55836, total: 59316,
        description: "medium, sharp-eyed, feels the floor, follows scent, eight-legged, long-legged, armoured",
    },
    // Great Wood | medium/graze/ambush | medium, sharp-eyed, hears you move, follows scent, eight-legged, long-legged, hunched, rear high, a frill behind the head, lies in wait | fit 0.954 plausible 0.833 reads 0.895 total 0.903
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37998), girth: Fx::from_raw(19117) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38497), girth: Fx::from_raw(18763) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40205), girth: Fx::from_raw(18877) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37195), girth: Fx::from_raw(15468) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(20701), mass: Fx::from_raw(32190), pitch: Fx::from_raw(24941), speed: Fx::from_raw(40741), reaction: Fx::from_raw(29284), aggression: Fx::from_raw(21364), tempo: Fx::from_raw(34297), guard: Fx::from_raw(1546) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 62511, plausible: 54597, reads: 58632, total: 59174,
        description: "medium, sharp-eyed, hears you move, follows scent, eight-legged, long-legged, hunched, rear high, a frill behind the head, lies in wait",
    },
    // Great Wood | small/graze/ranged | small, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, a sail on its back, a frill behind the head, long tail, hooves, spits, drawn to light | fit 0.994 plausible 0.788 reads 0.873 total 0.900
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25367), girth: Fx::from_raw(30437) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18787), girth: Fx::from_raw(34852) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22275), girth: Fx::from_raw(38344) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(7505), mass: Fx::from_raw(41084), pitch: Fx::from_raw(11186), speed: Fx::from_raw(17469), reaction: Fx::from_raw(27458), aggression: Fx::from_raw(17944), tempo: Fx::from_raw(21265), guard: Fx::from_raw(8190) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 65111, plausible: 51627, reads: 57213, total: 58975,
        description: "small, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, a sail on its back, a frill behind the head, long tail, hooves, spits, drawn to light",
    },
    // Great Wood | medium/graze/ranged | medium, sharp-eyed, follows scent, low and flat, rolls into a ball, armoured, spits | fit 0.910 plausible 0.975 reads 0.827 total 0.898
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(11763), girth: Fx::from_raw(32724) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(10398), girth: Fx::from_raw(33585) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(23448), mass: Fx::from_raw(45905), pitch: Fx::from_raw(262), speed: Fx::from_raw(21279), reaction: Fx::from_raw(33374), aggression: Fx::from_raw(15787), tempo: Fx::from_raw(31946), guard: Fx::from_raw(37111) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 59663, plausible: 63919, reads: 54220, total: 58821,
        description: "medium, sharp-eyed, follows scent, low and flat, rolls into a ball, armoured, spits",
    },
    // Great Wood | tiny/hunt/charge | tiny, sharp-eyed, follows scent, a sail on its back, long tail, limbless, guards a den | fit 0.802 plausible 0.999 reads 0.901 total 0.886
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Charge },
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
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(2964), mass: Fx::from_raw(29594), pitch: Fx::from_raw(0), speed: Fx::from_raw(35926), reaction: Fx::from_raw(26450), aggression: Fx::from_raw(41357), tempo: Fx::from_raw(30775), guard: Fx::from_raw(8649) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(851968), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 52559, plausible: 65451, reads: 59043, total: 58051,
        description: "tiny, sharp-eyed, follows scent, a sail on its back, long tail, limbless, guards a den",
    },
    // Great Wood | large/hunt/flees | large, sharp-eyed, feels the floor, six-legged, long-legged, a frill behind the head, long tail, drawn to light, runs from the large | fit 0.775 plausible 0.970 reads 0.944 total 0.883
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46538), girth: Fx::from_raw(13352) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49400), girth: Fx::from_raw(9267) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(46039), girth: Fx::from_raw(11837) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(36065), mass: Fx::from_raw(36978), pitch: Fx::from_raw(1242), speed: Fx::from_raw(17936), reaction: Fx::from_raw(36986), aggression: Fx::from_raw(34663), tempo: Fx::from_raw(31208), guard: Fx::from_raw(3978) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 50793, plausible: 63562, reads: 61836, total: 57850,
        description: "large, sharp-eyed, feels the floor, six-legged, long-legged, a frill behind the head, long tail, drawn to light, runs from the large",
    },
    // Great Wood | large/hunt/ranged | large, sharp-eyed, hears you move, follows scent, four-legged, a frill behind the head, long tail, spits | fit 0.795 plausible 0.958 reads 0.925 total 0.881
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(24928), girth: Fx::from_raw(28809) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Feather, length: Fx::from_raw(18923), girth: Fx::from_raw(36700) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(31782), mass: Fx::from_raw(41844), pitch: Fx::from_raw(453), speed: Fx::from_raw(17720), reaction: Fx::from_raw(25937), aggression: Fx::from_raw(21101), tempo: Fx::from_raw(33677), guard: Fx::from_raw(21833) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 52077, plausible: 62760, reads: 60628, total: 57740,
        description: "large, sharp-eyed, hears you move, follows scent, four-legged, a frill behind the head, long tail, spits",
    },
    // Great Wood | large/hunt/armour | large, sharp-eyed, feels the floor, 2 legged segments, long-legged, rolls into a ball, armoured | fit 0.780 plausible 0.937 reads 0.950 total 0.879
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44250), girth: Fx::from_raw(15607) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33636), mass: Fx::from_raw(41392), pitch: Fx::from_raw(4940), speed: Fx::from_raw(25321), reaction: Fx::from_raw(26853), aggression: Fx::from_raw(39217), tempo: Fx::from_raw(23464), guard: Fx::from_raw(22519) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 51095, plausible: 61398, reads: 62273, total: 57583,
        description: "large, sharp-eyed, feels the floor, 2 legged segments, long-legged, rolls into a ball, armoured",
    },
    // Great Wood | large/hunt/charge | large, sharp-eyed, feels the floor, 6 legged segments, long-legged, burrows | fit 0.777 plausible 0.953 reads 0.932 total 0.876
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44663), girth: Fx::from_raw(8893) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(31107), mass: Fx::from_raw(35305), pitch: Fx::from_raw(610), speed: Fx::from_raw(21191), reaction: Fx::from_raw(25036), aggression: Fx::from_raw(38697), tempo: Fx::from_raw(35650), guard: Fx::from_raw(16966) },
                form: Form { trunk: 6, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 50925, plausible: 62480, reads: 61108, total: 57377,
        description: "large, sharp-eyed, feels the floor, 6 legged segments, long-legged, burrows",
    },
    // Great Wood | medium/browse/flees | medium, sharp-eyed, hears you move, six-legged, head high on a long neck, stinging tail, hooves, bolts with its herd | fit 0.844 plausible 0.956 reads 0.909 total 0.895
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25015), girth: Fx::from_raw(40752) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17687), girth: Fx::from_raw(39171) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22526), girth: Fx::from_raw(38214) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Sting, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(24276), mass: Fx::from_raw(46180), pitch: Fx::from_raw(6680), speed: Fx::from_raw(17514), reaction: Fx::from_raw(23906), aggression: Fx::from_raw(16119), tempo: Fx::from_raw(20025), guard: Fx::from_raw(9423) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 55321, plausible: 62680, reads: 59565, total: 58646,
        description: "medium, sharp-eyed, hears you move, six-legged, head high on a long neck, stinging tail, hooves, bolts with its herd",
    },
    // Great Wood | medium/browse/charge | medium, sharp-eyed, hears you move, follows scent, eight-legged, burrows, air magic | fit 0.845 plausible 0.882 reads 0.903 total 0.875
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37985), girth: Fx::from_raw(17767) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(22438), girth: Fx::from_raw(19036) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34159), girth: Fx::from_raw(20975) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(23554), girth: Fx::from_raw(19447) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(27918), mass: Fx::from_raw(26828), pitch: Fx::from_raw(24929), speed: Fx::from_raw(50101), reaction: Fx::from_raw(38016), aggression: Fx::from_raw(19521), tempo: Fx::from_raw(45294), guard: Fx::from_raw(13627) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 3, 0).with_second(254) },
                menace: Menace::NONE,
            },
        fit: 55402, plausible: 57833, reads: 59174, total: 57329,
        description: "medium, sharp-eyed, hears you move, follows scent, eight-legged, burrows, air magic",
    },
    // Great Wood | small/graze/charge | small, sharp-eyed, hears you move, follows scent, two-legged, long-legged, long tail, air magic, guards a den | fit 0.955 plausible 0.689 reads 0.921 total 0.877
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45988), girth: Fx::from_raw(1708) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(9881), mass: Fx::from_raw(34147), pitch: Fx::from_raw(1136), speed: Fx::from_raw(24944), reaction: Fx::from_raw(29344), aggression: Fx::from_raw(26961), tempo: Fx::from_raw(26084), guard: Fx::from_raw(10601) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(655360), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 2, 0).with_second(254) },
                menace: Menace::NONE,
            },
        fit: 62586, plausible: 45163, reads: 60379, total: 57457,
        description: "small, sharp-eyed, hears you move, follows scent, two-legged, long-legged, long tail, air magic, guards a den",
    },
    // Great Wood | small/graze/swarm | small, a swarm of 102, sharp-eyed, feels the floor, hears you move, two-legged, long-legged, a frill behind the head, long tail, flies, air magic | fit 0.955 plausible 0.666 reads 0.890 total 0.860
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(60785), girth: Fx::from_raw(15443) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49319), girth: Fx::from_raw(7093) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(10117), mass: Fx::from_raw(35971), pitch: Fx::from_raw(5271), speed: Fx::from_raw(30414), reaction: Fx::from_raw(35246), aggression: Fx::from_raw(15365), tempo: Fx::from_raw(42950), guard: Fx::from_raw(17407) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 102, spread: Fx::from_raw(327680) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 0, 0).with_second(3) },
                menace: Menace::NONE,
            },
        fit: 62585, plausible: 43637, reads: 58327, total: 56357,
        description: "small, a swarm of 102, sharp-eyed, feels the floor, hears you move, two-legged, long-legged, a frill behind the head, long tail, flies, air magic",
    },
    // Great Wood | medium/hunt/charge | medium, sharp-eyed, feels the floor, follows scent, six-legged, long-legged, head high on a long neck, a frill behind the head, long tail, hooves, air magic | fit 0.807 plausible 0.928 reads 0.904 total 0.871
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37302), girth: Fx::from_raw(14784) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(39943), girth: Fx::from_raw(11946) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36123), girth: Fx::from_raw(13376) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20303), mass: Fx::from_raw(31171), pitch: Fx::from_raw(0), speed: Fx::from_raw(34127), reaction: Fx::from_raw(35402), aggression: Fx::from_raw(43005), tempo: Fx::from_raw(39141), guard: Fx::from_raw(1159) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 3, 0).with_second(1) },
                menace: Menace::NONE,
            },
        fit: 52889, plausible: 60814, reads: 59273, total: 57104,
        description: "medium, sharp-eyed, feels the floor, follows scent, six-legged, long-legged, head high on a long neck, a frill behind the head, long tail, hooves, air magic",
    },
    // Great Wood | medium/graze/flees | medium, sharp-eyed, follows scent, four-legged, blade tail, burrows, air magic, drawn to light, runs from the large | fit 0.902 plausible 0.762 reads 0.879 total 0.859
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(34153), girth: Fx::from_raw(27536) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(36768), girth: Fx::from_raw(31088) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(28060), mass: Fx::from_raw(29703), pitch: Fx::from_raw(3538), speed: Fx::from_raw(50138), reaction: Fx::from_raw(38133), aggression: Fx::from_raw(20613), tempo: Fx::from_raw(44114), guard: Fx::from_raw(7405) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 1, 0).with_second(2) },
                menace: Menace::NONE,
            },
        fit: 59109, plausible: 49929, reads: 57608, total: 56288,
        description: "medium, sharp-eyed, follows scent, four-legged, blade tail, burrows, air magic, drawn to light, runs from the large",
    },
    // Great Wood | huge/hunt/ranged | huge, sharp-eyed, feels the floor, four-legged, a sail on its back, long tail, spits, air magic | fit 0.758 plausible 0.978 reads 0.858 total 0.848
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26237), girth: Fx::from_raw(24728) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25437), girth: Fx::from_raw(28514) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(42637), mass: Fx::from_raw(27081), pitch: Fx::from_raw(946), speed: Fx::from_raw(50293), reaction: Fx::from_raw(38463), aggression: Fx::from_raw(53978), tempo: Fx::from_raw(47225), guard: Fx::from_raw(559) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 1, 0).with_second(2) },
                menace: Menace::NONE,
            },
        fit: 49676, plausible: 64088, reads: 56228, total: 55572,
        description: "huge, sharp-eyed, feels the floor, four-legged, a sail on its back, long tail, spits, air magic",
    },
    // Great Wood | large/browse/flees | large, sharp-eyed, hears you move, follows scent, four-legged, long-legged, head high on a long neck, air magic, bolts with its herd | fit 0.848 plausible 0.853 reads 0.869 total 0.856
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(39425), girth: Fx::from_raw(11949) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34190), girth: Fx::from_raw(18338) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(30939), mass: Fx::from_raw(26515), pitch: Fx::from_raw(494), speed: Fx::from_raw(27395), reaction: Fx::from_raw(37431), aggression: Fx::from_raw(22094), tempo: Fx::from_raw(43703), guard: Fx::from_raw(8677) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 3, 0).with_second(254) },
                menace: Menace::NONE,
            },
        fit: 55558, plausible: 55870, reads: 56920, total: 56112,
        description: "large, sharp-eyed, hears you move, follows scent, four-legged, long-legged, head high on a long neck, air magic, bolts with its herd",
    },
    // Great Wood | tiny/graze/ambush | tiny, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, leans back, front high, a frill behind the head, long tail, talons, flies, air magic, lies in wait | fit 0.996 plausible 0.608 reads 0.838 total 0.844
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(65536), girth: Fx::from_raw(19374) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(20044), girth: Fx::from_raw(32933) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(6), mass: Fx::from_raw(26305), pitch: Fx::from_raw(27180), speed: Fx::from_raw(46306), reaction: Fx::from_raw(28577), aggression: Fx::from_raw(15544), tempo: Fx::from_raw(46646), guard: Fx::from_raw(18378) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 0, 0).with_second(3) },
                menace: Menace::NONE,
            },
        fit: 65281, plausible: 39834, reads: 54904, total: 55287,
        description: "tiny, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, leans back, front high, a frill behind the head, long tail, talons, flies, air magic, lies in wait",
    },
    // Great Wood | large/browse/ambush | large, sharp-eyed, follows scent, four-legged, head high on a long neck, leans back, front high, flies, shape magic, lies in wait, guards a den, runs from the large | fit 0.836 plausible 0.810 reads 0.932 total 0.863
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(63959), girth: Fx::from_raw(16916) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33494), girth: Fx::from_raw(26210) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32462), girth: Fx::from_raw(26571) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(30619), mass: Fx::from_raw(30120), pitch: Fx::from_raw(21844), speed: Fx::from_raw(40883), reaction: Fx::from_raw(39386), aggression: Fx::from_raw(15706), tempo: Fx::from_raw(41919), guard: Fx::from_raw(8639) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Flee, den: Fx::from_raw(851968), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::None, 3, 0).with_second(254) },
                menace: Menace::NONE,
            },
        fit: 54765, plausible: 53076, reads: 61108, total: 56562,
        description: "large, sharp-eyed, follows scent, four-legged, head high on a long neck, leans back, front high, flies, shape magic, lies in wait, guards a den, runs from the large",
    },
    // Great Wood | huge/hunt/ambush | huge, sharp-eyed, four-legged, leans back, front high, a frill behind the head, hooves, armoured, shape magic, lies in wait | fit 0.732 plausible 0.925 reads 0.960 total 0.860
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25966), girth: Fx::from_raw(43224) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25370), girth: Fx::from_raw(45280) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(39643), mass: Fx::from_raw(49419), pitch: Fx::from_raw(21844), speed: Fx::from_raw(21479), reaction: Fx::from_raw(40406), aggression: Fx::from_raw(30684), tempo: Fx::from_raw(20226), guard: Fx::from_raw(8078) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::None, 2, 0).with_second(0) },
                menace: Menace::NONE,
            },
        fit: 47940, plausible: 60617, reads: 62914, total: 56350,
        description: "huge, sharp-eyed, four-legged, leans back, front high, a frill behind the head, hooves, armoured, shape magic, lies in wait",
    },
    // Great Wood | medium/hunt/ranged | medium, sharp-eyed, hears you move, four-legged, a frill behind the head, long tail, hooves, spits, shape magic, lies in wait | fit 0.795 plausible 0.911 reads 0.871 total 0.851
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22682), girth: Fx::from_raw(39965) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(28784), girth: Fx::from_raw(32841) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20106), mass: Fx::from_raw(37443), pitch: Fx::from_raw(1055), speed: Fx::from_raw(44832), reaction: Fx::from_raw(29084), aggression: Fx::from_raw(49875), tempo: Fx::from_raw(21036), guard: Fx::from_raw(1926) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::None, 1, 0).with_second(0) },
                menace: Menace::NONE,
            },
        fit: 52104, plausible: 59696, reads: 57108, total: 55753,
        description: "medium, sharp-eyed, hears you move, four-legged, a frill behind the head, long tail, hooves, spits, shape magic, lies in wait",
    },
    // Great Wood | huge/browse/charge | huge, sharp-eyed, sees only what moves, feels the floor, long tail, limbless, stone magic | fit 0.766 plausible 0.962 reads 0.892 total 0.859
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(44186), mass: Fx::from_raw(29648), pitch: Fx::from_raw(8923), speed: Fx::from_raw(40609), reaction: Fx::from_raw(25384), aggression: Fx::from_raw(18896), tempo: Fx::from_raw(41145), guard: Fx::from_raw(5889) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0).with_second(254) },
                menace: Menace::NONE,
            },
        fit: 50199, plausible: 63015, reads: 58477, total: 56300,
        description: "huge, sharp-eyed, sees only what moves, feels the floor, long tail, limbless, stone magic",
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
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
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
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
                menace: Menace::NONE,
            },
        fit: 51983, plausible: 56035, reads: 58129, total: 55147,
        description: "large, sees in the dark, follows scent, four-legged, club tail, lies in wait, guards a den",
    },
];
