//! **The Blood mage's**: aim at the floor for the spike, and hold the claw
//! and the cast for as far as they go.

use sim::input::Input;
use sim::targets::{Click, Mark, Use};

use crate::course::Gesture;

pub fn gestures(mark: Mark) -> Vec<Gesture> {
    let low = |button: u16, hold: u16, jump: bool| Gesture {
        lead: false,
        jump,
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
        (Some(Click::Middle), Use::Takeoff) => vec![low(Input::MIDDLE, 2, true)],
        (Some(Click::Middle), _) => vec![low(Input::MIDDLE, 2, false)],
        _ => Vec::new(),
    }
}

/// The scripts of her courses: walking, and her clicks as she goes.
pub fn script(slug: &str) -> Option<&'static [super::Step]> {
    match slug {
        "claw" => Some(&CLAW),
        "spike" => Some(&SPIKE),
        "scythe" => Some(&SCYTHE),
        "bleed_and_spike" => Some(&BLEED),
        "climb" => Some(&CLIMB),
        "zip" => Some(&ZIP),
        _ => None,
    }
}

const W: u16 = Input::W;
const L: u16 = Input::W | Input::LEFT;
const M: u16 = Input::W | Input::MIDDLE;
const R: u16 = Input::W | Input::RIGHT;
const UP: u16 = Input::W | Input::SPACE;
const LH: u16 = Input::LEFT;
const RH: u16 = Input::RIGHT;

const CLAW: [super::Step; 23] = [
    super::Step(20, 0, [-1700, 100, -600]),
    super::Step(45, W, [-1700, 100, -600]),
    super::Step(2, L, [-1700, 100, -600]),
    super::Step(25, W, [-1700, 100, -600]),
    super::Step(2, L, [-1700, 100, -600]),
    super::Step(25, W, [-1000, 100, 500]),
    super::Step(60, W, [-800, 100, 600]),
    super::Step(60, LH, [200, 0, 200]),
    super::Step(50, W, [300, 100, -700]),
    super::Step(6, UP, [300, 100, -700]),
    super::Step(14, W, [300, 100, -700]),
    super::Step(2, L, [300, 100, -700]),
    super::Step(40, W, [1000, 100, 500]),
    super::Step(2, L, [1000, 100, 500]),
    super::Step(50, W, [1600, 100, 900]),
    super::Step(6, UP, [1600, 100, 900]),
    super::Step(14, W, [1600, 100, 900]),
    super::Step(2, L, [1600, 100, 900]),
    super::Step(50, W, [2200, 100, -300]),
    super::Step(60, LH, [2800, 0, -900]),
    super::Step(50, W, [2800, 100, -1000]),
    super::Step(2, L, [2800, 100, -1000]),
    super::Step(40, 0, [2800, 100, -1000]),
];
const SPIKE: [super::Step; 15] = [
    super::Step(20, 0, [-1500, 0, -600]),
    super::Step(40, W, [-1500, 0, -600]),
    super::Step(2, M, [-1400, 0, -700]),
    super::Step(85, W, [-1310, 100, -770]),
    super::Step(20, UP | M, [-900, 0, -900]),
    super::Step(100, W, [-300, 100, 700]),
    super::Step(2, M, [200, 0, 1000]),
    super::Step(80, W, [200, 100, 1000]),
    super::Step(20, UP | M, [500, 0, 1100]),
    super::Step(100, W, [900, 100, -500]),
    super::Step(2, M, [1500, 0, -900]),
    super::Step(80, W, [1500, 100, -900]),
    super::Step(20, UP | M, [2000, 0, -1000]),
    super::Step(60, W, [2600, 100, -1000]),
    super::Step(30, 0, [2600, 100, -1000]),
];
const SCYTHE: [super::Step; 20] = [
    super::Step(8, 0, [-1600, 0, -300]),
    super::Step(40, W, [-1600, 0, -300]),
    super::Step(2, R, [-1600, 0, -300]),
    super::Step(25, W, [-1600, 0, -300]),
    super::Step(2, R, [-1600, 0, -300]),
    super::Step(25, W, [-1600, 0, -300]),
    super::Step(2, R, [-1600, 0, -300]),
    super::Step(90, W, [-1000, 100, 900]),
    super::Step(40, RH, [-100, 0, 800]),
    super::Step(10, 0, [-100, 0, 800]),
    super::Step(6, RH, [-100, 0, 800]),
    super::Step(90, W, [300, 100, -700]),
    super::Step(20, UP | R, [300, 0, -300]),
    super::Step(90, W, [1000, 100, 700]),
    super::Step(40, RH, [2000, 0, -900]),
    super::Step(10, 0, [2000, 0, -900]),
    super::Step(6, RH, [2000, 0, -900]),
    super::Step(80, W, [2300, 100, -800]),
    super::Step(20, UP | R, [2800, 0, -1000]),
    super::Step(40, 0, [2800, 100, -1000]),
];
const BLEED: [super::Step; 22] = [
    super::Step(20, 0, [-1600, 0, -300]),
    super::Step(40, W, [-1600, 0, -300]),
    super::Step(2, R, [-1600, 0, -300]),
    super::Step(30, W, [-1670, 0, -240]),
    super::Step(2, M, [-1670, 0, -240]),
    super::Step(40, W, [-1670, 0, -240]),
    super::Step(80, W, [-800, 100, 700]),
    super::Step(2, R, [-800, 0, 700]),
    super::Step(30, W, [-1060, 0, 400]),
    super::Step(2, M, [-1060, 0, 400]),
    super::Step(40, W, [-1060, 0, 400]),
    super::Step(80, W, [200, 100, -600]),
    super::Step(2, R, [200, 0, -600]),
    super::Step(30, W, [-410, 0, -140]),
    super::Step(2, M, [-410, 0, -140]),
    super::Step(40, W, [-410, 0, -140]),
    super::Step(80, W, [1200, 100, 700]),
    super::Step(2, R, [1200, 0, 700]),
    super::Step(30, W, [340, 0, 240]),
    super::Step(2, M, [340, 0, 240]),
    super::Step(40, W, [340, 0, 240]),
    super::Step(30, 0, [1250, 0, 800]),
];

