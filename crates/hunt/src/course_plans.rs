//! **What a class's runner tries beyond the plain presses** (`crate::course`),
//! each class in a file of its own.

mod blood;
pub mod champion;
mod dual;
mod elementalist;
mod reaver;

use sim::input::Input;
use sim::state::World;
use sim::targets::Mark;
use sim::{Class, Fx, V3};

use crate::course::Gesture;

/// The extra gestures that might answer `mark`, for `class`.
pub fn gestures(class: Class, mark: Mark) -> Vec<Gesture> {
    match class {
        Class::ShadowReaver => reaver::gestures(mark),
        Class::DualMage => dual::gestures(mark),
        Class::BloodMage => blood::gestures(mark),
        Class::Elementalist => elementalist::gestures(mark),
        Class::Champion => champion::gestures(mark),
        _ => Vec::new(),
    }
}

/// **One leg of a script**: for so many frames, these buttons down and the
/// crosshair on this point (centimetres).
#[derive(Clone, Copy, Debug)]
pub struct Step(pub u16, pub u16, pub [i32; 3]);

/// The script a course is run by, written for it: the good runner plays it,
/// and the course's targets stand where it strikes.
pub fn script(slug: &str) -> Option<&'static [Step]> {
    reaver::script(slug)
        .or_else(|| dual::script(slug))
        .or_else(|| elementalist::script(slug))
        .or_else(|| blood::script(slug))
}

/// The script of a part of the gauntlet, the Reaver's hard course.
pub fn gauntlet(slug: &str, section: u8) -> Option<&'static [Step]> {
    (slug == "gauntlet")
        .then(|| reaver::parts(section))
        .flatten()
}

/// This frame of a script.
pub fn play(script: &[Step], frame: u32, w: &World, who: usize) -> Input {
    let mut left = frame;
    let mut now = Step(0, 0, [0, 100, 0]);
    for step in script {
        now = *step;
        if left < step.0 as u32 {
            // A click is two frames; anything else is held for the step.
            let click =
                sim::input::Input::LEFT | sim::input::Input::RIGHT | sim::input::Input::MIDDLE;
            // One with no walking in it is a hold: a lance, a ride.
            if left >= 2 && (now.1 & Input::W != 0 || w.players[who].class == Class::ShadowReaver) {
                now.1 &= !(click | Input::SHIFT);
            }
            // Her jumps are full ones: space stays down for its step.
            if left >= 3 && w.players[who].class == Class::ShadowReaver {
                now.1 &= !Input::SPACE;
            }
            break;
        }
        left -= step.0 as u32;
        now.1 = 0;
    }
    let [x, y, z] = now.2;
    let cm = |v: i32| Fx::ratio(v, 100);
    looking(w, who, now.1, V3::new(cm(x), cm(y), cm(z)))
}

/// The look that puts the crosshair on `to`, with `bits` held.
fn looking(w: &World, who: usize, bits: u16, to: V3) -> Input {
    let p = &w.players[who];
    let d = to.sub(p.pos);
    let aim = crate::turns_to_aim(sim::math::atan2_turns(d.z, d.x));
    let pitch = sim::aim::look_onto(p.pos, aim, p.aloft, p.clear, to);
    Input::looking_at(bits, aim, pitch)
}
