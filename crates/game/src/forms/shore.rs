//! **The Underfall's shore cover, drawn** (`sim::underfall::cover`): the
//! pieces the table's boulders and reed stalks are made of, built from the
//! solid the simulation stands bodies on, so the drawing is the collision.
//!
//! - a **boulder layer** ([`boulder`]): one round layer of a stacked boulder,
//!   lumpy rather than straight, the lumps a function of the *world's*
//!   height and bearing, so the layers of one boulder, which share a middle
//!   (give or take the few centimetres each is out of true), meet in one
//!   skin and not in steps; stone worn pale, moss on what faces up;
//! - a **reed stalk** ([`reed`]): a thin, slightly leaning stalk with a clump
//!   of long blades at its head, to the box the simulation holds: a bed of
//!   them is a ragged green stand and not a row of posts.
//!
//! The leaning slabs are turned boxes (drawn as dry stone) and the logs
//! turned wood (drawn as logs): the generic forms draw both, and want
//! nothing here. Judged lit, in the game.

use bevy::prelude::*;
use look::Palette;

use super::Kit;
use super::bluff::{fbm, noise, smooth};
use crate::shapes::hash01;

/// **Water-worn rock at a bearing and a height**, as a pull in or out of a
/// layer's round: a low swell, a middling one, a fine roughness. It is a
/// function of the *world's* height and of the position round the stone's
/// circle (not of a vertex's number), so the layers of one boulder, however
/// finely each is cut, meet in one skin.
fn swell(seed: u32, a: f32, wy: f32) -> f32 {
    let (c, s) = (a.cos(), a.sin());
    let low = noise(seed, c * 1.1 + 40.0, s * 1.1 + wy * 0.8 + 40.0);
    let mid = noise(seed ^ 0x11, c * 2.7 + 7.0, s * 2.7 + wy * 2.1 + 7.0);
    let fine = noise(seed ^ 0x23, c * 6.1, s * 6.1 + wy * 4.7);
    0.86 + 0.26 * low + 0.1 * (mid - 0.5) + 0.05 * (fine - 0.5)
}

/// **A crack** in the stone, 0..1: a ridged noise's peak, running mostly
/// down the stone (a joint) and a few across it (a bed).
fn crack(seed: u32, a: f32, wy: f32) -> f32 {
    let (c, s) = (a.cos(), a.sin());
    let ridge = |n: f32| 1.0 - (2.0 * n - 1.0).abs();
    let joint = ridge(noise(seed ^ 0x31, c * 1.9 + 3.0, s * 1.9 + wy * 0.25 + 3.0));
    let bed = ridge(noise(seed ^ 0x32, c * 0.7 + 9.0, s * 0.7 + wy * 1.6 + 9.0));
    smooth(0.9, 0.985, joint).max(0.8 * smooth(0.93, 0.99, bed))
}

/// One layer of a boulder, in its own coordinates (about its middle), at
/// `at` (the world, map metres: the ground under it is asked of the table's
/// height). `radii` are across its foot and its top.
///
/// **Water-worn, not a pillow**: rounded and irregular by a swell that runs
/// through every layer of the stack, a flat bed that spreads a little at the
/// ground, the Lip's own pale rock (`look::cover::boulder_stone`) with moss on
/// its upper face, a few lichen spots, cracks that go in as grooves, and a
/// damp dark foot. It is **lent the shade's light** (`Palette::bounce`):
/// without it the sides, which only the blue ambient reaches, drew slate-blue.
pub fn boulder(radii: (f32, f32), height: f32, at: Vec3, seed: u32, p: &Palette) -> Mesh {
    let (bottom, top) = radii;
    let r = bottom.max(top);
    let sides = ((r * 12.0) as usize).clamp(16, 32);
    let bands = ((height * 4.0) as usize).clamp(3, 6);
    let round = |a: f32, t: f32| {
        let rr = bottom + (top - bottom) * t;
        Vec2::new(a.cos() * rr, a.sin() * rr)
    };
    let ground = |v: Vec3| {
        sim::underfall::growth::height(((at.x + v.x) * 100.0) as i32, ((at.z + v.z) * 100.0) as i32)
            as f32
            / 100.0
    };
    worn(&round, height, at, seed, (bands, sides), 1.0, &ground, p)
}

/// **A step of a leaning slab** (`sim::underfall::cover`'s `Prop::Lean`),
/// a box `size` (its length along `x`, its height, its thickness) lying
/// square about its middle, to be turned: the same worn rock as a boulder's
/// -- rounded at its edges, bedded, mossed on top, lichened, damp at the
/// foot, lent the shade's light -- cut as a slab. They were `shapes::rock`'s
/// fallback, which drew them as slate-blue pillows.
pub fn slab(size: Vec3, at: Vec3, seed: u32, p: &Palette) -> Mesh {
    let (hx, hz) = (size.x * 0.5, size.z * 0.5);
    // A squared circle: a superellipse, so the slab has corners worn round
    // rather than a box's edges, and its upper end a little narrower.
    let square = |a: f32, t: f32| {
        let k = 2.0 / 4.5;
        let (c, s) = (a.cos(), a.sin());
        let taper = 1.0 - 0.1 * t;
        Vec2::new(
            hx * taper * c.signum() * c.abs().powf(k),
            hz * s.signum() * s.abs().powf(k),
        )
    };
    let floor = at.y - size.y * 0.5;
    let ground = move |_: Vec3| floor;
    worn(&square, size.y, at, seed, (4, 24), 0.9, &ground, p)
}

