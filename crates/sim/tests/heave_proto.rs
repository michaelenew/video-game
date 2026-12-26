//! **A throwaway: ground that breaks, worked out from a burrower's path**
//! (`docs/design/exploration/0046_ground_that_breaks.md`). Not part of the game.
//! All its arithmetic is integers, 16.16 in `i64`, as the simulation's is.
//! `cargo test --release -p sim --test heave_proto -- --ignored --nocapture`

const ONE: i64 = 1 << 16;
fn mul(a: i64, b: i64) -> i64 {
    (a * b) >> 16
}
fn m(v: f64) -> i64 {
    (v * 65536.0) as i64
}
fn root(v: i64) -> i64 {
    // The root of a 32.32 is a 16.16.
    v.max(0).isqrt()
}
/// The whole of the randomness: a hash of a cell's place in the map.
fn hash(a: i64, b: i64, salt: i64) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA77)
        ^ (salt as u32).wrapping_mul(0xC2B2_AE35);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 13)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 16)
}

/// Metres of path to a knot.
const STEP: i64 = 6 * ONE;
const KNOTS: usize = 64;

/// What the snapshot would keep: a start, a heading a knot and the frames each
/// took. Eight bytes and two a knot.
struct Path {
    at: [(i64, i64); KNOTS + 1],
    /// The frame the head came to each knot.
    when: [i64; KNOTS + 1],
    n: usize,
    /// The bow's height, its half-width, and the soil's own numbers.
    high: i64,
    wide: i64,
    /// The angle a plate can take before it breaks, as a slope.
    bends: i64,
    /// A box round each eight steps, and a hash of the whole: both worked out.
    boxes: [(i64, i64, i64, i64); KNOTS / 8],
    name: u32,
}

impl Path {
    fn new(headings: &[f64], start: (f64, f64), speed: f64, high: f64, wide: f64) -> Path {
        let mut p = Path {
            at: [(m(start.0), m(start.1)); KNOTS + 1],
            when: [0; KNOTS + 1],
            n: headings.len(),
            high: m(high),
            wide: m(wide),
            bends: m(0.30),
            boxes: [(0, 0, 0, 0); KNOTS / 8],
            name: 0,
        };
        for (i, h) in headings.iter().enumerate() {
            // Rounded to a byte, as it would be kept.
            let h = (h / 360.0 * 256.0).round() / 256.0 * std::f64::consts::TAU;
            p.at[i + 1] = (
                p.at[i].0 + mul(STEP, m(h.cos())),
                p.at[i].1 + mul(STEP, m(h.sin())),
            );
            p.when[i + 1] = p.when[i] + (6.0 / speed * 60.0) as i64;
        }
        p.derive();
        p
    }

    fn derive(&mut self) {
        // The bow, and half the biggest plate and its jitter past it.
        let past = self.wide + 36 * ONE;
        for (k, b) in self.boxes.iter_mut().enumerate() {
            let on = &self.at[(k * 8).min(self.n)..=(k * 8 + 8).min(self.n)];
            let (lo, hi) = (
                |f: fn(&(i64, i64)) -> i64| on.iter().map(f).min().unwrap() - past,
                |f: fn(&(i64, i64)) -> i64| on.iter().map(f).max().unwrap() + past,
            );
            *b = (lo(|a| a.0), hi(|a| a.0), lo(|a| a.1), hi(|a| a.1));
        }
        self.name = (0..=self.n).fold(1, |h, i| {
            hash(self.at[i].0 ^ h as i64, self.at[i].1, self.when[i])
        });
    }

    /// The path as it was known when the head came to its `n - 1`th knot: the
    /// step it is on decided, nothing after.
    fn known(&self, n: usize) -> Path {
        let mut p = Path {
            at: self.at,
            when: self.when,
            boxes: self.boxes,
            ..*self
        };
        p.n = n;
        p.derive();
        p
    }

