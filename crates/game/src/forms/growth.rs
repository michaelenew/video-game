//! **What grows and lies on the Underfall's ground, drawn**
//! (`sim::underfall::growth`): trees, bushes, reed clumps and sedge tussocks,
//! stones, branches and fallen trunks, each built from its table entry -- its
//! place, its footprint, its height, its yaw and its variant -- so the drawing
//! is the table, and what collides (a trunk, a boulder, a big log) is where it
//! is drawn.
//!
//! **Smooth, shared-vertex forms** in the Underfall's own palette
//! ([`shapes`]: lumps, limbs, skirts): a crown of many clumps on visible
//! limbs, a conifer's drooping tiers, a bush of stems under a mound of
//! leaf, a few stalks for a reed clump. They are the *big things*;
//! the blades, the grass and the leaves among them are the Look lead's
//! (`sim::underfall::growth`'s fields). Built a chunk at a time into one
//! mesh (`crate::growth`), so a thousand of them is a few draws.

use bevy::prelude::*;
use look::Palette;
use sim::underfall::growth::{BONES, FERN, Kind, Plant};

use super::Kit;
use crate::shapes::hash01;

pub(super) mod shapes;
pub(crate) mod trees;

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    look::tint::mix(a, b, t.clamp(0.0, 1.0))
}

fn scale(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn plant_at(p: &Plant, o: Vec3) -> Vec3 {
    Vec3::new(p.x as f32 / 100.0, p.y as f32 / 100.0, p.z as f32 / 100.0) - o
}

fn seed_of(p: &Plant) -> u32 {
    (p.x.wrapping_mul(73856093) ^ p.z.wrapping_mul(19349663)) as u32
}

/// **A bush**, by its variant (0 a round dense mound, 1 low and spreading,
/// 2 upright, stemmy, 3 a thicket of small leaf, mossed): **stems** from the
/// ground you can see into at the foot, a **dark skirt** where the leaves
/// meet the earth, and on it a mound of small clumps -- the higher and the
/// further out, the lighter; the lower and the further in, the darker -- so
/// it is dense, irregular and deep. Far: three clumps and no stems.
/// Vertices: near about 200, far about 44.
fn bush(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette, near: bool) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    let (spread, tall, small) = match p.variant {
        1 => (1.2, 0.7, 1.0),
        2 => (0.75, 1.35, 0.85),
        3 => (0.95, 1.0, 0.65),
        _ => (1.0, 1.0, 1.0),
    };
    let (r, h) = (r * spread, h * tall);
    let mut leaf = look::cover::bush_leaf(pal, hash01(seed, 0, 4), hash01(seed, 0, 5));
    if p.variant == 3 {
        leaf = mix(leaf, pal.moss(), 0.4);
    }
    let from = kit.len();
    let heart = c + Vec3::Y * h * 0.35;
    let depth_of = move |pos: Vec3| {
        let rim = Vec2::new(pos.x - c.x, pos.z - c.z).length() / r.max(0.1);
        let low = 1.0 - ((pos.y - c.y) / h.max(0.1)).clamp(0.0, 1.0);
        (0.75 * (1.0 - rim.clamp(0.0, 1.0)) * 0.7 + 0.5 * low).clamp(0.0, 1.0)
    };
    let tone = |k: u32| {
        scale(
            mix(leaf, [0.5, 0.45, 0.18], 0.16 * hash01(seed, k, 6)),
            0.9 + 0.2 * hash01(seed, k, 7),
        )
    };
    if near {
        // Stems, fanning up and out of the ground.
        let wood = look::cover::bark_at(pal, scale(pal.bark(), 1.1), 0.0, 0.0, 0.5);
        let n = if p.variant == 2 { 7 } else { 5 };
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU + hash01(seed, i, 8) * 0.9;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let reach = if p.variant == 2 { 0.3 } else { 0.62 };
            let w = 0.025 + 0.012 * r.min(1.5);
            let pts = [
                c + d * r * 0.1 - Vec3::Y * 0.05,
                c + d * r * reach * hash01(seed, i, 9).max(0.5) + Vec3::Y * h * 0.55,
            ];
            let paint =
                move |_: Vec3, up: f32, k: f32| scale(wood, 0.75 + 0.5 * k * (1.0 - 0.4 * up));
            shapes::limb(kit, &pts, &[w * 1.3, w * 0.6], 4, seed ^ i, false, &paint);
        }
    }
    // The skirt: broad, flat, nearly black, so the gaps between clumps are
    // shade and not the ground showing through.
    let dark = look::cover::crown_leaf(leaf, 0.2, 1.0, 0.4);
    shapes::lump(
        kit,
        c + Vec3::Y * h * 0.12,
        Vec3::new(r * 0.92, h * 0.28, r * 0.92),
        seed ^ 3,
        if near { (2, 8) } else { (2, 6) },
        heart,
        0.3,
        0.5,
        &|_, _, _| dark,
    );
    let n = if near { 9 + (r * 3.0) as u32 } else { 2 };
    for j in 0..n.min(15) {
        let a = j as f32 * 2.399_963 + hash01(seed, j, 1) * 0.6;
        let rho = r * 0.78 * ((j as f32 + 0.5) / n as f32).sqrt();
        let hill = 1.0 - (rho / (r * 0.95)).powi(2) * 0.55;
        let y = h * (0.28 + 0.4 * hill * (0.75 + 0.5 * hash01(seed, j, 2)));
        let rc = r * (0.3 + 0.12 * hash01(seed, j, 3)) * small * if near { 1.0 } else { 1.5 };
        let at = c + Vec3::new(a.cos() * rho, y, a.sin() * rho);
        let paint = move |pos: Vec3, up: f32, k: f32| {
            look::cover::crown_leaf(tone(j), up, depth_of(pos), k)
        };
        shapes::lump(
            kit,
            at,
            Vec3::new(rc, rc * 0.72, rc),
            seed ^ ((j + 1) * 41),
            (2, 6),
            heart,
            0.5,
            1.0,
            &paint,
        );
    }
    lift(kit, from, pal);
}

