//! **A4 Hawser**: the road is a thing, and it carries one sign. A pale cord of
//! braided stone, 2 m thick, laid across the plate toward the mountain in a
//! long slow S, a taut line (Air). Its back is a running line 1.5 to 2.5 m
//! up with gaps of 2 to 4 m where it sags, and a stretch that sways (a row of
//! drifts). Falling is a short drop onto the open lid, which a walker can
//! cross at no cost, slower and less seen. Every 40 m a heap of shed plates
//! to stand on; at the end a cut: the cord stops flat, clean, a blade's
//! width, unexplained. That cut is the one sign of intent up here.
//!
//! One centreline of 14 points as data; a lump every `PITCH`, its height from
//! a smooth wave, left out where the cord sags.

use super::{Part, kit::*};
use crate::arena::Material;

/// The centreline, metres, from near the Bobbers to the mountain's foot.
pub const LINE: &[(i32, i32)] = &[
    (-152, 582),
    (-166, 586),
    (-182, 590),
    (-199, 588),
    (-214, 582),
    (-228, 576),
    (-243, 572),
    (-258, 574),
    (-272, 580),
    (-286, 584),
    (-300, 581),
    (-314, 572),
    (-324, 565),
    (-330, 562),
];
/// Lump pitch, radius (+- jitter), and the back's height range over the lid.
pub const PITCH: i32 = 150;
pub const RADIUS: i32 = 112;
pub const RADIUS_JIT: i32 = 12;
pub const LOW: i32 = 150;
pub const HIGH: i32 = 250;
/// The wave's knots are this far apart.
pub const KNOT: i32 = 700;
/// Where it sags (metres along, from and to): a gap of 2 to 4 m.
pub const GAPS: [(i32, i32); 5] = [(28, 31), (58, 62), (92, 95), (128, 131), (166, 169)];
/// The swaying stretch: where it starts (m), how many slabs, their half length
/// and half width, how far they sway sideways, the frames each way (5 s a
/// period) and the lag between neighbours.
pub const SWAY_AT: i32 = 100;
pub const SWAY_N: i32 = 5;
pub const SWAY_HALF: i32 = 200;
pub const SWAY_WIDE: i32 = 80;
pub const SWAY_TOP: i32 = 200;
pub const SWAY_BY: i32 = 80;
pub const SWAY_GO: u16 = 150;
pub const SWAY_LAG: u16 = 30;
/// How much of the cord is left out each side of the swaying stretch.
pub const SWAY_ROOM: i32 = 300;
/// A heap of shed plates every this many metres, beside the cord.
pub const HEAP_EVERY: i32 = 40;
pub const HEAP_OFF: i32 = 330;

/// The cord, its heaps and the cut.
pub fn part() -> Part {
    let line = metres(LINE);
    let total = length(&line);
    let mut part = Part::default();
    let sway = (SWAY_AT * 100, SWAY_AT * 100 + SWAY_N * 2 * SWAY_HALF);
    let mut s = 0;
    while s < total - PITCH {
        let in_gap = GAPS.iter().any(|g| s >= g.0 * 100 && s < g.1 * 100);
        let swaying = s >= sway.0 - SWAY_ROOM && s < sway.1 + SWAY_ROOM;
        if let Some((at, _)) = along(&line, s) {
            if !in_gap && !swaying {
                let h = LOW + (HIGH - LOW) * wave(0xa4, s, KNOT) / 1000;
                let r = RADIUS + jit(0xa5, s, 1, RADIUS_JIT);
                part.solids.push(lump(at.0, at.1, h, r, Material::Stone));
            }
        }
        s += PITCH;
    }
    for k in 0..SWAY_N {
        let mid = sway.0 + (2 * k + 1) * SWAY_HALF;
        if let Some((at, turn)) = along(&line, mid) {
            let slab = slab(
                at.0,
                at.1,
                TOP - 150,
                TOP + SWAY_TOP,
                SWAY_HALF,
                SWAY_WIDE,
                turn,
                Material::Stone,
            );
            part.drifts.push(drift(
                slab,
                (0, 0, SWAY_BY),
                0,
                SWAY_GO,
                0,
                SWAY_GO,
                SWAY_LAG * k as u16,
            ));
        }
    }
    // The heaps of shed plates.
    let mut m = HEAP_EVERY;
    while m * 100 < total - 600 {
        let at_s = m * 100;
        if GAPS.iter().all(|g| (at_s - g.0 * 100).abs() > 400)
            && !(sway.0 - 500..sway.1 + 500).contains(&at_s)
        {
            if let Some((at, turn)) = along(&line, at_s) {
                let side = dir(turn + 250);
                for j in 0..3 {
                    let off = HEAP_OFF + j * 70;
                    let x = at.0 + side.0 * off / 1000 + jit(0xa6, m, j, 60);
                    let z = at.1 + side.1 * off / 1000 + jit(0xa7, m, j + 9, 60);
                    let top = 55 + 25 * j + noise(0xa8, m, j) / 40;
                    part.solids.push(slab(
                        x,
                        z,
                        TOP - SINK,
                        TOP + top,
                        90 + 20 * j,
                        70 + 10 * j,
                        turn + jit(0xa9, m, j, 140),
                        Material::Stone,
                    ));
                }
            }
        }
        m += HEAP_EVERY;
    }
    // The cut: the cord ends flat, a blade's width across it.
    if let Some((at, turn)) = along(&line, total - 20) {
        part.solids.push(slab(
            at.0,
            at.1,
            TOP - SINK,
            TOP + LOW + (HIGH - LOW) / 2,
            60,
            RADIUS - 8,
            turn,
            Material::Stone,
        ));
    }
    part
}
