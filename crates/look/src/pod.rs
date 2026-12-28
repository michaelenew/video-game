//! **The seed pods, as colour, light and motion** (`sim::glide`,
//! `docs/world/look22/briefs/look22-pods-brief.md`): a pod is the one thing in
//! the Underfall a stranger is meant to jump into, so it is a colour nothing
//! else there is. The pit's lights are blue-white motes and aqua crystals
//! (`crystal::LIGHT`), its loot is gold (`beacon::TAKE`), its bark and rock
//! are tans and greys, and *blue says this way out*. A pod is the one warm
//! living colour: an ember-coral, the red of a ripe seed, with the light of one.
//!
//! Every colour here is an albedo, sRGB, and is **judged lit**
//! (`palette::lit`), never as it is written: the vertex colours `game` paints
//! the pod in are these, and the light does the rest.
//!
//! Pure functions of a distance and a frame number, which `game::pod_stopgap`
//! draws each frame off the snapshot: nothing is kept, so nothing pops on a
//! rollback.

use crate::tint::{self, Lch};

/// The body's lit side, its shade side, a soft rim where the light grazes it,
/// and the ribs that run up it.
pub const LIT: [f32; 3] = [0.95, 0.33, 0.33];
pub const SHADE: [f32; 3] = [0.50, 0.13, 0.22];
pub const RIM: [f32; 3] = [1.0, 0.68, 0.62];
pub const RIB: [f32; 3] = [0.66, 0.17, 0.26];
/// A petal: dark where it joins the body, its flesh, the vein down the
/// middle, the pale edge, and the tip.
pub const PETAL_BASE: [f32; 3] = [0.56, 0.16, 0.24];
pub const PETAL: [f32; 3] = [0.92, 0.30, 0.34];
pub const VEIN: [f32; 3] = [0.68, 0.18, 0.28];
pub const EDGE: [f32; 3] = [1.0, 0.64, 0.60];
/// The tendril: the bough's own bark where it grows from it, going to the
/// pod's colour where it holds it.
pub const BARK: [f32; 3] = crate::growth::BARK_HEART;
pub const TENDRIL_END: [f32; 3] = [0.74, 0.28, 0.30];
/// What it gives off, added to the picture: the halo round it and the pool
/// it lays on what it hangs over.
pub const GLOW: [f32; 3] = [0.98, 0.34, 0.34];
/// The halo's strength at rest, and the pool's: alpha at their middles.
pub const HALO: f32 = 0.30;
pub const POOL: f32 = 0.34;
/// The pool's radius under a pod at rest, metres.
pub const POOL_RADIUS: f32 = 3.2;

/// Where the swell starts and ends, metres from the fighter to the pod.
pub const FAR: f32 = 45.0;
pub const NEAR: f32 = 6.0;
/// How much bigger, and how much brighter, a pod is at `NEAR` than at `FAR`.
pub const GROWS: f32 = 0.5;
pub const BRIGHTENS: f32 = 1.2;

/// The most a pod rises and falls, metres, and sways, radians.
pub const RISE: f32 = 0.12;
pub const SWAY: f32 = 0.10;

