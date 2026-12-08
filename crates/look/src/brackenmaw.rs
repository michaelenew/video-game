//! **The Brackenmaw's colours**: blue-black hide mottled with fern-green, dull
//! bone plates and fan, a withered left foreleg the grey-brown of dry wood.
//! A pure function of which part it is; no engine here.
//!
//! It is the one dark thing on a lake of pale birds, so the hide is the
//! darkest colour at the lake and the plates the one pale note on it: from
//! a hundred metres it reads as a low dark body with a pale ridge. Judged
//! lit (`crate::palette::lit`); every channel is at or below 1.0.

use sim::family::hound::p;

/// An sRGB colour.
pub type Rgb = [f32; 3];

/// The hide, before shading: blue-black.
pub const HIDE: Rgb = [0.10, 0.125, 0.175];
/// The mottle laid on it: a dark fern-green.
pub const MOTTLE: Rgb = [0.11, 0.18, 0.125];
/// Dull bone: the plates, and the fan a little paler.
pub const BONE: Rgb = [0.60, 0.56, 0.46];
pub const FAN: Rgb = [0.70, 0.66, 0.55];

/// The withered left foreleg: dry, grey-brown, paler than the hide.
pub const WITHERED: Rgb = [0.34, 0.31, 0.27];
/// The far shape's head's end.
pub const FAR_BILL: Rgb = [0.12, 0.14, 0.18];
/// **The weak points** (the throat and the belly), the colour the box beast
/// paints them (`game::species::ridgeback`'s weak paint): warm and red against a
/// blue-black hide, so that they say what they are from across the arena.
pub const WEAK: Rgb = [0.86, 0.32, 0.22];
/// The soft places that are not weak points (the left flank, the tail root):
/// a muted warm, a step toward the weak colour.
pub const SOFT: Rgb = [0.40, 0.20, 0.17];

/// A part's colour.
pub fn part_rgb(index: usize) -> Rgb {
    match index {
        p::SKULL => [0.14, 0.165, 0.215],
        p::THROAT | p::BELLY => WEAK,
        p::FLANK | p::TAIL_ROOT => SOFT,
        p::PLATE_NECK | p::PLATE_MIDDLE | p::PLATE_TAIL => BONE,
        p::FAN => FAN,
        p::TAIL_KNOB => [0.55, 0.52, 0.43],
        // The withered leg: dry, grey-brown, paler than the hide so it reads.
        p::FORELEG_L | p::FOREFOOT_L => WITHERED,
        p::FOREFOOT_R => [0.09, 0.105, 0.14],
        _ => HIDE,
    }
}

/// Is this part the flesh the weak points and soft places are, painted
/// plain (no mottle over them: they have to read)?
pub fn is_flesh(index: usize) -> bool {
    matches!(index, p::THROAT | p::BELLY | p::FLANK | p::TAIL_ROOT)
}

/// The hide at a point: `up` is 0 facing down, 1 facing up; `mottle` is the
/// body's slow noise, nought to one. Dark on the back with a faint blue sheen,
/// the green showing in the mottle.
pub fn shaded(base: Rgb, up: f32, mottle: f32) -> Rgb {
    let k = 0.85 + 0.50 * up.clamp(0.0, 1.0);
    let m = (mottle.clamp(0.0, 1.0) - 0.45).max(0.0) * 1.2;
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = ((base[i] + (MOTTLE[i] - HIDE[i]) * m) * k).min(1.0);
    }
    out
}

/// The far shape's body colour.
pub const FAR_HIDE: Rgb = [0.09, 0.11, 0.15];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_a_colour_and_the_hide_is_darker_than_a_wader() {
        for i in 0..p::COUNT {
            for up in [0.0, 0.5, 1.0] {
                for m in [0.0, 0.6, 1.0] {
                    for c in shaded(part_rgb(i), up, m) {
                        assert!((0.0..=1.0).contains(&c), "part {i}: {c}");
                    }
                }
            }
        }
        let wader = crate::waders::part_rgb(crate::waders::part::BODY, false);
        assert!(HIDE.iter().sum::<f32>() * 3.0 < wader.iter().sum::<f32>());
    }
}