    /// Where a point stands to the path: how far off it, signed (left of it,
    /// minus), which way across, and the frame the head drew level with it.
    ///
    /// **Settled as the head passes, and never again**: the first place along
    /// the path where it stops coming nearer. The nearest of the whole path
    /// would change under ground already lifted, each time the burrower turned.
    /// None past `reach`, and none while the head is still coming.
    fn off(&self, x: i64, z: i64, reach: i64) -> Option<(i64, (i64, i64), i64)> {
        let mut before = false;
        for i in 0..self.n {
            let (a, b) = (self.at[i], self.at[i + 1]);
            let (px, pz) = (x - a.0, z - a.1);
            // Too far to matter: no root, no product.
            if px.abs().max(pz.abs()) > reach + STEP {
                before = false;
                continue;
            }
            let (dx, dz) = ((b.0 - a.0) / 6, (b.1 - a.1) / 6);
            let along = mul(px, dx) + mul(pz, dz);
            if along >= STEP {
                // Still coming nearer at this step's end.
                before = true;
                continue;
            }
            // Behind this step's start: level with the corner, if the step
            // before was still coming; else long passed.
            if along < 0 && !before && i > 0 {
                continue;
            }
            before = false;
            let t = along.max(0);
            let (ox, oz) = (px - mul(dx, t), pz - mul(dz, t));
            let d = root(ox * ox + oz * oz);
            if d >= reach {
                continue;
            }
            let side = if mul(dx, pz) - mul(dz, px) < 0 { -1 } else { 1 };
            let when = self.when[i] + (self.when[i + 1] - self.when[i]) * t / STEP;
            return Some((d * side, (-dz, dx), when));
        }
        None
    }

    /// How high the bow stands on a frame, as a share, where the head passed on
    /// frame `when`: up as it comes, over a little, and down to what stays.
    fn risen(&self, when: i64, frame: i64) -> i64 {
        let up = 50;
        let k = ((frame - when) * ONE / up).clamp(0, ONE);
        let rise = mul(mul(k, k), 3 * ONE - 2 * k);
        // Loosened earth is a fifth to a third more of it: some stays up.
        let sinks = ((frame - when - up) * ONE / 180).clamp(0, ONE);
        rise - mul(mul(sinks, m(0.42)), rise)
    }

    /// The slope of the bow across it, at `x` of its half-width.
    fn slope(&self, x: i64) -> i64 {
        let x = x.clamp(-ONE, ONE);
        -4 * mul(mul(x, ONE - mul(x, x)), self.high * ONE / self.wide)
    }

    /// **The breakage rule**: does a plate this big, its middle here, hold? Only
    /// if the bow asks it to bend by no more than it can.
    fn holds(&self, r: i64, size: i64) -> bool {
        let half = size / 2;
        let (a, b) = (
            self.slope((r - half) * ONE / self.wide),
            self.slope((r + half) * ONE / self.wide),
        );
        // And the crown of a bow within it bends it most of all.
        let mid = self.slope(r * ONE / self.wide);
        let most = (a - b)
            .abs()
            .max((a - mid).abs() * 2)
            .max((mid - b).abs() * 2);
        most <= self.bends * 2
    }
}

/// **The cracks that are already there**: four sizes of plate, each point's own
/// at each size. A site to a square of a lattice, moved about in it by a hash;
/// a small plate belongs to the big one its site is in, so a big plate's edge
/// runs along small ones'.
const SIZES: [i64; 4] = [ONE * 5 / 2, ONE * 5, ONE * 11, ONE * 24];

fn site(ix: i64, iz: i64, level: usize) -> (i64, i64) {
    let s = SIZES[level];
    let h = hash(ix, iz, level as i64);
    let (jx, jz) = ((h & 0xffff) as i64, (h >> 16) as i64);
    (ix * s + mul(s, jx), iz * s + mul(s, jz))
}