/// **The skin of a worn stone**, whatever its plan: `outline(a, t)` the
/// stone's section at `a` round and `t` up it (0 foot, 1 top), grown by
/// `swell` out of the world's height and bearing so that stones in one stack
/// meet in one skin. Indexed, smooth, a dome of cap and a flat dark bed.
#[allow(clippy::too_many_arguments)]
fn worn(
    outline: &dyn Fn(f32, f32) -> Vec2,
    height: f32,
    at: Vec3,
    seed: u32,
    (bands, sides): (usize, usize),
    rise: f32,
    ground: &dyn Fn(Vec3) -> f32,
    p: &Palette,
) -> Mesh {
    let tau = std::f32::consts::TAU;
    let y0 = -height * 0.5;
    let r = outline(0.0, 0.5).length().max(outline(1.57, 0.5).length());
    // Planes cut a round stone; a slab is already flat-sided.
    let cuts: u32 = if rise >= 1.0 { 4 } else { 0 };
    // The skin first, as a grid of points, so a normal can be had off its
    // neighbours.
    let mut grid = [[Vec3::ZERO; 33]; 7];
    for (b, row) in grid.iter_mut().enumerate().take(bands + 1) {
        let t = b as f32 / bands as f32;
        let y = y0 + height * t;
        for (k, slot) in row.iter_mut().enumerate().take(sides) {
            let a = k as f32 / sides as f32 * tau;
            let wy = at.y + y;
            let mut l = swell(seed, a, wy) * rise + (1.0 - rise);
            let o = outline(a, t);
            // The foot spreads where it settles, and cracks go in.
            let above = wy - ground(Vec3::new(o.x * l, y, o.y * l));
            l *= 1.0 + 0.07 * (1.0 - smooth(0.0, 0.4, above));
            l *= 1.0 - 0.07 * crack(seed, a, wy);
            let mut xz = Vec2::new(o.x * l, o.y * l);
            // Cut by a few planes, as a block is that the river has worn
            // but not made round: flat faces with soft corners.
            for i in 0..cuts {
                let h = |j: u32| hash01(seed, i * 8 + j, 0x51);
                let ta = h(0) * tau;
                let n = Vec2::new(ta.cos(), ta.sin());
                let lean = h(1) * 0.9 - 0.2;
                let reach = r * (0.74 + 0.2 * h(2));
                let lim = reach - lean * y;
                let proj = n.dot(xz);
                if proj > lim {
                    xz *= (lim / proj).max(0.6);
                }
            }
            *slot = Vec3::new(xz.x, y, xz.y);
        }
    }
    let mut kit = Kit::new();
    let mut ids = [[0u32; 33]; 8];
    let cap_rise = r * 0.14 * rise.max(0.5);
    for b in 0..=bands {
        for k in 0..sides {
            let (k0, k1) = ((k + sides - 1) % sides, (k + 1) % sides);
            let along = grid[b][k1] - grid[b][k0];
            let up = grid[(b + 1).min(bands)][k] - grid[b.saturating_sub(1)][k];
            let mut n = along.cross(up).normalize_or(Vec3::Y);
            let out = Vec3::new(grid[b][k].x, 0.0, grid[b][k].z);
            if n.dot(out) < 0.0 {
                n = -n;
            }
            // The topmost ring turns over into the cap.
            if b == bands {
                n = (n + Vec3::Y * 0.9).normalize();
            }
            let pos = grid[b][k];
            let a = k as f32 / sides as f32 * tau;
            let wy = at.y + pos.y;
            let up01 = n.y * 0.5 + 0.5;
            let above = wy - ground(pos);
            let wet = (1.0 - smooth(0.0, 0.55, above)).powi(2);
            let spot = smooth(
                0.56,
                0.7,
                noise(
                    seed ^ 0x41,
                    a.cos() * 3.1 + 5.0,
                    a.sin() * 3.1 + wy * 3.0 + 5.0,
                ),
            );
            let mottle = fbm(
                seed ^ 0x43,
                a.cos() * 1.7 + 2.0,
                a.sin() * 1.7 + wy * 1.3 + 2.0,
            );
            let col = look::cover::boulder_stone(
                p,
                mottle,
                up01,
                spot * (1.0 - up01 * 0.6),
                crack(seed, a, wy),
                wet,
            );
            ids[b][k] = kit.vert(pos, n, col, 1.0);
        }
    }
    // The cap: a ring drawn in and a point over it, a shallow dome.
    let mut inner = [0u32; 33];
    for k in 0..sides {
        let q = grid[bands][k];
        let pos = Vec3::new(q.x * 0.55, q.y + cap_rise * 0.8, q.z * 0.55);
        let a = k as f32 / sides as f32 * tau;
        let n = Vec3::new(q.x, 0.0, q.z).normalize_or(Vec3::X) * 0.35 + Vec3::Y;
        let col = look::cover::boulder_stone(p, 0.6, 0.95, 0.0, 0.0, 0.0);
        let col = look::tint::mix(
            col,
            p.moss(),
            0.25 * noise(seed ^ 0x44, a.cos() * 2.0, a.sin() * 2.0),
        );
        inner[k] = kit.vert(pos, n.normalize(), col, 1.0);
    }
    let crown = kit.vert(
        Vec3::new(0.0, y0 + height + cap_rise, 0.0),
        Vec3::Y,
        look::tint::mix(
            look::cover::boulder_stone(p, 0.6, 1.0, 0.0, 0.0, 0.0),
            p.moss(),
            0.3,
        ),
        1.0,
    );
    for k in 0..sides {
        let k1 = (k + 1) % sides;
        for b in 0..bands {
            kit.tri(ids[b][k], ids[b][k1], ids[b + 1][k1]);
            kit.tri(ids[b][k], ids[b + 1][k1], ids[b + 1][k]);
        }
        kit.tri(ids[bands][k], ids[bands][k1], inner[k1]);
        kit.tri(ids[bands][k], inner[k1], inner[k]);
        kit.tri(inner[k], inner[k1], crown);
    }
    // The bed: flat, dark, there should anything look under it.
    let dark = scale3(p.lip_rock(), 0.25);
    let bed_c = kit.vert(Vec3::new(0.0, y0, 0.0), Vec3::NEG_Y, dark, 1.0);
    let mut bed = [0u32; 33];
    for k in 0..sides {
        bed[k] = kit.vert(grid[0][k], Vec3::NEG_Y, dark, 1.0);
    }
    for k in 0..sides {
        kit.tri(bed_c, bed[k], bed[(k + 1) % sides]);
    }
    kit.recolour(0, |_, n, c| {
        let b = p.bounce((n.y * 0.5 + 0.5).clamp(0.0, 1.0));
        [c[0] * b.tint[0], c[1] * b.tint[1], c[2] * b.tint[2], b.gain]
    });
    kit.build()
}

