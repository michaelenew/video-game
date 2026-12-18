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
    // Underfall | tiny/scavenge/swarm | tiny, a swarm of 29, sees in the dark, four-legged, head high on a long neck, a sail on its back, long tail, hooves, eats the fallen | fit 0.939 plausible 0.967 reads 0.870 total 0.922
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "carcass-fed mite swarm, in the carcass's lee",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25523), girth: Fx::from_raw(37371) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25896), girth: Fx::from_raw(36019) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(5687), mass: Fx::from_raw(44712), pitch: Fx::from_raw(224), speed: Fx::from_raw(46270), reaction: Fx::from_raw(20308), aggression: Fx::from_raw(28416), tempo: Fx::from_raw(21556), guard: Fx::from_raw(17504) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 29, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61554, plausible: 63367, reads: 57043, total: 60428,
        description: "tiny, a swarm of 29, sees in the dark, four-legged, head high on a long neck, a sail on its back, long tail, hooves, eats the fallen",
    },
    // Underfall | small/scavenge/flees | small, sees in the dark, hears you move, follows scent, four-legged, long tail, talons, eats the fallen, drawn to light, runs from the large | fit 0.972 plausible 0.735 reads 0.787 total 0.848
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "blind floor scavenger that works by touch and water",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(30571), girth: Fx::from_raw(24344) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(29084), girth: Fx::from_raw(34330) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(12647), mass: Fx::from_raw(25857), pitch: Fx::from_raw(1394), speed: Fx::from_raw(44350), reaction: Fx::from_raw(37410), aggression: Fx::from_raw(24119), tempo: Fx::from_raw(46656), guard: Fx::from_raw(5380) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 63669, plausible: 48193, reads: 51551, total: 55558,
        description: "small, sees in the dark, hears you move, follows scent, four-legged, long tail, talons, eats the fallen, drawn to light, runs from the large",
    },
    // Underfall | small/hunt/ambush | small, 4 legged segments, low and flat, sucker feet, clings to walls and roof, blood magic, drops on prey | fit 0.539 plausible 0.862 reads 0.928 total 0.756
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
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Sucker, length: Fx::from_raw(21742), girth: Fx::from_raw(28824) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(10771), mass: Fx::from_raw(25417), pitch: Fx::from_raw(1083), speed: Fx::from_raw(39773), reaction: Fx::from_raw(34503), aggression: Fx::from_raw(48783), tempo: Fx::from_raw(47062), guard: Fx::from_raw(0) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Perfect, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Blood },
            },
        fit: 35304, plausible: 56489, reads: 60802, total: 49524,
        description: "small, 4 legged segments, low and flat, sucker feet, clings to walls and roof, blood magic, drops on prey",
    },
    // Underfall | medium/hunt/ambush | medium, four-legged, low and flat, long tail, sucker feet, clings to walls and roof, drops on prey | fit 0.567 plausible 0.855 reads 0.864 total 0.743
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(12074), girth: Fx::from_raw(34001) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(14604), girth: Fx::from_raw(30562) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(27012), mass: Fx::from_raw(24178), pitch: Fx::from_raw(0), speed: Fx::from_raw(32285), reaction: Fx::from_raw(41645), aggression: Fx::from_raw(43425), tempo: Fx::from_raw(38325), guard: Fx::from_raw(6410) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Perfect, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 37166, plausible: 56019, reads: 56630, total: 48691,
        description: "medium, four-legged, low and flat, long tail, sucker feet, clings to walls and roof, drops on prey",
    },
    // Underfall | large/hunt/ambush | large, sharp-eyed, feels the floor, hears you move, follows scent, limbless, swims and wades, lies in wait | fit 0.799 plausible 0.792 reads 0.892 total 0.830
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "deep-pool ambusher that pulls a body off the bank",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32373), mass: Fx::from_raw(32526), pitch: Fx::from_raw(4689), speed: Fx::from_raw(27511), reaction: Fx::from_raw(26666), aggression: Fx::from_raw(52934), tempo: Fx::from_raw(41178), guard: Fx::from_raw(7166) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52368, plausible: 51903, reads: 58431, total: 54373,
        description: "large, sharp-eyed, feels the floor, hears you move, follows scent, limbless, swims and wades, lies in wait",
    },
    // Underfall | small/filter/swarm | small, a swarm of 91, sees in the dark, hears you move, 4 legged segments, long-legged, swims and wades, armoured, drawn to light | fit 0.910 plausible 0.751 reads 0.791 total 0.828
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43413), girth: Fx::from_raw(7517) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(12547), mass: Fx::from_raw(38479), pitch: Fx::from_raw(4201), speed: Fx::from_raw(18537), reaction: Fx::from_raw(26279), aggression: Fx::from_raw(18387), tempo: Fx::from_raw(36985), guard: Fx::from_raw(17294) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 91, spread: Fx::from_raw(589824) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59611, plausible: 49201, reads: 51828, total: 54284,
        description: "small, a swarm of 91, sees in the dark, hears you move, 4 legged segments, long-legged, swims and wades, armoured, drawn to light",
    },
    // Underfall | large/scavenge/charge | large, sees in the dark, six-legged, long-legged, head high on a long neck, a frill behind the head, club tail, talons, armoured, eats the fallen, drawn to light | fit 0.936 plausible 0.953 reads 0.984 total 0.957
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(46218), girth: Fx::from_raw(14568) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(51100), girth: Fx::from_raw(6491) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41599), girth: Fx::from_raw(14235) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(38595), mass: Fx::from_raw(37925), pitch: Fx::from_raw(998), speed: Fx::from_raw(20320), reaction: Fx::from_raw(36664), aggression: Fx::from_raw(17870), tempo: Fx::from_raw(21993), guard: Fx::from_raw(11472) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61348, plausible: 62446, reads: 64516, total: 62731,
        description: "large, sees in the dark, six-legged, long-legged, head high on a long neck, a frill behind the head, club tail, talons, armoured, eats the fallen, drawn to light",
    },
    // Underfall | huge/scavenge/charge | huge, sees in the dark, follows scent, six-legged, long-legged, a sail on its back, eats the fallen, drawn to light | fit 0.944 plausible 0.887 reads 0.930 total 0.925
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45103), girth: Fx::from_raw(8261) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47913), girth: Fx::from_raw(9283) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44370), girth: Fx::from_raw(9161) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(39772), mass: Fx::from_raw(35206), pitch: Fx::from_raw(3088), speed: Fx::from_raw(21668), reaction: Fx::from_raw(35268), aggression: Fx::from_raw(39691), tempo: Fx::from_raw(32041), guard: Fx::from_raw(18690) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61865, plausible: 58108, reads: 60963, total: 60610,
        description: "huge, sees in the dark, follows scent, six-legged, long-legged, a sail on its back, eats the fallen, drawn to light",
    },
    // Underfall | large/scavenge/ranged | large, sees in the dark, follows scent, four-legged, a frill behind the head, club tail, hooves, spits, eats the fallen | fit 0.954 plausible 0.852 reads 0.910 total 0.913
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35250), girth: Fx::from_raw(19287) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22715), girth: Fx::from_raw(34276) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(35859), mass: Fx::from_raw(38072), pitch: Fx::from_raw(181), speed: Fx::from_raw(18360), reaction: Fx::from_raw(26690), aggression: Fx::from_raw(36030), tempo: Fx::from_raw(20424), guard: Fx::from_raw(11527) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 62543, plausible: 55819, reads: 59623, total: 59840,
        description: "large, sees in the dark, follows scent, four-legged, a frill behind the head, club tail, hooves, spits, eats the fallen",
    },
    // Underfall | huge/scavenge/flees | huge, sees in the dark, feels the floor, a frill behind the head, long tail, limbless, armoured, eats the fallen, runs from the large | fit 0.935 plausible 0.851 reads 0.964 total 0.925
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Flees },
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
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(42373), mass: Fx::from_raw(33474), pitch: Fx::from_raw(81), speed: Fx::from_raw(20420), reaction: Fx::from_raw(27875), aggression: Fx::from_raw(35840), tempo: Fx::from_raw(42138), guard: Fx::from_raw(7740) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61304, plausible: 55802, reads: 63194, total: 60590,
        description: "huge, sees in the dark, feels the floor, a frill behind the head, long tail, limbless, armoured, eats the fallen, runs from the large",
    },
    // Underfall | medium/scavenge/charge | medium, sees in the dark, 12 legged segments, long-legged, eats the fallen, shuns light | fit 0.936 plausible 0.906 reads 0.867 total 0.904
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48494), girth: Fx::from_raw(3853) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(28000), mass: Fx::from_raw(36606), pitch: Fx::from_raw(823), speed: Fx::from_raw(21478), reaction: Fx::from_raw(26563), aggression: Fx::from_raw(40368), tempo: Fx::from_raw(29909), guard: Fx::from_raw(6662) },
                form: Form { trunk: 12, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61331, plausible: 59382, reads: 56826, total: 59267,
        description: "medium, sees in the dark, 12 legged segments, long-legged, eats the fallen, shuns light",
    },
    // Underfall | large/scavenge/ambush | large, sees in the dark, feels the floor, four-legged, long-legged, a frill behind the head, lies in wait, eats the fallen | fit 0.959 plausible 0.708 reads 0.991 total 0.908
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47124), girth: Fx::from_raw(7399) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45845), girth: Fx::from_raw(5133) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33525), mass: Fx::from_raw(40739), pitch: Fx::from_raw(1140), speed: Fx::from_raw(17672), reaction: Fx::from_raw(24456), aggression: Fx::from_raw(28076), tempo: Fx::from_raw(11584), guard: Fx::from_raw(22696) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62868, plausible: 46405, reads: 64953, total: 59482,
        description: "large, sees in the dark, feels the floor, four-legged, long-legged, a frill behind the head, lies in wait, eats the fallen",
    },
    // Underfall | small/scavenge/charge | small, sees in the dark, hears you move, four-legged, long-legged, hooves, armoured, eats the fallen, drawn to light | fit 0.961 plausible 0.831 reads 0.854 total 0.891
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25593), girth: Fx::from_raw(35334) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42547), girth: Fx::from_raw(16976) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(8038), mass: Fx::from_raw(44045), pitch: Fx::from_raw(1262), speed: Fx::from_raw(30777), reaction: Fx::from_raw(24263), aggression: Fx::from_raw(38224), tempo: Fx::from_raw(21638), guard: Fx::from_raw(16714) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62969, plausible: 54484, reads: 55941, total: 58387,
        description: "small, sees in the dark, hears you move, four-legged, long-legged, hooves, armoured, eats the fallen, drawn to light",
    },
    // Underfall | large/filter/flees | large, sees in the dark, follows scent, eight-legged, long-legged, a frill behind the head, hooves, swims and wades, drawn to light, runs from the large | fit 0.908 plausible 0.829 reads 0.924 total 0.894
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Filter, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49414), girth: Fx::from_raw(13122) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48544), girth: Fx::from_raw(8225) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51333), girth: Fx::from_raw(9632) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(47696), girth: Fx::from_raw(7871) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(33973), mass: Fx::from_raw(36576), pitch: Fx::from_raw(1419), speed: Fx::from_raw(22680), reaction: Fx::from_raw(29350), aggression: Fx::from_raw(13628), tempo: Fx::from_raw(19947), guard: Fx::from_raw(12599) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59526, plausible: 54315, reads: 60558, total: 58584,
        description: "large, sees in the dark, follows scent, eight-legged, long-legged, a frill behind the head, hooves, swims and wades, drawn to light, runs from the large",
    },
    // Underfall | huge/hunt/ambush | huge, sees in the dark, broad, talons, rolls into a ball, armoured, lies in wait | fit 0.761 plausible 0.961 reads 0.985 total 0.890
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15553), girth: Fx::from_raw(33079) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Talon, length: Fx::from_raw(16501), girth: Fx::from_raw(35738) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(48156), mass: Fx::from_raw(47672), pitch: Fx::from_raw(0), speed: Fx::from_raw(16711), reaction: Fx::from_raw(24425), aggression: Fx::from_raw(31756), tempo: Fx::from_raw(9496), guard: Fx::from_raw(16292) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49885, plausible: 62971, reads: 64578, total: 58299,
        description: "huge, sees in the dark, broad, talons, rolls into a ball, armoured, lies in wait",
    },
    // Underfall | large/scavenge/flees | large, sees in the dark, six-legged, a sail on its back, long tail, guards a den, eats the fallen, bolts with its herd | fit 0.938 plausible 0.899 reads 0.871 total 0.905
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30153), girth: Fx::from_raw(27992) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35977), girth: Fx::from_raw(19420) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(28644), girth: Fx::from_raw(19744) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(32185), mass: Fx::from_raw(30879), pitch: Fx::from_raw(1629), speed: Fx::from_raw(44207), reaction: Fx::from_raw(34618), aggression: Fx::from_raw(16730), tempo: Fx::from_raw(38100), guard: Fx::from_raw(3504) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(524288), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61474, plausible: 58924, reads: 57071, total: 59295,
        description: "large, sees in the dark, six-legged, a sail on its back, long tail, guards a den, eats the fallen, bolts with its herd",
    },
    // Underfall | large/hunt/flees | large, sees in the dark, four-legged, head high on a long neck, a frill behind the head, armoured, bolts with its herd | fit 0.794 plausible 0.956 reads 0.942 total 0.887
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32061), girth: Fx::from_raw(28845) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(31571), girth: Fx::from_raw(28864) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33563), mass: Fx::from_raw(32590), pitch: Fx::from_raw(323), speed: Fx::from_raw(40877), reaction: Fx::from_raw(30629), aggression: Fx::from_raw(40357), tempo: Fx::from_raw(44616), guard: Fx::from_raw(11781) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52041, plausible: 62679, reads: 61749, total: 58098,
        description: "large, sees in the dark, four-legged, head high on a long neck, a frill behind the head, armoured, bolts with its herd",
    },
    // Underfall | tiny/scavenge/charge | tiny, sees in the dark, feels the floor, six-legged, long-legged, long tail, talons, eats the fallen | fit 0.961 plausible 0.900 reads 0.792 total 0.887
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(49331), girth: Fx::from_raw(9585) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42283), girth: Fx::from_raw(7777) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51720), girth: Fx::from_raw(5466) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(2485), mass: Fx::from_raw(37718), pitch: Fx::from_raw(0), speed: Fx::from_raw(19885), reaction: Fx::from_raw(26839), aggression: Fx::from_raw(40410), tempo: Fx::from_raw(35175), guard: Fx::from_raw(1605) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62984, plausible: 59013, reads: 51885, total: 58106,
        description: "tiny, sees in the dark, feels the floor, six-legged, long-legged, long tail, talons, eats the fallen",
    },
    // Underfall | large/browse/ranged | large, sees in the dark, follows scent, four-legged, head high on a long neck, long tail, hooves, spits | fit 0.851 plausible 0.955 reads 0.954 total 0.913
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Claw, length: Fx::from_raw(23080), girth: Fx::from_raw(36117) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27623), girth: Fx::from_raw(43880) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(34447), mass: Fx::from_raw(46879), pitch: Fx::from_raw(977), speed: Fx::from_raw(43135), reaction: Fx::from_raw(24031), aggression: Fx::from_raw(26936), tempo: Fx::from_raw(22013), guard: Fx::from_raw(20397) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 55771, plausible: 62577, reads: 62490, total: 59824,
        description: "large, sees in the dark, follows scent, four-legged, head high on a long neck, long tail, hooves, spits",
    },
    // Underfall | huge/browse/ambush | huge, sharp-eyed, sees only what moves, hears you move, follows scent, four-legged, long-legged, head high on a long neck, a sail on its back, long tail, armoured, lies in wait | fit 0.812 plausible 0.912 reads 0.923 total 0.876
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(49156), girth: Fx::from_raw(6187) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48149), girth: Fx::from_raw(13593) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(39387), mass: Fx::from_raw(41421), pitch: Fx::from_raw(3736), speed: Fx::from_raw(20749), reaction: Fx::from_raw(25918), aggression: Fx::from_raw(15902), tempo: Fx::from_raw(43486), guard: Fx::from_raw(13592) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 53227, plausible: 59801, reads: 60467, total: 57404,
        description: "huge, sharp-eyed, sees only what moves, hears you move, follows scent, four-legged, long-legged, head high on a long neck, a sail on its back, long tail, armoured, lies in wait",
    },
    // Underfall | small/browse/flees | small, sees in the dark, hears you move, six-legged, long tail, hooves, bolts with its herd | fit 0.868 plausible 0.910 reads 0.859 total 0.875
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22291), girth: Fx::from_raw(39663) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13337), girth: Fx::from_raw(33599) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(12328), girth: Fx::from_raw(38935) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11395), mass: Fx::from_raw(41960), pitch: Fx::from_raw(1327), speed: Fx::from_raw(27783), reaction: Fx::from_raw(32504), aggression: Fx::from_raw(29298), tempo: Fx::from_raw(22809), guard: Fx::from_raw(10360) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56903, plausible: 59620, reads: 56315, total: 57376,
        description: "small, sees in the dark, hears you move, six-legged, long tail, hooves, bolts with its herd",
    },
    // Underfall | small/scavenge/swarm | small, a swarm of 41, sees in the dark, hears you move, six-legged, long-legged, a frill behind the head, long tail, eats the fallen | fit 0.961 plausible 0.825 reads 0.873 total 0.896
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48957), girth: Fx::from_raw(4898) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50636), girth: Fx::from_raw(7463) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(54249), girth: Fx::from_raw(6749) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(6297), mass: Fx::from_raw(34393), pitch: Fx::from_raw(313), speed: Fx::from_raw(19963), reaction: Fx::from_raw(29711), aggression: Fx::from_raw(38190), tempo: Fx::from_raw(34754), guard: Fx::from_raw(23032) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 41, spread: Fx::from_raw(327680) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62974, plausible: 54082, reads: 57240, total: 58744,
        description: "small, a swarm of 41, sees in the dark, hears you move, six-legged, long-legged, a frill behind the head, long tail, eats the fallen",
    },
    // Underfall | large/browse/ambush | large, sees in the dark, eight-legged, long-legged, head high on a long neck, a frill behind the head, blade tail, armoured, lies in wait, guards a den | fit 0.837 plausible 0.879 reads 0.875 total 0.860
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37910), girth: Fx::from_raw(20438) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37312), girth: Fx::from_raw(16005) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42560), girth: Fx::from_raw(14907) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(32791), girth: Fx::from_raw(26301) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Blade, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(38741), mass: Fx::from_raw(32376), pitch: Fx::from_raw(315), speed: Fx::from_raw(45816), reaction: Fx::from_raw(35780), aggression: Fx::from_raw(16620), tempo: Fx::from_raw(46278), guard: Fx::from_raw(8101) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(655360), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 54827, plausible: 57592, reads: 57322, total: 56391,
        description: "large, sees in the dark, eight-legged, long-legged, head high on a long neck, a frill behind the head, blade tail, armoured, lies in wait, guards a den",
    },
    // Underfall | medium/browse/ranged | medium, sees in the dark, sees only what moves, hears you move, six-legged, head high on a long neck, hunched, rear high, long tail, spits, guards a den | fit 0.867 plausible 0.825 reads 0.887 total 0.863
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35029), girth: Fx::from_raw(24627) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35244), girth: Fx::from_raw(19376) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31507), girth: Fx::from_raw(23574) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17768), mass: Fx::from_raw(33066), pitch: Fx::from_raw(28222), speed: Fx::from_raw(24516), reaction: Fx::from_raw(32441), aggression: Fx::from_raw(27509), tempo: Fx::from_raw(28236), guard: Fx::from_raw(27976) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(393216), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 56833, plausible: 54044, reads: 58107, total: 56581,
        description: "medium, sees in the dark, sees only what moves, hears you move, six-legged, head high on a long neck, hunched, rear high, long tail, spits, guards a den",
    },
    // Underfall | large/hunt/ranged | large, sees in the dark, sees only what moves, four-legged, long-legged, head high on a long neck, spits, drawn to light | fit 0.788 plausible 0.901 reads 0.948 total 0.873
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50251), girth: Fx::from_raw(2298) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48091), girth: Fx::from_raw(7023) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(37320), mass: Fx::from_raw(37467), pitch: Fx::from_raw(4247), speed: Fx::from_raw(18040), reaction: Fx::from_raw(29747), aggression: Fx::from_raw(34569), tempo: Fx::from_raw(24072), guard: Fx::from_raw(16062) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 51671, plausible: 59067, reads: 62156, total: 57189,
        description: "large, sees in the dark, sees only what moves, four-legged, long-legged, head high on a long neck, spits, drawn to light",
    },
    // Underfall | small/hunt/ranged | small, sees in the dark, hears you move, two-legged, a frill behind the head, flies, glows, spits | fit 0.784 plausible 0.921 reads 0.834 total 0.836
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(65536), girth: Fx::from_raw(15849) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(21320), girth: Fx::from_raw(19534) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11615), mass: Fx::from_raw(19819), pitch: Fx::from_raw(38877), speed: Fx::from_raw(45177), reaction: Fx::from_raw(40748), aggression: Fx::from_raw(26564), tempo: Fx::from_raw(46554), guard: Fx::from_raw(31462) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(40989), spit: true, magic: Magic::None },
            },
        fit: 51349, plausible: 60371, reads: 54675, total: 54768,
        description: "small, sees in the dark, hears you move, two-legged, a frill behind the head, flies, glows, spits",
    },
    // Underfall | huge/browse/flees | huge, sharp-eyed, feels the floor, six-legged, head high on a long neck, a frill behind the head, long tail, talons, shuns light, bolts with its herd | fit 0.729 plausible 0.958 reads 0.880 total 0.839
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(30479), girth: Fx::from_raw(19624) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35790), girth: Fx::from_raw(25279) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35350), girth: Fx::from_raw(28060) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(39515), mass: Fx::from_raw(31987), pitch: Fx::from_raw(495), speed: Fx::from_raw(44654), reaction: Fx::from_raw(37110), aggression: Fx::from_raw(15956), tempo: Fx::from_raw(45514), guard: Fx::from_raw(12994) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 47803, plausible: 62794, reads: 57700, total: 55014,
        description: "huge, sharp-eyed, feels the floor, six-legged, head high on a long neck, a frill behind the head, long tail, talons, shuns light, bolts with its herd",
    },
    // Underfall | small/scavenge/ranged | small, sees in the dark, eight-legged, head high on a long neck, long tail, hooves, spits, guards a den, eats the fallen | fit 0.939 plausible 0.838 reads 0.778 total 0.857
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(34057), girth: Fx::from_raw(33351) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34727), girth: Fx::from_raw(17433) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33128), girth: Fx::from_raw(18802) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(35774), girth: Fx::from_raw(23489) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9734), mass: Fx::from_raw(33578), pitch: Fx::from_raw(653), speed: Fx::from_raw(45408), reaction: Fx::from_raw(28778), aggression: Fx::from_raw(16700), tempo: Fx::from_raw(44801), guard: Fx::from_raw(8954) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(851968), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 61543, plausible: 54951, reads: 50964, total: 56192,
        description: "small, sees in the dark, eight-legged, head high on a long neck, long tail, hooves, spits, guards a den, eats the fallen",
    },
    // Underfall | medium/graze/ranged | medium, sees in the dark, follows scent, broad, rolls into a ball, armoured, spits, guards a den | fit 0.758 plausible 0.824 reads 0.910 total 0.828
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(53861), girth: Fx::from_raw(3757) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(20964), girth: Fx::from_raw(32660) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(20312), mass: Fx::from_raw(37356), pitch: Fx::from_raw(1569), speed: Fx::from_raw(28630), reaction: Fx::from_raw(26394), aggression: Fx::from_raw(17991), tempo: Fx::from_raw(45311), guard: Fx::from_raw(16413) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(983040), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 49690, plausible: 53995, reads: 59652, total: 54252,
        description: "medium, sees in the dark, follows scent, broad, rolls into a ball, armoured, spits, guards a den",
    },
    // Underfall | tiny/browse/ambush | tiny, sees in the dark, sees only what moves, six-legged, long-legged, head high on a long neck, long tail, lies in wait | fit 0.864 plausible 0.949 reads 0.742 total 0.842
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(27208), girth: Fx::from_raw(26961) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40034), girth: Fx::from_raw(20020) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22481), girth: Fx::from_raw(29515) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(3643), mass: Fx::from_raw(30042), pitch: Fx::from_raw(0), speed: Fx::from_raw(51720), reaction: Fx::from_raw(38181), aggression: Fx::from_raw(17423), tempo: Fx::from_raw(45886), guard: Fx::from_raw(3585) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56611, plausible: 62206, reads: 48599, total: 55205,
        description: "tiny, sees in the dark, sees only what moves, six-legged, long-legged, head high on a long neck, long tail, lies in wait",
    },
    // Underfall | large/graze/ambush | large, sees in the dark, follows scent, 5 legged segments, low and flat, rolls into a ball, armoured, lies in wait | fit 0.748 plausible 0.798 reads 0.858 total 0.799
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29009), girth: Fx::from_raw(8841) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33718), mass: Fx::from_raw(43602), pitch: Fx::from_raw(2937), speed: Fx::from_raw(20549), reaction: Fx::from_raw(26599), aggression: Fx::from_raw(15797), tempo: Fx::from_raw(32917), guard: Fx::from_raw(33635) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49040, plausible: 52327, reads: 56258, total: 52388,
        description: "large, sees in the dark, follows scent, 5 legged segments, low and flat, rolls into a ball, armoured, lies in wait",
    },
    // Underfall | medium/graze/swarm | medium, a swarm of 29, sees in the dark, two-legged, long-legged, talons, drawn to light | fit 0.752 plausible 0.661 reads 0.903 total 0.782
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(48262), girth: Fx::from_raw(6795) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Burden },
                sliders: Sliders { size: Fx::from_raw(21052), mass: Fx::from_raw(37053), pitch: Fx::from_raw(0), speed: Fx::from_raw(20972), reaction: Fx::from_raw(27614), aggression: Fx::from_raw(22583), tempo: Fx::from_raw(30215), guard: Fx::from_raw(17822) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 29, spread: Fx::from_raw(458752) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49293, plausible: 43331, reads: 59157, total: 51254,
        description: "medium, a swarm of 29, sees in the dark, two-legged, long-legged, talons, drawn to light",
    },
    // Great Wood | large/graze/flees | large, sharp-eyed, feels the floor, follows scent, eight-legged, long-legged, a frill behind the head, runs from the large | fit 0.949 plausible 0.951 reads 0.903 total 0.933
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "fast grazer of the clearing grass, bolts to the trunks",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45538), girth: Fx::from_raw(6999) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48456), girth: Fx::from_raw(3276) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49596), girth: Fx::from_raw(8952) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43120), girth: Fx::from_raw(6712) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32942), mass: Fx::from_raw(34480), pitch: Fx::from_raw(2216), speed: Fx::from_raw(19713), reaction: Fx::from_raw(33079), aggression: Fx::from_raw(16019), tempo: Fx::from_raw(26466), guard: Fx::from_raw(9817) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62192, plausible: 62338, reads: 59188, total: 61177,
        description: "large, sharp-eyed, feels the floor, follows scent, eight-legged, long-legged, a frill behind the head, runs from the large",
    },
    // Great Wood | huge/graze/armour | huge, sharp-eyed, hears you move, 2 legged segments, low and flat, rolls into a ball, armoured | fit 0.905 plausible 0.983 reads 0.858 total 0.908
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(9552), girth: Fx::from_raw(34158) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(40615), mass: Fx::from_raw(47029), pitch: Fx::from_raw(937), speed: Fx::from_raw(18892), reaction: Fx::from_raw(26764), aggression: Fx::from_raw(15863), tempo: Fx::from_raw(60542), guard: Fx::from_raw(21193) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59291, plausible: 64398, reads: 56244, total: 59501,
        description: "huge, sharp-eyed, hears you move, 2 legged segments, low and flat, rolls into a ball, armoured",
    },
    // Great Wood | small/hunt/ranged | small, sharp-eyed, eight-legged, long-legged, head high on a long neck, long tail, talons, armoured, spits | fit 0.764 plausible 0.948 reads 0.950 total 0.875
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "branch-dwelling spitter that hits a body on a limb from above",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(48225), girth: Fx::from_raw(5368) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(55574), girth: Fx::from_raw(8550) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49627), girth: Fx::from_raw(8029) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45775), girth: Fx::from_raw(3861) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(7483), mass: Fx::from_raw(36812), pitch: Fx::from_raw(1590), speed: Fx::from_raw(20773), reaction: Fx::from_raw(30820), aggression: Fx::from_raw(30912), tempo: Fx::from_raw(25319), guard: Fx::from_raw(12009) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 50090, plausible: 62135, reads: 62242, total: 57354,
        description: "small, sharp-eyed, eight-legged, long-legged, head high on a long neck, long tail, talons, armoured, spits",
    },
    // Great Wood | small/scavenge/swarm | small, a swarm of 96, sharp-eyed, feels the floor, follows scent, 2 legged segments, long-legged, burrows, spits, eats the fallen | fit 0.752 plausible 0.735 reads 0.952 total 0.818
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "leaf-litter and deadwood swarm on fallen crown debris",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48893), girth: Fx::from_raw(9763) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(10630), mass: Fx::from_raw(40791), pitch: Fx::from_raw(2007), speed: Fx::from_raw(19433), reaction: Fx::from_raw(26432), aggression: Fx::from_raw(22311), tempo: Fx::from_raw(34277), guard: Fx::from_raw(17877) },
                form: Form { trunk: 2, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 96, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 49283, plausible: 48196, reads: 62407, total: 53604,
        description: "small, a swarm of 96, sharp-eyed, feels the floor, follows scent, 2 legged segments, long-legged, burrows, spits, eats the fallen",
    },
    // Great Wood | large/hunt/ambush | large, sharp-eyed, a sail on its back, limbless, armoured, lies in wait, guards a den | fit 0.746 plausible 0.990 reads 0.976 total 0.887
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "stalks from a trunk or prop roots, drops on a body in the open",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(32659), mass: Fx::from_raw(37618), pitch: Fx::from_raw(0), speed: Fx::from_raw(21481), reaction: Fx::from_raw(26441), aggression: Fx::from_raw(38593), tempo: Fx::from_raw(32152), guard: Fx::from_raw(11510) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(589824), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48860, plausible: 64903, reads: 63933, total: 58146,
        description: "large, sharp-eyed, a sail on its back, limbless, armoured, lies in wait, guards a den",
    },
    // Great Wood | large/graze/charge | large, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, long-legged, a sail on its back, stinging tail | fit 0.947 plausible 0.951 reads 0.955 total 0.951
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47178), girth: Fx::from_raw(14207) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(53395), girth: Fx::from_raw(6782) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51176), girth: Fx::from_raw(11979) }),
                    Some(LimbPair { role: Role::Strike, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45129), girth: Fx::from_raw(17121) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Sting, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(38030), mass: Fx::from_raw(36550), pitch: Fx::from_raw(15), speed: Fx::from_raw(21444), reaction: Fx::from_raw(32888), aggression: Fx::from_raw(36868), tempo: Fx::from_raw(25847), guard: Fx::from_raw(8519) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62093, plausible: 62346, reads: 62564, total: 62321,
        description: "large, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, long-legged, a sail on its back, stinging tail",
    },
    // Great Wood | large/graze/ranged | large, sharp-eyed, feels the floor, follows scent, four-legged, a sail on its back, club tail, hooves, spits | fit 0.941 plausible 0.955 reads 0.957 total 0.950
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(29103), girth: Fx::from_raw(41805) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26929), girth: Fx::from_raw(39657) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(35800), mass: Fx::from_raw(44340), pitch: Fx::from_raw(351), speed: Fx::from_raw(45670), reaction: Fx::from_raw(18649), aggression: Fx::from_raw(28091), tempo: Fx::from_raw(18188), guard: Fx::from_raw(30559) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 61672, plausible: 62557, reads: 62708, total: 62255,
        description: "large, sharp-eyed, feels the floor, follows scent, four-legged, a sail on its back, club tail, hooves, spits",
    },
    // Great Wood | small/graze/charge | small, sharp-eyed, hears you move, a frill behind the head, tunnels, armoured | fit 0.904 plausible 0.964 reads 0.955 total 0.937
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(11191), mass: Fx::from_raw(32944), pitch: Fx::from_raw(324), speed: Fx::from_raw(22751), reaction: Fx::from_raw(26047), aggression: Fx::from_raw(14651), tempo: Fx::from_raw(55099), guard: Fx::from_raw(8798) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59264, plausible: 63160, reads: 62565, total: 61393,
        description: "small, sharp-eyed, hears you move, a frill behind the head, tunnels, armoured",
    },
    // Great Wood | medium/graze/ranged | medium, sharp-eyed, hears you move, six-legged, a frill behind the head, stinging tail, armoured, spits | fit 0.910 plausible 0.923 reads 0.930 total 0.920
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38696), girth: Fx::from_raw(13043) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35395), girth: Fx::from_raw(21588) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32490), girth: Fx::from_raw(24478) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Sting, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(25925), mass: Fx::from_raw(33548), pitch: Fx::from_raw(2110), speed: Fx::from_raw(23228), reaction: Fx::from_raw(28696), aggression: Fx::from_raw(17500), tempo: Fx::from_raw(23888), guard: Fx::from_raw(13051) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 59632, plausible: 60471, reads: 60974, total: 60311,
        description: "medium, sharp-eyed, hears you move, six-legged, a frill behind the head, stinging tail, armoured, spits",
    },
    // Great Wood | medium/graze/charge | medium, sharp-eyed, feels the floor, hears you move, four-legged, long tail, hooves | fit 0.953 plausible 0.903 reads 0.864 total 0.910
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27681), girth: Fx::from_raw(37811) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23911), girth: Fx::from_raw(31251) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(23239), mass: Fx::from_raw(34007), pitch: Fx::from_raw(0), speed: Fx::from_raw(50240), reaction: Fx::from_raw(31682), aggression: Fx::from_raw(41008), tempo: Fx::from_raw(28754), guard: Fx::from_raw(4912) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62485, plausible: 59195, reads: 56638, total: 59616,
        description: "medium, sharp-eyed, feels the floor, hears you move, four-legged, long tail, hooves",
    },
    // Great Wood | tiny/graze/ranged | tiny, sharp-eyed, hears you move, six-legged, long-legged, a frill behind the head, blade tail, burrows, armoured, spits, lies in wait | fit 0.905 plausible 0.886 reads 0.913 total 0.903
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46808), girth: Fx::from_raw(6932) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51553), girth: Fx::from_raw(7662) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48814), girth: Fx::from_raw(5533) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Blade, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(1108), mass: Fx::from_raw(39222), pitch: Fx::from_raw(5561), speed: Fx::from_raw(19596), reaction: Fx::from_raw(27561), aggression: Fx::from_raw(18141), tempo: Fx::from_raw(40908), guard: Fx::from_raw(22642) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 59300, plausible: 58075, reads: 59856, total: 59188,
        description: "tiny, sharp-eyed, hears you move, six-legged, long-legged, a frill behind the head, blade tail, burrows, armoured, spits, lies in wait",
    },
    // Great Wood | small/graze/ranged | small, sharp-eyed, feels the floor, 3 legged segments, long-legged, spits | fit 0.912 plausible 0.974 reads 0.818 total 0.895
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(48225), girth: Fx::from_raw(3451) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(12733), mass: Fx::from_raw(39989), pitch: Fx::from_raw(2188), speed: Fx::from_raw(20581), reaction: Fx::from_raw(28047), aggression: Fx::from_raw(16636), tempo: Fx::from_raw(38579), guard: Fx::from_raw(6698) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 59749, plausible: 63824, reads: 53628, total: 58625,
        description: "small, sharp-eyed, feels the floor, 3 legged segments, long-legged, spits",
    },
    // Great Wood | medium/graze/swarm | medium, a swarm of 30, sharp-eyed, feels the floor, four-legged, long-legged, long tail, armoured | fit 0.911 plausible 0.915 reads 0.864 total 0.896
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44571), girth: Fx::from_raw(11645) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47180), girth: Fx::from_raw(9027) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(20170), mass: Fx::from_raw(36775), pitch: Fx::from_raw(12370), speed: Fx::from_raw(20067), reaction: Fx::from_raw(30664), aggression: Fx::from_raw(17409), tempo: Fx::from_raw(44808), guard: Fx::from_raw(18131) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 30, spread: Fx::from_raw(393216) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59696, plausible: 59987, reads: 56627, total: 58694,
        description: "medium, a swarm of 30, sharp-eyed, feels the floor, four-legged, long-legged, long tail, armoured",
    },
    // Great Wood | huge/browse/charge | huge, sharp-eyed, hears you move, four-legged, head high on a long neck, a frill behind the head, hooves, glows | fit 0.807 plausible 0.973 reads 0.917 total 0.887
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21200), girth: Fx::from_raw(41035) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29828), girth: Fx::from_raw(27797) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(40147), mass: Fx::from_raw(40183), pitch: Fx::from_raw(682), speed: Fx::from_raw(44387), reaction: Fx::from_raw(29596), aggression: Fx::from_raw(17740), tempo: Fx::from_raw(20874), guard: Fx::from_raw(23950) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(17329), spit: false, magic: Magic::None },
            },
        fit: 52904, plausible: 63768, reads: 60089, total: 58134,
        description: "huge, sharp-eyed, hears you move, four-legged, head high on a long neck, a frill behind the head, hooves, glows",
    },
    // Great Wood | tiny/graze/charge | tiny, sharp-eyed, follows scent, 5 legged segments, long-legged, drawn to light | fit 0.912 plausible 0.981 reads 0.795 total 0.889
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47305), girth: Fx::from_raw(8878) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(3379), mass: Fx::from_raw(38993), pitch: Fx::from_raw(0), speed: Fx::from_raw(19573), reaction: Fx::from_raw(27592), aggression: Fx::from_raw(16028), tempo: Fx::from_raw(31853), guard: Fx::from_raw(4364) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59786, plausible: 64304, reads: 52133, total: 58236,
        description: "tiny, sharp-eyed, follows scent, 5 legged segments, long-legged, drawn to light",
    },
    // Great Wood | small/graze/swarm | small, a swarm of 105, sharp-eyed, feels the floor, follows scent, six-legged, leans back, front high, a frill behind the head, long tail, talons, runs from the large | fit 0.955 plausible 0.855 reads 0.802 total 0.877
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(31389), girth: Fx::from_raw(23960) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16172), girth: Fx::from_raw(29762) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27303), girth: Fx::from_raw(32751) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(6774), mass: Fx::from_raw(33230), pitch: Fx::from_raw(23727), speed: Fx::from_raw(39669), reaction: Fx::from_raw(32535), aggression: Fx::from_raw(18920), tempo: Fx::from_raw(44588), guard: Fx::from_raw(3028) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 105, spread: Fx::from_raw(327680) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62599, plausible: 56016, reads: 52574, total: 57444,
        description: "small, a swarm of 105, sharp-eyed, feels the floor, follows scent, six-legged, leans back, front high, a frill behind the head, long tail, talons, runs from the large",
    },
    // Great Wood | medium/graze/ambush | medium, sharp-eyed, feels the floor, four-legged, flies, lies in wait, guards a den | fit 0.912 plausible 0.807 reads 0.886 total 0.876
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
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(40818), girth: Fx::from_raw(15805) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14347), girth: Fx::from_raw(22861) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23860), girth: Fx::from_raw(34992) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(13356), mass: Fx::from_raw(27390), pitch: Fx::from_raw(0), speed: Fx::from_raw(39494), reaction: Fx::from_raw(42537), aggression: Fx::from_raw(16818), tempo: Fx::from_raw(41848), guard: Fx::from_raw(12807) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(327680), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59745, plausible: 52899, reads: 58035, total: 57435,
        description: "medium, sharp-eyed, feels the floor, four-legged, flies, lies in wait, guards a den",
    },
    // Great Wood | medium/hunt/ambush | medium, sharp-eyed, hears you move, follows scent, four-legged, long-legged, head high on a long neck, a sail on its back, flies, lies in wait | fit 0.801 plausible 0.896 reads 0.942 total 0.874
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Pad, length: Fx::from_raw(62185), girth: Fx::from_raw(14805) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49599), girth: Fx::from_raw(8382) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46979), girth: Fx::from_raw(11993) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(27172), mass: Fx::from_raw(27262), pitch: Fx::from_raw(11122), speed: Fx::from_raw(33167), reaction: Fx::from_raw(37846), aggression: Fx::from_raw(32651), tempo: Fx::from_raw(37608), guard: Fx::from_raw(9348) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52479, plausible: 58724, reads: 61749, total: 57284,
        description: "medium, sharp-eyed, hears you move, follows scent, four-legged, long-legged, head high on a long neck, a sail on its back, flies, lies in wait",
    },
    // Great Wood | huge/hunt/ranged | huge, sharp-eyed, broad, rolls into a ball, armoured, spits | fit 0.724 plausible 0.928 reads 0.989 total 0.868
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34941), girth: Fx::from_raw(17409) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16628), girth: Fx::from_raw(36854) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(42517), mass: Fx::from_raw(41820), pitch: Fx::from_raw(720), speed: Fx::from_raw(16407), reaction: Fx::from_raw(27856), aggression: Fx::from_raw(40466), tempo: Fx::from_raw(23970), guard: Fx::from_raw(15661) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 47418, plausible: 60820, reads: 64807, total: 56854,
        description: "huge, sharp-eyed, broad, rolls into a ball, armoured, spits",
    },
    // Great Wood | large/browse/charge | large, sharp-eyed, feels the floor, follows scent, two-legged, head high on a long neck, a sail on its back, long tail, talons, flies, drawn to light | fit 0.847 plausible 0.944 reads 0.834 total 0.867
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(61196), girth: Fx::from_raw(19916) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(21083), girth: Fx::from_raw(25502) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(31345), mass: Fx::from_raw(16495), pitch: Fx::from_raw(35719), speed: Fx::from_raw(46165), reaction: Fx::from_raw(35482), aggression: Fx::from_raw(16913), tempo: Fx::from_raw(46029), guard: Fx::from_raw(33724) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55513, plausible: 61884, reads: 54634, total: 56798,
        description: "large, sharp-eyed, feels the floor, follows scent, two-legged, head high on a long neck, a sail on its back, long tail, talons, flies, drawn to light",
    },
    // Great Wood | large/hunt/charge | large, sharp-eyed, follows scent, four-legged, a sail on its back, long tail, hooves | fit 0.778 plausible 0.961 reads 0.951 total 0.884
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18154), girth: Fx::from_raw(35350) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23508), girth: Fx::from_raw(41374) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(34348), mass: Fx::from_raw(41254), pitch: Fx::from_raw(1029), speed: Fx::from_raw(14648), reaction: Fx::from_raw(24385), aggression: Fx::from_raw(37166), tempo: Fx::from_raw(20819), guard: Fx::from_raw(20222) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51011, plausible: 62992, reads: 62319, total: 57964,
        description: "large, sharp-eyed, follows scent, four-legged, a sail on its back, long tail, hooves",
    },
    // Great Wood | medium/browse/swarm | medium, a swarm of 105, sharp-eyed, feels the floor, four-legged, long tail, flies, spits, drawn to light, runs from the large | fit 0.852 plausible 0.823 reads 0.872 total 0.852
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(65536), girth: Fx::from_raw(14708) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34944), girth: Fx::from_raw(23735) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32918), girth: Fx::from_raw(29033) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(13386), mass: Fx::from_raw(30571), pitch: Fx::from_raw(969), speed: Fx::from_raw(44053), reaction: Fx::from_raw(43056), aggression: Fx::from_raw(17017), tempo: Fx::from_raw(44115), guard: Fx::from_raw(14668) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 105, spread: Fx::from_raw(327680) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 55856, plausible: 53956, reads: 57172, total: 55841,
        description: "medium, a swarm of 105, sharp-eyed, feels the floor, four-legged, long tail, flies, spits, drawn to light, runs from the large",
    },
    // Great Wood | medium/browse/flees | medium, sharp-eyed, feels the floor, follows scent, four-legged, head high on a long neck, hooves, bolts with its herd | fit 0.857 plausible 0.897 reads 0.869 total 0.871
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(28398), girth: Fx::from_raw(31455) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(30386), girth: Fx::from_raw(33175) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(24346), mass: Fx::from_raw(41950), pitch: Fx::from_raw(0), speed: Fx::from_raw(42609), reaction: Fx::from_raw(35782), aggression: Fx::from_raw(21015), tempo: Fx::from_raw(24405), guard: Fx::from_raw(10800) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56151, plausible: 58815, reads: 56982, total: 57107,
        description: "medium, sharp-eyed, feels the floor, follows scent, four-legged, head high on a long neck, hooves, bolts with its herd",
    },
    // Great Wood | medium/browse/ranged | medium, sharp-eyed, follows scent, two-legged, long-legged, stinging tail, burrows, spits | fit 0.841 plausible 0.737 reads 0.957 total 0.856
    Bred {
        place: 1,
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45148), girth: Fx::from_raw(10881) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Sting, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(19481), mass: Fx::from_raw(35456), pitch: Fx::from_raw(1126), speed: Fx::from_raw(24294), reaction: Fx::from_raw(34914), aggression: Fx::from_raw(19867), tempo: Fx::from_raw(41403), guard: Fx::from_raw(10827) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 55139, plausible: 48298, reads: 62710, total: 56078,
        description: "medium, sharp-eyed, follows scent, two-legged, long-legged, stinging tail, burrows, spits",
    },
    // Great Wood | medium/hunt/flees | medium, sharp-eyed, follows scent, six-legged, head high on a long neck, a frill behind the head, long tail, burrows, drawn to light, bolts with its herd | fit 0.791 plausible 0.901 reads 0.859 total 0.842
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(22802), girth: Fx::from_raw(22407) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14788), girth: Fx::from_raw(26710) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24190), girth: Fx::from_raw(30092) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(14667), mass: Fx::from_raw(29555), pitch: Fx::from_raw(554), speed: Fx::from_raw(40905), reaction: Fx::from_raw(33915), aggression: Fx::from_raw(58555), tempo: Fx::from_raw(45974), guard: Fx::from_raw(2404) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51867, plausible: 59033, reads: 56277, total: 55202,
        description: "medium, sharp-eyed, follows scent, six-legged, head high on a long neck, a frill behind the head, long tail, burrows, drawn to light, bolts with its herd",
    },
    // Great Wood | large/hunt/armour | large, sharp-eyed, feels the floor, four-legged, burrows, armoured | fit 0.770 plausible 0.856 reads 0.910 total 0.841
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Stub, tip: Tip::Blade, length: Fx::from_raw(35933), girth: Fx::from_raw(13809) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(23212), girth: Fx::from_raw(15848) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(20122), girth: Fx::from_raw(14205) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(35190), mass: Fx::from_raw(21683), pitch: Fx::from_raw(45349), speed: Fx::from_raw(37637), reaction: Fx::from_raw(62847), aggression: Fx::from_raw(44449), tempo: Fx::from_raw(46239), guard: Fx::from_raw(52538) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 50477, plausible: 56130, reads: 59625, total: 55092,
        description: "large, sharp-eyed, feels the floor, four-legged, burrows, armoured",
    },
    // Great Wood | large/browse/ambush | large, sharp-eyed, four-legged, head high on a long neck, burrows, lies in wait, drawn to light | fit 0.765 plausible 0.950 reads 0.893 total 0.856
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(30561), girth: Fx::from_raw(25196) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36500), girth: Fx::from_raw(22032) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(33179), mass: Fx::from_raw(31502), pitch: Fx::from_raw(0), speed: Fx::from_raw(48924), reaction: Fx::from_raw(36512), aggression: Fx::from_raw(17218), tempo: Fx::from_raw(46526), guard: Fx::from_raw(9727) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 50123, plausible: 62258, reads: 58523, total: 56096,
        description: "large, sharp-eyed, four-legged, head high on a long neck, burrows, lies in wait, drawn to light",
    },
    // Great Wood | huge/hunt/ambush | huge, sharp-eyed, hears you move, follows scent, six-legged, hunched, rear high, long tail, lies in wait | fit 0.770 plausible 0.913 reads 0.851 total 0.834
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35760), girth: Fx::from_raw(20574) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33779), girth: Fx::from_raw(19345) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24401), girth: Fx::from_raw(26662) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(42505), mass: Fx::from_raw(34463), pitch: Fx::from_raw(23328), speed: Fx::from_raw(50502), reaction: Fx::from_raw(26089), aggression: Fx::from_raw(30206), tempo: Fx::from_raw(45134), guard: Fx::from_raw(9384) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 50464, plausible: 59830, reads: 55792, total: 54670,
        description: "huge, sharp-eyed, hears you move, follows scent, six-legged, hunched, rear high, long tail, lies in wait",
    },
    // Great Wood | tiny/browse/flees | tiny, sharp-eyed, feels the floor, six-legged, head high on a long neck, a frill behind the head, long tail, talons, bolts with its herd | fit 0.856 plausible 0.966 reads 0.782 total 0.858
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(32852), girth: Fx::from_raw(24221) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34747), girth: Fx::from_raw(27437) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31720), girth: Fx::from_raw(27901) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(1306), mass: Fx::from_raw(32998), pitch: Fx::from_raw(536), speed: Fx::from_raw(48073), reaction: Fx::from_raw(34191), aggression: Fx::from_raw(16365), tempo: Fx::from_raw(47134), guard: Fx::from_raw(14896) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56128, plausible: 63280, reads: 51263, total: 56213,
        description: "tiny, sharp-eyed, feels the floor, six-legged, head high on a long neck, a frill behind the head, long tail, talons, bolts with its herd",
    },
    // Great Wood | large/scavenge/charge | large, sharp-eyed, hears you move, follows scent, two-legged, long-legged, a sail on its back, eats the fallen | fit 0.737 plausible 0.765 reads 0.940 total 0.815
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48935), girth: Fx::from_raw(5992) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(36074), mass: Fx::from_raw(39947), pitch: Fx::from_raw(5650), speed: Fx::from_raw(18909), reaction: Fx::from_raw(26614), aggression: Fx::from_raw(28213), tempo: Fx::from_raw(25279), guard: Fx::from_raw(9203) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48307, plausible: 50166, reads: 61632, total: 53435,
        description: "large, sharp-eyed, hears you move, follows scent, two-legged, long-legged, a sail on its back, eats the fallen",
    },
    // Great Wood | medium/browse/charge | medium, sharp-eyed, follows scent, two-legged, head high on a long neck, long tail | fit 0.847 plausible 0.884 reads 0.760 total 0.826
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31836), girth: Fx::from_raw(13641) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(20810), mass: Fx::from_raw(26805), pitch: Fx::from_raw(10235), speed: Fx::from_raw(41073), reaction: Fx::from_raw(41518), aggression: Fx::from_raw(15863), tempo: Fx::from_raw(46438), guard: Fx::from_raw(10647) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55535, plausible: 57965, reads: 49811, total: 54139,
        description: "medium, sharp-eyed, follows scent, two-legged, head high on a long neck, long tail",
    },
    // Great Wood | medium/scavenge/swarm | medium, a swarm of 58, sharp-eyed, follows scent, four-legged, head high on a long neck, long tail, talons, eats the fallen | fit 0.743 plausible 0.947 reads 0.853 total 0.832
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(38922), girth: Fx::from_raw(16392) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spade, tip: Tip::Pad, length: Fx::from_raw(26039), girth: Fx::from_raw(27708) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20259), mass: Fx::from_raw(33977), pitch: Fx::from_raw(511), speed: Fx::from_raw(33233), reaction: Fx::from_raw(29336), aggression: Fx::from_raw(46562), tempo: Fx::from_raw(38140), guard: Fx::from_raw(11289) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 58, spread: Fx::from_raw(458752) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48676, plausible: 62075, reads: 55875, total: 54545,
        description: "medium, a swarm of 58, sharp-eyed, follows scent, four-legged, head high on a long neck, long tail, talons, eats the fallen",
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
