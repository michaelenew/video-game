//! **The Brackenmaw's colours**: blue-black hide mottled with fern-green, dull
//! bone plates and fan, a withered left foreleg the grey-brown of dry wood.
//! A pure function of which part it is; no engine here.
//!
//! It is the one dark thing on a lake of pale birds, so the hide is the
//! darkest colour at the lake and the plates the one pale note on it: from
//! a hundred metres it reads as a low dark body with a pale ridge. Judged
//! lit (`crate::palette::lit`); every channel is at or below 1.0.
//!
//! **Why the hide was black** (2026-12-08): it was an albedo of 1-3% (linear)
//! under a shade that has no sun in it -- on the Underfall's floor the
//! creature's lit share is the fill light and the ambient, about a fifth of
//! the sun -- so it came out at a few levels of grey and the form (which is
//! the fight's information) was lost. A creature seen from the shaded side
//! needs an albedo near 8-10% to *model*; it stays the darkest animal in the
//! scene because the herd is 60-80%. The values are in **value**
//! (luminance), not only hue: plates about five times the hide, the weak
//! points brighter than the plates, the withered leg between the two.

use sim::family::hound::p;

/// How much of its own colour the hide is lit by in addition to the scene's
/// light, a share of its albedo (`game::brackenmaw`, `skin.wgsl`): the
/// floor's shade has no sun in it, so the fill light and the ambient are
/// all a creature there has.
pub const FILL: f32 = 0.30;
/// The hide's roughness and reflectance: some sheen, so a dark body models.
pub const ROUGHNESS: f32 = 0.62;
pub const REFLECTANCE: f32 = 0.22;

/// An sRGB colour.
pub type Rgb = [f32; 3];

/// The hide, before shading: blue-black.
pub const HIDE: Rgb = [0.27, 0.31, 0.38];
/// The mottle laid on it: a dark fern-green.
pub const MOTTLE: Rgb = [0.27, 0.40, 0.27];
/// Dull bone: the plates, and the fan a little paler.
pub const BONE: Rgb = [0.90, 0.85, 0.70];
pub const FAN: Rgb = [0.96, 0.92, 0.78];

/// The withered left foreleg: dry, grey-brown, paler than the hide.
pub const WITHERED: Rgb = [0.74, 0.64, 0.50];
/// The far shape's head's end.
pub const FAR_BILL: Rgb = [0.24, 0.27, 0.33];
/// **The weak points** (the throat and the belly), the colour the box beast
/// paints them (`game::species::ridgeback`'s weak paint): warm and red against a
/// blue-black hide, so that they say what they are from across the arena.
pub const WEAK: Rgb = [1.0, 0.46, 0.20];
/// The soft places that are not weak points (the left flank, the tail root):
/// a muted warm, a step toward the weak colour.
pub const SOFT: Rgb = [0.52, 0.30, 0.28];

/// A part's colour.
pub fn part_rgb(index: usize) -> Rgb {
    match index {
        p::SKULL => [0.33, 0.37, 0.45],
        p::THROAT | p::BELLY => WEAK,
        p::FLANK | p::TAIL_ROOT => SOFT,
        p::PLATE_NECK | p::PLATE_MIDDLE | p::PLATE_TAIL => BONE,
        p::FAN => FAN,
        p::TAIL_KNOB => [0.80, 0.76, 0.64],
        // The withered leg: dry, grey-brown, paler than the hide so it reads.
        p::FORELEG_L | p::FOREFOOT_L => WITHERED,
        p::FOREFOOT_R => [0.22, 0.26, 0.33],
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
    let k = 0.78 + 0.55 * up.clamp(0.0, 1.0);
    let m = (mottle.clamp(0.0, 1.0) - 0.45).max(0.0) * 1.2;
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = ((base[i] + (MOTTLE[i] - HIDE[i]) * m) * k).min(1.0);
    }
    out
}

/// **A weak point's patch, with an edge**: `w` is how much of a vertex's
/// paint is the weak part (nought to one, blended softly across the join of
/// two boxes); the answer is `(share, rim)`, how much of the weak colour to
/// lay and how much to darken the hide round it. A hard step at about a
/// third, and a dark ring just outside it, so the patch reads by *value and
/// shape* at thirty metres -- bright inside, darker than the hide round it --
/// where a soft blend of two colours of the same lightness is lost.
pub fn patch(w: f32) -> (f32, f32) {
    let step = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let share = step(0.26, 0.40, w);
    let ring = step(0.04, 0.16, w) * (1.0 - step(0.26, 0.34, w));
    (share, ring)
}

/// How much darker the hide is on the ring round a weak patch.
pub const RIM: f32 = 0.45;

/// The far shape's body colour.
pub const FAR_HIDE: Rgb = [0.24, 0.28, 0.35];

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
        let (inside, _) = patch(0.6);
        let (outside, ring) = patch(0.0);
        assert!(inside > 0.99 && outside == 0.0 && ring == 0.0);
        assert!(patch(0.2).1 > 0.5, "a ring just outside the patch");
        // Luminance of the light a colour sends back, so in linear terms.
        let lin = |x: f32| {
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        let lum = |c: Rgb| 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]);
        assert!(lum(WEAK) > 2.0 * lum(HIDE), "weak points read by value");
        assert!(lum(BONE) > 2.5 * lum(HIDE), "plates read by value");
        assert!(lum(WITHERED) > 1.8 * lum(HIDE));
        let wader = crate::waders::part_rgb(crate::waders::part::BODY, false);
        assert!(
            lum(HIDE) * 3.0 < lum(wader),
            "still the darkest animal at the lake"
        );
    }
}
