//! **The challenge courses**, as tables (`crate::targets`): where each target
//! stands, how big, what breaks it and in which wave. Level data, in
//! centimetres, in the yard (`arena::yard`).

mod blood;
mod dual;
mod elementalist;
mod kit;
mod reaver;

use crate::class::Class;
use crate::targets::{Click, Course, Mark, Target, Use};

/// **The hunter's time** is the good scripted player's, this many hundredths
/// of it: slower, so that a second or third human try beats it.
pub const HUNTER_PERCENT: u32 = 150;

const SWORD: Mark = Mark::of(Click::Left, Use::Any);
const SWORD_AIR: Mark = Mark::of(Click::Left, Use::Air);
const HAMMER: Mark = Mark::of(Click::Middle, Use::Any);
const HAMMER_HELD: Mark = Mark::of(Click::Middle, Use::Held);
const SPEAR: Mark = Mark::of(Click::Right, Use::Any);
const SPEAR_UP: Mark = Mark::of(Click::Right, Use::Takeoff);

/// A plain target: one blow of `mark`.
const fn one(mark: &'static [Mark], x: i32, y: i32, z: i32) -> Target {
    Target {
        at: [x, y, z],
        size: [80, 120],
        marks: mark,
        blows: 1,
        mend: 0,
        wave: 0,
    }
}

const fn heavy(x: i32, z: i32) -> Target {
    Target {
        at: [x, 0, z],
        size: [120, 150],
        marks: &[HAMMER],
        blows: 3,
        mend: 0,
        wave: 0,
    }
}

/// One of the hammer's cluster: small, held hammer only, up after the heavy.
const fn stud(x: i32, z: i32) -> Target {
    Target {
        at: [x, 0, z],
        size: [60, 70],
        marks: &[HAMMER_HELD],
        blows: 1,
        mend: 0,
        wave: 1,
    }
}

const fn mending(x: i32, z: i32) -> Target {
    Target {
        at: [x, 0, z],
        size: [110, 150],
        marks: &[SWORD, SWORD, HAMMER],
        blows: 3,
        mend: MEND,
        wave: 0,
    }
}

/// Frames a mending one waits for the next blow.
const MEND: u16 = 80;

pub static COURSES: [Course; 20] = [
    Course {
        slug: "sword",
        name: "The sword",
        class: Class::Champion,
        line: "Left click: the sword. Jump for the high ones.",
        start: (-2500, 0),
        face: (0, 0),
        targets: &[
            one(&[SWORD], -1500, 0, -300),
            one(&[SWORD], -1150, 0, 250),
            one(&[SWORD_AIR], -1000, 320, -350),
            one(&[SWORD], -800, 0, -250),
            one(&[SWORD_AIR], -650, 340, 150),
            one(&[SWORD], -950, 0, 550),
        ],
        measured: 274,
    },
    Course {
        slug: "hammer",
        name: "The hammer",
        class: Class::Champion,
        line: "Middle click: the hammer. Hold it to break all the small ones.",
        start: (-2500, 0),
        face: (0, 0),
        targets: &[
            heavy(-1600, -550),
            heavy(-800, 500),
            heavy(100, -350),
            stud(900, -150),
            stud(1150, 100),
            stud(950, 250),
            stud(1200, -200),
        ],
        measured: 547,
    },
    Course {
        slug: "spear",
        name: "The spear",
        class: Class::Champion,
        line: "Right click: the spear. Space and right click, for the high one.",
        start: (-2500, 0),
        face: (0, 0),
        targets: &[
            one(&[SPEAR], -1800, 40, 0),
            one(&[SPEAR], -1680, 40, 0),
            one(&[SPEAR], -1560, 40, 0),
            one(&[SPEAR_UP], -200, 550, -350),
            one(&[SPEAR], 2100, 0, 250),
        ],
        measured: 217,
    },
    Course {
        slug: "together",
        name: "All three",
        class: Class::Champion,
        line: "Sword, sword, hammer, without stopping. Then the order shown.",
        start: (-2500, 0),
        face: (0, 0),
        targets: &[
            mending(-1700, -200),
            mending(-750, 450),
            Target {
                at: [0, 0, -300],
                size: [110, 150],
                marks: &[SPEAR, HAMMER, SWORD],
                blows: 3,
                mend: 0,
                wave: 0,
            },
            mending(850, 150),
            one(&[SPEAR], 2100, 0, -300),
        ],
        measured: 402,
    },
    reaver::REAVE,
    reaver::TUMBLE,
    reaver::SHADOW,
    reaver::TOGETHER,
    elementalist::STONE,
    elementalist::FIRE,
    elementalist::WIND,
    elementalist::TOGETHER,
    blood::HAND,
    blood::SPIKE,
    blood::SCYTHE,
    blood::TOGETHER,
    dual::DARK,
    dual::LIGHT,
    dual::CHAIN,
    dual::TOGETHER,
];
