//! **What a school's magic looks like on an animal** (`docs/world/creatures/
//! magic/design.md` section 6, `look-wants.md`): the colour a stone creature's
//! indicator parts wear, and how they brighten and swell through a windup.
//!
//! This is the smallest thing that reads, not an art pass: one resting grey,
//! one ember seam, and a pure function from how far into its windup a
//! creature is to what its indicator looks like. Colours are sRGB, each
//! channel at or under one, judged lit (`palette::lit`).

/// A stone indicator at rest: the player's own stones' grey (`main.rs`: the Elementalist's
/// stones), so one stone reads as one thing wherever it is met.
pub const STONE: [f32; 3] = [0.62, 0.60, 0.56];

/// The seams of a stone indicator when it is gathering: an ember, the
/// Elementalist's own fire-on-stone (`design.md` section 2.1: "grey, with
/// ember seams when lit").
pub const SEAM: [f32; 3] = [1.0, 0.52, 0.14];

/// A slab as it is cupped and thrown: the same stone, paler and warmer than the
/// indicator, so a thrown thing reads as a thing, not a part, in the Underfall's
/// dark (the first picture, in dark brown, was lost against it).
pub const SLAB: [f32; 3] = [0.78, 0.70, 0.58];

/// What a stone indicator looks like `progress` (nought to one) of the way
/// through a windup, and while the blow is out (`live`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct StoneTell {
    /// The part's colour.
    pub colour: [f32; 3],
    /// The light it gives off, added to the colour (nought at rest).
    pub glow: [f32; 3],
    /// How much bigger the part is than at rest (one at rest).
    pub swell: f32,
}

/// **The tell of a stone indicator.** Nothing at rest; through the windup the
/// seams warm from nothing to full and the part swells by a third and a
/// half, the glow arriving in the second half so the first half is a
/// silhouette that grows, which reads without colour (monster-design M2).
pub fn stone_tell(progress: f32, live: bool) -> StoneTell {
    let p = progress.clamp(0.0, 1.0);
    if p <= 0.0 && !live {
        return StoneTell {
            colour: STONE,
            glow: [0.0; 3],
            swell: 1.0,
        };
    }
    let heat = ((p - 0.25) / 0.75).clamp(0.0, 1.0);
    let heat = if live { 1.0 } else { heat * heat };
    let mix = |a: f32, b: f32| a + (b - a) * heat;
    StoneTell {
        colour: [
            mix(STONE[0], SEAM[0]),
            mix(STONE[1], SEAM[1]),
            mix(STONE[2], SEAM[2]),
        ],
        glow: [
            SEAM[0] * heat * 0.9,
            SEAM[1] * heat * 0.9,
            SEAM[2] * heat * 0.9,
        ],
        swell: 1.0 + 0.35 * p.min(1.0) + if live { 0.15 } else { 0.0 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tell_grows_through_a_windup_and_is_nothing_at_rest() {
        let rest = stone_tell(0.0, false);
        assert_eq!(rest.colour, STONE);
        assert_eq!(rest.swell, 1.0);
        let mut last = rest;
        for i in 1..=10 {
            let t = stone_tell(i as f32 / 10.0, false);
            assert!(t.swell >= last.swell && t.glow[0] >= last.glow[0]);
            last = t;
        }
        assert!(last.swell > 1.3 && last.glow[0] > 0.5);
        assert!(stone_tell(1.0, true).swell > last.swell);
    }
}
