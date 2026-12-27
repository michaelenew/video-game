//! **The Shadow Reaver's**: send the shadow to the thing and cut, so that its
//! copy of the cut lands there.

use sim::input::Input;
use sim::targets::{Click, Mark};

use crate::course::{Gesture, Then};

pub fn gestures(mark: Mark) -> Vec<Gesture> {
    if mark.click != Some(Click::Left) {
        return Vec::new();
    }
    [18, 30]
        .into_iter()
        .map(|at| Gesture {
            lead: false,
            jump: false,
            rush: false,
            button: Input::RIGHT,
            at: 0,
            hold: 2,
            walk: false,
            floor: true,
            through: false,
            then: Some(Then {
                at,
                button: Input::LEFT,
            }),
        })
        .collect()
}

/// The scripts of her courses, one line of the route a step.
pub fn script(slug: &str) -> Option<&'static [super::Step]> {
    match slug {
        "reave" => Some(&CUT),
        "tumble" => Some(&BLADES),
        "shadow" => Some(&SHADOW),
        "mark_and_cut" => Some(&MARKS),
        _ => None,
    }
}

use sim::input::Input as In;

const AHEAD: [i32; 3] = [3000, 100, 0];

/// **The cut**: cut, shadow ahead, dash to it, jump out, dive, cut, drive up,
/// shadow ahead again, dash, cut.
const CUT: [super::Step; 19] = [
    super::Step(20, 0, AHEAD),
    super::Step(30, In::LEFT, AHEAD),
    super::Step(30, In::RIGHT, [-1350, 0, 0]),
    super::Step(7, In::SHIFT | In::W, [-1350, 100, 0]),
    super::Step(8, In::SPACE | In::W, AHEAD),
    super::Step(20, In::LEFT, [700, 0, 0]),
    super::Step(30, 0, AHEAD),
    super::Step(30, In::LEFT, AHEAD),
    super::Step(50, In::SPACE | In::LEFT, [3000, 100, 0]),
    super::Step(40, In::RIGHT, [2000, 0, 0]),
    super::Step(8, In::SHIFT | In::W, [2000, 100, 0]),
    super::Step(30, 0, AHEAD),
    super::Step(20, In::LEFT, AHEAD),
    super::Step(18, 0, AHEAD),
    super::Step(30, In::RIGHT, [2400, 0, 0]),
    super::Step(8, In::SHIFT | In::W, [2400, 100, 0]),
    super::Step(12, 0, AHEAD),
    super::Step(30, In::LEFT, AHEAD),
    super::Step(60, 0, AHEAD),
];

/// **The blades**: throw, shadow ahead and dash, jump out, fan, tumble,
/// land, throw, shadow ahead and dash, throw.
const BLADES: [super::Step; 16] = [
    super::Step(20, 0, AHEAD),
    super::Step(30, In::MIDDLE, [-1300, 100, 0]),
    super::Step(30, In::RIGHT, [-1600, 0, 0]),
    super::Step(7, In::SHIFT | In::W, [-1600, 100, 0]),
    super::Step(8, In::SPACE | In::W, AHEAD),
    super::Step(16, In::MIDDLE, [1000, 100, 0]),
    super::Step(28, 0, AHEAD),
    super::Step(16, In::SPACE | In::MIDDLE, [1000, 0, 0]),
    super::Step(50, 0, AHEAD),
    super::Step(30, In::MIDDLE, [2000, 100, 0]),
    super::Step(30, In::RIGHT, [1600, 0, 0]),
    super::Step(7, In::SHIFT | In::W, [1600, 100, 0]),
    super::Step(30, 0, AHEAD),
    super::Step(30, In::MIDDLE, [2600, 100, 0]),
    super::Step(20, 0, AHEAD),
    super::Step(1, 0, AHEAD),
];

/// **The shadow**: jump and whirl ahead, dash to it, jump out and dive,
/// send it on and cut (it cuts too), dash to it, cut.
const SHADOW: [super::Step; 20] = [
    super::Step(20, 0, AHEAD),
    super::Step(8, In::SPACE, AHEAD),
    super::Step(36, In::RIGHT, [-1600, 0, 0]),
    super::Step(7, In::SHIFT | In::W, [-1600, 100, 0]),
    super::Step(8, In::SPACE | In::W, AHEAD),
    super::Step(16, In::W, AHEAD),
    super::Step(30, In::LEFT, [600, 0, 0]),
    super::Step(30, 0, AHEAD),
    super::Step(30, In::RIGHT, [1500, 0, 0]),
    super::Step(30, In::LEFT, AHEAD),
    super::Step(7, In::SHIFT | In::W, [1500, 100, 0]),
    super::Step(20, 0, AHEAD),
    super::Step(30, In::LEFT, AHEAD),
    super::Step(20, 0, AHEAD),
    super::Step(30, In::RIGHT, [2600, 0, 0]),
    super::Step(30, In::LEFT, AHEAD),
    super::Step(7, In::SHIFT | In::W, [2600, 100, 0]),
    super::Step(20, 0, AHEAD),
    super::Step(30, In::LEFT, AHEAD),
    super::Step(20, 0, AHEAD),
];

/// **Mark, then cut**: two blades from where she is, the shadow sent to the
/// marked one, the dash to it and the cut; then the same on to the next.
const MARKS: [super::Step; 20] = [
    super::Step(20, 0, AHEAD),
    super::Step(36, In::MIDDLE, [-1250, 90, 0]),
    super::Step(12, In::MIDDLE, [-1250, 90, 0]),
    super::Step(28, In::RIGHT, [-1600, 0, 0]),
    super::Step(16, In::SHIFT | In::W, [-1600, 100, 0]),
    super::Step(36, In::LEFT, AHEAD),
    super::Step(36, In::MIDDLE, [-150, 90, 0]),
    super::Step(12, In::MIDDLE, [-150, 90, 0]),
    super::Step(28, In::RIGHT, [-500, 0, 0]),
    super::Step(16, In::SHIFT | In::W, [-500, 100, 0]),
    super::Step(36, In::LEFT, AHEAD),
    super::Step(36, In::MIDDLE, [950, 90, 0]),
    super::Step(12, In::MIDDLE, [950, 90, 0]),
    super::Step(28, In::RIGHT, [600, 0, 0]),
    super::Step(16, In::SHIFT | In::W, [600, 100, 0]),
    super::Step(36, In::LEFT, AHEAD),
    super::Step(30, In::MIDDLE, [2500, 90, 0]),
    super::Step(30, 0, AHEAD),
    super::Step(1, 0, AHEAD),
    super::Step(1, 0, AHEAD),
];
