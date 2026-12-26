//! **Old bone**: the great skeleton in the bowl over the pit and the small
//! picked ones by the sinkhole. Weathered, never white: grey-tan, darker at
//! the foot and green where the grass has it.

use crate::palette::Palette;
use crate::tint;

const BONE: [f32; 3] = [0.82, 0.77, 0.63];
const PALE: [f32; 3] = [0.93, 0.89, 0.76];
const OLD: [f32; 3] = [0.55, 0.50, 0.38];
/// The dark inside a socket or a crack.
const HOLLOW: [f32; 3] = [0.085, 0.072, 0.058];
/// The inside of a break.
const BROKEN: [f32; 3] = [0.46, 0.34, 0.22];

/// **The bone**: `tone` 0 (stained, in a crease) to 1 (a worn ridge), `up`
/// the height over the ground, metres.
pub fn bone(p: &Palette, tone: f32, up: f32) -> [f32; 3] {
    let t = tone.clamp(0.0, 1.0);
    let c = if t < 0.5 {
        tint::mix(p.surface(OLD), p.surface(BONE), t * 2.0)
    } else {
        tint::mix(p.surface(BONE), p.surface(PALE), t * 2.0 - 1.0)
    };
    // The damp of the foot, then the moss on it.
    let damp = 1.0 - (up / 0.8).clamp(0.0, 1.0);
    let c = tint::mix(c, p.surface(OLD), 0.55 * damp);
    let moss = (1.0 - ((up - 0.05) / 0.4).clamp(0.0, 1.0)) * (1.2 - t);
    tint::mix(c, p.moss(), moss.clamp(0.0, 0.6)).map(|v| v.clamp(0.0, 1.0))
}

/// **A shell**: paler than the bone, its specks and its foot darker.
pub fn shell(p: &Palette, tone: f32, up: f32) -> [f32; 3] {
    let c = tint::mix(p.surface(OLD), p.surface(PALE), tone.clamp(0.0, 1.0));
    let damp = 1.0 - (up / 0.18).clamp(0.0, 1.0);
    tint::mix(c, p.surface(OLD), 0.6 * damp).map(|v| v.clamp(0.0, 1.0))
}

pub fn hollow(p: &Palette) -> [f32; 3] {
    p.surface(HOLLOW).map(|v| v.clamp(0.0, 1.0))
}

pub fn broken(p: &Palette, k: f32) -> [f32; 3] {
    let c = p.surface(BROKEN);
    c.map(|v| (v * (0.7 + 0.6 * k)).clamp(0.0, 1.0))
}
