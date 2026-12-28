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
        "chain_jump" => Some(&CHAINJUMP),
        "span" => Some(&SPAN),
        _ => None,
    }
}

const L: u16 = Input::W | Input::LEFT;
const R: u16 = Input::W | Input::RIGHT;
const UP: u16 = Input::W | Input::SPACE;

// Headings off the yard's length, looked at from far off: fifty degrees
// toward the far side and toward the near one.
const FAR: [i32; 3] = [13000, 100, 15500];
const NEAR: [i32; 3] = [13000, 100, -15500];
// The far heading, looked up: a ride that climbs.
const HIGH: [i32; 3] = [13000, 9000, 15500];

const DARK: [super::Step; 17] = [
    super::Step(20, 0, FAR),
    super::Step(14, UP, FAR),
    super::Step(24, L, FAR),
    super::Step(24, R, FAR),
    super::Step(24, L, FAR),
    super::Step(14, UP, NEAR),
    super::Step(24, R, NEAR),
    super::Step(24, L, NEAR),
    super::Step(14, UP, FAR),
    super::Step(24, R, FAR),
    super::Step(24, L, FAR),
    super::Step(60, MH, NEAR),
    super::Step(14, UP, FAR),
    super::Step(24, L, FAR),
    super::Step(24, R, FAR),
    super::Step(24, L, FAR),
    super::Step(30, 0, FAR),
];
/// **Light**: two strikes of light to fill the bar, hopping; the lance held
/// down the yard; and hops on after it.
const LIGHT: [super::Step; 18] = [
    super::Step(20, 0, NEAR),
    super::Step(14, UP, NEAR),
    super::Step(24, R, NEAR),
    super::Step(24, L, NEAR),
    super::Step(14, UP, FAR),
    super::Step(24, R, FAR),
    super::Step(24, L, FAR),
    super::Step(32, RH, NEAR),
    super::Step(30, W, NEAR),
    super::Step(14, UP, NEAR),
    super::Step(24, R, NEAR),
    super::Step(24, L, NEAR),
    super::Step(14, UP, FAR),
    super::Step(24, R, FAR),
    super::Step(24, L, FAR),
    super::Step(24, L, NEAR),
    super::Step(24, R, NEAR),
    super::Step(30, 0, NEAR),
];

const M: u16 = Input::W | Input::MIDDLE;
// The holds: no walking in them.
const MH: u16 = Input::MIDDLE;
const RH: u16 = Input::RIGHT;
const W: u16 = Input::W;

/// **The chain**: chain one from a hop, ride the chain down the yard, hop on,
/// chain the next, ride again, and one last chain.
const CHAIN: [super::Step; 15] = [
    super::Step(20, 0, FAR),
    super::Step(60, MH, FAR),
    super::Step(14, UP, NEAR),
    super::Step(24, L, NEAR),
    super::Step(34, M, NEAR),
    super::Step(60, MH, FAR),
    super::Step(14, UP, NEAR),
    super::Step(24, L, NEAR),
    super::Step(34, M, NEAR),
    super::Step(60, MH, FAR),
    super::Step(14, UP, NEAR),
    super::Step(24, L, NEAR),
    super::Step(34, M, NEAR),
    super::Step(60, MH, HIGH),
    super::Step(30, 0, FAR),
];

/// **Both hands**: the two strikes by turns, one on top of the other, post
/// after post, a jump between.
const BOTH: [super::Step; 20] = [
    super::Step(20, 0, [-2000, 100, 0]),
    super::Step(14, UP, [-2000, 100, 0]),
    super::Step(24, L, [-2000, 380, 0]),
    super::Step(24, R, [-2000, 380, 0]),
    super::Step(14, UP, [-1413, 370, -348]),
    super::Step(24, L, [-1413, 370, -348]),
    super::Step(24, R, [-1413, 370, -348]),
    super::Step(14, UP, [-810, 100, -89]),
    super::Step(24, L, [-810, 100, -89]),
    super::Step(24, R, [-810, 100, -89]),
    super::Step(14, UP, [-116, 450, -544]),
    super::Step(24, L, [-116, 450, -544]),
    super::Step(24, R, [-116, 450, -544]),
    super::Step(14, UP, [760, 250, -95]),
    super::Step(24, L, [760, 250, -95]),
    super::Step(24, R, [760, 250, -95]),
    super::Step(14, UP, [1637, 250, -683]),
    super::Step(24, L, [1637, 250, -683]),
    super::Step(24, R, [1637, 250, -683]),
    super::Step(30, 0, [3000, 100, 0]),
];

const SPAN: [super::Step; 21] = [
    super::Step(20, 0, [300, 100, -500]),
    super::Step(150, W, [300, 100, -550]),
    super::Step(6, UP, [300, 420, -700]),
    super::Step(24, L, [300, 420, -700]),
    super::Step(24, R, [300, 520, -900]),
    super::Step(40, W, [300, 100, -900]),
    super::Step(2, R, [500, 300, -900]),
    super::Step(30, 0, [500, 300, -900]),
    super::Step(20, W, [1900, 100, -700]),
    super::Step(6, UP, [1900, 500, -700]),
    super::Step(70, MH, [1900, 500, -700]),
    super::Step(30, UP, [1900, 500, -700]),
    super::Step(24, L, [1900, 420, -720]),
    super::Step(24, R, [1900, 420, -720]),
    super::Step(24, L, [1900, 420, -720]),
    super::Step(50, W, [2500, 100, -300]),
    super::Step(50, 0, [2500, 100, -300]),
    super::Step(24, R, [2500, 40, -300]),
    super::Step(24, L, [2700, 40, -200]),
    super::Step(50, RH, [2900, 40, -100]),
    super::Step(30, 0, [2900, 40, -100]),
];

const CHAINJUMP: [super::Step; 13] = [
    super::Step(20, 0, [300, 100, -500]),
    super::Step(150, W, [300, 100, -550]),
    super::Step(6, UP, [300, 420, -700]),
    super::Step(24, L, [300, 420, -700]),
    super::Step(24, R, [300, 520, -900]),
    super::Step(40, W, [300, 100, -900]),
    super::Step(2, R, [500, 300, -900]),
    super::Step(30, 0, [3000, 0, -1100]),
    super::Step(45, MH, [3000, 0, -1100]),
    super::Step(11, Input::SPACE, [2750, 730, -1150]),
    super::Step(2, Input::SPACE | Input::LEFT, [2750, 730, -1150]),
    super::Step(7, Input::SPACE, [2750, 730, -1150]),
    super::Step(60, 0, [2750, 730, -1150]),
];
