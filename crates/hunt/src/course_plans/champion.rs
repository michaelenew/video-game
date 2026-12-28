//! **The Champion's planned routes.** Each of the four gentle courses was laid
//! out round one fast script of his own moves, one way through the yard: the
//! script was written first, run, and the targets put where its blows land
//! (`sim::targetcourses`). The good runner plays the script.

use sim::input::Input;
use sim::targets::{Click, Mark};

use crate::course::{Gesture, Then};

pub const W: u16 = Input::W;
pub const L: u16 = Input::LEFT;
pub const M: u16 = Input::MIDDLE;
pub const R: u16 = Input::RIGHT;
pub const SPACE: u16 = Input::SPACE;

/// The fastest the look turns, the wire's units a frame.
const TURN: i32 = 1400;

/// What the walker tries beyond the plain presses: the spear jump and then
/// the sword or the hammer at the top of it, for a target no jump reaches.
pub fn gestures(mark: Mark) -> Vec<Gesture> {
    let button = match mark.click {
        Some(Click::Left) => L,
        Some(Click::Middle) => M,
        _ => return Vec::new(),
    };
    [24, 30, 36]
        .into_iter()
        .map(|at| Gesture {
            lead: false,
            jump: true,
            rush: false,
            button: R,
            at: 0,
            hold: 2,
            walk: false,
            floor: false,
            through: false,
            then: Some(Then { at, button }),
        })
        .collect()
}

/// A route: what is pressed and where he looks, by frame.
pub struct Script {
    /// (frame, frames held, buttons)
    pub press: &'static [(u16, u16, u16)],
    /// (frame, heading in degrees off the yard's length, pitch)
    pub look: &'static [(u16, i16, i16)],
}

impl Script {
    /// The input on frame `f`, from a look at `aim`.
    pub fn input(&self, f: u16, aim: &mut u16) -> Input {
        let mut bits = 0;
        for &(at, len, b) in self.press {
            if f >= at && f < at + len {
                bits |= b;
            }
        }
        let (mut yaw, mut pitch) = (0, 0);
        for &(at, y, p) in self.look {
            if f >= at {
                (yaw, pitch) = (y, p);
            }
        }
        let want = (yaw as i32 * 65536 / 360) as u16;
        let off = want.wrapping_sub(*aim) as i16 as i32;
        *aim = aim.wrapping_add(off.clamp(-TURN, TURN) as u16);
        Input::looking_at(bits, *aim, pitch)
    }
}

/// The routes, by the course's slug.
///
/// `again` is a part begun by a send-back, from where it puts him, free of
/// the blow before it; the crossing's second part has a script for each.
pub fn script(slug: &str, section: u8, again: bool) -> Option<&'static Script> {
    match slug {
        "trial" => TRIAL.get(section as usize),
        "crossing" if again && section == 1 => Some(&CROSSING_AGAIN),
        "crossing" => CROSSING.get(section as usize),
        "finisher" => FINISHER.get(section as usize),
        "sword" => Some(&SWORD),
        "hammer" => Some(&HAMMER),
        "spear" => Some(&SPEAR),
        "together" => Some(&TOGETHER),
        _ => None,
    }
}

static SWORD: Script = Script {
    press: &[
        (0, 400, W),
        (36, 14, SPACE),
        (52, 2, L),
        (78, 2, L),
        (114, 40, L),
        (176, 14, SPACE),
        (176, 2, R),
        (206, 2, L),
        (262, 14, SPACE),
        (278, 2, L),
    ],
    look: &[(0, 20, 0), (90, -35, 0), (170, 10, 0), (250, -20, 0)],
};

static HAMMER: Script = Script {
    press: &[
        (0, 362, W),
        (20, 14, SPACE),
        (36, 2, M),
        (92, 2, M),
        (134, 40, M),
        (236, 14, SPACE),
        (236, 2, R),
        (268, 2, M),
        (340, 2, M),
        (414, 40, M),
    ],
    look: &[
        (0, 25, 0),
        (126, -30, -2500),
        (200, -30, 0),
        (228, 20, 0),
        (322, -20, 0),
    ],
};

