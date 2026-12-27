//! The surface table: open-country animals, searched for threat. GENERATED -- do not edit by hand.
//!
//! Written by `cargo run --release -p sim --bin surface` (`breed::surface`, seed and
//! rounds in `surface::CONFIG`). Every body has `menace.flesh` on. Not the Underfall's
//! table: see `docs/world/creatures/generator/surface.md`.

use super::{
    Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, Lean, LimbPair,
    Magic, Medium, Menace, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance,
    Swarm, Tail, TailTip, Tip,
};
use crate::fixed::Fx;

#[rustfmt::skip]
pub const SURFACE_TABLE: &[Genome] = &[
    // large/hunt/flees | large, sharp-eyed, follows scent, four-legged, a frill behind the head, hooves, armoured, bolts with its herd | threat 0.816 total 0.862
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23126), girth: Fx::from_raw(44102) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25999), girth: Fx::from_raw(35445) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(37230), mass: Fx::from_raw(40161), pitch: Fx::from_raw(2145), speed: Fx::from_raw(45231), reaction: Fx::from_raw(36926), aggression: Fx::from_raw(45351), tempo: Fx::from_raw(32775), guard: Fx::from_raw(9843) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 0, hump: 1, carry: 3, long_head: 0, jaw: 2, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 1, beak: 2, flesh: true },
    },
    // huge/hunt/ambush | huge, sharp-eyed, feels the floor, follows scent, four-legged, long tail, hooves, armoured, lies in wait | threat 0.817 total 0.853
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21924), girth: Fx::from_raw(44145) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Feather, length: Fx::from_raw(23749), girth: Fx::from_raw(42586) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(45103), mass: Fx::from_raw(50735), pitch: Fx::from_raw(915), speed: Fx::from_raw(28140), reaction: Fx::from_raw(24801), aggression: Fx::from_raw(38018), tempo: Fx::from_raw(21586), guard: Fx::from_raw(22376) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 2, long_head: 0, jaw: 3, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 2, tusk_curve: 1, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/hunt/ranged | large, sharp-eyed, follows scent, four-legged, broad, hooves, spits, guards a den, drawn to light | threat 0.843 total 0.850
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21781), girth: Fx::from_raw(41375) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40151), girth: Fx::from_raw(20576) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(35674), mass: Fx::from_raw(39061), pitch: Fx::from_raw(8189), speed: Fx::from_raw(33701), reaction: Fx::from_raw(40727), aggression: Fx::from_raw(36192), tempo: Fx::from_raw(20527), guard: Fx::from_raw(13658) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(589824), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 1, carry: 3, long_head: 1, jaw: 3, horns: 0, horn_len: 2, horn_rise: 2, horn_out: 1, tusks: 2, tusk_curve: 0, spines: 0, spine_height: 2, beak: 0, flesh: true },
    },
    // large/graze/charge | large, sharp-eyed, hears you move, four-legged, hunched, rear high, long tail, hooves | threat 0.764 total 0.850
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21777), girth: Fx::from_raw(40222) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Feather, length: Fx::from_raw(25443), girth: Fx::from_raw(42662) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(32673), mass: Fx::from_raw(40992), pitch: Fx::from_raw(21844), speed: Fx::from_raw(46539), reaction: Fx::from_raw(23050), aggression: Fx::from_raw(28473), tempo: Fx::from_raw(19573), guard: Fx::from_raw(27714) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 2, long_head: 1, jaw: 3, horns: 2, horn_len: 0, horn_rise: 3, horn_out: 2, tusks: 2, tusk_curve: 1, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/graze/ranged | large, sharp-eyed, follows scent, four-legged, leans back, front high, long tail, hooves, spits | threat 0.751 total 0.844
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26781), girth: Fx::from_raw(43863) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(29991), girth: Fx::from_raw(36272) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(33402), mass: Fx::from_raw(35248), pitch: Fx::from_raw(21844), speed: Fx::from_raw(50533), reaction: Fx::from_raw(21867), aggression: Fx::from_raw(30285), tempo: Fx::from_raw(36887), guard: Fx::from_raw(7072) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 1, carry: 0, long_head: 3, jaw: 0, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 3, tusk_curve: 1, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/hunt/charge | large, sharp-eyed, follows scent, four-legged, a frill behind the head, hooves, guards a den | threat 0.786 total 0.838
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22970), girth: Fx::from_raw(39939) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24445), girth: Fx::from_raw(35288) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(34403), mass: Fx::from_raw(37637), pitch: Fx::from_raw(2337), speed: Fx::from_raw(51465), reaction: Fx::from_raw(43077), aggression: Fx::from_raw(39510), tempo: Fx::from_raw(34086), guard: Fx::from_raw(27373) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(917504), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 0, hump: 1, carry: 3, long_head: 0, jaw: 2, horns: 1, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 3, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/hunt/ambush | large, sharp-eyed, four-legged, blade tail, hooves, lies in wait, drawn to light, bolts with its herd | threat 0.816 total 0.835
    Genome {
        stance: Stance::Upright, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(31091), girth: Fx::from_raw(21626) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21137), girth: Fx::from_raw(32118) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(31841), mass: Fx::from_raw(33580), pitch: Fx::from_raw(24275), speed: Fx::from_raw(49609), reaction: Fx::from_raw(45273), aggression: Fx::from_raw(35284), tempo: Fx::from_raw(40536), guard: Fx::from_raw(32930) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 1, carry: 0, long_head: 2, jaw: 2, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 3, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/hunt/ranged | large, sharp-eyed, four-legged, long tail, hooves, spits | threat 0.797 total 0.833
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25703), girth: Fx::from_raw(37528) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23004), girth: Fx::from_raw(30026) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(29971), mass: Fx::from_raw(34010), pitch: Fx::from_raw(401), speed: Fx::from_raw(49388), reaction: Fx::from_raw(30769), aggression: Fx::from_raw(38115), tempo: Fx::from_raw(31896), guard: Fx::from_raw(4685) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 0, hump: 0, carry: 2, long_head: 0, jaw: 3, horns: 1, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 3, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/hunt/ranged | huge, sharp-eyed, sees only what moves, feels the floor, four-legged, a frill behind the head, long tail, hooves, armoured, spits, lies in wait | threat 0.783 total 0.828
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23459), girth: Fx::from_raw(44441) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Feather, length: Fx::from_raw(24704), girth: Fx::from_raw(41865) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(44844), mass: Fx::from_raw(50078), pitch: Fx::from_raw(0), speed: Fx::from_raw(25551), reaction: Fx::from_raw(22664), aggression: Fx::from_raw(34770), tempo: Fx::from_raw(21079), guard: Fx::from_raw(21462) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 2, long_head: 0, jaw: 1, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 2, tusk_curve: 1, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/hunt/charge | large, sharp-eyed, hears you move, four-legged, broad, blade tail, talons, armoured, guards a den | threat 0.773 total 0.828
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(20763), girth: Fx::from_raw(28512) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(26502), girth: Fx::from_raw(26497) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(32875), mass: Fx::from_raw(34707), pitch: Fx::from_raw(3224), speed: Fx::from_raw(34132), reaction: Fx::from_raw(31655), aggression: Fx::from_raw(34582), tempo: Fx::from_raw(46101), guard: Fx::from_raw(13135) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(327680), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 1, carry: 0, long_head: 3, jaw: 0, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 3, tusk_curve: 1, spines: 0, spine_height: 2, beak: 0, flesh: true },
    },
    // huge/hunt/ranged | huge, sharp-eyed, follows scent, four-legged, broad, a frill behind the head, long tail, spits, guards a den, bolts with its herd | threat 0.771 total 0.824
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41099), girth: Fx::from_raw(18553) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(17367), girth: Fx::from_raw(30110) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(41765), mass: Fx::from_raw(37289), pitch: Fx::from_raw(2439), speed: Fx::from_raw(37371), reaction: Fx::from_raw(37478), aggression: Fx::from_raw(36690), tempo: Fx::from_raw(43043), guard: Fx::from_raw(13803) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(655360), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 1, long_head: 0, jaw: 3, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/hunt/ambush | large, sharp-eyed, sees only what moves, feels the floor, four-legged, club tail, hooves, armoured, lies in wait, runs from the large | threat 0.788 total 0.823
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23422), girth: Fx::from_raw(40602) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27383), girth: Fx::from_raw(33668) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(36447), mass: Fx::from_raw(43168), pitch: Fx::from_raw(417), speed: Fx::from_raw(38598), reaction: Fx::from_raw(37132), aggression: Fx::from_raw(41293), tempo: Fx::from_raw(33737), guard: Fx::from_raw(5018) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 0, hump: 0, carry: 0, long_head: 3, jaw: 1, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 2, tusk_curve: 1, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // medium/hunt/charge | medium, sharp-eyed, sees only what moves, hears you move, four-legged, leans back, front high, a frill behind the head, long tail, burrows | threat 0.795 total 0.822
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(26194), girth: Fx::from_raw(30338) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(28385), girth: Fx::from_raw(36378) }),
        ],
        minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(23176), mass: Fx::from_raw(28310), pitch: Fx::from_raw(27205), speed: Fx::from_raw(52075), reaction: Fx::from_raw(33182), aggression: Fx::from_raw(34361), tempo: Fx::from_raw(44214), guard: Fx::from_raw(11308) },
        form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 1, carry: 2, long_head: 3, jaw: 2, horns: 0, horn_len: 3, horn_rise: 1, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 2, beak: 0, flesh: true },
    },
    // large/hunt/ambush | large, sharp-eyed, hears you move, follows scent, four-legged, broad, long tail, hooves, lies in wait, guards a den | threat 0.812 total 0.821
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40595), girth: Fx::from_raw(13545) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26974), girth: Fx::from_raw(31133) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(29573), mass: Fx::from_raw(30267), pitch: Fx::from_raw(0), speed: Fx::from_raw(29366), reaction: Fx::from_raw(44994), aggression: Fx::from_raw(34927), tempo: Fx::from_raw(22019), guard: Fx::from_raw(8327) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(950272), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 3, long_head: 3, jaw: 1, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // medium/hunt/ranged | medium, sharp-eyed, hears you move, four-legged, leans back, front high, long tail, burrows, spits | threat 0.779 total 0.821
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(29516), girth: Fx::from_raw(38152) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27954), girth: Fx::from_raw(32860) }),
        ],
        minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(21795), mass: Fx::from_raw(29497), pitch: Fx::from_raw(25326), speed: Fx::from_raw(51021), reaction: Fx::from_raw(34867), aggression: Fx::from_raw(34793), tempo: Fx::from_raw(45069), guard: Fx::from_raw(6481) },
        form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 1, carry: 3, long_head: 3, jaw: 0, horns: 0, horn_len: 3, horn_rise: 1, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/graze/flees | large, sharp-eyed, follows scent, four-legged, hooves, runs from the large | threat 0.721 total 0.821
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24887), girth: Fx::from_raw(34594) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(32023), girth: Fx::from_raw(28903) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(39170), mass: Fx::from_raw(36301), pitch: Fx::from_raw(1175), speed: Fx::from_raw(49502), reaction: Fx::from_raw(42256), aggression: Fx::from_raw(19465), tempo: Fx::from_raw(34111), guard: Fx::from_raw(12404) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 0, hump: 0, carry: 3, long_head: 2, jaw: 0, horns: 1, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 3, tusk_curve: 2, spines: 0, spine_height: 2, beak: 0, flesh: true },
    },
    // large/browse/ambush | large, sharp-eyed, feels the floor, follows scent, four-legged, head high on a long neck, long tail, hooves, lies in wait | threat 0.733 total 0.818
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21932), girth: Fx::from_raw(43197) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Feather, length: Fx::from_raw(27769), girth: Fx::from_raw(42456) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(34260), mass: Fx::from_raw(45212), pitch: Fx::from_raw(411), speed: Fx::from_raw(45338), reaction: Fx::from_raw(20569), aggression: Fx::from_raw(28738), tempo: Fx::from_raw(17851), guard: Fx::from_raw(31001) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 3, long_head: 0, jaw: 3, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 1, tusks: 2, tusk_curve: 1, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/browse/ranged | large, sharp-eyed, four-legged, long tail, hooves, spits, guards a den, drawn to light | threat 0.791 total 0.813
    Genome {
        stance: Stance::Upright, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(29872), girth: Fx::from_raw(21105) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21762), girth: Fx::from_raw(34081) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(38801), mass: Fx::from_raw(40027), pitch: Fx::from_raw(8167), speed: Fx::from_raw(34445), reaction: Fx::from_raw(22931), aggression: Fx::from_raw(25577), tempo: Fx::from_raw(33040), guard: Fx::from_raw(19433) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(524288), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 2, long_head: 2, jaw: 2, horns: 0, horn_len: 0, horn_rise: 2, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/graze/ambush | large, sharp-eyed, hears you move, four-legged, broad, long tail, hooves, lies in wait, drawn to light, runs from the large | threat 0.687 total 0.800
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22435), girth: Fx::from_raw(36676) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24102), girth: Fx::from_raw(36180) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36171), mass: Fx::from_raw(38887), pitch: Fx::from_raw(9162), speed: Fx::from_raw(28124), reaction: Fx::from_raw(30544), aggression: Fx::from_raw(27853), tempo: Fx::from_raw(22050), guard: Fx::from_raw(8055) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 0, long_head: 2, jaw: 2, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 2, spines: 3, spine_height: 0, beak: 1, flesh: true },
    },
    // large/hunt/flees | large, sharp-eyed, follows scent, four-legged, club tail, hooves, guards a den, drawn to light, bolts with its herd | threat 0.743 total 0.798
    Genome {
        stance: Stance::Upright, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::Raised },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(28448), girth: Fx::from_raw(19239) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23709), girth: Fx::from_raw(41318) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(33241), mass: Fx::from_raw(32319), pitch: Fx::from_raw(14606), speed: Fx::from_raw(31414), reaction: Fx::from_raw(41362), aggression: Fx::from_raw(31981), tempo: Fx::from_raw(36337), guard: Fx::from_raw(26512) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(458752), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 1, carry: 0, long_head: 2, jaw: 1, horns: 1, horn_len: 3, horn_rise: 1, horn_out: 0, tusks: 3, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/graze/charge | huge, sharp-eyed, hears you move, six-legged, broad, a frill behind the head, hooves, drawn to light | threat 0.716 total 0.797
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26403), girth: Fx::from_raw(48300) }),
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(19173), girth: Fx::from_raw(18529) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25938), girth: Fx::from_raw(46949) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(52399), mass: Fx::from_raw(30989), pitch: Fx::from_raw(36177), speed: Fx::from_raw(35531), reaction: Fx::from_raw(58510), aggression: Fx::from_raw(21006), tempo: Fx::from_raw(26628), guard: Fx::from_raw(21765) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 0, long_head: 2, jaw: 1, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/hunt/ranged | large, sharp-eyed, sees only what moves, feels the floor, follows scent, six-legged, head high on a long neck, burrows, spits | threat 0.747 total 0.796
    Genome {
        stance: Stance::Upright, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33465), girth: Fx::from_raw(21354) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16367), girth: Fx::from_raw(23538) }),
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(18955), girth: Fx::from_raw(28891) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(30475), mass: Fx::from_raw(34382), pitch: Fx::from_raw(14919), speed: Fx::from_raw(39607), reaction: Fx::from_raw(46361), aggression: Fx::from_raw(39517), tempo: Fx::from_raw(47701), guard: Fx::from_raw(9520) },
        form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 3, long_head: 1, jaw: 3, horns: 0, horn_len: 1, horn_rise: 0, horn_out: 0, tusks: 1, tusk_curve: 0, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/hunt/flees | large, short-sighted, feels the floor, four-legged, low and flat, bolts with its herd | threat 0.818 total 0.795
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(23643), girth: Fx::from_raw(26651) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22547), girth: Fx::from_raw(27638) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(29467), mass: Fx::from_raw(33147), pitch: Fx::from_raw(1320), speed: Fx::from_raw(31030), reaction: Fx::from_raw(37354), aggression: Fx::from_raw(39412), tempo: Fx::from_raw(44044), guard: Fx::from_raw(10063) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Poor, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 2, long_head: 3, jaw: 0, horns: 0, horn_len: 1, horn_rise: 1, horn_out: 1, tusks: 0, tusk_curve: 3, spines: 0, spine_height: 2, beak: 0, flesh: true },
    },
    // medium/hunt/flees | medium, sharp-eyed, four-legged, low and flat, stinging tail, drawn to light, bolts with its herd | threat 0.726 total 0.795
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(18010), girth: Fx::from_raw(28908) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(21330), girth: Fx::from_raw(30591) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Sting, hide: Hide::Skin, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(23416), mass: Fx::from_raw(35472), pitch: Fx::from_raw(2110), speed: Fx::from_raw(35779), reaction: Fx::from_raw(32539), aggression: Fx::from_raw(43939), tempo: Fx::from_raw(45130), guard: Fx::from_raw(9131) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 2, long_head: 3, jaw: 0, horns: 0, horn_len: 2, horn_rise: 0, horn_out: 0, tusks: 1, tusk_curve: 3, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
];
