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
    // Underfall | tiny/scavenge/swarm | tiny, a swarm of 139, sees in the dark, 3 legged segments, long-legged, eats the fallen, drawn to light, bolts with its herd | fit 0.939 plausible 0.792 reads 0.836 total 0.866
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50165), girth: Fx::from_raw(9122) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(2845), mass: Fx::from_raw(43079), pitch: Fx::from_raw(1216), speed: Fx::from_raw(23695), reaction: Fx::from_raw(26623), aggression: Fx::from_raw(28018), tempo: Fx::from_raw(26164), guard: Fx::from_raw(15552) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 139, spread: Fx::from_raw(589824) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61561, plausible: 51902, reads: 54769, total: 56769,
        description: "tiny, a swarm of 139, sees in the dark, 3 legged segments, long-legged, eats the fallen, drawn to light, bolts with its herd",
    },
    // Underfall | small/scavenge/flees | small, sees in the dark, feels the floor, six-legged, long-necked, hooves, armoured, eats the fallen, drawn to light, runs from the large | fit 0.961 plausible 0.707 reads 0.942 total 0.891
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Flees },
        want: "blind floor scavenger that works by touch and water",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24927), girth: Fx::from_raw(33237) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13902), girth: Fx::from_raw(36649) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24858), girth: Fx::from_raw(33607) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(12191), mass: Fx::from_raw(38931), pitch: Fx::from_raw(821), speed: Fx::from_raw(31232), reaction: Fx::from_raw(38298), aggression: Fx::from_raw(26965), tempo: Fx::from_raw(33202), guard: Fx::from_raw(7905) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62955, plausible: 46307, reads: 61749, total: 58370,
        description: "small, sees in the dark, feels the floor, six-legged, long-necked, hooves, armoured, eats the fallen, drawn to light, runs from the large",
    },
    // Underfall | small/hunt/ambush | small, sharp-eyed, follows scent, eight-legged, long-legged, hooked feet, hangs by hooks from walls and roof, drops on prey | fit 0.711 plausible 0.695 reads 0.953 total 0.792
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49027), girth: Fx::from_raw(6446) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(54566), girth: Fx::from_raw(8157) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hook, length: Fx::from_raw(47051), girth: Fx::from_raw(4218) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41253), girth: Fx::from_raw(3729) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(9231), mass: Fx::from_raw(35532), pitch: Fx::from_raw(477), speed: Fx::from_raw(19439), reaction: Fx::from_raw(32392), aggression: Fx::from_raw(30217), tempo: Fx::from_raw(31281), guard: Fx::from_raw(15684) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 46605, plausible: 45521, reads: 62469, total: 51886,
        description: "small, sharp-eyed, follows scent, eight-legged, long-legged, hooked feet, hangs by hooks from walls and roof, drops on prey",
    },
    // Underfall | medium/hunt/ambush | medium, sees in the dark, 5 legged segments, low and flat, sucker feet, clings to walls and roof, rolls into a ball, glows, drops on prey, drawn to light | fit 0.781 plausible 0.578 reads 0.937 total 0.785
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "ceiling ambusher: hangs from the roof's crystals and drops",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(15499), girth: Fx::from_raw(32597) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(27784), mass: Fx::from_raw(27257), pitch: Fx::from_raw(4786), speed: Fx::from_raw(29532), reaction: Fx::from_raw(34064), aggression: Fx::from_raw(43443), tempo: Fx::from_raw(36369), guard: Fx::from_raw(5208) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(49060), spit: false, magic: Magic::None },
            },
        fit: 51189, plausible: 37902, reads: 61399, total: 51440,
        description: "medium, sees in the dark, 5 legged segments, low and flat, sucker feet, clings to walls and roof, rolls into a ball, glows, drops on prey, drawn to light",
    },
    // Underfall | large/hunt/ambush | large, sharp-eyed, follows scent, six-legged, long-legged, swims and wades, lies in wait, bolts with its herd | fit 0.715 plausible 0.905 reads 0.984 total 0.857
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "deep-pool ambusher that pulls a body off the bank",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46899), girth: Fx::from_raw(9027) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46095), girth: Fx::from_raw(8162) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Feather, length: Fx::from_raw(46027), girth: Fx::from_raw(5811) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(33080), mass: Fx::from_raw(38145), pitch: Fx::from_raw(3002), speed: Fx::from_raw(19602), reaction: Fx::from_raw(27406), aggression: Fx::from_raw(24180), tempo: Fx::from_raw(20944), guard: Fx::from_raw(7329) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 46853, plausible: 59316, reads: 64516, total: 56150,
        description: "large, sharp-eyed, follows scent, six-legged, long-legged, swims and wades, lies in wait, bolts with its herd",
    },
    // Underfall | small/filter/swarm | small, a swarm of 49, sees in the dark, four-legged, long-legged, long tail, swims and wades, spits, runs from the large | fit 0.903 plausible 0.536 reads 0.830 total 0.785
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40597), girth: Fx::from_raw(15267) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25881), girth: Fx::from_raw(30815) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(12364), mass: Fx::from_raw(29981), pitch: Fx::from_raw(2217), speed: Fx::from_raw(34913), reaction: Fx::from_raw(29745), aggression: Fx::from_raw(17322), tempo: Fx::from_raw(47156), guard: Fx::from_raw(2235) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 49, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 59170, plausible: 35095, reads: 54364, total: 51469,
        description: "small, a swarm of 49, sees in the dark, four-legged, long-legged, long tail, swims and wades, spits, runs from the large",
    },
    // Underfall | medium/scavenge/charge | medium, sees in the dark, long tail, limbless, eats the fallen, shuns light | fit 0.936 plausible 0.918 reads 0.916 total 0.925
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Raised },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(23983), mass: Fx::from_raw(34038), pitch: Fx::from_raw(3775), speed: Fx::from_raw(23765), reaction: Fx::from_raw(28621), aggression: Fx::from_raw(38111), tempo: Fx::from_raw(38085), guard: Fx::from_raw(9860) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61373, plausible: 60180, reads: 60001, total: 60594,
        description: "medium, sees in the dark, long tail, limbless, eats the fallen, shuns light",
    },
    // Underfall | large/scavenge/ranged | large, sees in the dark, four-legged, long-legged, spits, eats the fallen | fit 0.936 plausible 0.915 reads 0.899 total 0.918
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37651), girth: Fx::from_raw(19073) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41480), girth: Fx::from_raw(18703) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(37836), mass: Fx::from_raw(34258), pitch: Fx::from_raw(0), speed: Fx::from_raw(39531), reaction: Fx::from_raw(30632), aggression: Fx::from_raw(39767), tempo: Fx::from_raw(41388), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 61366, plausible: 59988, reads: 58923, total: 60166,
        description: "large, sees in the dark, four-legged, long-legged, spits, eats the fallen",
    },
    // Underfall | huge/scavenge/charge | huge, sees in the dark, 5 legged segments, eats the fallen | fit 0.933 plausible 0.930 reads 0.966 total 0.944
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31499), girth: Fx::from_raw(6220) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(41101), mass: Fx::from_raw(38504), pitch: Fx::from_raw(1155), speed: Fx::from_raw(20270), reaction: Fx::from_raw(26435), aggression: Fx::from_raw(21528), tempo: Fx::from_raw(32921), guard: Fx::from_raw(7754) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61138, plausible: 60979, reads: 63292, total: 61852,
        description: "huge, sees in the dark, 5 legged segments, eats the fallen",
    },
    // Underfall | medium/scavenge/ranged | medium, sees in the dark, hears you move, eight-legged, long tail, armoured, spits, eats the fallen, drawn to light | fit 0.961 plausible 0.801 reads 0.942 total 0.914
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31545), girth: Fx::from_raw(27782) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32971), girth: Fx::from_raw(30346) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spade, tip: Tip::Claw, length: Fx::from_raw(23222), girth: Fx::from_raw(38769) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Blade, length: Fx::from_raw(27240), girth: Fx::from_raw(33835) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(27486), mass: Fx::from_raw(35719), pitch: Fx::from_raw(30541), speed: Fx::from_raw(42477), reaction: Fx::from_raw(35271), aggression: Fx::from_raw(16989), tempo: Fx::from_raw(45038), guard: Fx::from_raw(6890) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 62961, plausible: 52495, reads: 61749, total: 59920,
        description: "medium, sees in the dark, hears you move, eight-legged, long tail, armoured, spits, eats the fallen, drawn to light",
    },
    // Underfall | huge/scavenge/armour | huge, sharp-eyed, feels the floor, follows scent, broad, rolls into a ball, armoured, eats the fallen | fit 0.865 plausible 0.887 reads 0.978 total 0.910
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Scavenge, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(21865), girth: Fx::from_raw(23476) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(11363), girth: Fx::from_raw(37875) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(40195), mass: Fx::from_raw(48060), pitch: Fx::from_raw(1687), speed: Fx::from_raw(19174), reaction: Fx::from_raw(25076), aggression: Fx::from_raw(34988), tempo: Fx::from_raw(16299), guard: Fx::from_raw(15245) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56681, plausible: 58137, reads: 64108, total: 59644,
        description: "huge, sharp-eyed, feels the floor, follows scent, broad, rolls into a ball, armoured, eats the fallen",
    },
    // Underfall | tiny/filter/charge | tiny, sees in the dark, long-necked, long tail, limbless, lives in the water, armoured, glows, drawn to light | fit 0.938 plausible 0.842 reads 0.920 total 0.908
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Filter, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(5778), mass: Fx::from_raw(35244), pitch: Fx::from_raw(5722), speed: Fx::from_raw(19709), reaction: Fx::from_raw(23904), aggression: Fx::from_raw(15433), tempo: Fx::from_raw(38122), guard: Fx::from_raw(9949) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Water, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(20218), spit: false, magic: Magic::None },
            },
        fit: 61476, plausible: 55192, reads: 60293, total: 59490,
        description: "tiny, sees in the dark, long-necked, long tail, limbless, lives in the water, armoured, glows, drawn to light",
    },
    // Underfall | small/scavenge/charge | small, sees in the dark, follows scent, six-legged, long-necked, club tail, armoured, eats the fallen | fit 0.961 plausible 0.960 reads 0.838 total 0.917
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
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(23650), girth: Fx::from_raw(29251) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14390), girth: Fx::from_raw(34678) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26795), girth: Fx::from_raw(31476) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Club, hide: Hide::Shell, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(9441), mass: Fx::from_raw(31609), pitch: Fx::from_raw(0), speed: Fx::from_raw(38499), reaction: Fx::from_raw(40119), aggression: Fx::from_raw(16069), tempo: Fx::from_raw(46124), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62965, plausible: 62917, reads: 54890, total: 60126,
        description: "small, sees in the dark, follows scent, six-legged, long-necked, club tail, armoured, eats the fallen",
    },
    // Underfall | large/filter/charge | large, sees in the dark, sees only what moves, hears you move, follows scent, four-legged, long-legged, long-necked, talons, swims and wades, armoured | fit 0.912 plausible 0.815 reads 0.960 total 0.905
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Filter, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42272), girth: Fx::from_raw(15445) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(27126), girth: Fx::from_raw(35578) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(30583), mass: Fx::from_raw(34381), pitch: Fx::from_raw(216), speed: Fx::from_raw(41186), reaction: Fx::from_raw(33582), aggression: Fx::from_raw(18097), tempo: Fx::from_raw(46374), guard: Fx::from_raw(19607) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59800, plausible: 53416, reads: 62883, total: 59283,
        description: "large, sees in the dark, sees only what moves, hears you move, follows scent, four-legged, long-legged, long-necked, talons, swims and wades, armoured",
    },
    // Underfall | large/scavenge/charge | large, sees in the dark, 2 legged segments, long-legged, talons, armoured, eats the fallen, drawn to light | fit 0.937 plausible 0.924 reads 0.932 total 0.932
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
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(48549), girth: Fx::from_raw(6762) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(35288), mass: Fx::from_raw(42215), pitch: Fx::from_raw(427), speed: Fx::from_raw(20599), reaction: Fx::from_raw(25692), aggression: Fx::from_raw(24754), tempo: Fx::from_raw(33479), guard: Fx::from_raw(15236) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61421, plausible: 60537, reads: 61065, total: 61075,
        description: "large, sees in the dark, 2 legged segments, long-legged, talons, armoured, eats the fallen, drawn to light",
    },
    // Underfall | large/browse/charge | large, sees in the dark, feels the floor, four-legged, long-necked, long tail, hooves, shuns light | fit 0.845 plausible 0.958 reads 0.921 total 0.900
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27032), girth: Fx::from_raw(37109) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26111), girth: Fx::from_raw(41165) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(36023), mass: Fx::from_raw(45277), pitch: Fx::from_raw(825), speed: Fx::from_raw(44063), reaction: Fx::from_raw(21572), aggression: Fx::from_raw(27752), tempo: Fx::from_raw(21458), guard: Fx::from_raw(26092) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55410, plausible: 62804, reads: 60338, total: 58983,
        description: "large, sees in the dark, feels the floor, four-legged, long-necked, long tail, hooves, shuns light",
    },
    // Underfall | tiny/scavenge/ranged | tiny, sees in the dark, long tail, limbless, armoured, spits, eats the fallen, runs from the large | fit 0.939 plausible 0.832 reads 0.933 total 0.910
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Ranged },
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
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(3267), mass: Fx::from_raw(31879), pitch: Fx::from_raw(1133), speed: Fx::from_raw(22597), reaction: Fx::from_raw(28044), aggression: Fx::from_raw(38390), tempo: Fx::from_raw(46000), guard: Fx::from_raw(4381) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 61560, plausible: 54554, reads: 61162, total: 59669,
        description: "tiny, sees in the dark, long tail, limbless, armoured, spits, eats the fallen, runs from the large",
    },
    // Underfall | small/browse/flees | small, sees in the dark, hears you move, four-legged, long-necked, club tail, hooves, bolts with its herd | fit 0.869 plausible 0.871 reads 0.936 total 0.893
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(19775), girth: Fx::from_raw(40397) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36347), girth: Fx::from_raw(19692) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Chitin, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(9283), mass: Fx::from_raw(41996), pitch: Fx::from_raw(285), speed: Fx::from_raw(28345), reaction: Fx::from_raw(29903), aggression: Fx::from_raw(20915), tempo: Fx::from_raw(22082), guard: Fx::from_raw(15224) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56947, plausible: 57108, reads: 61312, total: 58515,
        description: "small, sees in the dark, hears you move, four-legged, long-necked, club tail, hooves, bolts with its herd",
    },
    // Underfall | medium/scavenge/armour | medium, sees in the dark, hears you move, 2 legged segments, low and flat, rolls into a ball, armoured, eats the fallen | fit 0.962 plausible 0.851 reads 0.867 total 0.901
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
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(10825), girth: Fx::from_raw(33250) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(19680), mass: Fx::from_raw(43305), pitch: Fx::from_raw(0), speed: Fx::from_raw(18928), reaction: Fx::from_raw(27211), aggression: Fx::from_raw(33867), tempo: Fx::from_raw(29387), guard: Fx::from_raw(11116) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 63031, plausible: 55772, reads: 56826, total: 59044,
        description: "medium, sees in the dark, hears you move, 2 legged segments, low and flat, rolls into a ball, armoured, eats the fallen",
    },
    // Underfall | huge/hunt/charge | huge, sharp-eyed, hears you move, follows scent, four-legged, long-legged, long tail | fit 0.763 plausible 0.968 reads 0.956 total 0.882
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50798), girth: Fx::from_raw(7857) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45874), girth: Fx::from_raw(9566) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(40441), mass: Fx::from_raw(37469), pitch: Fx::from_raw(631), speed: Fx::from_raw(21123), reaction: Fx::from_raw(26724), aggression: Fx::from_raw(29047), tempo: Fx::from_raw(36298), guard: Fx::from_raw(8977) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49992, plausible: 63440, reads: 62623, total: 57774,
        description: "huge, sharp-eyed, hears you move, follows scent, four-legged, long-legged, long tail",
    },
    // Underfall | medium/hunt/ranged | medium, sees in the dark, feels the floor, four-legged, long tail, armoured, spits | fit 0.809 plausible 0.961 reads 0.899 total 0.878
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18048), girth: Fx::from_raw(39525) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(16003), girth: Fx::from_raw(35813) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(24620), mass: Fx::from_raw(47747), pitch: Fx::from_raw(144), speed: Fx::from_raw(19816), reaction: Fx::from_raw(28996), aggression: Fx::from_raw(22453), tempo: Fx::from_raw(35626), guard: Fx::from_raw(30765) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 53014, plausible: 62977, reads: 58894, total: 57562,
        description: "medium, sees in the dark, feels the floor, four-legged, long tail, armoured, spits",
    },
    // Underfall | tiny/scavenge/charge | tiny, sees in the dark, hears you move, eight-legged, long-legged, long tail, guards a den, eats the fallen | fit 0.961 plausible 0.882 reads 0.822 total 0.893
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Scavenge, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(42582), girth: Fx::from_raw(10493) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42535), girth: Fx::from_raw(11900) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45649), girth: Fx::from_raw(9223) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47458), girth: Fx::from_raw(7434) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(5163), mass: Fx::from_raw(35321), pitch: Fx::from_raw(1151), speed: Fx::from_raw(18856), reaction: Fx::from_raw(42722), aggression: Fx::from_raw(16322), tempo: Fx::from_raw(34312), guard: Fx::from_raw(204) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(589824), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62977, plausible: 57813, reads: 53863, total: 58496,
        description: "tiny, sees in the dark, hears you move, eight-legged, long-legged, long tail, guards a den, eats the fallen",
    },
    // Underfall | medium/scavenge/swarm | medium, a swarm of 46, sees in the dark, eight-legged, long-necked, long tail, eats the fallen | fit 0.941 plausible 0.940 reads 0.782 total 0.885
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33660), girth: Fx::from_raw(26460) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(19489), girth: Fx::from_raw(37588) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(25959), girth: Fx::from_raw(26674) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26603), girth: Fx::from_raw(27476) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(13430), mass: Fx::from_raw(32982), pitch: Fx::from_raw(29446), speed: Fx::from_raw(36567), reaction: Fx::from_raw(36990), aggression: Fx::from_raw(40162), tempo: Fx::from_raw(48982), guard: Fx::from_raw(1809) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 46, spread: Fx::from_raw(458752) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 61642, plausible: 61574, reads: 51263, total: 57992,
        description: "medium, a swarm of 46, sees in the dark, eight-legged, long-necked, long tail, eats the fallen",
    },
    // Underfall | large/graze/charge | large, sees in the dark, hears you move, six-legged, long tail | fit 0.752 plausible 0.961 reads 0.901 total 0.856
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30951), girth: Fx::from_raw(24487) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(28073), girth: Fx::from_raw(28902) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Blade, length: Fx::from_raw(22978), girth: Fx::from_raw(35538) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30389), mass: Fx::from_raw(34645), pitch: Fx::from_raw(30471), speed: Fx::from_raw(40245), reaction: Fx::from_raw(34090), aggression: Fx::from_raw(17072), tempo: Fx::from_raw(46503), guard: Fx::from_raw(22859) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49261, plausible: 62995, reads: 59029, total: 56113,
        description: "large, sees in the dark, hears you move, six-legged, long tail",
    },
    // Underfall | medium/browse/ranged | medium, sees in the dark, hears you move, four-legged, long-necked, long tail, spits, lies in wait, guards a den, drawn to light | fit 0.859 plausible 0.758 reads 0.922 total 0.856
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(19409), girth: Fx::from_raw(31722) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(19028), girth: Fx::from_raw(27084) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(28459), mass: Fx::from_raw(35017), pitch: Fx::from_raw(5283), speed: Fx::from_raw(32048), reaction: Fx::from_raw(25826), aggression: Fx::from_raw(16671), tempo: Fx::from_raw(46655), guard: Fx::from_raw(29848) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(458752), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 56296, plausible: 49670, reads: 60438, total: 56089,
        description: "medium, sees in the dark, hears you move, four-legged, long-necked, long tail, spits, lies in wait, guards a den, drawn to light",
    },
    // Underfall | medium/browse/ambush | medium, sees in the dark, six-legged, long-necked, long tail, lies in wait, guards a den | fit 0.852 plausible 0.901 reads 0.911 total 0.885
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32048), girth: Fx::from_raw(28892) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30632), girth: Fx::from_raw(30044) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Blade, length: Fx::from_raw(22447), girth: Fx::from_raw(34013) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29199), mass: Fx::from_raw(34907), pitch: Fx::from_raw(30408), speed: Fx::from_raw(42089), reaction: Fx::from_raw(30598), aggression: Fx::from_raw(16924), tempo: Fx::from_raw(45255), guard: Fx::from_raw(20176) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(524288), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55825, plausible: 59037, reads: 59710, total: 57987,
        description: "medium, sees in the dark, six-legged, long-necked, long tail, lies in wait, guards a den",
    },
    // Underfall | large/hunt/ranged | large, sees in the dark, hears you move, six-legged, long-necked, spits | fit 0.795 plausible 0.931 reads 0.869 total 0.855
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32402), girth: Fx::from_raw(29548) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(23891), girth: Fx::from_raw(31013) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35327), girth: Fx::from_raw(25941) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(36819), mass: Fx::from_raw(36518), pitch: Fx::from_raw(28764), speed: Fx::from_raw(20211), reaction: Fx::from_raw(33769), aggression: Fx::from_raw(27100), tempo: Fx::from_raw(32703), guard: Fx::from_raw(14296) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 52117, plausible: 61002, reads: 56972, total: 56037,
        description: "large, sees in the dark, hears you move, six-legged, long-necked, spits",
    },
    // Underfall | tiny/hunt/ranged | tiny, sees in the dark, hears you move, six-legged, long-legged, long-necked, spits, drawn to light | fit 0.815 plausible 0.911 reads 0.866 total 0.857
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49300), girth: Fx::from_raw(9495) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51570), girth: Fx::from_raw(2220) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46006), girth: Fx::from_raw(7635) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(3239), mass: Fx::from_raw(36298), pitch: Fx::from_raw(1031), speed: Fx::from_raw(19901), reaction: Fx::from_raw(32687), aggression: Fx::from_raw(50917), tempo: Fx::from_raw(27571), guard: Fx::from_raw(13761) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 53441, plausible: 59730, reads: 56749, total: 56171,
        description: "tiny, sees in the dark, hears you move, six-legged, long-legged, long-necked, spits, drawn to light",
    },
    // Underfall | large/graze/ambush | large, sees in the dark, four-legged, long tail, hooves, lies in wait | fit 0.745 plausible 0.961 reads 0.896 total 0.852
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Pad, length: Fx::from_raw(24914), girth: Fx::from_raw(37834) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26958), girth: Fx::from_raw(40690) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(31928), mass: Fx::from_raw(45607), pitch: Fx::from_raw(0), speed: Fx::from_raw(43928), reaction: Fx::from_raw(20338), aggression: Fx::from_raw(28890), tempo: Fx::from_raw(21847), guard: Fx::from_raw(19645) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 48794, plausible: 62980, reads: 58753, total: 55826,
        description: "large, sees in the dark, four-legged, long tail, hooves, lies in wait",
    },
    // Underfall | medium/hunt/flees | medium, sees in the dark, four-legged, long-necked, long tail, armoured, runs from the large | fit 0.800 plausible 0.960 reads 0.858 total 0.860
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(22651), girth: Fx::from_raw(26833) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13175), girth: Fx::from_raw(31422) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(28605), mass: Fx::from_raw(44365), pitch: Fx::from_raw(128), speed: Fx::from_raw(19125), reaction: Fx::from_raw(23583), aggression: Fx::from_raw(35735), tempo: Fx::from_raw(37216), guard: Fx::from_raw(25864) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52403, plausible: 62947, reads: 56225, total: 56376,
        description: "medium, sees in the dark, four-legged, long-necked, long tail, armoured, runs from the large",
    },
    // Underfall | tiny/browse/flees | tiny, sees in the dark, six-legged, shuns light, bolts with its herd | fit 0.861 plausible 0.950 reads 0.793 total 0.860
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Browse, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18380), girth: Fx::from_raw(24945) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(18380), girth: Fx::from_raw(20112) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(13627), girth: Fx::from_raw(30961) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(2341), mass: Fx::from_raw(34331), pitch: Fx::from_raw(21992), speed: Fx::from_raw(29259), reaction: Fx::from_raw(39103), aggression: Fx::from_raw(16767), tempo: Fx::from_raw(46676), guard: Fx::from_raw(46599) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56440, plausible: 62246, reads: 51991, total: 56334,
        description: "tiny, sees in the dark, six-legged, shuns light, bolts with its herd",
    },
    // Underfall | large/hunt/flees | large, sees in the dark, sees only what moves, six-legged, long tail, hooves, runs from the large | fit 0.795 plausible 0.774 reads 0.901 total 0.827
    Bred {
        place: 0,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(11962), girth: Fx::from_raw(34529) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(10638), girth: Fx::from_raw(31424) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Raptorial, tip: Tip::Hoof, length: Fx::from_raw(26015), girth: Fx::from_raw(41200) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32876), mass: Fx::from_raw(45549), pitch: Fx::from_raw(1560), speed: Fx::from_raw(22418), reaction: Fx::from_raw(20192), aggression: Fx::from_raw(38145), tempo: Fx::from_raw(38973), guard: Fx::from_raw(37037) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52099, plausible: 50753, reads: 59022, total: 54185,
        description: "large, sees in the dark, sees only what moves, six-legged, long tail, hooves, runs from the large",
    },
    // Great Wood | large/graze/flees | large, sharp-eyed, feels the floor, eight-legged, long tail, guards a den, bolts with its herd | fit 0.909 plausible 0.931 reads 0.909 total 0.914
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "fast grazer of the clearing grass, bolts to the trunks",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34700), girth: Fx::from_raw(22101) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32893), girth: Fx::from_raw(27115) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34952), girth: Fx::from_raw(23524) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Blade, length: Fx::from_raw(25163), girth: Fx::from_raw(33826) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30065), mass: Fx::from_raw(32222), pitch: Fx::from_raw(27257), speed: Fx::from_raw(42170), reaction: Fx::from_raw(40673), aggression: Fx::from_raw(16421), tempo: Fx::from_raw(48101), guard: Fx::from_raw(5272) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(393216), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59568, plausible: 60989, reads: 59564, total: 59921,
        description: "large, sharp-eyed, feels the floor, eight-legged, long tail, guards a den, bolts with its herd",
    },
    // Great Wood | huge/graze/armour | huge, sharp-eyed, follows scent, rolls into a ball, armoured | fit 0.895 plausible 0.789 reads 0.898 total 0.870
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Graze, mode: Mode::Armour },
        want: "slow browser on the root-buttresses, turtle-shelled",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18477), girth: Fx::from_raw(34145) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17945), girth: Fx::from_raw(35406) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(43839), mass: Fx::from_raw(44457), pitch: Fx::from_raw(848), speed: Fx::from_raw(17255), reaction: Fx::from_raw(36600), aggression: Fx::from_raw(16966), tempo: Fx::from_raw(26105), guard: Fx::from_raw(26229) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 58660, plausible: 51711, reads: 58865, total: 56994,
        description: "huge, sharp-eyed, follows scent, rolls into a ball, armoured",
    },
    // Great Wood | small/hunt/ranged | small, sharp-eyed, follows scent, long tail, limbless, spits | fit 0.794 plausible 0.989 reads 0.919 total 0.886
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "branch-dwelling spitter that hits a body on a limb from above",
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
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9162), mass: Fx::from_raw(33031), pitch: Fx::from_raw(0), speed: Fx::from_raw(38546), reaction: Fx::from_raw(28741), aggression: Fx::from_raw(48779), tempo: Fx::from_raw(28590), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 52009, plausible: 64839, reads: 60226, total: 58092,
        description: "small, sharp-eyed, follows scent, long tail, limbless, spits",
    },
    // Great Wood | small/scavenge/swarm | small, a swarm of 107, sharp-eyed, sees only what moves, follows scent, stinging tail, limbless, eats the fallen, runs from the large | fit 0.723 plausible 0.869 reads 0.938 total 0.835
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Scavenge, mode: Mode::Swarm },
        want: "leaf-litter and deadwood swarm on fallen crown debris",
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Sting, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(8069), mass: Fx::from_raw(33193), pitch: Fx::from_raw(2675), speed: Fx::from_raw(28404), reaction: Fx::from_raw(28476), aggression: Fx::from_raw(45082), tempo: Fx::from_raw(19135), guard: Fx::from_raw(14774) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 107, spread: Fx::from_raw(524288) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 47373, plausible: 56947, reads: 61447, total: 54692,
        description: "small, a swarm of 107, sharp-eyed, sees only what moves, follows scent, stinging tail, limbless, eats the fallen, runs from the large",
    },
    // Great Wood | large/hunt/ambush | large, sharp-eyed, feels the floor, 2 legged segments, long-legged, lies in wait | fit 0.774 plausible 0.974 reads 0.935 total 0.880
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "stalks from a trunk or prop roots, drops on a body in the open",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44510), girth: Fx::from_raw(8702) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(36604), mass: Fx::from_raw(41713), pitch: Fx::from_raw(1360), speed: Fx::from_raw(20539), reaction: Fx::from_raw(25725), aggression: Fx::from_raw(20316), tempo: Fx::from_raw(32878), guard: Fx::from_raw(6869) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 50720, plausible: 63822, reads: 61297, total: 57697,
        description: "large, sharp-eyed, feels the floor, 2 legged segments, long-legged, lies in wait",
    },
    // Great Wood | large/graze/ranged | large, sharp-eyed, feels the floor, hears you move, four-legged, long tail, hooves, spits | fit 0.951 plausible 0.971 reads 0.887 total 0.933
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23536), girth: Fx::from_raw(33570) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21230), girth: Fx::from_raw(38107) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32286), mass: Fx::from_raw(46309), pitch: Fx::from_raw(0), speed: Fx::from_raw(43523), reaction: Fx::from_raw(21579), aggression: Fx::from_raw(28963), tempo: Fx::from_raw(21499), guard: Fx::from_raw(28508) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 62296, plausible: 63645, reads: 58135, total: 61176,
        description: "large, sharp-eyed, feels the floor, hears you move, four-legged, long tail, hooves, spits",
    },
    // Great Wood | large/graze/ambush | large, sharp-eyed, follows scent, four-legged, long-legged, long tail, armoured, lies in wait, runs from the large | fit 0.908 plausible 0.966 reads 0.937 total 0.932
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51137), girth: Fx::from_raw(5043) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46453), girth: Fx::from_raw(8084) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(33841), mass: Fx::from_raw(37591), pitch: Fx::from_raw(158), speed: Fx::from_raw(20322), reaction: Fx::from_raw(29072), aggression: Fx::from_raw(16655), tempo: Fx::from_raw(35582), guard: Fx::from_raw(13578) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59491, plausible: 63306, reads: 61399, total: 61112,
        description: "large, sharp-eyed, follows scent, four-legged, long-legged, long tail, armoured, lies in wait, runs from the large",
    },
    // Great Wood | large/graze/charge | large, sharp-eyed, hears you move, follows scent, six-legged, long tail, guards a den | fit 0.951 plausible 0.924 reads 0.898 total 0.926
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
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(27631), girth: Fx::from_raw(26855) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33302), girth: Fx::from_raw(27788) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Blade, length: Fx::from_raw(22104), girth: Fx::from_raw(37571) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(31848), mass: Fx::from_raw(37232), pitch: Fx::from_raw(0), speed: Fx::from_raw(45986), reaction: Fx::from_raw(26799), aggression: Fx::from_raw(25799), tempo: Fx::from_raw(43621), guard: Fx::from_raw(9132) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(655360), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62349, plausible: 60538, reads: 58836, total: 60666,
        description: "large, sharp-eyed, hears you move, follows scent, six-legged, long tail, guards a den",
    },
    // Great Wood | medium/graze/charge | medium, sharp-eyed, follows scent, four-legged, long-legged, burrows | fit 0.904 plausible 0.951 reads 0.932 total 0.926
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51074), girth: Fx::from_raw(5731) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50212), girth: Fx::from_raw(6800) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17438), mass: Fx::from_raw(34811), pitch: Fx::from_raw(501), speed: Fx::from_raw(19247), reaction: Fx::from_raw(28540), aggression: Fx::from_raw(17419), tempo: Fx::from_raw(27030), guard: Fx::from_raw(10951) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59226, plausible: 62308, reads: 61108, total: 60655,
        description: "medium, sharp-eyed, follows scent, four-legged, long-legged, burrows",
    },
    // Great Wood | medium/graze/ranged | medium, sharp-eyed, hears you move, four-legged, spits | fit 0.910 plausible 0.973 reads 0.899 total 0.922
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33302), girth: Fx::from_raw(24409) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31637), girth: Fx::from_raw(28107) }),
                    Some(LimbPair { role: Role::Strike, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30622), girth: Fx::from_raw(21099) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(23374), mass: Fx::from_raw(32656), pitch: Fx::from_raw(0), speed: Fx::from_raw(16148), reaction: Fx::from_raw(25570), aggression: Fx::from_raw(37617), tempo: Fx::from_raw(39514), guard: Fx::from_raw(8691) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 59664, plausible: 63786, reads: 58923, total: 60435,
        description: "medium, sharp-eyed, hears you move, four-legged, spits",
    },
    // Great Wood | medium/graze/armour | medium, sharp-eyed, feels the floor, follows scent, 6 legged segments, broad, rolls into a ball, armoured | fit 0.954 plausible 0.906 reads 0.863 total 0.910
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
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(21821), girth: Fx::from_raw(26373) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18091), mass: Fx::from_raw(42672), pitch: Fx::from_raw(358), speed: Fx::from_raw(28043), reaction: Fx::from_raw(28443), aggression: Fx::from_raw(16727), tempo: Fx::from_raw(45388), guard: Fx::from_raw(15701) },
                form: Form { trunk: 6, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62534, plausible: 59364, reads: 56535, total: 59641,
        description: "medium, sharp-eyed, feels the floor, follows scent, 6 legged segments, broad, rolls into a ball, armoured",
    },
    // Great Wood | large/browse/ranged | large, sharp-eyed, follows scent, six-legged, long-necked, club tail, armoured, spits, lies in wait | fit 0.827 plausible 0.960 reads 0.956 total 0.906
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(28358), girth: Fx::from_raw(25966) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30053), girth: Fx::from_raw(28725) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Blade, length: Fx::from_raw(25491), girth: Fx::from_raw(36475) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(34974), mass: Fx::from_raw(34681), pitch: Fx::from_raw(6325), speed: Fx::from_raw(43340), reaction: Fx::from_raw(39346), aggression: Fx::from_raw(15715), tempo: Fx::from_raw(46433), guard: Fx::from_raw(5892) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 54220, plausible: 62918, reads: 62673, total: 59353,
        description: "large, sharp-eyed, follows scent, six-legged, long-necked, club tail, armoured, spits, lies in wait",
    },
    // Great Wood | medium/graze/flees | medium, sharp-eyed, hears you move, 5 legged segments, long-legged, burrows, guards a den, bolts with its herd | fit 0.904 plausible 0.848 reads 0.918 total 0.895
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47924), girth: Fx::from_raw(8014) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(14853), mass: Fx::from_raw(38199), pitch: Fx::from_raw(517), speed: Fx::from_raw(23925), reaction: Fx::from_raw(28150), aggression: Fx::from_raw(17550), tempo: Fx::from_raw(28968), guard: Fx::from_raw(11480) },
                form: Form { trunk: 5, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(786432), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59243, plausible: 55562, reads: 60187, total: 58653,
        description: "medium, sharp-eyed, hears you move, 5 legged segments, long-legged, burrows, guards a den, bolts with its herd",
    },
    // Great Wood | small/graze/ranged | small, sharp-eyed, follows scent, 2 legged segments, low and flat, rolls into a ball, armoured, spits, guards a den | fit 0.912 plausible 0.800 reads 0.940 total 0.894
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
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(11454), girth: Fx::from_raw(32042) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(6596), mass: Fx::from_raw(48031), pitch: Fx::from_raw(1173), speed: Fx::from_raw(18609), reaction: Fx::from_raw(25787), aggression: Fx::from_raw(15959), tempo: Fx::from_raw(39605), guard: Fx::from_raw(29597) },
                form: Form { trunk: 2, burrow: Burrow::Never, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(917504), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 59776, plausible: 52459, reads: 61632, total: 58596,
        description: "small, sharp-eyed, follows scent, 2 legged segments, low and flat, rolls into a ball, armoured, spits, guards a den",
    },
    // Great Wood | large/hunt/charge | large, sharp-eyed, follows scent, six-legged | fit 0.773 plausible 0.952 reads 0.973 total 0.888
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35052), girth: Fx::from_raw(29627) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18526), girth: Fx::from_raw(32296) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(23347), girth: Fx::from_raw(34492) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(36911), mass: Fx::from_raw(41154), pitch: Fx::from_raw(0), speed: Fx::from_raw(14830), reaction: Fx::from_raw(28636), aggression: Fx::from_raw(37600), tempo: Fx::from_raw(22621), guard: Fx::from_raw(9192) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 50676, plausible: 62365, reads: 63788, total: 58187,
        description: "large, sharp-eyed, follows scent, six-legged",
    },
    // Great Wood | large/browse/charge | large, sharp-eyed, feels the floor, six-legged, long-necked, long tail, flies | fit 0.827 plausible 0.954 reads 0.906 total 0.886
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(65160), girth: Fx::from_raw(19079) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32708), girth: Fx::from_raw(26355) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30251), girth: Fx::from_raw(28419) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30977), girth: Fx::from_raw(23865) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(35287), mass: Fx::from_raw(26950), pitch: Fx::from_raw(4115), speed: Fx::from_raw(41321), reaction: Fx::from_raw(34960), aggression: Fx::from_raw(19679), tempo: Fx::from_raw(56434), guard: Fx::from_raw(64) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 54175, plausible: 62535, reads: 59372, total: 58083,
        description: "large, sharp-eyed, feels the floor, six-legged, long-necked, long tail, flies",
    },
    // Great Wood | medium/browse/flees | medium, sharp-eyed, hears you move, four-legged, long-necked, hooves, drawn to light, runs from the large | fit 0.852 plausible 0.942 reads 0.877 total 0.883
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
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24406), girth: Fx::from_raw(35667) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26498), girth: Fx::from_raw(41882) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(14039), mass: Fx::from_raw(41105), pitch: Fx::from_raw(0), speed: Fx::from_raw(43421), reaction: Fx::from_raw(22473), aggression: Fx::from_raw(29166), tempo: Fx::from_raw(22370), guard: Fx::from_raw(19159) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55835, plausible: 61721, reads: 57462, total: 57875,
        description: "medium, sharp-eyed, hears you move, four-legged, long-necked, hooves, drawn to light, runs from the large",
    },
    // Great Wood | small/browse/ranged | small, sharp-eyed, follows scent, two-legged, long-necked, long tail, flies, spits, drawn to light | fit 0.854 plausible 0.944 reads 0.871 total 0.883
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(61239), girth: Fx::from_raw(19722) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23689), girth: Fx::from_raw(26477) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(9558), mass: Fx::from_raw(23591), pitch: Fx::from_raw(31118), speed: Fx::from_raw(45747), reaction: Fx::from_raw(37159), aggression: Fx::from_raw(16717), tempo: Fx::from_raw(46311), guard: Fx::from_raw(9571) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 55967, plausible: 61873, reads: 57089, total: 57836,
        description: "small, sharp-eyed, follows scent, two-legged, long-necked, long tail, flies, spits, drawn to light",
    },
    // Great Wood | medium/graze/ambush | medium, sharp-eyed, feels the floor, hears you move, two-legged, long-legged, flies, lies in wait, bolts with its herd | fit 0.953 plausible 0.719 reads 0.915 total 0.881
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(64930), girth: Fx::from_raw(13788) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47634), girth: Fx::from_raw(8242) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(23829), mass: Fx::from_raw(36056), pitch: Fx::from_raw(650), speed: Fx::from_raw(27209), reaction: Fx::from_raw(29422), aggression: Fx::from_raw(18533), tempo: Fx::from_raw(33108), guard: Fx::from_raw(4485) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 62478, plausible: 47141, reads: 59943, total: 57756,
        description: "medium, sharp-eyed, feels the floor, hears you move, two-legged, long-legged, flies, lies in wait, bolts with its herd",
    },
    // Great Wood | huge/graze/ambush | huge, sharp-eyed, feels the floor, two-legged, talons, flies, lies in wait, drawn to light | fit 0.904 plausible 0.768 reads 0.906 total 0.870
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(60740), girth: Fx::from_raw(15608) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(24487), girth: Fx::from_raw(34124) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(41888), mass: Fx::from_raw(24255), pitch: Fx::from_raw(31893), speed: Fx::from_raw(46066), reaction: Fx::from_raw(26240), aggression: Fx::from_raw(15402), tempo: Fx::from_raw(45337), guard: Fx::from_raw(18144) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59242, plausible: 50316, reads: 59346, total: 57046,
        description: "huge, sharp-eyed, feels the floor, two-legged, talons, flies, lies in wait, drawn to light",
    },
    // Great Wood | small/browse/charge | small, sharp-eyed, feels the floor, hears you move, six-legged, long-necked | fit 0.866 plausible 0.968 reads 0.796 total 0.867
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(17157), girth: Fx::from_raw(28930) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(17157), girth: Fx::from_raw(24452) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(16769), girth: Fx::from_raw(27079) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(11341), mass: Fx::from_raw(32866), pitch: Fx::from_raw(22381), speed: Fx::from_raw(28110), reaction: Fx::from_raw(40664), aggression: Fx::from_raw(16095), tempo: Fx::from_raw(46428), guard: Fx::from_raw(42729) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 56763, plausible: 63414, reads: 52137, total: 56806,
        description: "small, sharp-eyed, feels the floor, hears you move, six-legged, long-necked",
    },
    // Great Wood | small/graze/ambush | small, sharp-eyed, follows scent, six-legged, long-legged, long tail, lies in wait, drawn to light | fit 0.912 plausible 0.891 reads 0.797 total 0.867
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Small, feeding: Feeding::Graze, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47188), girth: Fx::from_raw(16407) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(28756), girth: Fx::from_raw(29293) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32039), girth: Fx::from_raw(24453) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(12904), mass: Fx::from_raw(33115), pitch: Fx::from_raw(21844), speed: Fx::from_raw(24066), reaction: Fx::from_raw(27397), aggression: Fx::from_raw(27685), tempo: Fx::from_raw(39723), guard: Fx::from_raw(13098) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 59748, plausible: 58405, reads: 52261, total: 56791,
        description: "small, sharp-eyed, follows scent, six-legged, long-legged, long tail, lies in wait, drawn to light",
    },
    // Great Wood | huge/hunt/armour | huge, sharp-eyed, hears you move, 3 legged segments, broad, rolls into a ball, armoured | fit 0.757 plausible 0.954 reads 0.970 total 0.881
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Armour },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18235), girth: Fx::from_raw(34881) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(42826), mass: Fx::from_raw(46231), pitch: Fx::from_raw(378), speed: Fx::from_raw(16283), reaction: Fx::from_raw(23132), aggression: Fx::from_raw(27464), tempo: Fx::from_raw(23078), guard: Fx::from_raw(14535) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 49637, plausible: 62530, reads: 63579, total: 57739,
        description: "huge, sharp-eyed, hears you move, 3 legged segments, broad, rolls into a ball, armoured",
    },
    // Great Wood | medium/browse/charge | medium, sharp-eyed, sees only what moves, feels the floor, hears you move, four-legged, long-necked, stinging tail, hooves, glows | fit 0.842 plausible 0.885 reads 0.886 total 0.868
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15502), girth: Fx::from_raw(40636) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21935), girth: Fx::from_raw(36685) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Sting, hide: Hide::Skin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(17767), mass: Fx::from_raw(42384), pitch: Fx::from_raw(0), speed: Fx::from_raw(23592), reaction: Fx::from_raw(35612), aggression: Fx::from_raw(14854), tempo: Fx::from_raw(20258), guard: Fx::from_raw(4021) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(15477), spit: false, magic: Magic::None },
            },
        fit: 55161, plausible: 57969, reads: 58050, total: 56874,
        description: "medium, sharp-eyed, sees only what moves, feels the floor, hears you move, four-legged, long-necked, stinging tail, hooves, glows",
    },
    // Great Wood | large/hunt/ranged | large, sharp-eyed, feels the floor, four-legged, long-necked, long tail, spits, lies in wait | fit 0.778 plausible 0.974 reads 0.867 total 0.858
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Large, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(28957), girth: Fx::from_raw(27761) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23727), girth: Fx::from_raw(31926) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(34760), mass: Fx::from_raw(26822), pitch: Fx::from_raw(408), speed: Fx::from_raw(50757), reaction: Fx::from_raw(39499), aggression: Fx::from_raw(51922), tempo: Fx::from_raw(45919), guard: Fx::from_raw(428) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 50962, plausible: 63840, reads: 56818, total: 56231,
        description: "large, sharp-eyed, feels the floor, four-legged, long-necked, long tail, spits, lies in wait",
    },
    // Great Wood | medium/browse/ranged | medium, sharp-eyed, feels the floor, six-legged, long-necked, long tail, burrows, spits | fit 0.837 plausible 0.780 reads 0.934 total 0.857
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31576), girth: Fx::from_raw(25031) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(27854), girth: Fx::from_raw(25024) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(19911), girth: Fx::from_raw(30934) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Burden },
                sliders: Sliders { size: Fx::from_raw(24670), mass: Fx::from_raw(35400), pitch: Fx::from_raw(13375), speed: Fx::from_raw(29245), reaction: Fx::from_raw(41487), aggression: Fx::from_raw(17770), tempo: Fx::from_raw(45376), guard: Fx::from_raw(25300) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 54828, plausible: 51144, reads: 61239, total: 56150,
        description: "medium, sharp-eyed, feels the floor, six-legged, long-necked, long tail, burrows, spits",
    },
    // Great Wood | medium/hunt/flees | medium, sharp-eyed, follows scent, four-legged, long tail, talons, burrows, bolts with its herd | fit 0.791 plausible 0.964 reads 0.846 total 0.853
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
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(22496), girth: Fx::from_raw(24244) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25310), girth: Fx::from_raw(24288) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(15901), mass: Fx::from_raw(26512), pitch: Fx::from_raw(0), speed: Fx::from_raw(49343), reaction: Fx::from_raw(38770), aggression: Fx::from_raw(51977), tempo: Fx::from_raw(49213), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 51827, plausible: 63172, reads: 55428, total: 55923,
        description: "medium, sharp-eyed, follows scent, four-legged, long tail, talons, burrows, bolts with its herd",
    },
    // Great Wood | medium/hunt/ranged | medium, sharp-eyed, broad, rolls into a ball, armoured, spits, lies in wait, drawn to light | fit 0.759 plausible 0.908 reads 0.927 total 0.855
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Hunt, mode: Mode::Ranged },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48398), girth: Fx::from_raw(9504) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47973), girth: Fx::from_raw(9776) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(15845), girth: Fx::from_raw(32143) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(19927), mass: Fx::from_raw(39905), pitch: Fx::from_raw(945), speed: Fx::from_raw(19743), reaction: Fx::from_raw(32018), aggression: Fx::from_raw(24112), tempo: Fx::from_raw(30406), guard: Fx::from_raw(21251) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            },
        fit: 49731, plausible: 59474, reads: 60729, total: 56016,
        description: "medium, sharp-eyed, broad, rolls into a ball, armoured, spits, lies in wait, drawn to light",
    },
    // Great Wood | huge/hunt/ambush | huge, sharp-eyed, feels the floor, follows scent, six-legged, long-legged, lies in wait | fit 0.769 plausible 0.966 reads 0.937 total 0.877
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Ambush },
        want: "",
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50012), girth: Fx::from_raw(5802) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Feather, length: Fx::from_raw(48973), girth: Fx::from_raw(6259) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49868), girth: Fx::from_raw(7593) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(42911), mass: Fx::from_raw(34899), pitch: Fx::from_raw(593), speed: Fx::from_raw(21069), reaction: Fx::from_raw(32416), aggression: Fx::from_raw(32933), tempo: Fx::from_raw(26387), guard: Fx::from_raw(15959) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 50378, plausible: 63326, reads: 61385, total: 57467,
        description: "huge, sharp-eyed, feels the floor, follows scent, six-legged, long-legged, lies in wait",
    },
    // Great Wood | huge/hunt/flees | huge, sharp-eyed, hears you move, four-legged, long-necked, long tail, hooves, armoured, drawn to light, runs from the large | fit 0.718 plausible 0.985 reads 0.975 total 0.874
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Huge, feeding: Feeding::Hunt, mode: Mode::Flees },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23939), girth: Fx::from_raw(43743) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22429), girth: Fx::from_raw(42993) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(48856), mass: Fx::from_raw(47329), pitch: Fx::from_raw(1589), speed: Fx::from_raw(20233), reaction: Fx::from_raw(28368), aggression: Fx::from_raw(29294), tempo: Fx::from_raw(18200), guard: Fx::from_raw(8590) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 47023, plausible: 64522, reads: 63865, total: 57292,
        description: "huge, sharp-eyed, hears you move, four-legged, long-necked, long tail, hooves, armoured, drawn to light, runs from the large",
    },
    // Great Wood | tiny/hunt/charge | tiny, sharp-eyed, follows scent, four-legged, long tail, flies, drawn to light | fit 0.802 plausible 0.901 reads 0.856 total 0.845
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Tiny, feeding: Feeding::Hunt, mode: Mode::Charge },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Blade, length: Fx::from_raw(46260), girth: Fx::from_raw(17204) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15407), girth: Fx::from_raw(30949) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23630), girth: Fx::from_raw(33315) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(4563), mass: Fx::from_raw(27683), pitch: Fx::from_raw(1686), speed: Fx::from_raw(40229), reaction: Fx::from_raw(29949), aggression: Fx::from_raw(33425), tempo: Fx::from_raw(45241), guard: Fx::from_raw(2013) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 52537, plausible: 59047, reads: 56087, total: 55407,
        description: "tiny, sharp-eyed, follows scent, four-legged, long tail, flies, drawn to light",
    },
    // Great Wood | medium/browse/swarm | medium, a swarm of 100, sharp-eyed, follows scent, four-legged, long tail, lies in wait | fit 0.852 plausible 0.864 reads 0.846 total 0.853
    Bred {
        place: 1,
        name: "",
        cell: Cell { band: Band::Medium, feeding: Feeding::Browse, mode: Mode::Swarm },
        want: "",
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(15121), girth: Fx::from_raw(33836) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(15606), girth: Fx::from_raw(33441) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(13536), mass: Fx::from_raw(41383), pitch: Fx::from_raw(677), speed: Fx::from_raw(34263), reaction: Fx::from_raw(32766), aggression: Fx::from_raw(15506), tempo: Fx::from_raw(38007), guard: Fx::from_raw(11890) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 100, spread: Fx::from_raw(327680) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            },
        fit: 55851, plausible: 56626, reads: 55456, total: 55906,
        description: "medium, a swarm of 100, sharp-eyed, follows scent, four-legged, long tail, lies in wait",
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
