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

/// The scripts of her courses: she never walks -- a hop after every auto,
/// held on down the yard.
pub fn script(slug: &str) -> Option<&'static [super::Step]> {
    match slug {
        "dark" => Some(&DARK),
        "light" => Some(&LIGHT),
        "chain" => Some(&CHAIN),
        "both_hands" => Some(&BOTH),
        _ => None,
    }
}

const AHEAD: [i32; 3] = [3000, 100, 0];
const L: u16 = Input::W | Input::LEFT;
const R: u16 = Input::W | Input::RIGHT;
const UP: u16 = Input::W | Input::SPACE;

/// **Dark**: dark and light by turns, a jump between each pair.
const DARK: [super::Step; 16] = [
    super::Step(20, 0, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(14, UP, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(30, L, AHEAD),
    super::Step(14, UP, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(30, R, AHEAD),
    super::Step(14, UP, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(30, 0, AHEAD),
];

/// **Light**: two strikes of light to fill the bar, hopping; the lance held
/// down the yard; and hops on after it.
const LIGHT: [super::Step; 14] = [
    super::Step(20, 0, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(26, R, AHEAD),
    super::Step(60, Input::RIGHT, [500, 80, 0]),
    super::Step(20, UP, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(30, L, AHEAD),
    super::Step(14, UP, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(30, R, AHEAD),
    super::Step(20, 0, AHEAD),
];

const M: u16 = Input::W | Input::MIDDLE;

/// **The chain**: chain one from a hop, ride the chain down the yard, hop on,
/// chain the next, ride again, and one last chain.
const CHAIN: [super::Step; 11] = [
    super::Step(20, 0, AHEAD),
    super::Step(34, M, [-1400, 100, 0]),
    super::Step(60, Input::MIDDLE, [-900, 80, 0]),
    super::Step(14, UP, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(34, M, [1100, 100, 0]),
    super::Step(60, Input::MIDDLE, [1100, 80, 0]),
    super::Step(14, UP, AHEAD),
    super::Step(34, M, [2500, 100, 0]),
    super::Step(30, 0, AHEAD),
];

/// **Both hands**: the two strikes by turns, one on top of the other, post
/// after post, a jump between.
const BOTH: [super::Step; 13] = [
    super::Step(20, 0, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(14, UP, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(14, UP, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(24, R, AHEAD),
    super::Step(24, L, AHEAD),
    super::Step(30, 0, AHEAD),
];
