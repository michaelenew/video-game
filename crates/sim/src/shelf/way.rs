//! **The worn way**: trodden earth from the climb-out to the two places a
//! climb begins -- the foot of the peg's flight, and on past it to the foot of
//! the mountain's stair. What made it: whatever goes up and down those stones.
//!
//! The lid is one plate of rock and no land lies on it, so the way is solid:
//! flat patches a few centimetres proud, each three pieces of earth laid across
//! each other at their own angles, so no edge runs long or straight, with bare rock between the patches. A body
//! walks over them without a step. Where it passes through the tussock mat the
//! hummocks are gone ([`leaves`]). By the long bare leg to the mountain lie
//! the things to pass: stones fallen from the stair, and broken rock.

use super::{Part, kit::*};
use crate::arena::{Material, Solid};

/// From twelve metres west of the climb-out (east of x -36 is the
/// Underfall's, and nothing of ours lies there) to where the way forks, at
/// the mouth of the gap in the ridge.
pub const FIRST_LEG: [(i32, i32); 3] = [(-3820, 57220), (-4900, 57150), (-6200, 57350)];
/// The branch to the peg's flight, between the ridge and the mat.
pub const TO_PEG: [(i32, i32); 5] = [
    (-6200, 57350),
    (-7300, 58500),
    (-8900, 59700),
    (-9600, 60950),
    (-10100, 61200),
];
/// The branch straight on to the mountain's stair, through the gap in the
/// ridge: the same line the stair is seen along from the climb-out
/// (`super::tumble`).
pub const TO_MOUNTAIN: [(i32, i32); 8] = [
    (-6200, 57350),
    (-9500, 57150),
    (-13600, 57400),
    (-18500, 57900),
    (-23500, 57850),
    (-29000, 58400),
    (-32200, 58800),
    (-33250, 59050),
];

/// From one patch to the next along the way, and how far a patch wanders off
/// the line.
pub const PITCH: i32 = 390;
pub const WANDER: i32 = 45;
/// A piece of dark earth: half its length and width (least and most).
pub const HALF: (i32, i32) = (80, 165);
pub const WIDE: (i32, i32) = (48, 98);
/// How far the three pieces of a patch stand proud of the lid: unequal, so
/// their tops never fight.
pub const PROUD: [i32; 3] = [8, 7, 6];
/// What the way clears of the mat: this far either side of its line, past a
/// lump's own radius.
pub const CLEAR: i32 = 150;

/// **What lies by the long leg**: each a middle on the lid, its top over it,
/// half its length and width, its turn; a `Stone` is a tread fallen from the
/// stair, a `Rock` (round, `half` its radius) is broken rock.
pub const STRAYS: [(i32, i32, i32, i32, i32, i32, Material); 17] = [
    // A tread lying on its own.
    (-14900, 58200, 55, 260, 150, 90, Material::Stone),
    (-15500, 57980, 110, 110, 0, 0, Material::Rock),
    // A split boulder, its halves apart.
    (-18900, 58700, 240, 190, 0, 0, Material::Rock),
    (-19420, 58810, 170, 150, 0, 0, Material::Rock),
    (-19150, 59210, 70, 70, 0, 0, Material::Rock),
    // Two treads, one come down on a rock.
    (-23300, 57250, 120, 150, 0, 0, Material::Rock),
    (-23820, 57170, 60, 250, 140, 30, Material::Stone),
    (-23180, 56770, 45, 180, 120, 170, Material::Stone),
    // A knot of broken rock.
    (-26100, 58900, 180, 170, 0, 0, Material::Rock),
    (-26500, 59250, 90, 100, 0, 0, Material::Rock),
    (-25750, 59300, 60, 80, 0, 0, Material::Rock),
    // Treads thick on the ground as the foot comes near.
    (-29300, 57600, 80, 280, 160, 205, Material::Stone),
    (-29900, 57400, 50, 190, 130, 60, Material::Stone),
    (-31200, 59400, 130, 160, 0, 0, Material::Rock),
    (-31750, 59250, 70, 260, 150, 140, Material::Stone),
    (-32100, 57700, 55, 210, 140, 310, Material::Stone),
    (-32600, 59350, 100, 120, 0, 0, Material::Rock),
];

/// The three legs.
pub fn legs() -> [&'static [(i32, i32)]; 3] {
    [&FIRST_LEG, &TO_PEG, &TO_MOUNTAIN]
}

/// **Does the way leave this solid standing**: nothing of it comes within
/// [`CLEAR`] of the line.
pub fn leaves(s: &Solid) -> bool {
    let cm_of = |v: crate::fixed::Fx| ((v.raw() as i64 * 100) >> 16) as i32;
    let (x0, x1) = (cm_of(s.min.x), cm_of(s.max.x));
    let (z0, z1) = (cm_of(s.min.z), cm_of(s.max.z));
    let mid = ((x0 + x1) / 2, (z0 + z1) / 2);
    let r = (x1 - x0).max(z1 - z0) / 2;
    legs()
        .iter()
        .all(|leg| leg.windows(2).all(|w| edge(w, mid.0, mid.1) > r + CLEAR))
}

fn span(range: (i32, i32), n: i32) -> i32 {
    range.0 + (range.1 - range.0) * n / 1000
}

/// The patches of one leg.
fn patches(solids: &mut Vec<Solid>, seed: u32, line: &[(i32, i32)]) {
    let total = length(line);
    let mut s = PITCH / 3;
    let mut k = 0;
    while s < total {
        let Some((p, turn)) = along(line, s) else {
            break;
        };
        let off = jit(seed, k, 1, WANDER);
        let mid = polar(p, turn + 250, off);
        for (i, proud) in PROUD.into_iter().enumerate() {
            let i = i as i32;
            // The later pieces are smaller, set off along and across and
            // turned further from the way.
            let at = polar(mid, turn, jit(seed, k, 2 + 10 * i, 65 * i));
            let at = polar(at, turn + 250, jit(seed, k, 3 + 10 * i, 30 * i));
            let half = span(HALF, noise(seed, k, 4 + 10 * i)) * (10 - 2 * i) / 10;
            let wide = span(WIDE, noise(seed, k, 5 + 10 * i)) * (10 - i) / 10;
            solids.push(slab(
                at.0,
                at.1,
                TOP - SINK,
                TOP + proud,
                half,
                wide,
                turn + jit(seed, k, 6 + 10 * i, 40 + 80 * i),
                Material::Peat,
            ));
        }
        s += PITCH + jit(seed, k, 40, 60);
        k += 1;
    }
}

/// The way and what lies by it.
pub fn part() -> Part {
    let mut solids = Vec::new();
    for (k, leg) in legs().iter().enumerate() {
        patches(&mut solids, 0xe1 + k as u32, leg);
    }
    for &(x, z, top, half, wide, turn, material) in &STRAYS {
        solids.push(if material == Material::Stone {
            slab(x, z, TOP - SINK, TOP + top, half, wide, turn, material)
        } else {
            lump(x, z, top, half, material)
        });
    }
    Part {
        solids,
        drifts: Vec::new(),
    }
}
