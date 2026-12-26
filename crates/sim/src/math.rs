//! Vector math over fixed point.

use crate::fixed::{Fx, cos_turns, sin_turns};

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Hash)]
pub struct V3 {
    pub x: Fx,
    pub y: Fx,
    pub z: Fx,
}

impl V3 {
    pub const ZERO: V3 = V3 {
        x: Fx::ZERO,
        y: Fx::ZERO,
        z: Fx::ZERO,
    };

    /// Straight up: the floor's normal.
    pub const Y: V3 = V3 {
        x: Fx::ZERO,
        y: Fx::ONE,
        z: Fx::ZERO,
    };

    pub const fn new(x: Fx, y: Fx, z: Fx) -> V3 {
        V3 { x, y, z }
    }

    pub const fn add(self, o: V3) -> V3 {
        V3::new(self.x.add(o.x), self.y.add(o.y), self.z.add(o.z))
    }

    pub const fn sub(self, o: V3) -> V3 {
        V3::new(self.x.sub(o.x), self.y.sub(o.y), self.z.sub(o.z))
    }

    pub const fn scale(self, s: Fx) -> V3 {
        V3::new(self.x.mul(s), self.y.mul(s), self.z.mul(s))
    }

    pub const fn dot(self, o: V3) -> Fx {
        self.x.mul(o.x).add(self.y.mul(o.y)).add(self.z.mul(o.z))
    }

    /// The vector square to both `self` and `o`, right-handed.
    pub const fn cross(self, o: V3) -> V3 {
        V3::new(
            self.y.mul(o.z).sub(self.z.mul(o.y)),
            self.z.mul(o.x).sub(self.x.mul(o.z)),
            self.x.mul(o.y).sub(self.y.mul(o.x)),
        )
    }

    pub const fn len_sq(self) -> Fx {
        self.dot(self)
    }

    /// The length, worked out in 64 bits so that it is right past 181 m,
    /// where the squares no longer fit an `Fx`. Each square is rounded
    /// exactly as `Fx::mul` rounds it, so under 181 m it is the same number
    /// as `len_sq().sqrt()` always gave.
    pub const fn len(self) -> Fx {
        Fx::sqrt_raw(sq_raw(self.x) + sq_raw(self.y) + sq_raw(self.z))
    }

    /// Zero-length input returns zero rather than NaN-equivalent nonsense.
    pub const fn normalized(self) -> V3 {
        let l = self.len();
        if l.raw() == 0 {
            V3::ZERO
        } else {
            V3::new(self.x.div(l), self.y.div(l), self.z.div(l))
        }
    }

    /// Unit vector in the horizontal plane for an angle in turns.
    ///
    /// The convention for the whole game: an angle of zero looks down positive
    /// X, and increasing angle swings toward positive Z. The renderer places
    /// the camera with the same convention, which is what makes "forward" mean
    /// the same thing to the simulation and to the player's eyes.
    pub fn from_turns(turns: Fx) -> V3 {
        V3::new(cos_turns(turns), Fx::ZERO, sin_turns(turns))
    }

    /// Horizontal plane only. Most gameplay distance checks want this.
    ///
    /// Right at any distance the map has (the valley is 1.5 km across): the
    /// squares are summed in 64 bits, each rounded as `Fx::mul` rounds it,
    /// so under 181 m it is the number it always was.
    pub const fn flat_len(self) -> Fx {
        Fx::sqrt_raw(sq_raw(self.x) + sq_raw(self.z))
    }
}

/// `x * x` in 16.16, as `Fx::mul` makes it, but not clipped to `Fx::MAX`.
const fn sq_raw(x: Fx) -> i64 {
    (x.raw() as i64 * x.raw() as i64) >> 16
}

/// Distance along a ray to an upright cylinder standing on its base, or
/// `None` if the ray misses it.
///
/// `dir` is a **unit** vector, so the answer is in metres. Both end caps are
/// tested as well as the curved side: a cylinder without caps is a tube, and a
/// shot aimed down the axis of one would pass straight through it.
///
/// This is the shape almost everything in the game actually is -- a fighter, a
/// stone, a slab of a fire pillar -- so one function serves the aim resolver
/// and the Elementalist's beam alike. It replaced a flat, height-free version,
/// which is the whole reason a shot aimed above the horizon used to read the
/// terrain as though it had been fired along the floor.
///
/// A ray starting inside the cylinder reports the distance to where it leaves,
/// which is a hit -- point blank is still contact.
pub fn ray_hits_cylinder(from: V3, dir: V3, base: V3, radius: Fx, height: Fx) -> Option<Fx> {
    if height.raw() <= 0 || radius.raw() <= 0 {
        return None;
    }
    let top = base.y.add(height);
    let ox = from.x.sub(base.x);
    let oz = from.z.sub(base.z);
    let mut best: Option<Fx> = None;
    let mut keep = |d: Fx| {
        if d.raw() >= 0 && best.is_none_or(|b| d.raw() < b.raw()) {
            best = Some(d);
        }
    };

    // The curved side. `a` is zero looking straight up or down, where there is
    // no side to hit and the caps are the whole answer.
    let a = dir.x.mul(dir.x).add(dir.z.mul(dir.z));
    if a.raw() > 0 {
        let half_b = ox.mul(dir.x).add(oz.mul(dir.z));
        let c = ox.mul(ox).add(oz.mul(oz)).sub(radius.mul(radius));
        let disc = half_b.mul(half_b).sub(a.mul(c));
        if disc.raw() >= 0 {
            let root = disc.sqrt();
            for d in [half_b.neg().sub(root).div(a), half_b.neg().add(root).div(a)] {
                let y = from.y.add(dir.y.mul(d));
                if y.raw() >= base.y.raw() && y.raw() <= top.raw() {
                    keep(d);
                }
            }
        }
    }

    // The caps.
    if dir.y.raw() != 0 {
        for face in [base.y, top] {
            let d = face.sub(from.y).div(dir.y);
            if d.raw() < 0 {
                continue;
            }
            let x = ox.add(dir.x.mul(d));
            let z = oz.add(dir.z.mul(d));
            if x.mul(x).add(z.mul(z)).raw() <= radius.mul(radius).raw() {
                keep(d);
            }
        }
    }
    best
}

/// Distance along a ray to an axis-aligned box, or `None` if it misses.
///
/// Slab method: the ray is inside the box over the intersection of the three
/// per-axis intervals it is inside each slab for. `dir` is a unit vector, so
/// the answer is in metres.
pub fn ray_hits_box(from: V3, dir: V3, min: V3, max: V3) -> Option<Fx> {
    let mut near = Fx::ZERO;
    let mut far = Fx::MAX;
    for axis in 0..3 {
        let o = component(from, axis);
        let d = component(dir, axis);
        let lo = component(min, axis);
        let hi = component(max, axis);
        if d.raw() == 0 {
            // Parallel to this pair of faces: either always between them or
            // never. Checked by hand because dividing by zero saturates, which
            // would read as "always".
            if o.raw() < lo.raw() || o.raw() > hi.raw() {
                return None;
            }
            continue;
        }
        let a = lo.sub(o).div(d);
        let b = hi.sub(o).div(d);
        let (enter, leave) = if a.raw() <= b.raw() { (a, b) } else { (b, a) };
        near = near.max(enter);
        far = far.min(leave);
        if near.raw() > far.raw() {
            return None;
        }
    }
    Some(near)
}

