//! **The colours of the Underfall's jump course stones** (`game::forms::stone`):
//! what a step, a shore plate, a hung stone, a root and a broken boulder are
//! made of, so a first-time player tells the one you stand on from the one that
//! is scenery. Albedo, never above 1; the caller lends the shade's light
//! (`Palette::bounce`). Nothing here decides a shape.
//!
//! The reading is a ladder of value, from the thing you aim at down:
//!
//! 1. **the lip**, the bright edge of anything a foot goes on: the palest
//!    colour on any stone, a hair of it, so the outline of every step is a lit
//!    line against the water, the face under it and the wall behind;
//! 2. **the top**, flat and pale, a little warm, mossed only at its rim;
//! 3. **the face**, a step darker, and darker still just under the lip (the
//!    dark a ledge leaves on what is under it);
//! 4. **the wet band**, where the lake has darkened the stone and slimed it;
//! 5. **the underside** of a hung stone, never black: the lake lights it from
//!    below, so it is a cool mid-grey a few steps under the face.
//!
//! Judged lit (`palette::lit`), never as albedo.

use crate::palette::Palette;
use crate::tint;
use sim::arena::Material;

fn scale(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn clamp1(c: [f32; 3]) -> [f32; 3] {
    c.map(|v| v.clamp(0.0, 1.0))
}

/// **The shade's light a stone is lent** (`Palette::bounce`), by which way
/// the vertex faces (`n_y`, -1 under to 1 on top). A flat top was lent the
/// least of anything (the fill is meant to reach it) and in the cave there is
/// no fill: it came out the darkest face of the stone, and the thing a foot goes
/// on is the thing that must read. So a top is lent more than a face, and
/// what hangs under a stone most, a stone's value ladder
/// ([`lip`] over [`top`] over [`face`] over [`under`]) then being albedo's
/// alone and the same in sun or shade.
pub fn lent(p: &Palette, n_y: f32, hung: bool) -> crate::palette::Bounce {
    let n_y = n_y.clamp(-1.0, 1.0);
    let up = if n_y > 0.0 {
        0.5 - TOP_LEND * n_y
    } else {
        (0.5 + UNDER_LEND * n_y).max(0.0)
    };
    let b = p.bounce(up);
    // What hangs is lit by nothing but the cave's ambient light, and what
    // faces down gets the least of that: more is lent it, to a floor.
    let under = if hung {
        let t = ((0.3 - n_y) / 0.8).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    } else {
        0.0
    };
    crate::palette::Bounce {
        tint: b.tint,
        gain: b.gain * (1.0 + TOP_BOOST * n_y.max(0.0)) * (1.0 + UNDER_BOOST * under),
    }
}

/// How much more of the ambient lift a hung stone's underside is lent.
pub const UNDER_BOOST: f32 = 1.4;

/// And how much more of that gain a top is given.
pub const TOP_BOOST: f32 = 0.5;

/// How far a top is lent past a face (in `Palette::bounce`'s own `up`).
pub const TOP_LEND: f32 = 0.15;
/// And how far an underside is.
pub const UNDER_LEND: f32 = 0.9;

/// The bone the course's stone is: the Lip's own pale rock, cooled toward the
/// crag a little.
fn bone(p: &Palette) -> [f32; 3] {
    tint::mix(p.lip_rock(), p.crag(), 0.12)
}

/// **The flat top of a step or plate**: pale bone, `k` 0..1 its mottle, `rim`
/// 0..1 how near the edge (a little moss at the rim only, never in the middle
/// where the eye looks for the footing).
pub fn top(p: &Palette, k: f32, rim: f32) -> [f32; 3] {
    let c = scale(bone(p), 0.92 + 0.12 * k.clamp(0.0, 1.0));
    let moss = scale(p.moss(), 1.1);
    clamp1(tint::mix(c, moss, 0.14 * rim.clamp(0.0, 1.0)))
}

/// **The lip**: the edge a step is read by. The palest thing on the stone.
pub fn lip(p: &Palette) -> [f32; 3] {
    clamp1(scale(tint::mix(p.lip_rock(), [1.0, 0.97, 0.86], 0.5), 1.05))
}

/// **One stone's own tone**, so no two beside each other are one colour:
/// `t` 0 cool and darker (long weathered), 1 warm and paler (lately broken).
/// The same for every part of a stone, so its ladder holds.
pub fn tone(c: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    let k = tint::mix([0.89, 0.9, 0.93], [1.03, 1.0, 0.95], t);
    clamp1([c[0] * k[0], c[1] * k[1], c[2] * k[2]])
}

/// **One of the slabs a cracked top is in**, `t` 0..1: a shade under or over
/// its neighbour, by too little to take it off the top's rung of the ladder.
pub fn patch(c: [f32; 3], t: f32) -> [f32; 3] {
    clamp1(scale(c, 0.86 + 0.2 * t.clamp(0.0, 1.0)))
}

/// **Moss** on stone, `w` 0..1 how thick.
pub fn moss(p: &Palette, c: [f32; 3], w: f32) -> [f32; 3] {
    let green = scale(p.moss(), 1.05);
    clamp1(tint::mix(c, green, 0.4 * w.clamp(0.0, 1.0)))
}

/// **A damp patch** on a top: darker and cooler, `w` 0..1.
pub fn damp(p: &Palette, c: [f32; 3], w: f32) -> [f32; 3] {
    let w = w.clamp(0.0, 1.0);
    let cool = scale(tint::mix(c, p.of(Material::Water), 0.3), 0.85);
    clamp1(tint::mix(c, cool, 0.55 * w))
}

/// **A crack in a top**: the dark of a joint.
pub fn crack(p: &Palette) -> [f32; 3] {
    face(p, 0.5, 0.35, 0.0)
}

/// **The lip, as worn as it is**: `worn` 0 fresh and at its palest, 1 gone
/// back nearly to the top's own colour; `k` the mottle.
pub fn worn_lip(p: &Palette, k: f32, worn: f32) -> [f32; 3] {
    let w = worn.clamp(0.0, 1.0);
    tint::mix(lip(p), top(p, k, 0.0), 0.1 + 0.65 * w * w)
}

/// **The face of a stone**: a step darker than the top, `k` 0..1 mottled, `crack`
/// 0..1 a joint, `under` 0..1 how far it is in the lip's shadow (1 just under
/// the lip, 0 a metre down).
pub fn face(p: &Palette, k: f32, crack: f32, under: f32) -> [f32; 3] {
    let c = scale(
        tint::mix(bone(p), p.crag(), 0.22),
        0.66 + 0.2 * k.clamp(0.0, 1.0),
    );
    let c = scale(c, 1.0 - 0.7 * crack.clamp(0.0, 1.0));
    clamp1(scale(c, 1.0 - 0.28 * under.clamp(0.0, 1.0)))
}

/// **Stone the lake has wet**: darker and greener, `w` 0..1 (1 at the waterline).
pub fn wet(p: &Palette, c: [f32; 3], w: f32) -> [f32; 3] {
    let w = w.clamp(0.0, 1.0);
    let slime = scale(tint::mix(p.moss(), p.of(Material::Water), 0.25), 0.8);
    clamp1(scale(tint::mix(c, slime, 0.35 * w), 1.0 - 0.3 * w))
}

/// **The underside of a hung stone**: a mid-grey cool from the lake's light,
/// `k` 0..1 mottled, `depth` 0..1 how far down it (0 at the rim, 1 at the point,
/// where it takes a little of the dark). Lit enough to read: about the face's
/// value, never black.
pub fn under(p: &Palette, k: f32, depth: f32) -> [f32; 3] {
    let cool = tint::mix(p.crag(), p.of(Material::Water), 0.18);
    let c = scale(cool, 0.9 + 0.25 * k.clamp(0.0, 1.0));
    clamp1(scale(c, 1.0 - 0.18 * depth.clamp(0.0, 1.0)))
}

/// **A broken stone** (the rubble): grey, sharp, `k` 0..1 by its face, `fresh`
/// 0..1 a new break (pale), `up` 0..1 how far it faces the sky, `w` 0..1 damp.
pub fn broken(p: &Palette, k: f32, fresh: f32, up: f32, w: f32) -> [f32; 3] {
    let grey = tint::mix(p.crag(), [0.5, 0.48, 0.44], 0.5);
    let lit = scale(
        grey,
        (0.7 + 0.35 * k.clamp(0.0, 1.0)) * (0.88 + 0.22 * up.clamp(0.0, 1.0)),
    );
    let fresh_c = tint::mix(bone(p), [0.86, 0.82, 0.72], 0.5);
    let c = tint::mix(lit, fresh_c, 0.4 * fresh.clamp(0.0, 1.0));
    wet(p, c, 0.7 * w)
}

/// **A root's bark**, `k` 0..1 mottled, `up` 0..1 facing the sky (a little grey
/// moss on what faces up).
pub fn bark(p: &Palette, k: f32, up: f32) -> [f32; 3] {
    let wood = tint::mix(p.of(Material::Wood), [0.5, 0.46, 0.4], 0.72);
    let c = scale(wood, 0.8 + 0.4 * k.clamp(0.0, 1.0));
    clamp1(tint::mix(c, scale(p.moss(), 0.9), 0.2 * up.clamp(0.0, 1.0)))
}

/// **The worn top of a root**: pale, a trodden board, lighter than its bark so
/// the footing reads.
pub fn root_top(p: &Palette, k: f32) -> [f32; 3] {
    clamp1(tint::mix(bark(p, k, 0.0), [0.82, 0.72, 0.55], 0.5))
}

/// **The lip of a root's top**: the worn top, a third of the way to a pale
/// cream, so a board's edge is a lit line as a stone's is.
pub fn root_lip(p: &Palette, k: f32) -> [f32; 3] {
    clamp1(tint::mix(root_top(p, k), [1.0, 0.95, 0.8], 0.3))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::ArenaId;

    fn luma(c: [f32; 3]) -> f32 {
        let c = crate::palette::lit(c);
        0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    }

    /// Every colour is an albedo: no channel is over one.
    #[test]
    fn every_stone_colour_is_an_albedo() {
        let p = crate::palette::of(ArenaId::UNDERFALL);
        let mut all = vec![lip(&p)];
        for k in [0.0, 0.5, 1.0] {
            for x in [0.0, 0.5, 1.0] {
                all.push(top(&p, k, x));
                all.push(face(&p, k, x, x));
                all.push(wet(&p, face(&p, k, 0.0, 0.0), x));
                all.push(under(&p, k, x));
                all.push(broken(&p, k, x, x, x));
                all.push(tone(lip(&p), x));
                all.push(moss(&p, top(&p, k, x), x));
                all.push(damp(&p, top(&p, k, x), x));
                all.push(worn_lip(&p, k, x));
                all.push(crack(&p));
                all.push(patch(top(&p, k, x), x));
                all.push(bark(&p, k, x));
                all.push(root_top(&p, k));
                all.push(root_lip(&p, k));
            }
        }
        for c in all {
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{c:?}");
        }
    }

    /// **The ladder**, lit: the lip is the palest, the top is over the face,
    /// the face over the wet band, and an underside is not black.
    #[test]
    fn the_stones_value_ladder_reads() {
        let p = crate::palette::of(ArenaId::UNDERFALL);
        let (l, t) = (luma(lip(&p)), luma(top(&p, 0.5, 0.0)));
        let f = luma(face(&p, 0.5, 0.0, 0.0));
        let w = luma(wet(&p, face(&p, 0.5, 0.0, 0.0), 1.0));
        let u = luma(under(&p, 0.5, 0.5));
        assert!(l > t && t > f && f > w, "{l} {t} {f} {w}");
        assert!(u > 0.2, "an underside is lit: {u}");
        // Whatever stone's own tone and however worn, the lip is over the top
        // it edges and the top over the face under it.
        for k in [0.0, 0.5, 1.0] {
            let c = |c| luma(tone(c, k));
            assert!(c(worn_lip(&p, 0.5, 0.5)) > c(top(&p, 0.5, 0.0)));
            assert!(c(top(&p, 0.5, 0.0)) > c(face(&p, 0.5, 0.0, 0.0)));
            assert!(c(top(&p, 0.0, 0.0)) > c(crack(&p)));
            // The darker slab of a cracked top is still a top: over the face.
            assert!(c(patch(top(&p, 0.0, 0.0), 0.0)) > c(face(&p, 0.5, 0.0, 0.0)));
        }
    }
}
