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

/// Its profile, `(radius, height)` about where the hands take it, metres.
pub const BODY: [(f32, f32); 9] = [
    (0.02, -0.85),
    (0.40, -0.74),
    (0.72, -0.40),
    (0.85, 0.05),
    (0.72, 0.50),
    (0.40, 0.82),
    (0.20, 0.98),
    (0.14, 1.12),
    (0.02, 1.20),
];
/// The longest a tendril to a bough is, metres, and how far a bough is
/// still a bough.
const BOUGH_REACH: f32 = 20.0;

/// Offset from the fruit to its nearest supporting branch, in metres.
/// A low drifting seed has no branch close enough to attach a tendril.
pub fn bough(k: usize) -> Option<[f32; 3]> {
    let (x, y, z) = sim::glide::PODS[k];
    let mut best = None;
    let mut reach = BOUGH_REACH * BOUGH_REACH;
    for limb in &sim::underfall::root::LIMBS {
        for j in limb.nodes {
            let offset = [j.x - x, j.top - y, j.z - z].map(|c| c as f32 * 0.01);
            let d = offset.iter().map(|a| a * a).sum::<f32>();
            if d <= reach {
                best = Some(offset);
                reach = d;
            }
        }
    }
    best
}

/// The body's lit side, its shade side, a soft rim where the light grazes it,
/// and the ribs that run up it. Peach to coral, **not red**: red says danger
/// here, and the hue stays a good way from the loot gold and the tans.
pub const LIT: [f32; 3] = [1.0, 0.43, 0.37];
pub const SHADE: [f32; 3] = [0.62, 0.20, 0.20];
pub const RIM: [f32; 3] = [1.0, 0.70, 0.55];
pub const RIB: [f32; 3] = [0.80, 0.28, 0.24];
/// A petal: dark where it joins the body, its flesh, the vein down the
/// middle, the pale edge, and the tip.
pub const PETAL_BASE: [f32; 3] = [0.72, 0.24, 0.20];
pub const PETAL: [f32; 3] = [1.0, 0.42, 0.36];
pub const VEIN: [f32; 3] = [0.85, 0.30, 0.22];
pub const EDGE: [f32; 3] = [1.0, 0.72, 0.52];
/// The tendril: the bough's own bark where it grows from it, going to the
/// pod's colour where it holds it.
pub const BARK: [f32; 3] = crate::growth::BARK_HEART;
pub const TENDRIL_END: [f32; 3] = [0.90, 0.40, 0.30];
/// **Its own light**: a near-white peach at the middle of the body, an
/// amber-coral at its poles and the petals' tips. Drawn added to the picture
/// at [`CORE_GAIN`] times (HDR, before the tonemapper), so the pod shines
/// against the dark whatever the light on it.
pub const CORE: [f32; 3] = [1.0, 0.82, 0.66];
pub const AMBER: [f32; 3] = [1.0, 0.41, 0.35];
pub const CORE_GAIN: f32 = 3.0;
/// What it gives off to the air and the floor: the halo round it and the pool
/// it lays on what it hangs over.
pub const GLOW: [f32; 3] = [1.0, 0.43, 0.37];
/// The halo's alpha at its middle at rest, the pool's, and the pool's radius
/// under a pod at rest, metres.
pub const HALO: f32 = 0.55;
pub const POOL: f32 = 0.9;
pub const POOL_RADIUS: f32 = 4.5;
/// **A pool is laid only on what is within this far under the pod**: over
/// open water or air (pods A and B hang 49 and 69 m over the lake bed) there
/// is nothing for it to land on, and none is drawn.
pub const POOL_REACH: f32 = 20.0;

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

/// The pod is gripped at its narrow foot, between both hands.
pub const GRIP: f32 = 0.82;
pub const PETALS: usize = 8;
const SPAN: (f32, f32) = (2.1, 0.75);

/// Air fills the fringe as the seed takes the rider's weight.
pub fn sail(age: u16) -> [f32; 3] {
    let t = (age as f32 / 22.).min(1.);
    let lift = t * (2. - t);
    let flutter = (age as f32 * 0.13).sin() * 0.04;
    let span = 1. + lift * (0.35 + flutter);
    [span, 0.74 - lift * (0.46 + flutter), span]
}

