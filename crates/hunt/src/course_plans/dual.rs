//! **The Dual mage's**: the long holds, held for as long as they take.

use sim::input::Input;
use sim::state::World;
use sim::targets::{Click, Mark, Use};
use sim::{Fx, V3};

use super::{Trip, gap, looking};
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

/// **She never walks**: a jump, and an auto and its hop every time she is
/// free, the two hands by turns, held toward the thing.
pub(super) fn travel(trip: &mut Trip, w: &World, who: usize) -> Option<Input> {
    let p = &w.players[who];
    if gap(w, who, trip.target).raw() < Fx::from_int(6).raw() {
        return None;
    }
    let at = w.critters[trip.target].pos;
    let ahead = V3::new(at.x, at.y.add(Fx::ONE), at.z);
    let beat = trip.frame % 22;
    let mut bits = Input::W;
    if p.grounded && beat < 14 && (trip.frame / 22).is_multiple_of(3) {
        bits |= Input::SPACE;
    } else if beat < 2 {
        bits |= if (trip.frame / 22).is_multiple_of(2) {
            Input::LEFT
        } else {
            Input::RIGHT
        };
    }
    (trip.frame < 400).then(|| looking(w, who, bits, ahead))
}
