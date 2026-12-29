//! The art direction, with no engine in it.
//!
//! The same arrangement `view` has for presentation logic, and for the same
//! reason: everything here is a pure function from a handful of numbers to a
//! colour, so it can be looked at, tested and iterated on without launching a
//! game.
//!
//! That matters more than it sounds. **There will not be a developer for this
//! game forever**, so the cost that counts is not these arenas -- it is the
//! next one. A sky you can only judge by starting a fight, walking somewhere
//! the sky is visible and taking a screenshot is a minute apiece and the wrong
//! minute: what you are judging is a gradient, and a gradient does not need a
//! game to exist. `cargo run -p look --example skies` draws all of them at once.
//!
//! The loop this is built for, in order: **derive, look, tweak, fold back.**
//! A new arena gets a sky from one colour. Somebody looks at the sheet. What
//! they change by hand is a tweak. What the tweak turns out to be *generally*
//! true about is moved into the derivation, so the next arena starts closer.

pub mod beacon;
pub mod bowl;
pub mod brackenmaw;
pub mod brood;
mod brood_coats;
pub mod camp;
pub mod cave;
pub mod class;
pub mod climb;
pub mod cover;
pub mod crystal;
pub mod edge;
pub mod eyeview;
pub mod fall;
pub mod fallen;
pub mod flash;
pub mod growth;
pub mod hide;
pub mod hit;
pub mod hunter;
pub mod introcast;
pub mod lightwell;
pub mod magic;
pub mod marks;
pub mod morsel;
pub mod palette;
pub mod party;
pub mod pod;
pub mod river;
pub mod sheet;
pub mod skies;
pub mod sky;
pub mod stone;
pub mod strew;
pub mod strokes;
pub mod summit;
pub mod swatch;
pub mod targets;
pub mod thread;
pub mod tint;
pub mod waders;
pub mod wash;

pub use edge::Edge;
pub use palette::{Bounce, Palette};
pub use sky::Sky;
pub use wash::Wash;
