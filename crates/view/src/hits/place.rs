//! **Where a blow met a body, and which way it went**: what the struck body's
//! reaction starts from (`game::hitfx`), and the numbers may.
//!
//! Read off the snapshot: the striker's chest, or where the thrown thing left
//! from, a line from there to the middle of the creature, and the first part
//! of it the line meets. Drawing only; nothing is decided by it.

use crate::bars::{self, BRED_AT};
use crate::hits::By;
use sim::World;
use sim::beast::MAX_PARTS;
use sim::breed::world::{self, PartBox};

/// A blow's meeting with a body, in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: [f32; 3],
    /// The way the blow went, a unit vector, level.
    pub dir: [f32; 3],
    /// Half the body's size: half its height, or a third of its length if
    /// that is more, metres.
    pub size: f32,
}

const BLANK: PartBox = PartBox {
    centre: sim::V3::ZERO,
    axes: [sim::V3::ZERO; 3],
    half: sim::V3::ZERO,
    name: "",
};

/// How far behind the striker the line to the body is begun, metres.
const BACK: f32 = 6.0;
/// How high a fighter's blow leaves the ground from, metres.
const CHEST: f32 = 1.2;

type V = [f32; 3];

fn v3(v: sim::V3) -> V {
    [
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    ]
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: V) -> Option<V> {
    let l = dot(a, a).sqrt();
    (l > 1e-4).then(|| [a[0] / l, a[1] / l, a[2] / l])
}

/// How far along `from + way * t` the box of these axes is entered.
fn enters(from: V, way: V, b: &PartBox) -> Option<f32> {
    let off = sub(from, v3(b.centre));
    let half = v3(b.half);
    let (mut near, mut far) = (0.0f32, f32::MAX);
    for k in 0..3 {
        let axis = unit(v3(b.axes[k]))?;
        let (o, d) = (dot(off, axis), dot(way, axis));
        if d.abs() < 1e-5 {
            if o.abs() > half[k] {
                return None;
            }
            continue;
        }
        let (a, c) = ((-half[k] - o) / d, (half[k] - o) / d);
        near = near.max(a.min(c));
        far = far.min(a.max(c));
    }
    (near <= far).then_some(near)
}

/// **Where the last blow on the creature in `slot` (`bars`' slots) met it.**
/// `by` is who struck it (`hits::Hits::struck`); with nobody, its top. `None`
/// if there is no such creature to be seen.
pub fn place(w: &World, slot: usize, by: Option<By>) -> Option<Place> {
    let creature = bars::collect(w, w, 1.0).get(slot).copied().flatten();
    // A killed one has no bar: its parts still say where it lies.
    let mut parts = [BLANK; MAX_PARTS];
    let n = slot
        .checked_sub(BRED_AT)
        .and_then(|i| w.bred.live.get(i))
        .map_or(0, |l| {
            world::boxes(l, w.frame as i32, w.map_origin(), &mut parts)
        });
    let (mut lo, mut hi) = match creature {
        Some(c) => (c.lo, c.hi),
        None if n > 0 => ([f32::MAX; 3], [f32::MIN; 3]),
        None => return None,
    };
    if creature.is_none() {
        for b in &parts[..n] {
            let c = v3(b.centre);
            for k in 0..3 {
                lo[k] = lo[k].min(c[k]);
                hi[k] = hi[k].max(c[k]);
            }
        }
    }
    let middle = [0, 1, 2].map(|k| (lo[k] + hi[k]) * 0.5);
    let size = ((hi[1] - lo[1]) * 0.5).max((hi[0] - lo[0]).max(hi[2] - lo[2]) * 0.33);
    let Some(by) = by else {
        return Some(Place {
            at: [middle[0], hi[1], middle[2]],
            dir: [0.0, 1.0, 0.0],
            size,
        });
    };
    let striker = w.players.get(by.seat as usize)?;
    let chest = {
        let p = v3(striker.pos);
        [p[0], p[1] + CHEST, p[2]]
    };
    let thrown = by
        .effect
        .and_then(|i| w.effects.get(i as usize).copied().flatten());
    let from = thrown.map_or(chest, |e| {
        let p = v3(e.pos);
        [p[0], p[1].max(chest[1] - 0.4), p[2]]
    });
    let level = |a: V| unit([a[0], 0.0, a[2]]);
    let dir = level(sub(middle, from))
        .or_else(|| level(sub(middle, chest)))
        .unwrap_or([1.0, 0.0, 0.0]);
    let way = unit(sub(middle, from)).unwrap_or(dir);
    // The line is begun well behind the striker: one standing within a part's
    // box still meets its near face, and not the middle of himself.
    let from = [0, 1, 2].map(|k| from[k] - way[k] * BACK);
    let met = parts[..n]
        .iter()
        .filter_map(|b| enters(from, way, b))
        .min_by(f32::total_cmp);
    let t = met.unwrap_or_else(|| {
        // No parts to ask: the box round it.
        let mut near = 0.0f32;
        for k in 0..3 {
            if way[k].abs() > 1e-5 {
                let a = (lo[k] - from[k]) / way[k];
                let c = (hi[k] - from[k]) / way[k];
                near = near.max(a.min(c));
            }
        }
        near
    });
    Some(Place {
        at: [0, 1, 2].map(|k| from[k] + way[k] * t),
        dir,
        size,
    })
}
