//! **The top of the climb** (`sim::underfall::summit`): high ground on a rock
//! lid in daylight. One rock, used for the ground where it is bare, the
//! boulders, the spur and the mountain, so they read as one stone; turf, dry
//! turf and gravel over it. Every colour is a function of a few numbers.

use crate::palette::Palette;
use crate::tint;

/// The rock, in shade-side and lit values, and the things that grow and lie
/// on it. Surfaces, so the place's light glazes them.
const ROCK: [f32; 3] = [0.38, 0.36, 0.34];
const ROCK_DARK: [f32; 3] = [0.21, 0.22, 0.25];
const ROCK_PALE: [f32; 3] = [0.53, 0.49, 0.42];
const GRAVEL: [f32; 3] = [0.43, 0.37, 0.27];
const TURF: [f32; 3] = [0.27, 0.39, 0.14];
const TURF_DARK: [f32; 3] = [0.18, 0.29, 0.13];
const TURF_DRY: [f32; 3] = [0.49, 0.43, 0.19];
const NEEDLE: [f32; 3] = [0.11, 0.23, 0.17];
const NEEDLE_PALE: [f32; 3] = [0.27, 0.39, 0.20];
const BARK: [f32; 3] = [0.34, 0.25, 0.19];

fn clamp1(c: [f32; 3]) -> [f32; 3] {
    c.map(|v| v.clamp(0.0, 1.0))
}

fn scale(c: [f32; 3], k: f32) -> [f32; 3] {
    clamp1(c.map(|v| v * k))
}

fn smooth(lo: f32, hi: f32, v: f32) -> f32 {
    let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// **The rock**: `tone` 0 (a gully, a crack) to 1 (a worn ridge).
pub fn rock(p: &Palette, tone: f32) -> [f32; 3] {
    let t = tone.clamp(0.0, 1.0);
    let c = if t < 0.5 {
        tint::mix(p.surface(ROCK_DARK), p.surface(ROCK), t * 2.0)
    } else {
        tint::mix(p.surface(ROCK), p.surface(ROCK_PALE), t * 2.0 - 1.0)
    };
    clamp1(c)
}

/// What the ground is at a point, as numbers 0..1 from noise: `broad` (tens of
/// metres), `patch` (several metres), `fine` (a metre or two), and `bare`, how
/// much the place is worn to rock (by a rim, or the mountain's foot).
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    pub broad: f32,
    pub patch: f32,
    pub fine: f32,
    pub bare: f32,
}

/// How much of a point is turf, 0..1: where tufts grow.
pub fn turfness(g: Ground) -> f32 {
    let wear = g.bare + 1.4 * (g.patch - 0.5) + 0.5 * (g.fine - 0.5);
    1.0 - smooth(0.2, 0.55, wear)
}

/// **The ground**: turf in two greens with dry drifts, thinning to gravel and
/// then to bare rock as it is worn.
pub fn ground(p: &Palette, g: Ground) -> [f32; 3] {
    let turf = tint::mix(
        p.surface(TURF_DARK),
        p.surface(TURF),
        smooth(0.25, 0.75, g.patch * 0.5 + g.fine * 0.5),
    );
    let turf = tint::mix(
        turf,
        p.surface(TURF_DRY),
        0.85 * smooth(0.45, 0.75, g.broad),
    );
    let turf = scale(turf, 0.9 + 0.2 * g.fine);
    let gravel = scale(p.surface(GRAVEL), 0.68 + 0.64 * g.fine);
    let stone = rock(
        p,
        0.2 + 0.45 * g.broad + 1.1 * (g.fine - 0.5) + 0.6 * (g.patch - 0.5),
    );
    let wear = g.bare + 1.4 * (g.patch - 0.5) + 0.5 * (g.fine - 0.5);
    let c = tint::mix(turf, gravel, smooth(0.22, 0.45, wear));
    clamp1(tint::mix(c, stone, smooth(0.55, 0.8, wear)))
}

/// A blade of a tuft: greener or drier by `k`, paler at the tip.
pub fn blade(p: &Palette, k: f32, tip: bool) -> [f32; 3] {
    let c = tint::mix(p.surface(TURF), p.surface(TURF_DRY), k.clamp(0.0, 1.0));
    scale(c, if tip { 1.25 } else { 0.8 })
}

/// A loose stone on the gravel.
pub fn pebble(p: &Palette, k: f32) -> [f32; 3] {
    rock(p, 0.4 + 0.55 * k)
}

/// **A mountain pine's needles**: `up` 0 in the lee to 1 on a tier's top,
/// `k` one tree's own tone.
pub fn needle(p: &Palette, up: f32, k: f32) -> [f32; 3] {
    let c = tint::mix(
        p.surface(NEEDLE),
        p.surface(NEEDLE_PALE),
        up.clamp(0.0, 1.0),
    );
    scale(c, 0.85 + 0.3 * k)
}

/// Its bark.
pub fn bark(p: &Palette, k: f32) -> [f32; 3] {
    scale(p.surface(BARK), 0.8 + 0.4 * k)
}

/// **The mountain's rock**: the same stone, and `haze` 0..1 of the horizon's
/// colour over it, which is how far off it stands.
pub fn far_rock(p: &Palette, tone: f32, horizon: [f32; 3], haze: f32) -> [f32; 3] {
    p.hazed(rock(p, tone), horizon, haze)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::ArenaId;

    #[test]
    fn every_colour_is_a_colour_and_the_ground_is_not_one_tone() {
        let p = crate::palette::of(ArenaId::UNDERFALL);
        let mut seen: Vec<[f32; 3]> = Vec::new();
        for i in 0..6 {
            for j in 0..6 {
                for bare in [0.0, 0.5, 1.0] {
                    let g = Ground {
                        broad: i as f32 / 5.0,
                        patch: j as f32 / 5.0,
                        fine: 0.5,
                        bare,
                    };
                    let c = ground(&p, g);
                    assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{c:?}");
                    seen.push(c);
                }
            }
        }
        let lum = |c: &[f32; 3]| 0.3 * c[0] + 0.6 * c[1] + 0.1 * c[2];
        let lo = seen.iter().map(lum).fold(1.0, f32::min);
        let hi = seen.iter().map(lum).fold(0.0, f32::max);
        assert!(hi - lo > 0.2, "{lo}..{hi}");
        // Turf unworn, not turf where worn right down.
        let g = |bare| Ground {
            broad: 0.3,
            patch: 0.5,
            fine: 0.5,
            bare,
        };
        assert!(turfness(g(0.0)) > 0.9);
        assert!(turfness(g(1.0)) < 0.1);
    }
}
