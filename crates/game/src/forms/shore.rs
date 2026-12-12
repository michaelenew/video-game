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
use crate::shapes::hash01;

fn lump(seed: u32, k: u32, y: f32) -> f32 {
    // A lump at each of eighteen bearings and each half metre of height,
    // smoothed across the gap between the two heights.
    let (y0, t) = ((y * 2.0).floor(), (y * 2.0).fract());
    let at = |j: f32| hash01(seed, k, (j as i32 + 4096) as u32);
    let (a, b) = (at(y0), at(y0 + 1.0));
    a + (b - a) * t * t * (3.0 - 2.0 * t)
}

/// One layer of a boulder, in its own coordinates (about its middle), at
/// `world_y` of its middle. `radii` are across its foot and its top.
pub fn boulder(radii: (f32, f32), height: f32, world_y: f32, seed: u32, p: &Palette) -> Mesh {
    let (bottom, top) = radii;
    let r = bottom.max(top);
    let sides = ((r * 6.0) as usize).clamp(12, 20);
    let bands = 2usize;
    let stone = p.lip_rock();
    let moss = p.moss();
    let tau = std::f32::consts::TAU;
    let y0 = -height * 0.5;
    let ring = |b: usize, k: usize| -> Vec3 {
        let t = b as f32 / bands as f32;
        let y = y0 + height * t;
        let rr = bottom + (top - bottom) * t;
        // Up to a fifth out either way, more on the middle of the layer.
        let l = 0.8 + 0.4 * lump(seed, (k % sides) as u32, world_y + y);
        let a = k as f32 / sides as f32 * tau;
        Vec3::new(a.cos() * rr * l, y, a.sin() * rr * l)
    };
    let mut kit = Kit::new();
    for b in 0..bands {
        for k in 0..sides {
            let (a0, a1) = (ring(b, k), ring(b, k + 1));
            let (b0, b1) = (ring(b + 1, k), ring(b + 1, k + 1));
            let mid = (a0 + a1 + b0 + b1) * 0.25;
            let shade = hash01(seed ^ 0x9e, k as u32, b as u32);
            let m = 0.86 + 0.28 * shade;
            let c = [stone[0] * m, stone[1] * m, stone[2] * m];
            // A little moss up the shoulder of the topmost band.
            let c = if b + 1 == bands {
                look::tint::mix(c, moss, 0.25)
            } else {
                c
            };
            kit.poly(&[a0, a1, b1, b0], Vec3::new(mid.x, 0.0, mid.z), c);
        }
    }
    let cap: Vec<Vec3> = (0..sides).map(|k| ring(bands, k)).collect();
    kit.poly(&cap, Vec3::Y, look::tint::mix(stone, moss, 0.55));
    kit.build()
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