/// **Distance along a ray to a solid of the arena**, whatever its shape
/// (`arena::Shape`), grown by `fat` all round -- the travelling thing's girth,
/// or zero. `None` if it misses; zero if the ray starts inside, as a box has
/// always answered.
pub fn ray_hits_solid(from: V3, dir: V3, s: &crate::arena::Solid, fat: Fx) -> Option<Fx> {
    use crate::arena::Shape;
    let grow = V3::new(fat, fat, fat);
    match s.shape {
        Shape::Box => ray_hits_box(from, dir, s.min.sub(grow), s.max.add(grow)),
        Shape::Round {
            bottom,
            top,
            hollow,
        } => {
            let (x, z) = s.middle();
            let span = (s.min.y.sub(fat), s.max.y.add(fat));
            let outer = (bottom.add(fat), top.add(fat));
            if hollow.raw() <= 0 {
                return ray_hits_round(from, dir, (x, z), span, outer);
            }
            ray_hits_ring(
                from,
                dir,
                (x, z),
                span,
                outer,
                hollow.sub(fat).max(Fx::ZERO),
            )
        }
        // **A deck is a turned box sheared**: taken into its own frame, and
        // its plane's slope taken off the heights, a ray is a ray still.
        Shape::Deck {
            cos,
            sin,
            half,
            half_wide,
            pitch,
            roll,
        } => {
            let (half, half_wide, pitch, roll) =
                crate::arena::Shape::deck_sizes(half, half_wide, pitch, roll);
            let (x, z) = s.middle();
            let (ox, oz) = (from.x.sub(x), from.z.sub(z));
            let (lx, lz) = (ox.mul(cos).add(oz.mul(sin)), oz.mul(cos).sub(ox.mul(sin)));
            let (dx, dz) = (
                dir.x.mul(cos).add(dir.z.mul(sin)),
                dir.z.mul(cos).sub(dir.x.mul(sin)),
            );
            let lean = pitch.abs().mul(half).add(roll.abs().mul(half_wide));
            let o = V3::new(lx, from.y.sub(pitch.mul(lx)).sub(roll.mul(lz)), lz);
            let d = V3::new(dx, dir.y.sub(pitch.mul(dx)).sub(roll.mul(dz)), dz);
            let (hx, hz) = (half.add(fat), half_wide.add(fat));
            ray_hits_box(
                o,
                d,
                V3::new(hx.neg(), s.min.y.sub(fat), hz.neg()),
                V3::new(hx, s.max.y.sub(lean).add(fat), hz),
            )
        }
        Shape::Turned {
            half,
            half_wide,
            cos,
            sin,
        } => {
            let (x, z) = s.middle();
            let (ox, oz) = (from.x.sub(x), from.z.sub(z));
            let o = V3::new(
                ox.mul(cos).add(oz.mul(sin)),
                from.y,
                oz.mul(cos).sub(ox.mul(sin)),
            );
            let d = V3::new(
                dir.x.mul(cos).add(dir.z.mul(sin)),
                dir.y,
                dir.z.mul(cos).sub(dir.x.mul(sin)),
            );
            let (hx, hz) = (half.add(fat), half_wide.add(fat));
            ray_hits_box(
                o,
                d,
                V3::new(hx.neg(), s.min.y.sub(fat), hz.neg()),
                V3::new(hx, s.max.y.add(fat), hz),
            )
        }
    }
}

/// **Does this solid leave a body's lines alone?** Each of `offsets` carried
/// from `a` to `b` -- the few straight lines that stand for a body going that
/// way -- clear of `s`. What a catch asks of one solid after another
/// (`crate::catch`), with its own box asked first.
pub fn lines_miss(a: V3, b: V3, offsets: &[V3], s: &crate::arena::Solid) -> bool {
    let d = b.sub(a);
    let far = wide_len(d);
    if far.raw() <= 0 {
        return true;
    }
    let dir = d.scale(Fx::ONE.div(far));
    offsets.iter().all(|&off| {
        let from = a.add(off);
        let (lo, hi) = segment_box(from, b.add(off), Fx::ZERO);
        !solid_in_box(s, lo, hi)
            || ray_hits_solid(from, dir, s, Fx::ZERO).is_none_or(|at| at.raw() >= far.raw())
    })
}

/// **The box that holds a segment**, grown by `skin` all round: the coarse
/// test a line makes before it asks a solid anything. A solid whose own box
/// stands clear of it ([`solid_in_box`]) cannot be on the line, whatever its
/// shape, since a round or turned shape stands inside its box.
pub fn segment_box(a: V3, b: V3, skin: Fx) -> (V3, V3) {
    let s = V3::new(skin, skin, skin);
    (
        V3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)).sub(s),
        V3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)).add(s),
    )
}

/// Whether a solid's box overlaps `lo..hi` ([`segment_box`]): six compares,
/// asked before [`ray_hits_solid`]'s own arithmetic, which for a trunk or a
/// branch is a conic or a turn and is the dearest thing a long line does.
pub fn solid_in_box(s: &crate::arena::Solid, lo: V3, hi: V3) -> bool {
    s.max.x.raw() >= lo.x.raw()
        && s.min.x.raw() <= hi.x.raw()
        && s.max.z.raw() >= lo.z.raw()
        && s.min.z.raw() <= hi.z.raw()
        && s.max.y.raw() >= lo.y.raw()
        && s.min.y.raw() <= hi.y.raw()
}

/// **Distance along a ray to an upright round solid** -- a cone's frustum
/// standing on the floor plane, centred on `at` (x, z), between heights
/// `span`, `radii.0` across at the bottom and `radii.1` at the top; a
/// cylinder when they are equal. `dir` is a unit vector. Zero if the ray
/// starts inside, `None` if it misses.
///
/// Worked in 128-bit integers on the raw fixed-point values: a trunk forty
/// metres across seen from two hundred metres away squares numbers 16.16
/// cannot hold, and integers give the same answer on every machine.
pub fn ray_hits_round(
    from: V3,
    dir: V3,
    at: (Fx, Fx),
    span: (Fx, Fx),
    radii: (Fx, Fx),
) -> Option<Fx> {
    const S: i128 = 1 << 16;
    let (y0, y1) = (span.0.raw() as i128, span.1.raw() as i128);
    let (r0, r1) = (radii.0.raw() as i128, radii.1.raw() as i128);
    let h = y1 - y0;
    if h <= 0 || (r0 <= 0 && r1 <= 0) {
        return None;
    }
    let ox = from.x.raw() as i128 - at.0.raw() as i128;
    let oz = from.z.raw() as i128 - at.1.raw() as i128;
    let oy = from.y.raw() as i128;
    let (dx, dy, dz) = (
        dir.x.raw() as i128,
        dir.y.raw() as i128,
        dir.z.raw() as i128,
    );
    let radius_at = |y: i128| r0 + (r1 - r0) * (y - y0) / h;

    // Inside already: point blank.
    if oy >= y0 && oy <= y1 {
        let r = radius_at(oy);
        if r > 0 && ox * ox + oz * oz <= r * r {
            return Some(Fx::ZERO);
        }
    }

    let mut best: Option<i128> = None;
    let mut keep = |t: i128| {
        if t >= 0 && best.is_none_or(|b| t < b) {
            best = Some(t);
        }
    };
    let y_at = |t: i128| oy + dy * t / S;

    // The side: |o + t d|_flat = r(o.y + t d.y), squared.
    let ry = r0 + (r1 - r0) * (oy - y0) / h;
    let dr = (r1 - r0) * dy / h;
    let a = dx * dx + dz * dz - dr * dr;
    let half_b = ox * dx + oz * dz - ry * dr;
    let c = ox * ox + oz * oz - ry * ry;
    let side = |t: i128| {
        let y = y_at(t);
        y >= y0 && y <= y1 && radius_at(y) >= 0
    };
    if a != 0 {
        let disc = half_b * half_b - a * c;
        if disc >= 0 {
            let root = isqrt_wide(disc as u128) as i128;
            for num in [-half_b - root, -half_b + root] {
                let t = num * S / a;
                if side(t) {
                    keep(t);
                }
            }
        }
    } else if half_b != 0 {
        let t = -c * S / (2 * half_b);
        if side(t) {
            keep(t);
        }
    }

    // The caps.
    if dy != 0 {
        for (face, r) in [(y0, r0), (y1, r1)] {
            let t = (face - oy) * S / dy;
            if t < 0 || r <= 0 {
                continue;
            }
            let x = ox + dx * t / S;
            let z = oz + dz * t / S;
            if x * x + z * z <= r * r {
                keep(t);
            }
        }
    }
    best.map(|t| Fx::from_raw(t.min(i32::MAX as i128) as i32))
}