/// How close a fighter is, 0 at `FAR` or more and 1 at `NEAR` or less, eased.
pub fn nearness(distance: f32) -> f32 {
    let t = ((FAR - distance) / (FAR - NEAR)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A pod's scale as a fighter nears.
pub fn swell(distance: f32) -> f32 {
    1.0 + GROWS * nearness(distance)
}

/// What the halo and the pool are multiplied by as a fighter nears.
pub fn brighten(distance: f32) -> f32 {
    1.0 + BRIGHTENS * nearness(distance)
}

/// **The drift**: `(rise in metres, sway in radians, flutter 0..1)` of a pod
/// on `frame` (60 to the second), a seed turning slowly in a glide. A
/// function of the frame and nothing else.
pub fn drift(frame: u32, pod: usize) -> (f32, f32, f32) {
    let t = (frame % (60 * 3600)) as f32 / 60.0 + pod as f32 * 1.7;
    let tau = std::f32::consts::TAU;
    (
        RISE * (t * tau / 4.0).sin(),
        SWAY * (t * tau / 5.5).sin(),
        0.5 + 0.5 * (t * tau / 2.3).sin(),
    )
}

/// **The colour of the body** where its surface faces `up` (the normal's
/// height, -1 to 1) and `rib` (0 between ribs, 1 on one): lit on top, in
/// shade below, a soft rim between, the ribs a shade darker.
pub fn body_tone(up: f32, rib: f32) -> [f32; 3] {
    let t = (0.5 + 0.5 * up).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    let c = tint::mix(SHADE, LIT, t);
    let graze = (1.0 - ((up - 0.35) / 0.3).powi(2)).max(0.0);
    let c = tint::mix(c, RIM, 0.35 * graze);
    tint::mix(c, RIB, 0.55 * rib.clamp(0.0, 1.0))
}

/// **The colour of a petal** `along` it (0 at the body, 1 at the tip) and
/// `across` it (-1 to 1, 0 the middle): dark at the join, the vein down the
/// middle, a pale edge, a pale tip.
pub fn petal_tone(along: f32, across: f32) -> [f32; 3] {
    let c = tint::mix(PETAL_BASE, PETAL, (along * 2.2).clamp(0.0, 1.0));
    let c = tint::mix(
        c,
        VEIN,
        0.8 * (1.0 - across.abs()).powi(3) * (1.0 - 0.4 * along),
    );
    let edge = across.abs().powi(2).max(along.powi(3));
    tint::mix(c, EDGE, 0.7 * edge)
}

/// **The colour of the tendril** `t` of the way from the bough (0) to the
/// pod (1).
pub fn tendril_tone(t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    tint::mix(BARK, TENDRIL_END, t * t)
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
    use crate::palette::lit;

    /// What the pod's body, as lit, is a hue away from: the trunk's tans, the
    /// rock, the crystals' aqua and the blue-white of the motes, the loot's
    /// gold, a leaf. A stranger's eye is taken by what none of those are.
    #[test]
    fn the_pod_is_a_hue_nothing_else_is() {
        let others = [
            ("bark", crate::growth::BARK_HEART),
            ("bark pale", [0.66, 0.59, 0.48]),
            ("bark low", [0.50, 0.36, 0.23]),
            ("splinter", crate::growth::SPLINTER_PALE),
            ("crystal", crate::crystal::LIGHT),
            ("crystal halo", crate::crystal::HALO),
            ("blue-white mote", [0.80, 0.90, 1.0]),
            ("loot gold", crate::beacon::TAKE),
            ("ochre", [0.85, 0.52, 0.16]),
            ("leaf", [0.40, 0.72, 0.20]),
        ];
        for mine in [lit(LIT), lit(PETAL), lit(GLOW)] {
            for (name, c) in others {
                let d = apart(mine, lit(c));
                assert!(d > 0.10, "the pod is only {d:.2} of a turn from {name}");
            }
        }
        let v = Lch::of(lit(LIT));
        let bark = Lch::of(lit(crate::growth::BARK_HEART)).c;
        assert!(
            v.c > 0.09 && v.c > 1.3 * bark,
            "and it is vivid, lit: {v:?} against {bark}"
        );
    }

    /// Lit, the body goes from shade to light and never to black or white,
    /// the ribs and veins are darker than the flesh, the edge paler.
    #[test]
    fn the_shading_has_a_light_side_a_shade_and_marks() {
        let l = |c: [f32; 3]| Lch::of(lit(c)).l;
        assert!(l(body_tone(1.0, 0.0)) > l(body_tone(-1.0, 0.0)) + 0.1);
        assert!(l(body_tone(0.0, 1.0)) < l(body_tone(0.0, 0.0)));
        assert!(l(petal_tone(0.5, 0.0)) < l(petal_tone(0.5, 0.5)));
        assert!(l(petal_tone(0.5, 1.0)) > l(petal_tone(0.5, 0.0)));
        for c in [
            body_tone(1.0, 0.0),
            body_tone(-1.0, 1.0),
            petal_tone(1.0, 1.0),
        ] {
            let v = l(c);
            assert!((0.2..0.95).contains(&v), "lit lightness {v}");
        }
    }

    #[test]
    fn it_swells_smoothly_as_you_come() {
        assert_eq!(swell(100.0), 1.0);
        assert!((swell(2.0) - (1.0 + GROWS)).abs() < 1e-6);
        let mut last = 1.0;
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
        assert!(rise.abs() <= RISE && sway.abs() <= SWAY && (0.0..=1.0).contains(&flutter));
    }
}