/// A stalk: a thin three-sided spike from `a` bending to `b`.
fn stalk(kit: &mut Kit, a: Vec3, b: Vec3, w: f32, col: [f32; 3], tip: [f32; 3]) {
    let up = (b - a).normalize_or(Vec3::Y);
    let side = up.cross(Vec3::X).normalize_or(Vec3::Z) * w;
    let fore = up.cross(side).normalize_or(Vec3::X) * w;
    let ring = [
        a + side,
        a - side * 0.5 + fore * 0.87,
        a - side * 0.5 - fore * 0.87,
    ];
    for k in 0..3 {
        let (p, q) = (ring[k], ring[(k + 1) % 3]);
        kit.poly(
            &[p, q, b],
            (p + q) * 0.5 - a,
            if k == 0 { tip } else { col },
        );
    }
}

/// **A reed clump**: stalks leaning out of a ragged oval, long blades among
/// them, no two the same height. (The Look lead draws the blades proper.)
pub fn reeds(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    let moss = pal.moss();
    let straw = mix(moss, [0.62, 0.55, 0.32], 0.5);
    let n = (7.0 + r * 6.0).min(18.0) as u32;
    for k in 0..n {
        let a = hash01(seed, k, 1) * std::f32::consts::TAU;
        let d = r * 0.85 * hash01(seed, k, 2).sqrt();
        let base = c + Vec3::new(a.cos() * d, -0.12, a.sin() * d);
        let hh = h * (0.55 + 0.45 * hash01(seed, k, 3));
        let lean = Vec3::new(a.cos(), 0.0, a.sin()) * hh * (0.05 + 0.2 * hash01(seed, k, 4));
        let col = mix(moss, straw, 0.15 + 0.55 * hash01(seed, k, 5));
        stalk(
            kit,
            base,
            base + Vec3::Y * hh + lean,
            0.06 + 0.04 * hash01(seed, k, 6),
            col,
            scale(col, 1.2),
        );
    }
}

