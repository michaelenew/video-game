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

const SWORD_BEAT: Mark = Mark::of(Click::Left, Use::Beat);
const SPEAR_BEAT: Mark = Mark::of(Click::Right, Use::Beat);

/// A post that takes its marks in turn, a blow each, in wave `wave`.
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

/// A plain target of the hard course, in wave `wave`.
const fn of_wave(mark: &'static [Mark], x: i32, y: i32, z: i32, wave: u8) -> Target {
    Target {
        wave,
        ..one(mark, x, y, z)
    }
}

pub static COURSES: [Course; 5] = [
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
        sections: &[],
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
            heavy(-1600, -450),
            heavy(-800, 400),
            // The third stands in the middle of the ring to come: whoever
            // breaks it is where one held slam (5 m) takes all eight.
            heavy(0, 0),
            stud(300, 0),
            stud(212, 212),
            stud(0, 300),
            stud(-212, 212),
            stud(-300, 0),
            stud(-212, -212),
            stud(0, -300),
            stud(212, -212),
        ],
        sections: &[],
        measured: 421,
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
        sections: &[],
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
        sections: &[],
        measured: 402,
    },
    // **The hard one**: the beat, the right weapon for each thing, and no
    // stopping. Each section runs out from its first blow, and sends you back
    // to where it began.
    Course {
        slug: "trial",
        name: "The trial",
        class: Class::Champion,
        line: "Each part runs out from its first blow. Keep hitting.",
        start: (-2500, 0),
        face: (0, 0),
        targets: &[
            // The beat: two posts, the second a dash from the first.
            post(&[SWORD, SWORD_BEAT, SWORD_BEAT], -1900, -150, 0),
            post(&[HAMMER, SWORD_BEAT, SPEAR_BEAT], -1400, 250, 0),
            // The right weapon for each: a high one, a heavy one, a pair to
            // thread, and one that must be left standing beside them.
            of_wave(&[SWORD_AIR], -800, 320, -200, 1),
            post(&[HAMMER, HAMMER], -500, 200, 1),
            of_wave(&[SPEAR], -200, 70, -100, 1),
            of_wave(&[SPEAR], -80, 70, -100, 1),
            of_wave(&[Mark::WRONG], -140, 70, 60, 1),
            // All of it: a post in three, then one held slam for the ring.
            post(&[SPEAR, HAMMER, SWORD_BEAT], 500, 0, 2),
            of_wave(&[HAMMER_HELD], 800, 0, 0, 2),
            of_wave(&[HAMMER_HELD], 650, 0, 260, 2),
            of_wave(&[HAMMER_HELD], 650, 0, -260, 2),
            of_wave(&[HAMMER_HELD], 350, 0, 260, 2),
            of_wave(&[HAMMER_HELD], 350, 0, -260, 2),
        ],
        sections: &[
            Section {
                at: (-2500, 0),
                face: (-1900, -150),
                line: "The beat: press again as the bar reaches the gold.",
                fails: &[Fail::Slow(480)],
            },
            Section {
                at: (-1200, 0),
                face: (-500, 0),
                line: "The right weapon for each. Leave the crossed one.",
                fails: &[Fail::Slow(390)],
            },
            Section {
                at: (50, 0),
                face: (500, 0),
                line: "Three in one go, then one slam for all five.",
                fails: &[Fail::Slow(300)],
            },
        ],
        measured: 953,
    },
];