fn nearest(x: i64, z: i64, level: usize) -> ((i64, i64), (i64, i64)) {
    let s = SIZES[level];
    let (cx, cz) = (x.div_euclid(s), z.div_euclid(s));
    let mut best = (i64::MAX, (0, 0), (0, 0));
    for iz in cz - 1..=cz + 1 {
        for ix in cx - 1..=cx + 1 {
            let c = site(ix, iz, level);
            let (dx, dz) = (x - c.0, z - c.1);
            let d = dx * dx + dz * dz;
            if d < best.0 {
                best = (d, (ix, iz), c);
            }
        }
    }
    (best.1, best.2)
}

/// What the ground does here: how far up, and which plate it is on.
struct Moved {
    up: i64,
    plate: u32,
}

/// **A plate, settled**: which it is, where its middle is, and how it stands to
/// the path. The same on every frame after the head has passed it, so it is
/// worked out once and remembered.
#[derive(Clone, Copy)]
struct Plate {
    c: (i64, i64),
    id: u32,
    stands: Option<(i64, (i64, i64), i64)>,
}

/// How far from the path a big plate's middle can be, with a piece of it in
/// the bow.
const FAMILY: i64 = ONE * 58;

fn plate_of(p: &Path, id0: (i64, i64), c0: (i64, i64)) -> Plate {
    let (id1, c1) = nearest(c0.0, c0.1, 1);
    let (id2, c2) = nearest(c1.0, c1.1, 2);
    let (id3, c3) = nearest(c2.0, c2.1, 3);
    let small = Plate {
        c: c0,
        id: hash(id0.0, id0.1, 100),
        stands: None,
    };
    // The biggest that holds. **A piece waits for the whole it is a piece of**:
    // until the head has drawn level with the big one's middle nobody can say
    // whether it holds, so nothing of it moves, and what breaks off it starts
    // no sooner than that.
    let mut from = 0;
    for (id, c, level) in [(id3, c3, 3), (id2, c2, 2), (id1, c1, 1)] {
        // A bow narrower than a plate never lifts it whole.
        if SIZES[level] > p.wide {
            continue;
        }
        let Some((r, across, when)) = p.off(c.0, c.1, p.wide + FAMILY) else {
            return small;
        };
        from = from.max(when);
        if r.abs() < p.wide && p.holds(r, SIZES[level]) {
            return Plate {
                c,
                id: hash(id.0, id.1, 100 + level as i64),
                stands: Some((r, across, from)),
            };
        }
    }
    let stands = p
        .off(c0.0, c0.1, p.wide)
        .map(|(r, a, when)| (r, a, when.max(from)));
    Plate { stands, ..small }
}

/// What is remembered: the smallest plates asked about, each with the whole
/// plate it is a piece of. Kept by its square and the path's own hash.
type Kept = Option<((i64, i64), u32, Plate)>;
thread_local! {
    static KEPT: std::cell::RefCell<[Kept; 1024]> = const { std::cell::RefCell::new([None; 1024]) };
}
static REMEMBER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

