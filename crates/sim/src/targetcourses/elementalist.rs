//! **The Elementalist's four** (`crate::targetcourses`).

use super::kit::*;
use crate::class::Class;
use crate::targets::Course;

pub(super) const STONE: Course = Course {
    slug: "stone",
    name: "Stone",
    class: Class::Elementalist,
    line: "Left click on the floor under it. Hold it and the stone races where you look.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        big(LEFT, -1800, 0, -150),
        big(LEFT, -1300, 0, 200),
        // A row, for one crack.
        one(LEFT_HELD, -700, 0, 0),
        one(LEFT_HELD, -500, 0, 0),
        one(LEFT_HELD, -300, 0, 0),
        one(LEFT_AIR, 300, 0, 200),
        one(LEFT_UP, 800, 250, -100),
    ],
    measured: 672,
};

pub(super) const FIRE: Course = Course {
    slug: "fire",
    name: "Fire",
    class: Class::Elementalist,
    line: "Middle click: fire where you look. Hold it, and it all lands at once.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        one(MID, -1500, 0, -200),
        one(MID, -1100, 0, 300),
        one(MID_HELD, -600, 0, -150),
        one(MID_AIR, -100, 250, 150),
        one(MID_UP, 500, 0, -100),
        one(MID_HELD, 1200, 0, 200),
    ],
    measured: 833,
};

pub(super) const WIND: Course = Course {
    slug: "wind",
    name: "Wind",
    class: Class::Elementalist,
    line: "Right click rolls a ball of wind: hold it to grow it. In the air, a gale.",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        one(RIGHT, -1900, 0, 0),
        one(RIGHT, -1300, 0, 250),
        one(RIGHT_AIR, -500, 150, -200),
        one(RIGHT_UP, 0, 200, 100),
        one(RIGHT, 500, 0, -100),
        one(RIGHT, 750, 0, -100),
        one(RIGHT_AIR, 1500, 250, 200),
    ],
    measured: 528,
};

pub(super) const TOGETHER: Course = Course {
    slug: "wildfire",
    name: "Wind through fire",
    class: Class::Elementalist,
    line: "Only burning wind breaks the red ones: light a fire (middle), then blow through it (right).",
    start: (-2500, 0),
    face: (0, 0),
    targets: &[
        one(MID, -1700, 0, 0),
        one(BURNING, -900, 150, 0),
        one(BURNING, -200, 150, 350),
        one(BURNING, 500, 150, -300),
    ],
    measured: 445,
};
