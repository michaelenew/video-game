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
    // Underfall | tiny/scavenge/swarm | tiny, a swarm of 198, sharp-eyed, feels the floor, follows scent, eight-legged, long-legged, head high on a long neck, a frill behind the head, talons, eats the fallen | fit 0.869 plausible 0.860 reads 0.841 total 0.857
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "carcass-fed mite swarm, in the carcass's lee",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(45003), girth: Fx::from_raw(6156) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49235), girth: Fx::from_raw(5836) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43099), girth: Fx::from_raw(6416) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43246), girth: Fx::from_raw(11022) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(2463), mass: Fx::from_raw(36025), pitch: Fx::from_raw(4995), speed: Fx::from_raw(20940), reaction: Fx::from_raw(36129), aggression: Fx::from_raw(17008), tempo: Fx::from_raw(35923), guard: Fx::from_raw(25884) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 198, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56924, plausible: 56365, reads: 55107, total: 56148,
        description: "tiny, a swarm of 198, sharp-eyed, feels the floor, follows scent, eight-legged, long-legged, head high on a long neck, a frill behind the head, talons, eats the fallen",
    },
    // Underfall | small/scavenge/flees | small, sees in the dark, 5 legged segments, long-legged, armoured, eats the fallen, bolts with its herd | fit 0.939 plausible 0.917 reads 0.803 total 0.886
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46623), girth: Fx::from_raw(8194) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(10686), mass: Fx::from_raw(42709), pitch: Fx::from_raw(2498), speed: Fx::from_raw(19469), reaction: Fx::from_raw(26912), aggression: Fx::from_raw(16469), tempo: Fx::from_raw(30372), guard: Fx::from_raw(26168) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61539, plausible: 60072, reads: 52630, total: 58054,
        description: "small, sees in the dark, 5 legged segments, long-legged, armoured, eats the fallen, bolts with its herd",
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
                organ: Organ { glow: Fx::from_raw(34685), spit: false, magic: Magic::Shadow },
            },
        fit: 44219, plausible: 41215, reads: 58691, total: 48533,
        description: "small, sees in the dark, follows scent, 13 legged segments, low and flat, sucker feet, clings to walls and roof, rolls into a ball, glows, shadow magic, drops on prey",
    },
    // Underfall | medium/hunt/ambush | medium, sees in the dark, four-legged, a frill behind the head, hooked feet, hangs by hooks from walls and roof, drops on prey | fit 0.791 plausible 0.707 reads 0.864 total 0.796
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "ceiling ambusher: hangs from the roof's crystals and drops",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Hook, length: Fx::from_raw(27439), girth: Fx::from_raw(25444) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24449), girth: Fx::from_raw(28786) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(13692), mass: Fx::from_raw(31373), pitch: Fx::from_raw(335), speed: Fx::from_raw(47021), reaction: Fx::from_raw(27089), aggression: Fx::from_raw(31931), tempo: Fx::from_raw(45421), guard: Fx::from_raw(1032) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51868, plausible: 46319, reads: 56652, total: 52155,
        description: "medium, sees in the dark, four-legged, a frill behind the head, hooked feet, hangs by hooks from walls and roof, drops on prey",
    },
    // Underfall | large/hunt/ambush | large, sees in the dark, long tail, limbless, swims and wades, lies in wait | fit 0.786 plausible 0.929 reads 0.883 total 0.855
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
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29816), mass: Fx::from_raw(32707), pitch: Fx::from_raw(1727), speed: Fx::from_raw(38326), reaction: Fx::from_raw(26762), aggression: Fx::from_raw(45735), tempo: Fx::from_raw(49305), guard: Fx::from_raw(3209) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51504, plausible: 60857, reads: 57839, total: 56059,
        description: "large, sees in the dark, long tail, limbless, swims and wades, lies in wait",
    },
    // Underfall | small/filter/swarm | small, a swarm of 102, sees in the dark, a frill behind the head, limbless, lives in the water, spits | fit 0.939 plausible 0.621 reads 0.898 total 0.845
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Filter, mode: Mode::Swarm },
        want: "shallow-water filter feeder in the spray",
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
                sliders: Sliders { size: Fx::from_raw(7259), mass: Fx::from_raw(33203), pitch: Fx::from_raw(466), speed: Fx::from_raw(37006), reaction: Fx::from_raw(26091), aggression: Fx::from_raw(16307), tempo: Fx::from_raw(22474), guard: Fx::from_raw(7015) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Water, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 102, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 61550, plausible: 40688, reads: 58865, total: 55394,
        description: "small, a swarm of 102, sees in the dark, a frill behind the head, limbless, lives in the water, spits",
    },
    // Underfall | large/scavenge/charge | large, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, long-legged, a sail on its back, eats the fallen | fit 0.970 plausible 0.870 reads 0.951 total 0.938
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43948), girth: Fx::from_raw(14638) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49938), girth: Fx::from_raw(5851) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43649), girth: Fx::from_raw(13697) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(34172), mass: Fx::from_raw(36138), pitch: Fx::from_raw(666), speed: Fx::from_raw(19868), reaction: Fx::from_raw(27448), aggression: Fx::from_raw(20768), tempo: Fx::from_raw(29356), guard: Fx::from_raw(6016) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 63549, plausible: 56997, reads: 62299, total: 61473,
        description: "large, sharp-eyed, feels the floor, hears you move, follows scent, six-legged, long-legged, a sail on its back, eats the fallen",
    },
    // Underfall | huge/scavenge/ranged | huge, sees in the dark, follows scent, six-legged, long-legged, long tail, spits, eats the fallen | fit 0.938 plausible 0.910 reads 0.936 total 0.930
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46048), girth: Fx::from_raw(7910) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46067), girth: Fx::from_raw(7541) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45928), girth: Fx::from_raw(10127) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(41671), mass: Fx::from_raw(36433), pitch: Fx::from_raw(0), speed: Fx::from_raw(19900), reaction: Fx::from_raw(28252), aggression: Fx::from_raw(16935), tempo: Fx::from_raw(40803), guard: Fx::from_raw(9794) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 61466, plausible: 59622, reads: 61318, total: 60953,
        description: "huge, sees in the dark, follows scent, six-legged, long-legged, long tail, spits, eats the fallen",
    },
    // Underfall | medium/scavenge/charge | medium, sees in the dark, four-legged, a frill behind the head, long tail, hooves, eats the fallen, drawn to light | fit 0.940 plausible 0.959 reads 0.887 total 0.926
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(31144), girth: Fx::from_raw(37588) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25466), girth: Fx::from_raw(29071) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(19172), mass: Fx::from_raw(40314), pitch: Fx::from_raw(0), speed: Fx::from_raw(50536), reaction: Fx::from_raw(35710), aggression: Fx::from_raw(45242), tempo: Fx::from_raw(33582), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61611, plausible: 62826, reads: 58101, total: 60686,
        description: "medium, sees in the dark, four-legged, a frill behind the head, long tail, hooves, eats the fallen, drawn to light",
    },
    // Underfall | small/scavenge/charge | small, sees in the dark, four-legged, leans back, front high, a sail on its back, hooves, guards a den, eats the fallen | fit 0.939 plausible 0.940 reads 0.881 total 0.919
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(28596), girth: Fx::from_raw(42743) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26297), girth: Fx::from_raw(38772) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(6377), mass: Fx::from_raw(46514), pitch: Fx::from_raw(25901), speed: Fx::from_raw(45616), reaction: Fx::from_raw(22492), aggression: Fx::from_raw(27554), tempo: Fx::from_raw(19243), guard: Fx::from_raw(36739) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(917504), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61552, plausible: 61616, reads: 57758, total: 60240,
        description: "small, sees in the dark, four-legged, leans back, front high, a sail on its back, hooves, guards a den, eats the fallen",
    },
    // Underfall | medium/scavenge/ranged | medium, sees in the dark, hears you move, follows scent, four-legged, a sail on its back, long tail, spits, eats the fallen | fit 0.973 plausible 0.846 reads 0.887 total 0.911
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34832), girth: Fx::from_raw(24309) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35104), girth: Fx::from_raw(20778) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(14086), mass: Fx::from_raw(32666), pitch: Fx::from_raw(182), speed: Fx::from_raw(37311), reaction: Fx::from_raw(26595), aggression: Fx::from_raw(34710), tempo: Fx::from_raw(31746), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 63779, plausible: 55425, reads: 58156, total: 59722,
        description: "medium, sees in the dark, hears you move, follows scent, four-legged, a sail on its back, long tail, spits, eats the fallen",
    },
    // Underfall | medium/hunt/ranged | medium, sees in the dark, broad, long tail, talons, rolls into a ball, armoured, spits | fit 0.801 plausible 0.977 reads 0.976 total 0.906
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13948), girth: Fx::from_raw(32071) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(46066), girth: Fx::from_raw(9091) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(27022), mass: Fx::from_raw(45463), pitch: Fx::from_raw(350), speed: Fx::from_raw(18527), reaction: Fx::from_raw(25300), aggression: Fx::from_raw(25682), tempo: Fx::from_raw(32970), guard: Fx::from_raw(6939) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 52495, plausible: 64052, reads: 63933, total: 59387,
        description: "medium, sees in the dark, broad, long tail, talons, rolls into a ball, armoured, spits",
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
                organ: Organ { glow: Fx::from_raw(19047), spit: true, magic: Magic::None },
            },
        fit: 61319, plausible: 49615, reads: 62506, total: 58808,
        description: "large, sees in the dark, 3 legged segments, low and flat, rolls into a ball, glows, spits, eats the fallen",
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
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51345, plausible: 62990, reads: 63497, total: 58509,
        description: "huge, sees in the dark, four-legged, a sail on its back, a frill behind the head, lies in wait",
    },
    // Underfall | medium/browse/ambush | medium, sees in the dark, feels the floor, four-legged, head high on a long neck, hooves, lies in wait | fit 0.861 plausible 0.962 reads 0.876 total 0.892
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26290), girth: Fx::from_raw(41415) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23392), girth: Fx::from_raw(37888) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(26581), mass: Fx::from_raw(43826), pitch: Fx::from_raw(0), speed: Fx::from_raw(35400), reaction: Fx::from_raw(22377), aggression: Fx::from_raw(28088), tempo: Fx::from_raw(24305), guard: Fx::from_raw(28916) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56422, plausible: 63043, reads: 57436, total: 58432,
        description: "medium, sees in the dark, feels the floor, four-legged, head high on a long neck, hooves, lies in wait",
    },
    // Underfall | medium/scavenge/flees | medium, sees in the dark, four-legged, long-legged, eats the fallen, bolts with its herd | fit 0.940 plausible 0.974 reads 0.876 total 0.926
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50375), girth: Fx::from_raw(7903) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47442), girth: Fx::from_raw(6798) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(20626), mass: Fx::from_raw(37041), pitch: Fx::from_raw(0), speed: Fx::from_raw(19417), reaction: Fx::from_raw(28089), aggression: Fx::from_raw(33773), tempo: Fx::from_raw(27658), guard: Fx::from_raw(6140) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61601, plausible: 63851, reads: 57419, total: 60699,
        description: "medium, sees in the dark, four-legged, long-legged, eats the fallen, bolts with its herd",
    },
    // Underfall | medium/browse/charge | medium, sees in the dark, feels the floor, eight-legged, head high on a long neck, long tail | fit 0.858 plausible 0.935 reads 0.897 total 0.891
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35109), girth: Fx::from_raw(26255) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37922), girth: Fx::from_raw(21242) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34992), girth: Fx::from_raw(24617) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31122), girth: Fx::from_raw(30019) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(28961), mass: Fx::from_raw(30526), pitch: Fx::from_raw(898), speed: Fx::from_raw(45395), reaction: Fx::from_raw(35596), aggression: Fx::from_raw(16331), tempo: Fx::from_raw(34642), guard: Fx::from_raw(676) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56261, plausible: 61262, reads: 58806, total: 58402,
        description: "medium, sees in the dark, feels the floor, eight-legged, head high on a long neck, long tail",
    },
    // Underfall | large/scavenge/flees | large, sees in the dark, sees only what moves, feels the floor, six-legged, a frill behind the head, long tail, talons, eats the fallen, drawn to light, runs from the large | fit 0.960 plausible 0.784 reads 0.904 total 0.896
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(32802), girth: Fx::from_raw(24708) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36427), girth: Fx::from_raw(22959) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30435), girth: Fx::from_raw(26377) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(30484), mass: Fx::from_raw(33183), pitch: Fx::from_raw(0), speed: Fx::from_raw(45668), reaction: Fx::from_raw(35527), aggression: Fx::from_raw(16062), tempo: Fx::from_raw(41815), guard: Fx::from_raw(15718) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62922, plausible: 51376, reads: 59251, total: 58750,
        description: "large, sees in the dark, sees only what moves, feels the floor, six-legged, a frill behind the head, long tail, talons, eats the fallen, drawn to light, runs from the large",
    },
    // Underfall | large/browse/charge | large, short-sighted, feels the floor, follows scent, six-legged, long-legged, a sail on its back, long tail, hooves, guards a den | fit 0.809 plausible 0.925 reads 0.962 total 0.892
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27133), girth: Fx::from_raw(33439) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41543), girth: Fx::from_raw(17891) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27123), girth: Fx::from_raw(37136) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(38715), mass: Fx::from_raw(43776), pitch: Fx::from_raw(1020), speed: Fx::from_raw(46951), reaction: Fx::from_raw(24548), aggression: Fx::from_raw(27878), tempo: Fx::from_raw(21263), guard: Fx::from_raw(24990) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Poor, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(917504), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 53027, plausible: 60618, reads: 63060, total: 58436,
        description: "large, short-sighted, feels the floor, follows scent, six-legged, long-legged, a sail on its back, long tail, hooves, guards a den",
    },
    // Underfall | medium/hunt/charge | medium, sees in the dark, four-legged, long-legged, a sail on its back, a frill behind the head, long tail, armoured, drawn to light | fit 0.803 plausible 0.954 reads 0.942 total 0.890
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50387), girth: Fx::from_raw(9672) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45976), girth: Fx::from_raw(4313) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(23815), mass: Fx::from_raw(34271), pitch: Fx::from_raw(1029), speed: Fx::from_raw(20167), reaction: Fx::from_raw(26248), aggression: Fx::from_raw(42746), tempo: Fx::from_raw(40329), guard: Fx::from_raw(2099) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52654, plausible: 62553, reads: 61749, total: 58312,
        description: "medium, sees in the dark, four-legged, long-legged, a sail on its back, a frill behind the head, long tail, armoured, drawn to light",
    },
    // Underfall | small/browse/charge | small, sharp-eyed, feels the floor, hears you move, four-legged, head high on a long neck, a sail on its back, long tail, hooves, guards a den | fit 0.841 plausible 0.933 reads 0.885 total 0.879
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26113), girth: Fx::from_raw(37233) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25675), girth: Fx::from_raw(35734) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(9421), mass: Fx::from_raw(39377), pitch: Fx::from_raw(8747), speed: Fx::from_raw(47200), reaction: Fx::from_raw(30536), aggression: Fx::from_raw(27321), tempo: Fx::from_raw(31962), guard: Fx::from_raw(14931) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(851968), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55111, plausible: 61146, reads: 57981, total: 57624,
        description: "small, sharp-eyed, feels the floor, hears you move, four-legged, head high on a long neck, a sail on its back, long tail, hooves, guards a den",
    },
    // Underfall | large/hunt/armour | large, sees in the dark, follows scent, four-legged, hunched, rear high, a frill behind the head, long tail, armoured, guards a den | fit 0.805 plausible 0.963 reads 0.880 total 0.871
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18673), girth: Fx::from_raw(33636) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25256), girth: Fx::from_raw(32005) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29424), mass: Fx::from_raw(37405), pitch: Fx::from_raw(25301), speed: Fx::from_raw(31699), reaction: Fx::from_raw(25728), aggression: Fx::from_raw(51046), tempo: Fx::from_raw(44934), guard: Fx::from_raw(34999) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(458752), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52745, plausible: 63114, reads: 57664, total: 57058,
        description: "large, sees in the dark, follows scent, four-legged, hunched, rear high, a frill behind the head, long tail, armoured, guards a den",
    },
    // Underfall | medium/hunt/armour | medium, sees in the dark, broad, long tail, rolls into a ball, armoured | fit 0.804 plausible 0.938 reads 0.874 total 0.862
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(17616), girth: Fx::from_raw(30487) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(19517), girth: Fx::from_raw(27979) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(22988), mass: Fx::from_raw(41922), pitch: Fx::from_raw(447), speed: Fx::from_raw(32796), reaction: Fx::from_raw(35652), aggression: Fx::from_raw(17161), tempo: Fx::from_raw(42798), guard: Fx::from_raw(41159) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52690, plausible: 61472, reads: 57307, total: 56501,
        description: "medium, sees in the dark, broad, long tail, rolls into a ball, armoured",
    },
    // Underfall | huge/hunt/ranged | huge, sees in the dark, follows scent, six-legged, long-legged, a sail on its back, a frill behind the head, spits | fit 0.785 plausible 0.950 reads 0.949 total 0.884
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44444), girth: Fx::from_raw(10490) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49735), girth: Fx::from_raw(6116) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47573), girth: Fx::from_raw(5771) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(41817), mass: Fx::from_raw(36198), pitch: Fx::from_raw(6194), speed: Fx::from_raw(19151), reaction: Fx::from_raw(31500), aggression: Fx::from_raw(42081), tempo: Fx::from_raw(31056), guard: Fx::from_raw(22548) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 51472, plausible: 62254, reads: 62199, total: 57921,
        description: "huge, sees in the dark, follows scent, six-legged, long-legged, a sail on its back, a frill behind the head, spits",
    },
    // Underfall | medium/browse/ranged | medium, sharp-eyed, feels the floor, hears you move, six-legged, head high on a long neck, stinging tail, talons, spits, drawn to light, runs from the large | fit 0.834 plausible 0.848 reads 0.920 total 0.867
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(32268), girth: Fx::from_raw(29879) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33919), girth: Fx::from_raw(26601) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29152), girth: Fx::from_raw(26702) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Sting, hide: Hide::Feathers, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(25694), mass: Fx::from_raw(32441), pitch: Fx::from_raw(180), speed: Fx::from_raw(45195), reaction: Fx::from_raw(31635), aggression: Fx::from_raw(16764), tempo: Fx::from_raw(42570), guard: Fx::from_raw(6430) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 54658, plausible: 55549, reads: 60269, total: 56844,
        description: "medium, sharp-eyed, feels the floor, hears you move, six-legged, head high on a long neck, stinging tail, talons, spits, drawn to light, runs from the large",
    },
    // Underfall | tiny/hunt/ranged | tiny, sharp-eyed, hears you move, follows scent, two-legged, head high on a long neck, a frill behind the head, flies, spits | fit 0.761 plausible 0.946 reads 0.869 total 0.845
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Claw, length: Fx::from_raw(57132), girth: Fx::from_raw(13652) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13851), girth: Fx::from_raw(26304) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(694), mass: Fx::from_raw(22647), pitch: Fx::from_raw(30112), speed: Fx::from_raw(30142), reaction: Fx::from_raw(44040), aggression: Fx::from_raw(30550), tempo: Fx::from_raw(45581), guard: Fx::from_raw(19016) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 49898, plausible: 61977, reads: 56943, total: 55383,
        description: "tiny, sharp-eyed, hears you move, follows scent, two-legged, head high on a long neck, a frill behind the head, flies, spits",
    },
    // Underfall | large/browse/flees | large, sees in the dark, six-legged, head high on a long neck, a frill behind the head, talons, guards a den, runs from the large | fit 0.843 plausible 0.938 reads 0.838 total 0.865
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37687), girth: Fx::from_raw(20809) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35816), girth: Fx::from_raw(27355) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(34277), girth: Fx::from_raw(23648) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(35582), mass: Fx::from_raw(31120), pitch: Fx::from_raw(0), speed: Fx::from_raw(30167), reaction: Fx::from_raw(29008), aggression: Fx::from_raw(14537), tempo: Fx::from_raw(46654), guard: Fx::from_raw(1207) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(524288), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55231, plausible: 61460, reads: 54948, total: 56689,
        description: "large, sees in the dark, six-legged, head high on a long neck, a frill behind the head, talons, guards a den, runs from the large",
    },
    // Underfall | medium/hunt/swarm | medium, a swarm of 79, sharp-eyed, sees only what moves, follows scent, broad, long tail, rolls into a ball, armoured | fit 0.720 plausible 0.872 reads 0.909 total 0.824
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39715), girth: Fx::from_raw(13031) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50702), girth: Fx::from_raw(7259) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(10056), girth: Fx::from_raw(32765) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(17592), mass: Fx::from_raw(39896), pitch: Fx::from_raw(642), speed: Fx::from_raw(22442), reaction: Fx::from_raw(33127), aggression: Fx::from_raw(17375), tempo: Fx::from_raw(34195), guard: Fx::from_raw(13575) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 79, spread: Fx::from_raw(262144) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 47178, plausible: 57137, reads: 59564, total: 54002,
        description: "medium, a swarm of 79, sharp-eyed, sees only what moves, follows scent, broad, long tail, rolls into a ball, armoured",
    },
    // Underfall | huge/browse/ambush | huge, sharp-eyed, hears you move, follows scent, six-legged, long-legged, head high on a long neck, hunched, rear high, lies in wait | fit 0.810 plausible 0.857 reads 0.798 total 0.818
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35261), girth: Fx::from_raw(19220) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40465), girth: Fx::from_raw(13745) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26241), girth: Fx::from_raw(30594) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(41125), mass: Fx::from_raw(34404), pitch: Fx::from_raw(21844), speed: Fx::from_raw(43347), reaction: Fx::from_raw(30809), aggression: Fx::from_raw(16882), tempo: Fx::from_raw(44594), guard: Fx::from_raw(20622) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 53095, plausible: 56138, reads: 52304, total: 53578,
        description: "huge, sharp-eyed, hears you move, follows scent, six-legged, long-legged, head high on a long neck, hunched, rear high, lies in wait",
    },
    // Underfall | huge/browse/ranged | huge, sees in the dark, two-legged, head high on a long neck, long tail, talons, spits | fit 0.831 plausible 0.755 reads 0.845 total 0.817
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
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(30779), girth: Fx::from_raw(34686) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(41128), mass: Fx::from_raw(28250), pitch: Fx::from_raw(825), speed: Fx::from_raw(48662), reaction: Fx::from_raw(33170), aggression: Fx::from_raw(15232), tempo: Fx::from_raw(43619), guard: Fx::from_raw(12017) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 54458, plausible: 49459, reads: 55368, total: 53526,
        description: "huge, sees in the dark, two-legged, head high on a long neck, long tail, talons, spits",
    },
    // Underfall | large/hunt/ranged | large, sees in the dark, follows scent, two-legged, long-legged, a sail on its back, talons, spits, lies in wait | fit 0.795 plausible 0.722 reads 0.956 total 0.833
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(49531), girth: Fx::from_raw(5324) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(37069), mass: Fx::from_raw(40496), pitch: Fx::from_raw(793), speed: Fx::from_raw(19071), reaction: Fx::from_raw(25633), aggression: Fx::from_raw(34277), tempo: Fx::from_raw(32943), guard: Fx::from_raw(18220) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 52089, plausible: 47298, reads: 62652, total: 54588,
        description: "large, sees in the dark, follows scent, two-legged, long-legged, a sail on its back, talons, spits, lies in wait",
    },
    // Underfall | large/graze/ranged | large, sharp-eyed, feels the floor, six-legged, long tail, hooves, spits, shuns light | fit 0.689 plausible 0.950 reads 0.903 total 0.829
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23546), girth: Fx::from_raw(37598) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16442), girth: Fx::from_raw(37864) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24695), girth: Fx::from_raw(36705) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32013), mass: Fx::from_raw(46107), pitch: Fx::from_raw(1576), speed: Fx::from_raw(29649), reaction: Fx::from_raw(20899), aggression: Fx::from_raw(27407), tempo: Fx::from_raw(22139), guard: Fx::from_raw(29106) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 45159, plausible: 62248, reads: 59199, total: 54345,
        description: "large, sharp-eyed, feels the floor, six-legged, long tail, hooves, spits, shuns light",
    },
    // Underfall | small/browse/swarm | small, a swarm of 121, sharp-eyed, feels the floor, hears you move, six-legged, long-legged, head high on a long neck, a frill behind the head, stinging tail, armoured, spits, lies in wait | fit 0.840 plausible 0.624 reads 0.922 total 0.815
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44959), girth: Fx::from_raw(13620) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45556), girth: Fx::from_raw(9876) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48634), girth: Fx::from_raw(5581) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Sting, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(11629), mass: Fx::from_raw(37257), pitch: Fx::from_raw(216), speed: Fx::from_raw(20272), reaction: Fx::from_raw(29795), aggression: Fx::from_raw(21636), tempo: Fx::from_raw(38069), guard: Fx::from_raw(16404) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 121, spread: Fx::from_raw(262144) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 55066, plausible: 40907, reads: 60438, total: 53406,
        description: "small, a swarm of 121, sharp-eyed, feels the floor, hears you move, six-legged, long-legged, head high on a long neck, a frill behind the head, stinging tail, armoured, spits, lies in wait",
    },
    // Great Wood | large/graze/flees | large, sharp-eyed, follows scent, four-legged, long tail, hooves, runs from the large | fit 0.908 plausible 0.979 reads 0.911 total 0.927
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24006), girth: Fx::from_raw(38968) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23776), girth: Fx::from_raw(38534) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33240), mass: Fx::from_raw(45768), pitch: Fx::from_raw(671), speed: Fx::from_raw(44775), reaction: Fx::from_raw(20277), aggression: Fx::from_raw(28461), tempo: Fx::from_raw(21109), guard: Fx::from_raw(25430) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59504, plausible: 64176, reads: 59693, total: 60738,
        description: "large, sharp-eyed, follows scent, four-legged, long tail, hooves, runs from the large",
    },
    // Great Wood | huge/graze/armour | huge, sharp-eyed, sees only what moves, feels the floor, follows scent, 3 legged segments, broad, hooves, rolls into a ball, armoured | fit 0.897 plausible 0.822 reads 0.867 total 0.868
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(17616), girth: Fx::from_raw(38357) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(41021), mass: Fx::from_raw(45410), pitch: Fx::from_raw(3058), speed: Fx::from_raw(22698), reaction: Fx::from_raw(28015), aggression: Fx::from_raw(15461), tempo: Fx::from_raw(19368), guard: Fx::from_raw(17003) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 58813, plausible: 53839, reads: 56841, total: 56879,
        description: "huge, sharp-eyed, sees only what moves, feels the floor, follows scent, 3 legged segments, broad, hooves, rolls into a ball, armoured",
    },
    // Great Wood | small/hunt/ranged | small, sharp-eyed, follows scent, long tail, limbless, spits | fit 0.793 plausible 0.986 reads 0.928 total 0.889
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "branch-dwelling spitter that hits a body on a limb from above",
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
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9500), mass: Fx::from_raw(31581), pitch: Fx::from_raw(192), speed: Fx::from_raw(43623), reaction: Fx::from_raw(38014), aggression: Fx::from_raw(53400), tempo: Fx::from_raw(47994), guard: Fx::from_raw(2423) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 52001, plausible: 64631, reads: 60801, total: 58238,
        description: "small, sharp-eyed, follows scent, long tail, limbless, spits",
    },
    // Great Wood | small/scavenge/swarm | small, a swarm of 115, sharp-eyed, 4 legged segments, long-legged, eats the fallen | fit 0.713 plausible 0.979 reads 0.832 total 0.821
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47703), girth: Fx::from_raw(9131) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(8495), mass: Fx::from_raw(41304), pitch: Fx::from_raw(2089), speed: Fx::from_raw(22631), reaction: Fx::from_raw(27869), aggression: Fx::from_raw(43819), tempo: Fx::from_raw(29139), guard: Fx::from_raw(14949) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 115, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 46734, plausible: 64130, reads: 54553, total: 53819,
        description: "small, a swarm of 115, sharp-eyed, 4 legged segments, long-legged, eats the fallen",
    },
    // Great Wood | large/hunt/ambush | large, sharp-eyed, follows scent, eight-legged, long-legged, a frill behind the head, talons, lies in wait | fit 0.774 plausible 0.989 reads 0.938 total 0.885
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(47427), girth: Fx::from_raw(6231) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48140), girth: Fx::from_raw(4433) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46853), girth: Fx::from_raw(5746) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48304), girth: Fx::from_raw(3784) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(36499), mass: Fx::from_raw(36076), pitch: Fx::from_raw(55), speed: Fx::from_raw(19671), reaction: Fx::from_raw(36458), aggression: Fx::from_raw(34353), tempo: Fx::from_raw(25296), guard: Fx::from_raw(17823) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 50735, plausible: 64825, reads: 61468, total: 58014,
        description: "large, sharp-eyed, follows scent, eight-legged, long-legged, a frill behind the head, talons, lies in wait",
    },
    // Great Wood | medium/graze/charge | medium, sharp-eyed, feels the floor, hears you move, follows scent, four-legged, long-legged, a sail on its back | fit 0.975 plausible 0.959 reads 0.869 total 0.934
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(47877), girth: Fx::from_raw(10108) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46982), girth: Fx::from_raw(4337) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(27292), mass: Fx::from_raw(38831), pitch: Fx::from_raw(3566), speed: Fx::from_raw(20025), reaction: Fx::from_raw(26015), aggression: Fx::from_raw(21639), tempo: Fx::from_raw(30476), guard: Fx::from_raw(14745) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 63883, plausible: 62818, reads: 56972, total: 61197,
        description: "medium, sharp-eyed, feels the floor, hears you move, follows scent, four-legged, long-legged, a sail on its back",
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
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59253, plausible: 64019, reads: 62862, total: 61707,
        description: "small, sharp-eyed, hears you move, a frill behind the head, limbless, guards a den",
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
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62507, plausible: 63639, reads: 54074, total: 59838,
        description: "medium, sharp-eyed, hears you move, follows scent, low and flat, rolls into a ball, armoured",
    },
    // Great Wood | small/graze/flees | small, sharp-eyed, feels the floor, six-legged, long-legged, a sail on its back, long tail, talons, bolts with its herd | fit 0.912 plausible 0.961 reads 0.865 total 0.908
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45211), girth: Fx::from_raw(1398) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(49404), girth: Fx::from_raw(5122) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43978), girth: Fx::from_raw(10140) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(11743), mass: Fx::from_raw(36684), pitch: Fx::from_raw(1667), speed: Fx::from_raw(19719), reaction: Fx::from_raw(26853), aggression: Fx::from_raw(15940), tempo: Fx::from_raw(32430), guard: Fx::from_raw(1630) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59754, plausible: 63012, reads: 56681, total: 59492,
        description: "small, sharp-eyed, feels the floor, six-legged, long-legged, a sail on its back, long tail, talons, bolts with its herd",
    },
    // Great Wood | large/graze/charge | large, sharp-eyed, hears you move, follows scent, 2 legged segments, long-legged, talons | fit 0.950 plausible 0.958 reads 0.819 total 0.906
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(47803), girth: Fx::from_raw(2001) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32459), mass: Fx::from_raw(37048), pitch: Fx::from_raw(1159), speed: Fx::from_raw(23691), reaction: Fx::from_raw(30316), aggression: Fx::from_raw(17082), tempo: Fx::from_raw(50861), guard: Fx::from_raw(39288) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62269, plausible: 62797, reads: 53643, total: 59381,
        description: "large, sharp-eyed, hears you move, follows scent, 2 legged segments, long-legged, talons",
    },
    // Great Wood | medium/graze/ambush | medium, sharp-eyed, hears you move, four-legged, a frill behind the head, flies, lies in wait, guards a den | fit 0.911 plausible 0.898 reads 0.888 total 0.900
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(48119), girth: Fx::from_raw(20230) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34942), girth: Fx::from_raw(21249) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35601), girth: Fx::from_raw(24992) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(22346), mass: Fx::from_raw(29211), pitch: Fx::from_raw(814), speed: Fx::from_raw(38790), reaction: Fx::from_raw(27231), aggression: Fx::from_raw(16571), tempo: Fx::from_raw(49020), guard: Fx::from_raw(3197) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(983040), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59675, plausible: 58867, reads: 58181, total: 58950,
        description: "medium, sharp-eyed, hears you move, four-legged, a frill behind the head, flies, lies in wait, guards a den",
    },
    // Great Wood | small/hunt/ambush | small, sharp-eyed, feels the floor, six-legged, long-legged, a frill behind the head, burrows, lies in wait | fit 0.794 plausible 0.967 reads 0.949 total 0.892
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48446), girth: Fx::from_raw(12247) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50601), girth: Fx::from_raw(4320) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45499), girth: Fx::from_raw(7889) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(7800), mass: Fx::from_raw(37879), pitch: Fx::from_raw(1824), speed: Fx::from_raw(21918), reaction: Fx::from_raw(31690), aggression: Fx::from_raw(38296), tempo: Fx::from_raw(32546), guard: Fx::from_raw(9202) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52037, plausible: 63388, reads: 62186, total: 58426,
        description: "small, sharp-eyed, feels the floor, six-legged, long-legged, a frill behind the head, burrows, lies in wait",
    },
    // Great Wood | small/browse/charge | small, sharp-eyed, feels the floor, hears you move, four-legged, head high on a long neck, a sail on its back, long tail, hooves, guards a den | fit 0.867 plausible 0.933 reads 0.885 total 0.890
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26113), girth: Fx::from_raw(37233) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25675), girth: Fx::from_raw(35734) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(9421), mass: Fx::from_raw(39377), pitch: Fx::from_raw(8747), speed: Fx::from_raw(47200), reaction: Fx::from_raw(30536), aggression: Fx::from_raw(27321), tempo: Fx::from_raw(31962), guard: Fx::from_raw(14931) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(851968), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56817, plausible: 61146, reads: 57981, total: 58306,
        description: "small, sharp-eyed, feels the floor, hears you move, four-legged, head high on a long neck, a sail on its back, long tail, hooves, guards a den",
    },
    // Great Wood | medium/graze/flees | medium, sharp-eyed, feels the floor, hears you move, four-legged, a frill behind the head, long tail, drawn to light, runs from the large | fit 0.953 plausible 0.892 reads 0.806 total 0.886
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
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(27302), girth: Fx::from_raw(22321) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30228), girth: Fx::from_raw(24175) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(25844), mass: Fx::from_raw(30406), pitch: Fx::from_raw(818), speed: Fx::from_raw(48282), reaction: Fx::from_raw(35868), aggression: Fx::from_raw(22226), tempo: Fx::from_raw(44994), guard: Fx::from_raw(6505) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62452, plausible: 58437, reads: 52826, total: 58079,
        description: "medium, sharp-eyed, feels the floor, hears you move, four-legged, a frill behind the head, long tail, drawn to light, runs from the large",
    },
    // Great Wood | medium/browse/charge | medium, sharp-eyed, sees only what moves, hears you move, follows scent, four-legged, long-legged, head high on a long neck, a frill behind the head, hooves | fit 0.842 plausible 0.897 reads 0.924 total 0.885
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42907), girth: Fx::from_raw(17790) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(28385), girth: Fx::from_raw(37494) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(24195), mass: Fx::from_raw(41797), pitch: Fx::from_raw(2785), speed: Fx::from_raw(34241), reaction: Fx::from_raw(19939), aggression: Fx::from_raw(20505), tempo: Fx::from_raw(23024), guard: Fx::from_raw(15419) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55186, plausible: 58796, reads: 60584, total: 57977,
        description: "medium, sharp-eyed, sees only what moves, hears you move, follows scent, four-legged, long-legged, head high on a long neck, a frill behind the head, hooves",
    },
    // Great Wood | large/browse/flees | large, sharp-eyed, follows scent, four-legged, head high on a long neck, blade tail, runs from the large | fit 0.834 plausible 0.944 reads 0.882 total 0.878
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(30171), girth: Fx::from_raw(29686) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26512), girth: Fx::from_raw(36832) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(31548), mass: Fx::from_raw(37584), pitch: Fx::from_raw(135), speed: Fx::from_raw(52223), reaction: Fx::from_raw(33890), aggression: Fx::from_raw(27965), tempo: Fx::from_raw(43716), guard: Fx::from_raw(19971) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 54662, plausible: 61859, reads: 57805, total: 57561,
        description: "large, sharp-eyed, follows scent, four-legged, head high on a long neck, blade tail, runs from the large",
    },
    // Great Wood | medium/hunt/armour | medium, sharp-eyed, hears you move, 5 legged segments, rolls into a ball, armoured | fit 0.797 plausible 0.922 reads 0.937 total 0.877
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33449), girth: Fx::from_raw(18377) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(16546), mass: Fx::from_raw(37988), pitch: Fx::from_raw(471), speed: Fx::from_raw(20796), reaction: Fx::from_raw(27928), aggression: Fx::from_raw(26359), tempo: Fx::from_raw(26965), guard: Fx::from_raw(10812) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52247, plausible: 60392, reads: 61399, total: 57486,
        description: "medium, sharp-eyed, hears you move, 5 legged segments, rolls into a ball, armoured",
    },
    // Great Wood | tiny/hunt/charge | tiny, sharp-eyed, hears you move, four-legged, long-legged, a frill behind the head, long tail, talons, burrows, guards a den | fit 0.795 plausible 0.969 reads 0.891 total 0.872
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(50434), girth: Fx::from_raw(7048) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51434), girth: Fx::from_raw(7784) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(3424), mass: Fx::from_raw(36831), pitch: Fx::from_raw(867), speed: Fx::from_raw(19543), reaction: Fx::from_raw(26300), aggression: Fx::from_raw(30812), tempo: Fx::from_raw(34157), guard: Fx::from_raw(10143) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(524288), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52109, plausible: 63499, reads: 58399, total: 57158,
        description: "tiny, sharp-eyed, hears you move, four-legged, long-legged, a frill behind the head, long tail, talons, burrows, guards a den",
    },
    // Great Wood | medium/hunt/flees | medium, sharp-eyed, follows scent, four-legged, long-legged, long tail, armoured, runs from the large | fit 0.791 plausible 0.927 reads 0.938 total 0.877
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43123), girth: Fx::from_raw(14606) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37721), girth: Fx::from_raw(9005) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(24848), mass: Fx::from_raw(37376), pitch: Fx::from_raw(415), speed: Fx::from_raw(20720), reaction: Fx::from_raw(27912), aggression: Fx::from_raw(27838), tempo: Fx::from_raw(45471), guard: Fx::from_raw(12394) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51850, plausible: 60756, reads: 61505, total: 57455,
        description: "medium, sharp-eyed, follows scent, four-legged, long-legged, long tail, armoured, runs from the large",
    },
    // Great Wood | tiny/hunt/ranged | tiny, sharp-eyed, hears you move, follows scent, two-legged, head high on a long neck, a frill behind the head, flies, spits | fit 0.815 plausible 0.946 reads 0.869 total 0.866
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Claw, length: Fx::from_raw(57132), girth: Fx::from_raw(13652) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13851), girth: Fx::from_raw(26304) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(694), mass: Fx::from_raw(22647), pitch: Fx::from_raw(30112), speed: Fx::from_raw(30142), reaction: Fx::from_raw(44040), aggression: Fx::from_raw(30550), tempo: Fx::from_raw(45581), guard: Fx::from_raw(19016) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 53389, plausible: 61977, reads: 56943, total: 56779,
        description: "tiny, sharp-eyed, hears you move, follows scent, two-legged, head high on a long neck, a frill behind the head, flies, spits",
    },
    // Great Wood | medium/browse/ranged | medium, sharp-eyed, feels the floor, six-legged, head high on a long neck, a frill behind the head, long tail, talons, spits, drawn to light, runs from the large | fit 0.842 plausible 0.901 reads 0.922 total 0.885
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(30376), girth: Fx::from_raw(27169) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34590), girth: Fx::from_raw(22287) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(27806), girth: Fx::from_raw(24002) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(26047), mass: Fx::from_raw(34178), pitch: Fx::from_raw(425), speed: Fx::from_raw(43941), reaction: Fx::from_raw(33007), aggression: Fx::from_raw(16588), tempo: Fx::from_raw(46090), guard: Fx::from_raw(8444) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 55190, plausible: 59051, reads: 60438, total: 57992,
        description: "medium, sharp-eyed, feels the floor, six-legged, head high on a long neck, a frill behind the head, long tail, talons, spits, drawn to light, runs from the large",
    },
    // Great Wood | small/hunt/charge | small, sharp-eyed, follows scent, four-legged, long-legged, head high on a long neck, flies, glows | fit 0.795 plausible 0.855 reads 0.940 total 0.861
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(57612), girth: Fx::from_raw(14395) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44533), girth: Fx::from_raw(9376) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37125), girth: Fx::from_raw(18819) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9460), mass: Fx::from_raw(32067), pitch: Fx::from_raw(1099), speed: Fx::from_raw(30717), reaction: Fx::from_raw(36746), aggression: Fx::from_raw(33803), tempo: Fx::from_raw(29240), guard: Fx::from_raw(15803) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(14282), spit: false, magic: Magic::None },
            },
        fit: 52107, plausible: 56041, reads: 61603, total: 56414,
        description: "small, sharp-eyed, follows scent, four-legged, long-legged, head high on a long neck, flies, glows",
    },
    // Great Wood | huge/graze/charge | huge, sharp-eyed, feels the floor, two-legged, a frill behind the head, long tail, talons, flies | fit 0.905 plausible 0.743 reads 0.891 total 0.860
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
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(58548), girth: Fx::from_raw(16557) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(23508), girth: Fx::from_raw(30551) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(39944), mass: Fx::from_raw(30650), pitch: Fx::from_raw(394), speed: Fx::from_raw(44371), reaction: Fx::from_raw(36673), aggression: Fx::from_raw(16959), tempo: Fx::from_raw(44608), guard: Fx::from_raw(15486) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59316, plausible: 48668, reads: 58412, total: 56337,
        description: "huge, sharp-eyed, feels the floor, two-legged, a frill behind the head, long tail, talons, flies",
    },
    // Great Wood | medium/browse/flees | medium, sharp-eyed, feels the floor, hears you move, follows scent, eight-legged, long-legged, head high on a long neck, burrows, drawn to light, runs from the large | fit 0.865 plausible 0.662 reads 0.944 total 0.842
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42115), girth: Fx::from_raw(16350) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40351), girth: Fx::from_raw(18122) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43870), girth: Fx::from_raw(14681) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39061), girth: Fx::from_raw(16720) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(22246), mass: Fx::from_raw(34220), pitch: Fx::from_raw(448), speed: Fx::from_raw(24225), reaction: Fx::from_raw(33770), aggression: Fx::from_raw(19590), tempo: Fx::from_raw(29692), guard: Fx::from_raw(8685) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56662, plausible: 43360, reads: 61895, total: 55168,
        description: "medium, sharp-eyed, feels the floor, hears you move, follows scent, eight-legged, long-legged, head high on a long neck, burrows, drawn to light, runs from the large",
    },
    // Great Wood | small/scavenge/charge | small, sharp-eyed, follows scent, four-legged, long-legged, head high on a long neck, a frill behind the head, eats the fallen | fit 0.747 plausible 0.979 reads 0.893 total 0.856
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46445), girth: Fx::from_raw(5456) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49299), girth: Fx::from_raw(11953) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(10405), mass: Fx::from_raw(38123), pitch: Fx::from_raw(1183), speed: Fx::from_raw(18922), reaction: Fx::from_raw(24428), aggression: Fx::from_raw(30314), tempo: Fx::from_raw(35254), guard: Fx::from_raw(10219) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48954, plausible: 64189, reads: 58512, total: 56108,
        description: "small, sharp-eyed, follows scent, four-legged, long-legged, head high on a long neck, a frill behind the head, eats the fallen",
    },
    // Great Wood | large/hunt/armour | large, sees in the dark, follows scent, four-legged, hunched, rear high, a frill behind the head, long tail, armoured, guards a den | fit 0.734 plausible 0.963 reads 0.880 total 0.842
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18673), girth: Fx::from_raw(33636) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25256), girth: Fx::from_raw(32005) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29424), mass: Fx::from_raw(37405), pitch: Fx::from_raw(25301), speed: Fx::from_raw(31699), reaction: Fx::from_raw(25728), aggression: Fx::from_raw(51046), tempo: Fx::from_raw(44934), guard: Fx::from_raw(34999) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(458752), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48073, plausible: 63114, reads: 57664, total: 55190,
        description: "large, sees in the dark, follows scent, four-legged, hunched, rear high, a frill behind the head, long tail, armoured, guards a den",
    },
    // Great Wood | medium/hunt/ranged | medium, sharp-eyed, follows scent, two-legged, long-legged, burrows, spits, lies in wait | fit 0.780 plausible 0.711 reads 0.955 total 0.824
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44896), girth: Fx::from_raw(7201) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29198), mass: Fx::from_raw(37320), pitch: Fx::from_raw(0), speed: Fx::from_raw(19694), reaction: Fx::from_raw(26021), aggression: Fx::from_raw(21046), tempo: Fx::from_raw(44539), guard: Fx::from_raw(26192) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 51095, plausible: 46600, reads: 62564, total: 53985,
        description: "medium, sharp-eyed, follows scent, two-legged, long-legged, burrows, spits, lies in wait",
    },
    // Great Wood | medium/hunt/ambush | medium, sharp-eyed, feels the floor, two-legged, head high on a long neck, lies in wait | fit 0.797 plausible 0.916 reads 0.750 total 0.810
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32728), girth: Fx::from_raw(14759) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(16111), mass: Fx::from_raw(26705), pitch: Fx::from_raw(15800), speed: Fx::from_raw(32780), reaction: Fx::from_raw(31661), aggression: Fx::from_raw(41432), tempo: Fx::from_raw(48507), guard: Fx::from_raw(2655) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52262, plausible: 60013, reads: 49153, total: 53111,
        description: "medium, sharp-eyed, feels the floor, two-legged, head high on a long neck, lies in wait",
    },
    // Great Wood | huge/hunt/charge | huge, sharp-eyed, feels the floor, two-legged, long-legged, a frill behind the head, long tail, armoured, drawn to light | fit 0.764 plausible 0.715 reads 0.948 total 0.816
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
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44475), girth: Fx::from_raw(15387) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(40507), mass: Fx::from_raw(38144), pitch: Fx::from_raw(1871), speed: Fx::from_raw(19879), reaction: Fx::from_raw(25375), aggression: Fx::from_raw(40906), tempo: Fx::from_raw(33141), guard: Fx::from_raw(7878) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 50094, plausible: 46857, reads: 62127, total: 53496,
        description: "huge, sharp-eyed, feels the floor, two-legged, long-legged, a frill behind the head, long tail, armoured, drawn to light",
    },
    // Great Wood | medium/scavenge/armour | medium, sharp-eyed, hears you move, two-legged, hunched, rear high, a sail on its back, long tail, armoured, stone magic, eats the fallen, drawn to light | fit 0.673 plausible 0.706 reads 0.947 total 0.777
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
                    Some(LimbPair { role: Role::Strike, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18155), girth: Fx::from_raw(37776) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24086), girth: Fx::from_raw(30426) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(27686), mass: Fx::from_raw(38583), pitch: Fx::from_raw(28410), speed: Fx::from_raw(32843), reaction: Fx::from_raw(26504), aggression: Fx::from_raw(46655), tempo: Fx::from_raw(45957), guard: Fx::from_raw(40464) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone },
            },
        fit: 44091, plausible: 46243, reads: 62040, total: 50911,
        description: "medium, sharp-eyed, hears you move, two-legged, hunched, rear high, a sail on its back, long tail, armoured, stone magic, eats the fallen, drawn to light",
    },
    // Great Wood | large/scavenge/armour | large, sharp-eyed, six-legged, head high on a long neck, long tail, talons, armoured, dark magic, guards a den, eats the fallen, drawn to light | fit 0.639 plausible 0.822 reads 0.840 total 0.755
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(26929), girth: Fx::from_raw(31950) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(19726), girth: Fx::from_raw(23787) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(23247), girth: Fx::from_raw(33231) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(37413), mass: Fx::from_raw(29684), pitch: Fx::from_raw(2051), speed: Fx::from_raw(38308), reaction: Fx::from_raw(40594), aggression: Fx::from_raw(31355), tempo: Fx::from_raw(47716), guard: Fx::from_raw(35932) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(983040), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Dark },
            },
        fit: 41867, plausible: 53903, reads: 55023, total: 49480,
        description: "large, sharp-eyed, six-legged, head high on a long neck, long tail, talons, armoured, dark magic, guards a den, eats the fallen, drawn to light",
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