/// A point on a petal turned `yaw` about the pod: `t` along it (0 at the
/// waist, 1 at the tip), `across` it (-1 to 1), flaring down and out.
pub fn petal_point(yaw: f32, t: f32, across: f32) -> [f32; 3] {
    let (s, c) = yaw.sin_cos();
    let out = 0.55 + SPAN.0 * t * 0.8;
    let y = -0.15 - SPAN.0 * t * 0.55
        + 0.35 * (t * 3.1).sin().max(0.0)
        + if across == 0.0 { 0.06 } else { 0.0 };
    let wide = SPAN.1 * (std::f32::consts::PI * t.powf(0.8)).sin().max(0.04);
    [c * out - s * wide * across, y, s * out + c * wide * across]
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

/// **The core's colour** at `h` up the body (-1 at the foot, 1 at the neck):
/// near-white peach at the middle, amber-coral at the poles. Energy, not
/// albedo: multiply by [`CORE_GAIN`].
pub fn body_glow(h: f32) -> [f32; 3] {
    tint::mix(CORE, AMBER, h.abs().clamp(0.0, 1.0).powf(1.6))
}

/// **A petal's glow** `along` it: peach at the body, amber at the tip.
pub fn petal_glow(along: f32) -> [f32; 3] {
    tint::mix(CORE, AMBER, along.clamp(0.0, 1.0).powf(0.8))
}

/// **How much bigger the halo is drawn at range**, so that a pod far off is
/// still a clear warm point: 1 within 8 m, 3 from 45 m, smooth between.
pub fn apparent(distance: f32) -> f32 {
    let t = ((distance - 8.0) / 37.0).clamp(0.0, 1.0);
    1.0 + 2.0 * t * t * (3.0 - 2.0 * t)
}

/// **The halo's alpha** at `distance`: the swell's brightening near, and a
/// lift far off so that it never fades into the dark.
pub fn halo_strength(distance: f32) -> f32 {
    let far = ((distance - 15.0) / 30.0).clamp(0.0, 1.0);
    HALO * brighten(distance) * (1.0 + 0.6 * far)
}

/// **A soft disc's alpha** at `r` of its radius (0 the middle, 1 the rim): a
/// bell that is exactly nothing at the rim, with no edge to see.
pub fn soft(r: f32) -> f32 {
    let r = r.clamp(0.0, 1.0);
    (-3.5 * r * r).exp() * (1.0 - r)
}

/// The light a colour gives, linear: what the pod's core has to beat.
#[cfg(test)]
fn luminance(rgb: [f32; 3]) -> f32 {
    let l = tint::linear(rgb);
    0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]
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
        for (mine_name, mine) in [
            ("body", lit(LIT)),
            ("petal", lit(PETAL)),
            ("glow", lit(GLOW)),
            ("amber", lit(AMBER)),
        ] {
            for (name, c) in others {
                let d = apart(mine, lit(c));
                assert!(
                    d > 0.10,
                    "the pod's {mine_name} is only {d:.3} of a turn from {name}"
                );
            }
        }
        let v = Lch::of(lit(LIT));
        let bark = Lch::of(lit(crate::growth::BARK_HEART)).c;
        assert!(
            v.c > 0.07 && v.c > 1.1 * bark,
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

    /// **Self-lit**: the core's energy is at least twice what the brightest
    /// bark, rock or splinter tone gives back lit, so the pod's silhouette
    /// holds against the dark whatever the light on it.
    #[test]
    fn the_core_outshines_every_bark_tone() {
        let brightest = [
            crate::growth::BARK_HEART,
            crate::growth::SPLINTER_PALE,
            [0.80, 0.77, 0.69],
            [0.66, 0.59, 0.48],
        ]
        .into_iter()
        .map(|c| luminance(lit(c)))
        .fold(0.0, f32::max);
        let core = luminance(CORE) * CORE_GAIN;
        assert!(
            core >= 2.0 * brightest,
            "core {core} against bark {brightest}"
        );
    }

    #[test]
    fn the_halo_has_no_edge_and_holds_at_range() {
        assert_eq!(soft(1.0), 0.0);
        assert!(soft(0.0) > soft(0.5) && soft(0.5) > soft(0.9));
        assert_eq!(apparent(0.0), 1.0);
        assert!((apparent(100.0) - 3.0).abs() < 1e-6);
        assert!(halo_strength(40.0) >= HALO && halo_strength(80.0) >= HALO);
        let mut last = 1.0;
        for d in 0..60 {
            let a = apparent(d as f32);
            assert!(a >= last && a - last < 0.2, "a jump at {d} m");
            last = a;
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
