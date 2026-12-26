//! **The Shadow Reaver's four** (`crate::targetcourses`).

use super::kit::*;
use crate::class::Class;
use crate::targets::{Course, Mark, Use};

const MARK_THEN_CUT: &[Mark] = &[
    Mark::of(M, Use::Any),
    Mark::of(M, Use::Any),
    Mark::of(L, Use::Any),
];

pub(super) const REAVE: Course = Course {
    slug: "reave",
    name: "The cut that carries",
    class: Class::ShadowReaver,
    line: "Left click: a cut that carries you. Jump first to dive. Space and left click drives up.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        big(LEFT, -1900, 0, -100),
        big(LEFT, -1350, 0, 250),
        big(LEFT, -800, 0, -200),
        one(LEFT_AIR, 0, 0, 200),
        one(LEFT_UP, 600, 350, -150),
        big(LEFT, 1200, 0, 0),
    ],
    measured: 338,
};

pub(super) const TUMBLE: Course = Course {
    slug: "tumble",
    name: "The second jump",
    class: Class::ShadowReaver,
    line: "Middle click throws. Jump, then Space and middle click: throw yourself up.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        one(MID_TAP, -1700, 0, 0),
        one(MID_UP, -1100, 0, 300),
        one(MID_UP, -600, 450, -200),
        one(MID_AIR, -100, 0, 250),
        one(MID_UP, 300, 550, -850),
        one(MID_TAP, 1900, 500, -700),
    ],
    measured: 457,
};

pub(super) const SHADOW: Course = Course {
    slug: "shadow",
    name: "Two of you",
    class: Class::ShadowReaver,
    line: "Right click sends your shadow. It cuts when you cut. In the air it whirls.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        one(RIGHT_AIR, -1500, 0, -200),
        // Behind the first wall: the shadow's to reach.
        one(LEFT, -340, 0, -800),
        one(RIGHT_UP, 200, 0, 300),
        then(1, one(LEFT, 600, 0, -350)),
        then(1, one(LEFT, 1040, 0, 800)),
    ],
    measured: 457,
};

pub(super) const TOGETHER: Course = Course {
    slug: "mark_and_cut",
    name: "Mark, then cut",
    class: Class::ShadowReaver,
    line: "Two blades mark it (middle click), then the cut (left click). Do not stop.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        chain(MARK_THEN_CUT, -1600, -200, 90),
        chain(MARK_THEN_CUT, -700, 300, 90),
        chain(MARK_THEN_CUT, 300, -300, 90),
        then(1, one(LEFT, 1040, 0, 800)),
    ],
    measured: 446,
};
