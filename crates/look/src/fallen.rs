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
/// and `fresh` 0..1 how much of it is a new break. Rock grey, a little
/// different stone to stone, darker where it is damp: not moss green, which
/// reads as tiles on a heap.
pub fn rubble(p: &Palette, k: f32, up: f32, wet: f32, fresh: f32) -> [f32; 3] {
    let grey = tint::mix(p.crag(), [0.44, 0.43, 0.41], 0.6);
    let lit = scale(
        grey,
        (0.8 + 0.3 * k.clamp(0.0, 1.0)) * (0.85 + 0.25 * up.clamp(0.0, 1.0)),
    );
    let damp = tint::mix(lit, [0.22, 0.22, 0.22], 0.4 * wet.clamp(0.0, 1.0));
    let broke = tint::mix(damp, [0.70, 0.68, 0.62], 0.4);
    clamp1(tint::mix(damp, broke, fresh.clamp(0.0, 1.0)))
}

/// **The shelf fungus's top**, `s` 0 at its middle, 1 at its rim: a pale
/// cream that takes a little ochre and a little of the bark's brown toward the
/// middle, one growth band after another. Clearly lighter than the trunk.
pub fn shelf_top(p: &Palette, s: f32) -> [f32; 3] {
    let cream = [0.82, 0.75, 0.56];
    let ochre = tint::mix([0.70, 0.56, 0.32], p.of(Material::Wood), 0.15);
    clamp1(tint::mix(cream, ochre, s.clamp(0.0, 1.0) * 0.55))
}

/// **The pale rim of a shelf**, the mark a climb is read by in cave light: the
/// brightest thing on the board.
pub fn shelf_margin(t: f32) -> [f32; 3] {
    let cream = [0.98, 0.95, 0.80];
    clamp1(tint::mix(
        cream,
        [0.80, 0.72, 0.52],
        1.0 - t.clamp(0.0, 1.0),
    ))
}

/// **The underside of a shelf**: a darker cream in the trunk's shade.
pub fn shelf_under(p: &Palette) -> [f32; 3] {
    clamp1(tint::mix([0.52, 0.45, 0.32], p.of(Material::Wood), 0.25))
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
