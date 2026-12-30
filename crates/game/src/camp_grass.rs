//! **The camp's grass**: the bowl's own blades and flowers
//! (`crate::bowl_grass`), placed by what the camp's ground is. None in the
//! yard, on the road, the paving or under the tents; short in the camp, longer
//! on the rises and by the stream, and thickest where turf meets bare earth,
//! whose edge in the ground's faces it hides.

use bevy::prelude::*;
use look::bowl::Kind as Ground;
use look::cover::{Kind, Tuft};
use sim::atlas::Atlas;
use sim::harrow::camp;

use crate::bowl_ground::{Lie, patch};
use crate::country::Country;
use crate::shapes::hash01;

/// Metres between sites, close under the eye and further off.
const DENSE_SPACE: f32 = 0.55;
const NEAR_SPACE: f32 = 0.9;
/// Lattice points a side of a tile at which the land's slow questions are
/// asked, and read between.
const ASK: usize = 5;

fn bare(g: Ground) -> bool {
    matches!(g, Ground::Packed | Ground::Road | Ground::RoadRut)
}

/// May a tuft stand at a map point at all? Not in the yard, on the forecourt's
/// paving, under a tent or in what stands in the camp.
fn open(at: Vec2) -> bool {
    let b = sim::arena::yard::ARENA.bounds;
    let m = |v: sim::Fx| v.to_f32_for_render();
    let in_rect =
        |x0: f32, z0: f32, x1: f32, z1: f32| at.x > x0 && at.x < x1 && at.y > z0 && at.y < z1;
    if in_rect(m(b.lo_x), m(b.lo_z), m(b.hi_x), m(b.hi_z)) || in_rect(-75.0, -46.0, -49.0, -25.0) {
        return false;
    }
    let off =
        |x: i32, z: i32, reach: f32| at.distance(Vec2::new(x as f32, z as f32) / 100.0) > reach;
    camp::TENTS
        .iter()
        .all(|t| off(t.x, t.z, t.half.max(t.wide) as f32 / 100.0 + 0.3))
        && camp::THINGS
            .iter()
            .all(|t| off(t.x, t.z, t.half as f32 / 100.0 + 0.2))
}

/// A camp tile's tufts, and for each the colours it takes.
pub(crate) fn place(atlas: &Atlas, t: (i32, i32), dense: bool) -> (Vec<Tuft>, Vec<[[f32; 3]; 3]>) {
    let country = Country::Camp;
    let size = look::cover::TILE;
    let (x0, z0) = (t.0 as f32 * size, t.1 as f32 * size);
    let step = size / (ASK - 1) as f32;
    let h = |x: f32, z: f32| country.height(atlas, x, z);
    let mut lies = [(Lie::default(), 0.0f32); ASK * ASK];
    for (i, l) in lies.iter_mut().enumerate() {
        let (x, z) = (x0 + (i % ASK) as f32 * step, z0 + (i / ASK) as f32 * step);
        let slope = (h(x + 0.5, z) - h(x - 0.5, z)).hypot(h(x, z + 0.5) - h(x, z - 0.5));
        *l = (country.lie(atlas, x, z), slope);
    }
    let asked = |x: f32, z: f32| {
        let (u, v) = (
            ((x - x0) / step).clamp(0.0, (ASK - 1) as f32 - 1e-3),
            ((z - z0) / step).clamp(0.0, (ASK - 1) as f32 - 1e-3),
        );
        let (i, j) = (u as usize, v as usize);
        let at = |i: usize, j: usize| lies[j * ASK + i];
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        let (fu, fv) = (u - i as f32, v - j as f32);
        let slope = (a.1 + (b.1 - a.1) * fu) * (1.0 - fv) + (c.1 + (d.1 - c.1) * fu) * fv;
        (Lie::between(a.0, b.0, c.0, d.0, fu, fv), slope)
    };
    let ground = |x: f32, z: f32| {
        let (l, slope) = asked(x, z);
        country.kind(atlas, x, z, slope, l)
    };
    let mut tufts = Vec::new();
    let mut colours = Vec::new();
    let space = if dense { DENSE_SPACE } else { NEAR_SPACE };
    let n = (size / space) as u32;
    let each = size / n as f32;
    for j in 0..n {
        for i in 0..n {
            let seed = (t.0 as u32)
                .wrapping_mul(73_856_093)
                .wrapping_add((t.1 as u32).wrapping_mul(19_349_663))
                .wrapping_add(j * n + i);
            let r = |salt| hash01(seed, salt, 243);
            let x = x0 + (i as f32 + r(1)) * each;
            let z = z0 + (j as f32 + r(2)) * each;
            let (l, slope) = asked(x, z);
            if l.wet() || !open(Vec2::new(x, z)) {
                continue;
            }
            let kind = country.kind(atlas, x, z, slope, l);
            let turf = matches!(
                kind,
                Ground::Meadow | Ground::Straw | Ground::Clover | Ground::Lush | Ground::Worn
            );
            // Is the other sort of ground within a step?
            let edge = (turf || kind == Ground::Packed)
                && [(0.7, 0.0), (-0.7, 0.0), (0.0, 0.7), (0.0, -0.7)]
                    .into_iter()
                    .any(|(dx, dz)| bare(ground(x + dx, z + dz)) == turf);
            if !turf && !edge {
                continue;
            }
            let rise = h(x, z);
            let thick = crate::land::patches(x, z, 4.5, 245);
            let (grows, tall) = if edge {
                // Thickest along the earth's edge, a few over it.
                if !turf && r(3) > 0.4 {
                    continue;
                }
                // Short in the camp.
                let camp = x > -60.0 && x < -34.0 && z.abs() < 25.0;
                let tall = if camp { 0.08 } else { 0.3 };
                (Kind::Grass, tall + 0.25 * r(4))
            } else if kind == Ground::Worn {
                // Trodden short, and thin.
                if r(3) > 0.3 {
                    continue;
                }
                (Kind::Grass, 0.02 + 0.12 * r(4))
            } else {
                if r(3) > 0.2 + 1.2 * (thick - 0.2) {
                    continue;
                }
                // Thick drifts of flowers on the outer bank reward
                // following the water beneath the saddle.
                let bank = x < -175.0 && l.bank() < 8.0 && thick > 0.55;
                if r(5) < if bank { 0.085 } else { 0.008 } {
                    (Kind::Flower, r(4))
                } else if rise > 0.5 || l.bank() < 8.0 {
                    (Kind::Grass, 0.5 + 0.7 * thick * r(4))
                } else {
                    (Kind::Grass, 0.05 + 0.4 * thick * r(4))
                }
            };
            let (_, mine) = patch(x, z);
            // A tuft on the earth's side is the colour of the turf it grew from.
            let of = if turf { kind } else { Ground::Worn };
            tufts.push(Tuft {
                x,
                z,
                kind: grows,
                size: tall,
                yaw: r(6) * std::f32::consts::TAU,
                lean: 0.25 + 0.4 * r(7),
                tone: r(8),
                damp: 0.3,
                seed,
            });
            colours.push(look::bowl::blade(of, mine, (r(9) * 2.0) as usize));
        }
    }
    (tufts, colours)
}