/// **Distance along a ray to a round solid with a hole down its middle**
/// ([`ray_hits_round`] less an upright cylinder `hollow` across): the first
/// point of the ray that is in the outer shape and not in the hole. Its
/// candidates are where the ray meets the outer shape, the hole's wall and
/// the two caps; each is kept only if the ring is really there.
pub fn ray_hits_ring(
    from: V3,
    dir: V3,
    at: (Fx, Fx),
    span: (Fx, Fx),
    radii: (Fx, Fx),
    hollow: Fx,
) -> Option<Fx> {
    const S: i128 = 1 << 16;
    let (y0, y1) = (span.0.raw() as i128, span.1.raw() as i128);
    let (r0, r1) = (radii.0.raw() as i128, radii.1.raw() as i128);
    let h = y1 - y0;
    let hole = hollow.raw() as i128;
    if h <= 0 {
        return None;
    }
    let ox = from.x.raw() as i128 - at.0.raw() as i128;
    let oz = from.z.raw() as i128 - at.1.raw() as i128;
    let oy = from.y.raw() as i128;
    let (dx, dy, dz) = (
        dir.x.raw() as i128,
        dir.y.raw() as i128,
        dir.z.raw() as i128,
    );
    let radius_at = |y: i128| r0 + (r1 - r0) * (y.clamp(y0, y1) - y0) / h;
    // Is the point `t` along the ray in the ring, with a hair of slack?
    let slack = 64;
    let solid = |t: i128| {
        let (x, y, z) = (ox + dx * t / S, oy + dy * t / S, oz + dz * t / S);
        if y < y0 - slack || y > y1 + slack {
            return false;
        }
        let d2 = x * x + z * z;
        let r = radius_at(y) + slack;
        let inner = (hole - slack).max(0);
        d2 <= r * r && d2 >= inner * inner
    };
    let inside = {
        let d2 = ox * ox + oz * oz;
        oy >= y0 && oy <= y1 && d2 > hole * hole && {
            let r = radius_at(oy);
            d2 <= r * r
        }
    };
    if inside {
        return Some(Fx::ZERO);
    }
    let mut best: Option<i128> = None;
    let mut keep = |t: i128| {
        if t >= 0 && best.is_none_or(|b| t < b) && solid(t) {
            best = Some(t);
        }
    };
    // The outer shape: every way in, the hole's mouth included.
    if let Some(t) = ray_hits_round(from, dir, at, span, radii) {
        keep(t.raw() as i128);
    }
    // The hole's wall, from inside it.
    let a = dx * dx + dz * dz;
    if a > 0 {
        let half_b = ox * dx + oz * dz;
        let c = ox * ox + oz * oz - hole * hole;
        let disc = half_b * half_b - a * c;
        if disc >= 0 {
            let root = isqrt_wide(disc as u128) as i128;
            for num in [-half_b - root, -half_b + root] {
                keep(num * S / a);
            }
        }
    }
    // The caps, round the hole.
    if dy != 0 {
        for face in [y0, y1] {
            keep((face - oy) * S / dy);
        }
    }
    best.map(|t| Fx::from_raw(t.min(i32::MAX as i128) as i32))
}

/// The integer square root of a 128-bit number, digit by digit: exact, and a
/// fixed amount of work whatever the number.
pub fn isqrt_wide(n: u128) -> u128 {
    // What fits in a word is rooted in one: the same floor of the root, a
    // division or three where the bits below are sixty rounds of 128.
    if let Ok(n) = u64::try_from(n) {
        return crate::fixed::floor_sqrt(n) as u128;
    }
    let mut rem = n;
    let mut root: u128 = 0;
    let mut bit: u128 = 1 << 126;
    while bit > rem {
        bit >>= 2;
    }
    while bit != 0 {
        if rem >= root + bit {
            rem -= root + bit;
            root = (root >> 1) + bit;
        } else {
            root >>= 1;
        }
        bit >>= 2;
    }
    root
}

fn component(v: V3, axis: usize) -> Fx {
    match axis {
        0 => v.x,
        1 => v.y,
        _ => v.z,
    }
}

/// The closest distance between two line segments.
///
/// This is what a capsule hit test is: an attack is a line with a thickness and
/// a body is a line with a thickness, and they touch when the gap between the
/// two lines is less than the two thicknesses added together. Everything the
/// Champion swings is tested with it, which is what lets a hammer brought down
/// on somebody miss a fighter standing behind them and catch one crouching in
/// front.
///
/// The standard clamped solve, and worth reading once because the clamping is
/// the whole of it. Two infinite lines have exactly one closest pair, found by
/// solving a two-by-two system; two *segments* may have that pair off either
/// end, in which case the answer is on an endpoint and the remaining parameter
/// has to be re-solved against it. Degenerate cases -- a zero-length segment,
/// two parallel ones -- fall out of the same branches rather than needing their
/// own.
///
/// Fixed point throughout. The products here are bounded by a four-metre weapon
/// and a twenty-eight metre arena, which is comfortably inside what 16.16 holds,
/// and a division by a near-zero denominator saturates into a parameter that is
/// then clamped -- so the parallel case is safe rather than special.
pub fn segment_gap(a0: V3, a1: V3, b0: V3, b1: V3) -> Fx {
    segment_closest(a0, a1, b0, b1).2
}

