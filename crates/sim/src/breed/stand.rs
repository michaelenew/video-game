//! **DEV TOOL**: stand any body of the generator's on open ground (`docs/world/creatures/generator/contact-sheet-how.md`,
//! `scripts/stand-line-up.sh`). The generator's fresh bodies for the dev
//! knobs `BredStand` (they use the first hunt's kinds' slots underneath): seeds 11, 22 and 33,
//! six each as `breedcheck truescale <seed> 3000 6 5` makes them, each brought to
//! five metres by its size slider alone. Written by `breedcheck truescale picks`.

use super::{
    Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, Lean, LimbPair,
    Magic, Medium, Menace, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance,
    Swarm, Tail, TailTip, Tip,
};
use crate::fixed::Fx;

#[rustfmt::skip]
pub const FRESH: [Genome; 18] = [
    // F11.0 tiny, a swarm of 94, short-sighted, sees only what moves, follows scent, four-legged, long tail, eats the fallen, shuns light
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(20356), girth: Fx::from_raw(24498) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26266), girth: Fx::from_raw(29341) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(28795), pitch: Fx::from_raw(1075), speed: Fx::from_raw(47275), reaction: Fx::from_raw(42657), aggression: Fx::from_raw(52903), tempo: Fx::from_raw(46969), guard: Fx::from_raw(5010) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Poor, dark: false, motion: true, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: true, swarm: Swarm { count: 94, spread: Fx::from_raw(196608) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F11.1 small, sharp-eyed, follows scent, two-legged, hunched, rear high, long tail, flies, eats the fallen, bolts with its herd
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(55704), girth: Fx::from_raw(18864) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25209), girth: Fx::from_raw(27975) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(20769), pitch: Fx::from_raw(21844), speed: Fx::from_raw(45728), reaction: Fx::from_raw(38521), aggression: Fx::from_raw(42405), tempo: Fx::from_raw(45478), guard: Fx::from_raw(3079) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F11.2 huge, sees in the dark, eight-legged, long-legged, eats the fallen
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51859), girth: Fx::from_raw(5944) }),
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(53242), girth: Fx::from_raw(7346) }),
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48070), girth: Fx::from_raw(5177) }),
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(53113), girth: Fx::from_raw(3661) }),
        ],
        minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(34880), pitch: Fx::from_raw(0), speed: Fx::from_raw(20368), reaction: Fx::from_raw(33875), aggression: Fx::from_raw(33712), tempo: Fx::from_raw(20946), guard: Fx::from_raw(5455) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F11.3 small, sharp-eyed, hears you move, follows scent, four-legged, talons, glows
    Genome {
        stance: Stance::Level, head: HeadKind::Merged,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(28635), girth: Fx::from_raw(33951) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(29854), girth: Fx::from_raw(28690) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(25874), pitch: Fx::from_raw(800), speed: Fx::from_raw(36831), reaction: Fx::from_raw(27390), aggression: Fx::from_raw(17397), tempo: Fx::from_raw(44960), guard: Fx::from_raw(32878) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(39620), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F11.4 large, sharp-eyed, hears you move, follows scent, limbless, eats the fallen, bolts with its herd
    Genome {
        stance: Stance::Limbless, head: HeadKind::Merged,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            None,
            None,
            None,
            None,
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(32626), pitch: Fx::from_raw(0), speed: Fx::from_raw(39855), reaction: Fx::from_raw(26656), aggression: Fx::from_raw(39232), tempo: Fx::from_raw(51252), guard: Fx::from_raw(5642) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F11.5 medium, sharp-eyed, follows scent, four-legged, head high on a long neck, blade tail, lies in wait, guards a den
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(31192), girth: Fx::from_raw(25147) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27624), girth: Fx::from_raw(31940) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(32483), pitch: Fx::from_raw(330), speed: Fx::from_raw(47193), reaction: Fx::from_raw(35365), aggression: Fx::from_raw(23438), tempo: Fx::from_raw(45407), guard: Fx::from_raw(15130) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(262144), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F22.0 tiny, a swarm of 50, blind, feels the floor, hears you move, 3 legged segments, long-legged, hooves, swims and wades, spits, eats the fallen, shuns light
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Merged,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(44464), girth: Fx::from_raw(8070) }),
            None,
            None,
            None,
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(39624), pitch: Fx::from_raw(5272), speed: Fx::from_raw(23648), reaction: Fx::from_raw(28704), aggression: Fx::from_raw(39286), tempo: Fx::from_raw(32772), guard: Fx::from_raw(4460) },
        form: Form { trunk: 3, burrow: Burrow::Never, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::None, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: true, swarm: Swarm { count: 50, spread: Fx::from_raw(131072) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F22.1 large, sharp-eyed, sees only what moves, feels the floor, follows scent, six-legged, long-legged, a frill behind the head, swims and wades, lies in wait, guards a den, drawn to light
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43688), girth: Fx::from_raw(10962) }),
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52875), girth: Fx::from_raw(6421) }),
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48820), girth: Fx::from_raw(5062) }),
            None,
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(37708), pitch: Fx::from_raw(4665), speed: Fx::from_raw(20337), reaction: Fx::from_raw(35311), aggression: Fx::from_raw(37522), tempo: Fx::from_raw(33786), guard: Fx::from_raw(4077) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(524288), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F22.2 large, sees in the dark, sees only what moves, four-legged, a sail on its back, long tail, hooves, shuns light
    Genome {
        stance: Stance::Level, head: HeadKind::Low,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24951), girth: Fx::from_raw(37794) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23779), girth: Fx::from_raw(39159) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(45863), pitch: Fx::from_raw(0), speed: Fx::from_raw(45177), reaction: Fx::from_raw(17024), aggression: Fx::from_raw(28977), tempo: Fx::from_raw(19730), guard: Fx::from_raw(14895) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F22.3 large, sees in the dark, hears you move, follows scent, six-legged, long-legged, long tail, spits, lies in wait
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41516), girth: Fx::from_raw(12817) }),
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42933), girth: Fx::from_raw(13532) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42198), girth: Fx::from_raw(11795) }),
        ],
        minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(29056), pitch: Fx::from_raw(851), speed: Fx::from_raw(22764), reaction: Fx::from_raw(41704), aggression: Fx::from_raw(36676), tempo: Fx::from_raw(42640), guard: Fx::from_raw(0) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F22.4 large, sees in the dark, four-legged, blade tail, glows, drawn to light
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: true, abdomen: false, tail: Tail::Raised },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(28076), girth: Fx::from_raw(28802) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(34782), girth: Fx::from_raw(32556) }),
        ],
        minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(27846), pitch: Fx::from_raw(778), speed: Fx::from_raw(52701), reaction: Fx::from_raw(42449), aggression: Fx::from_raw(30216), tempo: Fx::from_raw(46018), guard: Fx::from_raw(8210) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(32291), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F22.5 medium, sharp-eyed, hears you move, follows scent, a sail on its back, long tail, limbless, swims and wades, guards a den
    Genome {
        stance: Stance::Limbless, head: HeadKind::Merged,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            None,
            None,
            None,
            None,
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sail },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(28141), pitch: Fx::from_raw(0), speed: Fx::from_raw(46918), reaction: Fx::from_raw(28235), aggression: Fx::from_raw(46712), tempo: Fx::from_raw(50848), guard: Fx::from_raw(8215) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(786432), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F33.0 medium, sharp-eyed, sees only what moves, feels the floor, four-legged, long tail, sucker feet, clings to walls and roof, drops on prey
    Genome {
        stance: Stance::Level, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(24890), girth: Fx::from_raw(22450) }),
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Sucker, length: Fx::from_raw(28691), girth: Fx::from_raw(27245) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(31452), pitch: Fx::from_raw(0), speed: Fx::from_raw(48296), reaction: Fx::from_raw(27545), aggression: Fx::from_raw(41926), tempo: Fx::from_raw(44015), guard: Fx::from_raw(25290) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F33.1 large, club tail, tunnels, swims and wades, lies in wait
    Genome {
        stance: Stance::Limbless, head: HeadKind::Merged,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
        limbs: [
            None,
            None,
            None,
            None,
        ],
        minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Club, hide: Hide::Skin, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(23104), pitch: Fx::from_raw(0), speed: Fx::from_raw(40083), reaction: Fx::from_raw(28991), aggression: Fx::from_raw(43821), tempo: Fx::from_raw(44037), guard: Fx::from_raw(16890) },
        form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Perfect, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F33.2 small, sees in the dark, six-legged, long-legged, guards a den, eats the fallen
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Forward,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
        limbs: [
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49073), girth: Fx::from_raw(10193) }),
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45728), girth: Fx::from_raw(4403) }),
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45538), girth: Fx::from_raw(5511) }),
        ],
        minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(37726), pitch: Fx::from_raw(2892), speed: Fx::from_raw(20200), reaction: Fx::from_raw(33030), aggression: Fx::from_raw(35389), tempo: Fx::from_raw(19034), guard: Fx::from_raw(16602) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(720896), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F33.3 huge, sees in the dark, follows scent, six-legged, long-legged, long tail, talons, lies in wait, drawn to light
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Merged,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::Raised },
        limbs: [
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45336), girth: Fx::from_raw(6222) }),
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(46998), girth: Fx::from_raw(6962) }),
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50262), girth: Fx::from_raw(5330) }),
        ],
        minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(38025), pitch: Fx::from_raw(2295), speed: Fx::from_raw(20373), reaction: Fx::from_raw(26148), aggression: Fx::from_raw(16743), tempo: Fx::from_raw(33268), guard: Fx::from_raw(20102) },
        form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F33.4 huge, sees in the dark, hears you move, follows scent, 2 legged segments, low and flat, talons, eats the fallen, bolts with its herd
    Genome {
        stance: Stance::Lowslung, head: HeadKind::Merged,
        segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
        limbs: [
            None,
            None,
            None,
            Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(22148), girth: Fx::from_raw(23475) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(21200), pitch: Fx::from_raw(24344), speed: Fx::from_raw(41571), reaction: Fx::from_raw(37978), aggression: Fx::from_raw(38507), tempo: Fx::from_raw(45827), guard: Fx::from_raw(4939) },
        form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
    // F33.5 huge, sees in the dark, four-legged, a frill behind the head, club tail, hooves, armoured
    Genome {
        stance: Stance::Level, head: HeadKind::Raised,
        segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
        limbs: [
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25531), girth: Fx::from_raw(40675) }),
            None,
            None,
            Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22365), girth: Fx::from_raw(43925) }),
        ],
        minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Ridge },
        sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(49131), pitch: Fx::from_raw(202), speed: Fx::from_raw(21167), reaction: Fx::from_raw(29022), aggression: Fx::from_raw(36537), tempo: Fx::from_raw(19991), guard: Fx::from_raw(2427) },
        form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
        mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
        organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
        menace: Menace::NONE,
    },
];

