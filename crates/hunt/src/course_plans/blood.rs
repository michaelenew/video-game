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
