//! **The Elementalist's**: aim at the floor for what comes up from it, hold
//! the stone and the ball, and light a fire before the wind goes through.

use sim::input::Input;
use sim::targets::{Click, Mark, Use};

use crate::course::{Gesture, Then};

pub fn gestures(mark: Mark) -> Vec<Gesture> {
    let low = |button: u16, hold: u16| Gesture {
        lead: false,
        jump: false,
        rush: false,
        button,
        at: 0,
        hold,
        walk: false,
        floor: true,
        through: false,
        then: None,
    };
    match (mark.click, mark.using) {
        (Some(Click::Left), Use::Held) => [30, 60].map(|h| low(Input::LEFT, h)).to_vec(),
        (Some(Click::Left), _) => vec![low(Input::LEFT, 2)],
        (Some(Click::Middle), _) => vec![low(Input::MIDDLE, 2)],
        (Some(Click::Right), Use::Any) => [2, 30].map(|h| low(Input::RIGHT, h)).to_vec(),
        (Some(Click::Right), Use::Lit) => {
            // Fire at its feet, then a gale or a ball through it.
            let mut out: Vec<Gesture> = [2, 30].map(|h| low(Input::RIGHT, h)).to_vec();
            for at in [30, 45] {
                out.push(Gesture {
                    then: Some(Then {
                        at,
                        button: Input::RIGHT,
                    }),
                    ..low(Input::MIDDLE, 2)
                });
                out.push(Gesture {
                    jump: true,
                    then: Some(Then {
                        at: at + 12,
                        button: Input::RIGHT,
                    }),
                    ..low(Input::MIDDLE, 2)
                });
            }
            out
        }
        _ => Vec::new(),
    }
}

/// The scripts of her courses: her clicks and what they throw her about by.
pub fn script(slug: &str) -> Option<&'static [super::Step]> {
    match slug {
        "stone" => Some(&STONE),
        "fire" => Some(&FIRE),
        "wind" => Some(&WIND),
        "wildfire" => Some(&WILDFIRE),
        "ride" => Some(&RIDE),
        "structure" => Some(&STRUCTURE),
        _ => None,
    }
}

const AHEAD: [i32; 3] = [3000, 100, 0];
const W: u16 = Input::W;
const UP: u16 = Input::W | Input::SPACE;

const STONE: [super::Step; 11] = [
    super::Step(20, 0, [3000, 100, 0]),
    super::Step(30, Input::LEFT, [-2100, 0, -300]),
    super::Step(36, W, [1567, 100, 3637]),
    super::Step(6, UP, [1567, 100, 3637]),
    super::Step(30, UP | Input::LEFT, [1567, 100, 3637]),
    super::Step(30, W, [1567, 100, 3637]),
    super::Step(40, Input::LEFT, [-972, 0, -438]),
    super::Step(70, Input::LEFT, [701, 0, -1711]),
    super::Step(90, W, [2687, 100, 1791]),
    super::Step(30, Input::LEFT, [162, 0, 1055]),
    super::Step(40, 0, [2434, 100, 2335]),
];

const MID: u16 = Input::MIDDLE;
const RT: u16 = Input::RIGHT;

/// Fire: a pillar ahead, the fountain off the floor further on, and a
/// carpet from the air.
const FIRE: [super::Step; 18] = [
    super::Step(20, 0, AHEAD),
    super::Step(2, MID, [-1750, 0, -110]),
    super::Step(50, 0, [-1750, 0, -110]),
    super::Step(30, W, [-1000, 100, 700]),
    super::Step(6, UP, [-300, 100, 300]),
    super::Step(36, UP | RT, [-300, 100, 300]),
    super::Step(44, W, [500, 100, -300]),
    super::Step(2, W | MID, [500, 0, -300]),
    super::Step(70, W, [500, 100, -300]),
    super::Step(20, UP | MID, [800, 100, 300]),
    super::Step(116, W, [1100, 100, 1500]),
    super::Step(6, UP, [300, 100, -1000]),
    super::Step(36, UP | RT, [300, 100, -1000]),
    super::Step(44, W, [300, 100, -1000]),
    super::Step(2, W | MID, [300, 0, -1000]),
    super::Step(56, W, [300, 100, -1000]),
    super::Step(2, MID, [200, 0, -1300]),
    super::Step(50, 0, [200, 0, -1300]),
];