/// [`segment_gap`], with where along each segment the closest pair sits: the
/// share of the way along the first and along the second, and the gap.
pub fn segment_closest(a0: V3, a1: V3, b0: V3, b1: V3) -> (Fx, Fx, Fx) {
    let d1 = a1.sub(a0);
    let d2 = b1.sub(b0);
    let r = a0.sub(b0);
    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);
    let tiny = Fx::from_raw(4);
    let unit = |v: Fx| v.clamp(Fx::ZERO, Fx::ONE);

    let (s, t) = if a.raw() <= tiny.raw() && e.raw() <= tiny.raw() {
        (Fx::ZERO, Fx::ZERO)
    } else if a.raw() <= tiny.raw() {
        (Fx::ZERO, unit(f.div(e)))
    } else {
        let c = d1.dot(r);
        if e.raw() <= tiny.raw() {
            (unit(c.neg().div(a)), Fx::ZERO)
        } else {
            let b = d1.dot(d2);
            let denom = a.mul(e).sub(b.mul(b));
            let s = if denom.raw() != 0 {
                unit(b.mul(f).sub(c.mul(e)).div(denom))
            } else {
                Fx::ZERO
            };
            let t = b.mul(s).add(f).div(e);
            if t.raw() < 0 {
                (unit(c.neg().div(a)), Fx::ZERO)
            } else if t.raw() > Fx::ONE.raw() {
                (unit(b.sub(c).div(a)), Fx::ONE)
            } else {
                (s, t)
            }
        }
    };
    (s, t, big_len(a0.add(d1.scale(s)).sub(b0.add(d2.scale(t)))))
}

/// **A ray against a capsule**: a segment from `a` to `b`, thickened by
/// `radius`. How far along the ray it first touches, or `None` if it does
/// not within `far`.
///
/// Solved as the closest approach of two segments and then backed off along
/// the ray by the depth of the chord at that approach -- exact for a ray
/// that meets the capsule's middle, and a hair late for one that grazes an
/// end cap, which is the order of a fire's own flicker. What the Elementalist's
/// Fire carpet is tested as when a shot flies down it.
pub fn ray_hits_capsule(from: V3, dir: V3, far: Fx, a: V3, b: V3, radius: Fx) -> Option<Fx> {
    let to = from.add(dir.scale(far));
    let (s, _, gap) = segment_closest(from, to, a, b);
    if gap.raw() > radius.raw() {
        return None;
    }
    let along = far.mul(s);
    let chord = sqrt(radius.mul(radius).sub(gap.mul(gap)).max(Fx::ZERO));
    Some(along.sub(chord).max(Fx::ZERO))
}

/// The distance from a point to an axis-aligned box: zero inside it.
///
/// Big-length rather than `len`, so a point a long way off still answers with
/// a distance rather than 16.16's ceiling.
pub fn point_box_gap(p: V3, min: V3, max: V3) -> Fx {
    let out = |v: Fx, lo: Fx, hi: Fx| lo.sub(v).max(v.sub(hi)).max(Fx::ZERO);
    big_len(V3::new(
        out(p.x, min.x, max.x),
        out(p.y, min.y, max.y),
        out(p.z, min.z, max.z),
    ))
}

/// **Certainly further than `reach`**, judged by the longest axis of `d`
/// alone: no square root and no division, for throwing out what cannot
/// possibly touch before an exact test that costs a thousand instructions.
///
/// A vector is at least as long as any one of its axes, so an axis past
/// `reach` is a vector past it. The slack -- a sixteenth of the reach and
/// half a metre -- is wider than any rounding the exact tests downstream can
/// make (a rotation chained down a creature's bones, a closest point found by
/// division), so `true` here is only ever said where the exact test would
/// have said the same: the answers do not move, only what they cost.
pub fn far_on_an_axis(d: V3, reach: Fx) -> bool {
    let reach = reach.raw().max(0) as i64;
    let past = reach + reach / 16 + (Fx::ONE.raw() as i64) / 2;
    (d.x.raw() as i64).abs() > past
        || (d.y.raw() as i64).abs() > past
        || (d.z.raw() as i64).abs() > past
}

/// How far `p` is outside the box round the segment `a`-`b`, on each axis:
/// zero on an axis where it is level with some part of the segment. Every
/// point of the segment is at least this far away on each axis, which is
/// what [`far_on_an_axis`] wants to be handed.
pub fn outside_span(a: V3, b: V3, p: V3) -> V3 {
    let out = |a: Fx, b: Fx, v: Fx| {
        let (lo, hi) = if a.raw() <= b.raw() { (a, b) } else { (b, a) };
        lo.sub(v).max(v.sub(hi)).max(Fx::ZERO)
    };
    V3::new(out(a.x, b.x, p.x), out(a.y, b.y, p.y), out(a.z, b.z, p.z))
}

/// The distance, in the floor plane only, from a point to a box's footprint.
/// What a flat disc -- a volume with no top and no bottom -- is measured by.
pub fn flat_box_gap(p: V3, min: V3, max: V3) -> Fx {
    let out = |v: Fx, lo: Fx, hi: Fx| lo.sub(v).max(v.sub(hi)).max(Fx::ZERO);
    big_len(V3::new(
        out(p.x, min.x, max.x),
        Fx::ZERO,
        out(p.z, min.z, max.z),
    ))
}

/// The closest distance between a line segment and an axis-aligned box.
///
/// What a capsule against a box is: the capsule touches when this is no more
/// than its radius. A critter's body is a box (`crate::critter`), and every
/// attack in the game is a capsule ([`segment_gap`] is the same question asked
/// of two of them).
///
/// The distance from a point moving along a segment to a convex shape is a
/// convex function of how far along it is, so a ternary search finds its
/// minimum. **A fixed number of rounds**, for the reason [`isqrt`] has one: an
/// answer that depends on how hard it was to find is not one two machines can
/// be trusted to agree about. Twenty-four rounds narrow the segment to a few
/// parts in a hundred thousand, which on the longest weapon in the game is
/// well under a millimetre.
pub fn segment_box_gap(a: V3, b: V3, min: V3, max: V3) -> Fx {
    // Squared distances in `i64` inside the search -- the minimum of a distance
    // is the minimum of its square -- and one square root at the end. A root
    // per probe was most of the cost of a frame with ten bodies in it.
    let gap_sq = |s: Fx| {
        let p = a.add(b.sub(a).scale(s));
        let out = |v: Fx, lo: Fx, hi: Fx| lo.sub(v).max(v.sub(hi)).max(Fx::ZERO).raw() as i64;
        let (x, y, z) = (
            out(p.x, min.x, max.x),
            out(p.y, min.y, max.y),
            out(p.z, min.z, max.z),
        );
        x * x + y * y + z * z
    };
    let (mut lo, mut hi) = (Fx::ZERO, Fx::ONE);
    let mut round = 0;
    while round < 24 {
        let third = hi.sub(lo).div(Fx::from_int(3));
        let m1 = lo.add(third);
        let m2 = hi.sub(third);
        if gap_sq(m1) <= gap_sq(m2) {
            hi = m2;
        } else {
            lo = m1;
        }
        round += 1;
    }
    let best = gap_sq(lo)
        .min(gap_sq(hi))
        .min(gap_sq(Fx::ZERO))
        .min(gap_sq(Fx::ONE));
    Fx::from_raw(isqrt(best))
}

/// Linear blend of two points.
pub const fn lerp3(from: V3, to: V3, at: Fx) -> V3 {
    V3::new(
        lerp(from.x, to.x, at),
        lerp(from.y, to.y, at),
        lerp(from.z, to.z, at),
    )
}

/// Linear blend. `at` outside 0..1 extrapolates, which is occasionally what you
/// want and never a surprise.
pub const fn lerp(from: Fx, to: Fx, at: Fx) -> Fx {
    from.add(to.sub(from).mul(at))
}

