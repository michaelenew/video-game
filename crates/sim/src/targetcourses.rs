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
        at: [x, 40, z],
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
        at: [x, 40, z],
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
            one(&[SWORD], -1950, 70, -150, 0),
            one(&[SWORD], -1600, 70, 180, 0),
            one(&[SWORD_AIR], -1300, 320, -150, 0),
            one(&[SWORD], -1050, 70, 150, 0),
            one(&[SWORD_AIR], -850, 340, -120, 0),
            one(&[SWORD], -650, 70, 80, 0),
            post(&[SWORD, SWORD_BEAT, SWORD_BEAT], -150, -60, 1),
            post(&[SWORD, SWORD_BEAT, SWORD_BEAT], 250, 110, 1),
        ],
        sections: &[
            // The gentlest thing in the game: nothing here can fail.
            Section {
                at: (-2500, 0),
                face: (0, 0),
                line: "Left click: the sword. Jump for the high ones.",
                why: "",
                fails: &[],
            },
            Section {
                at: (-600, 0),
                face: (0, 0),
                line: "Cut again as the bar reaches the gold: on the beat.",
                why: "A press on the beat hits harder and leaves you ready sooner. Pressing early costs you time.",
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
            heavy(-1900, -180),
            heavy(-1400, 200),
            heavy(-950, -100),
            stud(-250, -90),
            stud(-130, 40),
            stud(-250, 150),
            stud(-370, 30),
        ],
        sections: &[
            Section {
                at: (-2500, 0),
                face: (0, 0),
                line: "Middle click: the hammer. Three blows each.",
                why: "",
                fails: &[],
            },
            Section {
                at: (-850, 0),
                face: (-250, 30),
                line: "Hold middle click: all four with one slam.",
                why: "Held, the hammer breaks the ground in a ring, so one slam can take a whole crowd.",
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
            one(&[SPEAR], -1900, 70, 0, 0),
            one(&[SPEAR], -1780, 70, 0, 0),
            one(&[SPEAR], -1660, 70, 0, 0),
            one(&[Mark::WRONG], -1780, 70, 170, 0),
            one(&[SPEAR_UP], -600, 500, -150, 1),
            one(&[SPEAR], 1500, 70, 150, 1),
        ],
        sections: &[
            Section {
                at: (-2500, 0),
                face: (0, 0),
                line: "Right click: the spear. Leave the crossed one.",
                why: "The spear is long and narrow: it takes what is in line and leaves what stands beside it.",
                fails: &[],
            },
            Section {
                at: (-1400, 0),
                face: (0, 0),
                line: "Space and right click leaps to the high one.",
                why: "Thrown as you leave the floor, the spear plants and carries you up with it.",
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
            post(&[SWORD, SWORD, HAMMER], -1900, -120, 0),
            post(&[SPEAR, HAMMER, SWORD], -1200, 150, 1),
            post(&[HAMMER, SPEAR, SWORD], -500, -120, 2),
        ],
        sections: &[
            Section {
                at: (-2500, 0),
                face: (-1900, -120),
                line: "Sword, sword, hammer, without stopping.",
                why: "Any weapon can be any hit of your string of three. Change weapon without stopping.",
                fails: &[Fail::Slow(180)],
            },
            Section {
                at: (-1700, 0),
                face: (-1200, 150),
                line: "Spear, hammer, sword, without stopping.",
                why: "",
                fails: &[Fail::Slow(180)],
            },
            Section {
                at: (-1000, 0),
                face: (-500, -120),
                line: "Hammer, spear, sword, without stopping.",
                why: "",
                fails: &[Fail::Slow(180)],
            },
        ],
        measured: 0,
    },
];
