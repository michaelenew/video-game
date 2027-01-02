//! **The lake's beast** ([`super::homes::BEAST`], the owner 2027-01-02:
//! "swimming should be a nerve wracking moment, so perhaps there is something
//! big and nasty in the water that starts coming for you if you enter the
//! water, so ... it becomes a calculated choice where you have to judge the
//! distance to the water thing vs your swim speed"; later: "The water beast
//! wanders around the deep waterways and is faster than you, tracking you any
//! time you are in deep water").
//!
//! It is one of the table's own animals, the spined charger of the lake's knot (kind 15),
//! given rules of its own and nothing else -- no record, no byte of the
//! pool: the same [`Live`](super::world::Live) any kind has.
//!
//! - **It wanders the deep water on a loop** ([`LOOP`], map metres: a closed
//!   path through the connected deep water of the lake south of z 390 and the
//!   fall's pool). Where it is asleep or newly woken is [`on_loop_at`], a
//!   function of the frame alone (as a drift's box is); awake, it keeps to the
//!   loop by asking where the nearest point of it is ([`cruise`]), so it costs
//!   the snapshot nothing and, sent off it, **swims back** to the loop and
//!   goes on. It is awake whenever a fighter is on the lake ([`lake_has`]).
//! - **It is seen**: its back is out of the water
//!   ([`super::actor::Actor::beast`]), and the loop keeps it within sight of
//!   the apron and the bridges.
//! - **It goes for a swimmer anywhere, and for nobody on land** ([`sees`]):
//!   the only subjects it is given are fighters who are swimming -- over
//!   their heads in water, feet at its surface -- at any distance. A fighter in
//!   the shallows, on stone or on land is not there to be sensed, and it
//!   forgets where one was after `BreedMemory`, as any animal that senses does.
//! - **It is faster than a swimmer** (`BeastPace`, over one: 4.2 against
//!   3.85 m/s), and it keeps to deep water at all times
//!   ([`super::actor::Actor::beast`] stops it as a body of the water is
//!   stopped, at a swimmer's own depth), so a bank is the end of it.
//!
//! Damage is never denied: what it takes and deals back is the kind's own kit
//! (a bite, a stomp, a rush that floors), through the same `apply_hit`.
//!
//! Enforced by `tests/underfall_beast.rs`.

use super::actor::Actor;
use super::brain::{Brain, Choice};
use super::place::Place;
use super::senses::Subject;
use crate::fixed::Fx;
use crate::math::V3;

/// **The loop**, map metres (x, z), clockwise from the west of the fall's
/// pool: every point of it, and a body's width either side, is water over a
/// swimmer's head (`tests/underfall_beast.rs`).
pub const LOOP: [(i32, i32); 28] = [
    (-62, 598),
    (-54, 578),
    (-40, 563),
    (-18, 562),
    (-11, 568),
    (-18, 577),
    (-34, 582),
    (-48, 590),
    (-52, 606),
    (-20, 613),
    (20, 613),
    (54, 606),
    (74, 586),
    (78, 550),
    (84, 500),
    (90, 460),
    (105, 442),
    (125, 455),
    (130, 500),
    (128, 545),
    (118, 590),
    (104, 625),
    (70, 648),
    (30, 652),
    (-10, 645),
    (-55, 624),
    (-115, 655),
    (-76, 622),
];

/// Is this fighter swimming: over its head in water, feet in the surface?
/// What [`crate::water::afloat`] says of a player, asked of a subject.
fn swimming(place: &dyn Place, at: V3) -> bool {
    place.water_column(at).is_some_and(|(surface, bed)| {
        surface.sub(bed).raw() >= crate::tuning::water_swim_from().raw()
            && at.y.raw() <= surface.raw()
    })
}

/// **Keep what the beast may go for**: the fighters swimming anywhere, nobody
/// else -- no fighter on land or in the shallows, no carcass. Compacts
/// `subjects` in place and returns how many are left.
pub fn sees(subjects: &mut [Subject], place: &dyn Place) -> usize {
    let mut kept = 0;
    for i in 0..subjects.len() {
        let s = subjects[i];
        if s.fallen || !swimming(place, s.at) {
            continue;
        }
        subjects[kept] = s;
        kept += 1;
    }
    kept
}

/// Centimetres of a world position on the map (x, z).
fn map_cm(at: V3, map_origin: V3) -> (i64, i64) {
    let cm = |v: Fx| v.raw() as i64 * 100 / 65536;
    (cm(at.x.add(map_origin.x)), cm(at.z.add(map_origin.z)))
}

