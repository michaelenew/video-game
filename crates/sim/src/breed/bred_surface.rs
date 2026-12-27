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
    // large/hunt/ranged | large, sharp-eyed, feels the floor, four-legged, head high on a long neck, club tail, hooves, armoured, spits, guards a den, drawn to light | threat 0.850 total 0.868
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20826), girth: Fx::from_raw(44121) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24785), girth: Fx::from_raw(41319) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(37867), mass: Fx::from_raw(46544), pitch: Fx::from_raw(3670), speed: Fx::from_raw(19919), reaction: Fx::from_raw(27882), aggression: Fx::from_raw(41427), tempo: Fx::from_raw(18875), guard: Fx::from_raw(9644) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(622592), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 3, long_head: 2, jaw: 2, horns: 2, horn_len: 3, horn_rise: 1, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 7, spine_height: 2, beak: 0, flesh: true },
    },
    // huge/hunt/charge | huge, sharp-eyed, hears you move, six-legged, long tail, hooves, guards a den, drawn to light | threat 0.852 total 0.868
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22415), girth: Fx::from_raw(40768) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13377), girth: Fx::from_raw(39433) }),
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24111), girth: Fx::from_raw(34493) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(39543), mass: Fx::from_raw(38772), pitch: Fx::from_raw(1808), speed: Fx::from_raw(43415), reaction: Fx::from_raw(31425), aggression: Fx::from_raw(40044), tempo: Fx::from_raw(33177), guard: Fx::from_raw(10108) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(786432), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 1, long_head: 2, jaw: 3, horns: 2, horn_len: 1, horn_rise: 0, horn_out: 0, tusks: 2, tusk_curve: 0, spines: 7, spine_height: 3, beak: 0, flesh: true },
    },
    // large/graze/charge | large, sharp-eyed, feels the floor, four-legged, a sail on its back, long tail, hooves | threat 0.783 total 0.865
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23361), girth: Fx::from_raw(37639) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26146), girth: Fx::from_raw(35490) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
        sliders: Sliders { size: Fx::from_raw(29540), mass: Fx::from_raw(38195), pitch: Fx::from_raw(8433), speed: Fx::from_raw(51517), reaction: Fx::from_raw(30492), aggression: Fx::from_raw(26961), tempo: Fx::from_raw(33061), guard: Fx::from_raw(9409) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 1, carry: 2, long_head: 2, jaw: 0, horns: 2, horn_len: 3, horn_rise: 3, horn_out: 1, tusks: 3, tusk_curve: 3, spines: 5, spine_height: 2, beak: 3, flesh: true },
    },
    // large/hunt/flees | large, sharp-eyed, feels the floor, four-legged, head high on a long neck, hunched, rear high, club tail, hooves, drawn to light, runs from the large | threat 0.871 total 0.863
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24340), girth: Fx::from_raw(38605) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Hoof, length: Fx::from_raw(27768), girth: Fx::from_raw(40880) }),
        ],
        minors: Minors { jaw: Jaw::Fangs, crown: Crown::Horns, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(29397), mass: Fx::from_raw(45509), pitch: Fx::from_raw(28235), speed: Fx::from_raw(47364), reaction: Fx::from_raw(27675), aggression: Fx::from_raw(38593), tempo: Fx::from_raw(30323), guard: Fx::from_raw(9772) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 0, long_head: 3, jaw: 3, horns: 2, horn_len: 0, horn_rise: 1, horn_out: 2, tusks: 2, tusk_curve: 2, spines: 0, spine_height: 3, beak: 2, flesh: true },
    },
    // large/hunt/charge | large, sharp-eyed, four-legged, a frill behind the head, club tail, hooves, armoured | threat 0.831 total 0.855
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23306), girth: Fx::from_raw(39354) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23643), girth: Fx::from_raw(45378) }),
        ],
        minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(33553), mass: Fx::from_raw(46955), pitch: Fx::from_raw(24827), speed: Fx::from_raw(18360), reaction: Fx::from_raw(34929), aggression: Fx::from_raw(44537), tempo: Fx::from_raw(20488), guard: Fx::from_raw(14329) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 3, carry: 2, long_head: 0, jaw: 2, horns: 2, horn_len: 1, horn_rise: 1, horn_out: 0, tusks: 2, tusk_curve: 3, spines: 7, spine_height: 1, beak: 2, flesh: true },
    },
    // large/hunt/ambush | large, sharp-eyed, feels the floor, hears you move, four-legged, head high on a long neck, leans back, front high, long tail, lies in wait | threat 0.827 total 0.855
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(27491), girth: Fx::from_raw(39802) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23130), girth: Fx::from_raw(37237) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(29709), mass: Fx::from_raw(30318), pitch: Fx::from_raw(27709), speed: Fx::from_raw(51310), reaction: Fx::from_raw(35586), aggression: Fx::from_raw(38687), tempo: Fx::from_raw(44295), guard: Fx::from_raw(10802) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 1, carry: 3, long_head: 3, jaw: 2, horns: 1, horn_len: 0, horn_rise: 2, horn_out: 1, tusks: 0, tusk_curve: 0, spines: 4, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/hunt/ambush | huge, short-sighted, feels the floor, hears you move, follows scent, four-legged, long tail, hooves, lies in wait | threat 0.865 total 0.853
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(18010), girth: Fx::from_raw(39626) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(17920), girth: Fx::from_raw(43686) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(43026), mass: Fx::from_raw(41476), pitch: Fx::from_raw(596), speed: Fx::from_raw(48959), reaction: Fx::from_raw(28101), aggression: Fx::from_raw(39727), tempo: Fx::from_raw(18904), guard: Fx::from_raw(10197) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Poor, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 3, long_head: 3, jaw: 2, horns: 2, horn_len: 1, horn_rise: 2, horn_out: 0, tusks: 2, tusk_curve: 2, spines: 0, spine_height: 3, beak: 1, flesh: true },
    },
    // large/browse/charge | large, sharp-eyed, feels the floor, follows scent, four-legged, head high on a long neck, leans back, front high, long tail, hooves, drawn to light | threat 0.791 total 0.851
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23199), girth: Fx::from_raw(40243) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25673), girth: Fx::from_raw(35374) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(38378), mass: Fx::from_raw(45939), pitch: Fx::from_raw(29184), speed: Fx::from_raw(45711), reaction: Fx::from_raw(35608), aggression: Fx::from_raw(30178), tempo: Fx::from_raw(31831), guard: Fx::from_raw(1804) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Up },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 1, carry: 3, long_head: 3, jaw: 0, horns: 2, horn_len: 2, horn_rise: 2, horn_out: 1, tusks: 2, tusk_curve: 3, spines: 4, spine_height: 0, beak: 0, flesh: true },
    },
    // large/graze/flees | large, sharp-eyed, hears you move, follows scent, four-legged, hunched, rear high, long tail, hooves, runs from the large | threat 0.741 total 0.851
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21658), girth: Fx::from_raw(36164) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26122), girth: Fx::from_raw(39050) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(33704), mass: Fx::from_raw(46329), pitch: Fx::from_raw(30611), speed: Fx::from_raw(45277), reaction: Fx::from_raw(23298), aggression: Fx::from_raw(26950), tempo: Fx::from_raw(19109), guard: Fx::from_raw(8087) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 0, carry: 3, long_head: 0, jaw: 3, horns: 1, horn_len: 2, horn_rise: 2, horn_out: 0, tusks: 2, tusk_curve: 2, spines: 8, spine_height: 1, beak: 2, flesh: true },
    },
    // large/graze/ambush | large, sharp-eyed, feels the floor, four-legged, hunched, rear high, blade tail, burrows, lies in wait, drawn to light | threat 0.826 total 0.847
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(25129), girth: Fx::from_raw(30277) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Blade, length: Fx::from_raw(21013), girth: Fx::from_raw(38224) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Burden },
        sliders: Sliders { size: Fx::from_raw(29783), mass: Fx::from_raw(39555), pitch: Fx::from_raw(29885), speed: Fx::from_raw(49749), reaction: Fx::from_raw(21488), aggression: Fx::from_raw(18235), tempo: Fx::from_raw(33681), guard: Fx::from_raw(14537) },
        form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 2, long_head: 3, jaw: 0, horns: 2, horn_len: 1, horn_rise: 0, horn_out: 0, tusks: 2, tusk_curve: 0, spines: 5, spine_height: 1, beak: 0, flesh: true },
    },
    // huge/graze/ranged | huge, sharp-eyed, four-legged, hunched, rear high, blade tail, spits, guards a den | threat 0.736 total 0.839
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(20892), girth: Fx::from_raw(35141) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Blade, length: Fx::from_raw(24371), girth: Fx::from_raw(43190) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(40465), mass: Fx::from_raw(40196), pitch: Fx::from_raw(29821), speed: Fx::from_raw(48737), reaction: Fx::from_raw(22728), aggression: Fx::from_raw(15795), tempo: Fx::from_raw(33459), guard: Fx::from_raw(16758) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(262144), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 0, hump: 1, carry: 2, long_head: 2, jaw: 2, horns: 2, horn_len: 3, horn_rise: 2, horn_out: 0, tusks: 3, tusk_curve: 3, spines: 0, spine_height: 3, beak: 0, flesh: true },
    },
    // large/graze/ranged | large, sharp-eyed, four-legged, a sail on its back, club tail, hooves, spits | threat 0.729 total 0.838
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(24257), girth: Fx::from_raw(34761) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26123), girth: Fx::from_raw(38181) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Sail },
        sliders: Sliders { size: Fx::from_raw(38613), mass: Fx::from_raw(39369), pitch: Fx::from_raw(1383), speed: Fx::from_raw(49015), reaction: Fx::from_raw(18700), aggression: Fx::from_raw(20348), tempo: Fx::from_raw(32691), guard: Fx::from_raw(15017) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 0, carry: 3, long_head: 3, jaw: 0, horns: 1, horn_len: 1, horn_rise: 1, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 8, spine_height: 1, beak: 1, flesh: true },
    },
    // medium/hunt/charge | medium, sharp-eyed, four-legged, a sail on its back, club tail, hooves, guards a den, drawn to light | threat 0.784 total 0.825
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26586), girth: Fx::from_raw(41483) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25269), girth: Fx::from_raw(43185) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Sail },
        sliders: Sliders { size: Fx::from_raw(25868), mass: Fx::from_raw(44898), pitch: Fx::from_raw(6053), speed: Fx::from_raw(42708), reaction: Fx::from_raw(35915), aggression: Fx::from_raw(37984), tempo: Fx::from_raw(20303), guard: Fx::from_raw(7693) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(786432), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 0, hump: 2, carry: 3, long_head: 2, jaw: 3, horns: 2, horn_len: 2, horn_rise: 0, horn_out: 1, tusks: 3, tusk_curve: 3, spines: 4, spine_height: 3, beak: 3, flesh: true },
    },
    // medium/hunt/swarm | medium, a swarm of 126, sharp-eyed, hears you move, follows scent, six-legged, head high on a long neck, stinging tail, hooves | threat 0.818 total 0.808
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22429), girth: Fx::from_raw(40735) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14566), girth: Fx::from_raw(41436) }),
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(21786), girth: Fx::from_raw(31951) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Sting, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(19574), mass: Fx::from_raw(36276), pitch: Fx::from_raw(1084), speed: Fx::from_raw(37936), reaction: Fx::from_raw(34408), aggression: Fx::from_raw(44200), tempo: Fx::from_raw(31955), guard: Fx::from_raw(10236) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 126, spread: Fx::from_raw(131072) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 3, carry: 3, long_head: 2, jaw: 3, horns: 2, horn_len: 1, horn_rise: 0, horn_out: 2, tusks: 2, tusk_curve: 0, spines: 0, spine_height: 1, beak: 0, flesh: true },
    },
    // large/scavenge/ranged | large, sharp-eyed, feels the floor, six-legged, hunched, rear high, a sail on its back, long tail, hooves, armoured, spits, eats the fallen | threat 0.803 total 0.806
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24494), girth: Fx::from_raw(38139) }),
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15807), girth: Fx::from_raw(38677) }),
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27840), girth: Fx::from_raw(44558) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
        sliders: Sliders { size: Fx::from_raw(35076), mass: Fx::from_raw(44061), pitch: Fx::from_raw(25337), speed: Fx::from_raw(26111), reaction: Fx::from_raw(31203), aggression: Fx::from_raw(42811), tempo: Fx::from_raw(17453), guard: Fx::from_raw(8065) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 0, carry: 1, long_head: 2, jaw: 2, horns: 2, horn_len: 1, horn_rise: 3, horn_out: 2, tusks: 3, tusk_curve: 2, spines: 0, spine_height: 3, beak: 2, flesh: true },
    },
    // large/scavenge/charge | large, sharp-eyed, feels the floor, six-legged, hunched, rear high, a sail on its back, long tail, hooves, armoured, eats the fallen | threat 0.784 total 0.797
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24652), girth: Fx::from_raw(40462) }),
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16917), girth: Fx::from_raw(35345) }),
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25049), girth: Fx::from_raw(42364) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
        sliders: Sliders { size: Fx::from_raw(34997), mass: Fx::from_raw(44270), pitch: Fx::from_raw(25776), speed: Fx::from_raw(23487), reaction: Fx::from_raw(30490), aggression: Fx::from_raw(47001), tempo: Fx::from_raw(18655), guard: Fx::from_raw(11422) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 0, hump: 3, carry: 0, long_head: 2, jaw: 2, horns: 2, horn_len: 1, horn_rise: 3, horn_out: 2, tusks: 3, tusk_curve: 2, spines: 0, spine_height: 3, beak: 2, flesh: true },
    },
    // medium/scavenge/charge | medium, sharp-eyed, sees only what moves, hears you move, follows scent, six-legged, head high on a long neck, long tail, eats the fallen | threat 0.828 total 0.787
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(27801), girth: Fx::from_raw(30993) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14901), girth: Fx::from_raw(31357) }),
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24755), girth: Fx::from_raw(33716) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(27537), mass: Fx::from_raw(31309), pitch: Fx::from_raw(2434), speed: Fx::from_raw(43133), reaction: Fx::from_raw(29727), aggression: Fx::from_raw(34845), tempo: Fx::from_raw(41507), guard: Fx::from_raw(12804) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 1, long_head: 2, jaw: 3, horns: 2, horn_len: 3, horn_rise: 1, horn_out: 2, tusks: 3, tusk_curve: 3, spines: 4, spine_height: 3, beak: 2, flesh: true },
    },
    // small/hunt/flees | small, sharp-eyed, sees only what moves, six-legged, head high on a long neck, long tail, armoured, bolts with its herd | threat 0.737 total 0.772
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(23695), girth: Fx::from_raw(29896) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14066), girth: Fx::from_raw(39659) }),
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23935), girth: Fx::from_raw(33918) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(10432), mass: Fx::from_raw(28766), pitch: Fx::from_raw(1378), speed: Fx::from_raw(47560), reaction: Fx::from_raw(41580), aggression: Fx::from_raw(46032), tempo: Fx::from_raw(45446), guard: Fx::from_raw(9681) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 0, carry: 2, long_head: 1, jaw: 3, horns: 2, horn_len: 2, horn_rise: 0, horn_out: 3, tusks: 3, tusk_curve: 1, spines: 4, spine_height: 3, beak: 3, flesh: true },
    },
    // medium/graze/swarm | medium, a swarm of 87, sharp-eyed, follows scent, six-legged, long tail, lies in wait | threat 0.647 total 0.771
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(22611), girth: Fx::from_raw(36283) }),
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15791), girth: Fx::from_raw(37315) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22962), girth: Fx::from_raw(32300) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(17543), mass: Fx::from_raw(34407), pitch: Fx::from_raw(2575), speed: Fx::from_raw(44425), reaction: Fx::from_raw(37743), aggression: Fx::from_raw(18579), tempo: Fx::from_raw(46694), guard: Fx::from_raw(0) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 87, spread: Fx::from_raw(327680) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 0, carry: 3, long_head: 0, jaw: 0, horns: 2, horn_len: 2, horn_rise: 2, horn_out: 3, tusks: 2, tusk_curve: 0, spines: 0, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/hunt/armour | huge, sharp-eyed, sees only what moves, six-legged, hooves, armoured, drawn to light | threat 0.649 total 0.732
    Genome {
        stance: Stance::Upright, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20563), girth: Fx::from_raw(39737) }),
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(18658), girth: Fx::from_raw(30185) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(15421), girth: Fx::from_raw(13477) }),
        ],
        minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Burden },
        sliders: Sliders { size: Fx::from_raw(45366), mass: Fx::from_raw(41960), pitch: Fx::from_raw(44850), speed: Fx::from_raw(36486), reaction: Fx::from_raw(49731), aggression: Fx::from_raw(30193), tempo: Fx::from_raw(35399), guard: Fx::from_raw(49046) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 3, hump: 2, carry: 0, long_head: 0, jaw: 2, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 3, spine_height: 0, beak: 0, flesh: true },
    },
    // huge/graze/armour | huge, six-legged, broad, hooves, armoured, guards a den | threat 0.655 total 0.714
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21508), girth: Fx::from_raw(42414) }),
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(14525), girth: Fx::from_raw(36289) }),
            None,
            Some(LimbPair { role: Role::Both, build: Build::Raptorial, tip: Tip::Hoof, length: Fx::from_raw(21614), girth: Fx::from_raw(29187) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Burden },
        sliders: Sliders { size: Fx::from_raw(60612), mass: Fx::from_raw(46238), pitch: Fx::from_raw(9454), speed: Fx::from_raw(19476), reaction: Fx::from_raw(10790), aggression: Fx::from_raw(15856), tempo: Fx::from_raw(30774), guard: Fx::from_raw(45342) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Perfect, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(983040), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 2, carry: 0, long_head: 1, jaw: 0, horns: 1, horn_len: 2, horn_rise: 0, horn_out: 1, tusks: 3, tusk_curve: 3, spines: 0, spine_height: 3, beak: 0, flesh: true },
    },
    // large/scavenge/armour | large, blind, four-legged, broad, head high on a long neck, a frill behind the head, armoured, eats the fallen | threat 0.770 total 0.710
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(21807), girth: Fx::from_raw(27758) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(15424), girth: Fx::from_raw(35562) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36178), mass: Fx::from_raw(43785), pitch: Fx::from_raw(9930), speed: Fx::from_raw(30751), reaction: Fx::from_raw(26631), aggression: Fx::from_raw(17522), tempo: Fx::from_raw(43162), guard: Fx::from_raw(34997) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::None, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 1, carry: 1, long_head: 0, jaw: 2, horns: 2, horn_len: 2, horn_rise: 0, horn_out: 3, tusks: 3, tusk_curve: 1, spines: 4, spine_height: 0, beak: 2, flesh: true },
    },
    // huge/scavenge/armour | huge, sharp-eyed, six-legged, hooves, armoured, eats the fallen, drawn to light | threat 0.621 total 0.706
    Genome {
        stance: Stance::Upright, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21852), girth: Fx::from_raw(35813) }),
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(16554), girth: Fx::from_raw(33874) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(19443), girth: Fx::from_raw(19099) }),
        ],
        minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Burden },
        sliders: Sliders { size: Fx::from_raw(46309), mass: Fx::from_raw(39665), pitch: Fx::from_raw(35999), speed: Fx::from_raw(40114), reaction: Fx::from_raw(44443), aggression: Fx::from_raw(29550), tempo: Fx::from_raw(36383), guard: Fx::from_raw(49832) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 1, hump: 3, carry: 0, long_head: 0, jaw: 2, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 5, spine_height: 1, beak: 0, flesh: true },
    },
    // huge/browse/armour | huge, six-legged, broad, head high on a long neck, hooves, armoured | threat 0.588 total 0.678
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21362), girth: Fx::from_raw(39881) }),
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(17704), girth: Fx::from_raw(35844) }),
            None,
            Some(LimbPair { role: Role::Both, build: Build::Raptorial, tip: Tip::Hoof, length: Fx::from_raw(24934), girth: Fx::from_raw(30622) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Burden },
        sliders: Sliders { size: Fx::from_raw(60218), mass: Fx::from_raw(48334), pitch: Fx::from_raw(9427), speed: Fx::from_raw(20487), reaction: Fx::from_raw(8985), aggression: Fx::from_raw(16888), tempo: Fx::from_raw(31312), guard: Fx::from_raw(47165) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Perfect, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace { narrow: 2, hump: 2, carry: 0, long_head: 1, jaw: 0, horns: 0, horn_len: 0, horn_rise: 0, horn_out: 0, tusks: 0, tusk_curve: 0, spines: 3, spine_height: 3, beak: 0, flesh: true },
    },
];