/// Smoothstep: `3t^2 - 2t^3`, clamped to 0..1.
///
/// Arithmetic rather than a knob. The 3 and the 2 are the definition of the
/// curve in the same way the 3 in a cubic Bezier is -- changing them would not
/// change how anything feels, it would stop it being a smoothstep.
pub fn smoothstep(t: Fx) -> Fx {
    let t = t.clamp(Fx::ZERO, Fx::ONE);
    let sq = t.mul(t);
    let two = Fx::ONE.add(Fx::ONE);
    let three = two.add(Fx::ONE);
    three.mul(sq).sub(two.mul(sq).mul(t))
}

/// `t(2 - t)`: leaves at full speed and arrives at rest.
///
/// The shape of anything thrown rather than accelerated -- a shadow shot out to
/// the spot it was sent to, a blade erupting. Its mirror, `1 - ease_out(t)`, is
/// `(1 - t)` squared, which is the same motion run backwards: away at speed,
/// settling as it arrives.
///
/// Arithmetic rather than a knob, in the same sense [`smoothstep`] is: the 2 is
/// what makes the gradient at zero equal to one and at one equal to zero, and
/// any other value would stop it being this curve.
pub fn ease_out(t: Fx) -> Fx {
    let t = t.clamp(Fx::ZERO, Fx::ONE);
    let two = Fx::ONE.add(Fx::ONE);
    t.mul(two.sub(t))
}

/// Wrap an angle in turns into the half-open range (-1/2, 1/2].
///
/// Exact, and free: `Fx` is 16.16, so the fractional bits of the raw integer
/// *are* the fraction of a turn. This is the arithmetic that makes integer
/// angles worth having.
pub fn wrap_turns(turns: Fx) -> Fx {
    let frac = (turns.raw() as u32) & 0xFFFF;
    if frac >= 0x8000 {
        Fx::from_raw(frac as i32 - 0x1_0000)
    } else {
        Fx::from_raw(frac as i32)
    }
}

/// The angle of a direction, in turns, matching `V3::from_turns`: zero looks
/// down positive X and the angle increases toward positive Z.
///
/// A rational approximation rather than a lookup table, because the table would
/// need to be much finer than the sine table to be worth having.
///
/// The shape is the standard octant reduction. Fold the input into one eighth
/// of the circle by forming `r = (x - |z|) / (x + |z|)`; that `r` is exactly
/// `tan(pi/4 - phi)`, so recovering the angle is `1/8 - atan(r)/2pi` in turns,
/// and the negative-x branch is the same thing offset to `3/8`. What is left is
/// `atan` on `[-1, 1]`, fitted by an odd cubic-in-`r-squared`.
///
/// Three terms rather than two: two is the version that circulates, and it is
/// half a degree out at its worst, which is enough to make a creature's aim
/// visibly miss. Three costs one more multiply and brings the worst case to
/// about **0.0002 of a turn** -- a thirteenth of a degree.
///
/// Every coefficient is an exact 16.16 constant and every step is integer
/// arithmetic, so there is no rounding for two machines to disagree about.
pub fn atan2_turns(z: Fx, x: Fx) -> Fx {
    if z.raw() == 0 && x.raw() == 0 {
        return Fx::ZERO;
    }
    let az = z.abs();
    let eighth = Fx::from_raw(1 << 13);
    let three_eighths = Fx::from_raw(3 << 13);
    let (r, base) = if x.raw() >= 0 {
        (x.sub(az).div(x.add(az)), eighth)
    } else {
        (x.add(az).div(az.sub(x)), three_eighths)
    };
    // atan(r) / 2pi, as a1*r + a3*r^3 + a5*r^5, in Horner form.
    let a1 = Fx::from_raw(10388);
    let a3 = Fx::from_raw(-3048);
    let a5 = Fx::from_raw(866);
    let sq = r.mul(r);
    let angle = base.sub(r.mul(a1.add(sq.mul(a3.add(sq.mul(a5))))));
    if z.raw() < 0 { angle.neg() } else { angle }
}

/// A sideways and an upward axis square to `dir`, spanning the plane
/// perpendicular to it in full 3D -- not just the horizontal one.
///
/// Sideways is `dir` turned a quarter turn in the horizontal plane, which is
/// defined for everything except looking exactly at your own feet; upward is
/// whatever is left once `dir`'s own pitch is accounted for, found as the
/// cross product of the two rather than assumed level. That distinction is
/// the whole reason this exists rather than a plain yaw rotation: a fan built
/// by varying only the bearing around the world's vertical axis is a shape
/// flattened into whatever horizontal slice `dir`'s own pitch happens to
/// pass through, not a cone around `dir` itself -- true only when `dir` is
/// level to begin with, and visibly wrong the moment it is not.
///
/// Straight up or down the two are degenerate and it falls back to the world
/// axes, which is the right answer there -- a cone fired at the floor has no
/// "left" that means anything to the player.
pub fn frame_about(dir: V3) -> (V3, V3) {
    let flat = V3::new(dir.z.neg(), Fx::ZERO, dir.x);
    if flat.flat_len().raw() < Fx::ratio(1, 100).raw() {
        return (
            V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
            V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE),
        );
    }
    let right = flat.normalized();
    (right, right.cross(dir).normalized())
}

/// Length of a vector whose components are too large to square in 16.16.
///
/// `V3::len` squares its components first, and a squared 16.16 value saturates
/// just past 181. That is ample for a position in a twenty-eight metre arena
/// and useless for an **acceleration**, which is where the creature's buck
/// lives: the shake produces several hundred metres per second squared, and
/// `len` reports 181 for all of them. Silently, because saturation is not an
/// error.
///
/// Squaring in `i64` instead costs one integer square root and is exact over
/// the whole range 16.16 can hold.
pub fn big_len(v: V3) -> Fx {
    let (x, y, z) = (v.x.raw() as i64, v.y.raw() as i64, v.z.raw() as i64);
    Fx::from_raw(isqrt(x * x + y * y + z * z))
}

// ---------------------------------------------------------------------------
// Long distances
//
// `V3::len`, `flat_len` and `normalized` square in 16.16, which saturates just
// past 181 m: in the 240 m valley two things at its two ends read as 181 m
// apart, and the direction from one to the other comes out wrong as well as
// short. The `wide_` helpers are exact at any distance 16.16 can hold **and
// bit-identical to the short ones below a hundred metres a component** -- the
// short answer is what they return there, so code that switched to them in a
// 28 m arena hashes exactly as it did. Use them wherever an arena can be big
// enough to matter: target choice, steering, a pack's glance.
// ---------------------------------------------------------------------------

/// Below this on every component, the short helpers cannot saturate: three
/// squares of a hundred metres are thirty thousand, inside 16.16's 32 767.
const NEAR: i32 = 100 << 16;

fn near(v: V3) -> bool {
    v.x.raw().unsigned_abs() < NEAR as u32
        && v.y.raw().unsigned_abs() < NEAR as u32
        && v.z.raw().unsigned_abs() < NEAR as u32
}

/// A vector's length at any distance: `len` where that is exact, [`big_len`]
/// where it would saturate.
pub fn wide_len(v: V3) -> Fx {
    if near(v) { v.len() } else { big_len(v) }
}

/// The floor-plane length at any distance: `flat_len` where that is exact.
pub fn wide_flat_len(v: V3) -> Fx {
    let flat = V3::new(v.x, Fx::ZERO, v.z);
    if near(flat) {
        v.flat_len()
    } else {
        big_len(flat)
    }
}