fn heave(p: &Path, x: i64, z: i64, frame: i64) -> Option<Moved> {
    // Nowhere near any of it: a box round each eight steps.
    if !p
        .boxes
        .iter()
        .take(p.n.div_ceil(8))
        .any(|b| x > b.0 && x < b.1 && z > b.2 && z < b.3)
    {
        return None;
    }
    let (id0, c0) = nearest(x, z, 0);
    let slot = (hash(id0.0, id0.1, 55) >> 22) as usize;
    let kept = if REMEMBER.load(std::sync::atomic::Ordering::Relaxed) {
        KEPT.with_borrow(|k| k[slot])
            .filter(|k| k.0 == id0 && k.1 == p.name)
            .map(|k| k.2)
    } else {
        None
    };
    let Plate {
        c,
        id: plate,
        stands,
    } = kept.unwrap_or_else(|| {
        let q = plate_of(p, id0, c0);
        KEPT.with_borrow_mut(|k| k[slot] = Some((id0, p.name, q)));
        q
    });
    let Some((r, across, when)) = stands else {
        return Some(Moved { up: 0, plate });
    };
    // One rigid plate: raised by the bow at its middle, tilted as the bow is
    // there, and knocked about a little by itself once it has broken.
    let share = p.risen(when, frame);
    let k = r * ONE / p.wide;
    let bump = {
        let q = ONE - mul(k, k);
        mul(q, q)
    };
    let loose = mul(share, ONE);
    let knock = |bits: u32| (bits & 0xff) as i64 * 257 - 32768;
    let mut up = mul(share, mul(p.high, bump));
    let mut slope = mul(share, p.slope(k.abs()));
    // **Split along the crown**: once it has stood, the bow opens like a pair of
    // doors. A plate by the crown is stood on its outer edge, its inner one up;
    // on the crown itself there is nothing left to stand on and it drops in.
    let open = {
        let k = ((frame - when - 20) * ONE / 45).clamp(0, ONE);
        mul(mul(k, k), 3 * ONE - 2 * k)
    };
    let (gap, door) = (m(0.16), m(0.55));
    if k.abs() < gap {
        up -= mul(open, mul(p.high, m(0.85)));
        slope -= mul(open, slope);
    } else if k.abs() < door {
        let near = ONE - (k.abs() - gap) * ONE / (door - gap);
        slope = mul(slope, ONE + mul(open, m(0.9)));
        slope -= mul(mul(open, near), m(0.55));
        up += mul(mul(open, near), m(0.9));
    }
    let far = mul(x - c.0, across.0) + mul(z - c.1, across.1);
    up += mul(slope, far);
    up += mul(loose, mul(knock(plate), m(0.8)));
    up += mul(loose, mul(mul(knock(plate >> 8), m(0.42)), x - c.0));
    up += mul(loose, mul(mul(knock(plate >> 16), m(0.42)), z - c.1));
    Some(Moved { up, plate })
}

/// A clod thrown: where from, how fast, how big, and the frame. A function of
/// the knot it came from and its number there.
fn clod(p: &Path, knot: usize, j: i64, frame: i64) -> Option<((i64, i64, i64), i64, bool)> {
    let h = hash(knot as i64, j, 7);
    let h2 = hash(knot as i64, j, 8);
    let share = |b: u32| (b & 0xff) as i64 * 257;
    let (a, b) = (p.at[knot], p.at[knot + 1]);
    let (dx, dz) = ((b.0 - a.0) / 6, (b.1 - a.1) / 6);
    let t = mul(STEP, share(h));
    let side = if h >> 31 == 0 { ONE } else { -ONE };
    let from = (a.0 + mul(dx, t), a.1 + mul(dz, t));
    // Thrown once the ground there is up and coming apart, back and aside.
    let left = p.when[knot] + (p.when[knot + 1] - p.when[knot]) * t / STEP + 32;
    let up = m(6.0) + mul(m(6.0), share(h >> 8));
    let out = mul(m(3.0) + mul(m(4.0), share(h >> 16)), side);
    let on = -mul(m(3.0), share(h2));
    let v = (mul(-dz, out) + mul(dx, on), mul(dx, out) + mul(dz, on));
    let size = m(0.6) + mul(m(0.9), share(h2 >> 8));
    let g = m(26.0);
    let base = p.high / 2;
    if frame < left {
        return None;
    }
    // Down on the ground as it will be when it gets there, in two goes, and
    // then it lies on that ground and goes where that goes.
    let mut down = 0;
    let mut t = 0;
    let mut lies = from;
    for _ in 0..2 {
        t = (up + root(up * up + 2 * g * (base - down).max(0))) * ONE / g;
        lies = (from.0 + mul(v.0, t), from.1 + mul(v.1, t));
        down = heave(p, lies.0, lies.1, left + ((t * 60) >> 16)).map_or(0, |q| q.up);
    }
    let s = (frame - left) * ONE / 60;
    if s >= t {
        let y = heave(p, lies.0, lies.1, frame).map_or(0, |q| q.up);
        return Some(((lies.0, y, lies.1), size, true));
    }
    let y = base + mul(up, s) - mul(g, mul(s, s)) / 2;
    Some(((from.0 + mul(v.0, s), y, from.1 + mul(v.1, s)), size, false))
}