/// **A sedge tussock**: a low fountain of blades -- or, as variant
/// [`FERN`], a fan of fern fronds ([`fern`]).
pub fn sedge(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    if p.variant == FERN {
        return fern(kit, o, p, pal, true);
    }
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    let moss = pal.moss();
    let n = 7 + seed % 4;
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU + hash01(seed, k, 1);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let hh = h * (0.6 + 0.4 * hash01(seed, k, 2));
        let col = mix(moss, [0.7, 0.68, 0.3], 0.2 + 0.5 * hash01(seed, k, 3));
        let base = c + out * r * 0.25 * hash01(seed, k, 4);
        stalk(
            kit,
            base,
            base + out * hh * (0.45 + 0.4 * hash01(seed, k, 5)) + Vec3::Y * hh,
            0.05,
            col,
            scale(col, 1.25),
        );
    }
}

/// **A few loose stones**: one to three rounded lumps with a flat bed, pale
/// like the Lip's rock, lichened, mossed on top and damp dark at the foot,
/// lent the shade's light as the boulders are (`Palette::bounce`). As variant
/// [`BONES`], a long pale bone ([`bones`]).
pub fn scree(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    if p.variant == BONES {
        return bones(kit, o, p, pal);
    }
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    let from = kit.len();
    let n = if r > 0.2 { 1 + seed % 3 } else { 1 };
    for i in 0..n {
        let a = hash01(seed, i, 1) * std::f32::consts::TAU;
        let (at, rr) = if i == 0 {
            (c, r * 1.4)
        } else {
            let d = r * (0.9 + 0.7 * hash01(seed, i, 2));
            (
                c + Vec3::new(a.cos() * d, 0.0, a.sin() * d),
                r * (0.55 + 0.35 * hash01(seed, i, 3)),
            )
        };
        let hh = h * (0.8 + 0.5 * hash01(seed, i, 4));
        let floor = at.y;
        let paint = move |pos: Vec3, up: f32, k: f32| {
            let wet = (1.0 - (pos.y - floor) / (hh * 0.7 + 0.04)).clamp(0.0, 1.0);
            let lichen = if hash01(seed, i * 7 + (k * 5.0) as u32, 9) > 0.62 {
                1.0
            } else {
                0.0
            };
            look::cover::boulder_stone(pal, k, up, lichen * 0.8, 0.0, wet * wet)
        };
        shapes::lump(
            kit,
            at + Vec3::Y * hh * 0.3,
            Vec3::new(rr, hh, rr * (0.7 + 0.35 * hash01(seed, i, 5))),
            seed ^ ((i + 1) * 211),
            (2, 7),
            at,
            0.0,
            0.45,
            &paint,
        );
    }
    lift(kit, from, pal);
}

/// **A fern**: a fan of fronds from one root, each a rachis that arches out
/// and droops, with leaflets off it on both sides, every one a triangle, drawn
/// both ways round so a frond is seen from under as well as over. Near: five
/// fronds of three leaflets a side, about 180 vertices; far: two of two, and
/// one way round.
fn fern(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette, near: bool) {
    let c = plant_at(p, o);
    let h = (p.h as f32 / 100.0).max(0.1);
    let seed = seed_of(p);
    let from = kit.len();
    let (fronds, pinnae) = if near { (5u32, 3u32) } else { (2, 2) };
    for f in 0..fronds {
        let a = f as f32 / fronds as f32 * std::f32::consts::TAU + 0.6 * hash01(seed, f, 1);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let len = h * (0.75 + 0.5 * hash01(seed, f, 2));
        // The rachis: out, and up, then over and down at the tip.
        let at = |t: f32| c + out * (len * 0.9 * t) + Vec3::Y * (len * (0.85 * t - 0.45 * t * t));
        for i in 0..pinnae {
            let t = 0.25 + 0.6 * i as f32 / (pinnae - 1).max(1) as f32;
            let base = at(t);
            let d = (at(t + 0.05) - base).normalize_or(out);
            let side = d.cross(Vec3::Y).normalize_or(Vec3::X);
            let plen = len * (0.42 - 0.2 * t) * (0.85 + 0.3 * hash01(seed, f * 8 + i, 3));
            let tip_lean = 0.5 * d - 0.35 * Vec3::Y;
            let rgb = look::fallen::frond(pal, t);
            for s in [-1.0f32, 1.0] {
                let dir = (side * s * 0.8 + tip_lean).normalize_or(side * s);
                let tip = base + dir * plen;
                let next = at(t + 0.05);
                let out_n = (side * s + Vec3::Y * 0.6).normalize_or(Vec3::Y);
                let pts = [base, tip, next];
                kit.poly(&pts, out_n, rgb);
                if near {
                    kit.poly(&pts, -out_n, rgb);
                }
            }
        }
    }
    lift(kit, from, pal);
}