/// The floor-plane distance between two points, at any distance.
pub fn wide_flat_dist(a: V3, b: V3) -> Fx {
    wide_flat_len(a.sub(b))
}

/// A unit vector along `v` at any length: `normalized` where that is exact.
///
/// Past 181 m `normalized` divides by a saturated length and returns a vector
/// longer than one, which a steering or a lead would then scale.
pub fn wide_normalized(v: V3) -> V3 {
    if near(v) {
        return v.normalized();
    }
    let l = big_len(v);
    if l.raw() == 0 {
        V3::ZERO
    } else {
        V3::new(v.x.div(l), v.y.div(l), v.z.div(l))
    }
}

/// The floor-plane distance from a point to a segment's footprint: what a
/// line on the floor -- a web strand -- is measured by.
pub fn flat_segment_gap(p: V3, a: V3, b: V3) -> Fx {
    let flat = |v: V3| V3::new(v.x, Fx::ZERO, v.z);
    big_len(flat(p).sub(flat(flat_segment_nearest(p, a, b))))
}

/// The point on the segment from `a` to `b` nearest `p` in the floor plane:
/// [`flat_segment_gap`]'s closest point, at its own height on the segment.
/// Exactly `a` when the two ends are one point.
pub fn flat_segment_nearest(p: V3, a: V3, b: V3) -> V3 {
    let flat = |v: V3| V3::new(v.x, Fx::ZERO, v.z);
    let (fp, fa, fb) = (flat(p), flat(a), flat(b));
    let d = fb.sub(fa);
    // In `i64`, so a strand across a cave and a point at its far end square
    // without saturating.
    let dd = d.x.raw() as i64 * d.x.raw() as i64 + d.z.raw() as i64 * d.z.raw() as i64;
    let r = fp.sub(fa);
    let along = if dd == 0 {
        0
    } else {
        let dot = r.x.raw() as i64 * d.x.raw() as i64 + r.z.raw() as i64 * d.z.raw() as i64;
        ((dot << 16) / dd).clamp(0, 1 << 16)
    };
    a.add(b.sub(a).scale(Fx::from_raw(along as i32)))
}

/// **How far a body `half_width` wide can travel along `dir` from `from`,
/// in the floor plane, before it meets a box's footprint** -- the box grown
/// by the body's half-width, crossed by the line of its middle. `None` if it
/// never does within `reach`, or it is already inside. `dir` is a unit
/// vector in the floor plane. A charge's swept stop: the bull's run against
/// a rock (the Hornback, `species::hornback::rules`).
pub fn flat_sweep_box(
    from: V3,
    dir: V3,
    reach: Fx,
    half_width: Fx,
    min: V3,
    max: V3,
) -> Option<Fx> {
    let (lo_x, hi_x) = (min.x.sub(half_width), max.x.add(half_width));
    let (lo_z, hi_z) = (min.z.sub(half_width), max.z.add(half_width));
    let inside = |x: Fx, z: Fx| {
        x.raw() > lo_x.raw() && x.raw() < hi_x.raw() && z.raw() > lo_z.raw() && z.raw() < hi_z.raw()
    };
    if inside(from.x, from.z) {
        return None;
    }
    let mut enter = Fx::ZERO;
    let mut leave = reach;
    for (o, d, lo, hi) in [(from.x, dir.x, lo_x, hi_x), (from.z, dir.z, lo_z, hi_z)] {
        if d.raw() == 0 {
            if o.raw() <= lo.raw() || o.raw() >= hi.raw() {
                return None;
            }
            continue;
        }
        let ta = lo.sub(o).div(d);
        let tb = hi.sub(o).div(d);
        let (near, far) = if ta.raw() <= tb.raw() {
            (ta, tb)
        } else {
            (tb, ta)
        };
        enter = enter.max(near);
        leave = leave.min(far);
        if enter.raw() > leave.raw() {
            return None;
        }
    }
    (enter.raw() <= reach.raw()).then_some(enter)
}

/// The same for an upright disc's footprint -- a stone, a planted shield:
/// how far a body `half_width` wide travels along `dir` before it meets a
/// circle of `radius` about `centre`. `None` if it never does within `reach`,
/// or it is already inside.
pub fn flat_sweep_disc(
    from: V3,
    dir: V3,
    reach: Fx,
    half_width: Fx,
    centre: V3,
    radius: Fx,
) -> Option<Fx> {
    let r = radius.add(half_width);
    let rel = V3::new(centre.x.sub(from.x), Fx::ZERO, centre.z.sub(from.z));
    // In `i64`: a stone across the meadow squares past what 16.16 holds.
    let sq = |v: Fx| v.raw() as i64 * v.raw() as i64;
    let along = rel.x.mul(dir.x).add(rel.z.mul(dir.z));
    let off = rel.x.mul(dir.z).sub(rel.z.mul(dir.x));
    let gap = sq(rel.x) + sq(rel.z);
    if gap < sq(r) {
        return None;
    }
    if along.raw() <= 0 || off.abs().raw() >= r.raw() {
        return None;
    }
    let back = Fx::from_raw(((sq(r) - sq(off)).max(0) >> 16) as i32).sqrt();
    let t = along.sub(back);
    (t.raw() >= 0 && t.raw() <= reach.raw()).then_some(t)
}

/// Does the segment from `a` to `b` pass through an upright cylinder standing
/// on `base`, `radius` wide and `height` tall? The part of the segment inside
/// the cylinder's height, measured in the floor plane against its axis: a
/// cloud is a column, and a line over its top or under its floor misses it.
pub fn segment_meets_column(a: V3, b: V3, base: V3, radius: Fx, height: Fx) -> bool {
    let (lo, hi) = (base.y, base.y.add(height));
    let dy = b.y.sub(a.y);
    let (mut t0, mut t1) = (Fx::ZERO, Fx::ONE);
    if dy.raw() == 0 {
        if a.y.raw() < lo.raw() || a.y.raw() > hi.raw() {
            return false;
        }
    } else {
        let ta = lo.sub(a.y).div(dy);
        let tb = hi.sub(a.y).div(dy);
        let (enter, leave) = if ta.raw() <= tb.raw() {
            (ta, tb)
        } else {
            (tb, ta)
        };
        t0 = t0.max(enter);
        t1 = t1.min(leave);
        if t0.raw() > t1.raw() {
            return false;
        }
    }
    let d = b.sub(a);
    let p0 = a.add(d.scale(t0));
    let p1 = a.add(d.scale(t1));
    flat_segment_gap(base, p0, p1).raw() < radius.raw()
}

/// A hump from nought through one and back over `t` from nought to one: a
/// thrown thing's height as a share of its highest, `4t(1 - t)`.
pub fn hump(t: Fx) -> Fx {
    Fx::from_int(4).mul(t).mul(Fx::ONE.sub(t))
}

/// Half of something.
pub fn half(v: Fx) -> Fx {
    Fx::from_raw(v.raw() / 2)
}

/// **Halfway from `a` to `b`**: `a` and half the way, never half of each.
/// Halving each rounds away the odd bit of both, so the middle of a box
/// moved by a change of the world's frame (`World::shift`) landed a
/// sixty-thousandth from where the shift put it, and a body against it was
/// pushed differently in each frame (`tests/valley.rs`, 2026-10-21). This
/// one moves with its ends exactly.
pub fn midpoint(a: Fx, b: Fx) -> Fx {
    a.add(half(b.sub(a)))
}

