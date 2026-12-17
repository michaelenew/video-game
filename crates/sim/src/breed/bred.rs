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
    // Underfall | tiny/scavenge/swarm | tiny, a swarm of 176, sees in the dark, hears you move, follows scent, four-legged, long tail, talons, flies, spits, eats the fallen | fit 0.970 plausible 0.728 reads 0.819 total 0.857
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
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Pad, length: Fx::from_raw(50323), girth: Fx::from_raw(19365) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30121), girth: Fx::from_raw(24364) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(28583), girth: Fx::from_raw(33441) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(5531), mass: Fx::from_raw(21369), pitch: Fx::from_raw(2154), speed: Fx::from_raw(44176), reaction: Fx::from_raw(40190), aggression: Fx::from_raw(43093), tempo: Fx::from_raw(46330), guard: Fx::from_raw(7004) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 176, spread: Fx::from_raw(393216) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 63599, plausible: 47706, reads: 53679, total: 56153,
        description: "tiny, a swarm of 176, sees in the dark, hears you move, follows scent, four-legged, long tail, talons, flies, spits, eats the fallen",
    },
    // Underfall | small/scavenge/flees | small, sees in the dark, feels the floor, follows scent, six-legged, broad, long tail, finned, hooves, armoured, eats the fallen, drawn to light, bolts with its herd | fit 0.970 plausible 0.743 reads 0.865 total 0.877
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "blind floor scavenger that works by touch and water",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(22748), girth: Fx::from_raw(27492) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Fin, length: Fx::from_raw(42495), girth: Fx::from_raw(7563) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20788), girth: Fx::from_raw(38277) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(12488), mass: Fx::from_raw(42935), pitch: Fx::from_raw(0), speed: Fx::from_raw(27133), reaction: Fx::from_raw(27148), aggression: Fx::from_raw(15581), tempo: Fx::from_raw(29883), guard: Fx::from_raw(17119) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 63572, plausible: 48724, reads: 56686, total: 57449,
        description: "small, sees in the dark, feels the floor, follows scent, six-legged, broad, long tail, finned, hooves, armoured, eats the fallen, drawn to light, bolts with its herd",
    },
    // Underfall | small/hunt/ambush | small, sharp-eyed, feels the floor, eight-legged, long-legged, hooked feet, hangs by hooks from walls and roof, armoured, glows, drops on prey | fit 0.695 plausible 0.651 reads 0.926 total 0.765
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "wall clinger: holds the Lip face, ledges and chimney, drops on a passer-by",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Hook, length: Fx::from_raw(49380), girth: Fx::from_raw(4821) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49472), girth: Fx::from_raw(1091) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49954), girth: Fx::from_raw(2084) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51309), girth: Fx::from_raw(3638) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(13287), mass: Fx::from_raw(35640), pitch: Fx::from_raw(396), speed: Fx::from_raw(19710), reaction: Fx::from_raw(35912), aggression: Fx::from_raw(30794), tempo: Fx::from_raw(24406), guard: Fx::from_raw(15883) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(20639), spit: false, magic: Magic::None },
            },
        fit: 45545, plausible: 42657, reads: 60709, total: 50130,
        description: "small, sharp-eyed, feels the floor, eight-legged, long-legged, hooked feet, hangs by hooks from walls and roof, armoured, glows, drops on prey",
    },
    // Underfall | medium/hunt/ambush | medium, sees in the dark, four-legged, low and flat, long tail, sucker feet, clings to walls and roof, drops on prey | fit 0.778 plausible 0.885 reads 0.937 total 0.860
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(13399), girth: Fx::from_raw(31078) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(13021), girth: Fx::from_raw(31537) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(25696), mass: Fx::from_raw(27446), pitch: Fx::from_raw(125), speed: Fx::from_raw(27614), reaction: Fx::from_raw(39528), aggression: Fx::from_raw(38024), tempo: Fx::from_raw(38358), guard: Fx::from_raw(7449) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 50978, plausible: 58023, reads: 61399, total: 56386,
        description: "medium, sees in the dark, four-legged, low and flat, long tail, sucker feet, clings to walls and roof, drops on prey",
    },
    // Underfall | large/hunt/ambush | large, sees in the dark, club tail, limbless, lives in the water, lies in wait | fit 0.788 plausible 0.926 reads 0.901 total 0.862
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "deep-pool ambusher that pulls a body off the bank",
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
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Club, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(34073), mass: Fx::from_raw(34328), pitch: Fx::from_raw(872), speed: Fx::from_raw(34128), reaction: Fx::from_raw(26812), aggression: Fx::from_raw(59365), tempo: Fx::from_raw(29795), guard: Fx::from_raw(750) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Water, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51654, plausible: 60682, reads: 59077, total: 56509,
        description: "large, sees in the dark, club tail, limbless, lives in the water, lies in wait",
    },
    // Underfall | small/filter/swarm | small, a swarm of 34, sees in the dark, feels the floor, follows scent, eight-legged, broad, finned, talons, hooves, swims and wades, armoured | fit 0.910 plausible 0.816 reads 0.817 total 0.854
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Filter, mode: Mode::Swarm },
        want: "shallow-water filter feeder in the spray",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Talon, length: Fx::from_raw(13200), girth: Fx::from_raw(32920) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Fin, length: Fx::from_raw(46822), girth: Fx::from_raw(9111) }),
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41206), girth: Fx::from_raw(7317) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(12812), girth: Fx::from_raw(35305) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9147), mass: Fx::from_raw(44165), pitch: Fx::from_raw(1387), speed: Fx::from_raw(18973), reaction: Fx::from_raw(30864), aggression: Fx::from_raw(18881), tempo: Fx::from_raw(20246), guard: Fx::from_raw(21730) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 34, spread: Fx::from_raw(458752) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59627, plausible: 53503, reads: 53539, total: 55965,
        description: "small, a swarm of 34, sees in the dark, feels the floor, follows scent, eight-legged, broad, finned, talons, hooves, swims and wades, armoured",
    },
    // Underfall | medium/scavenge/charge | medium, sees in the dark, follows scent, four-legged, armoured, eats the fallen | fit 0.959 plausible 0.976 reads 0.929 total 0.953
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34336), girth: Fx::from_raw(25227) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(17263), girth: Fx::from_raw(33617) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(24176), mass: Fx::from_raw(41935), pitch: Fx::from_raw(0), speed: Fx::from_raw(17354), reaction: Fx::from_raw(35704), aggression: Fx::from_raw(28917), tempo: Fx::from_raw(41530), guard: Fx::from_raw(14831) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62872, plausible: 63960, reads: 60912, total: 62458,
        description: "medium, sees in the dark, follows scent, four-legged, armoured, eats the fallen",
    },
    // Underfall | large/scavenge/charge | large, sees in the dark, hears you move, four-legged, stinging tail, hooves, armoured, eats the fallen | fit 0.949 plausible 0.941 reads 0.921 total 0.937
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22862), girth: Fx::from_raw(38399) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22530), girth: Fx::from_raw(39979) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Sting, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(37187), mass: Fx::from_raw(43120), pitch: Fx::from_raw(412), speed: Fx::from_raw(25763), reaction: Fx::from_raw(27705), aggression: Fx::from_raw(17379), tempo: Fx::from_raw(21480), guard: Fx::from_raw(22982) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62184, plausible: 61660, reads: 60359, total: 61414,
        description: "large, sees in the dark, hears you move, four-legged, stinging tail, hooves, armoured, eats the fallen",
    },
    // Underfall | small/browse/charge | small, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, broad, hooves, flies | fit 0.878 plausible 0.935 reads 0.917 total 0.906
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(57630), girth: Fx::from_raw(18230) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49793), girth: Fx::from_raw(11119) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(51946), girth: Fx::from_raw(5466) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(18858), girth: Fx::from_raw(35719) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(7538), mass: Fx::from_raw(40115), pitch: Fx::from_raw(340), speed: Fx::from_raw(25458), reaction: Fx::from_raw(27808), aggression: Fx::from_raw(16455), tempo: Fx::from_raw(19593), guard: Fx::from_raw(17017) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 57536, plausible: 61282, reads: 60089, total: 59366,
        description: "small, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, broad, hooves, flies",
    },
    // Underfall | huge/hunt/armour | huge, sharp-eyed, hears you move, follows scent, low and flat, rolls into a ball, armoured | fit 0.754 plausible 0.973 reads 0.983 total 0.889
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(14383), girth: Fx::from_raw(33098) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(11405), girth: Fx::from_raw(32593) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Burden },
                sliders: Sliders { size: Fx::from_raw(40966), mass: Fx::from_raw(48007), pitch: Fx::from_raw(633), speed: Fx::from_raw(20408), reaction: Fx::from_raw(25369), aggression: Fx::from_raw(24651), tempo: Fx::from_raw(8642), guard: Fx::from_raw(23549) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49391, plausible: 63780, reads: 64395, total: 58239,
        description: "huge, sharp-eyed, hears you move, follows scent, low and flat, rolls into a ball, armoured",
    },
    // Underfall | medium/browse/armour | medium, sees in the dark, low and flat, club tail, rolls into a ball, armoured, drawn to light | fit 0.848 plausible 0.968 reads 0.874 total 0.887
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(13320), girth: Fx::from_raw(35653) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(10286), girth: Fx::from_raw(31051) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(28918), mass: Fx::from_raw(46833), pitch: Fx::from_raw(287), speed: Fx::from_raw(21042), reaction: Fx::from_raw(35025), aggression: Fx::from_raw(18774), tempo: Fx::from_raw(18330), guard: Fx::from_raw(23628) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55549, plausible: 63415, reads: 57263, total: 58115,
        description: "medium, sees in the dark, low and flat, club tail, rolls into a ball, armoured, drawn to light",
    },
    // Underfall | huge/filter/armour | huge, sees in the dark, eight-legged, long tail, talons, hooves, swims and wades, armoured, bolts with its herd | fit 0.893 plausible 0.828 reads 0.912 total 0.883
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Filter, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Talon, length: Fx::from_raw(19568), girth: Fx::from_raw(34160) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38162), girth: Fx::from_raw(20751) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(39266), girth: Fx::from_raw(16234) }),
                    Some(LimbPair { role: Role::Both, build: Build::Raptorial, tip: Tip::Hoof, length: Fx::from_raw(25115), girth: Fx::from_raw(29049) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(42192), mass: Fx::from_raw(33953), pitch: Fx::from_raw(4355), speed: Fx::from_raw(23848), reaction: Fx::from_raw(27632), aggression: Fx::from_raw(16775), tempo: Fx::from_raw(45671), guard: Fx::from_raw(42107) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 58543, plausible: 54252, reads: 59751, total: 57893,
        description: "huge, sees in the dark, eight-legged, long tail, talons, hooves, swims and wades, armoured, bolts with its herd",
    },
    // Great Wood | large/graze/flees | large, sharp-eyed, follows scent, four-legged, long tail, hooves, drawn to light, bolts with its herd | fit 0.903 plausible 0.987 reads 0.914 total 0.928
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "fast grazer of the clearing grass, bolts to the trunks",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25116), girth: Fx::from_raw(36159) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23250), girth: Fx::from_raw(41025) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(34029), mass: Fx::from_raw(45993), pitch: Fx::from_raw(0), speed: Fx::from_raw(45652), reaction: Fx::from_raw(18141), aggression: Fx::from_raw(28639), tempo: Fx::from_raw(19922), guard: Fx::from_raw(31910) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59198, plausible: 64694, reads: 59893, total: 60815,
        description: "large, sharp-eyed, follows scent, four-legged, long tail, hooves, drawn to light, bolts with its herd",
    },
    // Great Wood | huge/browse/armour | huge, sharp-eyed, feels the floor, hears you move, broad, hooves, rolls into a ball, armoured, guards a den | fit 0.805 plausible 0.850 reads 0.971 total 0.875
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Browse, mode: Mode::Armour },
        want: "slow browser on the root-buttresses, turtle-shelled",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(16609), girth: Fx::from_raw(35301) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23816), girth: Fx::from_raw(36462) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(44468), mass: Fx::from_raw(44621), pitch: Fx::from_raw(260), speed: Fx::from_raw(27931), reaction: Fx::from_raw(16168), aggression: Fx::from_raw(16951), tempo: Fx::from_raw(21676), guard: Fx::from_raw(20660) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(262144), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52782, plausible: 55691, reads: 63650, total: 57313,
        description: "huge, sharp-eyed, feels the floor, hears you move, broad, hooves, rolls into a ball, armoured, guards a den",
    },
    // Great Wood | small/hunt/ranged | small, sharp-eyed, feels the floor, long tail, limbless, spits, lies in wait | fit 0.787 plausible 0.985 reads 0.930 total 0.886
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "branch-dwelling spitter that hits a body on a limb from above",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(8586), mass: Fx::from_raw(39062), pitch: Fx::from_raw(755), speed: Fx::from_raw(32854), reaction: Fx::from_raw(35468), aggression: Fx::from_raw(25761), tempo: Fx::from_raw(39286), guard: Fx::from_raw(13154) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 51556, plausible: 64531, reads: 60934, total: 58082,
        description: "small, sharp-eyed, feels the floor, long tail, limbless, spits, lies in wait",
    },
    // Great Wood | small/scavenge/swarm | small, a swarm of 22, low and flat, rolls into a ball, armoured, eats the fallen | fit 0.559 plausible 0.977 reads 0.882 total 0.777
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(11850), girth: Fx::from_raw(31889) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(10648), girth: Fx::from_raw(35073) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(9521), mass: Fx::from_raw(48640), pitch: Fx::from_raw(0), speed: Fx::from_raw(16112), reaction: Fx::from_raw(24911), aggression: Fx::from_raw(28641), tempo: Fx::from_raw(11410), guard: Fx::from_raw(20948) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Perfect, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 22, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 36666, plausible: 63999, reads: 57790, total: 50892,
        description: "small, a swarm of 22, low and flat, rolls into a ball, armoured, eats the fallen",
    },
    // Great Wood | large/hunt/ambush | large, sharp-eyed, hears you move, six-legged, long-legged, flies, lies in wait | fit 0.763 plausible 0.980 reads 0.959 total 0.886
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "stalks from a trunk or prop roots, drops on a body in the open",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(63585), girth: Fx::from_raw(14688) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46811), girth: Fx::from_raw(5842) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48434), girth: Fx::from_raw(7590) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47194), girth: Fx::from_raw(4226) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(38709), mass: Fx::from_raw(34038), pitch: Fx::from_raw(1089), speed: Fx::from_raw(25676), reaction: Fx::from_raw(31498), aggression: Fx::from_raw(32187), tempo: Fx::from_raw(23584), guard: Fx::from_raw(6309) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49978, plausible: 64201, reads: 62843, total: 58036,
        description: "large, sharp-eyed, hears you move, six-legged, long-legged, flies, lies in wait",
    },
    // Great Wood | medium/graze/charge | medium, sharp-eyed, feels the floor, follows scent, six-legged, broad, long tail, hooves, armoured, drawn to light | fit 0.951 plausible 0.954 reads 0.965 total 0.957
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(21693), girth: Fx::from_raw(31845) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44143), girth: Fx::from_raw(8820) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(16865), girth: Fx::from_raw(39637) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(23339), mass: Fx::from_raw(40675), pitch: Fx::from_raw(1668), speed: Fx::from_raw(30196), reaction: Fx::from_raw(26215), aggression: Fx::from_raw(17841), tempo: Fx::from_raw(31982), guard: Fx::from_raw(10294) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62336, plausible: 62501, reads: 63235, total: 62691,
        description: "medium, sharp-eyed, feels the floor, follows scent, six-legged, broad, long tail, hooves, armoured, drawn to light",
    },
    // Great Wood | medium/graze/ranged | medium, sharp-eyed, feels the floor, follows scent, eight-legged, broad, hooves, armoured, spits | fit 0.952 plausible 0.963 reads 0.954 total 0.955
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(10375), girth: Fx::from_raw(31112) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47788), girth: Fx::from_raw(5725) }),
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47850), girth: Fx::from_raw(11547) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(18352), girth: Fx::from_raw(37000) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(15441), mass: Fx::from_raw(43059), pitch: Fx::from_raw(50), speed: Fx::from_raw(20300), reaction: Fx::from_raw(31560), aggression: Fx::from_raw(13988), tempo: Fx::from_raw(21579), guard: Fx::from_raw(25914) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 62416, plausible: 63091, reads: 62516, total: 62619,
        description: "medium, sharp-eyed, feels the floor, follows scent, eight-legged, broad, hooves, armoured, spits",
    },
    // Great Wood | large/graze/ambush | large, sharp-eyed, feels the floor, hears you move, eight-legged, long tail, talons, hooves, armoured, lies in wait | fit 0.949 plausible 0.921 reads 0.907 total 0.927
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(30498), girth: Fx::from_raw(32951) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32085), girth: Fx::from_raw(21814) }),
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33471), girth: Fx::from_raw(24785) }),
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(25951), girth: Fx::from_raw(33811) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30742), mass: Fx::from_raw(37044), pitch: Fx::from_raw(1510), speed: Fx::from_raw(38048), reaction: Fx::from_raw(37163), aggression: Fx::from_raw(17422), tempo: Fx::from_raw(30730), guard: Fx::from_raw(11819) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62209, plausible: 60341, reads: 59430, total: 60769,
        description: "large, sharp-eyed, feels the floor, hears you move, eight-legged, long tail, talons, hooves, armoured, lies in wait",
    },
    // Great Wood | medium/browse/ranged | medium, sharp-eyed, feels the floor, six-legged, broad, long tail, flies, armoured, spits, runs from the large | fit 0.841 plausible 0.939 reads 0.949 total 0.903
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
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(57896), girth: Fx::from_raw(17934) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46917), girth: Fx::from_raw(12839) }),
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41581), girth: Fx::from_raw(13810) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spade, tip: Tip::Pad, length: Fx::from_raw(12714), girth: Fx::from_raw(36596) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(21430), mass: Fx::from_raw(35908), pitch: Fx::from_raw(325), speed: Fx::from_raw(24790), reaction: Fx::from_raw(31310), aggression: Fx::from_raw(16569), tempo: Fx::from_raw(27767), guard: Fx::from_raw(19030) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 55131, plausible: 61527, reads: 62186, total: 59199,
        description: "medium, sharp-eyed, feels the floor, six-legged, broad, long tail, flies, armoured, spits, runs from the large",
    },
    // Great Wood | small/hunt/charge | small, sharp-eyed, feels the floor, hears you move, four-legged, long-legged, long tail, burrows, armoured | fit 0.800 plausible 0.961 reads 0.949 total 0.892
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43263), girth: Fx::from_raw(10480) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46550), girth: Fx::from_raw(3907) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(10806), mass: Fx::from_raw(42967), pitch: Fx::from_raw(335), speed: Fx::from_raw(22666), reaction: Fx::from_raw(27189), aggression: Fx::from_raw(33181), tempo: Fx::from_raw(37401), guard: Fx::from_raw(14231) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52412, plausible: 62978, reads: 62186, total: 58474,
        description: "small, sharp-eyed, feels the floor, hears you move, four-legged, long-legged, long tail, burrows, armoured",
    },
    // Great Wood | tiny/hunt/flees | tiny, sharp-eyed, hears you move, eight-legged, long-legged, burrows, bolts with its herd | fit 0.788 plausible 0.965 reads 0.952 total 0.890
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48810), girth: Fx::from_raw(12057) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Feather, length: Fx::from_raw(51892), girth: Fx::from_raw(8410) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48520), girth: Fx::from_raw(1091) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50709), girth: Fx::from_raw(8490) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(1680), mass: Fx::from_raw(34842), pitch: Fx::from_raw(0), speed: Fx::from_raw(18868), reaction: Fx::from_raw(33573), aggression: Fx::from_raw(34207), tempo: Fx::from_raw(24585), guard: Fx::from_raw(14464) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51669, plausible: 63228, reads: 62371, total: 58304,
        description: "tiny, sharp-eyed, hears you move, eight-legged, long-legged, burrows, bolts with its herd",
    },
    // Great Wood | huge/browse/ranged | huge, sharp-eyed, feels the floor, follows scent, four-legged, long tail, talons, flies, armoured, spits | fit 0.823 plausible 0.970 reads 0.890 total 0.883
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(64752), girth: Fx::from_raw(18464) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35584), girth: Fx::from_raw(26662) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(25276), girth: Fx::from_raw(32609) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(39601), mass: Fx::from_raw(29864), pitch: Fx::from_raw(1916), speed: Fx::from_raw(40734), reaction: Fx::from_raw(30666), aggression: Fx::from_raw(16857), tempo: Fx::from_raw(45460), guard: Fx::from_raw(11480) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 53957, plausible: 63562, reads: 58304, total: 57879,
        description: "huge, sharp-eyed, feels the floor, follows scent, four-legged, long tail, talons, flies, armoured, spits",
    },
    // Underfall | Lakestilts (stand-in) (medium/filter/flees) | medium, sharp-eyed, hears you move, two-legged, long-legged, swims and wades, bolts with its herd | fit 0.724 plausible 0.642 reads 0.623 total 0.668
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
        fit: 47459, plausible: 42055, reads: 40801, total: 43777,
        description: "medium, sharp-eyed, hears you move, two-legged, long-legged, swims and wades, bolts with its herd",
    },
    // Underfall | Brackenmaw (stand-in) (large/hunt/ambush) | large, sees in the dark, follows scent, four-legged, club tail, lies in wait, guards a den | fit 0.789 plausible 0.855 reads 0.887 total 0.840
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
        fit: 51689, plausible: 56035, reads: 58129, total: 55029,
        description: "large, sees in the dark, follows scent, four-legged, club tail, lies in wait, guards a den",
    },
];