/// **A bone** on the scree (variant [`BONES`]): a pale shaft lying along the
/// plant's yaw, its ends knobbed, `r` the long half (metres) and `h` the
/// height of its knobs (3 to 14 cm). Vertices: about 70.
pub fn bones(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let r = (p.r as f32 / 100.0).max(0.05);
    let h = (p.h as f32 / 100.0).max(0.03);
    let seed = seed_of(p);
    let a = p.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let axis = Vec3::new(a.cos(), 0.0, a.sin());
    let from = kit.len();
    let knob = h * 0.5;
    let shaft = h * 0.22;
    let at = c + Vec3::Y * knob * 0.8;
    let (lo, hi) = (at - axis * (r - knob), at + axis * (r - knob));
    let rgb = look::fallen::bone(pal, hash01(seed, 4, 1));
    kit.tube(lo, hi, shaft, shaft, 5, rgb, None);
    for end in [lo, hi] {
        let k = look::fallen::bone(pal, hash01(seed, end.x.to_bits(), 2));
        kit.nugget(end, Vec3::splat(knob * 2.2), seed ^ 0x51, k);
    }
    lift(kit, from, pal);
}

/// **Lend what was built since `from` the light the shade lacks**
/// (`Palette::bounce`, as `forms::ledge::lift` does for the Lip's face): the
/// colour tinted warm, the ambient's gain in the vertex alpha.
pub(super) fn lift(kit: &mut Kit, from: usize, pal: &Palette) {
    kit.recolour(from, |_, n, c| {
        let b = pal.bounce((n.y * 0.5 + 0.5).clamp(0.0, 1.0));
        [
            c[0] * b.tint[0],
            c[1] * b.tint[1],
            c[2] * b.tint[2],
            b.gain.copysign(c[3]),
        ]
    });
}

/// **Branches on the ground**: a main limb and two or three sticks across it.
pub fn deadwood(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    let wood = scale(
        mix(pal.bark(), [0.62, 0.58, 0.5], 0.35),
        0.85 + 0.3 * hash01(seed, 1, 1),
    );
    let t = p.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let n = 3 + seed % 2;
    for k in 0..n {
        let a = t + (k as f32 - 1.0) * 0.7 + hash01(seed, k, 2) * 0.5;
        let len = r
            * (if k == 0 {
                1.0
            } else {
                0.55 + 0.35 * hash01(seed, k, 3)
            });
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        let off = Vec3::new(-d.z, 0.0, d.x) * (k as f32 - 1.0) * 0.22;
        let w = 0.03 + 0.02 * hash01(seed, k, 4) + h * 0.0;
        let a0 = c + off - d * len * 0.5 + Vec3::Y * (w + 0.04 * k as f32);
        let b0 = c + off + d * len * 0.5 + Vec3::Y * (w + 0.1 * hash01(seed, k, 5));
        kit.tube(a0, b0, w, w * 0.6, 4, wood, Some(scale(wood, 1.2)));
    }
}