/// The square root of a fixed-point number: zero for anything not above it.
/// For areas turned back into radii -- two pools of tar merging into one.
pub fn sqrt(v: Fx) -> Fx {
    Fx::from_raw(isqrt((v.raw().max(0) as i64) << 16))
}

/// Integer square root of a 64-bit value, saturating into `i32`.
///
/// The answer forty steps from 2^31 always gave ([`isqrt_by_steps`]), in the
/// handful a start just above the root needs; see [`Fx::sqrt`] for why the
/// inputs one short of a square still take the long way.
fn isqrt(n: i64) -> i32 {
    if n <= 0 {
        return 0;
    }
    let s = crate::fixed::floor_sqrt(n as u64) as i64;
    if (s as i128 + 1) * (s as i128 + 1) == n as i128 + 1 {
        return isqrt_by_steps(n);
    }
    if s > i32::MAX as i64 {
        i32::MAX
    } else {
        s as i32
    }
}

/// [`isqrt`] as it was always worked out: forty Newton steps from 2^31.
fn isqrt_by_steps(n: i64) -> i32 {
    if n <= 0 {
        return 0;
    }
    let mut guess: i64 = 1 << 31;
    let mut i = 0;
    while i < 40 {
        guess = (guess + n / guess) >> 1;
        i += 1;
    }
    if guess > i32::MAX as i64 {
        i32::MAX
    } else {
        guess as i32
    }
}

// ---------------------------------------------------------------------------
// Rotations
// ---------------------------------------------------------------------------

/// A 3x3 rotation, in fixed point.
///
/// The creature is a skeleton now rather than one rigid box with a yaw and a
/// pitch, and a chain of bones cannot be composed out of two angles: a neck
/// that is bent *and* turned is a rotation whose axis is neither. So the
/// creature's bones carry a matrix, built from the same sine table everything
/// else uses.
///
/// Rows are the rotated basis vectors, so `apply` is three dot products and
/// `inverse` is the transpose. Composition accumulates a little error down a
/// chain -- a 16.16 product loses half a bit -- but it accumulates *identically*
/// on every machine, which is the only property determinism asks for. Over the
/// six bones of the longest chain here it is well under a millimetre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mat3 {
    /// `r[i]` is the image of body axis `i`.
    pub r: [V3; 3],
}

impl Mat3 {
    pub const IDENTITY: Mat3 = Mat3 {
        r: [
            V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
            V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO),
            V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE),
        ],
    };

    /// The rotation a joint angle triple names.
    ///
    /// **Order is pitch, then yaw, then roll**, each about the *parent's* axes,
    /// which is the order a limb reads in: swing it forward, carry it out to
    /// the side, then roll along its own length. Written out rather than
    /// composed from three matrices because the zeros are most of it.
    ///
    /// `pitch` is nose-up about `+z`, `yaw` is toward `+z` about `+y`, `roll`
    /// is about `+x`. All three in turns.
    pub fn from_angles(pitch: Fx, yaw: Fx, roll: Fx) -> Mat3 {
        let (cp, sp) = (cos_turns(pitch), sin_turns(pitch));
        let (cy, sy) = (cos_turns(yaw), sin_turns(yaw));
        let (cr, sr) = (cos_turns(roll), sin_turns(roll));

        // Pitch about z: x -> (cp, sp, 0), y -> (-sp, cp, 0), z -> z.
        // Yaw about y:   x -> (cy, 0, sy), z -> (-sy, 0, cy), y -> y.
        // Roll about x:  y -> (0, cr, sr), z -> (0, -sr, cr), x -> x.
        let x = V3::new(cp.mul(cy), sp, cp.mul(sy));
        let y0 = V3::new(sp.neg().mul(cy), cp, sp.neg().mul(sy));
        let z0 = V3::new(sy.neg(), Fx::ZERO, cy);
        Mat3 {
            r: [
                x,
                y0.scale(cr).add(z0.scale(sr)),
                y0.scale(sr.neg()).add(z0.scale(cr)),
            ],
        }
    }

    /// Yaw alone, which is what a creature standing on flat ground is doing.
    pub fn from_yaw(yaw: Fx) -> Mat3 {
        Mat3::from_angles(Fx::ZERO, yaw, Fx::ZERO)
    }

    /// A local vector, in the parent's frame.
    pub const fn apply(&self, v: V3) -> V3 {
        V3::new(
            self.r[0]
                .x
                .mul(v.x)
                .add(self.r[1].x.mul(v.y))
                .add(self.r[2].x.mul(v.z)),
            self.r[0]
                .y
                .mul(v.x)
                .add(self.r[1].y.mul(v.y))
                .add(self.r[2].y.mul(v.z)),
            self.r[0]
                .z
                .mul(v.x)
                .add(self.r[1].z.mul(v.y))
                .add(self.r[2].z.mul(v.z)),
        )
    }

    /// The inverse, which for a rotation is the transpose -- so a world vector
    /// comes back into the bone's own frame as three dot products.
    pub const fn unapply(&self, v: V3) -> V3 {
        V3::new(self.r[0].dot(v), self.r[1].dot(v), self.r[2].dot(v))
    }

    /// `self` then `child`: the child's local rotation carried by this one.
    pub const fn then(&self, child: Mat3) -> Mat3 {
        Mat3 {
            r: [
                self.apply(child.r[0]),
                self.apply(child.r[1]),
                self.apply(child.r[2]),
            ],
        }
    }
}

/// Wrap a fraction into `0..1`. What a looping clip's phase needs: the wheel
/// has no ends, so an index past the last sample comes back round to the first.
pub fn wrap_unit(v: Fx) -> Fx {
    let raw = v.raw();
    let one = Fx::ONE.raw();
    Fx::from_raw(raw.rem_euclid(one))
}

/// A quarter of a turn: the angle between a body's forward and its right.
pub const QUARTER_TURN: Fx = Fx::ratio(1, 4);

/// One full turn in radians, as 16.16.
pub(crate) const TAU: Fx = Fx::from_raw(411_775);

/// The fold that shortens a two-segment leg of total length `len` by `drop`,
/// as the angle in **turns** each segment leans off the vertical.
///
/// A leg folded at both joints by the same angle `c` stands `len * cos(c)`
/// tall, so the drop is `len * (1 - cos(c))`. For the angles a standing leg
/// can fold through that is `len * c^2 / 2` to within a few centimetres, which
/// inverts without a table: `c = sqrt(2 * drop / len)`. Geometry, not a feel
/// number -- the only thing a different constant would do is put the foot
/// somewhere other than the floor.
pub fn crouch_turns(drop: Fx, len: Fx) -> Fx {
    if drop.raw() <= 0 || len.raw() <= 0 {
        return Fx::ZERO;
    }
    drop.add(drop).div(len).sqrt().div(TAU)
}

/// An angle in turns as the same angle in radians: what multiplies a lever
/// arm to give the rise at its end.
pub fn turns_to_radians(turns: Fx) -> Fx {
    turns.mul(TAU)
}

