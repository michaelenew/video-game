//! **The Blood mage's four** (`crate::targetcourses`).

use super::kit::*;
use crate::class::Class;
use crate::targets::{Course, Mark, Use};

const BLEED_THEN_SPIKE: &[Mark] = &[Mark::of(R, Use::Any), Mark::of(M, Use::Any)];

pub(super) const HAND: Course = Course {
    slug: "claw",
    name: "The red hand",
    class: Class::BloodMage,
    line: "Left click: rake. Hold it: the longer, the further the claw lands.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        big(LEFT, -1900, 0, -100),
        big(LEFT, -1400, 0, 250),
        one(LEFT_HELD, -300, 0, 0),
        one(LEFT_UP, 100, 200, -250),
        one(LEFT_HELD, 1300, 0, 100),
    ],
    measured: 403,
};

pub(super) const SPIKE: Course = Course {
    slug: "spike",
    name: "The spike",
    class: Class::BloodMage,
    line: "Middle click raises a spike. Space and middle click throws you up on one.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        // Plain spikes first, under a post's height.
        big(MID_TAP, -1800, 0, 0),
        big(MID_TAP, -1200, 0, 300),
        // Then the leap: the spike that breaks these throws her up.
        one(MID_UP, -600, 0, -100),
        one(MID_TAP, -900, 150, 800),
        one(MID_UP, 300, 0, 200),
    ],
    measured: 424,
};

pub(super) const SCYTHE: Course = Course {
    slug: "scythe",
    name: "The scythe",
    class: Class::BloodMage,
    line: "Right click: sweep. Hold it to throw the blade. Space and right click reaps upward.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        // A ring of them.
        one(RIGHT, -1600, 0, -150),
        one(RIGHT, -1500, 0, 0),
        one(RIGHT, -1600, 0, 150),
        one(RIGHT_HELD, -300, 100, 250),
        one(RIGHT_UP, 300, 250, -100),
        one(RIGHT_HELD, 1900, 500, -700),
    ],
    measured: 680,
};

pub(super) const TOGETHER: Course = Course {
    slug: "bleed_and_spike",
    name: "Bleed, then spike",
    class: Class::BloodMage,
    line: "Sweep it (right click) so the floor bleeds, then the spike out of the blood (middle).",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        chain(BLEED_THEN_SPIKE, -1600, -200, 90),
        chain(BLEED_THEN_SPIKE, -700, 300, 90),
        chain(BLEED_THEN_SPIKE, 200, -250, 90),
        chain(BLEED_THEN_SPIKE, 1100, 0, 90),
    ],
    measured: 464,
};
