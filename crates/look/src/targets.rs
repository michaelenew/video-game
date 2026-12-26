//! **The challenge courses' targets** (`sim::targets`): what colour each
//! click's mark is, and what shape.
//!
//! A target says what it wants twice, by shape and by colour, so that either
//! alone is enough: the sword a blue diamond, the hammer an orange square,
//! the spear a green disc, straw a pale eight-sided one. The glyph on it is
//! the weapon, in ink. Drawn unlit: a mark is a sign, and reads the same in
//! shade as in sun.

use sim::targets::Click;

/// The board's colour, by the click it asks for; `None` is straw.
pub const fn board(click: Option<Click>) -> [f32; 3] {
    match click {
        Some(Click::Left) => [0.12, 0.50, 1.00],
        Some(Click::Middle) => [1.00, 0.42, 0.02],
        Some(Click::Right) => [0.10, 0.80, 0.28],
        None => [0.93, 0.82, 0.45],
    }
}

/// The glyph, and everything written on a board.
pub const INK: [f32; 3] = [0.02, 0.03, 0.06];
/// The rim round a board, the wings and the chevron: what says *how*.
pub const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
/// The stake under a standing one, and a pip already struck.
pub const DARK: [f32; 3] = [0.10, 0.09, 0.09];
