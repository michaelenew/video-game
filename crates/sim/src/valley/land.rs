//! **The land**: the valley's ground as one surface, not a floor per room.
//!
//! The valley was rooms of boxes: a flat floor, cliffs either side as walls,
//! a notch for every door. What makes an open field read as a place you could
//! walk across -- the Guild Wars kind, the Final Fantasy kind -- is the
//! ground itself: a path that winds along the bottom of a valley, slopes that
//! rise off it into hills and then mountains, a river cut into the meadow,
//! clearings where things happen. So the ground between places is a height
//! function, worked out here, from three kinds of thing:
//!
//! - **A way**: a line of points, each with a floor height and a half-width.
//!   Along it the floor is that height, flat across its width and easing from
//!   point to point; off its edge the ground rises, gently and then steeply
//!   (`rise`). The main road and every side path to a room is a way.
//! - **A pad**: a place that keeps its own floor -- the town, the Ring, a
//!   creature's room -- with a ring of level ground round it. Inside, the
//!   place's own relief is the floor (`atlas`); outside, the ground rises off
//!   its edge the way it rises off a way.
//! - **Water**: a way whose floor is a bed, with a surface over it. A river
//!   is one cut through a meadow; a lake is a short wide one.
//!
//! The ground anywhere is the **lowest** of what every way and pad near it
//! would make it: two valleys meet as a saddle, a side path is a notch in a
//! hillside, and the mountains are what is left between them. Over that lies
//! a little noise -- a hand's breadth on a floor, metres on a mountainside --
//! so nothing is a plane. Everything is fixed point and hashes integers, so
//! both machines raise the same mountains.
//!
//! A slope too steep to walk is a wall (`arena::Terrain`, `tuning`): that is
//! what the mountains are for.

use crate::fixed::Fx;
use crate::math::V3;

/// A point of a way, in centimetres on the map: where, how high its floor is,
/// and how far either side of the line that floor runs flat.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: i32,
    pub z: i32,
    pub y: i32,
    pub half: i32,
}

/// A point, from centimetres.
pub const fn at(x: i32, z: i32, y: i32, half: i32) -> Point {
    Point { x, z, y, half }
}

/// A way: a line of points, a path along it or not, and water over it or not.
#[derive(Clone, Debug)]
pub struct Way {
    pub points: Vec<Point>,
    /// Trodden: a dirt path runs down its middle.
    pub path: bool,
    /// Water this deep over its floor, in centimetres: a river, a lake.
    /// Where its surface comes down steeper than a body swims
    /// (`crate::water::too_steep`) it is there to be seen and no more.
    pub water: Option<i32>,
}

/// A place that keeps its own floor, as the land sees it: its footprint on
/// the map (the ground round it included) and the height of its floor.
#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub lo: (Fx, Fx),
    pub hi: (Fx, Fx),
    pub y: Fx,
    /// **Its rim** (`arena::rim`), and where the place's origin is on the
    /// map: the bank round a room, which the land holds up against the
    /// valley round it -- a clearing has an edge -- except where a trodden
    /// way comes through it. `None` for level ground running off into the
    /// foothills, as round the town.
    pub rim: Option<(crate::arena::rim::Rim, (Fx, Fx))>,
    /// Where on the map its door is: the one place a trodden way may cut
    /// its rim.
    pub door: (Fx, Fx),
    /// **A ledge at its door, and no slope up to it** (2026-10-22): a room
    /// raised over the land round it and reached by jumping, not walking
    /// (`layout::Room::station`). Its rim is cut at its floor's height for
    /// [`LEDGE`] round its door -- a landing outside the doorway -- and the
    /// land under it falls away as its rim's cliff all round, not as an
    /// embankment anybody could walk up.
    pub ledge: bool,
    /// **How steeply the ground falls away from its edge** (rise over run):
    /// [`BANK`] (45 degrees, walkable) for a room's skirt; steeper than
    /// `terrain_steepest` for a raised rock whose faces are walls, such as the
    /// lookout's shelf (`underfall::shelf`, 2027-01-02).
    pub bank: Fx,
}

/// **A mound**: ground raised over whatever the land would be, in
/// centimetres on the map -- a hill the ways and pads do not make, such as
/// a crag standing on a lake's bed. Its centre, its radius and the height
/// at its middle. It adds `height` times a smoothstep of how far in from
/// its edge a point is, so it meets the land at its radius with no crease
/// and has a level top with no point: both ends of a smoothstep are flat.
///
/// **Its slope is a design choice, and it is this**: the steepest it gets
/// is `3/2 * height / radius`, at half the radius, and it is under
/// `tuning::terrain_steepest` (1.05) -- all of it walkable -- only where
/// `height / radius < 0.7`. Above that its middle flank is a *wall*, a band
/// round the hill between a gentle foot and a gentle top, and what climbs
/// it climbs by what is built on it (boxes: treads and blocks). A mound
/// whose steepest slope lands at about 1.0 to 1.5 is the thing to avoid
/// (a body walks "part way up and stops"): choose it plainly under 1.05 or
/// plainly over, and say which.
///
/// **A long one** ([`ridge`]) is a rounded bar between two ends, with a
/// radius and a height at each: the same smoothstep across it, radius and
/// height running evenly from the first end to the second, and past an end
/// it closes as a round mound of that end does. A round mound is the long
/// one with both ends at one point, where the first end's numbers are the
/// only ones read. Where its ends differ it has no step anywhere, but a
/// crease across it at each end.
#[derive(Clone, Copy, Debug)]
pub struct Mound {
    pub x: i32,
    pub z: i32,
    pub radius: i32,
    pub height: i32,
    /// The second end: its place, radius and height.
    pub x1: i32,
    pub z1: i32,
    pub radius1: i32,
    pub height1: i32,
}

/// A mound, from centimetres.
pub const fn mound(x: i32, z: i32, radius: i32, height: i32) -> Mound {
    ridge((x, z), (x, z), (radius, radius), (height, height))
}

/// A long mound ([`Mound`]), from centimetres: its two ends, and the radius
/// and the height at each.
pub const fn ridge(
    from: (i32, i32),
    to: (i32, i32),
    radius: (i32, i32),
    height: (i32, i32),
) -> Mound {
    Mound {
        x: from.0,
        z: from.1,
        radius: radius.0,
        height: height.0,
        x1: to.0,
        z1: to.1,
        radius1: radius.1,
        height1: height.1,
    }
}

/// How finely [`Mound::steepest`] looks across a long mound's flank.
const ACROSS: i64 = 256;

impl Mound {
    /// The steepest this mound's own flank gets, as a slope. A round one's is
    /// `1.5 * height / radius`, half way up it. A long one's also has the
    /// slope along it, from its height and its radius changing: both parts
    /// together, at whichever end and however far out they come to most.
    pub fn steepest(&self) -> Fx {
        let (dx, dz) = ((self.x1 - self.x) as i64, (self.z1 - self.z) as i64);
        let len = isqrt((dx * dx + dz * dz) as u128) as i64;
        if len == 0 {
            return Fx::ratio(3 * self.height, 2 * self.radius.max(1));
        }
        const ONE: i64 = 1 << 16;
        let (r0, r1) = (self.radius.max(1) as i64, self.radius1.max(1) as i64);
        let (h0, h1) = (self.height as i64, self.height1 as i64);
        // How fast the height and the radius change along it.
        let climb = (h1 - h0) * ONE / len;
        let widen = (r1 - r0) * ONE / len;
        let mut most = 0u128;
        // The height over the radius runs one way from end to end, and the
        // square of the slope is convex in it: the ends are where it is most.
        for (h, r) in [(h0, r0), (h1, r1)] {
            let tall = h * ONE / r;
            // `u`: how far in from the edge, of the radius.
            for i in 0..=ACROSS {
                let u = i * ONE / ACROSS;
                let s = (u * u / ONE) * (3 * ONE - 2 * u) / ONE;
                let ds = 6 * u * (ONE - u) / ONE;
                let across = tall * ds / ONE;
                let along = climb * s / ONE + (across * (ONE - u) / ONE) * widen / ONE;
                let (a, b) = (across as i128, along as i128);
                most = most.max((a * a + b * b) as u128);
            }
        }
        Fx::from_raw(isqrt(most).min(i32::MAX as u128) as i32)
    }
}

/// A mound as the land keeps it: raw units, ready to measure against.
#[derive(Clone, Copy, Debug)]
struct Heap {
    at: (i64, i64),
    radius: i64,
    height: Fx,
    /// The run to a long mound's other end; none for a round one.
    bar: Option<Bar>,
}

/// What a long mound has past its first end.
#[derive(Clone, Copy, Debug)]
struct Bar {
    to: (i64, i64),
    radius: i64,
    height: Fx,
    /// Which way it runs and how long it is ([`run_of`]).
    dir: (i64, i64),
    len: i64,
}