/// **A fallen trunk** lying along `yaw` over `centre` (its middle, on the
/// ground): `len` long and `girth` across, grey and barkless, knots where limbs
/// were. Built in `kit` at `centre`.
pub fn log_at(
    kit: &mut Kit,
    centre: Vec3,
    yaw: f32,
    len: f32,
    girth: f32,
    seed: u32,
    pal: &Palette,
) {
    let d = Vec3::new(yaw.cos(), 0.0, yaw.sin());
    let side = Vec3::new(-d.z, 0.0, d.x);
    let wood = scale(
        mix(pal.bark(), [0.64, 0.6, 0.54], 0.45),
        0.85 + 0.3 * hash01(seed, 1, 1),
    );
    let r0 = girth * 0.5;
    let up = Vec3::Y * r0 * 0.78;
    // Three lengths with a slight bend and taper, thick at the root end.
    let pts = [
        centre - d * len * 0.5,
        centre - d * len * 0.17 + side * len * 0.015,
        centre + d * len * 0.17 - side * len * 0.02,
        centre + d * (len * 0.5 - r0 * 1.2),
    ];
    let radii = [r0 * 1.1, r0 * 1.0, r0 * 0.88, r0 * 0.7];
    // Moss along the top, the pale heartwood showing at the ends, and the
    // far end **broken**: a jagged splinter, not a sawn disc.
    let moss = mix(wood, scale(pal.moss(), 0.85), 0.55);
    let heart = mix(wood, [0.78, 0.66, 0.48], 0.6);
    for k in 0..3 {
        kit.tube_topped(
            pts[k] + up,
            pts[k + 1] + up,
            radii[k],
            radii[k + 1],
            8,
            (scale(wood, 0.95 - 0.1 * hash01(seed, k as u32, 6)), moss),
            (k == 0).then_some(heart),
        );
    }
    let axis = d;
    let end = pts[3] + up;
    let e_side = Vec3::Y.cross(axis).normalize_or(side);
    let e_up = axis.cross(e_side).normalize_or(Vec3::Y);
    let ring = |j: u32| {
        let a = j as f32 / 8.0 * std::f32::consts::TAU;
        let jag = 0.55 + 0.9 * hash01(seed, j, 7);
        end + (e_side * a.cos() + e_up * a.sin()) * radii[3] * 0.92
            + axis * radii[3] * 0.6 * jag * (a.sin() * 0.5 + 0.8)
    };
    let tip = end + axis * radii[3] * 1.1;
    for j in 0..8 {
        let (a, b) = (ring(j), ring(j + 1));
        kit.poly(
            &[a, b, tip],
            (a + b) * 0.5 - end + axis,
            scale(heart, 0.75 + 0.3 * hash01(seed, j, 8)),
        );
    }
    // The stubs of limbs.
    for k in 0..2u32 {
        let along = (hash01(seed, k, 2) - 0.5) * len * 0.7;
        let s = if k == 0 { 1.0 } else { -1.0 };
        let from = centre + d * along + up;
        let to = from
            + (side * s * 0.8 + Vec3::Y * 0.6).normalize() * r0 * (1.0 + 1.4 * hash01(seed, k, 3));
        kit.tube(
            from,
            to,
            r0 * 0.22,
            r0 * 0.14,
            4,
            scale(wood, 0.92),
            Some(scale(wood, 0.7)),
        );
    }
}

/// **A log as a mesh of its own**, in the box `size` (`len`, `girth` of the
/// box, `girth`): for the collision's solid (`Shape::Turned` wood), laid along
/// `+x` about its middle, to be turned.
pub fn log(size: Vec3, seed: u32, pal: &Palette) -> Mesh {
    let mut kit = Kit::new();
    let girth = size.z;
    // The box reaches a quarter of the girth under the ground.
    let ground = -size.y * 0.5 + girth * 0.25;
    log_at(
        &mut kit,
        Vec3::new(0.0, ground, 0.0),
        0.0,
        size.x,
        girth,
        seed,
        pal,
    );
    kit.build()
}

/// What each layer of a chunk is made of.
pub fn draw(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    match p.kind {
        Kind::Tree => trees::tree(kit, o, p, pal, true),
        Kind::Bush => bush(kit, o, p, pal, true),
        Kind::Reed => reeds(kit, o, p, pal),
        Kind::Sedge => sedge(kit, o, p, pal),
        Kind::Scree => scree(kit, o, p, pal),
        Kind::Deadwood => deadwood(kit, o, p, pal),
        Kind::Log => {
            let t = p.yaw as f32 / 65536.0 * std::f32::consts::TAU;
            let c = plant_at(p, o);
            log_at(
                kit,
                c - Vec3::Y * (p.h as f32 / 200.0 * 0.78),
                t,
                p.r as f32 / 50.0,
                p.h as f32 / 100.0,
                seed_of(p),
                pal,
            );
        }
        Kind::Boulder => {}
    }
}

