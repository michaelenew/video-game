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
        "tower" => Some(&TOWER),
        "dash_jump" => Some(&DASHJUMP),
        _ => None,
    }
}

use sim::input::Input as In;

const AHEAD: [i32; 3] = [3000, 100, 0];

/// **The cut**: cut, shadow ahead, dash to it, jump out, dive, cut, drive up,
/// shadow ahead again, dash, cut.
const CUT: [super::Step; 19] = [
    super::Step(20, 0, [1713, 100, -3535]),
    super::Step(30, In::LEFT, [1713, 100, -3535]),
    super::Step(30, In::RIGHT, [-1619, 0, 418]),
    super::Step(7, In::SHIFT | In::W, [-1619, 100, 418]),
    super::Step(8, In::SPACE | In::W, [1713, 100, 3214]),
    super::Step(20, In::LEFT, [-49, 0, 1736]),
    super::Step(30, 0, [1713, 100, 3214]),
    super::Step(30, In::LEFT, [1713, 100, 3214]),
    super::Step(50, In::SPACE | In::LEFT, [1713, 100, -1556]),
    super::Step(40, In::RIGHT, [947, 0, -913]),
    super::Step(8, In::SHIFT | In::W, [947, 100, -913]),
    super::Step(30, 0, [1713, 100, -1556]),
    super::Step(20, In::LEFT, [1713, 100, -1556]),
    super::Step(18, 0, [1713, 100, -1556]),
    super::Step(30, In::RIGHT, [1254, 0, 321]),
    super::Step(8, In::SHIFT | In::W, [1254, 100, 321]),
    super::Step(12, 0, [1713, 100, 707]),
    super::Step(30, In::LEFT, [1713, 100, 707]),
    super::Step(60, 0, [1713, 100, 707]),
];

/// **The blades**: throw, shadow ahead and dash, jump out, fan, tumble,
/// land, throw, shadow ahead and dash, throw.
const BLADES: [super::Step; 16] = [
    super::Step(20, 0, [2263, 100, -3650]),
    super::Step(30, In::MIDDLE, [-1461, 100, -1500]),
    super::Step(30, In::RIGHT, [-1691, 0, -505]),
    super::Step(7, In::SHIFT | In::W, [-1691, 100, -505]),
    super::Step(8, In::SPACE | In::W, [2443, 100, 1511]),
    super::Step(16, In::MIDDLE, [646, 100, 634]),
    super::Step(28, 0, [2443, 100, 1511]),
    super::Step(16, In::SPACE | In::MIDDLE, [598, 0, 27]),
    super::Step(50, 0, [2236, 100, -1120]),
    super::Step(30, In::MIDDLE, [1519, 100, 1122]),
    super::Step(30, In::RIGHT, [1166, 0, 935]),
    super::Step(7, In::SHIFT | In::W, [1166, 100, 935]),
    super::Step(30, 0, [2402, 100, 1592]),
    super::Step(30, In::MIDDLE, [2049, 100, 1404]),
    super::Step(20, 0, [2402, 100, 1592]),
    super::Step(1, 0, [2402, 100, 1592]),
];

/// **The shadow**: jump and whirl ahead, dash to it, jump out and dive,
/// send it on and cut (it cuts too), dash to it, cut.
const SHADOW: [super::Step; 20] = [
    super::Step(20, 0, [2005, 100, 2355]),
    super::Step(8, In::SPACE, [2005, 100, 2355]),
    super::Step(36, In::RIGHT, [-1763, 0, -284]),
    super::Step(7, In::SHIFT | In::W, [-1763, 100, -284]),
    super::Step(8, In::SPACE | In::W, [2005, 100, 2355]),
    super::Step(16, In::W, [2005, 100, 2355]),
    super::Step(30, In::LEFT, [39, 0, 978]),
    super::Step(30, 0, [2005, 100, -1328]),
    super::Step(30, In::RIGHT, [777, 0, -467]),
    super::Step(30, In::LEFT, [2005, 100, -1328]),
    super::Step(7, In::SHIFT | In::W, [777, 100, -467]),
    super::Step(20, 0, [2005, 100, -1328]),
    super::Step(30, In::LEFT, [2005, 100, -1328]),
    super::Step(20, 0, [2005, 100, -1328]),
    super::Step(30, In::RIGHT, [1678, 0, 806]),
    super::Step(30, In::LEFT, [2005, 100, 1035]),
    super::Step(7, In::SHIFT | In::W, [1678, 100, 806]),
    super::Step(20, 0, [2005, 100, 1035]),
    super::Step(30, In::LEFT, [2005, 100, 1035]),
    super::Step(20, 0, [2005, 100, 1035]),
];

