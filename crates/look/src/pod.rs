//! **The seed pods, as colour, light and motion** (`sim::glide`,
//! `docs/world/look22/briefs/look22-pods-brief.md`): a pod is the one thing in
//! the Underfall a stranger is meant to jump into, so it is the one thing in it
//! that is a hue nothing else is. Bark and rock are tans and greys, the
//! crystals aqua, the loot and the old stopgap gold; a pod is a lit magenta.
//!
//! Pure functions of a distance and a frame number, which `game::pod_stopgap`
//! draws each frame off the snapshot: nothing is kept, so nothing pops on a
//! rollback.
//!
//! Colours are sRGB, each channel at or under one.

use crate::tint::Lch;

/// The skin of a pod: a hot pink-magenta.
pub const SKIN: [f32; 3] = [0.92, 0.16, 0.58];
/// What it gives off (linear, before exposure): the same hue, bright enough to
/// hold against the dark.
pub const GLOW: [f32; 3] = [1.6, 0.18, 0.85];
/// Its stem: a dull green-brown, so it is plainly a thing it hangs by.
pub const STEM: [f32; 3] = [0.22, 0.24, 0.12];

/// Where the swell starts and ends, metres from the fighter to the pod.
pub const FAR: f32 = 45.0;
pub const NEAR: f32 = 6.0;
/// How much bigger, and how much brighter, a pod is at `NEAR` than at `FAR`.
pub const GROWS: f32 = 0.7;
pub const BRIGHTENS: f32 = 1.0;

/// How close a fighter is, 0 at `FAR` or more and 1 at `NEAR` or less, eased.
pub fn nearness(distance: f32) -> f32 {
    let t = ((FAR - distance) / (FAR - NEAR)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// **Option 2's size**: a pod's scale as a fighter nears.
pub fn swell(distance: f32) -> f32 {
    1.0 + GROWS * nearness(distance)
}

/// **Option 2's light**: what the glow is multiplied by as a fighter nears.
pub fn brighten(distance: f32) -> f32 {
    1.0 + BRIGHTENS * nearness(distance)
}

/// **Option 3's drift**: `(rise in metres, sway in radians, flutter 0..1)` of a
/// pod on `frame` (60 to the second), as a seed turning slowly in a glide. A
/// function of the frame and nothing else.
pub fn drift(frame: u32, pod: usize) -> (f32, f32, f32) {
    let t = (frame % (60 * 3600)) as f32 / 60.0 + pod as f32 * 1.7;
    let tau = std::f32::consts::TAU;
    (
        0.35 * (t * tau / 4.0).sin(),
        0.12 * (t * tau / 5.5).sin(),
        0.5 + 0.5 * (t * tau / 2.3).sin(),
    )
}

/// The hue of a colour round the circle, in turns.
fn hue(rgb: [f32; 3]) -> f32 {
    Lch::of(rgb).h
}

/// How far apart two hues are, in turns, 0 to a half.
pub fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = (hue(a) - hue(b)).abs();
    d.min(1.0 - d)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pod's hue is a good way round from the trunk's tans, the rock, the
    /// crystals' aqua, the loot's gold and the water: a stranger's eye is
    /// taken by what none of those are.
    #[test]
    fn the_pod_is_a_hue_nothing_else_is() {
        let others = [
            ("bark", crate::growth::BARK_HEART),
            ("bark pale", [0.66, 0.59, 0.48]),
            ("bark low", [0.50, 0.36, 0.23]),
            ("splinter", crate::growth::SPLINTER_PALE),
            ("crystal", crate::crystal::LIGHT),
            ("gold", [0.95, 0.72, 0.22]),
            ("ochre", [0.85, 0.52, 0.16]),
            ("leaf", [0.40, 0.72, 0.20]),
        ];
        for (name, c) in others {
            let d = apart(SKIN, c);
            assert!(d > 0.12, "the pod is only {d:.2} of a turn from {name}");
        }
        assert!(Lch::of(SKIN).c > 0.2, "and it is vivid");
    }

    #[test]
    fn it_swells_smoothly_as_you_come() {
        assert_eq!(swell(100.0), 1.0);
        assert!((swell(2.0) - (1.0 + GROWS)).abs() < 1e-6);
        let mut last = 0.0;
        for d in (0..60).rev() {
            let s = swell(d as f32);
            assert!(s >= last && s - last < 0.1, "a jump at {d} m");
            last = s;
        }
    }

    #[test]
    fn the_drift_is_the_frame_and_nothing_else() {
        assert_eq!(drift(1234, 1), drift(1234, 1));
        let (rise, sway, flutter) = drift(777, 2);
        assert!(rise.abs() <= 0.35 && sway.abs() <= 0.12 && (0.0..=1.0).contains(&flutter));
    }
}
