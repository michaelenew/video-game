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
