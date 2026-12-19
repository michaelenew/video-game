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
    // Underfall | tiny/scavenge/swarm | tiny, a swarm of 198, sees in the dark, follows scent, 2 legged segments, long-legged, talons, rolls into a ball, armoured, eats the fallen | fit 0.961 plausible 0.762 reads 0.821 total 0.862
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(47479), girth: Fx::from_raw(4309) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(3503), mass: Fx::from_raw(38749), pitch: Fx::from_raw(337), speed: Fx::from_raw(19096), reaction: Fx::from_raw(33264), aggression: Fx::from_raw(16519), tempo: Fx::from_raw(30224), guard: Fx::from_raw(23742) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 198, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 62981, plausible: 49909, reads: 53783, total: 56493,
        description: "tiny, a swarm of 198, sees in the dark, follows scent, 2 legged segments, long-legged, talons, rolls into a ball, armoured, eats the fallen",
    },
    // Underfall | small/scavenge/flees | small, sees in the dark, hears you move, four-legged, long-legged, a sail on its back, eats the fallen, drawn to light, bolts with its herd | fit 0.961 plausible 0.782 reads 0.859 total 0.880
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "blind floor scavenger that works by touch and water",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40508), girth: Fx::from_raw(11806) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14044), girth: Fx::from_raw(30389) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(8888), mass: Fx::from_raw(35217), pitch: Fx::from_raw(2754), speed: Fx::from_raw(24039), reaction: Fx::from_raw(26819), aggression: Fx::from_raw(37619), tempo: Fx::from_raw(33278), guard: Fx::from_raw(6402) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 62967, plausible: 51223, reads: 56280, total: 57690,
        description: "small, sees in the dark, hears you move, four-legged, long-legged, a sail on its back, eats the fallen, drawn to light, bolts with its herd",
    },
    // Underfall | small/hunt/ambush | small, sees in the dark, follows scent, 13 legged segments, low and flat, sucker feet, clings to walls and roof, rolls into a ball, glows, shadow magic, drops on prey | fit 0.675 plausible 0.629 reads 0.896 total 0.741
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
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Sucker, length: Fx::from_raw(17832), girth: Fx::from_raw(30788) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(5903), mass: Fx::from_raw(29837), pitch: Fx::from_raw(151), speed: Fx::from_raw(35030), reaction: Fx::from_raw(26099), aggression: Fx::from_raw(48496), tempo: Fx::from_raw(45289), guard: Fx::from_raw(8235) },
                form: Form { trunk: 13, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(34685), spit: false, magic: Magic::Shadow, schools: Schools::NONE },
            },
        fit: 44219, plausible: 41215, reads: 58691, total: 48533,
        description: "small, sees in the dark, follows scent, 13 legged segments, low and flat, sucker feet, clings to walls and roof, rolls into a ball, glows, shadow magic, drops on prey",
    },
    // Underfall | medium/hunt/ambush | medium, blind, feels the floor, hears you move, follows scent, four-legged, a frill behind the head, long tail, hooked feet, hangs by hooks from walls and roof, glows, drops on prey | fit 0.799 plausible 0.529 reads 0.850 total 0.749
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "ceiling ambusher: hangs from the roof's crystals and drops",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(23720), girth: Fx::from_raw(22644) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Hook, length: Fx::from_raw(26831), girth: Fx::from_raw(27937) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(16171), mass: Fx::from_raw(27632), pitch: Fx::from_raw(0), speed: Fx::from_raw(48561), reaction: Fx::from_raw(39554), aggression: Fx::from_raw(48322), tempo: Fx::from_raw(48669), guard: Fx::from_raw(747) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::None, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(52428), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 52363, plausible: 34661, reads: 55736, total: 49118,
        description: "medium, blind, feels the floor, hears you move, follows scent, four-legged, a frill behind the head, long tail, hooked feet, hangs by hooks from walls and roof, glows, drops on prey",
    },
    // Underfall | large/hunt/ambush | large, sharp-eyed, follows scent, six-legged, long-legged, a frill behind the head, finned, swims and wades, lies in wait, drawn to light | fit 0.714 plausible 0.918 reads 0.947 total 0.847
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "deep-pool ambusher that pulls a body off the bank",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50505), girth: Fx::from_raw(5056) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Fin, length: Fx::from_raw(46508), girth: Fx::from_raw(8105) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48914), girth: Fx::from_raw(6711) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(35691), mass: Fx::from_raw(37898), pitch: Fx::from_raw(1474), speed: Fx::from_raw(19326), reaction: Fx::from_raw(28810), aggression: Fx::from_raw(39580), tempo: Fx::from_raw(26015), guard: Fx::from_raw(20496) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 46824, plausible: 60167, reads: 62086, total: 55501,
        description: "large, sharp-eyed, follows scent, six-legged, long-legged, a frill behind the head, finned, swims and wades, lies in wait, drawn to light",
    },
    // Underfall | small/filter/swarm | small, a swarm of 154, sharp-eyed, feels the floor, follows scent, six-legged, long-legged, long tail, swims and wades, drawn to light, bolts with its herd | fit 0.855 plausible 0.661 reads 0.742 total 0.767
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Filter, mode: Mode::Swarm },
        want: "shallow-water filter feeder in the spray",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41037), girth: Fx::from_raw(13029) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41118), girth: Fx::from_raw(26556) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35722), girth: Fx::from_raw(27676) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(6536), mass: Fx::from_raw(35958), pitch: Fx::from_raw(1284), speed: Fx::from_raw(39249), reaction: Fx::from_raw(28455), aggression: Fx::from_raw(21879), tempo: Fx::from_raw(35550), guard: Fx::from_raw(8991) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 154, spread: Fx::from_raw(524288) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 56020, plausible: 43316, reads: 48603, total: 50248,
        description: "small, a swarm of 154, sharp-eyed, feels the floor, follows scent, six-legged, long-legged, long tail, swims and wades, drawn to light, bolts with its herd",
    },
    // Underfall | large/scavenge/charge | large, sees in the dark, four-legged, a sail on its back, long tail, hooves, eats the fallen | fit 0.938 plausible 0.967 reads 0.932 total 0.943
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(28676), girth: Fx::from_raw(41261) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24077), girth: Fx::from_raw(44095) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(32786), mass: Fx::from_raw(45118), pitch: Fx::from_raw(155), speed: Fx::from_raw(45232), reaction: Fx::from_raw(19369), aggression: Fx::from_raw(27898), tempo: Fx::from_raw(21125), guard: Fx::from_raw(27705) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 61466, plausible: 63397, reads: 61108, total: 61823,
        description: "large, sees in the dark, four-legged, a sail on its back, long tail, hooves, eats the fallen",
    },
    // Underfall | huge/scavenge/ranged | huge, sees in the dark, six-legged, long-legged, head high on a long neck, spits, eats the fallen | fit 0.929 plausible 0.955 reads 0.942 total 0.940
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47215), girth: Fx::from_raw(7871) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46140), girth: Fx::from_raw(2935) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48719), girth: Fx::from_raw(4068) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(42347), mass: Fx::from_raw(34951), pitch: Fx::from_raw(4313), speed: Fx::from_raw(21269), reaction: Fx::from_raw(36936), aggression: Fx::from_raw(42206), tempo: Fx::from_raw(23364), guard: Fx::from_raw(26334) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 60861, plausible: 62610, reads: 61735, total: 61604,
        description: "huge, sees in the dark, six-legged, long-legged, head high on a long neck, spits, eats the fallen",
    },
    // Underfall | huge/scavenge/charge | huge, sees in the dark, four-legged, long-legged, a sail on its back, long tail, eats the fallen | fit 0.926 plausible 0.925 reads 0.955 total 0.936
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43466), girth: Fx::from_raw(9113) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43873), girth: Fx::from_raw(3857) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(43103), mass: Fx::from_raw(36235), pitch: Fx::from_raw(3638), speed: Fx::from_raw(22008), reaction: Fx::from_raw(29715), aggression: Fx::from_raw(44026), tempo: Fx::from_raw(22670), guard: Fx::from_raw(9113) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 60680, plausible: 60638, reads: 62564, total: 61328,
        description: "huge, sees in the dark, four-legged, long-legged, a sail on its back, long tail, eats the fallen",
    },
    // Underfall | medium/scavenge/flees | medium, sees in the dark, a frill behind the head, long tail, limbless, armoured, eats the fallen, runs from the large | fit 0.940 plausible 0.896 reads 0.954 total 0.934
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Flees },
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
                sliders: Sliders { size: Fx::from_raw(21726), mass: Fx::from_raw(30329), pitch: Fx::from_raw(840), speed: Fx::from_raw(21897), reaction: Fx::from_raw(27251), aggression: Fx::from_raw(34527), tempo: Fx::from_raw(38954), guard: Fx::from_raw(12965) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 61593, plausible: 58709, reads: 62516, total: 61195,
        description: "medium, sees in the dark, a frill behind the head, long tail, limbless, armoured, eats the fallen, runs from the large",
    },
    // Underfall | large/scavenge/armour | large, sees in the dark, follows scent, 5 legged segments, long-legged, rolls into a ball, armoured, eats the fallen | fit 0.954 plausible 0.838 reads 0.975 total 0.932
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45657), girth: Fx::from_raw(7794) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(36145), mass: Fx::from_raw(38929), pitch: Fx::from_raw(1624), speed: Fx::from_raw(19791), reaction: Fx::from_raw(27549), aggression: Fx::from_raw(45634), tempo: Fx::from_raw(34538), guard: Fx::from_raw(21850) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 62500, plausible: 54933, reads: 63908, total: 61101,
        description: "large, sees in the dark, follows scent, 5 legged segments, long-legged, rolls into a ball, armoured, eats the fallen",
    },
    // Underfall | large/scavenge/ranged | large, sees in the dark, 3 legged segments, low and flat, rolls into a ball, glows, spits, eats the fallen | fit 0.936 plausible 0.757 reads 0.954 total 0.897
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
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18972), girth: Fx::from_raw(26694) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(36672), mass: Fx::from_raw(39252), pitch: Fx::from_raw(217), speed: Fx::from_raw(19078), reaction: Fx::from_raw(27835), aggression: Fx::from_raw(41493), tempo: Fx::from_raw(31830), guard: Fx::from_raw(11953) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(19047), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 61319, plausible: 49615, reads: 62506, total: 58808,
        description: "large, sees in the dark, 3 legged segments, low and flat, rolls into a ball, glows, spits, eats the fallen",
    },
    // Underfall | small/scavenge/ranged | small, sees in the dark, four-legged, long-legged, long tail, armoured, spits, eats the fallen | fit 0.939 plausible 0.975 reads 0.902 total 0.935
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50006), girth: Fx::from_raw(7291) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47412), girth: Fx::from_raw(6757) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(8054), mass: Fx::from_raw(39603), pitch: Fx::from_raw(871), speed: Fx::from_raw(21208), reaction: Fx::from_raw(25763), aggression: Fx::from_raw(44004), tempo: Fx::from_raw(34609), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 61547, plausible: 63926, reads: 59122, total: 61293,
        description: "small, sees in the dark, four-legged, long-legged, long tail, armoured, spits, eats the fallen",
    },
    // Underfall | medium/scavenge/charge | medium, sees in the dark, hears you move, four-legged, head high on a long neck, long tail, hooves, eats the fallen | fit 0.961 plausible 0.972 reads 0.865 total 0.930
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27193), girth: Fx::from_raw(36124) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22357), girth: Fx::from_raw(45846) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(22967), mass: Fx::from_raw(45974), pitch: Fx::from_raw(260), speed: Fx::from_raw(46922), reaction: Fx::from_raw(15632), aggression: Fx::from_raw(28947), tempo: Fx::from_raw(20613), guard: Fx::from_raw(24426) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 63005, plausible: 63705, reads: 56697, total: 60972,
        description: "medium, sees in the dark, hears you move, four-legged, head high on a long neck, long tail, hooves, eats the fallen",
    },
    // Underfall | large/filter/charge | large, sees in the dark, feels the floor, four-legged, leans back, front high, a frill behind the head, long tail, talons, swims and wades, drawn to light | fit 0.908 plausible 0.876 reads 0.895 total 0.895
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(32386), girth: Fx::from_raw(30974) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34199), girth: Fx::from_raw(29733) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(36227), mass: Fx::from_raw(33243), pitch: Fx::from_raw(21844), speed: Fx::from_raw(45766), reaction: Fx::from_raw(30331), aggression: Fx::from_raw(16641), tempo: Fx::from_raw(38272), guard: Fx::from_raw(5134) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 59484, plausible: 57417, reads: 58632, total: 58669,
        description: "large, sees in the dark, feels the floor, four-legged, leans back, front high, a frill behind the head, long tail, talons, swims and wades, drawn to light",
    },
    // Underfall | tiny/filter/charge | tiny, sees in the dark, hears you move, six-legged, head high on a long neck, a frill behind the head, long tail, swims and wades | fit 0.910 plausible 0.961 reads 0.809 total 0.887
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Filter, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(22897), girth: Fx::from_raw(29956) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35412), girth: Fx::from_raw(21136) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32651), girth: Fx::from_raw(25920) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(4631), mass: Fx::from_raw(30968), pitch: Fx::from_raw(556), speed: Fx::from_raw(50710), reaction: Fx::from_raw(37263), aggression: Fx::from_raw(16585), tempo: Fx::from_raw(45646), guard: Fx::from_raw(5993) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 59636, plausible: 62998, reads: 53011, total: 58157,
        description: "tiny, sees in the dark, hears you move, six-legged, head high on a long neck, a frill behind the head, long tail, swims and wades",
    },
    // Underfall | large/hunt/ranged | large, sees in the dark, long tail, limbless, lives in the water, armoured, spits | fit 0.794 plausible 0.929 reads 0.944 total 0.880
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ranged },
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
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33479), mass: Fx::from_raw(35922), pitch: Fx::from_raw(313), speed: Fx::from_raw(19763), reaction: Fx::from_raw(25704), aggression: Fx::from_raw(43307), tempo: Fx::from_raw(37620), guard: Fx::from_raw(12966) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Water, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 52048, plausible: 60906, reads: 61857, total: 57695,
        description: "large, sees in the dark, long tail, limbless, lives in the water, armoured, spits",
    },
    // Underfall | large/browse/charge | large, sees in the dark, four-legged, hunched, rear high, hooves, armoured, guards a den | fit 0.847 plausible 0.924 reads 0.924 total 0.893
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24151), girth: Fx::from_raw(39625) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24580), girth: Fx::from_raw(38381) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(32976), mass: Fx::from_raw(46607), pitch: Fx::from_raw(21844), speed: Fx::from_raw(24512), reaction: Fx::from_raw(24392), aggression: Fx::from_raw(27622), tempo: Fx::from_raw(20560), guard: Fx::from_raw(22085) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(720896), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 55505, plausible: 60537, reads: 60552, total: 58529,
        description: "large, sees in the dark, four-legged, hunched, rear high, hooves, armoured, guards a den",
    },
    // Underfall | huge/hunt/charge | huge, sees in the dark, four-legged, long-legged, a frill behind the head, glows | fit 0.774 plausible 0.964 reads 0.960 total 0.886
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48197), girth: Fx::from_raw(5041) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(51006), girth: Fx::from_raw(5646) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(43055), mass: Fx::from_raw(34734), pitch: Fx::from_raw(926), speed: Fx::from_raw(21165), reaction: Fx::from_raw(26121), aggression: Fx::from_raw(33361), tempo: Fx::from_raw(30375), guard: Fx::from_raw(15689) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(58184), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 50700, plausible: 63145, reads: 62914, total: 58086,
        description: "huge, sees in the dark, four-legged, long-legged, a frill behind the head, glows",
    },
    // Underfall | medium/scavenge/ambush | medium, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, head high on a long neck, a frill behind the head, glows, lies in wait, eats the fallen | fit 0.974 plausible 0.590 reads 0.931 total 0.863
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16525), girth: Fx::from_raw(36880) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16187), girth: Fx::from_raw(32902) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(20235), girth: Fx::from_raw(34632) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(25615), mass: Fx::from_raw(43339), pitch: Fx::from_raw(154), speed: Fx::from_raw(16227), reaction: Fx::from_raw(31468), aggression: Fx::from_raw(54746), tempo: Fx::from_raw(47131), guard: Fx::from_raw(11669) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(28449), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 63852, plausible: 38644, reads: 61021, total: 56559,
        description: "medium, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, head high on a long neck, a frill behind the head, glows, lies in wait, eats the fallen",
    },
    // Underfall | huge/hunt/ambush | huge, sees in the dark, four-legged, a sail on its back, a frill behind the head, lies in wait | fit 0.783 plausible 0.961 reads 0.969 total 0.893
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32687), girth: Fx::from_raw(30145) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(21311), girth: Fx::from_raw(33939) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(39991), mass: Fx::from_raw(40701), pitch: Fx::from_raw(0), speed: Fx::from_raw(13820), reaction: Fx::from_raw(27336), aggression: Fx::from_raw(43005), tempo: Fx::from_raw(28817), guard: Fx::from_raw(18944) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 51345, plausible: 62990, reads: 63497, total: 58509,
        description: "huge, sees in the dark, four-legged, a sail on its back, a frill behind the head, lies in wait",
    },
    // Underfall | medium/browse/charge | medium, sees in the dark, feels the floor, six-legged, long-legged, a frill behind the head, flies, drawn to light | fit 0.809 plausible 0.944 reads 0.860 total 0.860
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(63438), girth: Fx::from_raw(15657) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48796), girth: Fx::from_raw(6755) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49120), girth: Fx::from_raw(5960) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41744), girth: Fx::from_raw(12131) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(19067), mass: Fx::from_raw(30548), pitch: Fx::from_raw(2210), speed: Fx::from_raw(27870), reaction: Fx::from_raw(38413), aggression: Fx::from_raw(15266), tempo: Fx::from_raw(40498), guard: Fx::from_raw(8488) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 53008, plausible: 61850, reads: 56360, total: 56391,
        description: "medium, sees in the dark, feels the floor, six-legged, long-legged, a frill behind the head, flies, drawn to light",
    },
    // Underfall | huge/browse/charge | huge, sees in the dark, feels the floor, eight-legged, head high on a long neck, stinging tail, talons, guards a den | fit 0.834 plausible 0.921 reads 0.815 total 0.849
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35250), girth: Fx::from_raw(16712) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37975), girth: Fx::from_raw(12414) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(30938), girth: Fx::from_raw(16314) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(26211), girth: Fx::from_raw(20781) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Sting, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(42389), mass: Fx::from_raw(28973), pitch: Fx::from_raw(18638), speed: Fx::from_raw(49218), reaction: Fx::from_raw(32429), aggression: Fx::from_raw(17744), tempo: Fx::from_raw(46519), guard: Fx::from_raw(10499) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(589824), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 54646, plausible: 60342, reads: 53407, total: 55636,
        description: "huge, sees in the dark, feels the floor, eight-legged, head high on a long neck, stinging tail, talons, guards a den",
    },
    // Underfall | large/browse/ranged | large, sharp-eyed, feels the floor, broad, long tail, rolls into a ball, armoured, spits | fit 0.734 plausible 0.958 reads 0.872 total 0.838
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41371), girth: Fx::from_raw(19097) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(11298), girth: Fx::from_raw(35587) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29317), mass: Fx::from_raw(44439), pitch: Fx::from_raw(460), speed: Fx::from_raw(20944), reaction: Fx::from_raw(28384), aggression: Fx::from_raw(18558), tempo: Fx::from_raw(26051), guard: Fx::from_raw(33650) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 48106, plausible: 62764, reads: 57118, total: 54924,
        description: "large, sharp-eyed, feels the floor, broad, long tail, rolls into a ball, armoured, spits",
    },
    // Underfall | small/scavenge/ambush | small, sharp-eyed, feels the floor, hears you move, follows scent, broad, talons, rolls into a ball, armoured, lies in wait, eats the fallen | fit 0.990 plausible 0.551 reads 0.926 total 0.858
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(47572), girth: Fx::from_raw(4768) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(20114), girth: Fx::from_raw(12778) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(11873), mass: Fx::from_raw(39580), pitch: Fx::from_raw(1158), speed: Fx::from_raw(20094), reaction: Fx::from_raw(28512), aggression: Fx::from_raw(15975), tempo: Fx::from_raw(40676), guard: Fx::from_raw(16267) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 64866, plausible: 36086, reads: 60671, total: 56202,
        description: "small, sharp-eyed, feels the floor, hears you move, follows scent, broad, talons, rolls into a ball, armoured, lies in wait, eats the fallen",
    },
    // Underfall | large/filter/flees | large, sharp-eyed, hears you move, eight-legged, long-legged, a sail on its back, swims and wades, bolts with its herd | fit 0.732 plausible 0.960 reads 0.911 total 0.852
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Filter, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49629), girth: Fx::from_raw(7083) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(54084), girth: Fx::from_raw(10212) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49159), girth: Fx::from_raw(8052) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45643), girth: Fx::from_raw(6050) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(39064), mass: Fx::from_raw(36630), pitch: Fx::from_raw(35), speed: Fx::from_raw(19768), reaction: Fx::from_raw(25775), aggression: Fx::from_raw(15961), tempo: Fx::from_raw(36256), guard: Fx::from_raw(21737) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 47973, plausible: 62943, reads: 59730, total: 55830,
        description: "large, sharp-eyed, hears you move, eight-legged, long-legged, a sail on its back, swims and wades, bolts with its herd",
    },
    // Underfall | medium/browse/ambush | medium, sees in the dark, six-legged, head high on a long neck, talons, lies in wait, drawn to light | fit 0.855 plausible 0.920 reads 0.776 total 0.843
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38050), girth: Fx::from_raw(23685) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36032), girth: Fx::from_raw(16547) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(29230), girth: Fx::from_raw(29279) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(26529), mass: Fx::from_raw(27687), pitch: Fx::from_raw(142), speed: Fx::from_raw(49110), reaction: Fx::from_raw(33045), aggression: Fx::from_raw(16727), tempo: Fx::from_raw(47061), guard: Fx::from_raw(9794) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 56006, plausible: 60294, reads: 50826, total: 55265,
        description: "medium, sees in the dark, six-legged, head high on a long neck, talons, lies in wait, drawn to light",
    },
    // Underfall | small/scavenge/charge | small, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, long-legged, a sail on its back, a frill behind the head, long tail, guards a den, eats the fallen | fit 0.990 plausible 0.659 reads 0.875 total 0.867
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48504), girth: Fx::from_raw(11197) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(9089), mass: Fx::from_raw(41151), pitch: Fx::from_raw(1854), speed: Fx::from_raw(24038), reaction: Fx::from_raw(27875), aggression: Fx::from_raw(44958), tempo: Fx::from_raw(35471), guard: Fx::from_raw(15667) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(589824), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 64876, plausible: 43180, reads: 57322, total: 56808,
        description: "small, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, long-legged, a sail on its back, a frill behind the head, long tail, guards a den, eats the fallen",
    },
    // Underfall | medium/browse/ranged | medium, sees in the dark, hears you move, two-legged, head high on a long neck, long tail, talons, spits | fit 0.867 plausible 0.775 reads 0.827 total 0.830
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(27333), girth: Fx::from_raw(38358) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(17871), mass: Fx::from_raw(28087), pitch: Fx::from_raw(0), speed: Fx::from_raw(47740), reaction: Fx::from_raw(33102), aggression: Fx::from_raw(16660), tempo: Fx::from_raw(45643), guard: Fx::from_raw(16317) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 56830, plausible: 50806, reads: 54173, total: 54394,
        description: "medium, sees in the dark, hears you move, two-legged, head high on a long neck, long tail, talons, spits",
    },
    // Underfall | medium/hunt/armour | medium, sees in the dark, two-legged, head high on a long neck, talons, armoured | fit 0.807 plausible 0.743 reads 0.863 total 0.810
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(39109), girth: Fx::from_raw(12472) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18308), mass: Fx::from_raw(39309), pitch: Fx::from_raw(2786), speed: Fx::from_raw(20451), reaction: Fx::from_raw(26119), aggression: Fx::from_raw(39632), tempo: Fx::from_raw(38768), guard: Fx::from_raw(45269) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 52857, plausible: 48683, reads: 56535, total: 53100,
        description: "medium, sees in the dark, two-legged, head high on a long neck, talons, armoured",
    },
    // Underfall | huge/hunt/flees | huge, sharp-eyed, feels the floor, follows scent, six-legged, long tail, bolts with its herd | fit 0.761 plausible 0.976 reads 0.723 total 0.801
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(22705), girth: Fx::from_raw(28472) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18505), girth: Fx::from_raw(31866) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24682), girth: Fx::from_raw(30161) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(41518), mass: Fx::from_raw(30380), pitch: Fx::from_raw(661), speed: Fx::from_raw(41925), reaction: Fx::from_raw(40625), aggression: Fx::from_raw(58506), tempo: Fx::from_raw(45885), guard: Fx::from_raw(5500) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 49841, plausible: 63974, reads: 47368, total: 52508,
        description: "huge, sharp-eyed, feels the floor, follows scent, six-legged, long tail, bolts with its herd",
    },
    // Underfall | medium/browse/flees | medium, sees in the dark, follows scent, two-legged, head high on a long neck, hooves, bolts with its herd | fit 0.862 plausible 0.655 reads 0.898 total 0.823
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25769), girth: Fx::from_raw(40798) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Burden },
                sliders: Sliders { size: Fx::from_raw(25127), mass: Fx::from_raw(44523), pitch: Fx::from_raw(15), speed: Fx::from_raw(41721), reaction: Fx::from_raw(20004), aggression: Fx::from_raw(20316), tempo: Fx::from_raw(19392), guard: Fx::from_raw(4567) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 56507, plausible: 42927, reads: 58855, total: 53933,
        description: "medium, sees in the dark, follows scent, two-legged, head high on a long neck, hooves, bolts with its herd",
    },
    // Underfall | small/browse/swarm | small, a swarm of 121, sharp-eyed, follows scent, two-legged, a sail on its back, talons, shuns light | fit 0.731 plausible 0.922 reads 0.711 total 0.772
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(48399), girth: Fx::from_raw(9493) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(23351), girth: Fx::from_raw(21213) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(10477), mass: Fx::from_raw(23679), pitch: Fx::from_raw(34843), speed: Fx::from_raw(49785), reaction: Fx::from_raw(42531), aggression: Fx::from_raw(33821), tempo: Fx::from_raw(44783), guard: Fx::from_raw(15622) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 121, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 47930, plausible: 60452, reads: 46603, total: 50596,
        description: "small, a swarm of 121, sharp-eyed, follows scent, two-legged, a sail on its back, talons, shuns light",
    },
    // Great Wood | large/graze/flees | large, sharp-eyed, hears you move, eight-legged, long-legged, burrows, bolts with its herd | fit 0.902 plausible 0.954 reads 0.918 total 0.920
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "fast grazer of the clearing grass, bolts to the trunks",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48008), girth: Fx::from_raw(3777) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(55042), girth: Fx::from_raw(8703) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50557), girth: Fx::from_raw(9537) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49048), girth: Fx::from_raw(4183) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29370), mass: Fx::from_raw(37812), pitch: Fx::from_raw(505), speed: Fx::from_raw(18343), reaction: Fx::from_raw(27143), aggression: Fx::from_raw(16640), tempo: Fx::from_raw(37497), guard: Fx::from_raw(15016) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 59087, plausible: 62513, reads: 60140, total: 60312,
        description: "large, sharp-eyed, hears you move, eight-legged, long-legged, burrows, bolts with its herd",
    },
    // Great Wood | huge/graze/armour | huge, sharp-eyed, sees only what moves, feels the floor, follows scent, 3 legged segments, broad, hooves, rolls into a ball, armoured | fit 0.897 plausible 0.789 reads 0.867 total 0.860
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20723), girth: Fx::from_raw(37873) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(41681), mass: Fx::from_raw(43761), pitch: Fx::from_raw(3675), speed: Fx::from_raw(27485), reaction: Fx::from_raw(28040), aggression: Fx::from_raw(16555), tempo: Fx::from_raw(19764), guard: Fx::from_raw(17201) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 58787, plausible: 51682, reads: 56841, total: 56329,
        description: "huge, sharp-eyed, sees only what moves, feels the floor, follows scent, 3 legged segments, broad, hooves, rolls into a ball, armoured",
    },
    // Great Wood | small/hunt/ranged | small, sharp-eyed, hears you move, follows scent, limbless, spits | fit 0.806 plausible 0.987 reads 0.933 total 0.895
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "branch-dwelling spitter that hits a body on a limb from above",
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
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9804), mass: Fx::from_raw(32953), pitch: Fx::from_raw(280), speed: Fx::from_raw(38779), reaction: Fx::from_raw(29256), aggression: Fx::from_raw(48342), tempo: Fx::from_raw(29675), guard: Fx::from_raw(3510) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 52792, plausible: 64659, reads: 61161, total: 58687,
        description: "small, sharp-eyed, hears you move, follows scent, limbless, spits",
    },
    // Great Wood | small/scavenge/swarm | small, a swarm of 82, sharp-eyed, hears you move, two-legged, long-legged, a frill behind the head, long tail, eats the fallen, bolts with its herd | fit 0.747 plausible 0.702 reads 0.877 total 0.781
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44006), girth: Fx::from_raw(10012) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11708), mass: Fx::from_raw(37150), pitch: Fx::from_raw(0), speed: Fx::from_raw(20690), reaction: Fx::from_raw(25544), aggression: Fx::from_raw(40430), tempo: Fx::from_raw(31628), guard: Fx::from_raw(14110) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 82, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 48927, plausible: 46011, reads: 57467, total: 51187,
        description: "small, a swarm of 82, sharp-eyed, hears you move, two-legged, long-legged, a frill behind the head, long tail, eats the fallen, bolts with its herd",
    },
    // Great Wood | large/hunt/ambush | large, sharp-eyed, hears you move, follows scent, eight-legged, long-legged, talons, lies in wait | fit 0.785 plausible 0.966 reads 0.916 total 0.876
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(49003), girth: Fx::from_raw(8873) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49408), girth: Fx::from_raw(6014) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47201), girth: Fx::from_raw(1846) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48829), girth: Fx::from_raw(4640) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(37095), mass: Fx::from_raw(36727), pitch: Fx::from_raw(4135), speed: Fx::from_raw(18314), reaction: Fx::from_raw(36419), aggression: Fx::from_raw(31329), tempo: Fx::from_raw(28538), guard: Fx::from_raw(13288) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 51423, plausible: 63284, reads: 60019, total: 57396,
        description: "large, sharp-eyed, hears you move, follows scent, eight-legged, long-legged, talons, lies in wait",
    },
    // Great Wood | large/graze/charge | large, sharp-eyed, hears you move, four-legged, a sail on its back, long tail, hooves, guards a den | fit 0.908 plausible 0.969 reads 0.931 total 0.931
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27252), girth: Fx::from_raw(40829) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23912), girth: Fx::from_raw(38367) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(33802), mass: Fx::from_raw(45688), pitch: Fx::from_raw(0), speed: Fx::from_raw(44673), reaction: Fx::from_raw(19420), aggression: Fx::from_raw(28002), tempo: Fx::from_raw(21906), guard: Fx::from_raw(31711) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(786432), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 59492, plausible: 63534, reads: 60988, total: 61026,
        description: "large, sharp-eyed, hears you move, four-legged, a sail on its back, long tail, hooves, guards a den",
    },
    // Great Wood | medium/graze/flees | medium, sharp-eyed, hears you move, a frill behind the head, limbless, runs from the large | fit 0.909 plausible 0.959 reads 0.915 total 0.923
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Flees },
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
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(29133), mass: Fx::from_raw(34418), pitch: Fx::from_raw(7966), speed: Fx::from_raw(30938), reaction: Fx::from_raw(25235), aggression: Fx::from_raw(16097), tempo: Fx::from_raw(30355), guard: Fx::from_raw(6735) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 59584, plausible: 62819, reads: 59943, total: 60518,
        description: "medium, sharp-eyed, hears you move, a frill behind the head, limbless, runs from the large",
    },
    // Great Wood | medium/graze/armour | medium, sharp-eyed, hears you move, follows scent, low and flat, rolls into a ball, armoured | fit 0.954 plausible 0.971 reads 0.825 total 0.913
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(12861), girth: Fx::from_raw(32587) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(9698), girth: Fx::from_raw(33818) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(21153), mass: Fx::from_raw(46600), pitch: Fx::from_raw(0), speed: Fx::from_raw(22639), reaction: Fx::from_raw(34810), aggression: Fx::from_raw(16106), tempo: Fx::from_raw(36626), guard: Fx::from_raw(39757) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 62507, plausible: 63639, reads: 54074, total: 59838,
        description: "medium, sharp-eyed, hears you move, follows scent, low and flat, rolls into a ball, armoured",
    },
    // Great Wood | small/graze/charge | small, sharp-eyed, hears you move, a frill behind the head, limbless, guards a den | fit 0.904 plausible 0.977 reads 0.959 total 0.942
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Charge },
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
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(13314), mass: Fx::from_raw(31152), pitch: Fx::from_raw(857), speed: Fx::from_raw(42744), reaction: Fx::from_raw(35202), aggression: Fx::from_raw(16853), tempo: Fx::from_raw(45734), guard: Fx::from_raw(4612) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(524288), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 59253, plausible: 64019, reads: 62862, total: 61707,
        description: "small, sharp-eyed, hears you move, a frill behind the head, limbless, guards a den",
    },
    // Great Wood | medium/graze/ranged | medium, sharp-eyed, hears you move, follows scent, six-legged, long-legged, a frill behind the head, spits | fit 0.952 plausible 0.957 reads 0.894 total 0.933
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49534), girth: Fx::from_raw(10397) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48738), girth: Fx::from_raw(6676) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49215), girth: Fx::from_raw(5310) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(29199), mass: Fx::from_raw(36193), pitch: Fx::from_raw(5639), speed: Fx::from_raw(20718), reaction: Fx::from_raw(27852), aggression: Fx::from_raw(16207), tempo: Fx::from_raw(30201), guard: Fx::from_raw(19703) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 62400, plausible: 62743, reads: 58619, total: 61162,
        description: "medium, sharp-eyed, hears you move, follows scent, six-legged, long-legged, a frill behind the head, spits",
    },
    // Great Wood | tiny/graze/charge | tiny, sharp-eyed, follows scent, 4 legged segments, long-legged, talons, burrows | fit 0.905 plausible 0.977 reads 0.925 total 0.930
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(47840), girth: Fx::from_raw(5531) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(4028), mass: Fx::from_raw(38342), pitch: Fx::from_raw(0), speed: Fx::from_raw(20403), reaction: Fx::from_raw(25908), aggression: Fx::from_raw(18101), tempo: Fx::from_raw(31288), guard: Fx::from_raw(12233) },
                form: Form { trunk: 4, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 59291, plausible: 64012, reads: 60613, total: 60933,
        description: "tiny, sharp-eyed, follows scent, 4 legged segments, long-legged, talons, burrows",
    },
    // Great Wood | medium/browse/ranged | medium, sharp-eyed, hears you move, four-legged, head high on a long neck, club tail, armoured, spits | fit 0.845 plausible 0.964 reads 0.879 total 0.887
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(12682), girth: Fx::from_raw(39406) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18226), girth: Fx::from_raw(40146) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(23401), mass: Fx::from_raw(44284), pitch: Fx::from_raw(1379), speed: Fx::from_raw(19520), reaction: Fx::from_raw(29443), aggression: Fx::from_raw(16176), tempo: Fx::from_raw(21320), guard: Fx::from_raw(39761) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 55379, plausible: 63155, reads: 57626, total: 58109,
        description: "medium, sharp-eyed, hears you move, four-legged, head high on a long neck, club tail, armoured, spits",
    },
    // Great Wood | small/graze/flees | small, sharp-eyed, follows scent, four-legged, a frill behind the head, long tail, flies, guards a den, runs from the large | fit 0.912 plausible 0.877 reads 0.860 total 0.885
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
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(51260), girth: Fx::from_raw(13523) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39314), girth: Fx::from_raw(25876) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35082), girth: Fx::from_raw(28758) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(10984), mass: Fx::from_raw(32120), pitch: Fx::from_raw(660), speed: Fx::from_raw(39028), reaction: Fx::from_raw(28787), aggression: Fx::from_raw(15822), tempo: Fx::from_raw(36379), guard: Fx::from_raw(10789) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(983040), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 59758, plausible: 57481, reads: 56360, total: 57999,
        description: "small, sharp-eyed, follows scent, four-legged, a frill behind the head, long tail, flies, guards a den, runs from the large",
    },
    // Great Wood | small/browse/ranged | small, sharp-eyed, hears you move, four-legged, head high on a long neck, hunched, rear high, long tail, hooves, spits, lies in wait | fit 0.853 plausible 0.951 reads 0.870 total 0.883
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22405), girth: Fx::from_raw(39657) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22803), girth: Fx::from_raw(41985) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(12298), mass: Fx::from_raw(46309), pitch: Fx::from_raw(21844), speed: Fx::from_raw(46639), reaction: Fx::from_raw(17917), aggression: Fx::from_raw(28069), tempo: Fx::from_raw(19649), guard: Fx::from_raw(29505) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 55890, plausible: 62317, reads: 57018, total: 57891,
        description: "small, sharp-eyed, hears you move, four-legged, head high on a long neck, hunched, rear high, long tail, hooves, spits, lies in wait",
    },
    // Great Wood | huge/hunt/charge | huge, sharp-eyed, hears you move, follows scent, four-legged, long-legged, long tail, talons, burrows | fit 0.760 plausible 0.965 reads 0.966 total 0.883
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(49827), girth: Fx::from_raw(7702) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45765), girth: Fx::from_raw(6131) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(43447), mass: Fx::from_raw(35770), pitch: Fx::from_raw(355), speed: Fx::from_raw(20040), reaction: Fx::from_raw(27984), aggression: Fx::from_raw(16437), tempo: Fx::from_raw(35328), guard: Fx::from_raw(17421) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 49836, plausible: 63212, reads: 63293, total: 57889,
        description: "huge, sharp-eyed, hears you move, follows scent, four-legged, long-legged, long tail, talons, burrows",
    },
    // Great Wood | small/graze/ambush | small, sharp-eyed, feels the floor, four-legged, long-legged, armoured, lies in wait | fit 0.912 plausible 0.931 reads 0.832 total 0.889
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(45419), girth: Fx::from_raw(2222) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47690), girth: Fx::from_raw(5546) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(7590), mass: Fx::from_raw(36626), pitch: Fx::from_raw(160), speed: Fx::from_raw(22000), reaction: Fx::from_raw(29785), aggression: Fx::from_raw(21393), tempo: Fx::from_raw(47246), guard: Fx::from_raw(12148) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 59772, plausible: 61045, reads: 54496, total: 58243,
        description: "small, sharp-eyed, feels the floor, four-legged, long-legged, armoured, lies in wait",
    },
    // Great Wood | large/browse/charge | large, sharp-eyed, feels the floor, hears you move, eight-legged, long-legged, head high on a long neck, long tail | fit 0.840 plausible 0.975 reads 0.909 total 0.898
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47983), girth: Fx::from_raw(5375) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48167), girth: Fx::from_raw(6072) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47073), girth: Fx::from_raw(7156) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48819), girth: Fx::from_raw(8428) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(35071), mass: Fx::from_raw(34150), pitch: Fx::from_raw(740), speed: Fx::from_raw(24926), reaction: Fx::from_raw(35333), aggression: Fx::from_raw(16676), tempo: Fx::from_raw(39195), guard: Fx::from_raw(9404) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 55027, plausible: 63923, reads: 59569, total: 58840,
        description: "large, sharp-eyed, feels the floor, hears you move, eight-legged, long-legged, head high on a long neck, long tail",
    },
    // Great Wood | large/browse/ambush | large, sharp-eyed, sees only what moves, follows scent, eight-legged, long-legged, head high on a long neck, a frill behind the head, talons, burrows, lies in wait | fit 0.802 plausible 0.903 reads 0.947 total 0.878
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(49490), girth: Fx::from_raw(4404) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49711), girth: Fx::from_raw(12192) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47169), girth: Fx::from_raw(5043) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50972), girth: Fx::from_raw(5526) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(34350), mass: Fx::from_raw(37024), pitch: Fx::from_raw(505), speed: Fx::from_raw(22161), reaction: Fx::from_raw(35332), aggression: Fx::from_raw(15226), tempo: Fx::from_raw(40113), guard: Fx::from_raw(19408) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 52531, plausible: 59157, reads: 62040, total: 57515,
        description: "large, sharp-eyed, sees only what moves, follows scent, eight-legged, long-legged, head high on a long neck, a frill behind the head, talons, burrows, lies in wait",
    },
    // Great Wood | small/graze/swarm | small, a swarm of 85, sharp-eyed, hears you move, follows scent, four-legged, long tail, talons | fit 0.955 plausible 0.941 reads 0.741 total 0.876
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(37416), girth: Fx::from_raw(30411) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(25243), girth: Fx::from_raw(31642) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(7487), mass: Fx::from_raw(24187), pitch: Fx::from_raw(9), speed: Fx::from_raw(50190), reaction: Fx::from_raw(42764), aggression: Fx::from_raw(16163), tempo: Fx::from_raw(46651), guard: Fx::from_raw(14990) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 85, spread: Fx::from_raw(458752) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 62596, plausible: 61642, reads: 48538, total: 57437,
        description: "small, a swarm of 85, sharp-eyed, hears you move, follows scent, four-legged, long tail, talons",
    },
    // Great Wood | medium/graze/ambush | medium, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, long-legged, a sail on its back, a frill behind the head, talons, lies in wait, guards a den | fit 0.987 plausible 0.645 reads 0.892 total 0.868
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(45609), girth: Fx::from_raw(2318) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(18020), mass: Fx::from_raw(41079), pitch: Fx::from_raw(994), speed: Fx::from_raw(20646), reaction: Fx::from_raw(27862), aggression: Fx::from_raw(17114), tempo: Fx::from_raw(30691), guard: Fx::from_raw(12291) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(589824), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 64661, plausible: 42280, reads: 58428, total: 56884,
        description: "medium, sharp-eyed, feels the floor, hears you move, follows scent, two-legged, long-legged, a sail on its back, a frill behind the head, talons, lies in wait, guards a den",
    },
    // Great Wood | medium/hunt/ranged | medium, sharp-eyed, follows scent, two-legged, head high on a long neck, a frill behind the head, flies, spits, drawn to light | fit 0.790 plausible 0.955 reads 0.878 total 0.862
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(54625), girth: Fx::from_raw(11917) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16968), girth: Fx::from_raw(18900) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(25923), mass: Fx::from_raw(23466), pitch: Fx::from_raw(29460), speed: Fx::from_raw(27502), reaction: Fx::from_raw(45510), aggression: Fx::from_raw(28254), tempo: Fx::from_raw(46565), guard: Fx::from_raw(18698) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 51780, plausible: 62619, reads: 57526, total: 56500,
        description: "medium, sharp-eyed, follows scent, two-legged, head high on a long neck, a frill behind the head, flies, spits, drawn to light",
    },
    // Great Wood | large/hunt/charge | large, sharp-eyed, feels the floor, follows scent, four-legged, head high on a long neck, flies, drawn to light | fit 0.789 plausible 0.922 reads 0.901 total 0.861
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(63634), girth: Fx::from_raw(16183) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35892), girth: Fx::from_raw(8850) }),
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(15451), girth: Fx::from_raw(17444) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(34859), mass: Fx::from_raw(27032), pitch: Fx::from_raw(30191), speed: Fx::from_raw(44636), reaction: Fx::from_raw(35882), aggression: Fx::from_raw(37557), tempo: Fx::from_raw(45855), guard: Fx::from_raw(25821) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 51727, plausible: 60396, reads: 59055, total: 56459,
        description: "large, sharp-eyed, feels the floor, follows scent, four-legged, head high on a long neck, flies, drawn to light",
    },
    // Great Wood | huge/graze/charge | huge, sharp-eyed, hears you move, follows scent, two-legged, leans back, front high, long tail, talons, flies | fit 0.922 plausible 0.723 reads 0.881 total 0.858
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
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(60465), girth: Fx::from_raw(18642) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(25522), girth: Fx::from_raw(32332) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(40950), mass: Fx::from_raw(29016), pitch: Fx::from_raw(21844), speed: Fx::from_raw(44461), reaction: Fx::from_raw(38193), aggression: Fx::from_raw(15777), tempo: Fx::from_raw(45672), guard: Fx::from_raw(16972) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 60440, plausible: 47351, reads: 57760, total: 56229,
        description: "huge, sharp-eyed, hears you move, follows scent, two-legged, leans back, front high, long tail, talons, flies",
    },
    // Great Wood | huge/hunt/flees | huge, sharp-eyed, follows scent, four-legged, long-legged, a frill behind the head, bolts with its herd | fit 0.764 plausible 0.944 reads 0.902 total 0.857
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39662), girth: Fx::from_raw(14611) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25255), girth: Fx::from_raw(28673) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(40618), mass: Fx::from_raw(33203), pitch: Fx::from_raw(1725), speed: Fx::from_raw(50025), reaction: Fx::from_raw(34815), aggression: Fx::from_raw(45328), tempo: Fx::from_raw(45177), guard: Fx::from_raw(14169) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 50072, plausible: 61835, reads: 59128, total: 56182,
        description: "huge, sharp-eyed, follows scent, four-legged, long-legged, a frill behind the head, bolts with its herd",
    },
    // Great Wood | medium/hunt/swarm | medium, a swarm of 65, sharp-eyed, 5 legged segments, low and flat, rolls into a ball, armoured | fit 0.758 plausible 0.929 reads 0.867 total 0.839
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15924), girth: Fx::from_raw(30042) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20812), mass: Fx::from_raw(38403), pitch: Fx::from_raw(0), speed: Fx::from_raw(20860), reaction: Fx::from_raw(30498), aggression: Fx::from_raw(29933), tempo: Fx::from_raw(27590), guard: Fx::from_raw(15180) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 65, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 49692, plausible: 60890, reads: 56826, total: 54988,
        description: "medium, a swarm of 65, sharp-eyed, 5 legged segments, low and flat, rolls into a ball, armoured",
    },
    // Great Wood | tiny/hunt/ranged | tiny, sharp-eyed, feels the floor, 4 legged segments, long-legged, rolls into a ball, armoured, spits | fit 0.802 plausible 0.886 reads 0.862 total 0.844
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41853), girth: Fx::from_raw(17093) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(5048), mass: Fx::from_raw(42262), pitch: Fx::from_raw(6016), speed: Fx::from_raw(18535), reaction: Fx::from_raw(26381), aggression: Fx::from_raw(32182), tempo: Fx::from_raw(19202), guard: Fx::from_raw(10596) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 52528, plausible: 58048, reads: 56523, total: 55306,
        description: "tiny, sharp-eyed, feels the floor, 4 legged segments, long-legged, rolls into a ball, armoured, spits",
    },
    // Great Wood | medium/hunt/armour | medium, sharp-eyed, hears you move, four-legged, a sail on its back, long tail, armoured, stone magic | fit 0.679 plausible 0.980 reads 0.934 total 0.843
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(19846), girth: Fx::from_raw(34838) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23866), girth: Fx::from_raw(33772) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(25367), mass: Fx::from_raw(38683), pitch: Fx::from_raw(0), speed: Fx::from_raw(31728), reaction: Fx::from_raw(24947), aggression: Fx::from_raw(47946), tempo: Fx::from_raw(46665), guard: Fx::from_raw(35747) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::NONE },
            },
        fit: 44485, plausible: 64238, reads: 61192, total: 55270,
        description: "medium, sharp-eyed, hears you move, four-legged, a sail on its back, long tail, armoured, stone magic",
    },
    // Great Wood | tiny/hunt/flees | tiny, sharp-eyed, feels the floor, six-legged, club tail, bolts with its herd | fit 0.801 plausible 0.946 reads 0.763 total 0.824
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(20456), girth: Fx::from_raw(27865) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(20472), girth: Fx::from_raw(36256) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23014), girth: Fx::from_raw(30858) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(5288), mass: Fx::from_raw(30318), pitch: Fx::from_raw(385), speed: Fx::from_raw(43379), reaction: Fx::from_raw(39190), aggression: Fx::from_raw(59097), tempo: Fx::from_raw(47986), guard: Fx::from_raw(3838) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 52525, plausible: 61986, reads: 50000, total: 54006,
        description: "tiny, sharp-eyed, feels the floor, six-legged, club tail, bolts with its herd",
    },
    // Great Wood | tiny/hunt/swarm | tiny, a swarm of 200, sharp-eyed, follows scent, four-legged, head high on a long neck, long tail | fit 0.802 plausible 0.980 reads 0.724 total 0.820
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(25528), girth: Fx::from_raw(25858) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26361), girth: Fx::from_raw(27671) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(545), mass: Fx::from_raw(27656), pitch: Fx::from_raw(0), speed: Fx::from_raw(49613), reaction: Fx::from_raw(37828), aggression: Fx::from_raw(51890), tempo: Fx::from_raw(47374), guard: Fx::from_raw(1931) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 200, spread: Fx::from_raw(393216) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 52591, plausible: 64218, reads: 47476, total: 53707,
        description: "tiny, a swarm of 200, sharp-eyed, follows scent, four-legged, head high on a long neck, long tail",
    },
    // Great Wood | medium/scavenge/armour | medium, sharp-eyed, hears you move, two-legged, hunched, rear high, a frill behind the head, long tail, armoured, stone magic, eats the fallen, drawn to light | fit 0.673 plausible 0.705 reads 0.949 total 0.778
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(17513), girth: Fx::from_raw(35959) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25850), girth: Fx::from_raw(34395) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(25095), mass: Fx::from_raw(37704), pitch: Fx::from_raw(29158), speed: Fx::from_raw(32332), reaction: Fx::from_raw(26848), aggression: Fx::from_raw(46961), tempo: Fx::from_raw(44544), guard: Fx::from_raw(42675) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::NONE },
            },
        fit: 44109, plausible: 46200, reads: 62186, total: 50958,
        description: "medium, sharp-eyed, hears you move, two-legged, hunched, rear high, a frill behind the head, long tail, armoured, stone magic, eats the fallen, drawn to light",
    },
    // Great Wood | large/scavenge/armour | large, sharp-eyed, follows scent, four-legged, armoured, guards a den, eats the fallen, drawn to light | fit 0.730 plausible 0.840 reads 0.832 total 0.793
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35545), girth: Fx::from_raw(10674) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(16606), girth: Fx::from_raw(19187) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33442), mass: Fx::from_raw(31341), pitch: Fx::from_raw(19299), speed: Fx::from_raw(39591), reaction: Fx::from_raw(52504), aggression: Fx::from_raw(39018), tempo: Fx::from_raw(43498), guard: Fx::from_raw(43141) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(589824), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            },
        fit: 47849, plausible: 55030, reads: 54528, total: 51981,
        description: "large, sharp-eyed, follows scent, four-legged, armoured, guards a den, eats the fallen, drawn to light",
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
