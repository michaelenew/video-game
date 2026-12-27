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
    // large/hunt/charge | large, sharp-eyed, hears you move, four-legged, hunched, rear high, blade tail, hooves, armoured, drawn to light | threat 0.937 total 0.906
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25195), girth: Fx::from_raw(37671) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22043), girth: Fx::from_raw(42966) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Plates, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(33199), mass: Fx::from_raw(41635), pitch: Fx::from_raw(23755), speed: Fx::from_raw(41831), reaction: Fx::from_raw(30890), aggression: Fx::from_raw(45043), tempo: Fx::from_raw(32986), guard: Fx::from_raw(4357) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 0, carry: 3, long_head: 3, jaw: 3, horns: 2, horn_len: 3, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 2, beak: 0, flesh: true },
    },
    // huge/graze/ambush | huge, sharp-eyed, feels the floor, six-legged, a frill behind the head, long tail, hooves, lies in wait | threat 0.837 total 0.887
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23318), girth: Fx::from_raw(43256) }),
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22393), girth: Fx::from_raw(46009) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23500), girth: Fx::from_raw(34159) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Burden },
        sliders: Sliders { size: Fx::from_raw(48741), mass: Fx::from_raw(41574), pitch: Fx::from_raw(846), speed: Fx::from_raw(32582), reaction: Fx::from_raw(8412), aggression: Fx::from_raw(17205), tempo: Fx::from_raw(28150), guard: Fx::from_raw(12845) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 0, carry: 3, long_head: 3, jaw: 1, horns: 2, horn_len: 0, horn_rise: 1, horn_out: 2, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/hunt/flees | huge, sharp-eyed, follows scent, four-legged, hunched, rear high, a frill behind the head, hooves, armoured, drawn to light, runs from the large | threat 0.859 total 0.876
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22718), girth: Fx::from_raw(40785) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24779), girth: Fx::from_raw(38944) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(44668), mass: Fx::from_raw(48039), pitch: Fx::from_raw(24834), speed: Fx::from_raw(20168), reaction: Fx::from_raw(29225), aggression: Fx::from_raw(24606), tempo: Fx::from_raw(19908), guard: Fx::from_raw(8619) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 2, carry: 3, long_head: 0, jaw: 3, horns: 2, horn_len: 0, horn_rise: 0, horn_out: 3, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 3, beak: 0, flesh: true },
    },
    // huge/hunt/armour | huge, sharp-eyed, feels the floor, four-legged, leans back, front high, hooves, armoured, drawn to light | threat 0.848 total 0.872
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24345), girth: Fx::from_raw(41996) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22778), girth: Fx::from_raw(40804) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(43670), mass: Fx::from_raw(47334), pitch: Fx::from_raw(21844), speed: Fx::from_raw(22172), reaction: Fx::from_raw(25768), aggression: Fx::from_raw(31526), tempo: Fx::from_raw(20584), guard: Fx::from_raw(36360) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 2, long_head: 3, jaw: 1, horns: 2, horn_len: 3, horn_rise: 0, horn_out: 0, tusks: 1, tusk_curve: 0, spines: 0, spine_height: 2, beak: 1, flesh: true },
    },
    // large/browse/ambush | large, sharp-eyed, follows scent, six-legged, head high on a long neck, a frill behind the head, long tail, hooves, armoured, lies in wait, drawn to light | threat 0.834 total 0.870
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20476), girth: Fx::from_raw(38924) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18675), girth: Fx::from_raw(40083) }),
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20935), girth: Fx::from_raw(46459) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(34340), mass: Fx::from_raw(42746), pitch: Fx::from_raw(9395), speed: Fx::from_raw(21695), reaction: Fx::from_raw(30112), aggression: Fx::from_raw(14818), tempo: Fx::from_raw(20277), guard: Fx::from_raw(8364) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 3, long_head: 3, jaw: 1, horns: 2, horn_len: 1, horn_rise: 0, horn_out: 3, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 2, beak: 0, flesh: true },
    },
    // large/graze/charge | large, sharp-eyed, follows scent, four-legged, long tail, hooves | threat 0.780 total 0.870
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21617), girth: Fx::from_raw(45242) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22444), girth: Fx::from_raw(43418) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(38473), mass: Fx::from_raw(46447), pitch: Fx::from_raw(153), speed: Fx::from_raw(43987), reaction: Fx::from_raw(25737), aggression: Fx::from_raw(24931), tempo: Fx::from_raw(20101), guard: Fx::from_raw(4032) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 2, carry: 2, long_head: 0, jaw: 0, horns: 2, horn_len: 3, horn_rise: 0, horn_out: 3, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 3, beak: 0, flesh: true },
    },
    // large/hunt/ranged | large, sharp-eyed, hears you move, four-legged, long tail, hooves, armoured, spits | threat 0.851 total 0.869
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(32169), girth: Fx::from_raw(36429) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25018), girth: Fx::from_raw(39963) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(39149), mass: Fx::from_raw(41198), pitch: Fx::from_raw(2247), speed: Fx::from_raw(20165), reaction: Fx::from_raw(36685), aggression: Fx::from_raw(37594), tempo: Fx::from_raw(20415), guard: Fx::from_raw(3560) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 3, carry: 2, long_head: 2, jaw: 0, horns: 2, horn_len: 2, horn_rise: 0, horn_out: 3, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // medium/hunt/charge | medium, sharp-eyed, hears you move, four-legged, hunched, rear high, a frill behind the head, blade tail, armoured, glows, guards a den | threat 0.894 total 0.869
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24245), girth: Fx::from_raw(31654) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25354), girth: Fx::from_raw(35985) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Blade, hide: Hide::Shell, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(28876), mass: Fx::from_raw(37200), pitch: Fx::from_raw(25517), speed: Fx::from_raw(45122), reaction: Fx::from_raw(28884), aggression: Fx::from_raw(40785), tempo: Fx::from_raw(42290), guard: Fx::from_raw(13942) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(917504), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(23527), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 3, long_head: 3, jaw: 3, horns: 2, horn_len: 3, horn_rise: 3, horn_out: 3, tusks: 0, tusk_curve: 3, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/graze/flees | large, sharp-eyed, feels the floor, four-legged, blade tail, hooves, drawn to light, runs from the large | threat 0.794 total 0.868
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21555), girth: Fx::from_raw(41504) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23624), girth: Fx::from_raw(42535) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(33669), mass: Fx::from_raw(43662), pitch: Fx::from_raw(1056), speed: Fx::from_raw(48332), reaction: Fx::from_raw(28560), aggression: Fx::from_raw(25900), tempo: Fx::from_raw(22772), guard: Fx::from_raw(21326) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 0, carry: 3, long_head: 0, jaw: 3, horns: 2, horn_len: 1, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 2, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/browse/flees | large, sharp-eyed, hears you move, follows scent, six-legged, leans back, front high, a frill behind the head, long tail, hooves, drawn to light, runs from the large | threat 0.849 total 0.864
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24202), girth: Fx::from_raw(42744) }),
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16741), girth: Fx::from_raw(37886) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24229), girth: Fx::from_raw(34963) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(32484), mass: Fx::from_raw(39239), pitch: Fx::from_raw(21844), speed: Fx::from_raw(37165), reaction: Fx::from_raw(34359), aggression: Fx::from_raw(15475), tempo: Fx::from_raw(31987), guard: Fx::from_raw(26239) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 0, long_head: 3, jaw: 3, horns: 2, horn_len: 2, horn_rise: 1, horn_out: 2, tusks: 2, tusk_curve: 1, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/browse/charge | large, sharp-eyed, follows scent, six-legged, a frill behind the head, long tail, armoured | threat 0.847 total 0.864
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(25887), girth: Fx::from_raw(29994) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16962), girth: Fx::from_raw(38511) }),
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(29721), girth: Fx::from_raw(30236) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(30736), mass: Fx::from_raw(37373), pitch: Fx::from_raw(785), speed: Fx::from_raw(37019), reaction: Fx::from_raw(31928), aggression: Fx::from_raw(19229), tempo: Fx::from_raw(43296), guard: Fx::from_raw(11289) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 3, long_head: 3, jaw: 0, horns: 2, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/graze/ranged | large, sharp-eyed, four-legged, leans back, front high, long tail, hooves, spits, drawn to light | threat 0.766 total 0.863
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26104), girth: Fx::from_raw(39778) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22147), girth: Fx::from_raw(40909) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(34329), mass: Fx::from_raw(45798), pitch: Fx::from_raw(21844), speed: Fx::from_raw(45836), reaction: Fx::from_raw(23468), aggression: Fx::from_raw(27359), tempo: Fx::from_raw(20564), guard: Fx::from_raw(24617) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 1, long_head: 3, jaw: 0, horns: 1, horn_len: 2, horn_rise: 1, horn_out: 1, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/hunt/ranged | huge, sharp-eyed, follows scent, four-legged, hunched, rear high, a frill behind the head, long tail, hooves, spits, drawn to light | threat 0.832 total 0.859
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21705), girth: Fx::from_raw(38274) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25682), girth: Fx::from_raw(38844) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(40054), mass: Fx::from_raw(45075), pitch: Fx::from_raw(24750), speed: Fx::from_raw(31481), reaction: Fx::from_raw(32314), aggression: Fx::from_raw(45428), tempo: Fx::from_raw(22688), guard: Fx::from_raw(3705) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 1, carry: 2, long_head: 2, jaw: 0, horns: 2, horn_len: 3, horn_rise: 1, horn_out: 3, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/hunt/ambush | large, sharp-eyed, follows scent, four-legged, club tail, hooves, armoured, lies in wait, drawn to light, runs from the large | threat 0.844 total 0.859
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(19461), girth: Fx::from_raw(41274) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23481), girth: Fx::from_raw(39992) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(38029), mass: Fx::from_raw(40069), pitch: Fx::from_raw(1039), speed: Fx::from_raw(18250), reaction: Fx::from_raw(30603), aggression: Fx::from_raw(29367), tempo: Fx::from_raw(20380), guard: Fx::from_raw(12216) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 1, carry: 1, long_head: 3, jaw: 3, horns: 2, horn_len: 1, horn_rise: 0, horn_out: 3, tusks: 0, tusk_curve: 2, spines: 7, spine_height: 0, beak: 0, flesh: true },
    },
    // large/browse/ranged | large, sharp-eyed, follows scent, six-legged, hunched, rear high, long tail, hooves, spits, drawn to light | threat 0.785 total 0.856
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23009), girth: Fx::from_raw(41229) }),
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19653), girth: Fx::from_raw(39983) }),
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22605), girth: Fx::from_raw(38434) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(36012), mass: Fx::from_raw(45379), pitch: Fx::from_raw(25566), speed: Fx::from_raw(24241), reaction: Fx::from_raw(30071), aggression: Fx::from_raw(21083), tempo: Fx::from_raw(19560), guard: Fx::from_raw(6537) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 1, long_head: 0, jaw: 0, horns: 2, horn_len: 3, horn_rise: 3, horn_out: 3, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 3, beak: 0, flesh: true },
    },
    // large/graze/armour | large, sharp-eyed, feels the floor, follows scent, four-legged, hooves, armoured | threat 0.815 total 0.856
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Hoof, length: Fx::from_raw(26450), girth: Fx::from_raw(34521) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20792), girth: Fx::from_raw(37328) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Burden },
        sliders: Sliders { size: Fx::from_raw(38250), mass: Fx::from_raw(39272), pitch: Fx::from_raw(12829), speed: Fx::from_raw(41247), reaction: Fx::from_raw(20311), aggression: Fx::from_raw(17135), tempo: Fx::from_raw(26715), guard: Fx::from_raw(34825) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 1, carry: 1, long_head: 3, jaw: 0, horns: 2, horn_len: 1, horn_rise: 0, horn_out: 2, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 2, beak: 0, flesh: true },
    },
    // huge/graze/charge | huge, sharp-eyed, hears you move, four-legged, a frill behind the head, hooves, armoured, drawn to light | threat 0.753 total 0.854
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21187), girth: Fx::from_raw(45220) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Feather, length: Fx::from_raw(25317), girth: Fx::from_raw(45709) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(42781), mass: Fx::from_raw(53119), pitch: Fx::from_raw(916), speed: Fx::from_raw(19944), reaction: Fx::from_raw(18782), aggression: Fx::from_raw(16713), tempo: Fx::from_raw(20934), guard: Fx::from_raw(17672) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 3, long_head: 0, jaw: 0, horns: 2, horn_len: 3, horn_rise: 1, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 8, spine_height: 2, beak: 3, flesh: true },
    },
    // large/graze/ambush | large, sharp-eyed, sees only what moves, four-legged, long tail, hooves, armoured, lies in wait | threat 0.817 total 0.852
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21431), girth: Fx::from_raw(42276) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21397), girth: Fx::from_raw(39541) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(31632), mass: Fx::from_raw(43927), pitch: Fx::from_raw(7219), speed: Fx::from_raw(30844), reaction: Fx::from_raw(24314), aggression: Fx::from_raw(17510), tempo: Fx::from_raw(21828), guard: Fx::from_raw(11337) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 0, long_head: 0, jaw: 3, horns: 2, horn_len: 3, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // large/hunt/flees | large, sharp-eyed, four-legged, club tail, hooves, armoured, guards a den, drawn to light, runs from the large | threat 0.817 total 0.852
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24878), girth: Fx::from_raw(47005) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Feather, length: Fx::from_raw(23976), girth: Fx::from_raw(43495) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(37444), mass: Fx::from_raw(44614), pitch: Fx::from_raw(854), speed: Fx::from_raw(27324), reaction: Fx::from_raw(29633), aggression: Fx::from_raw(34913), tempo: Fx::from_raw(21205), guard: Fx::from_raw(12880) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(589824), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 0, carry: 0, long_head: 0, jaw: 3, horns: 2, horn_len: 2, horn_rise: 0, horn_out: 3, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/browse/ranged | huge, sharp-eyed, follows scent, four-legged, a sail on its back, long tail, hooves, armoured, spits, drawn to light | threat 0.776 total 0.846
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22942), girth: Fx::from_raw(42850) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27355), girth: Fx::from_raw(43861) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
        sliders: Sliders { size: Fx::from_raw(43315), mass: Fx::from_raw(47691), pitch: Fx::from_raw(260), speed: Fx::from_raw(19581), reaction: Fx::from_raw(27600), aggression: Fx::from_raw(19744), tempo: Fx::from_raw(19998), guard: Fx::from_raw(18201) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 0, long_head: 2, jaw: 3, horns: 2, horn_len: 3, horn_rise: 0, horn_out: 3, tusks: 0, tusk_curve: 0, spines: 7, spine_height: 3, beak: 0, flesh: true },
    },
    // medium/graze/ambush | medium, sharp-eyed, hears you move, follows scent, four-legged, a sail on its back, long tail, hooves, armoured, lies in wait | threat 0.722 total 0.842
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21717), girth: Fx::from_raw(42767) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23498), girth: Fx::from_raw(42442) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sail },
        sliders: Sliders { size: Fx::from_raw(29255), mass: Fx::from_raw(46255), pitch: Fx::from_raw(1391), speed: Fx::from_raw(21535), reaction: Fx::from_raw(20492), aggression: Fx::from_raw(32371), tempo: Fx::from_raw(19661), guard: Fx::from_raw(19659) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 1, long_head: 3, jaw: 0, horns: 2, horn_len: 2, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 3, spines: 6, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/hunt/ambush | huge, sharp-eyed, feels the floor, hears you move, four-legged, head high on a long neck, leans back, front high, lies in wait, drawn to light | threat 0.849 total 0.842
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(19314), girth: Fx::from_raw(32832) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24042), girth: Fx::from_raw(33849) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(45020), mass: Fx::from_raw(41577), pitch: Fx::from_raw(21844), speed: Fx::from_raw(40061), reaction: Fx::from_raw(33671), aggression: Fx::from_raw(40136), tempo: Fx::from_raw(45131), guard: Fx::from_raw(11729) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 3, carry: 3, long_head: 3, jaw: 3, horns: 2, horn_len: 0, horn_rise: 1, horn_out: 2, tusks: 0, tusk_curve: 0, spines: 0, spine_height: 3, beak: 0, flesh: true },
    },
    // large/scavenge/ranged | large, sharp-eyed, sees only what moves, four-legged, club tail, hooves, armoured, spits, guards a den, eats the fallen, drawn to light | threat 0.938 total 0.839
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23134), girth: Fx::from_raw(40564) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21976), girth: Fx::from_raw(40292) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(37542), mass: Fx::from_raw(46057), pitch: Fx::from_raw(13643), speed: Fx::from_raw(31312), reaction: Fx::from_raw(33605), aggression: Fx::from_raw(37985), tempo: Fx::from_raw(24580), guard: Fx::from_raw(6418) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(262144), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 1, carry: 2, long_head: 3, jaw: 3, horns: 2, horn_len: 3, horn_rise: 1, horn_out: 0, tusks: 0, tusk_curve: 3, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/browse/flees | huge, sharp-eyed, follows scent, four-legged, leans back, front high, hooves, armoured, bolts with its herd | threat 0.768 total 0.837
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25127), girth: Fx::from_raw(42003) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25218), girth: Fx::from_raw(39258) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(44148), mass: Fx::from_raw(47831), pitch: Fx::from_raw(25599), speed: Fx::from_raw(21008), reaction: Fx::from_raw(27107), aggression: Fx::from_raw(18168), tempo: Fx::from_raw(18922), guard: Fx::from_raw(11179) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 1, carry: 3, long_head: 0, jaw: 3, horns: 2, horn_len: 0, horn_rise: 0, horn_out: 3, tusks: 0, tusk_curve: 0, spines: 3, spine_height: 3, beak: 0, flesh: true },
    },
];
