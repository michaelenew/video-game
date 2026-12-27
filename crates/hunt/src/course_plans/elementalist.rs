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
const FIRE: [super::Step; 11] = [
    super::Step(20, 0, AHEAD),
    super::Step(2, MID, [-2000, 0, -200]),
    super::Step(40, 0, [-2000, 0, -200]),
    super::Step(48, W, AHEAD),
    super::Step(20, UP | MID, AHEAD),
    super::Step(30, W, AHEAD),
    super::Step(80, W | MID, [100, 0, 100]),
    super::Step(40, 0, AHEAD),
    super::Step(40, W, [-1000, 0, 1400]),
    super::Step(20, UP | MID, [3000, 100, 2000]),
    super::Step(60, 0, AHEAD),
];

/// Wind: a small ball rolled, a grown one, the updraft off the floor and a
/// gale from the air.
const WIND: [super::Step; 11] = [
    super::Step(20, 0, AHEAD),
    super::Step(2, RT, [-1600, 0, 0]),
    super::Step(36, 0, [-1600, 0, 0]),
    super::Step(36, W, AHEAD),
    super::Step(40, RT, [-800, 0, 200]),
    super::Step(40, 0, AHEAD),
    super::Step(30, W, AHEAD),
    super::Step(6, UP, AHEAD),
    super::Step(36, UP | RT, AHEAD),
    super::Step(30, W | RT, [800, 100, 0]),
    super::Step(120, W, AHEAD),
];

/// Wind through fire: a pillar, a ball rolled through it, and a gale after it
/// from a jump.
const WILDFIRE: [super::Step; 8] = [
    super::Step(20, 0, AHEAD),
    super::Step(2, MID, [-1600, 0, 0]),
    super::Step(56, 0, AHEAD),
    super::Step(2, RT, [-1500, 0, 0]),
    super::Step(60, 0, AHEAD),
    super::Step(14, UP, AHEAD),
    super::Step(40, W | RT, [-300, 100, 0]),
    super::Step(120, 0, AHEAD),
];
