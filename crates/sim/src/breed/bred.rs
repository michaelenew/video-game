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
            },
        fit: 61545, plausible: 55245, reads: 51991, total: 56626,
        description: "small, a swarm of 57, sees in the dark, broad, club tail, rolls into a ball, armoured, eats the fallen",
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
    // Underfall | large/hunt/armour | large, sees in the dark, 2 legged segments, low and flat, rolls into a ball | fit 0.794 plausible 0.981 reads 0.934 total 0.890
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(10951), girth: Fx::from_raw(30861) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33848), mass: Fx::from_raw(44284), pitch: Fx::from_raw(374), speed: Fx::from_raw(19065), reaction: Fx::from_raw(27842), aggression: Fx::from_raw(30049), tempo: Fx::from_raw(32922), guard: Fx::from_raw(33665) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 52016, plausible: 64303, reads: 61195, total: 58300,
        description: "large, sees in the dark, 2 legged segments, low and flat, rolls into a ball",
    },
    // Underfall | huge/filter/charge | huge, sees in the dark, club tail, limbless, lives in the water, stone magic | fit 0.921 plausible 0.928 reads 0.916 total 0.921
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Filter, mode: Mode::Charge },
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
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(44391), mass: Fx::from_raw(33135), pitch: Fx::from_raw(1430), speed: Fx::from_raw(40219), reaction: Fx::from_raw(26476), aggression: Fx::from_raw(16060), tempo: Fx::from_raw(39732), guard: Fx::from_raw(7557) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Water, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 1, 0) },
            },
        fit: 60349, plausible: 60846, reads: 60005, total: 60352,
        description: "huge, sees in the dark, club tail, limbless, lives in the water, stone magic",
    },
    // Underfall | large/browse/ambush | large, sees in the dark, hears you move, six-legged, head high on a long neck, a sail on its back, long tail, hooves, stone magic, lies in wait | fit 0.847 plausible 0.871 reads 0.958 total 0.892
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(29710), girth: Fx::from_raw(31053) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17607), girth: Fx::from_raw(33688) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23629), girth: Fx::from_raw(36795) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(36497), mass: Fx::from_raw(41674), pitch: Fx::from_raw(1495), speed: Fx::from_raw(19531), reaction: Fx::from_raw(34931), aggression: Fx::from_raw(16417), tempo: Fx::from_raw(21603), guard: Fx::from_raw(2354) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 55537, plausible: 57053, reads: 62768, total: 58446,
        description: "large, sees in the dark, hears you move, six-legged, head high on a long neck, a sail on its back, long tail, hooves, stone magic, lies in wait",
    },
    // Underfall | large/filter/flees | large, sees in the dark, six-legged, swims and wades, stone magic, runs from the large | fit 0.901 plausible 0.785 reads 0.936 total 0.884
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Filter, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35631), girth: Fx::from_raw(28758) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35161), girth: Fx::from_raw(27512) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(24123), girth: Fx::from_raw(21036) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(34912), mass: Fx::from_raw(26409), pitch: Fx::from_raw(18064), speed: Fx::from_raw(45854), reaction: Fx::from_raw(39972), aggression: Fx::from_raw(17287), tempo: Fx::from_raw(44590), guard: Fx::from_raw(49402) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 59067, plausible: 51431, reads: 61319, total: 57946,
        description: "large, sees in the dark, six-legged, swims and wades, stone magic, runs from the large",
    },
    // Underfall | tiny/browse/ranged | tiny, sees in the dark, six-legged, head high on a long neck, blade tail, hooves, glows, spits, stone magic, drawn to light | fit 0.861 plausible 0.848 reads 0.951 total 0.889
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20469), girth: Fx::from_raw(39204) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Blade, length: Fx::from_raw(18345), girth: Fx::from_raw(34571) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24743), girth: Fx::from_raw(38851) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(5515), mass: Fx::from_raw(45077), pitch: Fx::from_raw(0), speed: Fx::from_raw(15573), reaction: Fx::from_raw(33483), aggression: Fx::from_raw(18050), tempo: Fx::from_raw(19502), guard: Fx::from_raw(3608) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(47723), spit: true, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 56415, plausible: 55589, reads: 62334, total: 58280,
        description: "tiny, sees in the dark, six-legged, head high on a long neck, blade tail, hooves, glows, spits, stone magic, drawn to light",
    },
    // Underfall | huge/scavenge/flees | huge, sees in the dark, hears you move, four-legged, leans back, front high, a sail on its back, long tail, hooves, stone magic, guards a den, eats the fallen, drawn to light, bolts with its herd | fit 0.941 plausible 0.665 reads 0.876 total 0.849
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24571), girth: Fx::from_raw(40487) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16402), girth: Fx::from_raw(35726) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(40650), mass: Fx::from_raw(38630), pitch: Fx::from_raw(21844), speed: Fx::from_raw(17301), reaction: Fx::from_raw(24925), aggression: Fx::from_raw(39347), tempo: Fx::from_raw(20630), guard: Fx::from_raw(5241) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(425984), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0) },
            },
        fit: 61687, plausible: 43599, reads: 57409, total: 55667,
        description: "huge, sees in the dark, hears you move, four-legged, leans back, front high, a sail on its back, long tail, hooves, stone magic, guards a den, eats the fallen, drawn to light, bolts with its herd",
    },
    // Underfall | medium/scavenge/charge | medium, dim-eyed, sees in the dark, feels the floor, hears you move, follows scent, six-legged, head high on a long neck, a frill behind the head, hooves, stone magic, guards a den, eats the fallen | fit 0.973 plausible 0.592 reads 0.940 total 0.866
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(29975), girth: Fx::from_raw(33439) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30853), girth: Fx::from_raw(25906) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(29355), girth: Fx::from_raw(31672) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(29192), mass: Fx::from_raw(35623), pitch: Fx::from_raw(12202), speed: Fx::from_raw(26448), reaction: Fx::from_raw(37085), aggression: Fx::from_raw(23699), tempo: Fx::from_raw(23694), guard: Fx::from_raw(18239) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Poor, dark: true, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(458752), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 63763, plausible: 38778, reads: 61603, total: 56760,
        description: "medium, dim-eyed, sees in the dark, feels the floor, hears you move, follows scent, six-legged, head high on a long neck, a frill behind the head, hooves, stone magic, guards a den, eats the fallen",
    },
    // Underfall | large/hunt/charge | large, sees in the dark, feels the floor, two-legged, long-legged, a sail on its back, stone magic | fit 0.794 plausible 0.766 reads 0.939 total 0.838
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51124), girth: Fx::from_raw(5721) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(37339), mass: Fx::from_raw(37937), pitch: Fx::from_raw(862), speed: Fx::from_raw(21705), reaction: Fx::from_raw(26117), aggression: Fx::from_raw(42756), tempo: Fx::from_raw(39565), guard: Fx::from_raw(8679) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0) },
            },
        fit: 52060, plausible: 50176, reads: 61545, total: 54908,
        description: "large, sees in the dark, feels the floor, two-legged, long-legged, a sail on its back, stone magic",
    },
    // Underfall | medium/graze/charge | medium, sharp-eyed, hears you move, six-legged, hunched, rear high, a sail on its back, long tail, hooves, stone magic, shuns light | fit 0.695 plausible 0.894 reads 0.938 total 0.830
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21575), girth: Fx::from_raw(37992) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Blade, length: Fx::from_raw(20095), girth: Fx::from_raw(40735) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23771), girth: Fx::from_raw(35320) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(23689), mass: Fx::from_raw(44404), pitch: Fx::from_raw(23885), speed: Fx::from_raw(22716), reaction: Fx::from_raw(29666), aggression: Fx::from_raw(22432), tempo: Fx::from_raw(21805), guard: Fx::from_raw(13390) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 45548, plausible: 58574, reads: 61458, total: 54373,
        description: "medium, sharp-eyed, hears you move, six-legged, hunched, rear high, a sail on its back, long tail, hooves, stone magic, shuns light",
    },
    // Underfall | medium/browse/ranged | medium, sees in the dark, four-legged, head high on a long neck, long tail, spits, stone magic, guards a den, bolts with its herd | fit 0.857 plausible 0.738 reads 0.896 total 0.841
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
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(29941), girth: Fx::from_raw(18080) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26299), girth: Fx::from_raw(25317) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(23697), mass: Fx::from_raw(27932), pitch: Fx::from_raw(592), speed: Fx::from_raw(45965), reaction: Fx::from_raw(33459), aggression: Fx::from_raw(29645), tempo: Fx::from_raw(35575), guard: Fx::from_raw(2274) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(458752), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0) },
            },
        fit: 56165, plausible: 48377, reads: 58711, total: 55109,
        description: "medium, sees in the dark, four-legged, head high on a long neck, long tail, spits, stone magic, guards a den, bolts with its herd",
    },
    // Underfall | medium/hunt/charge | medium, sees in the dark, sees only what moves, eight-legged, head high on a long neck, club tail, dark magic, guards a den | fit 0.804 plausible 0.888 reads 0.905 total 0.860
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31335), girth: Fx::from_raw(28132) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34733), girth: Fx::from_raw(22047) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36380), girth: Fx::from_raw(23437) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33822), girth: Fx::from_raw(26322) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(23071), mass: Fx::from_raw(31509), pitch: Fx::from_raw(550), speed: Fx::from_raw(36072), reaction: Fx::from_raw(35111), aggression: Fx::from_raw(50987), tempo: Fx::from_raw(34664), guard: Fx::from_raw(11425) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(655360), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Dark, schools: Schools::new(super::School::Dark, super::School::None, 2, 0) },
            },
        fit: 52687, plausible: 58203, reads: 59316, total: 56386,
        description: "medium, sees in the dark, sees only what moves, eight-legged, head high on a long neck, club tail, dark magic, guards a den",
    },
    // Underfall | small/hunt/flees | small, sees in the dark, four-legged, long-legged, a sail on its back, long tail, talons, armoured, light magic, drawn to light, bolts with its herd | fit 0.809 plausible 0.837 reads 0.911 total 0.852
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45090), girth: Fx::from_raw(13353) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(41248), girth: Fx::from_raw(18507) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(6600), mass: Fx::from_raw(34629), pitch: Fx::from_raw(1072), speed: Fx::from_raw(21308), reaction: Fx::from_raw(30204), aggression: Fx::from_raw(41657), tempo: Fx::from_raw(30520), guard: Fx::from_raw(16725) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Light, schools: Schools::new(super::School::Light, super::School::None, 3, 0) },
            },
        fit: 53000, plausible: 54836, reads: 59730, total: 55814,
        description: "small, sees in the dark, four-legged, long-legged, a sail on its back, long tail, talons, armoured, light magic, drawn to light, bolts with its herd",
    },
    // Underfall | huge/hunt/ranged | huge, sharp-eyed, feels the floor, hears you move, eight-legged, hunched, rear high, a frill behind the head, swims and wades, spits, dark magic, lies in wait | fit 0.745 plausible 0.758 reads 0.927 total 0.812
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35195), girth: Fx::from_raw(26167) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32094), girth: Fx::from_raw(18973) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37563), girth: Fx::from_raw(22718) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25011), girth: Fx::from_raw(34326) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(42962), mass: Fx::from_raw(31349), pitch: Fx::from_raw(29751), speed: Fx::from_raw(50531), reaction: Fx::from_raw(29877), aggression: Fx::from_raw(44126), tempo: Fx::from_raw(46511), guard: Fx::from_raw(33) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Dark, schools: Schools::new(super::School::Dark, super::School::None, 2, 0) },
            },
        fit: 48819, plausible: 49662, reads: 60729, total: 53198,
        description: "huge, sharp-eyed, feels the floor, hears you move, eight-legged, hunched, rear high, a frill behind the head, swims and wades, spits, dark magic, lies in wait",
    },
    // Underfall | large/hunt/ranged | large, sees in the dark, four-legged, long tail, flies, spits, air magic, guards a den | fit 0.765 plausible 0.825 reads 0.844 total 0.807
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(56181), girth: Fx::from_raw(15256) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14830), girth: Fx::from_raw(34417) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24117), girth: Fx::from_raw(32965) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29357), mass: Fx::from_raw(28778), pitch: Fx::from_raw(181), speed: Fx::from_raw(35745), reaction: Fx::from_raw(39950), aggression: Fx::from_raw(39808), tempo: Fx::from_raw(45875), guard: Fx::from_raw(5566) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(851968), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 0, 0) },
            },
        fit: 50108, plausible: 54048, reads: 55294, total: 52908,
        description: "large, sees in the dark, four-legged, long tail, flies, spits, air magic, guards a den",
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
    // Great Wood | medium/graze/flees | medium, sharp-eyed, hears you move, four-legged, hunched, rear high, hooves, air magic, runs from the large | fit 0.911 plausible 0.831 reads 0.890 total 0.884
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35437), girth: Fx::from_raw(29155) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24561), girth: Fx::from_raw(38006) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17902), mass: Fx::from_raw(33423), pitch: Fx::from_raw(19689), speed: Fx::from_raw(47531), reaction: Fx::from_raw(32182), aggression: Fx::from_raw(34970), tempo: Fx::from_raw(31029), guard: Fx::from_raw(15308) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 1, 0) },
            },
        fit: 59715, plausible: 54462, reads: 58321, total: 57913,
        description: "medium, sharp-eyed, hears you move, four-legged, hunched, rear high, hooves, air magic, runs from the large",
    },
    // Great Wood | medium/hunt/ranged | medium, sharp-eyed, hears you move, six-legged, leans back, front high, burrows, spits, air magic | fit 0.790 plausible 0.870 reads 0.921 total 0.856
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30448), girth: Fx::from_raw(27057) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32223), girth: Fx::from_raw(27438) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33289), girth: Fx::from_raw(25842) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18076), mass: Fx::from_raw(29577), pitch: Fx::from_raw(21844), speed: Fx::from_raw(37498), reaction: Fx::from_raw(39152), aggression: Fx::from_raw(43048), tempo: Fx::from_raw(40980), guard: Fx::from_raw(16179) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 1, 0) },
            },
        fit: 51748, plausible: 57017, reads: 60366, total: 56081,
        description: "medium, sharp-eyed, hears you move, six-legged, leans back, front high, burrows, spits, air magic",
    },
    // Great Wood | small/graze/flees | small, sharp-eyed, feels the floor, two-legged, a sail on its back, long tail, flies, air magic, runs from the large | fit 0.912 plausible 0.764 reads 0.850 total 0.853
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(61200), girth: Fx::from_raw(15249) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(21666), girth: Fx::from_raw(31941) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(12081), mass: Fx::from_raw(24198), pitch: Fx::from_raw(0), speed: Fx::from_raw(46060), reaction: Fx::from_raw(26418), aggression: Fx::from_raw(18455), tempo: Fx::from_raw(45407), guard: Fx::from_raw(11566) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 0, 0) },
            },
        fit: 59753, plausible: 50099, reads: 55736, total: 55933,
        description: "small, sharp-eyed, feels the floor, two-legged, a sail on its back, long tail, flies, air magic, runs from the large",
    },
    // Great Wood | medium/browse/ambush | medium, sharp-eyed, feels the floor, follows scent, four-legged, head high on a long neck, leans back, front high, hooves, air magic, lies in wait | fit 0.865 plausible 0.854 reads 0.917 total 0.880
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24691), girth: Fx::from_raw(33495) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30867), girth: Fx::from_raw(26621) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(13705), mass: Fx::from_raw(35989), pitch: Fx::from_raw(21844), speed: Fx::from_raw(36771), reaction: Fx::from_raw(39003), aggression: Fx::from_raw(19628), tempo: Fx::from_raw(22528), guard: Fx::from_raw(5121) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 1, 0) },
            },
        fit: 56688, plausible: 55941, reads: 60089, total: 57691,
        description: "medium, sharp-eyed, feels the floor, follows scent, four-legged, head high on a long neck, leans back, front high, hooves, air magic, lies in wait",
    },
    // Great Wood | medium/hunt/charge | medium, sharp-eyed, feels the floor, four-legged, head high on a long neck, hunched, rear high, blade tail, flies, air magic | fit 0.790 plausible 0.894 reads 0.855 total 0.839
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(55179), girth: Fx::from_raw(17483) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(21383), girth: Fx::from_raw(23725) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(28029), girth: Fx::from_raw(29610) }),
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(25909), mass: Fx::from_raw(24187), pitch: Fx::from_raw(25662), speed: Fx::from_raw(39508), reaction: Fx::from_raw(34729), aggression: Fx::from_raw(46176), tempo: Fx::from_raw(45706), guard: Fx::from_raw(1582) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 0, 0) },
            },
        fit: 51781, plausible: 58602, reads: 56028, total: 54972,
        description: "medium, sharp-eyed, feels the floor, four-legged, head high on a long neck, hunched, rear high, blade tail, flies, air magic",
    },
    // Great Wood | small/hunt/flees | small, sharp-eyed, feels the floor, eight-legged, leans back, front high, long tail, hooves, air magic, bolts with its herd | fit 0.801 plausible 0.821 reads 0.879 total 0.833
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23425), girth: Fx::from_raw(34199) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13881), girth: Fx::from_raw(32864) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18569), girth: Fx::from_raw(34494) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26349), girth: Fx::from_raw(34989) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(7759), mass: Fx::from_raw(34772), pitch: Fx::from_raw(21844), speed: Fx::from_raw(32395), reaction: Fx::from_raw(38451), aggression: Fx::from_raw(41287), tempo: Fx::from_raw(24748), guard: Fx::from_raw(14982) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 2, 0) },
            },
        fit: 52480, plausible: 53777, reads: 57582, total: 54589,
        description: "small, sharp-eyed, feels the floor, eight-legged, leans back, front high, long tail, hooves, air magic, bolts with its herd",
    },
    // Great Wood | tiny/hunt/flees | tiny, sharp-eyed, follows scent, four-legged, long-legged, long tail, talons, air magic, drawn to light, bolts with its herd | fit 0.802 plausible 0.890 reads 0.805 total 0.825
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48875), girth: Fx::from_raw(10553) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(41738), girth: Fx::from_raw(8404) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(1875), mass: Fx::from_raw(36419), pitch: Fx::from_raw(0), speed: Fx::from_raw(23548), reaction: Fx::from_raw(32673), aggression: Fx::from_raw(35879), tempo: Fx::from_raw(34685), guard: Fx::from_raw(9955) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 1, 0) },
            },
        fit: 52574, plausible: 58316, reads: 52754, total: 54072,
        description: "tiny, sharp-eyed, follows scent, four-legged, long-legged, long tail, talons, air magic, drawn to light, bolts with its herd",
    },
    // Great Wood | huge/hunt/charge | huge, sharp-eyed, two-legged, hooves, air magic, drawn to light | fit 0.731 plausible 0.779 reads 0.956 total 0.822
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22858), girth: Fx::from_raw(39164) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(39734), mass: Fx::from_raw(44708), pitch: Fx::from_raw(0), speed: Fx::from_raw(28820), reaction: Fx::from_raw(18667), aggression: Fx::from_raw(38964), tempo: Fx::from_raw(22570), guard: Fx::from_raw(25518) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 1, 0) },
            },
        fit: 47925, plausible: 51071, reads: 62685, total: 53877,
        description: "huge, sharp-eyed, two-legged, hooves, air magic, drawn to light",
    },
    // Great Wood | medium/hunt/ambush | medium, sharp-eyed, feels the floor, six-legged, head high on a long neck, burrows, shape magic, lies in wait, drawn to light | fit 0.786 plausible 0.816 reads 0.942 total 0.848
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(17679), girth: Fx::from_raw(32805) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16567), girth: Fx::from_raw(30399) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(16422), girth: Fx::from_raw(34458) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(23011), mass: Fx::from_raw(44659), pitch: Fx::from_raw(95), speed: Fx::from_raw(29615), reaction: Fx::from_raw(37300), aggression: Fx::from_raw(37145), tempo: Fx::from_raw(35107), guard: Fx::from_raw(21964) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::None, 3, 0) },
            },
        fit: 51519, plausible: 53467, reads: 61749, total: 55586,
        description: "medium, sharp-eyed, feels the floor, six-legged, head high on a long neck, burrows, shape magic, lies in wait, drawn to light",
    },
    // Great Wood | tiny/graze/swarm | tiny, a swarm of 200, sharp-eyed, follows scent, two-legged, leans back, front high, a frill behind the head, long tail, talons, flies, shape magic, lies in wait | fit 0.912 plausible 0.694 reads 0.800 total 0.818
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(61957), girth: Fx::from_raw(13480) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(26903), girth: Fx::from_raw(36833) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(4366), mass: Fx::from_raw(23549), pitch: Fx::from_raw(29399), speed: Fx::from_raw(45034), reaction: Fx::from_raw(38105), aggression: Fx::from_raw(18311), tempo: Fx::from_raw(46476), guard: Fx::from_raw(14888) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 200, spread: Fx::from_raw(393216) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::None, 0, 0) },
            },
        fit: 59784, plausible: 45459, reads: 52438, total: 53631,
        description: "tiny, a swarm of 200, sharp-eyed, follows scent, two-legged, leans back, front high, a frill behind the head, long tail, talons, flies, shape magic, lies in wait",
    },
    // Great Wood | large/graze/ambush | large, sharp-eyed, feels the floor, 3 legged segments, long-legged, burrows, shape magic, lies in wait, guards a den, bolts with its herd | fit 0.901 plausible 0.703 reads 0.890 total 0.847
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
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49164), girth: Fx::from_raw(5971) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32884), mass: Fx::from_raw(35874), pitch: Fx::from_raw(318), speed: Fx::from_raw(21470), reaction: Fx::from_raw(26583), aggression: Fx::from_raw(19768), tempo: Fx::from_raw(31449), guard: Fx::from_raw(12143) },
                form: Form { trunk: 3, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(720896), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::None, 3, 0) },
            },
        fit: 59019, plausible: 46053, reads: 58341, total: 55540,
        description: "large, sharp-eyed, feels the floor, 3 legged segments, long-legged, burrows, shape magic, lies in wait, guards a den, bolts with its herd",
    },
    // Great Wood | tiny/scavenge/ranged | tiny, sharp-eyed, four-legged, a frill behind the head, blade tail, armoured, spits, stone magic, eats the fallen | fit 0.708 plausible 0.939 reads 0.822 total 0.805
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(29714), girth: Fx::from_raw(28322) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(29974), girth: Fx::from_raw(27906) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Blade, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(4087), mass: Fx::from_raw(27699), pitch: Fx::from_raw(626), speed: Fx::from_raw(48762), reaction: Fx::from_raw(40294), aggression: Fx::from_raw(34532), tempo: Fx::from_raw(47617), guard: Fx::from_raw(10687) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0) },
            },
        fit: 46379, plausible: 61534, reads: 53843, total: 52780,
        description: "tiny, sharp-eyed, four-legged, a frill behind the head, blade tail, armoured, spits, stone magic, eats the fallen",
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
