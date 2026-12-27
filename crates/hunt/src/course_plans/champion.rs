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
pub const E: u16 = Input::MECHANIC;

/// The fastest the look turns, the wire's units a frame.
const TURN: i32 = 1400;

/// What the walker tries beyond the plain presses: the spear jump and then
/// the sword at the top of it, for a cut's target no jump reaches.
pub fn gestures(mark: Mark) -> Vec<Gesture> {
    if mark.click != Some(Click::Left) {
        return Vec::new();
    }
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
            then: Some(Then { at, button: L }),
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
pub fn script(slug: &str) -> Option<&'static Script> {
    match slug {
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
        (0, 2, E),
        (6, 14, SPACE),
        (22, 2, L),
        (48, 2, L),
        (84, 40, L),
        (146, 14, SPACE),
        (146, 2, R),
        (176, 2, L),
        (232, 2, E),
        (236, 2, L),
    ],
    look: &[(0, 25, 0), (60, -35, 0), (140, 40, 0), (225, -55, 0)],
};

static HAMMER: Script = Script {
    press: &[
        (0, 20, W),
        (0, 2, E),
        (18, 2, M),
        (64, 2, M),
        (116, 2, M),
        (156, 30, W),
        (156, 2, E),
        (188, 2, M),
        (234, 2, M),
        (286, 2, M),
        (326, 30, W),
        (326, 2, E),
        (358, 2, M),
        (404, 2, M),
        (456, 2, M),
        (518, 40, M),
    ],
    look: &[(0, 0, 0)],
};

static SPEAR: Script = Script {
    press: &[
        (0, 20, W),
        (0, 2, E),
        (16, 2, R),
        (48, 2, R),
        (96, 2, E),
        (99, 2, R),
        (96, 96, W),
        (128, 2, R),
        (214, 14, SPACE),
        (214, 2, R),
        (214, 90, W),
        (246, 2, R),
        (308, 2, E),
        (312, 2, R),
    ],
    look: &[(0, 0, 0), (97, 0, -10000), (102, 0, 0), (296, 70, 0)],
};

static TOGETHER: Script = Script {
    press: &[
        (0, 20, W),
        (0, 2, E),
        (18, 2, L),
        (52, 2, L),
        (90, 2, M),
        (122, 14, SPACE),
        (122, 2, R),
        (122, 80, W),
        (156, 2, L),
        (204, 2, E),
        (207, 2, R),
        (204, 96, W),
        (236, 2, R),
        (290, 24, W),
        (290, 2, E),
        (304, 2, M),
    ],
    look: &[
        (0, 0, 0),
        (112, -35, 0),
        (200, 35, 0),
        (205, 35, -10000),
        (210, 35, 0),
    ],
};
