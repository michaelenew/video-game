//! **The Dual mage's four** (`crate::targetcourses`).

use super::kit::*;
use crate::class::Class;
use crate::targets::{Course, Mark, Use};

const DARK_THEN_LIGHT: &[Mark] = &[Mark::of(L, Use::Any), Mark::of(R, Use::Any)];
const LIGHT_THEN_DARK: &[Mark] = &[Mark::of(R, Use::Any), Mark::of(L, Use::Any)];

pub(super) const DARK: Course = Course {
    slug: "dark",
    name: "Dark",
    class: Class::DualMage,
    line: "Left click: dark. It hops you the way you are walking: do not stop.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        big(LEFT, -1850, 0, -100),
        big(LEFT, -1300, 0, 250),
        big(LEFT, -700, 0, -200),
        one(LEFT, -100, 300, 150),
        one(LEFT_HELD, 500, 0, -100),
    ],
    measured: 338,
};

pub(super) const LIGHT: Course = Course {
    slug: "light",
    name: "Light",
    class: Class::DualMage,
    line: "Right click: light. Each one that lands fills the bar: then hold it for the lance.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        one(RIGHT_TAP, -1800, 0, 200),
        one(RIGHT_TAP, -1300, 0, -200),
        // A line, for one lance.
        then(1, one(RIGHT_HELD, -500, 0, 0)),
        then(1, one(RIGHT_HELD, 0, 0, 0)),
        then(1, one(RIGHT_HELD, 500, 0, 0)),
    ],
    measured: 399,
};

pub(super) const CHAIN: Course = Course {
    slug: "chain",
    name: "The chain",
    class: Class::DualMage,
    line: "Middle click: the chain. Hold it, and ride it to its end.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        one(MID_TAP, -1500, 0, 0),
        one(MID_TAP, -900, 100, 350),
        one(MID_HELD, 100, 0, -200),
        one(MID_TAP, 500, 300, -850),
        one(MID_HELD, 1900, 500, -700),
    ],
    measured: 468,
};

pub(super) const TOGETHER: Course = Course {
    slug: "both_hands",
    name: "Both hands",
    class: Class::DualMage,
    line: "Left, then right, by turns: her two bars stay level by themselves.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        chain(DARK_THEN_LIGHT, -1700, -150, 90),
        chain(LIGHT_THEN_DARK, -1000, 250, 90),
        chain(DARK_THEN_LIGHT, -300, -200, 90),
        chain(LIGHT_THEN_DARK, 400, 150, 90),
        chain(DARK_THEN_LIGHT, 1100, -100, 90),
    ],
    measured: 477,
};