/// A mound's cross-section: its height times a smoothstep of the share of
/// the radius left to the middle, at a distance squared from the middle.
#[inline]
fn dome(radius: i64, height: Fx, d2: u128) -> Fx {
    if d2 >= (radius * radius) as u128 {
        return Fx::ZERO;
    }
    let d = isqrt(d2) as i64;
    let t = Fx::from_raw((((radius - d) << 16) / radius) as i32);
    let s = t.mul(t).mul(Fx::from_int(3).sub(t.add(t)));
    height.mul(s)
}

impl Heap {
    fn of(m: &Mound) -> Heap {
        let raw = |v: i32| cm(v).raw() as i64;
        let radius = |v: i32| raw(v).clamp(1, 1 << 30);
        let (at, to) = ((raw(m.x), raw(m.z)), (raw(m.x1), raw(m.z1)));
        let (dir, len) = run_of(at, to);
        Heap {
            at,
            radius: radius(m.radius),
            height: cm(m.height),
            bar: (len > 0).then(|| Bar {
                to,
                radius: radius(m.radius1),
                height: cm(m.height1),
                dir,
                len,
            }),
        }
    }

    /// The box of the map outside which it raises nothing: round both ends.
    fn bounds(&self) -> ((i64, i64), (i64, i64)) {
        let (to, r1) = self
            .bar
            .map_or((self.at, self.radius), |b| (b.to, b.radius));
        let r0 = self.radius;
        (
            (
                (self.at.0 - r0).min(to.0 - r1),
                (self.at.1 - r0).min(to.1 - r1),
            ),
            (
                (self.at.0 + r0).max(to.0 + r1),
                (self.at.1 + r0).max(to.1 + r1),
            ),
        )
    }

    /// How far along a long mound (0..1 in 2^16ths) the point of its middle
    /// line nearest a map point is, and that point.
    #[inline]
    fn along(&self, b: &Bar, px: i64, pz: i64) -> (i64, (i64, i64)) {
        let (wx, wz) = (px - self.at.0, pz - self.at.1);
        let along = (wx * b.dir.0 + wz * b.dir.1) >> 30;
        let t = (along.clamp(0, b.len) << 16) / b.len;
        let on = |a: i64, to: i64| a + (((to - a) * t) >> 16);
        (t, (on(self.at.0, b.to.0), on(self.at.1, b.to.1)))
    }

    /// **How much it raises the ground at a map point**: nothing past its
    /// radius, its cross-section ([`dome`]) inside it, of the radius and the
    /// height it has where it is nearest. Integers and fixed point only.
    #[inline]
    fn raise(&self, px: i64, pz: i64) -> Fx {
        let Some(b) = &self.bar else {
            let (dx, dz) = (px - self.at.0, pz - self.at.1);
            if dx.abs() >= self.radius || dz.abs() >= self.radius {
                return Fx::ZERO;
            }
            return dome(self.radius, self.height, (dx * dx + dz * dz) as u128);
        };
        let (lo, hi) = self.bounds();
        if px <= lo.0 || px >= hi.0 || pz <= lo.1 || pz >= hi.1 {
            return Fx::ZERO;
        }
        let (t, c) = self.along(b, px, pz);
        let radius = self.radius + (((b.radius - self.radius) * t) >> 16);
        let height = crate::math::lerp(self.height, b.height, Fx::from_raw(t as i32));
        let (dx, dz) = (px - c.0, pz - c.1);
        dome(radius, height, (dx * dx + dz * dz) as u128)
    }

    /// Can it raise anything in this box of the map? Never no where it can;
    /// for a long one, sometimes yes where it cannot.
    fn reaches(&self, lo: (i64, i64), hi: (i64, i64)) -> bool {
        let Some(b) = &self.bar else {
            let dx = (lo.0 - self.at.0).max(self.at.0 - hi.0).max(0);
            let dz = (lo.1 - self.at.1).max(self.at.1 - hi.1).max(0);
            return ((dx * dx + dz * dz) as u128) < (self.radius * self.radius) as u128;
        };
        // From the box's middle to the middle line, and as far again as the
        // box's own corners are from its middle (their two halves summed).
        let (mx, mz) = ((lo.0 + hi.0) / 2, (lo.1 + hi.1) / 2);
        let (_, c) = self.along(b, mx, mz);
        let (dx, dz) = (mx - c.0, mz - c.1);
        let spare = (hi.0 - lo.0) / 2 + (hi.1 - lo.1) / 2 + 2;
        let far = self.radius.max(b.radius) + spare;
        ((dx * dx + dz * dz) as u128) < (far as u128 * far as u128)
    }

    /// **Whether it stays a margin clear of a point or a box** of the map,
    /// `off` giving how far a point of its middle line is from that: every
    /// disc of it, from end to end. The distance to a box along a straight
    /// line is convex and the radius even, so their difference is, and its
    /// least is found by thirds.
    fn clear_of(&self, margin: i64, off: impl Fn(i64, i64) -> i64) -> bool {
        let Some(b) = &self.bar else {
            return off(self.at.0, self.at.1) >= self.radius + margin;
        };
        let spare = |t: i64| {
            let on = |a: i64, to: i64| a + (((to - a) * t) >> 16);
            off(on(self.at.0, b.to.0), on(self.at.1, b.to.1)) - on(self.radius, b.radius) - margin
        };
        let (mut lo, mut hi) = (0i64, 1i64 << 16);
        while hi - lo > 2 {
            let third = (hi - lo) / 3;
            let (a, c) = (lo + third, hi - third);
            if spare(a) < spare(c) {
                hi = c;
            } else {
                lo = a;
            }
        }
        (lo..=hi).chain([0, 1 << 16]).all(|t| spare(t) >= 0)
    }
}

/// How far round a raised room's door its ledge is cut through its rim, at
/// the least: past its bank's crest and the fall behind it, so the ledge's
/// outer edge is a drop and not a lip. A rim with a tall foot -- a cave's
/// walls -- falls further, and its ledge reaches further ([`ledge_reach`]).
pub const LEDGE: Fx = Fx::from_int(12);

/// **How far round its door a raised room's ledge is cut**: past its rim's
/// bank and the band held up behind its crest, and as far again as the
/// crest takes to fall to the floor, and a metre -- or [`LEDGE`], whichever
/// is further.
pub fn ledge_reach(rim: &crate::arena::rim::Rim) -> Fx {
    let foot = rim.foot.iter().copied().max().unwrap_or(0);
    let crest = crate::arena::cm(foot + rim.bank);
    rim.run()
        .add(crate::arena::rim::HELD)
        .add(crest.div(FALL))
        .add(Fx::ONE)
        .max(LEDGE)
}

/// How far from its door a way may cut a rim.
const DOORWAY: Fx = Fx::from_int(20);

/// How steeply the land a rim holds up falls away on its far side.
const FALL: Fx = Fx::from_int(3);

/// One straight piece of a way, ready to measure against.
#[derive(Clone, Copy, Debug)]
struct Seg {
    a: (i64, i64),
    b: (i64, i64),
    ya: Fx,
    yb: Fx,
    ha: Fx,
    hb: Fx,
    path: bool,
    water: Option<Fx>,
    /// **The steepest its water's surface gets**, as a slope: half way
    /// along, where its floor's ease is steepest. Nought for level water and
    /// for none, so a lake is asked nothing more ([`Seg::pitch_at`]).
    pitch: Fx,
    /// How high off its floor this piece's water still reaches
    /// ([`wet_rise`]): nought for a piece with none.
    wet_rise: Fx,
    /// **The water let into this piece's cut**: the surface of the water a
    /// trodden way runs down into (a slumped bank, the way out of the deep
    /// pool), or [`DRY`]. The cut is lower than the bank it goes through, so
    /// the water's own profile never reaches up it; without this the water
    /// ends across it as a wall, metres deep, beside dry ground.
    flood: Fx,
    /// Where the piece can be, for ruling it out without measuring it
    /// ([`Seg::cannot_matter`]): its box on the map in raw units, the
    /// widest it runs flat, and the lowest and highest its floor goes.
    lo: (i64, i64),
    hi: (i64, i64),
    half: i64,
    floor_lo: Fx,
    floor_hi: Fx,
    /// Which way it runs, a unit vector in 2^30ths, and how long it is, rounded
    /// up: what its distance is bounded from below by ([`Seg::at_least`]).
    dir: (i64, i64),
    len: i64,
    /// 2^79 over its length squared, rounded down: what [`Seg::nearest`]
    /// multiplies by rather than divide. Nought where that is not used.
    inverse: u64,
}

/// The distance whose square is this, rounded down.
#[inline]
fn far(square: u64) -> Fx {
    Fx::from_raw(crate::fixed::floor_sqrt(square).min(i32::MAX as u64) as i32)
}

/// What the ground has come to as the pieces are gone through: the lowest
/// ground, the lowest trodden way's, the nearest path, the highest embankment
/// and the water.
type SoFar = (Fx, Fx, Fx, Fx, Option<Fx>);

