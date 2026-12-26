//! **What a class's runner tries beyond the plain presses** (`crate::course`):
//! a hold that is its own length, a blow that takes two. Each class in a file
//! of its own.

mod dual;
mod elementalist;
mod reaver;

use sim::Class;
use sim::targets::Mark;

use crate::course::Gesture;

/// The extra gestures that might answer `mark`, for `class`.
pub fn gestures(class: Class, mark: Mark) -> Vec<Gesture> {
    match class {
        Class::ShadowReaver => reaver::gestures(mark),
        Class::Elementalist => elementalist::gestures(mark),
        Class::DualMage => dual::gestures(mark),
        _ => Vec::new(),
    }
}