/// A ray against a **height field**: the floor's relief (`arena::relief`),
/// `h(p)` being its height under the point `p` of the ray -- the whole point,
/// because with one land over another the height the ray is at says which. Marched in half-metre steps out to `far`, then
/// the crossing bisected eight times, which puts the answer under a
/// centimetre; a fixed step and a fixed count, like every solver here, so two
/// machines take the same number of steps and land on the same bit. `None`
/// from under the surface or when nothing is crossed within `far`.
///
/// A plane is the special case `h = 0`, and a flat floor should still use the
/// plane: this is two hundred evaluations where that is a division.
pub fn ray_hits_heightfield(from: V3, dir: V3, far: Fx, h: &dyn Fn(V3) -> Fx) -> Option<Fx> {
    let above = |t: Fx| -> Fx {
        let p = from.add(dir.scale(t));
        p.y.sub(h(p))
    };
    if above(Fx::ZERO).raw() < 0 {
        return None;
    }
    let step = Fx::ratio(1, 2);
    let mut t = Fx::ZERO;
    for _ in 0..240 {
        if t.raw() >= far.raw() {
            return None;
        }
        let next = t.add(step).min(far);
        if above(next).raw() <= 0 {
            let (mut lo, mut hi) = (t, next);
            for _ in 0..8 {
                let mid = lo.add(hi).div(Fx::from_int(2));
                if above(mid).raw() <= 0 {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            return Some(hi);
        }
        t = next;
    }
    None
}

// ---------------------------------------------------------------------------
// Hexagons
//
// The floor tiling the regions are drawn on (`crate::region`): pointy-topped
// hexagons of a given circumradius, addressed by axial coordinates `(q, r)`.
// The arithmetic is the standard one; it is written in 64-bit raw fixed point
// because a hexagon a long way from the origin times root three is past what
// 16.16 holds.
// ---------------------------------------------------------------------------

/// Root three in 16.16, to the last bit it holds.
const ROOT3: i64 = 113_512;

/// The centre of hexagon `(q, r)` on the floor, for hexagons of circumradius
/// `size`: `x = size·√3·(q + r/2)`, `z = size·3/2·r`.
pub fn hex_centre(q: i32, r: i32, size: Fx) -> (Fx, Fx) {
    let s = size.raw() as i64;
    // Twice q plus r, so the half is exact.
    let x = s * ROOT3 * (2 * q as i64 + r as i64) / (2 << 16);
    let z = s * 3 * r as i64 / 2;
    (Fx::from_raw(sat(x)), Fx::from_raw(sat(z)))
}

/// Which hexagon of circumradius `size` the floor point `(x, z)` is in: the
/// fractional axial coordinate, rounded the cube way (round all three of
/// `q`, `r`, `-q-r` and fix the one that moved furthest), which is the
/// rounding that never puts a point in a hexagon it is not in.
pub fn hex_at(x: Fx, z: Fx, size: Fx) -> (i32, i32) {
    let s = (size.raw() as i64).max(1);
    let (x, z) = (x.raw() as i64, z.raw() as i64);
    // q = (√3/3·x − z/3) / size and r = (2/3·z) / size, both in 16.16.
    let qf = (((x * ROOT3) >> 16) - z) * 65_536 / (3 * s);
    let rf = 2 * z * 65_536 / (3 * s);
    let yf = -qf - rf;
    let round = |v: i64| (v + 32_768) >> 16;
    let (mut rq, mut rr, ry) = (round(qf), round(rf), round(yf));
    let dq = (rq * 65_536 - qf).abs();
    let dr = (rr * 65_536 - rf).abs();
    let dy = (ry * 65_536 - yf).abs();
    if dq > dr && dq > dy {
        rq = -rr - ry;
    } else if dr > dy {
        rr = -rq - ry;
    }
    (rq as i32, rr as i32)
}

/// The six corners of hexagon `(q, r)`, starting at the one straight down
/// `-z` and going round towards `+x`.
pub fn hex_corners(q: i32, r: i32, size: Fx) -> [V3; 6] {
    let (cx, cz) = hex_centre(q, r, size);
    let s = size.raw() as i64;
    let across = Fx::from_raw(sat(s * ROOT3 / (2 << 16)));
    let half = Fx::from_raw(sat(s / 2));
    let at = |dx: Fx, dz: Fx| V3::new(cx.add(dx), Fx::ZERO, cz.add(dz));
    [
        at(Fx::ZERO, size.neg()),
        at(across, half.neg()),
        at(across, half),
        at(Fx::ZERO, size),
        at(across.neg(), half),
        at(across.neg(), half.neg()),
    ]
}

/// How far the floor point under `p` is from hexagon `(q, r)`: zero inside
/// it, otherwise the distance to its nearest edge.
pub fn hex_gap(q: i32, r: i32, size: Fx, p: V3) -> Fx {
    if hex_at(p.x, p.z, size) == (q, r) {
        return Fx::ZERO;
    }
    let c = hex_corners(q, r, size);
    let mut gap = flat_segment_gap(p, c[5], c[0]);
    for i in 0..5 {
        gap = gap.min(flat_segment_gap(p, c[i], c[i + 1]));
    }
    gap
}

/// The six hexagons sharing an edge with `(q, r)`.
pub const fn hex_neighbours(q: i32, r: i32) -> [(i32, i32); 6] {
    [
        (q + 1, r),
        (q + 1, r - 1),
        (q, r - 1),
        (q - 1, r),
        (q - 1, r + 1),
        (q, r + 1),
    ]
}

fn sat(v: i64) -> i32 {
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

#[cfg(test)]
mod long_length_tests {
    use super::V3;
    use crate::Fx;

    /// The valley is 1.5 km across: `flat_len` and `len` must not saturate at
    /// 181 m (the square of it no longer fits 16.16).
    #[test]
    fn lengths_are_right_past_181_metres() {
        for metres in [100i64, 181, 182, 400, 1_500, 3_000] {
            let m = Fx::from_int(metres as i32);
            let raw = metres << 16;
            // The exact roots, in raw 16.16.
            let want2 = super::isqrt_wide((2 * raw * raw) as u128) as i64;
            let want3 = super::isqrt_wide((3 * raw * raw) as u128) as i64;
            let flat = V3::new(m, Fx::ZERO, m).flat_len().raw() as i64;
            let all = V3::new(m, m, m).len().raw() as i64;
            assert!(
                (flat - want2).abs() <= want2 / 65536 + 1,
                "flat_len {metres}"
            );
            assert!((all - want3).abs() <= want3 / 65536 + 1, "len {metres}");
        }
        let along = V3::new(Fx::from_int(1_500), Fx::ZERO, Fx::ZERO);
        assert_eq!(along.flat_len(), Fx::from_int(1_500));
        assert_eq!(along.len(), Fx::from_int(1_500));
    }
}

#[cfg(test)]
mod isqrt_tests {
    use super::{isqrt, isqrt_by_steps};

    /// The short integer root agrees with the forty-step one: a spread of
    /// magnitudes, and either side of perfect squares, where the long way's
    /// answer depends on how many steps it took.
    #[test]
    fn the_short_integer_root_is_the_long_one() {
        let mut r: u64 = 0x9E37_79B9_7F4A_7C15;
        for i in 0..200_000u64 {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            let n = ((r >> 1) >> (i % 63)) as i64;
            assert_eq!(isqrt(n), isqrt_by_steps(n), "isqrt {n}");
        }
        let mut k: i64 = 1;
        while k < 3_037_000_499 {
            for d in [-2, -1, 0, 1] {
                let n = k * k + d;
                assert_eq!(isqrt(n), isqrt_by_steps(n), "isqrt {n}");
            }
            k += 1 + k / 1024;
        }
    }
}