fn a_path() -> Path {
    // Fifty knots, three hundred metres, turning.
    let headings: Vec<f64> = (0..50)
        .map(|k| 20.0 + 55.0 * (k as f64 / 7.0).sin() + k as f64 * 2.0)
        .collect();
    Path::new(&headings, (-60.0, -70.0), 14.0, 4.0, 11.0)
}

fn picture(p: &Path, name: &str, mid: (f64, f64), wide: f64, frame: i64, plates: bool) {
    let n = 700usize;
    let at = |i: usize, j: usize| {
        (
            m(mid.0 + (i as f64 / n as f64 - 0.5) * wide),
            m(mid.1 + (j as f64 / n as f64 - 0.5) * wide),
        )
    };
    let mut clods = Vec::new();
    for k in 0..p.n {
        for j in 0..3 {
            if let Some((c, s, _)) = clod(p, k, j, frame) {
                clods.push((c, s));
            }
        }
    }
    let height = |x: i64, z: i64| {
        let mut h = heave(p, x, z, frame).map_or(0, |q| q.up);
        for (c, s) in &clods {
            if (x - c.0).abs() < s / 2 && (z - c.2).abs() < s / 2 {
                h = h.max(c.1 + s);
            }
        }
        h as f64 / 65536.0
    };
    let mut out = format!("P6 {n} {n} 255\n").into_bytes();
    for j in 0..n {
        for i in 0..n {
            let (x, z) = at(i, j);
            let e = m(wide / n as f64);
            let h = height(x, z);
            let (gx, gz) = (
                (height(x + e, z) - h) / (wide / n as f64),
                (height(x, z + e) - h) / (wide / n as f64),
            );
            let l = (gx * gx + gz * gz + 1.0).sqrt();
            let light = ((-0.55 * -gx + 0.4 * gz + 0.75) / l).clamp(0.05, 1.0);
            let q = heave(p, x, z, frame);
            let mut c = [0.42 + h * 0.03, 0.55 + h * 0.02, 0.30];
            if h > 0.05 && gx.hypot(gz) > 1.2 {
                c = [0.45, 0.33, 0.22];
            }
            if plates && let Some(q) = q {
                let u = |s: u32| 0.35 + ((q.plate >> s) & 0xff) as f64 / 255.0 * 0.6;
                c = [u(0), u(8), u(16)];
            }
            for v in c {
                out.push(((v * light * 1.25).clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
    }
    let dir = std::env::var("HEAVE_OUT").unwrap_or_else(|_| "/tmp".into());
    std::fs::write(format!("{dir}/{name}.ppm"), out).unwrap();
}

/// Seen as a player would: a height field drawn from an eye, a column a ray.
fn seen(p: &Path, name: &str, eye: (f64, f64, f64), yaw: f64, frame: i64) {
    let (w, hgt) = (900usize, 460usize);
    let mut clods = Vec::new();
    for k in 0..p.n {
        for j in 0..3 {
            if let Some((c, s, _)) = clod(p, k, j, frame) {
                clods.push((c, s));
            }
        }
    }
    let height = |x: f64, z: f64| {
        let (x, z) = (m(x), m(z));
        let mut h = heave(p, x, z, frame).map_or(0, |q| q.up);
        for (c, s) in &clods {
            if (x - c.0).abs() < s / 2 && (z - c.2).abs() < s / 2 {
                h = h.max(c.1 + s);
            }
        }
        h as f64 / 65536.0
    };
    let mut px = vec![[150u8, 185, 215]; w * hgt];
    let f = 0.9 * w as f64;
    for i in 0..w {
        let a = yaw + (i as f64 - w as f64 / 2.0).atan2(f);
        let fix = (a - yaw).cos();
        let (mut top, mut d) = (hgt as i64, 1.0f64);
        let mut was = height(eye.0, eye.2);
        while d < 120.0 {
            let (x, z) = (eye.0 + d * a.cos(), eye.2 + d * a.sin());
            let h = height(x, z);
            let y = (hgt as f64 * 0.42 + (eye.1 - h) / (d * fix) * f) as i64;
            if y < top {
                let e = 0.12;
                let (gx, gz) = ((height(x + e, z) - h) / e, (height(x, z + e) - h) / e);
                let l = (gx * gx + gz * gz + 1.0).sqrt();
                let light = ((0.5 * gx - 0.45 * gz + 0.7) / l).clamp(0.12, 1.0);
                let steep = gx.hypot(gz) > 1.4 || (h - was) > 0.25;
                let c = if steep {
                    [0.44, 0.31, 0.2]
                } else {
                    [0.36, 0.52, 0.24]
                };
                let fog = (d / 160.0).min(1.0);
                for yy in y.max(0)..top {
                    let q = &mut px[yy as usize * w + i];
                    for (v, (c, s)) in q.iter_mut().zip(c.iter().zip([0.6, 0.72, 0.84])) {
                        *v = ((c * light * 1.4 * (1.0 - fog) + s * fog).clamp(0.0, 1.0) * 255.0)
                            as u8;
                    }
                }
                top = y.max(0);
            }
            was = h;
            d += 0.04 + d * 0.004;
        }
    }
    let mut out = format!("P6 {w} {hgt} 255\n").into_bytes();
    out.extend(px.into_iter().flatten());
    let dir = std::env::var("HEAVE_OUT").unwrap_or_else(|_| "/tmp".into());
    std::fs::write(format!("{dir}/{name}.ppm"), out).unwrap();
}

#[test]
#[ignore]
fn pictures() {
    let p = a_path();
    let at = (p.at[14].0 as f64 / 65536.0, p.at[14].1 as f64 / 65536.0);
    let when = p.when[14];
    for (k, f) in [when + 10, when + 35, when + 80, when + 400]
        .into_iter()
        .enumerate()
    {
        seen(
            &p,
            &format!("s{k}"),
            (at.0 - 24.0, 5.0, at.1 + 10.0),
            -0.35,
            f,
        );
    }
    let mid = (p.at[14].0 as f64 / 65536.0, p.at[14].1 as f64 / 65536.0);
    for (k, f) in [when + 5, when + 30, when + 60, when + 400]
        .into_iter()
        .enumerate()
    {
        picture(&p, &format!("t{k}"), mid, 60.0, f, false);
    }
    picture(&p, "plates", mid, 60.0, when + 400, true);
    // The same rule, and three things under the ground: the tail dragged, the
    // tail swimming, the long body.
    for (name, high, wide, speed, back) in [
        ("b0", 1.2, 3.6, 14.0, 9.0),
        ("b1", 4.0, 11.0, 14.0, 24.0),
        ("b2", 11.0, 38.0, 30.0, 75.0),
    ] {
        let headings: Vec<f64> = (0..50).map(|k| k as f64 * 1.5).collect();
        let q = Path::new(&headings, (0.0, 0.0), speed, high, wide);
        let at = (q.at[22].0 as f64 / 65536.0, q.at[22].1 as f64 / 65536.0);
        seen(
            &q,
            name,
            (at.0 - back * 0.9, high + 2.0, at.1 + back * 0.9),
            -0.45,
            q.when[34],
        );
    }
    let c = (40.0, 60.0);
    picture(&p, "whole", c, 330.0, 100_000, false);
}

#[test]
#[ignore]
fn costs() {
    for on in [false, true] {
        REMEMBER.store(on, std::sync::atomic::Ordering::Relaxed);
        println!("remembering plates: {on}");
        cost();
    }
}

fn cost() {
    let p = a_path();
    let frame = p.when[25] + 60;
    let time = |name: &str, spots: &[(i64, i64)]| {
        let mut sum = 0i64;
        let rounds = 200;
        let t = std::time::Instant::now();
        for r in 0..rounds {
            for &(x, z) in spots {
                sum += heave(&p, x + r, z, frame).map_or(0, |q| q.up);
            }
        }
        let ns = t.elapsed().as_nanos() as f64 / (rounds as usize * spots.len()) as f64;
        println!("{name}: {ns:.0} ns a question ({sum})");
    };
    let round = |r: f64| -> Vec<(i64, i64)> {
        (0..2000)
            .map(|k| {
                let a = k as f64 * 2.399;
                let d = r * ((k as f64 + 0.5) / 2000.0).sqrt();
                (p.at[25].0 + m(d * a.cos()), p.at[25].1 + m(d * a.sin()))
            })
            .collect()
    };
    time("on the broken ground", &round(8.0));
    time("about it, 60 m", &round(60.0));
    let far: Vec<_> = (0..2000)
        .map(|k| (m(900.0 + k as f64 * 0.1), m(-900.0)))
        .collect();
    time("nowhere near it", &far);
    let t = std::time::Instant::now();
    let mut n = 0;
    for r in 0..100 {
        for k in 0..p.n {
            for j in 0..3 {
                n += clod(&p, k, j, frame + r).is_some() as usize;
            }
        }
    }
    println!(
        "a clod: {:.0} ns each, {} of them ({n})",
        t.elapsed().as_nanos() as f64 / (100 * p.n * 3) as f64,
        p.n * 3
    );
}

/// **Nothing the burrower does later changes ground it has passed**: the ground
/// on a frame is the same from the path as known then as from the whole of it.
#[test]
fn what_is_lifted_is_settled() {
    let (mut asked, mut lifted, mut wrong, mut most) = (0, 0, 0, 0);
    let (mut clods, mut moved) = (0, 0);
    for run in 0..180i64 {
        // A path that turns as hard as it likes.
        let mut h = 0.0;
        let turns: Vec<f64> = (0..40)
            .map(|k| {
                h += (hash(run, k, 3) % 70) as f64 - 35.0;
                h
            })
            .collect();
        // The tail dragged, the tail swimming, the long body.
        let (high, wide) = [(1.2, 3.6), (4.0, 11.0), (11.0, 38.0)][run as usize % 3];
        let whole = Path::new(&turns, (run as f64 * 13.0, 0.0), 14.0, high, wide);
        for n in [6, 13, 21, 30] {
            let then = whole.known(n);
            // The last frame before the next step is decided.
            let frame = whole.when[n - 1] + (whole.when[n] - whole.when[n - 1]) - 1;
            for k in 0..600 {
                let h = hash(run * 100 + n as i64, k, 4);
                let near = whole.at[n - (h >> 29) as usize % 6];
                let x = near.0 + ((h & 0x3ff) as i64 - 512) * whole.wide / 360;
                let z = near.1 + ((h >> 10 & 0x3ff) as i64 - 512) * whole.wide / 360;
                let up = |p: &Path| heave(p, x, z, frame).map_or(0, |q| q.up);
                let (a, b) = (up(&then), up(&whole));
                asked += 1;
                lifted += (b != 0) as usize;
                wrong += (a != b) as usize;
                most = most.max((a - b).abs());
            }
            for knot in 0..n {
                for j in 0..3 {
                    let (a, b) = (clod(&then, knot, j, frame), clod(&whole, knot, j, frame));
                    clods += b.is_some() as usize;
                    moved += (a.map(|c| c.0) != b.map(|c| c.0)) as usize;
                }
            }
        }
    }
    println!(
        "{asked} asked, {lifted} on lifted ground, {wrong} changed, by at most {:.2} m; {moved} of {clods} clods",
        most as f64 / 65536.0
    );
    assert_eq!((wrong, moved), (0, 0));
}
