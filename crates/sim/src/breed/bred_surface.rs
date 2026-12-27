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
    // large/hunt/ambush | large, sharp-eyed, follows scent, four-legged, long tail, hooves, glows, lies in wait, drawn to light | threat 0.961 total 0.914
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26781), girth: Fx::from_raw(35675) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21816), girth: Fx::from_raw(40639) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(35894), mass: Fx::from_raw(40122), pitch: Fx::from_raw(62), speed: Fx::from_raw(46459), reaction: Fx::from_raw(24887), aggression: Fx::from_raw(25204), tempo: Fx::from_raw(20095), guard: Fx::from_raw(25891) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(18934), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 3, long_head: 3, jaw: 2, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 1, tusks: 0, tusk_curve: 0, spines: 7, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/hunt/flees | huge, sharp-eyed, feels the floor, four-legged, a frill behind the head, hooves, drawn to light, runs from the large | threat 0.917 total 0.908
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23995), girth: Fx::from_raw(37107) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21967), girth: Fx::from_raw(46030) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(44123), mass: Fx::from_raw(41465), pitch: Fx::from_raw(0), speed: Fx::from_raw(45131), reaction: Fx::from_raw(26558), aggression: Fx::from_raw(20496), tempo: Fx::from_raw(20394), guard: Fx::from_raw(20326) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 1, carry: 3, long_head: 2, jaw: 3, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 1, tusks: 0, tusk_curve: 0, spines: 7, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/graze/ambush | huge, sharp-eyed, four-legged, broad, a frill behind the head, blade tail, hooves, lies in wait, drawn to light | threat 0.851 total 0.906
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(19822), girth: Fx::from_raw(36495) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21371), girth: Fx::from_raw(41802) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(48124), mass: Fx::from_raw(47594), pitch: Fx::from_raw(935), speed: Fx::from_raw(23750), reaction: Fx::from_raw(22896), aggression: Fx::from_raw(16535), tempo: Fx::from_raw(20638), guard: Fx::from_raw(18864) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 3, carry: 3, long_head: 2, jaw: 3, horns: 1, horn_len: 2, horn_rise: 3, horn_out: 2, tusks: 0, tusk_curve: 1, spines: 7, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/hunt/charge | huge, sharp-eyed, feels the floor, four-legged, broad, long tail, hooves | threat 0.898 total 0.896
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(19922), girth: Fx::from_raw(37384) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25370), girth: Fx::from_raw(35488) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(42159), mass: Fx::from_raw(44322), pitch: Fx::from_raw(0), speed: Fx::from_raw(31870), reaction: Fx::from_raw(30795), aggression: Fx::from_raw(36922), tempo: Fx::from_raw(26524), guard: Fx::from_raw(20152) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 3, carry: 3, long_head: 3, jaw: 2, horns: 2, horn_len: 2, horn_rise: 3, horn_out: 0, tusks: 0, tusk_curve: 1, spines: 6, spine_height: 0, beak: 0, flesh: true },
    },
    // large/hunt/ranged | large, sharp-eyed, four-legged, stinging tail, hooves, spits, lies in wait | threat 0.906 total 0.894
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24398), girth: Fx::from_raw(41617) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25516), girth: Fx::from_raw(33550) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Sting, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(37492), mass: Fx::from_raw(35332), pitch: Fx::from_raw(10059), speed: Fx::from_raw(50760), reaction: Fx::from_raw(43717), aggression: Fx::from_raw(38546), tempo: Fx::from_raw(32783), guard: Fx::from_raw(11727) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 3, long_head: 0, jaw: 2, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 3, tusk_curve: 1, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/hunt/charge | large, sharp-eyed, follows scent, four-legged, blade tail, hooves, guards a den, drawn to light | threat 0.898 total 0.887
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Blade, length: Fx::from_raw(20960), girth: Fx::from_raw(40438) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27211), girth: Fx::from_raw(41304) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(37896), mass: Fx::from_raw(38861), pitch: Fx::from_raw(3085), speed: Fx::from_raw(46129), reaction: Fx::from_raw(30342), aggression: Fx::from_raw(38964), tempo: Fx::from_raw(20937), guard: Fx::from_raw(21341) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(524288), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 3, carry: 2, long_head: 2, jaw: 3, horns: 2, horn_len: 1, horn_rise: 1, horn_out: 1, tusks: 0, tusk_curve: 1, spines: 0, spine_height: 2, beak: 0, flesh: true },
    },
    // huge/graze/charge | huge, sharp-eyed, four-legged, broad, a frill behind the head, club tail, hooves, armoured | threat 0.808 total 0.883
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20254), girth: Fx::from_raw(37892) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22295), girth: Fx::from_raw(42723) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(42275), mass: Fx::from_raw(46022), pitch: Fx::from_raw(801), speed: Fx::from_raw(26560), reaction: Fx::from_raw(26948), aggression: Fx::from_raw(20966), tempo: Fx::from_raw(19397), guard: Fx::from_raw(10449) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 0, carry: 3, long_head: 3, jaw: 2, horns: 2, horn_len: 3, horn_rise: 3, horn_out: 0, tusks: 0, tusk_curve: 1, spines: 8, spine_height: 0, beak: 0, flesh: true },
    },
    // large/hunt/flees | large, sharp-eyed, four-legged, burrows, armoured, drawn to light, bolts with its herd | threat 0.853 total 0.880
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19600), girth: Fx::from_raw(38581) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16235), girth: Fx::from_raw(39842) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(35938), mass: Fx::from_raw(43812), pitch: Fx::from_raw(90), speed: Fx::from_raw(15688), reaction: Fx::from_raw(17933), aggression: Fx::from_raw(38239), tempo: Fx::from_raw(14791), guard: Fx::from_raw(3544) },
        form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 0, hump: 3, carry: 2, long_head: 2, jaw: 3, horns: 0, horn_len: 0, horn_rise: 3, horn_out: 0, tusks: 2, tusk_curve: 2, spines: 8, spine_height: 2, beak: 0, flesh: true },
    },
    // large/graze/ambush | large, sharp-eyed, hears you move, four-legged, hunched, rear high, long tail, lies in wait | threat 0.810 total 0.876
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18042), girth: Fx::from_raw(36041) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(28238), girth: Fx::from_raw(35141) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(34868), mass: Fx::from_raw(39439), pitch: Fx::from_raw(28950), speed: Fx::from_raw(38525), reaction: Fx::from_raw(30913), aggression: Fx::from_raw(27166), tempo: Fx::from_raw(43202), guard: Fx::from_raw(5295) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 1, carry: 2, long_head: 3, jaw: 3, horns: 0, horn_len: 1, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 2, beak: 2, flesh: true },
    },
    // large/graze/charge | large, sharp-eyed, follows scent, four-legged, long tail, hooves, drawn to light | threat 0.796 total 0.875
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22031), girth: Fx::from_raw(39579) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(19530), girth: Fx::from_raw(42446) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(35649), mass: Fx::from_raw(45107), pitch: Fx::from_raw(1048), speed: Fx::from_raw(39358), reaction: Fx::from_raw(27494), aggression: Fx::from_raw(26156), tempo: Fx::from_raw(19856), guard: Fx::from_raw(15142) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 0, carry: 1, long_head: 1, jaw: 3, horns: 0, horn_len: 0, horn_rise: 3, horn_out: 1, tusks: 0, tusk_curve: 0, spines: 7, spine_height: 2, beak: 3, flesh: true },
    },
    // medium/hunt/charge | medium, sharp-eyed, feels the floor, hears you move, four-legged, hooves, drawn to light | threat 0.873 total 0.871
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21060), girth: Fx::from_raw(35601) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27432), girth: Fx::from_raw(36166) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(25787), mass: Fx::from_raw(40976), pitch: Fx::from_raw(787), speed: Fx::from_raw(45792), reaction: Fx::from_raw(31761), aggression: Fx::from_raw(31107), tempo: Fx::from_raw(30385), guard: Fx::from_raw(15462) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 3, carry: 3, long_head: 3, jaw: 2, horns: 2, horn_len: 2, horn_rise: 0, horn_out: 1, tusks: 0, tusk_curve: 1, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/graze/ranged | large, sharp-eyed, hears you move, four-legged, long tail, hooves, spits, drawn to light, bolts with its herd | threat 0.846 total 0.871
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21964), girth: Fx::from_raw(39520) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26652), girth: Fx::from_raw(28928) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Burden },
        sliders: Sliders { size: Fx::from_raw(34305), mass: Fx::from_raw(36209), pitch: Fx::from_raw(280), speed: Fx::from_raw(33274), reaction: Fx::from_raw(34933), aggression: Fx::from_raw(25276), tempo: Fx::from_raw(31344), guard: Fx::from_raw(3045) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 2, long_head: 1, jaw: 3, horns: 0, horn_len: 0, horn_rise: 1, horn_out: 0, tusks: 1, tusk_curve: 0, spines: 7, spine_height: 1, beak: 0, flesh: true },
    },
    // huge/graze/flees | huge, sharp-eyed, four-legged, club tail, hooves, drawn to light, bolts with its herd | threat 0.784 total 0.862
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21539), girth: Fx::from_raw(38542) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22064), girth: Fx::from_raw(43378) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(42024), mass: Fx::from_raw(41187), pitch: Fx::from_raw(1432), speed: Fx::from_raw(34474), reaction: Fx::from_raw(32700), aggression: Fx::from_raw(27300), tempo: Fx::from_raw(19281), guard: Fx::from_raw(7381) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 3, carry: 0, long_head: 1, jaw: 3, horns: 0, horn_len: 2, horn_rise: 0, horn_out: 1, tusks: 0, tusk_curve: 1, spines: 0, spine_height: 2, beak: 3, flesh: true },
    },
    // huge/graze/ranged | huge, sharp-eyed, feels the floor, follows scent, four-legged, a sail on its back, blade tail, hooves, spits, guards a den | threat 0.767 total 0.861
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19059), girth: Fx::from_raw(36428) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24741), girth: Fx::from_raw(39743) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Sail },
        sliders: Sliders { size: Fx::from_raw(39538), mass: Fx::from_raw(44361), pitch: Fx::from_raw(525), speed: Fx::from_raw(23250), reaction: Fx::from_raw(29097), aggression: Fx::from_raw(27889), tempo: Fx::from_raw(20075), guard: Fx::from_raw(14930) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(786432), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 0, carry: 3, long_head: 2, jaw: 3, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 3, tusk_curve: 1, spines: 3, spine_height: 2, beak: 2, flesh: true },
    },
    // medium/graze/ranged | medium, sharp-eyed, feels the floor, four-legged, long tail, spits, bolts with its herd | threat 0.787 total 0.860
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Feather, length: Fx::from_raw(28985), girth: Fx::from_raw(33366) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(28193), girth: Fx::from_raw(32775) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(27313), mass: Fx::from_raw(31945), pitch: Fx::from_raw(1711), speed: Fx::from_raw(49203), reaction: Fx::from_raw(30952), aggression: Fx::from_raw(16995), tempo: Fx::from_raw(43489), guard: Fx::from_raw(12871) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 3, carry: 3, long_head: 2, jaw: 3, horns: 0, horn_len: 2, horn_rise: 0, horn_out: 0, tusks: 3, tusk_curve: 1, spines: 0, spine_height: 0, beak: 1, flesh: true },
    },
    // huge/hunt/ambush | huge, sharp-eyed, sees only what moves, feels the floor, four-legged, stinging tail, hooves, lies in wait | threat 0.854 total 0.859
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21433), girth: Fx::from_raw(40413) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27633), girth: Fx::from_raw(41000) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Sting, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(44243), mass: Fx::from_raw(38790), pitch: Fx::from_raw(2179), speed: Fx::from_raw(46029), reaction: Fx::from_raw(33931), aggression: Fx::from_raw(31503), tempo: Fx::from_raw(26350), guard: Fx::from_raw(16624) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 3, carry: 3, long_head: 1, jaw: 0, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 3, tusk_curve: 0, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/graze/flees | large, sharp-eyed, four-legged, club tail, hooves, drawn to light, bolts with its herd | threat 0.763 total 0.857
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22085), girth: Fx::from_raw(40444) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24045), girth: Fx::from_raw(41851) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(36054), mass: Fx::from_raw(45817), pitch: Fx::from_raw(650), speed: Fx::from_raw(37620), reaction: Fx::from_raw(36218), aggression: Fx::from_raw(26389), tempo: Fx::from_raw(18796), guard: Fx::from_raw(10485) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 2, long_head: 1, jaw: 1, horns: 0, horn_len: 3, horn_rise: 3, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 8, spine_height: 0, beak: 0, flesh: true },
    },
    // medium/hunt/flees | medium, sharp-eyed, hears you move, four-legged, a frill behind the head, long tail, hooves, armoured, bolts with its herd | threat 0.815 total 0.853
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22369), girth: Fx::from_raw(38589) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(21688), girth: Fx::from_raw(34484) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(24288), mass: Fx::from_raw(38945), pitch: Fx::from_raw(972), speed: Fx::from_raw(33552), reaction: Fx::from_raw(17872), aggression: Fx::from_raw(41424), tempo: Fx::from_raw(32579), guard: Fx::from_raw(13206) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 1, carry: 3, long_head: 0, jaw: 2, horns: 0, horn_len: 0, horn_rise: 3, horn_out: 1, tusks: 0, tusk_curve: 0, spines: 6, spine_height: 1, beak: 0, flesh: true },
    },
    // large/browse/charge | large, sharp-eyed, four-legged, a frill behind the head, club tail, hooves, armoured, drawn to light | threat 0.796 total 0.853
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: true, abdomen: true, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23299), girth: Fx::from_raw(37261) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21185), girth: Fx::from_raw(42505) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(31671), mass: Fx::from_raw(45330), pitch: Fx::from_raw(1859), speed: Fx::from_raw(20681), reaction: Fx::from_raw(23051), aggression: Fx::from_raw(18255), tempo: Fx::from_raw(19433), guard: Fx::from_raw(14179) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 0, carry: 1, long_head: 1, jaw: 3, horns: 0, horn_len: 1, horn_rise: 3, horn_out: 0, tusks: 0, tusk_curve: 1, spines: 6, spine_height: 2, beak: 1, flesh: true },
    },
    // huge/hunt/ranged | huge, sharp-eyed, feels the floor, four-legged, head high on a long neck, a frill behind the head, club tail, hooves, armoured, spits | threat 0.810 total 0.847
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25296), girth: Fx::from_raw(39885) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(29638), girth: Fx::from_raw(35403) }),
        ],
        minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(44338), mass: Fx::from_raw(37309), pitch: Fx::from_raw(714), speed: Fx::from_raw(39766), reaction: Fx::from_raw(33868), aggression: Fx::from_raw(37048), tempo: Fx::from_raw(31768), guard: Fx::from_raw(3840) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 0, carry: 3, long_head: 3, jaw: 2, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 1, tusk_curve: 1, spines: 6, spine_height: 3, beak: 0, flesh: true },
    },
    // large/browse/ranged | large, sharp-eyed, sees only what moves, feels the floor, four-legged, a frill behind the head, long tail, hooves, armoured, spits, drawn to light | threat 0.818 total 0.846
    Genome {
        stance: Stance::Upright, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26769), girth: Fx::from_raw(37700) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27358), girth: Fx::from_raw(37238) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(31319), mass: Fx::from_raw(38738), pitch: Fx::from_raw(19517), speed: Fx::from_raw(35403), reaction: Fx::from_raw(42787), aggression: Fx::from_raw(22654), tempo: Fx::from_raw(30567), guard: Fx::from_raw(9113) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 2, long_head: 0, jaw: 3, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 1, tusk_curve: 2, spines: 6, spine_height: 2, beak: 0, flesh: true },
    },
    // medium/graze/ambush | medium, sharp-eyed, four-legged, leans back, front high, long tail, lies in wait | threat 0.801 total 0.846
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(25977), girth: Fx::from_raw(33879) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24745), girth: Fx::from_raw(32585) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(23604), mass: Fx::from_raw(29002), pitch: Fx::from_raw(21844), speed: Fx::from_raw(50117), reaction: Fx::from_raw(31395), aggression: Fx::from_raw(21235), tempo: Fx::from_raw(45790), guard: Fx::from_raw(11877) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 3, long_head: 0, jaw: 3, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // medium/hunt/ranged | medium, sharp-eyed, feels the floor, four-legged, blade tail, hooves, spits, lies in wait | threat 0.819 total 0.843
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22715), girth: Fx::from_raw(38724) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26435), girth: Fx::from_raw(36699) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(24617), mass: Fx::from_raw(36586), pitch: Fx::from_raw(1405), speed: Fx::from_raw(46020), reaction: Fx::from_raw(32899), aggression: Fx::from_raw(40594), tempo: Fx::from_raw(22071), guard: Fx::from_raw(19354) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 3, carry: 3, long_head: 1, jaw: 1, horns: 0, horn_len: 3, horn_rise: 0, horn_out: 3, tusks: 0, tusk_curve: 1, spines: 8, spine_height: 0, beak: 0, flesh: true },
    },
    // medium/browse/ranged | medium, sharp-eyed, sees only what moves, feels the floor, four-legged, a frill behind the head, long tail, hooves, armoured, spits | threat 0.807 total 0.841
    Genome {
        stance: Stance::Upright, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24263), girth: Fx::from_raw(35504) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27082), girth: Fx::from_raw(32771) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(27653), mass: Fx::from_raw(36329), pitch: Fx::from_raw(12006), speed: Fx::from_raw(32970), reaction: Fx::from_raw(39652), aggression: Fx::from_raw(31543), tempo: Fx::from_raw(31985), guard: Fx::from_raw(9836) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 3, long_head: 0, jaw: 3, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 6, spine_height: 0, beak: 0, flesh: true },
    },
];
