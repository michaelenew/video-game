//! **What a class's runner tries beyond the plain presses** (`crate::course`),
//! each class in a file of its own.

mod blood;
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
        Class::DualMage => dual::gestures(mark),
        Class::BloodMage => blood::gestures(mark),
        Class::Elementalist => elementalist::gestures(mark),
        _ => Vec::new(),
    }
}
