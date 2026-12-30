//! **The lights of the Underfall's one-minute climb** (`sim::underfall::seam`,
//! drawn by `game::climblight`): the slabs that rise, the rests' crystals dark
//! and lit, the light a faller is carried back as, and the stones between two
//! rests. All of it is the crystals' own blue ([`crate::crystal`]).
//!
//! Colours are sRGB, each channel at or under one. The strengths are alphas of
//! light added to the picture: at nought it is not there.

use crate::tint::mix;

/// The blue a rim, a mote and a spark are: the crystals' own light.
pub const GLOW: [f32; 3] = crate::crystal::LIGHT;
/// The deeper blue of a halo or a pool: the crystals' own halo.
pub const DEEP: [f32; 3] = crate::crystal::HALO;
/// The nearly white heart of what is brightest.
pub const CORE: [f32; 3] = [0.78, 0.98, 1.0];

/// Crystal at the water's edge. Tip offsets and shoulder radii in metres
/// from the first small light. Lean the tallest facets out over the pool.
/// Keep the middle of the rock clear and the profile distinct from the
/// single tall crystal of a checkpoint, including in silhouette.
pub const SHORE_FAN: [([f32; 3], f32); 7] = [
    ([0.34, 2.26, 0.47], 0.29),
    ([1.24, 1.30, 0.09], 0.24),
    ([-0.58, 1.56, 0.70], 0.22),
    ([0.07, 1.08, -0.78], 0.21),
    ([0.84, 0.77, 0.94], 0.18),
    ([-0.49, 0.58, -0.28], 0.13),
    ([0.74, 0.41, -0.46], 0.12),
];

/// Height, radius and intensity of the glow caught between those facets.
pub const SHORE_CORE: (f32, f32, f32) = (0.91, 1.32, HALO * 2.4);

/// **A crystal not yet reached**: dark glass, `t` of the way from root to tip.
/// A facet toward the light catches a little, so it reads as a thing and not a
/// hole in the picture.
pub fn glass(t: f32, facet: f32) -> [f32; 3] {
    let c = mix([0.02, 0.05, 0.11], [0.10, 0.22, 0.34], t.clamp(0.0, 1.0));
    let k = 0.55 + 0.75 * facet.clamp(0.0, 1.0);
    c.map(|v| (v * k).clamp(0.0, 1.0))
}

/// **A slab's rim**: the share of its glow it keeps while nobody is on it, and
/// the strength of the glow, of the thin rays at its corners, of the motes that
/// rise from it and of the light that streams down while it rises.
pub const SLAB_IDLE: f32 = 0.34;
pub const SLAB_RIM: f32 = 0.95;
pub const SLAB_RAY: f32 = 0.55;
pub const SLAB_MOTE: f32 = 1.0;
pub const SLAB_STREAM: f32 = 0.55;
/// How high the motes rise from a slab's rim, and how far the light hangs
/// under it, metres.
pub const MOTE_RISE: f32 = 4.5;
pub const STREAM_FALL: f32 = 7.0;
/// Frames of its rise over which a slab wakes, and over which the light under
/// it goes out as it arrives.
pub const WAKE_FRAMES: f32 = 24.0;

/// **A rest**: the ember in an unreached crystal's root, the beacon of the one
/// to reach next, and a lit one's halo and its pool on the rock.
pub const EMBER: f32 = 0.9;
/// How far the next rest's crystal is from dark glass toward a lit one.
pub const NEXT: f32 = 0.6;
pub const BEACON: f32 = 0.9;
pub const HALO: f32 = 0.22;
/// The light inside a lit crystal, at its root.
pub const WITHIN: f32 = 0.55;
pub const POOL: f32 = 0.42;

/// **The stones of the burst** a lit rest shows: how strong their light is.
pub const STONE: f32 = 0.55;
/// What the eye's words (`eye::climb`) count each further stone of a burst as
/// keeping.
pub const STONE_FADE: f32 = 0.78;

/// **The light a faller is**: the streak's strength.
pub const STREAK: f32 = 0.95;
/// And the thread of the way it has come, where it is newest.
pub const TRAIL: f32 = 0.8;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_glass_is_darker_than_a_lit_shard() {
        for t in [0.0, 0.5, 1.0] {
            for f in [0.0, 1.0] {
                let dark: f32 = glass(t, f).iter().sum();
                let lit: f32 = crate::crystal::shard(0.2, t, f).iter().sum();
                assert!(dark < 0.6 * lit, "{t} {f}: {dark} {lit}");
                assert!(glass(t, f).iter().all(|v| (0.0..=1.0).contains(v)));
            }
        }
        assert!(
            GLOW.iter()
                .chain(&DEEP)
                .chain(&CORE)
                .all(|v| (0.0..=1.0).contains(v))
        );
    }
}
