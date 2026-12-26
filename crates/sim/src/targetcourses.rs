//! **The challenge courses**, as tables (`crate::targets`): where each target
//! stands, how big, what breaks it and in which wave. Level data, in
//! centimetres, in the yard (`arena::yard`).

use crate::class::Class;
use crate::targets::{Click, Course, Fail, Mark, Section, Target, Use};

/// **The hunter's time** is the good scripted player's, this many hundredths
/// of it: slower, so that a second or third human try beats it.
pub const HUNTER_PERCENT: u32 = 150;

const SWORD: Mark = Mark::of(Click::Left, Use::Any);
const SWORD_AIR: Mark = Mark::of(Click::Left, Use::Air);
const SWORD_BEAT: Mark = Mark::of(Click::Left, Use::Beat);
const HAMMER: Mark = Mark::of(Click::Middle, Use::Any);
const HAMMER_HELD: Mark = Mark::of(Click::Middle, Use::Held);
const SPEAR: Mark = Mark::of(Click::Right, Use::Any);
const SPEAR_UP: Mark = Mark::of(Click::Right, Use::Takeoff);

/// A plain target: one blow of `mark`, in wave `wave`.
const fn one(mark: &'static [Mark], x: i32, y: i32, z: i32, wave: u8) -> Target {
    Target {
        at: [x, y, z],
        size: [80, 120],
        marks: mark,
        blows: 1,
        mend: 0,
        wave,
    }
}

/// A post that takes its marks in turn, a blow each.
const fn post(marks: &'static [Mark], x: i32, z: i32, wave: u8) -> Target {
    Target {
        at: [x, 0, z],
        size: [110, 150],
        marks,
        blows: marks.len() as u8,
        mend: 0,
        wave,
    }
}

/// Three hammer blows.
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

/// One of the hammer's cluster: small, held hammer only.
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

pub static COURSES: [Course; 4] = [
    Course {
        slug: "sword",
        name: "The sword",
        class: Class::Champion,
        line: "Left click: the sword.",
        start: (-2500, 0),
        face: (0, 0),
        targets: &[
            one(&[SWORD], -1500, 0, -300, 0),
            one(&[SWORD], -1150, 0, 250, 0),
            one(&[SWORD_AIR], -1000, 320, -350, 0),
            one(&[SWORD], -800, 0, -250, 0),
            post(&[SWORD, SWORD_BEAT, SWORD_BEAT], -200, 0, 1),
            post(&[SWORD, SWORD_BEAT, SWORD_BEAT], 250, 150, 1),
        ],
        sections: &[
            // The gentlest thing in the game: nothing here can fail.
            Section {
                at: (-2500, 0),
                face: (0, 0),
                line: "Left click: the sword. Jump for the high one.",
                fails: &[],
            },
            Section {
                at: (-600, 0),
                face: (0, 0),
                line: "Cut again as the bar reaches the gold: on the beat.",
                fails: &[Fail::Slow(360)],
            },
        ],
        measured: 0,
    },
    Course {
        slug: "hammer",
        name: "The hammer",
        class: Class::Champion,
        line: "Middle click: the hammer.",
        start: (-2500, 0),
        face: (0, 0),
        targets: &[
            heavy(-1600, -550),
            heavy(-800, 500),
            stud(300, -90),
            stud(420, 40),
            stud(300, 150),
            stud(180, 30),
        ],
        sections: &[
            Section {
                at: (-2500, 0),
                face: (0, 0),
                line: "Middle click: the hammer. Three blows each.",
                fails: &[],
            },
            Section {
                at: (-300, 0),
                face: (300, 0),
                line: "Hold middle click: all four with one slam.",
                fails: &[Fail::Slow(30)],
            },
        ],
        measured: 0,
    },
    Course {
        slug: "spear",
        name: "The spear",
        class: Class::Champion,
        line: "Right click: the spear.",
        start: (-2500, 0),
        face: (0, 0),
        targets: &[
            one(&[SPEAR], -1800, 40, 0, 0),
            one(&[SPEAR], -1680, 40, 0, 0),
            one(&[SPEAR], -1560, 40, 0, 0),
            one(&[Mark::WRONG], -1680, 40, 170, 0),
            one(&[SPEAR_UP], -200, 550, -350, 1),
            one(&[SPEAR], 2100, 0, 250, 1),
        ],
        sections: &[
            Section {
                at: (-2500, 0),
                face: (0, 0),
                line: "Right click: the spear. Thread them; leave the crossed one.",
                fails: &[],
            },
            Section {
                at: (-1100, 0),
                face: (0, 0),
                line: "Space and right click leaps to the high one.",
                fails: &[],
            },
        ],
        measured: 0,
    },
    Course {
        slug: "together",
        name: "All three",
        class: Class::Champion,
        line: "Any weapon, at any place in the string.",
        start: (-2500, 0),
        face: (0, 0),
        targets: &[
            post(&[SWORD, SWORD, HAMMER], -1700, -200, 0),
            post(&[SPEAR, HAMMER, SWORD], -700, 300, 1),
            post(&[HAMMER, SPEAR, SWORD], 300, -200, 2),
        ],
        sections: &[
            Section {
                at: (-2500, 0),
                face: (-1700, -200),
                line: "Sword, sword, hammer, without stopping.",
                fails: &[Fail::Slow(180)],
            },
            Section {
                at: (-1300, 0),
                face: (-700, 300),
                line: "Spear, hammer, sword, without stopping.",
                fails: &[Fail::Slow(180)],
            },
            Section {
                at: (-300, 0),
                face: (300, -200),
                line: "Hammer, spear, sword, without stopping.",
                fails: &[Fail::Slow(180)],
            },
        ],
        measured: 0,
    },
];