// -- far forms ---------------------------------------------------------------

/// **What is drawn of an entry when it is far off** (`crate::growth`): the
/// same plant in a fifth of the vertices. A tree is a thin trunk and two
/// lumps (or two cones, for a conifer), by its variant and its own seed, so
/// no two are the same shape and the crowns are ragged; a bush one lump; a
/// reed or sedge clump three stalks; a stick one stalk lying; a stone or a
/// log as it is (they are small). Colours are `look::cover`'s, never above 1.
pub fn draw_far(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    match p.kind {
        Kind::Tree => trees::tree(kit, o, p, pal, false),
        Kind::Bush => bush(kit, o, p, pal, false),
        Kind::Reed => reeds_far(kit, o, p, pal),
        Kind::Sedge => sedge_far(kit, o, p, pal),
        Kind::Deadwood => deadwood_far(kit, o, p, pal),
        Kind::Scree | Kind::Log => draw(kit, o, p, pal),
        Kind::Boulder => {}
    }
}

fn reeds_far(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    for k in 0..3u32 {
        let a = hash01(seed, k, 1) * std::f32::consts::TAU;
        let d = r * 0.6 * hash01(seed, k, 2).sqrt();
        let base = c + Vec3::new(a.cos() * d, -0.12, a.sin() * d);
        let hh = h * (0.6 + 0.4 * hash01(seed, k, 3));
        let lean = Vec3::new(a.cos(), 0.0, a.sin()) * hh * 0.15;
        let col = look::cover::reed_stalk(pal, hash01(seed, k, 5));
        stalk(
            kit,
            base,
            base + Vec3::Y * hh + lean,
            0.16,
            col,
            look::cover::lighter(col, 1.2),
        );
    }
}

fn sedge_far(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    if p.variant == FERN {
        return fern(kit, o, p, pal, false);
    }
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    for k in 0..3u32 {
        let a = k as f32 / 3.0 * std::f32::consts::TAU + hash01(seed, k, 1);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let hh = h * (0.7 + 0.3 * hash01(seed, k, 2));
        let col = look::cover::sedge_blade(pal, hash01(seed, k, 3));
        let base = c + out * r * 0.2;
        stalk(
            kit,
            base,
            base + out * hh * 0.6 + Vec3::Y * hh,
            0.14,
            col,
            look::cover::lighter(col, 1.25),
        );
    }
}

