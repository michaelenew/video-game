//! **The flash that is seen coming** (the animal that teaches the dodge, and
//! any with a gland of light): what its gland, halo, ring and burst do, by how
//! far through its windup it is (`sim::breed::world::light_cue`).

/// The gland as it fills, and at its fullest.
pub const YELLOW: [f32; 3] = [1.0, 0.82, 0.18];
pub const WHITE: [f32; 3] = [1.0, 0.98, 0.86];
/// And after its flash, for as long as it cannot flash again.
pub const DULL: [f32; 3] = [0.23, 0.20, 0.10];
/// The ring on the ground, the halo and the burst.
pub const RING: [f32; 3] = [1.0, 0.85, 0.30];
/// The share of the windup the breath in takes: **the gland is dark and drawn
/// in from the first frame of it**, so that something has changed at once.
pub const BREATH: f32 = 0.2;
pub const IN: f32 = 0.8;
/// How much of its light is left through the breath.
pub const HELD: f32 = 0.22;
/// By here it has its yellow back.
pub const LIT: f32 = 0.32;
/// How big the gland is at the end.
pub const FULL: f32 = 1.5;
/// The ring shows from here, and stands whole from [`RING_FULL`] on.
pub const RING_FROM: f32 = 0.45;
pub const RING_FULL: f32 = 0.75;
/// The frames of the burst: how strong its soft ball of light is on each, how
/// strong its streaks, and how wide they are at the gland, metres. **It is all
/// there on the frame it hurts and only fades: nothing travels outward
/// afterwards**, or it would say to run from a wave.
pub const BURST: [(f32, f32, f32); 7] = [
    (0.021, 0.44, 0.060),
    (0.017, 0.35, 0.048),
    (0.013, 0.27, 0.038),
    (0.009, 0.20, 0.030),
    (0.006, 0.14, 0.022),
    (0.004, 0.08, 0.015),
    (0.002, 0.035, 0.009),
];
/// How many streaks run from the gland to the reach.
pub const STREAKS: usize = 11;
/// How dark the body goes round a full gland.
pub const BODY_DIM: f32 = 0.6;

/// How big the gland is, as a share of itself.
pub fn swell(progress: f32) -> f32 {
    let p = progress.clamp(0.0, 1.0);
    if p < BREATH {
        IN
    } else {
        IN + (FULL - IN) * (p - BREATH) / (1.0 - BREATH)
    }
}

/// Its colour: dark through the breath, its yellow back quickly, and whiter
/// as it fills.
pub fn colour(progress: f32) -> [f32; 3] {
    let p = progress.clamp(0.0, 1.0);
    let back = ((p - BREATH) / (LIT - BREATH)).clamp(0.0, 1.0);
    let light = HELD + (1.0 - HELD) * back;
    let white = ((p - LIT) / (1.0 - LIT)).clamp(0.0, 1.0).powf(1.5);
    std::array::from_fn(|i| (YELLOW[i] + (WHITE[i] - YELLOW[i]) * white) * light)
}

/// The least a gland is drawn across, metres, at rest size: the teacher's is a
/// knob at its throat, mostly inside it, and its swelling could not be seen.
pub const LEAST: f32 = 0.34;

/// The halo's radius in metres, about a gland `size` metres through: none
/// through the breath.
pub fn halo(progress: f32, size: f32) -> Option<f32> {
    let p = progress.clamp(0.0, 1.0);
    (p >= BREATH).then(|| size.max(LEAST) * (0.7 + 2.8 * p.powf(1.4)))
}

/// How far out the ring on the ground is, as a share of the reach.
pub fn ring(progress: f32) -> Option<f32> {
    let k = (progress - RING_FROM) / (RING_FULL - RING_FROM);
    (k > 0.0).then(|| 0.3 + 0.7 * k.min(1.0))
}

/// What is left of the body's own colour.
pub fn body(progress: f32) -> f32 {
    1.0 - (1.0 - BODY_DIM) * (0.3 + 0.7 * progress.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_dark_at_once_then_fills_and_the_ring_stands_whole_before_the_flash() {
        assert!(colour(0.0)[0] < YELLOW[0] * 0.3);
        assert_eq!(swell(0.0), IN);
        assert!((swell(1.0) - FULL).abs() < 1e-4);
        assert!(halo(0.1, 0.3).is_none());
        assert!(ring(RING_FROM).is_none());
        assert_eq!(ring(RING_FULL), Some(1.0));
        assert_eq!(ring(1.0), Some(1.0));
        assert!(BURST.windows(2).all(|w| w[1].0 < w[0].0 && w[1].1 < w[0].1));
        assert!((6..=8).contains(&BURST.len()));
    }
}
