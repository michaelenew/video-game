//! **What a class's runner tries beyond the plain presses** (`crate::course`),
//! each class in a file of its own.

mod blood;
pub mod champion;
mod dual;
mod elementalist;
mod reaver;

use sim::input::Input;
use sim::state::{Action, World};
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

/// The courses with a planned route, written beside their targets
/// (`sim::targetcourses`): the good runner takes them in the table's order
/// and crosses the long gaps as the route says.
pub fn routed(slug: &str) -> bool {
    matches!(slug, "reave" | "tumble" | "shadow" | "mark_and_cut")
}

/// **A long gap, crossed**: which target, how long it has been going, and
/// what the class's movement keeps between frames.
#[derive(Clone, Copy, Debug)]
pub struct Trip {
    target: usize,
    frame: u16,
    mark: u16,
}

impl Trip {
    /// A way to target `i`, if it is far enough to want one and the runner is
    /// free to start.
    pub fn to(w: &World, who: usize, i: usize) -> Option<Trip> {
        let p = &w.players[who];
        let near = match p.class {
            Class::ShadowReaver => 12,
            Class::DualMage => 8,
            _ => return None,
        };
        let ready = match p.mechanic {
            sim::class::Mechanic::Shadow(s) => {
                (matches!(s.doing, sim::class::Ghost::Attending) && s.rest == 0)
                    || reaver::on_the_way(w, who, i)
            }
            _ => true,
        };
        (ready
            && p.grounded
            && matches!(p.action, Action::Free)
            && gap(w, who, i).raw() > Fx::from_int(near).raw())
        .then_some(Trip {
            target: i,
            frame: 0,
            mark: 0,
        })
    }

    /// This frame's input, or `None` when the crossing is over.
    pub fn step(&mut self, w: &World, who: usize) -> Option<Input> {
        if !w.critters[self.target].alive() {
            return None;
        }
        let input = match w.players[who].class {
            Class::ShadowReaver => reaver::travel(self, w, who),
            Class::DualMage => dual::travel(self, w, who),
            _ => None,
        };
        self.frame += 1;
        input
    }
}

/// How far target `i` is, along the floor.
fn gap(w: &World, who: usize, i: usize) -> Fx {
    let to = w.critters[i].pos.sub(w.players[who].pos);
    V3::new(to.x, Fx::ZERO, to.z).flat_len()
}

/// The look that puts the crosshair on `to`, with `bits` held.
fn looking(w: &World, who: usize, bits: u16, to: V3) -> Input {
    let p = &w.players[who];
    let d = to.sub(p.pos);
    let aim = crate::turns_to_aim(sim::math::atan2_turns(d.z, d.x));
    let pitch = sim::aim::look_onto(p.pos, aim, p.aloft, p.clear, to);
    Input::looking_at(bits, aim, pitch)
}
