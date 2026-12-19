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
    // Underfall | huge/filter/flees | huge, sees in the dark, long tail, limbless, lives in the water, glows, stone magic, runs from the large | fit 0.932 plausible 0.799 reads 0.935 total 0.900
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Filter, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Burden },
                sliders: Sliders { size: Fx::from_raw(41039), mass: Fx::from_raw(34553), pitch: Fx::from_raw(0), speed: Fx::from_raw(23330), reaction: Fx::from_raw(28064), aggression: Fx::from_raw(21091), tempo: Fx::from_raw(30399), guard: Fx::from_raw(4133) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Water, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(17652), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0) },
            },
        fit: 61084, plausible: 52339, reads: 61247, total: 58954,
        description: "huge, sees in the dark, long tail, limbless, lives in the water, glows, stone magic, runs from the large",
    },
    // Underfall | large/hunt/armour | large, sees in the dark, broad, hooves, rolls into a ball, armoured, stone magic | fit 0.793 plausible 0.945 reads 0.969 total 0.892
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20868), girth: Fx::from_raw(40576) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(17960), girth: Fx::from_raw(39220) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(34692), mass: Fx::from_raw(45706), pitch: Fx::from_raw(1367), speed: Fx::from_raw(23828), reaction: Fx::from_raw(32275), aggression: Fx::from_raw(40840), tempo: Fx::from_raw(20117), guard: Fx::from_raw(7057) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 51940, plausible: 61957, reads: 63490, total: 58486,
        description: "large, sees in the dark, broad, hooves, rolls into a ball, armoured, stone magic",
    },
    // Underfall | tiny/hunt/flees | tiny, sees in the dark, feels the floor, six-legged, head high on a long neck, a sail on its back, long tail, hooves, stone magic, bolts with its herd | fit 0.815 plausible 0.892 reads 0.944 total 0.880
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(19264), girth: Fx::from_raw(38021) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Blade, length: Fx::from_raw(14307), girth: Fx::from_raw(34924) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21161), girth: Fx::from_raw(37391) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(5174), mass: Fx::from_raw(39839), pitch: Fx::from_raw(240), speed: Fx::from_raw(16847), reaction: Fx::from_raw(35845), aggression: Fx::from_raw(50255), tempo: Fx::from_raw(19371), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 53419, plausible: 58489, reads: 61895, total: 57653,
        description: "tiny, sees in the dark, feels the floor, six-legged, head high on a long neck, a sail on its back, long tail, hooves, stone magic, bolts with its herd",
    },
    // Underfall | small/browse/charge | small, sees in the dark, four-legged, head high on a long neck, leans back, front high, long tail, talons, stone magic | fit 0.863 plausible 0.941 reads 0.853 total 0.879
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(25019), girth: Fx::from_raw(29363) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(26966), girth: Fx::from_raw(30463) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(8746), mass: Fx::from_raw(28745), pitch: Fx::from_raw(21844), speed: Fx::from_raw(50173), reaction: Fx::from_raw(42028), aggression: Fx::from_raw(17005), tempo: Fx::from_raw(46642), guard: Fx::from_raw(7253) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 56534, plausible: 61693, reads: 55909, total: 57605,
        description: "small, sees in the dark, four-legged, head high on a long neck, leans back, front high, long tail, talons, stone magic",
    },
    // Underfall | medium/scavenge/charge | medium, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, long-legged, long tail, stone magic, eats the fallen | fit 0.992 plausible 0.646 reads 0.901 total 0.874
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(47153), girth: Fx::from_raw(8143) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(14615), mass: Fx::from_raw(38819), pitch: Fx::from_raw(930), speed: Fx::from_raw(25703), reaction: Fx::from_raw(24711), aggression: Fx::from_raw(30371), tempo: Fx::from_raw(48396), guard: Fx::from_raw(5710) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 65016, plausible: 42360, reads: 59055, total: 57265,
        description: "medium, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, long-legged, long tail, stone magic, eats the fallen",
    },
    // Underfall | tiny/browse/charge | tiny, sharp-eyed, hears you move, four-legged, head high on a long neck, a sail on its back, hooves, stone magic | fit 0.734 plausible 0.979 reads 0.939 total 0.867
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23686), girth: Fx::from_raw(41468) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20600), girth: Fx::from_raw(40358) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(5009), mass: Fx::from_raw(45091), pitch: Fx::from_raw(0), speed: Fx::from_raw(45383), reaction: Fx::from_raw(17961), aggression: Fx::from_raw(28536), tempo: Fx::from_raw(20669), guard: Fx::from_raw(29691) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 48114, plausible: 64181, reads: 61522, total: 56823,
        description: "tiny, sharp-eyed, hears you move, four-legged, head high on a long neck, a sail on its back, hooves, stone magic",
    },
    // Underfall | huge/hunt/ambush | huge, sees in the dark, hears you move, six-legged, long tail, stone magic, lies in wait | fit 0.782 plausible 0.838 reads 0.929 total 0.847
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31957), girth: Fx::from_raw(22161) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(23432), girth: Fx::from_raw(38321) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24290), girth: Fx::from_raw(30211) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(43181), mass: Fx::from_raw(32594), pitch: Fx::from_raw(17238), speed: Fx::from_raw(35645), reaction: Fx::from_raw(26141), aggression: Fx::from_raw(37564), tempo: Fx::from_raw(45141), guard: Fx::from_raw(5167) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0) },
            },
        fit: 51254, plausible: 54899, reads: 60868, total: 55530,
        description: "huge, sees in the dark, hears you move, six-legged, long tail, stone magic, lies in wait",
    },
    // Underfall | huge/hunt/armour | huge, sharp-eyed, feels the floor, six-legged, head high on a long neck, hunched, rear high, armoured, stone magic, drawn to light, runs from the large | fit 0.725 plausible 0.911 reads 0.936 total 0.846
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18297), girth: Fx::from_raw(36397) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16637), girth: Fx::from_raw(41469) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Claw, length: Fx::from_raw(22857), girth: Fx::from_raw(45811) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(41374), mass: Fx::from_raw(45378), pitch: Fx::from_raw(30381), speed: Fx::from_raw(18510), reaction: Fx::from_raw(33829), aggression: Fx::from_raw(31805), tempo: Fx::from_raw(18765), guard: Fx::from_raw(38722) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 4, 0) },
            },
        fit: 47540, plausible: 59722, reads: 61341, total: 55415,
        description: "huge, sharp-eyed, feels the floor, six-legged, head high on a long neck, hunched, rear high, armoured, stone magic, drawn to light, runs from the large",
    },
    // Underfall | small/scavenge/swarm | small, a swarm of 125, sees in the dark, four-legged, a sail on its back, long tail, stone magic, eats the fallen | fit 0.939 plausible 0.694 reads 0.834 total 0.841
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(27283), girth: Fx::from_raw(23636) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27208), girth: Fx::from_raw(24210) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(11055), mass: Fx::from_raw(27029), pitch: Fx::from_raw(0), speed: Fx::from_raw(48642), reaction: Fx::from_raw(38635), aggression: Fx::from_raw(49662), tempo: Fx::from_raw(49911), guard: Fx::from_raw(2195) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 125, spread: Fx::from_raw(393216) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0) },
            },
        fit: 61538, plausible: 45460, reads: 54661, total: 55111,
        description: "small, a swarm of 125, sees in the dark, four-legged, a sail on its back, long tail, stone magic, eats the fallen",
    },
    // Underfall | tiny/hunt/armour | tiny, sees in the dark, 5 legged segments, low and flat, rolls into a ball, armoured, light magic | fit 0.809 plausible 0.921 reads 0.899 total 0.869
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13019), girth: Fx::from_raw(30997) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(3963), mass: Fx::from_raw(45154), pitch: Fx::from_raw(0), speed: Fx::from_raw(19485), reaction: Fx::from_raw(25680), aggression: Fx::from_raw(15726), tempo: Fx::from_raw(21304), guard: Fx::from_raw(20233) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Light, schools: Schools::new(super::School::Light, super::School::None, 2, 0) },
            },
        fit: 53033, plausible: 60346, reads: 58923, total: 56922,
        description: "tiny, sees in the dark, 5 legged segments, low and flat, rolls into a ball, armoured, light magic",
    },
    // Underfall | medium/hunt/ranged | medium, sees in the dark, four-legged, long-legged, long tail, flies, spits, light magic, bolts with its herd | fit 0.780 plausible 0.895 reads 0.879 total 0.843
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(62179), girth: Fx::from_raw(14813) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52193), girth: Fx::from_raw(7214) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44848), girth: Fx::from_raw(9397) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(15835), mass: Fx::from_raw(32229), pitch: Fx::from_raw(188), speed: Fx::from_raw(26878), reaction: Fx::from_raw(32371), aggression: Fx::from_raw(34469), tempo: Fx::from_raw(37883), guard: Fx::from_raw(20232) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Light, schools: Schools::new(super::School::Light, super::School::None, 1, 0) },
            },
        fit: 51098, plausible: 58626, reads: 57585, total: 55250,
        description: "medium, sees in the dark, four-legged, long-legged, long tail, flies, spits, light magic, bolts with its herd",
    },
    // Underfall | medium/browse/ranged | medium, sees in the dark, six-legged, long-legged, head high on a long neck, long tail, hooves, spits, dark magic, with a touch of stone, lies in wait, bolts with its herd | fit 0.861 plausible 0.717 reads 0.835 total 0.816
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(27100), girth: Fx::from_raw(27024) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41812), girth: Fx::from_raw(16192) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26527), girth: Fx::from_raw(32884) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(16366), mass: Fx::from_raw(32050), pitch: Fx::from_raw(579), speed: Fx::from_raw(50219), reaction: Fx::from_raw(33056), aggression: Fx::from_raw(17720), tempo: Fx::from_raw(36272), guard: Fx::from_raw(5578) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Dark, schools: Schools::new(super::School::Dark, super::School::Stone, 3, 0) },
            },
        fit: 56457, plausible: 46985, reads: 54754, total: 53492,
        description: "medium, sees in the dark, six-legged, long-legged, head high on a long neck, long tail, hooves, spits, dark magic, with a touch of stone, lies in wait, bolts with its herd",
    },
    // Underfall | medium/graze/flees | medium, sees in the dark, hears you move, six-legged, stinging tail, hooves, air magic, bolts with its herd | fit 0.752 plausible 0.878 reads 0.906 total 0.837
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22327), girth: Fx::from_raw(38786) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14379), girth: Fx::from_raw(37996) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21835), girth: Fx::from_raw(37949) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Sting, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(19398), mass: Fx::from_raw(45762), pitch: Fx::from_raw(6827), speed: Fx::from_raw(18460), reaction: Fx::from_raw(25975), aggression: Fx::from_raw(16914), tempo: Fx::from_raw(18306), guard: Fx::from_raw(8933) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 2, 0) },
            },
        fit: 49300, plausible: 57538, reads: 59358, total: 54879,
        description: "medium, sees in the dark, hears you move, six-legged, stinging tail, hooves, air magic, bolts with its herd",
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
    // Great Wood | small/graze/charge | small, sharp-eyed, hears you move, follows scent, two-legged, long-legged, long tail, air magic, guards a den | fit 0.955 plausible 0.708 reads 0.882 total 0.868
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46949), girth: Fx::from_raw(9995) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9033), mass: Fx::from_raw(35673), pitch: Fx::from_raw(150), speed: Fx::from_raw(19930), reaction: Fx::from_raw(26609), aggression: Fx::from_raw(16251), tempo: Fx::from_raw(25007), guard: Fx::from_raw(315) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(655360), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 2, 0) },
            },
        fit: 62590, plausible: 46419, reads: 57776, total: 56862,
        description: "small, sharp-eyed, hears you move, follows scent, two-legged, long-legged, long tail, air magic, guards a den",
    },
    // Great Wood | medium/hunt/armour | medium, sharp-eyed, feels the floor, follows scent, six-legged, head high on a long neck, a frill behind the head, armoured, air magic, drawn to light | fit 0.804 plausible 0.916 reads 0.899 total 0.865
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(19618), girth: Fx::from_raw(36720) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15296), girth: Fx::from_raw(35893) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(17449), girth: Fx::from_raw(36476) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(23626), mass: Fx::from_raw(44032), pitch: Fx::from_raw(0), speed: Fx::from_raw(15577), reaction: Fx::from_raw(29852), aggression: Fx::from_raw(32818), tempo: Fx::from_raw(33504), guard: Fx::from_raw(35824) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 1, 0) },
            },
        fit: 52714, plausible: 60044, reads: 58923, total: 56719,
        description: "medium, sharp-eyed, feels the floor, follows scent, six-legged, head high on a long neck, a frill behind the head, armoured, air magic, drawn to light",
    },
    // Great Wood | huge/hunt/charge | huge, sharp-eyed, feels the floor, four-legged, head high on a long neck, stinging tail, armoured, air magic | fit 0.765 plausible 0.944 reads 0.952 total 0.875
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15447), girth: Fx::from_raw(30079) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14007), girth: Fx::from_raw(41226) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Feelers, tail_tip: TailTip::Sting, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(40336), mass: Fx::from_raw(40941), pitch: Fx::from_raw(446), speed: Fx::from_raw(22278), reaction: Fx::from_raw(25265), aggression: Fx::from_raw(35435), tempo: Fx::from_raw(23102), guard: Fx::from_raw(22108) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 2, 0) },
            },
        fit: 50125, plausible: 61897, reads: 62403, total: 57365,
        description: "huge, sharp-eyed, feels the floor, four-legged, head high on a long neck, stinging tail, armoured, air magic",
    },
    // Great Wood | medium/hunt/ambush | medium, sharp-eyed, feels the floor, four-legged, leans back, front high, a frill behind the head, glows, air magic, lies in wait | fit 0.788 plausible 0.867 reads 0.936 total 0.859
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29660), girth: Fx::from_raw(26788) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19368), girth: Fx::from_raw(36133) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(16649), mass: Fx::from_raw(39332), pitch: Fx::from_raw(21844), speed: Fx::from_raw(18492), reaction: Fx::from_raw(27130), aggression: Fx::from_raw(24060), tempo: Fx::from_raw(25767), guard: Fx::from_raw(7362) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(25910), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 3, 0) },
            },
        fit: 51631, plausible: 56827, reads: 61312, total: 56318,
        description: "medium, sharp-eyed, feels the floor, four-legged, leans back, front high, a frill behind the head, glows, air magic, lies in wait",
    },
    // Great Wood | huge/graze/ranged | huge, sharp-eyed, broad, long tail, hooves, rolls into a ball, armoured, spits, air magic | fit 0.780 plausible 0.893 reads 0.984 total 0.879
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24151), girth: Fx::from_raw(33185) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22948), girth: Fx::from_raw(37354) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(43400), mass: Fx::from_raw(42232), pitch: Fx::from_raw(4830), speed: Fx::from_raw(21931), reaction: Fx::from_raw(39796), aggression: Fx::from_raw(16765), tempo: Fx::from_raw(21048), guard: Fx::from_raw(10364) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 1, 0) },
            },
        fit: 51106, plausible: 58500, reads: 64486, total: 57637,
        description: "huge, sharp-eyed, broad, long tail, hooves, rolls into a ball, armoured, spits, air magic",
    },
    // Great Wood | tiny/hunt/flees | tiny, sharp-eyed, follows scent, eight-legged, long tail, air magic, runs from the large | fit 0.802 plausible 0.932 reads 0.843 total 0.849
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33508), girth: Fx::from_raw(29128) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32836), girth: Fx::from_raw(21233) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35170), girth: Fx::from_raw(23977) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31044), girth: Fx::from_raw(23863) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(3260), mass: Fx::from_raw(29401), pitch: Fx::from_raw(382), speed: Fx::from_raw(37237), reaction: Fx::from_raw(32190), aggression: Fx::from_raw(33129), tempo: Fx::from_raw(31595), guard: Fx::from_raw(6509) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 2, 0) },
            },
        fit: 52556, plausible: 61062, reads: 55247, total: 55624,
        description: "tiny, sharp-eyed, follows scent, eight-legged, long tail, air magic, runs from the large",
    },
    // Great Wood | tiny/hunt/ambush | tiny, sharp-eyed, hears you move, four-legged, long-legged, a frill behind the head, long tail, flies, air magic, lies in wait, guards a den | fit 0.802 plausible 0.901 reads 0.861 total 0.847
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(65536), girth: Fx::from_raw(15773) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46754), girth: Fx::from_raw(6572) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49089), girth: Fx::from_raw(4355) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(3240), mass: Fx::from_raw(32326), pitch: Fx::from_raw(1075), speed: Fx::from_raw(29114), reaction: Fx::from_raw(30427), aggression: Fx::from_raw(42468), tempo: Fx::from_raw(46514), guard: Fx::from_raw(12386) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(524288), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 0, 0) },
            },
        fit: 52556, plausible: 59068, reads: 56433, total: 55540,
        description: "tiny, sharp-eyed, hears you move, four-legged, long-legged, a frill behind the head, long tail, flies, air magic, lies in wait, guards a den",
    },
    // Great Wood | tiny/graze/charge | tiny, sharp-eyed, hears you move, follows scent, two-legged, a sail on its back, long tail, talons, flies, air magic, drawn to light | fit 0.955 plausible 0.650 reads 0.835 total 0.837
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(64443), girth: Fx::from_raw(11336) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(22285), girth: Fx::from_raw(31711) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(4534), mass: Fx::from_raw(27290), pitch: Fx::from_raw(16874), speed: Fx::from_raw(46588), reaction: Fx::from_raw(44000), aggression: Fx::from_raw(27280), tempo: Fx::from_raw(45306), guard: Fx::from_raw(19117) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 0, 0) },
            },
        fit: 62606, plausible: 42599, reads: 54692, total: 54834,
        description: "tiny, sharp-eyed, hears you move, follows scent, two-legged, a sail on its back, long tail, talons, flies, air magic, drawn to light",
    },
    // Great Wood | large/graze/ambush | large, sharp-eyed, follows scent, two-legged, a sail on its back, talons, flies, shape magic, lies in wait | fit 0.908 plausible 0.715 reads 0.886 total 0.852
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(61755), girth: Fx::from_raw(16208) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(27742), girth: Fx::from_raw(30917) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(31767), mass: Fx::from_raw(29558), pitch: Fx::from_raw(5384), speed: Fx::from_raw(45732), reaction: Fx::from_raw(26998), aggression: Fx::from_raw(15572), tempo: Fx::from_raw(41271), guard: Fx::from_raw(17916) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::None, 0, 0) },
            },
        fit: 59535, plausible: 46838, reads: 58035, total: 55835,
        description: "large, sharp-eyed, follows scent, two-legged, a sail on its back, talons, flies, shape magic, lies in wait",
    },
    // Great Wood | tiny/hunt/ranged | tiny, sharp-eyed, feels the floor, hears you move, 3 legged segments, long-legged, burrows, spits, shape magic | fit 0.808 plausible 0.787 reads 0.960 total 0.856
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51514), girth: Fx::from_raw(4276) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(0), mass: Fx::from_raw(40644), pitch: Fx::from_raw(2371), speed: Fx::from_raw(19068), reaction: Fx::from_raw(26432), aggression: Fx::from_raw(39000), tempo: Fx::from_raw(28881), guard: Fx::from_raw(11079) },
                form: Form { trunk: 3, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::None, 3, 0) },
            },
        fit: 52953, plausible: 51571, reads: 62938, total: 56102,
        description: "tiny, sharp-eyed, feels the floor, hears you move, 3 legged segments, long-legged, burrows, spits, shape magic",
    },
    // Great Wood | tiny/browse/charge | tiny, sharp-eyed, six-legged, long tail, burrows, glows, shape magic, with a touch of air, drawn to light | fit 0.763 plausible 0.825 reads 0.884 total 0.821
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19439), girth: Fx::from_raw(34015) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29736), girth: Fx::from_raw(27392) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(30220), girth: Fx::from_raw(30358) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(3897), mass: Fx::from_raw(32159), pitch: Fx::from_raw(142), speed: Fx::from_raw(33303), reaction: Fx::from_raw(30936), aggression: Fx::from_raw(19485), tempo: Fx::from_raw(46269), guard: Fx::from_raw(4976) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(13633), spit: false, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::Air, 3, 2) },
            },
        fit: 50001, plausible: 54094, reads: 57952, total: 53807,
        description: "tiny, sharp-eyed, six-legged, long tail, burrows, glows, shape magic, with a touch of air, drawn to light",
    },
    // Great Wood | medium/browse/ambush | medium, sharp-eyed, follows scent, two-legged, head high on a long neck, talons, burrows, stone magic, lies in wait | fit 0.828 plausible 0.606 reads 0.935 total 0.810
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(37633), girth: Fx::from_raw(16165) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(25995), mass: Fx::from_raw(34374), pitch: Fx::from_raw(4550), speed: Fx::from_raw(37254), reaction: Fx::from_raw(27134), aggression: Fx::from_raw(17587), tempo: Fx::from_raw(38294), guard: Fx::from_raw(22492) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0) },
            },
        fit: 54265, plausible: 39721, reads: 61254, total: 53075,
        description: "medium, sharp-eyed, follows scent, two-legged, head high on a long neck, talons, burrows, stone magic, lies in wait",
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
