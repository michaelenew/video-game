//! **Where the roof's two holes are**, for the drawing of their throats
//! (`docs/world/roof/light-plan.md`, step 2; `sim::underfall::roof`). The roof
//! is 55 m of rock, and at each of its two holes the rock round the opening is
//! the one stone in the pit the day reaches. How a slab's face on a hole is
//! drawn -- as beds of rock lit from the sky end down -- is `forms::cavern`;
//! this is only the question it asks, how far a map point is from a hole.

use std::sync::OnceLock;

/// The two holes' outlines, in map metres.
fn holes() -> &'static [Vec<[f32; 2]>; 2] {
    static HOLES: OnceLock<[Vec<[f32; 2]>; 2]> = OnceLock::new();
    HOLES.get_or_init(|| look::lightwell::holes().map(|h| h.outline))
}

/// How far a map point is from the nearest hole's edge, metres (flat).
pub fn from_a_hole(x: f32, z: f32) -> f32 {
    holes()
        .iter()
        .map(|o| distance_to(o, x, z))
        .fold(f32::MAX, f32::min)
}

/// Is a map point nearer the great fall's hole than the new one? The fall's
/// hole is `look::lightwell::holes()[1]`, and its throat is the brighter one
/// (`look::cave::THROAT_GAIN_FALL`).
pub fn at_the_fall(x: f32, z: f32) -> bool {
    let [new, fall] = holes();
    distance_to(fall, x, z) < distance_to(new, x, z)
}

/// How far a map point is from an outline's edge, metres (flat).
fn distance_to(outline: &[[f32; 2]], x: f32, z: f32) -> f32 {
    let mut best = f32::MAX;
    let n = outline.len();
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        let (ab, ap) = ([b[0] - a[0], b[1] - a[1]], [x - a[0], z - a[1]]);
        let l2 = ab[0] * ab[0] + ab[1] * ab[1];
        let t = if l2 > 0.0 {
            ((ap[0] * ab[0] + ap[1] * ab[1]) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (dx, dz) = (ap[0] - ab[0] * t, ap[1] - ab[1] * t);
        best = best.min((dx * dx + dz * dz).sqrt());
    }
    best
}
