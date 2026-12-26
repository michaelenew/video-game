//! **The challenge courses**, as tables (`crate::targets`): where each target
//! stands, how big, what breaks it and in which wave. Level data, in
//! centimetres, in the yard (`arena::yard`).

use crate::class::Class;
use crate::targets::{Click, Course, Mark, Target, Use};

/// **The hunter's time** is the good scripted player's, this many hundredths
/// of it: slower, so that a second or third human try beats it.
pub const HUNTER_PERCENT: u32 = 130;

const SWORD: Mark = Mark::of(Click::Left, Use::Any);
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

pub static COURSES: [Course; 4] = [
    Course {
        slug: "sword",
        name: "The sword",
        class: Class::Champion,
        line: "Left click: the sword. Jump for the high ones.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[SWORD], -1900, 0, 0),
            one(&[SWORD], -1650, 0, -220),
            one(&[SWORD], -1650, 0, 220),
            one(&[SWORD], -1400, 260, 0),
            one(&[SWORD], -1150, 0, -150),
            one(&[SWORD], -900, 300, 150),
        ],
        measured: 600,
    },
    Course {
        slug: "hammer",
        name: "The hammer",
        class: Class::Champion,
        line: "Middle click: the hammer, three blows. Hold it for a ring.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            Target {
                at: [-1900, 0, -100],
                size: [120, 150],
                marks: &[HAMMER],
                blows: 3,
                mend: 0,
                wave: 0,
            },
            Target {
                at: [-1500, 0, 450],
                size: [120, 150],
                marks: &[HAMMER],
                blows: 3,
                mend: 0,
                wave: 0,
            },
            Target {
                at: [-800, 0, -200],
                size: [120, 150],
                marks: &[HAMMER],
                blows: 3,
                mend: 0,
                wave: 0,
            },
            Target {
                at: [-150, 0, 200],
                size: [60, 70],
                marks: &[HAMMER_HELD],
                blows: 1,
                mend: 0,
                wave: 0,
            },
            Target {
                at: [150, 0, 450],
                size: [60, 70],
                marks: &[HAMMER_HELD],
                blows: 1,
                mend: 0,
                wave: 0,
            },
            Target {
                at: [250, 0, 0],
                size: [60, 70],
                marks: &[HAMMER_HELD],
                blows: 1,
                mend: 0,
                wave: 0,
            },
            Target {
                at: [-50, 0, -200],
                size: [60, 70],
                marks: &[HAMMER_HELD],
                blows: 1,
                mend: 0,
                wave: 0,
            },
        ],
        measured: 900,
    },
    Course {
        slug: "spear",
        name: "The spear",
        class: Class::Champion,
        line: "Right click: the spear. Jump and right click reaches high.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[SPEAR], -1800, 40, 0),
            one(&[SPEAR], -1690, 40, 0),
            one(&[SPEAR], -1580, 40, 0),
            one(&[SPEAR], 2200, 0, 300),
            one(&[SPEAR_UP], -600, 420, -200),
        ],
        measured: 700,
    },
    Course {
        slug: "together",
        name: "All three",
        class: Class::Champion,
        line: "Sword, sword, hammer, without stopping. Then in the order shown.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            Target {
                at: [-1900, 0, 0],
                size: [110, 150],
                marks: &[SWORD, SWORD, HAMMER],
                blows: 3,
                mend: 75,
                wave: 0,
            },
            Target {
                at: [-1200, 0, -450],
                size: [110, 150],
                marks: &[SWORD, SWORD, HAMMER],
                blows: 3,
                mend: 75,
                wave: 0,
            },
            Target {
                at: [-550, 0, 250],
                size: [110, 150],
                marks: &[SPEAR, HAMMER, SWORD],
                blows: 3,
                mend: 0,
                wave: 0,
            },
            one(&[SPEAR], 2200, 0, 200),
        ],
        measured: 700,
    },
];
