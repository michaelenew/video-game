//! **The Elementalist's**: the stone held so that it races, the ball held
//! until it is big, and a fire lit under the thing and wind sent through it.

use sim::input::Input;
use sim::targets::{Click, Mark, Use};

use crate::course::{Gesture, Then};

pub fn gestures(mark: Mark) -> Vec<Gesture> {
    let low = |button: u16, hold: u16| Gesture {
        hold,
        floor: true,
        ..Gesture::tap(button)
    };
    match (mark.click, mark.using) {
        (Some(Click::Left), Use::Held) => {
            [30, 60].into_iter().map(|h| low(Input::LEFT, h)).collect()
        }
        (Some(Click::Right), Use::Any | Use::Tap | Use::Held) => {
            [30, 60].into_iter().map(|h| low(Input::RIGHT, h)).collect()
        }
        (Some(Click::Right), Use::Lit) => {
            let mut out = Vec::new();
            // Fire at its feet, then a ball rolled into it or a gale through.
            for at in [30, 45] {
                out.push(Gesture {
                    then: Some(Then {
                        at,
                        button: Input::RIGHT,
                        hold: 30,
                        floor: true,
                    }),
                    ..low(Input::MIDDLE, 2)
                });
                out.push(Gesture {
                    jump: true,
                    then: Some(Then {
                        at: at + 12,
                        button: Input::RIGHT,
                        hold: 2,
                        floor: false,
                    }),
                    ..low(Input::MIDDLE, 2)
                });
            }
            // Over a fire already burning.
            out.extend([10, 30].into_iter().map(|h| low(Input::RIGHT, h)));
            out
        }
        _ => Vec::new(),
    }
}