/// What is known of a fine cell of the index before any point of it is asked.
#[derive(Clone, Copy, Debug)]
struct Known {
    /// Can any of its features put water here? ([`Land::may_be_wet`])
    wet: bool,
    /// Does any of its pads have a rim? Nothing else reads the lowest trail.
    rimmed: bool,
    /// The ground is nowhere in it under this, before the mounds: so an
    /// embankment no higher changes nothing.
    floor: Fx,
}

/// Which way a piece runs, a unit vector in 2^30ths, and how long it is in
/// raw units, rounded up. Nought each for a piece of no length.
fn run_of(a: (i64, i64), b: (i64, i64)) -> ((i64, i64), i64) {
    let (vx, vz) = ((b.0 - a.0) as i128, (b.1 - a.1) as i128);
    // The length in 2^20ths of a raw unit, so the direction is as good as its
    // own 2^30ths.
    let fine = isqrt(((vx * vx + vz * vz) as u128) << 40) as i128;
    if fine == 0 {
        return ((0, 0), 0);
    }
    let along = |v: i128| ((v << 50) / fine) as i64;
    ((along(vx), along(vz)), (fine >> 20) as i64 + 1)
}

/// [`Seg::inverse`]: for a piece whose length squared leaves [`Seg::nearest`]'s
/// products inside 64 bits, and long enough (a two hundred and fifty-sixth of a metre) that
/// this does.
fn inverse_of(a: (i64, i64), b: (i64, i64)) -> u64 {
    let (vx, vz) = ((b.0 - a.0) as i128, (b.1 - a.1) as i128);
    let len2 = (vx * vx + vz * vz) as u128;
    if len2 <= 1 << 16 || len2 >= 1 << 46 {
        return 0;
    }
    ((1u128 << 79) / len2) as u64
}

impl Seg {
    /// **No nearer than this**: a bound from below on the distance
    /// [`Seg::nearest`] measures, in raw units, with no division and no root
    /// in it. How far off the piece's line the point is, or past its end --
    /// and where it is both, a chord under the circle through the two. Beside
    /// the piece, where most points are, it is the distance itself less a few
    /// raw units: `nearest` rounds where on the piece it measures from, and
    /// the direction is rounded here.
    #[inline]
    fn at_least(&self, px: i64, pz: i64) -> i64 {
        let (wx, wz) = (px - self.a.0, pz - self.a.1);
        // Farther than the products hold (sixteen kilometres): the box's own
        // bound is what there is.
        if wx.abs() >= 1 << 30 || wz.abs() >= 1 << 30 {
            return 0;
        }
        let along = (wx * self.dir.0 + wz * self.dir.1) >> 30;
        let off = ((wx * self.dir.1 - wz * self.dir.0) >> 30).abs();
        let past = (-along).max(along - self.len).max(0);
        let (long, short) = (off.max(past), off.min(past));
        long.max((long * 245 + short * 71) >> 8) - 8
    }

    /// [`Seg::nearest`], with the distance squared, where 64 bits hold it all.
    #[inline]
    fn nearest_squared(&self, px: i64, pz: i64) -> Option<(Fx, u64)> {
        let (vx, vz) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
        let (wx, wz) = (px - self.a.0, pz - self.a.1);
        const ONE: i64 = Fx::ONE.raw() as i64;
        let small =
            vx.abs() < 1 << 24 && vz.abs() < 1 << 24 && wx.abs() < 1 << 30 && wz.abs() < 1 << 30;
        let len2 = vx * vx + vz * vz;
        if !small || len2 >= 1 << 47 {
            return None;
        }
        let dot = (wx * vx + wz * vz).clamp(0, len2);
        let t = if len2 == 0 {
            0
        } else if self.inverse != 0 {
            // The quotient by the inverse is it or one under it, and one
            // product says which: no division, and the same number.
            let t = ((dot as u128 * self.inverse as u128) >> 63) as i64;
            (t + ((t + 1) * len2 <= dot * ONE) as i64) as i32
        } else {
            (dot * ONE / len2) as i32
        };
        let cx = self.a.0 + vx * t as i64 / ONE;
        let cz = self.a.1 + vz * t as i64 / ONE;
        let (dx, dz) = (px - cx, pz - cz);
        Some((Fx::from_raw(t), (dx * dx + dz * dz) as u64))
    }

    /// How high its floor is and how wide it runs, `t` of the way along.
    #[inline]
    fn across(&self, t: Fx) -> (Fx, Fx) {
        let ease = t.mul(t).mul(Fx::from_int(3).sub(t.add(t)));
        (
            crate::math::lerp(self.ya, self.yb, ease),
            crate::math::lerp(self.ha, self.hb, t),
        )
    }

    /// **How steep its water's surface is** `t` of the way along: the slope
    /// of the ease [`Seg::across`] takes the floor by.
    #[inline]
    fn pitch_at(&self, t: Fx) -> Fx {
        if self.pitch.raw() == 0 {
            return Fx::ZERO;
        }
        self.pitch.mul(t.mul(Fx::ONE.sub(t)).mul(Fx::from_int(4)))
    }

    /// **How far along the piece (0..1) the nearest point to a map point
    /// is, and how far off it** -- the distance rounded down. Worked in
    /// 64 bits where the numbers fit (a piece of a hundred metres or so, a
    /// point within sixteen kilometres: all but a far corner of the map),
    /// and in 128 where they might not: the same integers either way.
    #[inline]
    fn nearest(&self, px: i64, pz: i64) -> (Fx, Fx) {
        if let Some((t, square)) = self.nearest_squared(px, pz) {
            return (t, far(square));
        }
        let (vx, vz) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
        let (wx, wz) = (px - self.a.0, pz - self.a.1);
        let (vx, vz) = (vx as i128, vz as i128);
        let (wx, wz) = (wx as i128, wz as i128);
        let len2 = vx * vx + vz * vz;
        let dot = wx * vx + wz * vz;
        let t = if len2 == 0 {
            0
        } else {
            (dot.clamp(0, len2) * Fx::ONE.raw() as i128 / len2) as i32
        };
        let t = Fx::from_raw(t);
        let cx = self.a.0 as i128 + vx * t.raw() as i128 / Fx::ONE.raw() as i128;
        let cz = self.a.1 as i128 + vz * t.raw() as i128 / Fx::ONE.raw() as i128;
        let (dx, dz) = (px as i128 - cx, pz as i128 - cz);
        let d = isqrt((dx * dx + dz * dz) as u128).min(i32::MAX as u128) as i32;
        (t, Fx::from_raw(d))
    }
}

/// How steep a mountainside gets: its slope, far from the floor.
const STEEP: Fx = Fx::ratio(7, 5);

/// How far off a floor's edge the ground takes to turn from level to steep.
const FOOT: Fx = Fx::from_int(5);

/// How steeply an embankment falls off a raised path's edge: a drop, not a
/// slope anybody walks up.
pub const BANK: Fx = Fx::from_int(1);

/// How far from a raised rock (a [`Pad`] with a steeper `bank`) the land still
/// reads it: metres. A hill rises past it over the lake's own ground.
const ROCK_REACH: Fx = Fx::from_int(5);

/// How steep the foothills are: walkable, and a climb.
const HILL: Fx = Fx::ratio(8, 25);

/// How far the foothills run off a floor's edge before the mountain starts.
const HILL_RUN: Fx = Fx::from_int(16);

/// How high the ground is where nothing is near: over every mountain.
const SKY_HIGH: Fx = Fx::from_int(180);

/// How far a way or a pad shapes the ground round it, past its own edge.
/// Further than this its mountainside is above [`SKY_HIGH`] anyway.
const REACH: Fx = Fx::from_int(126);

/// The spacing of [`Land::rises`], as a shift of raw fixed point: half a
/// metre.
const RISE_SHIFT: u32 = 15;

/// How many steps of [`Land::rises`]: far past [`REACH`], where a piece
/// could still be asked about.
const RISE_STEPS: usize = 1024;

/// The side of a cell of the land's own index, in metres: the box of land a
/// feature reaches is laid over cells of this size...
const CELL_M: i64 = 32;

/// ...and each is cut into this many cells a side, whose lists keep only the
/// features that can matter in them ([`Land::relevant`]).
const FINE: i64 = 4;

/// How wide the trodden path down a way's middle is, either side.
pub const PATH_HALF: Fx = Fx::ratio(8, 5);

/// **The land**, ready to ask.
#[derive(Clone, Debug, Default)]
pub struct Land {
    segs: Vec<Seg>,
    pads: Vec<Pad>,
    /// Ground raised over the rest, after it ([`Mound`]).
    heaps: Vec<Heap>,
    x0: i64,
    z0: i64,
    w: i64,
    h: i64,
    starts: Vec<u32>,
    entries: Vec<u16>,
    /// Per fine cell, what is known of it ([`Known`]).
    known: Vec<Known>,
    /// [`rise`] at every [`RISE_STEP`] off a floor's edge, for a floor to
    /// bound the ground a piece makes from below ([`Seg::cannot_matter`]).
    rises: Vec<Fx>,
    /// Which land this is, for [`Land::sample`]'s memory: given once, as it
    /// is laid out, and kept by a clone, which is the same land. Zero for
    /// the empty one.
    id: u32,
}

