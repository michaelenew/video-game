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
/// A heap's box is a column from the floor to its top (a spray tread can be
/// thirty metres tall), so the pile is laid up the whole of it, in layers: in
/// each two or three boulders, sized by the box's footprint and not its height,
/// wider and bigger at the foot and smaller up the pile, jittered so no two
/// layers line up. The last layer's stones rest with their tops at the box's
/// top, which is what a body stands on.
pub fn rubble(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    let half = size * 0.5;
    let from = kit.len();
    let floor = -half.y;
    let top = half.y;
    let (hx, hz) = (half.x.max(0.01), half.z.max(0.01));
    // A boulder is a share of the footprint, and a layer is about a boulder
    // tall, so the pile closes up rather than standing stones apart.
    let base = (hx.min(hz) * 0.8).max(0.02);
    let layer = base * 0.9;
    let layers = ((size.y / layer).ceil() as usize).clamp(2, 40);
    for l in 0..layers {
        let f = l as f32 / (layers - 1) as f32;
        // Bigger at the foot: the widest stones sit on the floor.
        let grow = (1.0 - 0.5 * f).max(0.4);
        let m = if grow > 0.6 { 3 } else { 2 };
        for j in 0..m {
            let key = (l * 4 + j) as u32;
            let k = |q: u32| hash01(seed, key, 10 + q);
            let r0 = base * grow * (0.75 + 0.35 * k(0));
            let rx = (hx * 0.95).min(r0 * (0.9 + 0.3 * k(1))).max(0.02);
            let rz = (hz * 0.95).min(r0 * (0.9 + 0.3 * k(2))).max(0.02);
            let ry = (rx.min(rz) * (0.75 + 0.3 * k(3)))
                .min(size.y * 0.5)
                .max(0.01);
            // Across the footprint, the layer's stones spread out, each in its
            // own slot and a little off it.
            let slot = (j as f32 + 0.5) / m as f32 * 2.0 - 1.0;
            let reach_x = (hx - rx).max(0.0);
            let reach_z = (hz - rz).max(0.0);
            let cx = (slot * reach_x + (k(4) - 0.5) * 0.4 * reach_x).clamp(-reach_x, reach_x);
            let cz = ((2.0 * k(5) - 1.0) * reach_z).clamp(-reach_z, reach_z);
            // Up the pile: its foot at this layer's share of the climb.
            let low = floor + ry;
            let high = top - ry;
            let cy = if l + 1 == layers {
                high
            } else {
                (low + (high - low) * f + (k(6) - 0.5) * layer * 0.4).clamp(low, high)
            };
            let c = Vec3::new(cx, cy, cz);
            let stone_seed = seed ^ ((key + 1) * 211);
            let r = Vec3::new(rx, ry, rz) / JIT;
            let wet = move |pos: Vec3| (1.0 - (pos.y - floor) / (ry * 1.5 + 0.05)).clamp(0.0, 1.0);
            let fresh_k = k(7);
            let paint = move |pos: Vec3, up: f32, kk: f32| {
                look::fallen::rubble(p, kk, up, wet(pos), fresh_k * (1.0 - up))
            };
            lump(kit, c, r, stone_seed, (3, 8), Vec3::ZERO, 0.0, 0.4, &paint);
        }
    }
    lift(kit, from, p);
}
