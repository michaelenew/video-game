//! **The colours of the Underfall's fallen things and its ferns and bones**:
//! the heaps of broken rock, the shelf fungus the trees' boards and perches
//! are made of, the fern fronds and the bones on the scree. Albedo, never above
//! 1; the caller lends the shade's light where a form has it (`Palette::bounce`).
//! Nothing here decides a shape.

use crate::palette::Palette;
use crate::tint;
use sim::arena::Material;

fn scale(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn clamp1(c: [f32; 3]) -> [f32; 3] {
    [
        c[0].clamp(0.0, 1.0),
        c[1].clamp(0.0, 1.0),
        c[2].clamp(0.0, 1.0),
    ]
}

/// **A broken stone of a heap**, `k` 0..1 by its place in the stone, `up`
/// 0..1 how far its face turns to the sky, `wet` 0..1 how damp its foot is,
/// and `fresh` 0..1 how much of it is a new break: a pale face where it was
/// split off, against the older lichen-grey of the rest.
pub fn rubble(p: &Palette, k: f32, up: f32, wet: f32, fresh: f32) -> [f32; 3] {
    let old = look_boulder(p, k, up, wet);
    let broke = tint::mix(old, [0.78, 0.74, 0.64], 0.45);
    clamp1(tint::mix(old, broke, fresh.clamp(0.0, 1.0)))
}

fn look_boulder(p: &Palette, k: f32, up: f32, wet: f32) -> [f32; 3] {
    crate::cover::boulder_stone(p, k, up, 0.0, 0.0, wet)
}

/// **The shelf fungus's top**, `s` 0 at its middle, 1 at its rim: a dark
/// brown-ochre that lightens outward, one growth band after another.
pub fn shelf_top(p: &Palette, s: f32) -> [f32; 3] {
    let wood = scale(p.of(Material::Wood), 0.72);
    let ochre = [0.56, 0.42, 0.24];
    clamp1(tint::mix(scale(wood, 0.9), ochre, s.clamp(0.0, 1.0) * 0.8))
}

/// **The pale rim of a shelf**, the mark a climb is read by from the ground in
/// cave light: a cream that the rim's last band takes, `t` 0..1 how far in.
pub fn shelf_margin(t: f32) -> [f32; 3] {
    let cream = [0.90, 0.86, 0.66];
    clamp1(tint::mix(
        cream,
        [0.62, 0.52, 0.36],
        1.0 - t.clamp(0.0, 1.0),
    ))
}

/// **The underside of a shelf**, in the dark of the trunk's own shade.
pub fn shelf_under(p: &Palette) -> [f32; 3] {
    clamp1(scale(p.of(Material::Wood), 0.42))
}

/// **A fern frond**, `k` 0 at its root to 1 at its tip: a deep moss green
/// that lightens to a yellow-green at the tip.
pub fn frond(p: &Palette, k: f32) -> [f32; 3] {
    let root = scale(p.moss(), 0.55);
    let tip = [0.46, 0.62, 0.26];
    clamp1(tint::mix(root, tip, k.clamp(0.0, 1.0)))
}

/// **A bone** on the scree, `k` 0..1 from a clean ivory to a stained one:
/// pale, a little warm, darkened where the damp is.
pub fn bone(p: &Palette, k: f32) -> [f32; 3] {
    let ivory = [0.86, 0.82, 0.70];
    let stain = tint::mix(ivory, p.soil(), 0.35);
    clamp1(tint::mix(ivory, stain, k.clamp(0.0, 1.0) * 0.6))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette;
    use sim::arena::ArenaId;

    /// Every colour is at or under one, and not negative.
    #[test]
    fn every_colour_is_albedo() {
        let p = palette::of(ArenaId::UNDERFALL);
        for k in [0.0, 0.5, 1.0] {
            for c in [
                rubble(&p, k, 0.0, 0.0, 0.0),
                rubble(&p, k, 1.0, 1.0, 1.0),
                shelf_top(&p, k),
                shelf_margin(k),
                shelf_under(&p),
                frond(&p, k),
                bone(&p, k),
            ] {
                for v in c {
                    assert!((0.0..=1.0).contains(&v), "{c:?}");
                }
            }
        }
    }
}