const CLIMB: [super::Step; 21] = [
    super::Step(20, 0, [100, 0, -300]),
    super::Step(70, W, [100, 0, -400]),
    super::Step(2, M, [250, 0, -640]),
    super::Step(70, 0, [250, 0, -640]),
    super::Step(50, W, [250, 0, -640]),
    super::Step(20, UP | M, [300, 100, -900]),
    super::Step(80, W, [300, 100, -900]),
    super::Step(2, R, [450, 0, -900]),
    super::Step(36, 0, [450, 0, -900]),
    super::Step(2, R, [450, 0, -900]),
    super::Step(36, 0, [450, 0, -900]),
    super::Step(2, M, [430, 0, -900]),
    super::Step(70, 0, [430, 0, -900]),
    super::Step(60, W, [1100, 100, -700]),
    super::Step(40, W, [1100, 100, -300]),
    super::Step(2, R, [1100, 0, -300]),
    super::Step(40, W, [1500, 100, -100]),
    super::Step(20, UP | R, [1800, 0, -100]),
    super::Step(60, W, [1900, 100, 100]),
    super::Step(40, RH, [2400, 0, 200]),
    super::Step(40, 0, [2400, 0, 200]),
];

const ZIP: [super::Step; 13] = [
    super::Step(20, 0, [1800, 500, -700]),
    super::Step(40, RH, [1800, 500, -700]),
    super::Step(2, LH, [1800, 500, -700]),
    super::Step(12, 0, [1800, 500, -700]),
    super::Step(26, Input::SPACE, [1800, 500, -700]),
    super::Step(14, 0, [1980, 500, -640]),
    super::Step(2, LH, [1980, 500, -640]),
    super::Step(30, 0, [1980, 500, -640]),
    super::Step(30, W, [1950, 500, -300]),
    super::Step(40, W, [1900, 0, -150]),
    super::Step(2, R, [1900, 40, -150]),
    super::Step(70, W, [1450, 40, 130]),
    super::Step(2, L, [1450, 40, 130]),
];
