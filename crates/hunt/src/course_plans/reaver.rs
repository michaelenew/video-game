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
