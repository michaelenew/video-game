//! **The Dual mage's**: the long holds, held for as long as they take.

use sim::input::Input;
use sim::targets::{Click, Mark, Use};

use crate::course::Gesture;

pub fn gestures(mark: Mark) -> Vec<Gesture> {
    let button = match mark.click {
        Some(Click::Left) => Input::LEFT,
        Some(Click::Middle) => Input::MIDDLE,
        Some(Click::Right) => Input::RIGHT,
        None => return Vec::new(),
    };
    if mark.using != Use::Held {
        return Vec::new();
    }
    [false, true]
        .into_iter()
        .map(|through| Gesture {
            lead: false,
            jump: false,
            rush: false,
            button,
            at: 0,
            hold: 60,
            walk: false,
            floor: false,
            through,
            then: None,
        })
        .collect()
}