static SPEAR: Script = Script {
    press: &[
        (0, 600, W),
        (36, 2, R),
        (70, 2, R),
        (106, 40, R),
        (196, 14, SPACE),
        (196, 2, R),
        (228, 2, R),
        (304, 2, R),
    ],
    look: &[(0, 25, 0), (98, -30, -2000), (186, 20, 0), (284, -25, 0)],
};

static TOGETHER: Script = Script {
    press: &[
        (0, 38, W),
        (36, 2, L),
        (70, 2, L),
        (108, 2, M),
        (142, 600, W),
        (142, 14, SPACE),
        (142, 2, R),
        (176, 2, L),
        (232, 2, R),
        (266, 2, R),
        (302, 40, R),
        (382, 14, SPACE),
        (382, 2, R),
        (416, 2, M),
    ],
    look: &[
        (0, 25, 0),
        (134, -15, 0),
        (220, 30, 0),
        (294, 6, -2000),
        (368, -55, 0),
    ],
};

/// The trial's, a script a part, each from where its send-back puts him.
static TRIAL: [Script; 3] = [
    Script {
        press: &[
            (0, 34, W),
            (36, 2, L),
            (60, 2, L),
            (80, 2, L),
            (120, 90, W),
            (140, 14, SPACE),
            (210, 2, M),
            (252, 2, L),
            (272, 2, R),
        ],
        look: &[(0, 0, 0), (100, 30, 0)],
    },
    Script {
        press: &[
            (40, 14, SPACE),
            (40, 140, W),
            (40, 2, R),
            (76, 2, L),
            (170, 2, M),
            (216, 2, M),
            (250, 14, SPACE),
            (250, 80, W),
            (300, 2, R),
        ],
        look: &[(0, -30, 0), (130, 25, 0), (240, -10, 0)],
    },
    Script {
        press: &[
            (30, 80, W),
            (44, 14, SPACE),
            (122, 2, R),
            (160, 2, M),
            (196, 2, L),
            (246, 40, M),
        ],
        look: &[(0, 66, 0)],
    },
];

/// The crossing's, a script a part.
static CROSSING: [Script; 3] = [
    Script {
        press: &[
            (0, 400, W),
            (62, 2, L),
            (98, 14, SPACE),
            (128, 2, L),
            (186, 14, SPACE),
            (270, 14, SPACE),
            (310, 2, M),
        ],
        look: &[(0, -7, 0), (74, -43, 0), (142, -3, 0)],
    },
    Script {
        press: &[
            (0, 40, W),
            (40, 4, W),
            (40, 14, SPACE),
            (40, 2, R),
            (124, 2, R),
        ],
        look: &[(0, 7, 0)],
    },
    Script {
        press: &[(20, 60, W), (80, 2, M), (118, 80, W), (164, 2, L)],
        look: &[(0, 58, 0), (112, -9, 0)],
    },
];

/// The crossing's gap again: from the top's checkpoint, with no blow to wait out.
static CROSSING_AGAIN: Script = Script {
    press: &[
        (0, 16, W),
        (16, 14, SPACE),
        (16, 2, R),
        (16, 4, W),
        (100, 2, R),
    ],
    look: &[(0, 7, 0)],
};

static FINISHER: [Script; 3] = [
    Script {
        press: &[(0, 400, W), (52, 2, L), (78, 2, L), (114, 40, L)],
        look: &[(0, 12, 0)],
    },
    Script {
        press: &[(0, 362, W), (36, 2, M), (92, 2, M), (134, 40, M)],
        look: &[(0, -25, 0)],
    },
    Script {
        press: &[(0, 600, W), (36, 2, R), (70, 2, R), (106, 40, R)],
        look: &[(0, 25, 0)],
    },
];
