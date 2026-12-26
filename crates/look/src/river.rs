//! **The bowl's river as water that flows**: the colours `game::river` and
//! `river.wgsl` draw it with. sRGB, unlit and fogged like the great fall,
//! whose colours ([`crate::fall`]) it takes where it goes over the lip.

/// Water deep enough to hide its bed: a deep blue green.
pub const DEEP: [f32; 3] = [0.05, 0.27, 0.32];
/// Water over a shallow bed: paler, greener.
pub const SHALLOW: [f32; 3] = [0.16, 0.48, 0.45];
/// The sky it gives back, seen low.
pub const SKY: [f32; 3] = [0.56, 0.74, 0.90];
/// Broken water: fords, stones, the lip.
pub const FOAM: [f32; 3] = [0.90, 0.96, 0.95];
/// A glint of the sun.
pub const GLINT: [f32; 3] = [0.90, 0.98, 1.0];
/// The bank the water has just left: darkened earth.
pub const WET: [f32; 3] = [0.15, 0.12, 0.08];
/// What a falling strand goes into, down the hole.
pub const DARK: [f32; 3] = [0.02, 0.05, 0.10];
/// The dark inside the great spring's opening.
pub const MOUTH: [f32; 3] = [0.015, 0.025, 0.035];
/// A reed's foot, its tip, and its seed head.
pub const REED: [[f32; 3]; 3] = [[0.30, 0.40, 0.12], [0.62, 0.64, 0.28], [0.34, 0.22, 0.12]];