/// Which pick a kind shows, from its Oven knob: `0` none, `1` to `33` the
/// Underfall's rows U00 to U32, `34` to `51` the fresh bodies F11.0 to F33.5.
pub fn pick_of(kind: usize) -> i32 {
    use super::homes;
    use crate::tuning;
    if kind == homes::FIRST_HUNT {
        tuning::bred_stand()
    } else if let Some(i) = homes::first_small_index(kind) {
        tuning::bred_stand_slot(i)
    } else {
        0
    }
}

/// A genome brought to `metres` long by its size slider alone.
fn at_length(g: &Genome, metres: i32) -> Genome {
    let (mut lo, mut hi) = (0i32, 65536i32);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if super::build::length_m(Fx::from_raw(mid)) < Fx::from_int(metres) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let mut g = *g;
    g.sliders.size = Fx::from_raw(hi);
    g
}

/// **A front-heavy charger** (`BredFrontHeavy`): a frilled body stood for a
/// picture has large shoulders and smaller hind legs, as a buffalo or a digger
/// does: the fore pairs a quarter stouter, the hind pairs a sixth shorter and a
/// quarter lighter, and a hump of two (shoulders high, the back sloping to the
/// hips). Every genome it is made of already has these genes; this sets them.
fn front_heavy(g: &Genome) -> Genome {
    let k = crate::tuning::bred_front_heavy();
    if k == Fx::ZERO || g.minors.crown != super::Crown::Frill {
        return *g;
    }
    let mut g = *g;
    for (i, pair) in g.limbs.iter_mut().enumerate() {
        let Some(p) = pair else { continue };
        if i < 2 {
            p.girth = p.girth.mul(Fx::ONE.add(k.mul(Fx::ratio(1, 4))));
        } else {
            p.length = p.length.mul(Fx::ONE.sub(k.mul(Fx::ratio(1, 6))));
            p.girth = p.girth.mul(Fx::ONE.sub(k.mul(Fx::ratio(1, 4))));
        }
    }
    g.menace.hump = g.menace.hump.max(2);
    g
}