/// What the land is at a point.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    /// The height of the ground.
    pub height: Fx,
    /// How far above the floor it rises from: zero on a floor, the height
    /// of the mountainside on one.
    pub rise: Fx,
    /// How far from the middle of the nearest trodden way, flat.
    pub path: Fx,
    /// The water's surface, if the ground here is under it.
    pub water: Option<Fx>,
    /// How steep the water is here, as a slope; nought where there is none.
    /// The surface's own slope, or that of the stretch of water way whose
    /// width this is, whichever is more: a level pool above a fall reaches
    /// out over it, and that sheet is no more to be swum than the fall.
    pub pitch: Fx,
    /// The same within the ways' own widths only, not up their banks: what
    /// a map is **laid out** by (growth, trees, cover), so that nothing
    /// planted moved when the water was given its banks (2026-12-22).
    pub channel: Option<Fx>,
}

/// The integer square root of a non-negative number, by Newton's method from
/// a power of two above it.
///
/// The floor of the root is one number, so which way it is found cannot change
/// it: a sum of squares that fits in a `u64` -- every sample's distance to a
/// way's piece but a far corner of the map's -- is rooted in `u64`, where the
/// division is one instruction rather than a call.
fn isqrt(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    if let Ok(n) = u64::try_from(n) {
        return crate::fixed::floor_sqrt(n) as u128;
    }
    let bits = 128 - n.leading_zeros();
    let mut x = 1u128 << bits.div_ceil(2);
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// How far the land has risen `s` metres off a floor's edge: **foothills**
/// first -- [`HILL`], walkable, for [`HILL_RUN`] metres, easing in from level
/// -- and then the mountainside, turning to [`STEEP`] over about [`FOOT`]
/// metres. The foothills are what make a valley a place to wander rather than
/// a corridor; the mountains are its edge.
pub fn rise(s: Fx) -> Fx {
    if s.raw() <= 0 {
        return Fx::ZERO;
    }
    let ease = Fx::from_int(4);
    let hills = HILL.mul(s.min(HILL_RUN)).mul(s.div(s.add(ease)));
    let t = s.sub(HILL_RUN);
    if t.raw() <= 0 {
        return hills;
    }
    hills.add(STEEP.mul(t).mul(t.div(t.add(FOOT))))
}

/// The noise's height on a floor, and how much it gains for each metre the
/// ground has risen (up to [`NOISE_TOP`] metres of rise).
const NOISE_FLOOR: Fx = Fx::ratio(3, 10);
const NOISE_PER_RISE: Fx = Fx::ratio(3, 25);
const NOISE_TOP: Fx = Fx::from_int(60);

/// **How far up its own bank a way's water reaches**: the rise off its floor
/// under which its profile, less the most the noise can take from it, is
/// still under a surface `depth` over the floor. So the water ends where the
/// bank climbs out of it, and not at the way's half-width, which left ground
/// under the surface and dry. Past this the ground is at or over the surface
/// wherever this piece is what shapes it, so the edge has no step.
fn wet_rise(depth: Fx) -> Fx {
    depth.add(NOISE_FLOOR).div(Fx::ONE.sub(NOISE_PER_RISE))
}

/// A piece no water is let into.
const DRY: Fx = Fx::from_int(-10_000);

/// Is a point `r` up a flooded cut's side, off a floor `under` metres below
/// the water, still under it? [`wet_rise`]'s question, for a floor that
/// slopes.
fn flooded(r: Fx, under: Fx) -> bool {
    r.mul(Fx::ONE.sub(NOISE_PER_RISE)).sub(NOISE_FLOOR).raw() < under.raw()
}

/// **Which water is let into each trodden way**: that of a way of water one
/// of its points lies in, under the surface.
fn flood(segs: &mut [Seg], ways: &[Way]) {
    let mut first = 0;
    for way in ways {
        let n = way.points.len().saturating_sub(1);
        if way.path && way.water.is_none() {
            let mut into = DRY;
            for p in &way.points {
                for w in segs.iter().filter(|w| w.water.is_some()) {
                    let (t, d) = w.nearest(cm(p.x).raw() as i64, cm(p.z).raw() as i64);
                    let ease = t.mul(t).mul(Fx::from_int(3).sub(t.add(t)));
                    let surface =
                        crate::math::lerp(w.ya, w.yb, ease).add(w.water.unwrap_or(Fx::ZERO));
                    if d.raw() <= crate::math::lerp(w.ha, w.hb, t).raw()
                        && cm(p.y).raw() < surface.raw()
                    {
                        into = into.max(surface);
                    }
                }
            }
            for s in &mut segs[first..first + n] {
                s.flood = into;
            }
        }
        first += n;
    }
}

/// A hash of two integers and a seed: a number in [-1, 1].
#[inline(always)]
fn lattice(i: i64, j: i64, seed: u64) -> i32 {
    let mut h = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ seed.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    ((h >> 40) as i64 % 131_073 - 65_536) as i32
}

/// Smooth value noise at a map point, cells `cell` metres across: [-1, 1].
#[inline(always)]
pub(crate) fn value(x: Fx, z: Fx, cell: i64, seed: u64) -> Fx {
    let size = cell * Fx::ONE.raw() as i64;
    let (xr, zr) = (x.raw() as i64, z.raw() as i64);
    let (i, j) = (xr.div_euclid(size), zr.div_euclid(size));
    // `(r · ONE) / (cell · ONE)` is `r / cell`, exactly: the same fraction
    // of the cell, without a 64-bit product and a division by a runtime
    // size.
    let fx = Fx::from_raw(((xr - i * size) / cell) as i32);
    let fz = Fx::from_raw(((zr - j * size) / cell) as i32);
    let ease = |t: Fx| t.mul(t).mul(Fx::from_int(3).sub(t.add(t)));
    let (sx, sz) = (ease(fx), ease(fz));
    let v = |a: i64, b: i64| Fx::from_raw(lattice(a, b, seed));
    let top = crate::math::lerp(v(i, j), v(i + 1, j), sx);
    let bottom = crate::math::lerp(v(i, j + 1), v(i + 1, j + 1), sx);
    crate::math::lerp(top, bottom, sz)
}

/// Three octaves: hills, hummocks, lumps. About [-1, 1].
#[inline(always)]
pub(crate) fn noise(x: Fx, z: Fx) -> Fx {
    let a = value(x, z, 48, 1);
    let b = value(x, z, 17, 2);
    let c = value(x, z, 6, 3);
    a.mul(Fx::ratio(4, 7))
        .add(b.mul(Fx::ratio(2, 7)))
        .add(c.mul(Fx::ratio(1, 7)))
}

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// [`Seg::pitch`]: of a floor easing from `ya` to `yb` over `len` raw units.
fn pitch_of(ya: Fx, yb: Fx, len: i64) -> Fx {
    if len == 0 {
        return Fx::ZERO;
    }
    let fall = (yb.raw() as i64 - ya.raw() as i64).abs();
    Fx::from_raw((((fall * 3) << 16) / (2 * len)).min(i32::MAX as i64) as i32)
}

impl Land {
    /// **Lay out the land** from its ways and the pads of the places that
    /// keep their own floors.
    pub fn new(ways: &[Way], pads: Vec<Pad>) -> Land {
        Land::raised(ways, pads, &[])
    }

    /// [`Land::new`], with mounds raised on it ([`Mound`]): summed into the
    /// height the land is asked for, after everything else that decides it,
    /// so everything that asks the land has them.
    pub fn raised(ways: &[Way], pads: Vec<Pad>, mounds: &[Mound]) -> Land {
        // **A mound keeps out of every rim's band and every door** (the
        // engine lead's condition, 2026-12-18): it is summed after the rims,
        // and over one it would bend the bank's slope and a trodden way's cut
        // through it. Its whole radius is clear of a rimmed pad's footprint
        // and the band the rim holds up round it, and of the door's ledge.
        for m in mounds {
            let heap = Heap::of(m);
            let far = |dx: i64, dz: i64| isqrt((dx * dx + dz * dz) as u128) as i64;
            for p in &pads {
                let Some((rim, _)) = &p.rim else { continue };
                let band = rim.run().add(crate::arena::rim::HELD).raw() as i64;
                let (x0, x1) = (p.lo.0.raw() as i64 - band, p.hi.0.raw() as i64 + band);
                let (z0, z1) = (p.lo.1.raw() as i64 - band, p.hi.1.raw() as i64 + band);
                assert!(
                    heap.clear_of(0, |x, z| far(
                        (x0 - x).max(x - x1).max(0),
                        (z0 - z).max(z - z1).max(0)
                    )),
                    "a mound at ({}, {}) reaches a rim's band",
                    m.x,
                    m.z
                );
                let door = (p.door.0.raw() as i64, p.door.1.raw() as i64);
                assert!(
                    heap.clear_of(ledge_reach(rim).raw() as i64, |x, z| far(
                        door.0 - x,
                        door.1 - z
                    )),
                    "a mound at ({}, {}) reaches a room's door",
                    m.x,
                    m.z
                );
            }
        }
        let mut segs = Vec::new();
        for way in ways {
            for pair in way.points.windows(2) {
                let (p, q) = (pair[0], pair[1]);
                let raw = |v: i32| cm(v).raw() as i64;
                let (dir, len) = run_of((raw(p.x), raw(p.z)), (raw(q.x), raw(q.z)));
                segs.push(Seg {
                    a: (raw(p.x), raw(p.z)),
                    b: (raw(q.x), raw(q.z)),
                    ya: cm(p.y),
                    yb: cm(q.y),
                    ha: cm(p.half),
                    hb: cm(q.half),
                    path: way.path,
                    water: way.water.map(cm),
                    pitch: way
                        .water
                        .map_or(Fx::ZERO, |_| pitch_of(cm(p.y), cm(q.y), len)),
                    wet_rise: way.water.map_or(Fx::ZERO, |d| wet_rise(cm(d))),
                    flood: DRY,
                    lo: (raw(p.x).min(raw(q.x)), raw(p.z).min(raw(q.z))),
                    hi: (raw(p.x).max(raw(q.x)), raw(p.z).max(raw(q.z))),
                    half: cm(p.half).max(cm(q.half)).raw() as i64,
                    floor_lo: cm(p.y).min(cm(q.y)),
                    floor_hi: cm(p.y).max(cm(q.y)),
                    dir,
                    len,
                    inverse: inverse_of((raw(p.x), raw(p.z)), (raw(q.x), raw(q.z))),
                });
            }
        }
        flood(&mut segs, ways);
        static LAID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        let mut land = Land {
            segs,
            pads,
            heaps: mounds.iter().map(Heap::of).collect(),
            id: LAID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            ..Land::default()
        };
        land.index();
        land.rises = (0..RISE_STEPS)
            .map(|i| rise(Fx::from_raw((i as i32) << RISE_SHIFT)))
            .collect();
        land
    }

    /// **Can this piece change anything here?** A cheap look at where it can
    /// be -- its box, its widest, its floor's range -- against what the
    /// ground has come to so far, for every way the piece could change the
    /// answer: the lowest ground (`best`), the trodden way's (`trail`,
    /// `path`), the embankment a trodden way holds up (`fill`) and the water.
    /// `None` only where measuring the piece would leave all of them as they
    /// are, so a piece skipped is a piece measured to no effect: the height is
    /// exactly the one measuring it would give. Otherwise it is to be
    /// measured, with what [`Seg::nearest_squared`] said of it where that was
    /// worked out here, so it is not worked out again.
    ///
    /// The distance from the box bounds the distance to the piece from
    /// below, and [`Seg::at_least`] bounds it closer; [`rise`] never falls as it goes further, and a floor is
    /// between its ends.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn cannot_matter(
        &self,
        s: &Seg,
        (px, pz): (i64, i64),
        so_far: SoFar,
    ) -> Option<Option<(Fx, u64)>> {
        let dx = (s.lo.0 - px).max(px - s.hi.0).max(0);
        let dz = (s.lo.1 - pz).max(pz - s.hi.1).max(0);
        // A raw unit less, for the rounding of where on the piece it measures.
        let near = dx.max(dz) - 1;
        let range = (s.floor_lo, s.floor_hi);
        if self.no_effect(s, near, range, s.half, so_far) {
            return None;
        }
        let near = s.at_least(px, pz);
        if self.no_effect(s, near, range, s.half, so_far) {
            return None;
        }
        // And with its floor and its width at the very place: all but the
        // distance, whose root is most of what measuring a piece costs.
        let Some((t, square)) = s.nearest_squared(px, pz) else {
            return Some(None);
        };
        let (floor, half) = s.across(t);
        (!self.no_effect(s, near, (floor, floor), half.raw() as i64, so_far))
            .then_some(Some((t, square)))
    }

    /// [`Land::cannot_matter`], of a piece known to be `near` off at the least,
    /// with its floor between two heights and no wider than `half`.
    #[inline]
    fn no_effect(
        &self,
        s: &Seg,
        near: i64,
        (floor_lo, floor_hi): (Fx, Fx),
        half: i64,
        (best, trail, path, fill, water): SoFar,
    ) -> bool {
        // How far off its edge, at the least.
        let off = near - half;
        if off <= 0 || off > i32::MAX as i64 {
            return false;
        }
        // The table is never over the rise it stands for.
        let up = self.rises[((off >> RISE_SHIFT) as usize).min(RISE_STEPS - 1)];
        let low = floor_lo.add(up);
        if low.raw() < best.raw() {
            return false;
        }
        if s.path && s.water.is_none() {
            // Water let into it no higher than there is here already is none.
            if water.is_none_or(|w| s.flood.raw() > w.raw()) && flooded(up, s.flood.sub(floor_lo)) {
                return false;
            }
            let off = Fx::from_raw(off as i32);
            return low.raw() >= trail.raw()
                && near >= path.raw() as i64
                && floor_hi.sub(off.mul(BANK)).raw() <= fill.raw();
        }
        // Water reaches up its bank as far as `wet_rise`.
        s.water.is_none() || up.raw() >= s.wet_rise.raw()
    }

    /// Each feature's reach, as a box of land cells.
    fn boxes(&self) -> Vec<(i64, i64, i64, i64)> {
        let reach = REACH.raw() as i64;
        let mut out = Vec::new();
        for s in &self.segs {
            let pad = reach + s.ha.max(s.hb).raw() as i64;
            out.push((
                s.a.0.min(s.b.0) - pad,
                s.a.1.min(s.b.1) - pad,
                s.a.0.max(s.b.0) + pad,
                s.a.1.max(s.b.1) + pad,
            ));
        }
        for p in &self.pads {
            out.push((
                p.lo.0.raw() as i64 - reach,
                p.lo.1.raw() as i64 - reach,
                p.hi.0.raw() as i64 + reach,
                p.hi.1.raw() as i64 + reach,
            ));
        }
        // A mound reaches its radius and no further: the rest of its cell's
        // list is not asked about it ([`Heap::reaches`]).
        for h in &self.heaps {
            let (lo, hi) = h.bounds();
            out.push((lo.0, lo.1, hi.0, hi.1));
        }
        out
    }

    fn cell(v: i64) -> i64 {
        v.div_euclid(CELL_M * Fx::ONE.raw() as i64)
    }

    /// A fine cell, of [`FINE`] a side to each of the coarse ones.
    fn fine(v: i64) -> i64 {
        v.div_euclid(CELL_M * Fx::ONE.raw() as i64 / FINE)
    }

    fn index(&mut self) {
        let boxes = self.boxes();
        if boxes.is_empty() {
            return;
        }
        let (mut x0, mut z0, mut x1, mut z1) = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
        for b in &boxes {
            x0 = x0.min(Self::cell(b.0));
            z0 = z0.min(Self::cell(b.1));
            x1 = x1.max(Self::cell(b.2));
            z1 = z1.max(Self::cell(b.3));
        }
        let (w, h) = (x1 - x0 + 1, z1 - z0 + 1);
        let mut lists = vec![Vec::new(); (w * h) as usize];
        for (k, b) in boxes.iter().enumerate() {
            for cz in Self::cell(b.1)..=Self::cell(b.3) {
                for cx in Self::cell(b.0)..=Self::cell(b.2) {
                    lists[((cz - z0) * w + (cx - x0)) as usize].push(k as u16);
                }
            }
        }
        // Each coarse cell's list, cut for each of the fine cells in it to
        // the features that can matter there.
        let side = CELL_M * Fx::ONE.raw() as i64 / FINE;
        let (fw, fh) = (w * FINE, h * FINE);
        let mut starts = Vec::with_capacity((fw * fh) as usize + 1);
        let mut entries = Vec::new();
        let mut known = Vec::with_capacity((fw * fh) as usize);
        starts.push(0);
        for cz in 0..fh {
            for cx in 0..fw {
                let list = &lists[((cz / FINE) * w + cx / FINE) as usize];
                let lo = ((x0 * FINE + cx) * side, (z0 * FINE + cz) * side);
                let hi = (lo.0 + side - 1, lo.1 + side - 1);
                let floor = self.relevant(list, lo, hi, &mut entries);
                let from = *starts.last().unwrap_or(&0) as usize;
                let kept = &entries[from..];
                known.push(Known {
                    wet: kept.iter().any(|&k| {
                        self.segs
                            .get(k as usize)
                            .is_some_and(|s| s.water.is_some() || s.flood.raw() > DRY.raw())
                    }),
                    rimmed: kept.iter().any(|&k| {
                        (k as usize)
                            .checked_sub(self.segs.len())
                            .and_then(|p| self.pads.get(p))
                            .is_some_and(|p| p.rim.is_some())
                    }),
                    floor,
                });
                starts.push(entries.len() as u32);
            }
        }
        (self.x0, self.z0, self.w, self.h) = (x0 * FINE, z0 * FINE, fw, fh);
        self.starts = starts;
        self.entries = entries;
        self.known = known;
    }

    /// **The features of a list that can matter anywhere in a box of the
    /// map**, appended to `out` in order: the rest are provably under the
    /// ones that are kept. What [`Land::cannot_matter`] asks of one point,
    /// asked of all of a box at once -- worked out once, as the land is laid
    /// out.
    ///
    /// A piece of a way matters if it can be the lowest ground (its lowest
    /// is not over the highest the lowest piece can be: strictly, so that
    /// where two tie, the first stays the one that wins), if it can hold
    /// water, or -- for a trodden way -- if it can be the lowest trail, the
    /// nearest path, or the highest embankment. Each of those is a bound
    /// from the distance to the box one way and from the farthest corner to
    /// its ends the other. Pads are all kept.
    ///
    /// It answers how low the ground can be anywhere in the box: no lower
    /// than the lowest any kept feature can make it.
    fn relevant(&self, list: &[u16], lo: (i64, i64), hi: (i64, i64), out: &mut Vec<u16>) -> Fx {
        // Per piece: nearest it can be, the lowest ground it can make and
        // the highest embankment.
        struct Bound {
            near: i64,
            low: Fx,
            hold: Fx,
        }
        let reach = |p: (i64, i64)| -> i64 {
            let dx = (p.0 - lo.0).abs().max((p.0 - hi.0).abs());
            let dz = (p.1 - lo.1).abs().max((p.1 - hi.1).abs());
            isqrt((dx * dx + dz * dz) as u128) as i64
        };
        let mut bounds: Vec<Bound> = Vec::with_capacity(list.len());
        let mut ground = SKY_HIGH;
        let mut trail = SKY_HIGH;
        let mut path = SKY_HIGH.raw() as i64;
        let mut fill = Fx::from_int(-10_000);
        for &k in list {
            let Some(s) = self.segs.get(k as usize) else {
                continue;
            };
            let dx = (s.lo.0 - hi.0).max(lo.0 - s.hi.0).max(0);
            let dz = (s.lo.1 - hi.1).max(lo.1 - s.hi.1).max(0);
            let near = dx.max(dz) - 1;
            let off = near - s.half;
            let low = s.floor_lo.add(if off > 0 {
                rise(Fx::from_raw(off.min(i32::MAX as i64) as i32))
            } else {
                Fx::ZERO
            });
            let hold = s
                .floor_hi
                .sub(Fx::from_raw(off.clamp(0, i32::MAX as i64) as i32).mul(BANK));
            // The farthest the ground's own distance to it can be: to
            // either end, and the nearest point's rounding.
            let slack = ((s.b.0 - s.a.0).abs() + (s.b.1 - s.a.1).abs()) / Fx::ONE.raw() as i64 + 3;
            let far = reach(s.a).min(reach(s.b)) + slack;
            let far_off = far - s.ha.min(s.hb).raw() as i64;
            let far_ground = s
                .floor_hi
                .add(rise(Fx::from_raw(far_off.clamp(0, i32::MAX as i64) as i32)));
            let far_hold = s
                .floor_lo
                .sub(Fx::from_raw(far_off.clamp(0, i32::MAX as i64) as i32).mul(BANK));
            ground = ground.min(far_ground);
            if s.path && s.water.is_none() {
                trail = trail.min(far_ground);
                path = path.min(far.min(i32::MAX as i64));
                fill = fill.max(far_hold);
            }
            bounds.push(Bound { near, low, hold });
        }
        let mut floor = SKY_HIGH;
        let mut seen = 0;
        for &k in list {
            let Some(s) = self.segs.get(k as usize) else {
                // Pads, and every one of them; a mound where it reaches.
                match (k as usize).checked_sub(self.segs.len() + self.pads.len()) {
                    Some(h) if !self.heaps[h].reaches(lo, hi) => {}
                    _ => out.push(k),
                }
                if let Some(p) = (k as usize)
                    .checked_sub(self.segs.len())
                    .and_then(|p| self.pads.get(p))
                {
                    // A rim rises from its feet, and nothing of it falls
                    // under them where it can be the ground.
                    let foot = p.rim.map_or(0, |(rim, _)| {
                        rim.foot.iter().copied().min().unwrap_or(0).min(0)
                    });
                    floor = floor.min(p.y.add(crate::arena::cm(foot)));
                }
                continue;
            };
            let b = &bounds[seen];
            seen += 1;
            let wet = s.water.is_some() && {
                let off = (b.near - s.half).clamp(0, i32::MAX as i64);
                rise(Fx::from_raw(off as i32)).raw() < s.wet_rise.raw()
            };
            let let_in = s.flood.raw() > DRY.raw() && {
                let off = (b.near - s.half).clamp(0, i32::MAX as i64);
                flooded(rise(Fx::from_raw(off as i32)), s.flood.sub(s.floor_lo))
            };
            let matters = wet
                || let_in
                || b.low.raw() <= ground.raw()
                || (s.path
                    && s.water.is_none()
                    && (b.low.raw() < trail.raw() || b.near < path || b.hold.raw() > fill.raw()));
            if matters {
                out.push(k);
                floor = floor.min(b.low);
            }
        }
        floor
    }

    /// The fine cell a map point is in, by index; none off the land.
    fn fine_cell(&self, x: Fx, z: Fx) -> Option<usize> {
        let (cx, cz) = (
            Self::fine(x.raw() as i64) - self.x0,
            Self::fine(z.raw() as i64) - self.z0,
        );
        (cx >= 0 && cz >= 0 && cx < self.w && cz < self.h).then(|| (cz * self.w + cx) as usize)
    }

    /// **Can there be water at a map point at all?** No where nothing that
    /// holds water reaches its cell, and there [`Land::sample`]'s `water` is
    /// `None`. One read, for whoever wants only the water: a sample is most
    /// of a frame's cost, and twelve blades asking their own path for water
    /// on dry ground were a third of a Reaver's (2026-12-23).
    pub fn may_be_wet(&self, x: Fx, z: Fx) -> bool {
        self.fine_cell(x, z).is_some_and(|c| self.known[c].wet)
    }

    /// The features near a map point, by index: ways' pieces first, then
    /// pads. With what is known of the cell, where the point is on the land.
    fn near(&self, x: Fx, z: Fx) -> (&[u16], Option<Known>) {
        let Some(c) = self.fine_cell(x, z) else {
            return (&[], None);
        };
        let list = &self.entries[self.starts[c] as usize..self.starts[c + 1] as usize];
        (list, Some(self.known[c]))
    }

    /// Is a map point on one of the pads -- a place with its own floor?
    pub fn on_pad(&self, x: Fx, z: Fx) -> Option<&Pad> {
        self.pads.iter().find(|p| {
            x.raw() >= p.lo.0.raw()
                && x.raw() <= p.hi.0.raw()
                && z.raw() >= p.lo.1.raw()
                && z.raw() <= p.hi.1.raw()
        })
    }

    /// **What the land is at a map point** (x, z).
    ///
    /// **Remembered**, as a creature's rig is (`monster::Monster::rig`): a
    /// sample is a pure function of the land and the point, and it is most
    /// of the cost of a body on the map -- every way, pad and rim near the
    /// point, and six octaves of noise. A frame asks the same points again
    /// and again: the feet, the step just taken, the four around them for
    /// the slope, for every fighter and stone, and a body standing still asks
    /// them every frame. A rollback asks every one of them again. So the
    /// last few thousand are kept, keyed on the land and the exact point,
    /// and the answer is exactly the one working it out would give: the
    /// memory cannot change what happens, only how long it takes.
    pub fn sample(&self, x: Fx, z: Fx) -> Sample {
        use std::cell::RefCell;
        const KEPT: usize = 4096;
        type Kept = Option<(u32, i32, i32, Sample)>;
        thread_local! {
            static SAMPLES: RefCell<[Kept; KEPT]> = const { RefCell::new([None; KEPT]) };
        }
        // **The high bits choose the slot.** The probes round a body are half
        // a metre apart, 2^15 raw: they differ only above bit 14, and a low
        // bits' remainder of a product puts all five of them in one slot, so
        // every one evicted the others (a herd of ten asked 105 times a frame
        // for what a few dozen points would answer). Folded and multiplied
        // again, the top twelve bits tell them apart. Where an answer is kept
        // changes nothing about what it is.
        let h = (x.raw() as u32).wrapping_mul(0x9E37_79B1)
            ^ (z.raw() as u32).wrapping_mul(0x85EB_CA77)
            ^ self.id.wrapping_mul(0xC2B2_AE35);
        let slot =
            ((h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D) >> (32 - KEPT.trailing_zeros())) as usize;
        let key = (self.id, x.raw(), z.raw());
        if let Some(s) = SAMPLES.with_borrow(|kept| match kept[slot] {
            Some((id, kx, kz, s)) if (id, kx, kz) == key => Some(s),
            _ => None,
        }) {
            return s;
        }
        let s = self.work_out(x, z);
        SAMPLES.with_borrow_mut(|kept| kept[slot] = Some((key.0, key.1, key.2, s)));
        s
    }

    /// [`Land::sample`], worked out.
    fn work_out(&self, x: Fx, z: Fx) -> Sample {
        self.work_out_with::<true>(x, z, true, true)
    }

    /// **The ground the Sleeper lies on** (`super::dragon`): the range carved
    /// round it, without its body -- for setting its horns' stone on. Not
    /// remembered: it is asked a handful of times, as the map is laid out.
    pub fn bare_height(&self, x: Fx, z: Fx) -> Fx {
        self.work_out_with::<true>(x, z, true, false).height
    }

    /// [`Land::sample`] with no Sleeper on it at all, neither carved nor
    /// lifted: for a tool that lays it out (`look`'s `sleeper` example). Not
    /// remembered.
    pub fn bare_sample(&self, x: Fx, z: Fx) -> Sample {
        self.work_out_with::<true>(x, z, false, false)
    }

    /// [`Land::sample`], worked out: with the range carved round the
    /// Sleeper or not, and with its body or not.
    /// `PRUNE` off, every piece near by is measured whether it can matter or
    /// not, which must come to the same (`tests`).
    fn work_out_with<const PRUNE: bool>(&self, x: Fx, z: Fx, carved: bool, body: bool) -> Sample {
        let (px, pz) = (x.raw() as i64, z.raw() as i64);
        let mut best = SKY_HIGH;
        let mut best_rise = SKY_HIGH;
        // How close the lowest feature's floor edge is, for a pad: noise
        // fades in off a pad's edge, so the ground meets its floor exactly.
        let mut by_pad: Option<Fx> = None;
        let mut path = SKY_HIGH;
        let mut water: Option<Fx> = None;
        let mut channel: Option<Fx> = None;
        // The slope of `water`'s surface here, and of the water ways whose
        // own width this is.
        let mut pitch = Fx::ZERO;
        let mut own = Fx::ZERO;
        // The highest any trodden way or pad holds the ground up to: its
        // floor on it, falling away off its edge as an embankment. What lets
        // a path climb above the valley it leaves, to a room on a rise.
        let mut fill = Fx::from_int(-10_000);
        // The same for raised rock alone (a steeper `Pad::bank`): flat, where it
        // stands, with no mound and no noise on it.
        let mut rock = Fx::from_int(-10_000);
        // The highest a rim holds the ground up to here, and the lowest a
        // trodden way would have it: the rim stands except where a path
        // comes through it.
        let mut held = Fx::from_int(-10_000);
        let mut trail = SKY_HIGH;
        // What the mounds add, summed.
        let mut raised = Fx::ZERO;
        let beyond = self.segs.len() + self.pads.len();
        let (near, known) = self.near(x, z);
        if let Some(known) = known.filter(|_| PRUNE) {
            // An embankment under the lowest the ground can be is none, and
            // where no rim asks after the trail there is none to find.
            fill = known.floor;
            if !known.rimmed {
                trail = Fx::from_int(-10_000);
            }
        }
        for &k in near {
            let k = k as usize;
            if k >= beyond {
                raised = raised.add(self.heaps[k - beyond].raise(px, pz));
            } else if k < self.segs.len() {
                let s = &self.segs[k];
                let measured = if PRUNE {
                    let so_far = (best, trail, path, fill, water);
                    let Some(measured) = self.cannot_matter(s, (px, pz), so_far) else {
                        continue;
                    };
                    measured
                } else {
                    None
                };
                let (t, d) = match measured {
                    Some((t, square)) => (t, far(square)),
                    None => s.nearest(px, pz),
                };
                let (floor, half) = s.across(t);
                let dry = s.path && s.water.is_none();
                if dry && d.raw() < path.raw() {
                    path = d;
                }
                if dry {
                    let off = d.sub(half).max(Fx::ZERO);
                    fill = fill.max(floor.sub(off.mul(BANK)));
                }
                // How far it has risen is two divisions, and the table says
                // nearly as much for nothing: it is never over the rise. So
                // where even the table's is no lower than the ground so far,
                // and above whatever water the piece has, the rest is as it
                // was.
                let edge = d.sub(half);
                if PRUNE && edge.raw() > 0 {
                    let up = self.rises[((edge.raw() >> RISE_SHIFT) as usize).min(RISE_STEPS - 1)];
                    let low = floor.add(up);
                    let lowest = low.raw() < best.raw() || (dry && low.raw() < trail.raw());
                    let wets = s.water.is_some() && up.raw() < s.wet_rise.raw();
                    let floods = s.flood.raw() > DRY.raw()
                        && water.is_none_or(|w| s.flood.raw() > w.raw())
                        && flooded(up, s.flood.sub(floor));
                    if !(lowest || wets || floods) {
                        continue;
                    }
                }
                let r = rise(edge);
                let h = floor.add(r);
                if h.raw() < best.raw() {
                    best = h;
                    best_rise = r;
                    by_pad = None;
                }
                if dry && h.raw() < trail.raw() {
                    trail = h;
                }
                if s.flood.raw() > DRY.raw()
                    && flooded(r, s.flood.sub(floor))
                    && water.is_none_or(|w| s.flood.raw() > w.raw())
                {
                    water = Some(s.flood);
                    // Water let into a cut lies level.
                    pitch = Fx::ZERO;
                }
                if let Some(depth) = s.water {
                    if d.raw() <= half.raw() {
                        own = own.max(s.pitch_at(t));
                    }
                    // Over the way's width `r` is nought; past it, up
                    // the bank while that is still under the surface.
                    if r.raw() < s.wet_rise.raw() {
                        let surface = floor.add(depth);
                        if water.is_none_or(|w| surface.raw() > w.raw()) {
                            water = Some(surface);
                            pitch = s.pitch_at(t);
                        } else if water == Some(surface) {
                            // Two that meet at one height: the gentler.
                            pitch = pitch.min(s.pitch_at(t));
                        }
                        if d.raw() <= half.raw() && channel.is_none_or(|w| surface.raw() > w.raw())
                        {
                            channel = Some(surface);
                        }
                    }
                }
            } else {
                let p = &self.pads[k - self.segs.len()];
                let dx = p.lo.0.sub(x).max(x.sub(p.hi.0)).max(Fx::ZERO);
                let dz = p.lo.1.sub(z).max(z.sub(p.hi.1)).max(Fx::ZERO);
                // **A raised rock's reach is short** (`Pad::bank` over the
                // walkable [`BANK`]): past [`ROCK_REACH`] its cliffs and its
                // foot are not in the land's answer, and it is not asked.
                if p.bank.raw() > BANK.raw() && dx.max(dz).raw() > ROCK_REACH.raw() {
                    continue;
                }
                let d = crate::math::wide_len(V3::new(dx, Fx::ZERO, dz));
                let r = match &p.rim {
                    Some((rim, at)) => {
                        let (lx, lz) = (x.sub(at.0), z.sub(at.1));
                        // The rim's noise here, worked out at most once
                        // however many distances it is asked at.
                        let mut grain = None;
                        let mut grain_here = || *grain.get_or_insert_with(|| rim.grain(lx, lz));
                        let out = rim.out_of(lx, lz);
                        let to_door = crate::math::wide_len(V3::new(
                            x.sub(p.door.0),
                            Fx::ZERO,
                            z.sub(p.door.1),
                        ));
                        // A raised room's ledge: its floor's height round
                        // its door, through the bank -- the bank's own ground
                        // and the rim it holds up over the valley alike.
                        let ledge = p.ledge && to_door.raw() < ledge_reach(rim).raw();
                        let r = match out {
                            Some(_) if ledge => Fx::ZERO,
                            Some((d, foot)) => foot.add(rim.rise_with(d, grain_here())),
                            None => Fx::ZERO,
                        };
                        // Held up for its bank and a little past its
                        // crest, then falling away to whatever is round it.
                        let band = rim.run().add(crate::arena::rim::HELD);
                        let up = if d.raw() <= band.raw() {
                            r
                        } else {
                            let foot = out.map_or_else(|| rim.foot_at(lx, lz), |(_, foot)| foot);
                            let crest = foot.add(rim.rise_with(band, grain_here()));
                            crest.sub(d.sub(band).mul(FALL))
                        };
                        // Only its own path, at its own door, cuts it.
                        let up = if ledge { up.min(Fx::ZERO) } else { up };
                        let up = p.y.add(up);
                        // A trodden way cuts a room's rim at its door; a
                        // raised room's is cut by its ledge alone.
                        let up = if to_door.raw() < DOORWAY.raw() && !p.ledge {
                            up.min(trail)
                        } else {
                            up
                        };
                        held = held.max(up);
                        r
                    }
                    None => rise(d),
                };
                let h = p.y.add(r);
                if h.raw() < best.raw() {
                    best = h;
                    best_rise = r;
                    by_pad = Some(d);
                }
                if !p.ledge {
                    let held = p.y.sub(d.mul(p.bank));
                    fill = fill.max(held);
                    if p.bank.raw() > BANK.raw() {
                        rock = rock.max(held);
                    }
                }
            }
        }
        let flat = rock.raw() > best.raw() && rock.raw() == fill.raw();
        if fill.raw() > best.raw() {
            best = fill;
            best_rise = Fx::ZERO;
        }
        // A rim stands over the valley round it, but its path cuts it.
        let rimmed = held.raw() > best.raw();
        if rimmed {
            best = held;
            best_rise = Fx::ZERO;
        }
        // The mounds stand on whatever the ground came to, rim and all.
        best = best.add(if flat { Fx::ZERO } else { raised });
        // The Sleeper (`super::dragon`): the range carved down round it into
        // a hollow, and its body lying in the hollow -- under the land's
        // noise and crags like the rest of the mountain, though gentler.
        let here = super::dragon::here(x, z, best_rise);
        let carve = if carved { here.carve } else { Fx::ZERO };
        if carve.raw() > 0 && best.raw() > here.carve_to.raw() {
            best = best.sub(best.sub(here.carve_to).mul(carve));
        }
        let slept = if body { here.lift } else { Fx::ZERO };
        best = best.add(slept);
        best_rise = best_rise.add(slept);
        // A hand's breadth on a floor, metres up a mountainside.
        let amp = NOISE_FLOOR.add(best_rise.min(NOISE_TOP).mul(NOISE_PER_RISE));
        // The hollow's floor lies smooth, so the body in it stands out.
        let amp = amp.mul(Fx::ONE.sub(carve.mul(Fx::ratio(4, 5))));
        let amp = match by_pad {
            // A rim carries its own noise.
            _ if rimmed || flat => Fx::ZERO,
            Some(d) => amp.mul(d.div(Fx::from_int(6)).min(Fx::ONE)),
            None => amp,
        };
        // Up a mountainside, crests: a ridged noise -- the folds where two
        // faces meet stand out -- growing with the height of the mountain.
        let crag = if best_rise.raw() > Fx::from_int(6).raw() {
            let r = Fx::ONE.sub(value(x, z, 29, 4).abs());
            r.mul(r).mul(
                best_rise
                    .sub(Fx::from_int(6))
                    .min(Fx::from_int(80))
                    .mul(Fx::ratio(1, 5)),
            )
        } else {
            Fx::ZERO
        };
        // Its body and its hollow are smoother than the range round them:
        // the crags fade out across the hollow, so its shape is there to be
        // found from the High Plane.
        let smooth = Fx::ONE
            .sub(slept.div(Fx::from_int(24)).min(Fx::ratio(1, 2)))
            .mul(Fx::ONE.sub(carve));
        let height = best.add(noise(x, z).mul(amp)).add(crag.mul(smooth));
        let water = water.filter(|w| height.raw() < w.raw());
        Sample {
            height,
            rise: best_rise,
            path,
            water,
            pitch: if water.is_some() {
                pitch.max(own)
            } else {
                Fx::ZERO
            },
            channel: channel.filter(|w| height.raw() < w.raw()),
        }
    }

    /// The ground's height at a map point.
    pub fn height(&self, x: Fx, z: Fx) -> Fx {
        self.sample(x, z).height
    }

    /// **How steep the ground is** at a map point: the larger of its rises
    /// across half a metre either way, as a slope.
    pub fn steepness(&self, x: Fx, z: Fx) -> Fx {
        let e = Fx::ratio(1, 2);
        let h = |x: Fx, z: Fx| self.height(x, z);
        let gx = h(x.add(e), z).sub(h(x.sub(e), z)).abs();
        let gz = h(x, z.add(e)).sub(h(x, z.sub(e))).abs();
        gx.max(gz)
    }

    /// The ways' pieces, for a renderer or a tool: from, to, and whether
    /// water lies along it.
    pub fn pieces(&self) -> impl Iterator<Item = (V3, V3, bool)> + '_ {
        self.segs.iter().map(|s| {
            (
                V3::new(Fx::from_raw(s.a.0 as i32), s.ya, Fx::from_raw(s.a.1 as i32)),
                V3::new(Fx::from_raw(s.b.0 as i32), s.yb, Fx::from_raw(s.b.1 as i32)),
                s.water.is_some(),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A mound is never ruled out of a box it raises**, round or long.
    #[test]
    fn a_mound_is_never_ruled_out_where_it_raises() {
        let mut seed = 11u64;
        let mut roll = move |span: i64| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 20) as i64 % span
        };
        let mut raised = 0;
        for _ in 0..2_000 {
            let mut v = |span: i64| roll(span) as i32;
            let m = ridge(
                (v(8_000), v(8_000)),
                (v(8_000), v(8_000)),
                (1 + v(3_000), 1 + v(3_000)),
                (1 + v(2_000), 1 + v(2_000)),
            );
            let heap = Heap::of(&m);
            let (lo, hi) = heap.bounds();
            for _ in 0..200 {
                let p = (lo.0 + roll(hi.0 - lo.0), lo.1 + roll(hi.1 - lo.1));
                if heap.raise(p.0, p.1) == Fx::ZERO {
                    continue;
                }
                raised += 1;
                // Boxes holding the point, down to the point itself.
                for side in [0, 1 << 16, (CELL_M << 16) / FINE - 1] {
                    let from = (p.0 - roll(side + 1), p.1 - roll(side + 1));
                    let to = (from.0 + side, from.1 + side);
                    assert!(heap.reaches(from, to), "{m:?} at {p:?}, side {side}");
                }
            }
        }
        assert!(raised > 100_000, "{raised}");
    }

    /// **A piece passed over is a piece that changes nothing**: the land at
    /// points all over both maps, and close about every way, worked out with
    /// the pieces that cannot matter left out and with every one measured.
    #[test]
    fn leaving_out_what_cannot_matter_changes_nothing() {
        let mut seed = 7u64;
        let mut roll = move |span: i64| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 20) as i64 % span
        };
        for atlas in [crate::atlas::underfall(), crate::atlas::valley()] {
            let land = atlas.land.as_ref().expect("a map with land");
            let mut asked = 0u32;
            let mut same = |px: i64, pz: i64| {
                let on = |v: i64| i32::try_from(v).ok().map(Fx::from_raw);
                let (Some(x), Some(z)) = (on(px), on(pz)) else {
                    return;
                };
                let (a, b) = (
                    land.work_out_with::<true>(x, z, true, true),
                    land.work_out_with::<false>(x, z, true, true),
                );
                assert_eq!(
                    (a.height, a.rise, a.path, a.water, a.pitch, a.channel),
                    (b.height, b.rise, b.path, b.water, b.pitch, b.channel),
                    "at {x:?}, {z:?}"
                );
                for &k in land.near(x, z).0 {
                    if let Some(s) = land.segs.get(k as usize) {
                        let d = s.nearest(px, pz).1.raw() as i64;
                        assert!(s.at_least(px, pz) <= d, "nearer than it is at {x:?}, {z:?}");
                    }
                }
                asked += 1;
            };
            let (lo, hi) = ((atlas.lo.0, atlas.lo.1), (atlas.hi.0, atlas.hi.1));
            let wide = |a: Fx, b: Fx| b.raw() as i64 - a.raw() as i64;
            for _ in 0..200_000 {
                same(
                    lo.0.raw() as i64 + roll(wide(lo.0, hi.0)),
                    lo.1.raw() as i64 + roll(wide(lo.1, hi.1)),
                );
            }
            for s in &land.segs {
                // The ends and the middle themselves, where pieces tie.
                for (x, z) in [s.a, s.b, ((s.a.0 + s.b.0) / 2, (s.a.1 + s.b.1) / 2)] {
                    same(x, z);
                }
                for k in 0..200i64 {
                    let t = roll(1 << 16);
                    let round = [1i64 << 16, 1 << 19, 1 << 22][(k % 3) as usize];
                    let on = |a: i64, b: i64| a + (((b - a) * t) >> 16);
                    same(
                        on(s.a.0, s.b.0) + roll(2 * round) - round,
                        on(s.a.1, s.b.1) + roll(2 * round) - round,
                    );
                }
            }
            // About every door, where a rim asks after the trail.
            for p in &land.pads {
                for _ in 0..2_000 {
                    let round = 24i64 << 16;
                    same(
                        p.door.0.raw() as i64 + roll(2 * round) - round,
                        p.door.1.raw() as i64 + roll(2 * round) - round,
                    );
                }
            }
            assert!(asked > 200_000, "{asked} points");
        }
    }
}
