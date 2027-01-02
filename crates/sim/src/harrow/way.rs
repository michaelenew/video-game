//! **The lit way to the first hunt** (the owner, 2027-01-02: "the mainline
//! path needs to be blindingly obvious"; three screen-only testers took 5:12,
//! 5:32 and 6:28 to find a herd that lies west, over the saddle). It is the
//! road's own waypoints ([`super::land::road`]) from the seat's nearest point
//! on the road out to the saddle's crest ([`World::harrow_saddle`]), as a
//! short run of points the renderer lights. Nothing is said; it is gone once
//! the seat is over the crest (the herd is the way then), in a lesson and
//! when the hunt is not the one laid. Whole centimetres, no floats, no heap.

use crate::breed::{homes::HARROW_HUNT_GATE, world::FirstHunt};
use crate::{Fx, V3, World};

/// How many lights a way is drawn in, at most.
pub const LIGHTS: usize = 20;
/// Between two lights along the road, in centimetres.
pub const STEP_CM: i64 = 800;
/// The road's waypoints up to the crest, and the crest.
const MAX_POINTS: usize = 12;
/// Nothing is lit this close to the crest: the marker stands there.
const CREST_CLEAR_CM: i64 = 500;

type P = (i64, i64);

fn isqrt(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

fn length(a: P, b: P) -> i64 {
    isqrt((b.0 - a.0).pow(2) + (b.1 - a.1).pow(2))
}

/// The road out to the crest, in map centimetres, and how many points.
fn route() -> ([P; MAX_POINTS], usize) {
    let (gx, gz) = HARROW_HUNT_GATE;
    let crest = (gx as i64 * 100, gz as i64 * 100);
    let mut pts = [crest; MAX_POINTS];
    let mut n = 0;
    for (x, z) in super::land::road() {
        if x as i64 <= crest.0 || n + 1 >= MAX_POINTS {
            break;
        }
        pts[n] = (x as i64, z as i64);
        n += 1;
    }
    pts[n] = crest;
    (pts, n + 1)
}

impl World {
    /// **Where the lights of the way to the hunt stand**, in simulation
    /// coordinates on the ground, nearest the seat first; `None` for the rest.
    /// Empty unless the first hunt is laid at Harrowgate, the seat is alive,
    /// in no lesson and still on the camp's side of the crest.
    pub fn harrow_hunt_way(&self, who: usize) -> [Option<V3>; LIGHTS] {
        let mut out = [None; LIGHTS];
        if !super::is(self.arena)
            || self.bred.first_hunt != FirstHunt::HarrowLaid
            || self.standing_course().is_some()
            || !self.is_present(who)
            || self.players[who].health <= 0
            || self.players[who].pos.x <= self.harrow_saddle().x
        {
            return out;
        }
        let origin = self.map_origin();
        let here = self.players[who].pos.add(origin);
        let me = (
            (here.x.raw() as i64 * 100) >> 16,
            (here.z.raw() as i64 * 100) >> 16,
        );
        let (pts, n) = route();
        // The nearest point on the road, and how far along it that is.
        let (mut best, mut along, mut run) = (i64::MAX, 0, 0);
        for i in 1..n {
            let (a, b) = (pts[i - 1], pts[i]);
            let len = length(a, b);
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            let sq = (dx * dx + dz * dz).max(1);
            let dot = ((me.0 - a.0) * dx + (me.1 - a.1) * dz).clamp(0, sq);
            let q = (a.0 + dx * dot / sq, a.1 + dz * dot / sq);
            let gap = (me.0 - q.0).pow(2) + (me.1 - q.1).pow(2);
            if gap < best {
                best = gap;
                along = run + len * dot / sq;
            }
            run += len;
        }
        let end = run - CREST_CLEAR_CM;
        let mut at = along + STEP_CM;
        let mut seg = 1;
        let mut start = 0;
        for slot in out.iter_mut() {
            if at > end {
                break;
            }
            while seg + 1 < n && start + length(pts[seg - 1], pts[seg]) < at {
                start += length(pts[seg - 1], pts[seg]);
                seg += 1;
            }
            let (a, b) = (pts[seg - 1], pts[seg]);
            let len = length(a, b).max(1);
            let t = (at - start).clamp(0, len);
            let p = (a.0 + (b.0 - a.0) * t / len, a.1 + (b.1 - a.1) * t / len);
            let flat = V3::new(
                Fx::ratio(p.0 as i32, 100),
                Fx::from_int(40),
                Fx::ratio(p.1 as i32, 100),
            )
            .sub(origin);
            *slot = Some(V3::new(flat.x, self.terrain().ground_under(flat), flat.z));
            at += STEP_CM;
        }
        out
    }
}