/// Every pick, built once.
fn all() -> &'static [Genome] {
    static ALL: std::sync::OnceLock<Vec<Genome>> = std::sync::OnceLock::new();
    crate::lazy::table(&ALL, || picks().iter().map(front_heavy).collect())
}

/// The picks as they were drawn, before any look is set on them: what a coat is
/// worked out from, so a body that gets a new look gene keeps its colour.
fn raw() -> &'static [Genome] {
    static RAW: std::sync::OnceLock<Vec<Genome>> = std::sync::OnceLock::new();
    crate::lazy::table(&RAW, picks)
}

fn picks() -> Vec<Genome> {
    {
        let mut v: Vec<Genome> = Vec::new();
        for (i, e) in super::bred::TABLE.iter().enumerate() {
            if e.place == 0 && e.name.is_empty() && i < super::world::KINDS {
                let metres = crate::tuning::bred_stand_length();
                v.push(if metres > 0 {
                    at_length(&e.genome, metres)
                } else {
                    e.genome
                });
            }
        }
        // The fresh bodies are written at five metres; another length is by the slider.
        let metres = crate::tuning::bred_stand_length();
        v.extend(
            FRESH
                .iter()
                .map(|g| if metres > 0 { at_length(g, metres) } else { *g }),
        );
        v.extend(
            super::bred_surface::SURFACE_TABLE
                .iter()
                .map(|g| if metres > 0 { at_length(g, metres) } else { *g }),
        );
        v
    }
}

/// The genome a kind shows if it has a pick.
pub fn genome_for(kind: usize) -> Option<&'static Genome> {
    let n = pick_of(kind);
    (n > 0).then(|| all().get(n as usize - 1)).flatten()
}

/// The genome a kind shows if it has a pick, as drawn (its coat's key).
pub fn raw_for(kind: usize) -> Option<&'static Genome> {
    let n = pick_of(kind);
    (n > 0).then(|| raw().get(n as usize - 1)).flatten()
}
