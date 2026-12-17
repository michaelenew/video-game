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
    // Underfall | tiny/scavenge/swarm | tiny, a swarm of 141, sees in the dark, follows scent, six-legged, long-legged, long tail, armoured, eats the fallen, bolts with its herd | fit 0.961 plausible 0.813 reads 0.908 total 0.905
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "carcass-fed mite swarm, in the carcass's lee",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(44163), girth: Fx::from_raw(7021) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52874), girth: Fx::from_raw(6738) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44934), girth: Fx::from_raw(5567) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(829), mass: Fx::from_raw(36381), pitch: Fx::from_raw(90), speed: Fx::from_raw(19764), reaction: Fx::from_raw(28690), aggression: Fx::from_raw(17424), tempo: Fx::from_raw(22854), guard: Fx::from_raw(8119) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 141, spread: Fx::from_raw(458752) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62987, plausible: 53256, reads: 59483, total: 59327,
        description: "tiny, a swarm of 141, sees in the dark, follows scent, six-legged, long-legged, long tail, armoured, eats the fallen, bolts with its herd",
    },
    // Underfall | small/scavenge/flees | small, sees in the dark, follows scent, 2 legged segments, long-legged, eats the fallen, runs from the large | fit 0.961 plausible 0.838 reads 0.839 total 0.888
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51065), girth: Fx::from_raw(5047) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(10024), mass: Fx::from_raw(39131), pitch: Fx::from_raw(1022), speed: Fx::from_raw(22572), reaction: Fx::from_raw(25337), aggression: Fx::from_raw(28972), tempo: Fx::from_raw(26701), guard: Fx::from_raw(12539) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62963, plausible: 54949, reads: 55009, total: 58175,
        description: "small, sees in the dark, follows scent, 2 legged segments, long-legged, eats the fallen, runs from the large",
    },
    // Underfall | small/hunt/ambush | small, sharp-eyed, follows scent, four-legged, blade tail, hooked feet, hangs by hooks from walls and roof, drops on prey | fit 0.711 plausible 0.707 reads 0.810 total 0.745
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "wall clinger: holds the Lip face, ledges and chimney, drops on a passer-by",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(30322), girth: Fx::from_raw(26424) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Hook, length: Fx::from_raw(31537), girth: Fx::from_raw(27751) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(9713), mass: Fx::from_raw(26983), pitch: Fx::from_raw(0), speed: Fx::from_raw(51479), reaction: Fx::from_raw(39048), aggression: Fx::from_raw(30410), tempo: Fx::from_raw(46411), guard: Fx::from_raw(14898) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 46604, plausible: 46306, reads: 53102, total: 48803,
        description: "small, sharp-eyed, follows scent, four-legged, blade tail, hooked feet, hangs by hooks from walls and roof, drops on prey",
    },
    // Underfall | medium/hunt/ambush | medium, four-legged, low and flat, long tail, sucker feet, clings to walls and roof, glows, drops on prey | fit 0.566 plausible 0.858 reads 0.937 total 0.769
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(13118), girth: Fx::from_raw(29637) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(14377), girth: Fx::from_raw(32052) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(26749), mass: Fx::from_raw(24462), pitch: Fx::from_raw(0), speed: Fx::from_raw(31039), reaction: Fx::from_raw(39071), aggression: Fx::from_raw(36961), tempo: Fx::from_raw(37917), guard: Fx::from_raw(4439) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Perfect, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(28467), spit: false, magic: Magic::None },
            },
        fit: 37088, plausible: 56237, reads: 61399, total: 50384,
        description: "medium, four-legged, low and flat, long tail, sucker feet, clings to walls and roof, glows, drops on prey",
    },
    // Underfall | large/hunt/ambush | large, sees in the dark, sees only what moves, feels the floor, limbless, swims and wades, lies in wait, bolts with its herd | fit 0.790 plausible 0.748 reads 0.912 total 0.822
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "deep-pool ambusher that pulls a body off the bank",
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
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(31969), mass: Fx::from_raw(32688), pitch: Fx::from_raw(0), speed: Fx::from_raw(12555), reaction: Fx::from_raw(42392), aggression: Fx::from_raw(35323), tempo: Fx::from_raw(36725), guard: Fx::from_raw(9782) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Both, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51744, plausible: 48995, reads: 59759, total: 53862,
        description: "large, sees in the dark, sees only what moves, feels the floor, limbless, swims and wades, lies in wait, bolts with its herd",
    },
    // Underfall | small/filter/swarm | small, a swarm of 209, sharp-eyed, hears you move, follows scent, eight-legged, swims and wades, glows | fit 0.852 plausible 0.463 reads 0.880 total 0.765
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Filter, mode: Mode::Swarm },
        want: "shallow-water filter feeder in the spray",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30096), girth: Fx::from_raw(25151) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(33860), girth: Fx::from_raw(20657) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36845), girth: Fx::from_raw(23982) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34158), girth: Fx::from_raw(26321) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(12604), mass: Fx::from_raw(35246), pitch: Fx::from_raw(0), speed: Fx::from_raw(30821), reaction: Fx::from_raw(27313), aggression: Fx::from_raw(15391), tempo: Fx::from_raw(21040), guard: Fx::from_raw(19985) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Both, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 209, spread: Fx::from_raw(524288) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(46488), spit: false, magic: Magic::None },
            },
        fit: 55832, plausible: 30354, reads: 57668, total: 50105,
        description: "small, a swarm of 209, sharp-eyed, hears you move, follows scent, eight-legged, swims and wades, glows",
    },
    // Underfall | small/scavenge/charge | small, sees in the dark, feels the floor, six-legged, long tail, hooves, eats the fallen | fit 0.961 plausible 0.975 reads 0.867 total 0.931
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23156), girth: Fx::from_raw(39864) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18343), girth: Fx::from_raw(33962) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23432), girth: Fx::from_raw(42275) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11120), mass: Fx::from_raw(43660), pitch: Fx::from_raw(751), speed: Fx::from_raw(24253), reaction: Fx::from_raw(31322), aggression: Fx::from_raw(29305), tempo: Fx::from_raw(18160), guard: Fx::from_raw(19713) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62960, plausible: 63909, reads: 56815, total: 61046,
        description: "small, sees in the dark, feels the floor, six-legged, long tail, hooves, eats the fallen",
    },
    // Underfall | huge/scavenge/armour | huge, sharp-eyed, feels the floor, hears you move, follows scent, broad, hooves, rolls into a ball, armoured, eats the fallen | fit 0.937 plausible 0.854 reads 0.949 total 0.920
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(16676), girth: Fx::from_raw(38204) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45128), girth: Fx::from_raw(3988) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47510), girth: Fx::from_raw(4001) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(44860), mass: Fx::from_raw(43072), pitch: Fx::from_raw(124), speed: Fx::from_raw(18537), reaction: Fx::from_raw(28961), aggression: Fx::from_raw(32307), tempo: Fx::from_raw(18484), guard: Fx::from_raw(15871) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61411, plausible: 55953, reads: 62170, total: 60312,
        description: "huge, sharp-eyed, feels the floor, hears you move, follows scent, broad, hooves, rolls into a ball, armoured, eats the fallen",
    },
    // Underfall | medium/filter/flees | medium, sees in the dark, sees only what moves, long tail, limbless, lives in the water, runs from the large | fit 0.940 plausible 0.857 reads 0.867 total 0.893
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Filter, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(23074), mass: Fx::from_raw(31372), pitch: Fx::from_raw(484), speed: Fx::from_raw(37906), reaction: Fx::from_raw(28179), aggression: Fx::from_raw(15412), tempo: Fx::from_raw(33323), guard: Fx::from_raw(1234) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Water, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61582, plausible: 56140, reads: 56810, total: 58551,
        description: "medium, sees in the dark, sees only what moves, long tail, limbless, lives in the water, runs from the large",
    },
    // Underfall | huge/hunt/armour | huge, sees in the dark, low and flat, rolls into a ball, armoured | fit 0.757 plausible 0.979 reads 0.973 total 0.888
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(10916), girth: Fx::from_raw(37905) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15254), girth: Fx::from_raw(30525) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(49244), mass: Fx::from_raw(47007), pitch: Fx::from_raw(14), speed: Fx::from_raw(18662), reaction: Fx::from_raw(24800), aggression: Fx::from_raw(27716), tempo: Fx::from_raw(13067), guard: Fx::from_raw(20569) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49623, plausible: 64178, reads: 63775, total: 58214,
        description: "huge, sees in the dark, low and flat, rolls into a ball, armoured",
    },
    // Underfall | medium/browse/ranged | medium, sees in the dark, four-legged, armoured, spits | fit 0.859 plausible 0.942 reads 0.879 total 0.887
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15001), girth: Fx::from_raw(30609) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16584), girth: Fx::from_raw(29350) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(21016), mass: Fx::from_raw(40526), pitch: Fx::from_raw(15353), speed: Fx::from_raw(16598), reaction: Fx::from_raw(19679), aggression: Fx::from_raw(15978), tempo: Fx::from_raw(45415), guard: Fx::from_raw(18249) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 56288, plausible: 61719, reads: 57616, total: 58110,
        description: "medium, sees in the dark, four-legged, armoured, spits",
    },
    // Underfall | large/filter/charge | large, blind, feels the floor, hears you move, six-legged, long-legged, long tail, finned, lives in the water | fit 0.838 plausible 0.898 reads 0.906 total 0.877
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Filter, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Fin, length: Fx::from_raw(19567), girth: Fx::from_raw(31898) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41067), girth: Fx::from_raw(16951) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Fin, length: Fx::from_raw(17837), girth: Fx::from_raw(33735) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(37663), mass: Fx::from_raw(32214), pitch: Fx::from_raw(336), speed: Fx::from_raw(22094), reaction: Fx::from_raw(35156), aggression: Fx::from_raw(19688), tempo: Fx::from_raw(32787), guard: Fx::from_raw(9730) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Water, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::None, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 54934, plausible: 58844, reads: 59393, total: 57472,
        description: "large, blind, feels the floor, hears you move, six-legged, long-legged, long tail, finned, lives in the water",
    },
    // Great Wood | large/graze/flees | large, sharp-eyed, hears you move, four-legged, long tail, hooves, bolts with its herd | fit 0.908 plausible 0.968 reads 0.911 total 0.924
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26918), girth: Fx::from_raw(38484) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21623), girth: Fx::from_raw(36672) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33538), mass: Fx::from_raw(46732), pitch: Fx::from_raw(435), speed: Fx::from_raw(46654), reaction: Fx::from_raw(16037), aggression: Fx::from_raw(28013), tempo: Fx::from_raw(21486), guard: Fx::from_raw(29189) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59498, plausible: 63464, reads: 59713, total: 60564,
        description: "large, sharp-eyed, hears you move, four-legged, long tail, hooves, bolts with its herd",
    },
    // Great Wood | huge/graze/armour | huge, sharp-eyed, hears you move, broad, hooves, rolls into a ball, armoured, guards a den, bolts with its herd | fit 0.904 plausible 0.828 reads 0.954 total 0.903
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Graze, mode: Mode::Armour },
        want: "slow browser on the root-buttresses, turtle-shelled",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23975), girth: Fx::from_raw(36663) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48066), girth: Fx::from_raw(5131) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26243), girth: Fx::from_raw(39524) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Burden },
                sliders: Sliders { size: Fx::from_raw(41942), mass: Fx::from_raw(44429), pitch: Fx::from_raw(1086), speed: Fx::from_raw(23774), reaction: Fx::from_raw(24812), aggression: Fx::from_raw(21495), tempo: Fx::from_raw(21797), guard: Fx::from_raw(11673) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(917504), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59239, plausible: 54260, reads: 62534, total: 59147,
        description: "huge, sharp-eyed, hears you move, broad, hooves, rolls into a ball, armoured, guards a den, bolts with its herd",
    },
    // Great Wood | small/hunt/ranged | small, sharp-eyed, eight-legged, long-legged, long tail, burrows, spits, drawn to light | fit 0.757 plausible 0.965 reads 0.969 total 0.883
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "branch-dwelling spitter that hits a body on a limb from above",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49218), girth: Fx::from_raw(7757) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Feather, length: Fx::from_raw(46978), girth: Fx::from_raw(7580) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45228), girth: Fx::from_raw(5158) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49659), girth: Fx::from_raw(8559) }),
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9388), mass: Fx::from_raw(38155), pitch: Fx::from_raw(1042), speed: Fx::from_raw(18515), reaction: Fx::from_raw(25691), aggression: Fx::from_raw(42319), tempo: Fx::from_raw(31637), guard: Fx::from_raw(5981) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 49610, plausible: 63274, reads: 63497, total: 57886,
        description: "small, sharp-eyed, eight-legged, long-legged, long tail, burrows, spits, drawn to light",
    },
    // Great Wood | small/scavenge/swarm | small, a swarm of 161, sharp-eyed, hears you move, limbless, eats the fallen | fit 0.742 plausible 0.993 reads 0.938 total 0.873
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "leaf-litter and deadwood swarm on fallen crown debris",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(6764), mass: Fx::from_raw(33593), pitch: Fx::from_raw(718), speed: Fx::from_raw(35222), reaction: Fx::from_raw(26429), aggression: Fx::from_raw(45385), tempo: Fx::from_raw(28407), guard: Fx::from_raw(1980) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 161, spread: Fx::from_raw(393216) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48599, plausible: 65097, reads: 61491, total: 57235,
        description: "small, a swarm of 161, sharp-eyed, hears you move, limbless, eats the fallen",
    },
    // Great Wood | large/hunt/ambush | large, sharp-eyed, follows scent, four-legged, long-legged, flies, lies in wait | fit 0.784 plausible 0.957 reads 0.951 total 0.886
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "stalks from a trunk or prop roots, drops on a body in the open",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47220), girth: Fx::from_raw(8919) }),
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(57755), girth: Fx::from_raw(11433) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48779), girth: Fx::from_raw(6538) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30889), mass: Fx::from_raw(33212), pitch: Fx::from_raw(374), speed: Fx::from_raw(25031), reaction: Fx::from_raw(24757), aggression: Fx::from_raw(34813), tempo: Fx::from_raw(26318), guard: Fx::from_raw(9130) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51380, plausible: 62747, reads: 62331, total: 58054,
        description: "large, sharp-eyed, follows scent, four-legged, long-legged, flies, lies in wait",
    },
    // Great Wood | tiny/graze/flees | tiny, sharp-eyed, hears you move, four-legged, long-legged, talons, burrows, armoured, bolts with its herd | fit 0.905 plausible 0.967 reads 0.923 total 0.927
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(49071), girth: Fx::from_raw(5154) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(50933), girth: Fx::from_raw(6551) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(3016), mass: Fx::from_raw(39174), pitch: Fx::from_raw(530), speed: Fx::from_raw(18707), reaction: Fx::from_raw(27169), aggression: Fx::from_raw(17563), tempo: Fx::from_raw(24636), guard: Fx::from_raw(15481) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59294, plausible: 63373, reads: 60467, total: 60724,
        description: "tiny, sharp-eyed, hears you move, four-legged, long-legged, talons, burrows, armoured, bolts with its herd",
    },
    // Great Wood | medium/graze/armour | medium, sharp-eyed, hears you move, 4 legged segments, long-legged, rolls into a ball, armoured | fit 0.910 plausible 0.941 reads 0.920 total 0.921
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43265), girth: Fx::from_raw(14172) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(23186), mass: Fx::from_raw(47305), pitch: Fx::from_raw(5410), speed: Fx::from_raw(20235), reaction: Fx::from_raw(25078), aggression: Fx::from_raw(15660), tempo: Fx::from_raw(36961), guard: Fx::from_raw(7369) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: true },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59666, plausible: 61683, reads: 60281, total: 60385,
        description: "medium, sharp-eyed, hears you move, 4 legged segments, long-legged, rolls into a ball, armoured",
    },
    // Great Wood | large/hunt/ranged | large, sharp-eyed, hears you move, 4 legged segments, long-legged, spits | fit 0.779 plausible 0.982 reads 0.971 total 0.897
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(48192), girth: Fx::from_raw(10221) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33913), mass: Fx::from_raw(41485), pitch: Fx::from_raw(1010), speed: Fx::from_raw(18489), reaction: Fx::from_raw(28720), aggression: Fx::from_raw(30000), tempo: Fx::from_raw(24618), guard: Fx::from_raw(15864) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 51064, plausible: 64334, reads: 63626, total: 58778,
        description: "large, sharp-eyed, hears you move, 4 legged segments, long-legged, spits",
    },
    // Great Wood | huge/hunt/ranged | huge, sharp-eyed, follows scent, four-legged, long-legged, long tail, spits, guards a den | fit 0.767 plausible 0.979 reads 0.966 total 0.890
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48734), girth: Fx::from_raw(6834) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45425), girth: Fx::from_raw(9639) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(39517), mass: Fx::from_raw(36487), pitch: Fx::from_raw(1189), speed: Fx::from_raw(19357), reaction: Fx::from_raw(26532), aggression: Fx::from_raw(38840), tempo: Fx::from_raw(35703), guard: Fx::from_raw(13473) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(458752), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 50267, plausible: 64192, reads: 63281, total: 58303,
        description: "huge, sharp-eyed, follows scent, four-legged, long-legged, long tail, spits, guards a den",
    },
    // Great Wood | large/browse/charge | large, sharp-eyed, hears you move, six-legged, burrows, armoured | fit 0.827 plausible 0.900 reads 0.937 total 0.884
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36745), girth: Fx::from_raw(18955) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(35158), girth: Fx::from_raw(17900) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(24669), girth: Fx::from_raw(19711) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(31378), mass: Fx::from_raw(28790), pitch: Fx::from_raw(26764), speed: Fx::from_raw(36205), reaction: Fx::from_raw(61059), aggression: Fx::from_raw(23269), tempo: Fx::from_raw(44637), guard: Fx::from_raw(22311) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 54222, plausible: 58987, reads: 61399, total: 57925,
        description: "large, sharp-eyed, hears you move, six-legged, burrows, armoured",
    },
    // Great Wood | medium/scavenge/flees | medium, sharp-eyed, follows scent, eight-legged, eats the fallen, runs from the large | fit 0.740 plausible 0.978 reads 0.897 total 0.854
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(32482), girth: Fx::from_raw(28050) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31705), girth: Fx::from_raw(25076) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31564), girth: Fx::from_raw(29086) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30575), girth: Fx::from_raw(24095) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(24537), mass: Fx::from_raw(34265), pitch: Fx::from_raw(1152), speed: Fx::from_raw(33152), reaction: Fx::from_raw(36754), aggression: Fx::from_raw(38464), tempo: Fx::from_raw(18030), guard: Fx::from_raw(7495) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48484, plausible: 64074, reads: 58797, total: 55991,
        description: "medium, sharp-eyed, follows scent, eight-legged, eats the fallen, runs from the large",
    },
    // Great Wood | small/browse/ambush | small, sharp-eyed, feels the floor, two-legged, flies, lies in wait | fit 0.855 plausible 0.883 reads 0.869 total 0.867
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(62839), girth: Fx::from_raw(14534) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34309), girth: Fx::from_raw(17989) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(7908), mass: Fx::from_raw(28988), pitch: Fx::from_raw(17755), speed: Fx::from_raw(38317), reaction: Fx::from_raw(31776), aggression: Fx::from_raw(18018), tempo: Fx::from_raw(44436), guard: Fx::from_raw(16108) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56007, plausible: 57847, reads: 56971, total: 56804,
        description: "small, sharp-eyed, feels the floor, two-legged, flies, lies in wait",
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