/// Wind: a small ball rolled, a grown one, the updraft off the floor and a
/// gale from the air.
const WIND: [super::Step; 13] = [
    super::Step(20, 0, AHEAD),
    super::Step(50, RT, [-500, 0, 700]),
    super::Step(70, W, [-500, 0, 700]),
    super::Step(50, RT, [700, 0, -900]),
    super::Step(70, W, [700, 0, -900]),
    super::Step(40, W, [1000, 100, 300]),
    super::Step(6, UP, [1300, 100, 400]),
    super::Step(36, UP | RT, [1300, 100, 400]),
    super::Step(24, W, [2000, 100, -500]),
    super::Step(2, W | RT, [2000, 100, -500]),
    super::Step(70, W, [2000, 100, -500]),
    super::Step(40, RT, [2800, 0, -900]),
    super::Step(60, W, [2800, 0, -900]),
];

/// Wind through fire: a pillar, a ball rolled through it, and a gale after it
/// from a jump.
const WILDFIRE: [super::Step; 23] = [
    super::Step(20, 0, AHEAD),
    super::Step(2, MID, [-1750, 0, -110]),
    super::Step(50, 0, [-1750, 0, -110]),
    super::Step(50, RT, [-1700, 0, -110]),
    super::Step(30, 0, [1500, 0, -110]),
    super::Step(40, W, [-1000, 100, 700]),
    super::Step(6, UP, [-300, 100, 300]),
    super::Step(36, UP | RT, [-300, 100, 300]),
    super::Step(14, W, [-300, 100, 300]),
    super::Step(2, RT, [-1700, 0, -120]),
    super::Step(24, W, [300, 100, -300]),
    super::Step(2, RT, [900, 0, -100]),
    super::Step(44, W, [500, 100, -300]),
    super::Step(6, UP, [1000, 100, -900]),
    super::Step(36, UP | RT, [1000, 100, -900]),
    super::Step(24, W, [1000, 100, -900]),
    super::Step(2, RT, [1800, 0, -900]),
    super::Step(72, W, [1000, 100, -900]),
    super::Step(2, MID, [2000, 0, -1000]),
    super::Step(50, 0, [2000, 0, -1000]),
    super::Step(30, RT, [2000, 0, -1000]),
    super::Step(20, 0, [3000, 0, -1000]),
    super::Step(40, 0, [3000, 0, -1000]),
];

const RIDE: [super::Step; 23] = [
    super::Step(20, 0, [-300, 0, 0]),
    super::Step(2, MID, [-300, 0, 0]),
    super::Step(50, 0, [-300, 0, 0]),
    super::Step(170, W, [300, 0, -600]),
    super::Step(4, 0, [300, 0, -900]),
    super::Step(2, Input::SPACE | RT, [300, 100, -900]),
    super::Step(34, Input::SPACE, [300, 100, -900]),
    super::Step(90, W, [300, 100, -900]),
    super::Step(10, 0, [1900, 100, -700]),
    super::Step(2, RT, [600, 0, -900]),
    super::Step(40, 0, [600, 0, -900]),
    super::Step(20, W, [1900, 100, -700]),
    super::Step(6, Input::SPACE, [1900, 100, -700]),
    super::Step(12, UP | RT, [1900, 100, -700]),
    super::Step(24, Input::SPACE | RT, [1900, 100, -700]),
    super::Step(14, W, [1900, 100, -700]),
    super::Step(2, W | RT, [1900, 100, -700]),
    super::Step(80, W, [1900, 100, -700]),
    super::Step(2, MID, [1950, 0, -700]),
    super::Step(60, 0, [1950, 0, -700]),
    super::Step(60, W, [2600, 100, 200]),
    super::Step(2, RT, [2700, 0, 300]),
    super::Step(40, 0, [2700, 0, 300]),
];

/// Two stones, the jump as they rise (the best timing of the double: the
/// second click one frame after the first, the jump five frames after the
/// second), then forward over the edge of the high top, and a jump with a
/// carpet of fire laid from the air on the target.
const STRUCTURE: [super::Step; 11] = [
    super::Step(20, 0, [2220, 0, 1275]),
    super::Step(2, Input::LEFT, [2220, 0, 1275]),
    super::Step(1, 0, [2220, 0, 1275]),
    super::Step(2, Input::LEFT, [2220, 0, 1275]),
    super::Step(5, 0, [2220, 0, 1275]),
    super::Step(36, Input::SPACE, [2220, 0, 1275]),
    super::Step(70, Input::SPACE | Input::W, [2800, 2800, 1275]),
    super::Step(30, 0, [2800, 2800, 1275]),
    super::Step(6, Input::SPACE, [2800, 2800, 1275]),
    super::Step(
        8,
        Input::SPACE | Input::MIDDLE | Input::W,
        [2800, 2800, 1275],
    ),
    super::Step(60, 0, [2800, 2800, 1275]),
];