/// **Mark, then cut**: two blades from where she is, the shadow sent to the
/// marked one, the dash to it and the cut; then the same on to the next.
const MARKS: [super::Step; 20] = [
    super::Step(20, 0, [1713, 100, -3135]),
    super::Step(36, In::MIDDLE, [-1542, 90, -403]),
    super::Step(12, In::MIDDLE, [-1542, 90, -403]),
    super::Step(28, In::RIGHT, [-1811, 0, -179]),
    super::Step(16, In::SHIFT | In::W, [-1811, 100, -179]),
    super::Step(36, In::LEFT, [1713, 100, -3135]),
    super::Step(36, In::MIDDLE, [-700, 90, 406]),
    super::Step(12, In::MIDDLE, [-700, 90, 406]),
    super::Step(28, In::RIGHT, [-968, 0, 181]),
    super::Step(16, In::SHIFT | In::W, [-968, 100, 181]),
    super::Step(36, In::LEFT, [1713, 100, 2431]),
    super::Step(36, In::MIDDLE, [143, 90, -403]),
    super::Step(12, In::MIDDLE, [143, 90, -403]),
    super::Step(28, In::RIGHT, [-125, 0, -179]),
    super::Step(16, In::SHIFT | In::W, [-125, 100, -179]),
    super::Step(36, In::LEFT, [1713, 100, -1721]),
    super::Step(30, In::MIDDLE, [1343, 90, 696]),
    super::Step(30, 0, [1726, 100, 1017]),
    super::Step(1, 0, [1726, 100, 1017]),
    super::Step(1, 0, [1726, 100, 1017]),
];

/// **The gauntlet's**, a script a part, each from where its send-back puts
/// her. A part begun by a send-back is the same script again.
pub fn parts(section: u8) -> Option<&'static [super::Step]> {
    match section {
        0 => Some(&GAUNTLET_ONE),
        1 => Some(&GAUNTLET_TWO),
        2 => Some(&GAUNTLET_THREE),
        _ => None,
    }
}

const GAUNTLET_ONE: [super::Step; 10] = [
    super::Step(20, 0, [1713, 100, -3535]),
    super::Step(30, In::LEFT, [1713, 100, -3535]),
    super::Step(30, In::RIGHT, [-1619, 0, 418]),
    super::Step(7, In::SHIFT | In::W, [-1619, 100, 418]),
    super::Step(8, In::SPACE | In::W, [1713, 100, 3214]),
    super::Step(20, In::LEFT, [-49, 0, 1736]),
    super::Step(30, 0, [1713, 100, 3214]),
    super::Step(30, In::LEFT, [1713, 100, 3214]),
    super::Step(50, In::SPACE | In::LEFT, [1713, 100, -1556]),
    super::Step(60, 0, [1713, 100, -1556]),
];

const GAUNTLET_TWO: [super::Step; 9] = [
    super::Step(64, 0, [-300, 100, 0]),
    super::Step(30, In::RIGHT, [-450, 0, -150]),
    super::Step(30, 0, [-450, 100, -150]),
    super::Step(8, In::SHIFT | In::W, [-450, 100, -150]),
    super::Step(30, 0, [-100, 100, -450]),
    super::Step(30, In::MIDDLE, [-100, 90, -450]),
    super::Step(30, 0, [-250, 340, -420]),
    super::Step(30, In::SPACE | In::MIDDLE, [-250, 340, -420]),
    super::Step(60, 0, [300, 100, -850]),
];

