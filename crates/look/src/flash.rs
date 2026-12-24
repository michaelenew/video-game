//! **The flash that is seen coming** (the animal that teaches the dodge, and
//! any with a gland of light): what its gland, halo, ring and burst do, by how
//! far through its windup it is (`sim::breed::world::light_cue`).

/// The gland at the start of its swell and at the end of it.
pub const YELLOW: [f32; 3] = [1.0, 0.82, 0.18];
pub const WHITE: [f32; 3] = [1.0, 0.98, 0.86];
/// And after, for as long as it cannot flash.
pub const DULL: [f32; 3] = [0.23, 0.20, 0.10];
/// The ring on the ground and the halo.
pub const RING: [f32; 3] = [1.0, 0.85, 0.30];
/// The share of the windup the breath in takes, and how small it goes.
pub const BREATH: f32 = 0.1;
pub const IN: f32 = 0.9;
/// How big the gland is at the end.
pub const FULL: f32 = 1.5;
/// The ring shows from this far through.
pub const RING_FROM: f32 = 2.0 / 3.0;
/// Frames the burst is drawn: how far out its shell is on each, as a share of
/// the reach, and how much of it there is. **Never a white picture.**
pub const BURST: [(f32, f32); 3] = [(0.5, 0.22), (0.8, 0.15), (1.0, 0.08)];
/// How dark the body goes round a full gland.
pub const BODY_DIM: f32 = 0.6;

/// How big the gland is, as a share of itself.
pub fn swell(progress: f32) -> f32 {
    let p = progress.clamp(0.0, 1.0);
    if p < BREATH {
        1.0 - (1.0 - IN) * (p / BREATH)
    } else {
        let k = (p - BREATH) / (1.0 - BREATH);
        IN + (FULL - IN) * k
    }
}

/// Its colour: yellow, whiter as it fills.
pub fn colour(progress: f32) -> [f32; 3] {
    let k = progress.clamp(0.0, 1.0).powi(2);
    std::array::from_fn(|i| YELLOW[i] + (WHITE[i] - YELLOW[i]) * k)
}

/// The least a gland is drawn across, metres, at rest size: the teacher's
/// is a knob at its throat, mostly inside it, and its swelling could not be
/// seen.
pub const LEAST: f32 = 0.34;

/// The halo's radius in metres, about a gland `size` metres through.
pub fn halo(progress: f32, size: f32) -> f32 {
    let p = progress.clamp(0.0, 1.0);
    size.max(LEAST) * (0.7 + 2.8 * p.powf(1.4))
}

/// How far out the ring on the ground is, as a share of the reach; none
/// before the last third.
pub fn ring(progress: f32) -> Option<f32> {
    let k = (progress.min(1.0) - RING_FROM) / (1.0 - RING_FROM);
    (k > 0.0).then(|| (0.25 + 0.75 * (k * 1.15).min(1.0)).min(1.0))
}

/// What is left of the body's own colour.
pub fn body(progress: f32) -> f32 {
    1.0 - (1.0 - BODY_DIM) * progress.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_breathes_in_then_fills_and_the_ring_ends_at_the_reach() {
        assert_eq!(swell(0.0), 1.0);
        assert!((swell(BREATH) - IN).abs() < 1e-4);
        assert!((swell(1.0) - FULL).abs() < 1e-4);
        assert!(ring(0.6).is_none());
        assert_eq!(ring(1.0), Some(1.0));
        let mut last = 0.0;
        for k in 0..=20 {
            let r = ring(RING_FROM + k as f32 / 60.0 + 0.001).unwrap_or(last);
            assert!(r >= last);
            last = r;
        }
        assert!(BURST.iter().all(|b| b.1 < 0.25));
        assert_eq!(BURST[2].0, 1.0);
    }
}
