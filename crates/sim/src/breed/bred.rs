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
    Magic, Medium, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance, Swarm,
    Tail, TailTip, Tip,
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
            },
        fit: 63039, plausible: 55968, reads: 63410, total: 61401,
        description: "medium, sees in the dark, feels the floor, four-legged, leans back, front high, a frill behind the head, long tail, hooves, armoured, spits, eats the fallen",
    },
    // Underfall | huge/scavenge/charge | huge, sees in the dark, four-legged, head high on a long neck, long tail, hooves, eats the fallen | fit 0.925 plausible 0.985 reads 0.907 total 0.933
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22967), girth: Fx::from_raw(36861) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25208), girth: Fx::from_raw(38278) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(43384), mass: Fx::from_raw(45919), pitch: Fx::from_raw(0), speed: Fx::from_raw(46818), reaction: Fx::from_raw(19807), aggression: Fx::from_raw(27375), tempo: Fx::from_raw(20327), guard: Fx::from_raw(27228) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 60609, plausible: 64544, reads: 59410, total: 61173,
        description: "huge, sees in the dark, four-legged, head high on a long neck, long tail, hooves, eats the fallen",
    },
    // Underfall | large/scavenge/ranged | large, sees in the dark, hears you move, four-legged, long-legged, a sail on its back, a frill behind the head, long tail, armoured, spits, guards a den, eats the fallen | fit 0.954 plausible 0.837 reads 0.957 total 0.926
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47861), girth: Fx::from_raw(7733) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50434), girth: Fx::from_raw(5121) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(36167), mass: Fx::from_raw(35740), pitch: Fx::from_raw(2371), speed: Fx::from_raw(19760), reaction: Fx::from_raw(34692), aggression: Fx::from_raw(37742), tempo: Fx::from_raw(42369), guard: Fx::from_raw(11596) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(327680), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 62497, plausible: 54872, reads: 62710, total: 60665,
        description: "large, sees in the dark, hears you move, four-legged, long-legged, a sail on its back, a frill behind the head, long tail, armoured, spits, guards a den, eats the fallen",
    },
    // Underfall | large/scavenge/armour | large, sees in the dark, 4 legged segments, low and flat, rolls into a ball, armoured, eats the fallen | fit 0.938 plausible 0.908 reads 0.923 total 0.925
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(20551), girth: Fx::from_raw(30049) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(34097), mass: Fx::from_raw(38490), pitch: Fx::from_raw(45), speed: Fx::from_raw(29925), reaction: Fx::from_raw(27855), aggression: Fx::from_raw(44349), tempo: Fx::from_raw(46622), guard: Fx::from_raw(18602) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 61443, plausible: 59492, reads: 60467, total: 60613,
        description: "large, sees in the dark, 4 legged segments, low and flat, rolls into a ball, armoured, eats the fallen",
    },
    // Underfall | medium/scavenge/flees | medium, sees in the dark, feels the floor, six-legged, a frill behind the head, long tail, talons, eats the fallen, bolts with its herd | fit 0.962 plausible 0.877 reads 0.902 total 0.919
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31062), girth: Fx::from_raw(23822) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38220), girth: Fx::from_raw(21557) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(39298), girth: Fx::from_raw(20313) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(22056), mass: Fx::from_raw(32611), pitch: Fx::from_raw(145), speed: Fx::from_raw(43652), reaction: Fx::from_raw(30261), aggression: Fx::from_raw(45793), tempo: Fx::from_raw(35417), guard: Fx::from_raw(11153) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 63013, plausible: 57446, reads: 59118, total: 60258,
        description: "medium, sees in the dark, feels the floor, six-legged, a frill behind the head, long tail, talons, eats the fallen, bolts with its herd",
    },
    // Underfall | huge/scavenge/ranged | huge, sees in the dark, follows scent, six-legged, long-legged, a frill behind the head, spits, guards a den, eats the fallen | fit 0.937 plausible 0.812 reads 0.972 total 0.918
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43553), girth: Fx::from_raw(3813) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52499), girth: Fx::from_raw(6774) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(54187), girth: Fx::from_raw(4879) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(41943), mass: Fx::from_raw(38527), pitch: Fx::from_raw(1045), speed: Fx::from_raw(17463), reaction: Fx::from_raw(26968), aggression: Fx::from_raw(30223), tempo: Fx::from_raw(34636), guard: Fx::from_raw(10863) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(655360), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 61404, plausible: 53203, reads: 63701, total: 60157,
        description: "huge, sees in the dark, follows scent, six-legged, long-legged, a frill behind the head, spits, guards a den, eats the fallen",
    },
    // Underfall | medium/scavenge/armour | medium, sees in the dark, broad, hooves, rolls into a ball, armoured, eats the fallen, drawn to light | fit 0.939 plausible 0.915 reads 0.884 total 0.914
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50588), girth: Fx::from_raw(8966) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(16900), girth: Fx::from_raw(43306) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(24466), mass: Fx::from_raw(44410), pitch: Fx::from_raw(706), speed: Fx::from_raw(19508), reaction: Fx::from_raw(26506), aggression: Fx::from_raw(29171), tempo: Fx::from_raw(18376), guard: Fx::from_raw(5826) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 61570, plausible: 59934, reads: 57904, total: 59877,
        description: "medium, sees in the dark, broad, hooves, rolls into a ball, armoured, eats the fallen, drawn to light",
    },
    // Underfall | small/scavenge/charge | small, sees in the dark, hears you move, six-legged, leans back, front high, long tail, hooves, guards a den, eats the fallen | fit 0.961 plausible 0.842 reads 0.874 total 0.901
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21726), girth: Fx::from_raw(38158) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15374), girth: Fx::from_raw(36785) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27141), girth: Fx::from_raw(42327) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(8520), mass: Fx::from_raw(43327), pitch: Fx::from_raw(24215), speed: Fx::from_raw(21134), reaction: Fx::from_raw(24595), aggression: Fx::from_raw(28677), tempo: Fx::from_raw(21092), guard: Fx::from_raw(11310) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(458752), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 62968, plausible: 55196, reads: 57261, total: 59027,
        description: "small, sees in the dark, hears you move, six-legged, leans back, front high, long tail, hooves, guards a den, eats the fallen",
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
            },
        fit: 59666, plausible: 56988, reads: 59564, total: 58960,
        description: "medium, sees in the dark, sees only what moves, feels the floor, eight-legged, head high on a long neck, a frill behind the head, blade tail, swims and wades",
    },
    // Underfall | large/hunt/flees | large, sees in the dark, six-legged, long-legged, a sail on its back, a frill behind the head, talons, drawn to light, bolts with its herd | fit 0.792 plausible 0.957 reads 0.932 total 0.882
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(53294), girth: Fx::from_raw(5881) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48284), girth: Fx::from_raw(4656) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(42022), girth: Fx::from_raw(11067) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(34772), mass: Fx::from_raw(36152), pitch: Fx::from_raw(85), speed: Fx::from_raw(19921), reaction: Fx::from_raw(36655), aggression: Fx::from_raw(33698), tempo: Fx::from_raw(35953), guard: Fx::from_raw(8803) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 51932, plausible: 62689, reads: 61098, total: 57829,
        description: "large, sees in the dark, six-legged, long-legged, a sail on its back, a frill behind the head, talons, drawn to light, bolts with its herd",
    },
    // Underfall | small/hunt/charge | small, sees in the dark, hears you move, four-legged, a frill behind the head, long tail | fit 0.813 plausible 0.965 reads 0.907 total 0.884
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33503), girth: Fx::from_raw(23373) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33979), girth: Fx::from_raw(23852) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(12896), mass: Fx::from_raw(34800), pitch: Fx::from_raw(1172), speed: Fx::from_raw(21060), reaction: Fx::from_raw(27025), aggression: Fx::from_raw(51055), tempo: Fx::from_raw(36379), guard: Fx::from_raw(2376) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 53293, plausible: 63269, reads: 59414, total: 57929,
        description: "small, sees in the dark, hears you move, four-legged, a frill behind the head, long tail",
    },
    // Underfall | large/scavenge/charge | large, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, long-legged, eats the fallen | fit 0.962 plausible 0.699 reads 0.933 total 0.886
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(48690), girth: Fx::from_raw(6999) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(37454), mass: Fx::from_raw(35688), pitch: Fx::from_raw(0), speed: Fx::from_raw(19981), reaction: Fx::from_raw(29556), aggression: Fx::from_raw(48076), tempo: Fx::from_raw(40608), guard: Fx::from_raw(4589) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 63049, plausible: 45837, reads: 61122, total: 58071,
        description: "large, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, long-legged, eats the fallen",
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
            },
        fit: 59093, plausible: 52669, reads: 63497, total: 59028,
        description: "medium, sees in the dark, a sail on its back, long tail, limbless, swims and wades, glows, stone magic, eats the fallen",
    },
    // Underfall | medium/hunt/ranged | medium, sees in the dark, four-legged, a sail on its back, spits, stone magic | fit 0.807 plausible 0.935 reads 0.969 total 0.896
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33787), girth: Fx::from_raw(22902) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36737), girth: Fx::from_raw(21759) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(16789), mass: Fx::from_raw(34447), pitch: Fx::from_raw(950), speed: Fx::from_raw(39811), reaction: Fx::from_raw(25325), aggression: Fx::from_raw(44450), tempo: Fx::from_raw(36571), guard: Fx::from_raw(6045) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0).with_second(2) },
            },
        fit: 52900, plausible: 61275, reads: 63497, total: 58702,
        description: "medium, sees in the dark, four-legged, a sail on its back, spits, stone magic",
    },
    // Underfall | medium/hunt/charge | medium, sharp-eyed, hears you move, four-legged, a sail on its back, club tail, stone magic, drawn to light | fit 0.729 plausible 0.983 reads 0.840 total 0.831
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(24309), girth: Fx::from_raw(29628) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22662), girth: Fx::from_raw(28287) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(17444), mass: Fx::from_raw(27869), pitch: Fx::from_raw(0), speed: Fx::from_raw(50182), reaction: Fx::from_raw(39690), aggression: Fx::from_raw(51071), tempo: Fx::from_raw(46145), guard: Fx::from_raw(1137) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 1, 0).with_second(0) },
            },
        fit: 47755, plausible: 64396, reads: 55067, total: 54474,
        description: "medium, sharp-eyed, hears you move, four-legged, a sail on its back, club tail, stone magic, drawn to light",
    },
    // Underfall | medium/hunt/armour | medium, sharp-eyed, hears you move, follows scent, low and flat, blade tail, rolls into a ball, armoured, stone magic | fit 0.781 plausible 0.909 reads 0.940 total 0.869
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(12303), girth: Fx::from_raw(33984) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(11260), girth: Fx::from_raw(30619) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(27140), mass: Fx::from_raw(45045), pitch: Fx::from_raw(15), speed: Fx::from_raw(22956), reaction: Fx::from_raw(31031), aggression: Fx::from_raw(20506), tempo: Fx::from_raw(32180), guard: Fx::from_raw(14497) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0).with_second(254) },
            },
        fit: 51168, plausible: 59565, reads: 61603, total: 56919,
        description: "medium, sharp-eyed, hears you move, follows scent, low and flat, blade tail, rolls into a ball, armoured, stone magic",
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
                mind: Mind { senses: Senses { eyes: Eyes::None, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(2162688), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0).with_second(4) },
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
            },
        fit: 62951, plausible: 37576, reads: 55530, total: 54009,
        description: "large, dim-eyed, sees in the dark, sees only what moves, feels the floor, hears you move, follows scent, six-legged, leans back, front high, armoured, stone magic, eats the fallen, drawn to light, bolts with its herd",
    },
    // Underfall | small/hunt/armour | small, sees in the dark, 3 legged segments, long-legged, rolls into a ball, stone magic | fit 0.808 plausible 0.902 reads 0.928 total 0.873
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50910), girth: Fx::from_raw(8033) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(8917), mass: Fx::from_raw(36982), pitch: Fx::from_raw(0), speed: Fx::from_raw(19613), reaction: Fx::from_raw(28787), aggression: Fx::from_raw(36998), tempo: Fx::from_raw(32666), guard: Fx::from_raw(8193) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0).with_second(254) },
            },
        fit: 52967, plausible: 59084, reads: 60806, total: 57239,
        description: "small, sees in the dark, 3 legged segments, long-legged, rolls into a ball, stone magic",
    },
    // Underfall | tiny/browse/swarm | tiny, a swarm of 68, sees in the dark, hears you move, six-legged, a frill behind the head, hooves, stone magic, lies in wait | fit 0.871 plausible 0.737 reads 0.942 total 0.862
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25744), girth: Fx::from_raw(43669) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21112), girth: Fx::from_raw(41757) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23101), girth: Fx::from_raw(43647) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Burden },
                sliders: Sliders { size: Fx::from_raw(899), mass: Fx::from_raw(45959), pitch: Fx::from_raw(116), speed: Fx::from_raw(44748), reaction: Fx::from_raw(29791), aggression: Fx::from_raw(14754), tempo: Fx::from_raw(21030), guard: Fx::from_raw(18605) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 68, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0).with_second(2) },
            },
        fit: 57067, plausible: 48272, reads: 61704, total: 56491,
        description: "tiny, a swarm of 68, sees in the dark, hears you move, six-legged, a frill behind the head, hooves, stone magic, lies in wait",
    },
    // Underfall | medium/hunt/flees | medium, sees in the dark, two-legged, hunched, rear high, club tail, stone magic, bolts with its herd | fit 0.807 plausible 0.614 reads 0.892 total 0.789
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spade, tip: Tip::Pad, length: Fx::from_raw(25483), girth: Fx::from_raw(25325) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(16442), mass: Fx::from_raw(28046), pitch: Fx::from_raw(21844), speed: Fx::from_raw(46070), reaction: Fx::from_raw(31705), aggression: Fx::from_raw(35693), tempo: Fx::from_raw(48247), guard: Fx::from_raw(2480) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 3, 0).with_second(1) },
            },
        fit: 52910, plausible: 40262, reads: 58466, total: 51692,
        description: "medium, sees in the dark, two-legged, hunched, rear high, club tail, stone magic, bolts with its herd",
    },
    // Underfall | large/hunt/charge | large, sharp-eyed, hears you move, six-legged, a frill behind the head, long tail, hooves, glows, light magic | fit 0.724 plausible 0.971 reads 0.940 total 0.861
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21139), girth: Fx::from_raw(41191) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Blade, length: Fx::from_raw(19283), girth: Fx::from_raw(35175) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21989), girth: Fx::from_raw(43795) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(38850), mass: Fx::from_raw(43438), pitch: Fx::from_raw(0), speed: Fx::from_raw(17597), reaction: Fx::from_raw(35527), aggression: Fx::from_raw(15093), tempo: Fx::from_raw(20798), guard: Fx::from_raw(585) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(44407), spit: false, magic: Magic::Light, schools: Schools::new(super::School::Light, super::School::None, 3, 0).with_second(2) },
            },
        fit: 47442, plausible: 63650, reads: 61624, total: 56457,
        description: "large, sharp-eyed, hears you move, six-legged, a frill behind the head, long tail, hooves, glows, light magic",
    },
    // Underfall | medium/browse/ambush | medium, sharp-eyed, sees only what moves, hears you move, follows scent, broad, rolls into a ball, armoured, light magic, lies in wait | fit 0.833 plausible 0.754 reads 0.894 total 0.835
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
            },
        fit: 54602, plausible: 49433, reads: 58615, total: 54714,
        description: "medium, sharp-eyed, sees only what moves, hears you move, follows scent, broad, rolls into a ball, armoured, light magic, lies in wait",
    },
    // Underfall | large/graze/ranged | large, sharp-eyed, hears you move, eight-legged, leans back, front high, a frill behind the head, long tail, armoured, spits, dark magic | fit 0.691 plausible 0.920 reads 0.844 total 0.802
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Feather, length: Fx::from_raw(30040), girth: Fx::from_raw(29709) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33938), girth: Fx::from_raw(27630) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(24958), girth: Fx::from_raw(37433) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30310), girth: Fx::from_raw(29288) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32200), mass: Fx::from_raw(35053), pitch: Fx::from_raw(25784), speed: Fx::from_raw(32239), reaction: Fx::from_raw(30918), aggression: Fx::from_raw(16058), tempo: Fx::from_raw(45398), guard: Fx::from_raw(10717) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Dark, schools: Schools::new(super::School::Dark, super::School::None, 2, 0).with_second(0) },
            },
        fit: 45313, plausible: 60316, reads: 55341, total: 52573,
        description: "large, sharp-eyed, hears you move, eight-legged, leans back, front high, a frill behind the head, long tail, armoured, spits, dark magic",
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
            },
        fit: 54778, plausible: 47889, reads: 64152, total: 56336,
        description: "huge, sees in the dark, feels the floor, hears you move, six-legged, head high on a long neck, club tail, hooves, armoured, fire magic, lies in wait",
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
            },
        fit: 51983, plausible: 56035, reads: 58129, total: 55147,
        description: "large, sees in the dark, follows scent, four-legged, club tail, lies in wait, guards a den",
    },
];