fn scale3(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// One reed stalk in the box `size` (about its middle).
pub fn reed(size: Vec3, seed: u32, p: &Palette) -> Mesh {
    let moss = p.moss();
    let straw = look::tint::mix(moss, [0.62, 0.55, 0.32], 0.55);
    let (w, h) = (size.x.max(size.z) * 0.5, size.y);
    let (y0, y1) = (-h * 0.5, h * 0.5);
    let tau = std::f32::consts::TAU;
    let lean = Vec3::new(
        (hash01(seed, 1, 1) - 0.5) * 0.25 * h,
        0.0,
        (hash01(seed, 2, 1) - 0.5) * 0.25 * h,
    );
    let mut kit = Kit::new();
    // The stalk: four faces, thinning to the head, leaning a little.
    let at = |k: usize, t: f32| {
        let a = k as f32 / 4.0 * tau + 0.6;
        let rr = w * (1.0 - 0.55 * t);
        Vec3::new(a.cos() * rr, y0 + h * t, a.sin() * rr) + lean * t * t
    };
    for k in 0..4 {
        let (a0, a1, b0, b1) = (at(k, 0.0), at(k + 1, 0.0), at(k, 1.0), at(k + 1, 1.0));
        let mid = (a0 + a1 + b0 + b1) * 0.25;
        kit.poly(
            &[a0, a1, b1, b0],
            Vec3::new(mid.x, 0.0, mid.z),
            look::tint::mix(moss, straw, 0.35 + 0.3 * hash01(seed, k as u32, 3)),
        );
    }
    // The head: long blades out of the top third, every way, each leaning
    // out and over and wider at the base than the tip, drawn both sides.
    let head = Vec3::new(0.0, y1 - h * 0.34, 0.0) + lean * 0.7;
    let blades = 5;
    for k in 0..blades {
        let a = (k as f32 + hash01(seed, k as u32, 4)) / blades as f32 * tau;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-a.sin(), 0.0, a.cos()) * (w * 0.8);
        let len = h * (0.28 + 0.12 * hash01(seed, k as u32, 5));
        let tip = head + out * len * 0.7 + Vec3::Y * len * (0.55 + 0.3 * hash01(seed, k as u32, 6));
        let mid = head + out * len * 0.35 + Vec3::Y * len * 0.5 + Vec3::Y * 0.0;
        let green = look::tint::mix(moss, straw, 0.2 + 0.5 * hash01(seed, k as u32, 7));
        let q = [head - side, head + side, mid + side * 0.6, mid - side * 0.6];
        let t = [mid - side * 0.6, mid + side * 0.6, tip];
        for (pts, face) in [(&q[..], out + Vec3::Y), (&t[..], out + Vec3::Y)] {
            kit.poly(pts, face, green);
            kit.poly(pts, -face, green);
        }
    }
    kit.build()
}