const GAUNTLET_THREE: [super::Step; 17] = [
    super::Step(64, 0, [400, 100, 300]),
    super::Step(30, In::RIGHT, [400, 0, 250]),
    super::Step(30, 0, [400, 100, 250]),
    super::Step(8, In::SHIFT | In::W, [400, 100, 250]),
    super::Step(30, 0, [500, 90, 290]),
    super::Step(36, In::MIDDLE, [500, 90, 290]),
    super::Step(36, In::MIDDLE, [500, 90, 290]),
    super::Step(36, In::LEFT, [500, 90, 290]),
    super::Step(4, 0, [1350, 0, -450]),
    super::Step(30, In::RIGHT, [1350, 0, -450]),
    super::Step(30, 0, [1350, 100, -450]),
    super::Step(7, In::SHIFT | In::W, [1350, 100, -450]),
    super::Step(8, In::SPACE | In::W, [1500, 100, -600]),
    super::Step(20, In::LEFT, [1500, 0, -600]),
    super::Step(36, 0, [1650, 500, -650]),
    super::Step(50, In::SPACE | In::LEFT, [1650, 500, -650]),
    super::Step(60, 0, [1650, 500, -650]),
];

const DASHJUMP: [super::Step; 18] = [
    super::Step(20, 0, [300, 0, -550]),
    super::Step(135, In::W, [300, 0, -550]),
    super::Step(4, 0, [300, 300, -900]),
    super::Step(40, In::SPACE | In::LEFT, [300, 300, -900]),
    super::Step(40, 0, [300, 100, -900]),
    super::Step(30, In::W, [900, 100, -1000]),
    super::Step(2, In::LEFT, [760, 0, -1040]),
    super::Step(40, 0, [760, 0, -1040]),
    super::Step(30, In::W, [2500, 100, 450]),
    super::Step(8, In::RIGHT, [2500, 0, 450]),
    super::Step(16, 0, [1700, 40, -240]),
    super::Step(3, In::LEFT, [1140, 40, -710]),
    super::Step(23, 0, [2500, 0, 450]),
    super::Step(5, In::SHIFT | In::W, [2500, 0, 450]),
    super::Step(3, In::SPACE | In::W, [2830, 40, 770]),
    super::Step(20, 0, [2830, 40, 770]),
    super::Step(4, In::LEFT, [2830, 40, 770]),
    super::Step(60, 0, [2830, 40, 770]),
];

const TOWER: [super::Step; 21] = [
    super::Step(20, 0, [100, 0, -400]),
    super::Step(90, In::W, [300, 0, -550]),
    super::Step(4, 0, [300, 300, -900]),
    super::Step(40, In::SPACE | In::LEFT, [300, 300, -900]),
    super::Step(40, 0, [300, 100, -900]),
    super::Step(2, In::SPACE | In::MIDDLE, [900, 300, -900]),
    super::Step(16, 0, [900, 300, -900]),
    super::Step(2, In::RIGHT, [900, 100, -900]),
    super::Step(40, 0, [900, 100, -900]),
    super::Step(30, In::W, [900, 100, -1000]),
    super::Step(2, In::LEFT, [760, 0, -1040]),
    super::Step(40, 0, [760, 0, -1040]),
    super::Step(2, In::MIDDLE, [1400, 0, -800]),
    super::Step(20, 0, [1400, 0, -800]),
    super::Step(30, In::W, [1500, 0, -750]),
    super::Step(30, In::RIGHT, [1550, 0, -750]),
    super::Step(7, In::SHIFT | In::W, [1550, 100, -750]),
    super::Step(30, 0, [1900, 500, -700]),
    super::Step(40, In::SPACE | In::LEFT, [1900, 500, -700]),
    super::Step(60, In::W, [1900, 100, -700]),
    super::Step(30, 0, [1900, 100, -700]),
];