/// A map point in centimetres as a world position on the flat.
pub fn world_of(p: (i64, i64), y: Fx, map_origin: V3) -> V3 {
    let fx = |c: i64| Fx::from_raw((c * 65536 / 100) as i32);
    V3::new(fx(p.0).sub(map_origin.x), y, fx(p.1).sub(map_origin.z))
}

/// The floor of the square root, by bisection: the loop's own lengths are
/// worked out once, at compile time, not in every frame's questions.
const fn isqrt(n: i64) -> i64 {
    let (mut lo, mut hi) = (0i64, 1i64 << 31);
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        if mid * mid <= n {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

const fn corner(i: usize) -> (i64, i64) {
    let (x, z) = LOOP[i % LOOP.len()];
    (x as i64 * 100, z as i64 * 100)
}

/// Each leg's length, centimetres (the flat distance of its ends), and the loop's.
const LEGS: [i64; LOOP.len()] = {
    let mut out = [0; LOOP.len()];
    let mut i = 0;
    while i < LOOP.len() {
        let (a, b) = (corner(i), corner(i + 1));
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        out[i] = isqrt(dx * dx + dz * dz);
        i += 1;
    }
    out
};

/// How long the loop is, centimetres.
pub const fn loop_cm() -> i64 {
    let (mut sum, mut i) = (0, 0);
    while i < LEGS.len() {
        sum += LEGS[i];
        i += 1;
    }
    sum
}

/// **The point `s` centimetres along the loop** (wrapped), map centimetres.
pub fn point_at(s: i64) -> (i64, i64) {
    let mut left = s.rem_euclid(loop_cm().max(1));
    for (i, leg) in LEGS.iter().enumerate().take(LOOP.len()) {
        let (a, b) = (corner(i), corner(i + 1));
        let len = (*leg).max(1);
        if left <= len {
            return (
                a.0 + (b.0 - a.0) * left / len,
                a.1 + (b.1 - a.1) * left / len,
            );
        }
        left -= len;
    }
    corner(0)
}

/// **Where the loop's own beast is at frame `now`**, map centimetres: a
/// function of the frame alone, at `BeastCruise` metres a second. Where it
/// lies when woken, and what a sleeper is drawn at.
pub fn on_loop_at(now: i32) -> (i64, i64) {
    let per_frame =
        crate::tuning::beast_cruise().raw() as i64 * 100 / 65536 / crate::TICK_HZ as i64;
    point_at(now as i64 * per_frame)
}

/// **The nearest point of the loop to a map point**: how far along it (cm)
/// and how far off (cm). The legs are compared by their squared distance and
/// one root is taken, of the winner's.
pub fn nearest(p: (i64, i64)) -> (i64, i64) {
    let (mut best, mut along, mut walked) = (i64::MAX, 0, 0);
    for (i, leg) in LEGS.iter().enumerate().take(LOOP.len()) {
        let (a, b) = (corner(i), corner(i + 1));
        let len = (*leg).max(1);
        let (vx, vz) = (b.0 - a.0, b.1 - a.1);
        // Where the foot of the perpendicular falls, along the segment.
        let t = (((p.0 - a.0) * vx + (p.1 - a.1) * vz) / len).clamp(0, len);
        let q = (a.0 + vx * t / len, a.1 + vz * t / len);
        let d = (p.0 - q.0) * (p.0 - q.0) + (p.1 - q.1) * (p.1 - q.1);
        if d < best {
            (best, along) = (d, walked + t);
        }
        walked += len;
    }
    (along, isqrt(best))
}

/// **Is a fighter on the lake's water**: in the box round the lake and the
/// fall's pool, in map metres, with `margin` to spare. The beast is awake
/// whenever anybody is, and rests when nobody is.
pub fn lake_has(at: V3, map_origin: V3, margin: i32) -> bool {
    let (x, z) = map_cm(at, map_origin);
    let m = margin as i64 * 100;
    x >= LAKE.0 * 100 - m && x <= LAKE.2 * 100 + m && z >= LAKE.1 * 100 - m && z <= LAKE.3 * 100 + m
}

/// The lake's box (x0, z0, x1, z1), map metres: south of the shallows (z 390),
/// the bank's west and east ends and the fall's foot.
pub const LAKE: (i64, i64, i64, i64) = (-170, 390, 160, 700);

/// How far ahead on the loop the beast aims from its nearest point, and steps
/// round it toward a swimmer, centimetres (`BeastLead`).
fn lead_cm() -> i64 {
    crate::tuning::beast_lead().raw() as i64 * 100 / 65536
}

/// **The beast's wander** with nobody to go for: toward a point a few metres
/// ahead of the nearest point of the loop to it, at `BeastCruise` when on it
/// and at its full pace when sent off it (so it swims back, never jumping).
pub fn cruise(brain: &mut Brain, me: &Actor, map_origin: V3, place: &dyn Place) -> Choice {
    let here = map_cm(me.at, map_origin);
    let (along, off) = nearest(here);
    let to = world_of(point_at(along + lead_cm()), me.at.y, map_origin);
    let top = me.gait_for(Fx::ONE).speed;
    let cruise = crate::tuning::beast_cruise();
    // Full pace from `BeastRejoin` metres off the loop (on it within two
    // metres: its cruise).
    let span = (crate::tuning::beast_rejoin().raw() as i64 * 100 / 65536 - 200).max(100);
    let back = Fx::from_raw((((off - 200).clamp(0, span)) * 65536 / span) as i32);
    let want = cruise.add(top.sub(cruise).max(Fx::ZERO).mul(back));
    let pace = want.div(top).min(Fx::ONE);
    brain.amble(me, to, pace, place)
}

/// How far, metres, a swimmer is gone for straight across the water; beyond it
/// (or with anything between) the beast takes its loop, which is water all
/// the way round, to the loop's nearest point to him and goes from there.
const DIRECT_M: i32 = 160;

/// **The way round to a swimmer the beast cannot swim straight at**: the
/// nearest of `subjects` is further than [`DIRECT_M`] or has shallows or land
/// between; it goes by the **shortest way of the lake's water ways**
/// ([`WAYS`]: the loop and the chords across its lobes, all deep water, a
/// graph of 28 waypoints searched with fixed arrays) to the way's nearest
/// point to him, at its full pace, and from there the ordinary chase takes
/// over. `None` when it can go straight, or is already at that point.
pub fn detour(
    brain: &mut Brain,
    me: &Actor,
    map_origin: V3,
    subjects: &[Subject],
    place: &dyn Place,
) -> Option<Choice> {
    let prey = subjects
        .iter()
        .min_by_key(|s| crate::math::wide_flat_dist(s.at, me.at).raw())?;
    let gap = crate::math::wide_flat_dist(prey.at, me.at);
    let to = V3::new(prey.at.x.sub(me.at.x), Fx::ZERO, prey.at.z.sub(me.at.z));
    let reach = Fx::from_int(DIRECT_M);
    let need = crate::tuning::water_swim_from();
    if gap <= reach && clear_to(place, me.at, to, gap, need) {
        return None;
    }
    let (from, goal) = (map_cm(me.at, map_origin), map_cm(prey.at, map_origin));
    let (pts, n) = route(from, goal);
    let total = (1..n).map(|i| flat_cm(pts[i - 1], pts[i])).sum::<i64>();
    // At the way's nearest point to him: from here it goes straight.
    if total < lead_cm() / 2 {
        return None;
    }
    let at = world_of(along_route(&pts[..n], lead_cm()), me.at.y, map_origin);
    Some(brain.amble(me, at, Fx::ONE, place))
}

/// **The chords**: straight ways across the loop's lobes, between two of its
/// waypoints (indices into [`LOOP`]), each deep water a body's width either
/// side and nothing solid in it (`tests/underfall_beast.rs`). The beast
/// wanders the loop alone; going for a swimmer it takes the shortest way over
/// the loop and these, which is how it goes straight across the lake's mouth
/// to the apron's pocket instead of round the island.
pub const CHORDS: [(u8, u8); 14] = [
    (24, 9),
    (23, 10),
    (22, 11),
    (21, 12),
    (20, 12),
    (19, 13),
    (18, 14),
    (17, 15),
    (9, 6),
    (9, 7),
    (8, 25),
    (27, 8),
    (25, 9),
    (0, 8),
];

const NODES: usize = LOOP.len();
/// Every way the beast may take: the loop's legs, then the chords.
const WAYS: usize = NODES + CHORDS.len();

/// The two waypoints a way joins.
const fn ends(e: usize) -> (usize, usize) {
    if e < NODES {
        (e, (e + 1) % NODES)
    } else {
        (CHORDS[e - NODES].0 as usize, CHORDS[e - NODES].1 as usize)
    }
}

/// Each way's length, centimetres.
const WAY_LEN: [i64; WAYS] = {
    let mut out = [0; WAYS];
    let mut e = 0;
    while e < WAYS {
        let (a, b) = ends(e);
        let (pa, pb) = (corner(a), corner(b));
        let (dx, dz) = (pb.0 - pa.0, pb.1 - pa.1);
        out[e] = isqrt(dx * dx + dz * dz);
        e += 1;
    }
    out
};

fn flat_cm(a: (i64, i64), b: (i64, i64)) -> i64 {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    isqrt(dx * dx + dz * dz)
}

/// The nearest point of any way to a map point: which way, how far along it.
fn nearest_way(p: (i64, i64)) -> (usize, i64) {
    let (mut best, mut way, mut along) = (i64::MAX, 0, 0);
    for (e, way_len) in WAY_LEN.iter().enumerate().take(WAYS) {
        let (a, b) = ends(e);
        let (a, b) = (corner(a), corner(b));
        let len = (*way_len).max(1);
        let (vx, vz) = (b.0 - a.0, b.1 - a.1);
        let t = (((p.0 - a.0) * vx + (p.1 - a.1) * vz) / len).clamp(0, len);
        let q = (a.0 + vx * t / len, a.1 + vz * t / len);
        let d = (p.0 - q.0) * (p.0 - q.0) + (p.1 - q.1) * (p.1 - q.1);
        if d < best {
            (best, way, along) = (d, e, t);
        }
    }
    (way, along)
}

fn way_point(e: usize, t: i64) -> (i64, i64) {
    let (a, b) = ends(e);
    let (a, b) = (corner(a), corner(b));
    let len = WAY_LEN[e].max(1);
    (a.0 + (b.0 - a.0) * t / len, a.1 + (b.1 - a.1) * t / len)
}

/// The longest route: every waypoint, and the two ends.
const ROUTE_MAX: usize = NODES + 2;

/// **The shortest way over the ways from one map point to another**, map
/// centimetres: the points to pass, first and last being the two points
/// projected on the nearest way, and how many. Dijkstra on [`NODES`]
/// waypoints in fixed arrays.
pub fn route(from: (i64, i64), to: (i64, i64)) -> ([(i64, i64); ROUTE_MAX], usize) {
    let (e0, t0) = nearest_way(from);
    let (e1, t1) = nearest_way(to);
    let (s, g) = (way_point(e0, t0), way_point(e1, t1));
    let mut out = [(0, 0); ROUTE_MAX];
    out[0] = s;
    if e0 == e1 {
        out[1] = g;
        return (out, 2);
    }
    let mut dist = [i64::MAX; NODES];
    let mut pred = [u8::MAX; NODES];
    let mut done = [false; NODES];
    let (a, b) = ends(e0);
    dist[a] = t0;
    dist[b] = WAY_LEN[e0] - t0;
    for _ in 0..NODES {
        let mut u = usize::MAX;
        for i in 0..NODES {
            if !done[i] && dist[i] != i64::MAX && (u == usize::MAX || dist[i] < dist[u]) {
                u = i;
            }
        }
        if u == usize::MAX {
            break;
        }
        done[u] = true;
        for (e, way_len) in WAY_LEN.iter().enumerate().take(WAYS) {
            let (p, q) = ends(e);
            let v = if p == u {
                q
            } else if q == u {
                p
            } else {
                continue;
            };
            let d = dist[u] + *way_len;
            if d < dist[v] {
                dist[v] = d;
                pred[v] = u as u8;
            }
        }
    }
    let (p, q) = ends(e1);
    let (via_p, via_q) = (
        dist[p].saturating_add(t1),
        dist[q].saturating_add(WAY_LEN[e1] - t1),
    );
    let mut at = if via_p <= via_q { p } else { q };
    if dist[at] == i64::MAX {
        out[1] = g;
        return (out, 2);
    }
    // Back from the goal's end to the start: pred is 255 at the start's ends.
    let mut back = [0usize; NODES];
    let mut k = 0;
    loop {
        back[k] = at;
        k += 1;
        if pred[at] == u8::MAX || k == NODES {
            break;
        }
        at = pred[at] as usize;
    }
    let mut n = 1;
    for i in (0..k).rev() {
        let c = corner(back[i]);
        out[n] = c;
        n += 1;
    }
    out[n] = g;
    (out, n + 1)
}

/// The point `d` centimetres along a route's points (its end if shorter).
pub fn along_route(pts: &[(i64, i64)], d: i64) -> (i64, i64) {
    let mut left = d;
    for w in pts.windows(2) {
        let len = flat_cm(w[0], w[1]).max(1);
        if left <= len {
            return (
                w[0].0 + (w[1].0 - w[0].0) * left / len,
                w[0].1 + (w[1].1 - w[0].1) * left / len,
            );
        }
        left -= len;
    }
    pts[pts.len() - 1]
}

/// How far apart, metres, the water is asked along a lane, and the lattice the
/// points asked are rounded to.
const LANE_STEP_M: i32 = 2;
/// Past [`NEAR_M`] metres the points are this far apart: a body of the beast's
/// size is not stepped over by it, and the far end of a lane is the dearest to ask.
const FAR_STEP_M: i32 = 4;
const NEAR_M: i32 = 32;
/// Every how many points of the middle line the stones in the water are asked.
const SOLIDS_EVERY: usize = 4;
/// How far, metres, the lanes beside the middle one are asked for what stands in them.
const SIDE_SIGHT_M: i32 = 40;
const LANE_LATTICE_RAW: i32 = 1 << 16;

/// Round a coordinate to the nearest whole metre of the lattice.
fn on_lattice(v: Fx) -> Fx {
    Fx::from_raw(v.raw().wrapping_add(LANE_LATTICE_RAW / 2) & !(LANE_LATTICE_RAW - 1))
}

/// Is the way to `to` open for a body this wide, for `gap`: the line and one
/// either side of it, over water a swimmer swims in all the way (asked every
/// [`LANE_STEP_M`] metres, and every [`FAR_STEP_M`] past [`NEAR_M`], so that a shoal a body wide is not stepped over)
/// and with nothing solid standing in it (a pier, a pillar) at a body's height.
///
/// **The points asked are rounded to the metre** (2026-12-31): the beast asks
/// this every frame of a chase, from a place a little further on and along a
/// line turned a little, and asked at the exact points each frame's 190 were
/// all new to the land's memory (`Land::sample`) and half a frame's cost
/// (`tests/budget.rs`, home 29). Rounded, nearly the same ones are asked
/// again, and the answer is what a sample is: a pure function of the point.
fn clear_to(place: &dyn Place, from: V3, to: V3, gap: Fx, need: Fx) -> bool {
    let dir = crate::math::wide_normalized(to);
    let half = Fx::from_int(3);
    let side = V3::new(dir.z.neg().mul(half), Fx::ZERO, dir.x.mul(half));
    let up = place
        .water_column(from)
        .map_or(from.y, |(surface, _)| surface)
        .add(Fx::ratio(1, 2));
    for lane in [Fx::ZERO, Fx::ONE, Fx::from_int(-1)] {
        let (ox, oz) = (from.x.add(side.x.mul(lane)), from.z.add(side.z.mul(lane)));
        let mut d = Fx::from_int(LANE_STEP_M);
        let mut i = 0;
        loop {
            let d_now = d.min(gap);
            let at = V3::new(
                on_lattice(ox.add(dir.x.mul(d_now))),
                from.y,
                on_lattice(oz.add(dir.z.mul(d_now))),
            );
            // The bed's own depth at each point; what stands in the water is
            // asked of the middle line every few, which a stone in it is on.
            let deep = if lane == Fx::ZERO && i % SOLIDS_EVERY == 0 {
                place.water(at)
            } else {
                place.land_water(at)
            };
            if !deep.is_some_and(|deep| deep >= need) {
                return false;
            }
            if d >= gap {
                break;
            }
            d = d.add(Fx::from_int(if d < Fx::from_int(NEAR_M) {
                LANE_STEP_M
            } else {
                FAR_STEP_M
            }));
            i += 1;
        }
        let (a, b) = (
            V3::new(
                from.x.add(side.x.mul(lane)),
                up,
                from.z.add(side.z.mul(lane)),
            ),
            V3::new(
                from.x.add(to.x).add(side.x.mul(lane)),
                up,
                from.z.add(to.z).add(side.z.mul(lane)),
            ),
        );
        // The middle line is clear all the way; the two beside it for a body's
        // length or so, past which a lane that was open at the middle's own
        // height is open as far as any swimmer needs (`SIDE_SIGHT_M`).
        let b = if lane == Fx::ZERO || gap <= Fx::from_int(SIDE_SIGHT_M) {
            b
        } else {
            let keep = Fx::from_int(SIDE_SIGHT_M).div(gap);
            V3::new(
                a.x.add(b.x.sub(a.x).mul(keep)),
                up,
                a.z.add(b.z.sub(a.z).mul(keep)),
            )
        };
        if !place.clear(a, b) {
            return false;
        }
    }
    true
}