/// A pile of sticks, far off: one stick, lying.
fn deadwood_far(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let seed = seed_of(p);
    let a = p.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let len = (p.r as f32 / 100.0).max(0.4);
    let bark = scale(pal.bark(), 0.8 + 0.4 * hash01(seed, 2, 1));
    stalk(
        kit,
        c,
        c + Vec3::new(a.cos(), 0.12, a.sin()) * len,
        0.12,
        bark,
        bark,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plant(kind: Kind, variant: u8, h: i32, r: i32) -> Plant {
        Plant {
            kind,
            x: 1234,
            z: 5678,
            y: 0,
            r,
            h,
            yaw: 12345,
            variant,
            sink: 0,
            hard: false,
        }
    }

    fn vertices(p: &Plant, near: bool) -> (usize, Mesh) {
        let pal = look::palette::of(sim::arena::ArenaId::UNDERFALL);
        let mut kit = Kit::new();
        if near {
            draw(&mut kit, Vec3::ZERO, p, &pal);
        } else {
            draw_far(&mut kit, Vec3::ZERO, p, &pal);
        }
        let n = kit.len();
        (n, kit.build())
    }

    /// **Vertices a tree** (`trees`' header): near 800 and far 140 at the
    /// most, whatever its habit or size. The far form is most of what is
    /// drawn, and is cheaper than the flat-shaded one it replaced (about
    /// 220), so the growth costs less than it did.
    #[test]
    fn a_tree_stays_in_its_budget() {
        for variant in 0..4u8 {
            for h in [650, 1200, 1900, 3200] {
                let r = (h / if variant == 1 { 46 } else { 33 }).max(26);
                let p = plant(Kind::Tree, variant, h, r);
                let (near, _) = vertices(&p, true);
                let (far, _) = vertices(&p, false);
                assert!(near <= 800, "variant {variant} h {h}: {near} near");
                assert!(far <= 140, "variant {variant} h {h}: {far} far");
                assert!(
                    far * 3 < near * 2 + 40,
                    "variant {variant}: far {far} near {near}"
                );
            }
        }
    }

    /// **A fern** (`growth::FERN`, a sedge's variant): the budget its header
    /// gives, near about 180 vertices and far a few dozen, for any size.
    #[test]
    fn a_fern_stays_in_its_budget() {
        for r in [20, 40, 60] {
            for h in [30, 50, 80] {
                let p = plant(Kind::Sedge, sim::underfall::growth::FERN, h, r);
                let (near, _) = vertices(&p, true);
                let (far, _) = vertices(&p, false);
                assert!(near <= 200, "h {h} r {r}: {near} near");
                assert!(far <= 40, "h {h} r {r}: {far} far");
            }
        }
    }

    /// **A bone** (`growth::BONES`, a scree's variant): a few dozen vertices.
    #[test]
    fn a_bone_stays_in_its_budget() {
        for h in [3, 8, 14] {
            let p = plant(Kind::Scree, sim::underfall::growth::BONES, h, 15);
            let (near, _) = vertices(&p, true);
            assert!(near <= 80, "h {h}: {near} near");
        }
    }

    /// A bush is about two hundred vertices near and under fifty far.
    #[test]
    fn a_bush_stays_in_its_budget() {
        for variant in 0..4u8 {
            for r in [42, 90, 140, 240] {
                let p = plant(Kind::Bush, variant, r * 8 / 10, r);
                let (near, _) = vertices(&p, true);
                let (far, _) = vertices(&p, false);
                assert!(near <= 340, "variant {variant} r {r}: {near} near");
                assert!(far <= 60, "variant {variant} r {r}: {far} far");
            }
        }
    }

    /// Both forms of a tree stand in the same place and size: nothing is
    /// drawn past its height, under the ground, or farther out than a crown
    /// can be (so the hand-over does not move a silhouette).
    #[test]
    fn both_forms_of_a_tree_are_the_same_size() {
        for variant in 0..4u8 {
            let h = 1500;
            let p = plant(Kind::Tree, variant, h, h / 33);
            for near in [true, false] {
                let (_, mesh) = vertices(&p, near);
                let ps = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .and_then(|a| a.as_float3())
                    .unwrap();
                let (cx, cz) = (12.34, 56.78);
                for q in ps {
                    let flat = ((q[0] - cx).powi(2) + (q[2] - cz).powi(2)).sqrt();
                    assert!(
                        q[1] <= h as f32 / 100.0 * 1.08,
                        "v{variant} near {near}: y {}",
                        q[1]
                    );
                    assert!(q[1] >= -0.7, "v{variant} near {near}: y {}", q[1]);
                    assert!(
                        flat <= h as f32 / 100.0 * 0.7,
                        "v{variant} near {near}: {flat} out"
                    );
                }
            }
        }
    }

    /// No normal or colour is NaN, and no colour is above one: a vertex that
    /// is would draw as a hole or a flare.
    #[test]
    fn every_vertex_is_finite_and_never_above_white() {
        for kind in [Kind::Tree, Kind::Bush, Kind::Scree] {
            for variant in 0..4u8 {
                let p = plant(kind, variant, 1100, 40);
                for near in [true, false] {
                    let (_, mesh) = vertices(&p, near);
                    if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(ns)) =
                        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                    {
                        assert!(ns.iter().all(|n| n.iter().all(|v| v.is_finite())));
                    }
                    if let Some(bevy::render::mesh::VertexAttributeValues::Float32x4(cs)) =
                        mesh.attribute(Mesh::ATTRIBUTE_COLOR)
                    {
                        assert!(
                            cs.iter()
                                .all(|c| c[..3].iter().all(|v| (0.0..=1.0).contains(v))),
                            "{kind:?} {variant}"
                        );
                    }
                }
            }
        }
    }
}
