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
/// The rock the source keeps wet: a face of it, `up` its normal's height,
/// `own` its number 0 to 1; mossed where asked.
pub fn wet_rock(up: f32, own: f32, moss: bool) -> [f32; 3] {
    if moss {
        return [0.17 + 0.09 * own, 0.30 + 0.12 * own, 0.07];
    }
    let light = 0.80 + 0.30 * own + 0.22 * up.max(0.0);
    [0.24 * light, 0.23 * light, 0.23 * light]
}

/// A fern's frond.
pub fn fern(own: f32) -> [f32; 3] {
    [0.16 + 0.14 * own, 0.40 + 0.16 * own, 0.09]
}

/// A reed's foot, its tip, and its seed head.
pub const REED: [[f32; 3]; 3] = [[0.30, 0.40, 0.12], [0.62, 0.64, 0.28], [0.34, 0.22, 0.12]];
