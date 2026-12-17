//! **Fallen rock: the heaps and talus of the Underfall**
//! (`sim::underfall::spray::which_heap`, `sim::underfall::debris::heap`): the
//! slides of broken rock a climber goes up, drawn as a heap of stones rather
//! than the pillar their box is.
//!
//! **Natural shapes, no boxes, no straight lines**: several irregular
//! boulders, wider and bigger at the foot, and smaller stones up the pile,
//! each a lump (`growth::shapes::lump`) with a flat bed. The variation is the
//! box's own seed, mixed with which heap it is (`heap_seed`), so no two heaps
//! are the same. The visible top stays at the box's top (within a few
//! centimetres), since that is what a body stands on.
//!
//! Every lump is kept inside the box: `lump` places each vertex up to 1.2 of
//! its radii out, so the radii are cut by that before it is called.

use bevy::prelude::*;
use look::Palette;
use sim::arena::Solid;
use sim::underfall::{debris, spray};

use super::Kit;
use super::growth::lift;
use super::growth::shapes::lump;
use crate::shapes::hash01;

/// The most a lump's vertices reach past its radii (`shapes::lump`'s jitter).
const JIT: f32 = 1.2;

/// Which heap a box is part of, as a seed: the index into the spray's specs
/// or the debris flight's `column * 4 + level`, mixed so that neighbouring
/// heaps are unlike. `None` for every other box.
pub fn heap_seed(s: &Solid) -> Option<u32> {
    if let Some(i) = spray::which_heap(s) {
        return Some(mix(1, i as u32));
    }
    debris::heap(s).map(|i| mix(2, i as u32))
}

fn mix(kind: u32, i: u32) -> u32 {
    let mut h = kind.wrapping_mul(0x9E37_79B1) ^ (i + 1).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h.wrapping_mul(0x2C1B_3C6D)
}

/// **A heap of broken rock**, in the box's own coordinates about its middle.
///
/// A solid mound: a core of big stones filling the lower box, and above it
/// layers of rounder stones on a cone that narrows up the box -- wide and big
/// at the foot, small at the top -- each layer's stones on a ring so they
/// overlap and touch, with no gaps to see through. The last layer's stones
/// rest with their tops at the box's top, which is what a body stands on.
pub fn rubble(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    let half = size * 0.5;
    let from = kit.len();
    let floor = -half.y;
    let top = half.y;
    let rmax = half.x.min(half.z).max(0.02);
    let paint_at = |wet_h: f32, floor: f32| {
        move |pos: Vec3, up: f32, kk: f32| {
            let wet = (1.0 - (pos.y - floor) / (wet_h + 0.05)).clamp(0.0, 1.0);
            look::fallen::rubble(p, kk, up, wet, 0.25 * (1.0 - up))
        }
    };
    // The core: one big stone on the floor, its top below the box's own.
    let core_y = (half.y * 0.5).min(rmax * 1.3).max(0.02);
    let core = Vec3::new(rmax * 0.9, core_y, rmax * 0.9);
    let paint = paint_at(core_y * 2.0, floor);
    lump(
        kit,
        Vec3::new(0.0, floor + core_y, 0.0),
        core / JIT,
        seed ^ 0x3c6e_f372,
        (2, 6),
        Vec3::ZERO,
        0.0,
        0.4,
        &paint,
    );
    // Layers up the cone.
    let base_r = rmax * 0.42;
    let top_r = rmax * 0.2;
    let layers = ((size.y / (base_r * 1.2)).ceil() as usize).clamp(2, 24);
    for l in 0..layers {
        let f = l as f32 / (layers - 1) as f32;
        let r_layer = (base_r + (top_r - base_r) * f) * (0.9 + 0.2 * hash01(seed, l as u32, 1));
        let r_layer = r_layer.max(0.02);
        // The ring the stones stand on: out at the foot, in toward the top.
        let ring = ((rmax - r_layer * 0.8) * (1.0 - 0.45 * f)).max(0.0);
        let m = ((std::f32::consts::TAU * ring / (r_layer * 1.7)).round() as usize).clamp(3, 8);
        let turn = hash01(seed, l as u32, 2) * std::f32::consts::TAU;
        for j in 0..m {
            let key = (l * 16 + j) as u32;
            let k = |q: u32| hash01(seed, key, 10 + q);
            let rx = (r_layer * (0.9 + 0.2 * k(0))).max(0.02);
            let ry = (rx * (0.85 + 0.15 * k(1))).max(0.01);
            let rz = (rx * (0.9 + 0.2 * k(2))).max(0.02);
            let a = turn + (j as f32 / m as f32) * std::f32::consts::TAU + (k(3) - 0.5) * 0.3;
            let reach_x = (half.x - rx).max(0.0);
            let reach_z = (half.z - rz).max(0.0);
            let cx = (a.cos() * ring).clamp(-reach_x, reach_x);
            let cz = (a.sin() * ring).clamp(-reach_z, reach_z);
            // Up the cone; the top layer sits on the box's top.
            let low = floor + ry * 0.5;
            let high = top - ry;
            let cy = if l + 1 == layers {
                high
            } else {
                let y = floor + size.y * f;
                y.clamp(low.min(high), low.max(high).max(low))
            };
            let c = Vec3::new(cx, cy, cz);
            let stone_seed = seed ^ ((key + 1) * 211);
            let r = Vec3::new(rx, ry, rz) / JIT;
            let paint = paint_at(ry * 1.5, floor);
            lump(kit, c, r, stone_seed, (2, 6), Vec3::ZERO, 0.0, 0.4, &paint);
        }
    }
    lift(kit, from, p);
}
