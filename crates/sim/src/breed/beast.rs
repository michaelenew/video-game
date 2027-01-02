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
    for i in 0..LOOP.len() {
        let (a, b) = (corner(i), corner(i + 1));
        let len = LEGS[i].max(1);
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
    for i in 0..LOOP.len() {
        let (a, b) = (corner(i), corner(i + 1));
        let len = LEGS[i].max(1);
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
/// between; it goes along its loop, the shorter way, to the loop's nearest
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
    let len = loop_cm().max(1);
    let (here, _) = nearest(map_cm(me.at, map_origin));
    let (there, _) = nearest(map_cm(prey.at, map_origin));
    let ahead = (there - here).rem_euclid(len);
    let left = ahead.min(len - ahead);
    // At the loop's nearest point to him: from here it goes straight.
    if left < lead_cm() / 2 {
        return None;
    }
    let step = if ahead <= len - ahead {
        lead_cm()
    } else {
        -lead_cm()
    };
    let at = world_of(point_at(here + step), me.at.y, map_origin);
    Some(brain.amble(me, at, Fx::ONE, place))
}

/// Is the way to `to` open for a body this wide, for `gap`: the line and one
/// either side of it, over water a swimmer swims in all the way (asked in
/// stretches of at most 40 m so that a shoal is not stepped over) and with
/// nothing solid standing in it (a pier, a pillar) at a body's height.
fn clear_to(place: &dyn Place, from: V3, to: V3, gap: Fx, need: Fx) -> bool {
    let dir = crate::math::wide_normalized(to);
    let half = Fx::from_int(3);
    let side = V3::new(dir.z.neg().mul(half), Fx::ZERO, dir.x.mul(half));
    let up = place
        .water_column(from)
        .map_or(from.y, |(surface, _)| surface)
        .add(Fx::ratio(1, 2));
    for lane in [Fx::ZERO, Fx::ONE, Fx::from_int(-1)] {
        let (mut done, stretch) = (Fx::ZERO, Fx::from_int(40));
        while done < gap {
            let len = gap.sub(done).min(stretch);
            let start = V3::new(
                from.x.add(dir.x.mul(done)).add(side.x.mul(lane)),
                from.y,
                from.z.add(dir.z.mul(done)).add(side.z.mul(lane)),
            );
            if place.deep_room(start, dir, len, need) < len {
                return false;
            }
            done = done.add(len);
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
        if !place.clear(a, b) {
            return false;
        }
    }
    true
}
