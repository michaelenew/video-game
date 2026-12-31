//! **The great trunk of the Underfall**, drawn from the table its solids are
//! made of (`sim::underfall::root`): the shaft from `shaft_radius`, each
//! buttress root swept along its centre line, each bough along `bough_at`.
//! The solids themselves are not drawn ([`part`]).
//!
//! **The rule** ([`OUT`], [`IN`]): where a body or a camera reaches, the
//! drawn face stands at most [`OUT`] metres outside the solids and [`IN`]
//! inside them, so what is seen is what is walked into. The bark is one
//! sheet ([`sheet`]) on all three: furrows that wander, gather, part and
//! close, and long plates between them broken at slants.

use super::*;
use look::growth;
use sim::underfall::layout::STEMS;
use sim::underfall::root::{self, BED, BOUGHS, Bough, FOOT, ROOF, ROOTS, Root};
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::{Mutex, OnceLock};

/// How far outside the solids the drawing may stand, metres.
const OUT: f32 = 0.15;
/// How far inside them, metres.
const IN: f32 = 0.5;
/// Over the lid's underside by this much, so that no lifted roof leaves a
/// gap.
const EMBED: f32 = growth::STEM_EMBED;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn m(cm: i32) -> f32 {
    cm as f32 / 100.0
}

fn cm(v: f32) -> i32 {
    (v * 100.0).round() as i32
}

/// **Is this solid a root, a swell or a bough of the trunk?** It is drawn
/// with the shaft ([`stem`]), not by itself.
pub fn part(solid: &Solid) -> bool {
    static PARTS: OnceLock<Vec<Solid>> = OnceLock::new();
    PARTS.get_or_init(root::solids).contains(solid)
}

/// **Is this solid the one the whole trunk is drawn at** ([`stem`])?
pub fn is_stem(solid: &Solid) -> bool {
    // A stem that stands wholly behind the wall that ends the pit is drawn by
    // nobody.
    is_trunk(solid) && solid.min.z.to_f32_for_render() <= sim::underfall::roof::WALL_Z as f32
}

/// **Is this solid one of the great trunks?** The trunks' own table says
/// (`sim::underfall::layout::STEMS`), by where it stands and how wide: a round
/// rock that is merely tall is a rock.
pub fn is_trunk(solid: &Solid) -> bool {
    let sim::arena::Shape::Round { bottom, .. } = solid.shape else {
        return false;
    };
    let (x, z) = solid.middle();
    let is = |v: sim::Fx, metres: i32| (v.to_f32_for_render() - metres as f32).abs() < 0.05;
    solid.material == Material::Rock
        && STEMS
            .iter()
            .any(|&(sx, sz, r, _)| is(x, sx) && is(z, sz) && is(bottom, r))
}

// ---- What is solid, asked by the drawing.

/// The round stone in the crotch of the east root and the shaft
/// (`root::KNEE`), as a solid.
fn knee() -> Solid {
    let (x, z, top, _) = root::KNEE;
    let at = |v: sim::Fx, cm: i32| (v.to_f32_for_render() - m(cm)).abs() < 0.01;
    root::solids()
        .into_iter()
        .find(|s| {
            let (mx, mz) = s.middle();
            at(s.max.y, top) && at(mx, x) && at(mz, z)
        })
        .expect("the knee is one of the trunk's solids")
}

/// The shaft's radius at a height and a bearing in radians, metres.
fn shaft_r(y: f32, a: f32) -> f32 {
    let turn = (a.rem_euclid(TAU) / TAU * 65536.0) as u32 as u16;
    m(root::shaft_radius(cm(y), turn))
}

/// [`shaft_r`] for the building of the mesh, which asks it millions of times:
/// the same sum from the same table in floating point, out from the axis in
/// the direction `(x, z)`, within a centimetre of the solids' own integers.
/// The tests hold the drawing to the integers.
fn shaft_near(y: f32, x: f32, z: f32) -> f32 {
    use sim::underfall::layout::STEMS;
    let over = y.clamp(m(FOOT), m(ROOF)) - m(FOOT);
    let high = m(ROOF) - m(FOOT);
    let (_, _, r, flare) = STEMS[0];
    let mut widest = r as f32 + (m(r * flare) - r as f32) * over / high;
    let long = x.hypot(z).max(1e-6);
    let (c, s) = (x / long, z / long);
    for &(sx, sz, top, r0, r1) in &root::SWELLS {
        if y > m(top) {
            continue;
        }
        let r = m(r0) + m(r1 - r0) * (y.max(m(FOOT)) - m(FOOT)) / (m(top) - m(FOOT));
        let off = (m(sx) * s - m(sz) * c).abs();
        if off < r {
            widest = widest.max(m(sx) * c + m(sz) * s + (r * r - off * off).sqrt());
        }
    }
    widest
}

/// How far a point of the trunk's frame stands out of the shaft.
fn proud(q: Vec3) -> f32 {
    q.x.hypot(q.z) - shaft_near(q.y, q.x, q.z)
}

/// Where the trunk's axis is, map metres.
fn axis() -> Vec3 {
    Vec3::new(m(root::AXIS.0), 0.0, m(root::AXIS.1))
}

/// The shaft and the roots' solids, in the trunk's frame (the axis is the
/// upright through the origin).
struct Probe {
    solids: Vec<Solid>,
    /// Each one's corners on the map.
    bounds: Vec<[Vec3; 2]>,
    /// Which stand over each square of the map, [`SQUARE`] metres wide.
    squares: HashMap<(i32, i32), Vec<u32>>,
    /// The faces already asked for.
    asked: Mutex<HashMap<[u32; 6], Option<f32>>>,
}

/// How wide the squares the solids are sorted into are, metres.
const SQUARE: f32 = 6.0;
/// No shaft is wider than this, metres: past it there is no need to ask.
const WIDEST: f32 = 80.0;

fn square(v: f32) -> i32 {
    (v / SQUARE).floor() as i32
}

impl Probe {
    fn new() -> Probe {
        let mut solids = root::swells();
        solids.extend((0..ROOTS.len()).flat_map(root::root_solids));
        solids.extend(root::way_solids());
        solids.push(knee());
        let f = |v: sim::Fx| v.to_f32_for_render();
        let bounds: Vec<[Vec3; 2]> = solids
            .iter()
            .map(|s| {
                [
                    Vec3::new(f(s.min.x), f(s.min.y), f(s.min.z)),
                    Vec3::new(f(s.max.x), f(s.max.y), f(s.max.z)),
                ]
            })
            .collect();
        let mut squares = HashMap::<(i32, i32), Vec<u32>>::new();
        for (n, [lo, hi]) in bounds.iter().enumerate() {
            for i in square(lo.x)..=square(hi.x) {
                for k in square(lo.z)..=square(hi.z) {
                    squares.entry((i, k)).or_default().push(n as u32);
                }
            }
        }
        Probe {
            solids,
            bounds,
            squares,
            asked: Mutex::default(),
        }
    }

    /// The solids near a point of the trunk's frame.
    fn near(&self, p: Vec3, by: f32) -> Vec<&Solid> {
        let q = p + axis();
        let (i0, k0) = (square(q.x - by), square(q.z - by));
        let mut out = Vec::new();
        for i in i0..=square(q.x + by) {
            for k in k0..=square(q.z + by) {
                for &n in self.squares.get(&(i, k)).map_or(&[][..], |v| v) {
                    let [lo, hi] = self.bounds[n as usize];
                    // Taken from the first of its squares that is looked in.
                    if i == square(lo.x).max(i0)
                        && k == square(lo.z).max(k0)
                        && q.cmpge(lo - by).all()
                        && q.cmple(hi + by).all()
                    {
                        out.push(&self.solids[n as usize]);
                    }
                }
            }
        }
        out
    }

    /// Is a point of the trunk's frame in the shaft's wood or in one of
    /// `near`?
    fn covered(near: &[&Solid], p: Vec3) -> bool {
        let out = p.x.hypot(p.z);
        if p.y >= m(FOOT) && p.y <= m(ROOF) && out < WIDEST && out < shaft_near(p.y, p.x, p.z) {
            return true;
        }
        let q = p + axis();
        let fx = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
        let (x, y, z) = (fx(q.x), fx(q.y), fx(q.z));
        near.iter()
            .any(|s| s.min.y <= y && s.max.y >= y && s.covers_at(x, z, y, sim::Fx::ZERO))
    }

    /// **How far out along `n` what is solid ends**, from `p`: `None` if
    /// that is further than a metre and a half either way.
    fn face(&self, p: Vec3, n: Vec3) -> Option<f32> {
        let key = [p.x, p.y, p.z, n.x, n.y, n.z].map(f32::to_bits);
        if let Some(&found) = self.asked.lock().expect("no panic").get(&key) {
            return found;
        }
        let found = self.seek(p, n);
        self.asked.lock().expect("no panic").insert(key, found);
        found
    }

    fn seek(&self, p: Vec3, n: Vec3) -> Option<f32> {
        // Out of it, a long way back is looked: the stepped solids stand far
        // inside the smooth face about the cleft.
        let mut near = self.near(p, 1.6);
        let in_it = Self::covered(&near, p);
        let far = if in_it { 1.6 } else { 7.0 };
        if !in_it && !Self::covered(&near, p - n * 1.0) {
            near = self.near(p, far);
        }
        let step = if in_it { 0.2 } else { -0.2 };
        let mut at = 0.0;
        loop {
            let next = at + step;
            if Self::covered(&near, p + n * next) != in_it {
                let (mut a, mut b) = (at, next);
                for _ in 0..5 {
                    let mid = (a + b) * 0.5;
                    if Self::covered(&near, p + n * mid) == in_it {
                        a = mid;
                    } else {
                        b = mid;
                    }
                }
                return Some((a + b) * 0.5);
            }
            at = next;
            if at.abs() >= far {
                return None;
            }
        }
    }
}

// ---- The bark, one sheet on everything.

/// What a sheet of bark is laid on: `w` runs across the grain, 0 to 1, and
/// `t` along it, metres.
trait Skin {
    /// Does `w` run round, 1 being 0 again?
    const ROUND: bool;
    /// Is out of it `w` then `t` (`true`), or `t` then `w`?
    const ACROSS_FIRST: bool = false;
    /// How many metres one of `w` is at `t`.
    fn across(&self, t: f32) -> f32;
    /// The point `out` metres off the smooth face, and which way out is.
    fn at(&self, w: f32, t: f32, out: f32) -> (Vec3, Vec3);
    /// How deep or proud the relief may be at `t`: the rule, where a body
    /// reaches.
    fn bound(&self, out: f32, _t: f32) -> f32 {
        out.clamp(0.02 - IN, OUT - 0.04)
    }
    /// How much of the light a hollow of its own takes at `w`, `t`, 0 to 1.
    fn dim(&self, _w: f32, _t: f32) -> f32 {
        0.0
    }
    /// How far a break may slant, of the most.
    fn shear(&self) -> f32 {
        1.0
    }
    fn kind(&self) -> u8 {
        0
    }
    /// Is `t` by an edge that the breaks must not move?
    fn held(&self, _t: f32) -> bool {
        false
    }
    /// Where the furrow that is at `w` low down has got to at `t`.
    fn gather(&self, w: f32, _t: f32) -> f32 {
        w
    }
}

/// What one quad of a sheet is.
#[derive(Clone, Copy)]
struct Quad {
    /// 0 the wall out of a furrow, 1 and 2 the halves of a plate, 3 the wall
    /// down into the next furrow.
    role: u8,
    /// How open the furrow is there, 0 to 1.
    open: f32,
    /// The plate's own number, 0 to 1.
    tone: f32,
    /// 0 bark, 1 a shelf fungus, 2 the burl.
    kind: u8,
    /// The break between one plate and the next up.
    broken: bool,
    /// In a hollow of a bough or a scar, 0 to 1.
    dim: f32,
}

/// Columns a track: the furrow's floor, a lip, the plate's middle, a lip.
const COLS: usize = 4;

/// **Lay bark on `skin`**: `tracks` furrows, rows at `ts`, `colour` of each
/// corner.
fn sheet<S: Skin>(
    kit: &mut Kit,
    skin: &S,
    seed: u32,
    tracks: usize,
    ts: &[f32],
    colour: &impl Fn(Vec3, Vec3, f32, Quad) -> [f32; 3],
) -> [Vec<Vec3>; 2] {
    let rows = ts.len();
    // The corners of its first row and its last, in order across: what a cap
    // over an end is closed to, so that no crack is left round it.
    let mut ends = [Vec::new(), Vec::new()];
    let step = 1.0 / tracks as f32;
    let cells = tracks;
    // The furrows: where each is across, and half how wide, row by row.
    let mut w = vec![0.0f32; rows * (tracks + 1)];
    let mut h = vec![0.0f32; rows * (tracks + 1)];
    for (j, &t) in ts.iter().enumerate() {
        let across = skin.across(t).max(0.1);
        let noise = |i: usize, per: f32, salt: u32| {
            vnoise(seed ^ salt, i as f32 * 7.3 + 0.5, t / per + 100.0, salt)
        };
        let row = &mut w[j * (tracks + 1)..(j + 1) * (tracks + 1)];
        for (i, v) in row.iter_mut().enumerate().take(tracks) {
            let own = 0.7 * (hash01(seed, i as u32, 211) - 0.5);
            let wander = 2.2 * (noise(i, 21.0, 1) - 0.5) + 0.7 * (noise(i, 6.0, 6) - 0.5);
            *v = (i as f32 + own + wander) * step;
        }
        // Here and there two run into one and part again: a fork.
        for i in 0..tracks {
            let join = ease((noise(i, 17.0, 3) - 0.56) * 6.0);
            let k = (i + 1) % tracks;
            if join > 0.0 && (S::ROUND || k > 0) {
                let wrap = if k == 0 { 1.0 } else { 0.0 };
                let gap = row[k] + wrap - row[i];
                row[i] += gap * 0.5 * join;
                row[k] -= gap * 0.5 * join;
            }
        }
        if !S::ROUND {
            row[0] = 0.0;
        }
        // Never across one another.
        for i in 1..tracks {
            row[i] = row[i].max(row[i - 1] + 0.02 / across);
        }
        row[tracks] = if S::ROUND { row[0] + 1.0 } else { 1.0 };
        if !S::ROUND {
            for i in (1..tracks).rev() {
                row[i] = row[i].min(row[i + 1] - 0.02 / across);
            }
        } else {
            row[tracks - 1] = row[tracks - 1].min(row[tracks] - 0.02 / across);
        }
        for i in 0..tracks {
            let wide = noise(i, 27.0, 2);
            let shut = ease((noise(i, 46.0, 4) - 0.12) * 5.0);
            let half = (0.25 + 2.9 * wide * wide) * shut;
            let gap = |i: usize| (w[j * (tracks + 1) + i + 1] - w[j * (tracks + 1) + i]) * across;
            let before = (i + tracks - 1) % tracks;
            h[j * (tracks + 1) + i] = half.min(0.34 * gap(i).min(gap(before))).max(0.02);
        }
        h[j * (tracks + 1) + tracks] = h[j * (tracks + 1)];
    }
    // The plates: each cell's columns have their own heights, sheared at
    // the breaks so that no line runs level.
    let span = ts[rows - 1] - ts[0];
    for i in 0..cells {
        // Where this cell's plates end.
        let mut breaks = Vec::new();
        let mut t = ts[0] + 5.0 + 40.0 * hash01(seed, i as u32, 214);
        let mut n = 0u32;
        while t < ts[0] + span - 3.0 {
            if let Some(j) = ts.iter().position(|&v| v >= t)
                && j + 2 < rows
            {
                let slant = (hash01(seed, i as u32 * 131 + n, 215) - 0.5) * 9.0 * skin.shear();
                breaks.push((j, slant));
            }
            t += 24.0 + 44.0 * hash01(seed, i as u32 * 131 + n, 216);
            n += 1;
        }
        let mut high = [vec![0.0f32; rows], vec![0.0f32; rows], vec![0.0f32; rows]];
        for (c, col) in high.iter_mut().enumerate() {
            let side = c as f32 * 0.5 - 0.5;
            for (j, v) in col.iter_mut().enumerate() {
                let mut off = 0.0;
                for &(b, slant) in &breaks {
                    let near = 1.0 - (j as f32 - b as f32 - 0.5).abs() / 5.0;
                    off += slant * side * near.max(0.0);
                }
                if skin.held(ts[j]) {
                    off = 0.0;
                }
                *v = (ts[j] + off).clamp(ts[0], ts[rows - 1]);
            }
            for &(b, _) in breaks.iter().filter(|b| !skin.held(ts[b.0])) {
                col[b + 1] = col[b + 1].min(col[b] + 0.45);
            }
            col[0] = ts[0];
            col[rows - 1] = ts[rows - 1];
            for j in 1..rows {
                col[j] = col[j].max(col[j - 1]);
            }
        }
        // The plate's segment at a row, and how proud it stands there.
        let segment = |j: usize| breaks.iter().filter(|b| b.0 < j).count() as u32;
        let tone = |j: usize| hash01(seed, i as u32 * 977 + segment(j), 217);
        let level = |j: usize| {
            let s = segment(j);
            let from = s.checked_sub(1).map_or(0, |k| breaks[k as usize].0);
            let to = breaks.get(s as usize).map_or(rows, |b| b.0);
            let f = (j - from.min(j)) as f32 / (to - from).max(1) as f32;
            0.04 - 0.14 * f - 0.08 * tone(j)
        };
        let next = (i + 1) % tracks;
        // One corner: which of the five columns of the cell, at which row.
        let corner = |c: usize, j: usize| -> (Vec3, Vec3) {
            let at = j * (tracks + 1);
            let t = match c {
                1..=3 => high[c - 1][j],
                _ => ts[j],
            };
            let across = skin.across(t).max(0.1);
            let (a, b) = (w[at + i], w[at + i + 1]);
            let (ha, hb) = (h[at + i] / across, h[at + i + 1] / across);
            let open = |k: usize| ease((h[at + k] - 0.1) / 0.9);
            let broken = breaks.iter().any(|b| b.0 + 1 == j);
            let lip = level(j) + if broken { 0.1 } else { 0.0 };
            let under = breaks.iter().any(|b| b.0 == j);
            let lip = if under { lip - 0.22 } else { lip };
            let (mut u, out) = match c {
                0 => (a, -0.08 - 0.37 * open(i)),
                1 => (a + ha, lip),
                2 => {
                    let v = vnoise(seed, i as f32 * 3.1, t / 9.0, 220);
                    let crack = ease((v - 0.55) * 5.0);
                    let mid = a + ha + (b - hb - a - ha) * (0.3 + 0.4 * tone(j));
                    (mid, lip + 0.11 - 0.32 * crack)
                }
                3 => (b - hb, lip),
                _ => (b, -0.08 - 0.37 * open(next)),
            };
            if !S::ROUND {
                u = u.clamp(0.0, 1.0);
            }
            skin.at(skin.gather(u, t), t, skin.bound(out, t))
        };
        let mut low: [(Vec3, Vec3); COLS + 1] = std::array::from_fn(|c| corner(c, 0));
        let last = if !S::ROUND && i + 1 == cells {
            COLS + 1
        } else {
            COLS
        };
        ends[0].extend(low.iter().take(last).map(|c| c.0));
        ends[1].extend((0..last).map(|c| corner(c, rows - 1).0));
        // `j` numbers the rows of the heights and of the furrows alike.
        #[allow(clippy::needless_range_loop)]
        for j in 0..rows - 1 {
            let up: [(Vec3, Vec3); COLS + 1] = std::array::from_fn(|c| corner(c, j + 1));
            let at = j * (tracks + 1);
            for c in 0..COLS {
                let q = [low[c].0, low[c + 1].0, up[c + 1].0, up[c].0];
                let hint = low[c].1 + up[c + 1].1;
                let turn = if S::ACROSS_FIRST { 1.0 } else { -1.0 };
                let n = ((q[2] - q[0]).cross(q[3] - q[1]) * turn).normalize_or(hint);
                let what = Quad {
                    kind: skin.kind(),
                    role: c as u8,
                    open: match c {
                        0 => ease((h[at + i] - 0.1) / 0.9),
                        3 => ease((h[at + i + 1] - 0.1) / 0.9),
                        _ => 0.0,
                    },
                    tone: tone(j),
                    broken: (c == 1 || c == 2) && breaks.iter().any(|b| b.0 == j),
                    dim: skin.dim((i as f32 + 0.5) * step, ts[j]),
                };
                let rgb = q.map(|p| colour(p, n, (i as f32 + c as f32 * 0.25) * step, what));
                // Wound by the grid, not by guessing from a sliver's own
                // first triangle: a face turned the wrong way is a hole.
                let v: [u32; 4] = std::array::from_fn(|k| kit.vert(q[k], n, rgb[k], 1.0));
                let order = if S::ACROSS_FIRST {
                    [0, 1, 2, 0, 2, 3]
                } else {
                    [0, 2, 1, 0, 3, 2]
                };
                kit.i.extend(order.map(|k| v[k]));
            }
            low = up;
        }
    }
    ends
}

/// **An end closed**: a fan from the middle of `ring` to its own corners,
/// seen from the side `out`.
fn cap(kit: &mut Kit, ring: &[Vec3], out: Vec3, rgb: [f32; 3]) {
    let middle = ring.iter().sum::<Vec3>() / ring.len().max(1) as f32;
    for k in 0..ring.len() {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        if a.distance_squared(b) > 1e-6 {
            kit.poly(&[middle, a, b], out, rgb);
        }
    }
}

/// Rows from `a` to `b`, `step(t)` apart.
fn rows(a: f32, b: f32, step: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut out = vec![a];
    let mut t = a;
    while t < b {
        let s = step(t);
        t = if t + s * 1.4 >= b { b } else { t + s };
        out.push(t);
    }
    out
}

/// The bearing from the axis of each root where it leaves the shaft, and how
/// high its crest is there.
fn leaves() -> Vec<(f32, f32)> {
    ROOTS
        .iter()
        .filter(|r| r.name != "its fork")
        .map(|r| {
            let len = root::root_length(r);
            let mut s = 0;
            loop {
                let n = root::root_at(r, s);
                let (x, z) = (m(n.x) - axis().x, m(n.z) - axis().z);
                let a = z.atan2(x);
                if x.hypot(z) > shaft_r(m(n.crest), a) || s >= len {
                    return (a, m(n.crest));
                }
                s += 100;
            }
        })
        .collect()
}

struct Shaft {
    leaves: Vec<(f32, f32)>,
}

/// Over this the crease where a bough leaves the shaft is filled.
const WEB_FROM: f32 = 68.0;

/// **The shaft's face with its boughs grown together with it**, out of
/// anybody's reach: along the bearing `a`, out to where the smooth union of
/// the shaft and the boughs ends. A bough's own face stands proud of this
/// except in the crease, which is what this fills.
fn webbed(y: f32, a: f32) -> f32 {
    let shaft = shaft_near(y, a.cos(), a.sin());
    let fill = 17.0 * ease((y - WEB_FROM) / 14.0);
    if fill <= 0.0 {
        return shaft;
    }
    let ray = Vec2::new(a.cos(), a.sin());
    // Under the hollows at a bough's head, so that they stay hollows.
    let sunk = 1.6 + 9.0 * ease((y - 106.0) / 16.0);
    let boughs: [(Vec2, f32); 4] = std::array::from_fn(|k| {
        let (c, r) = Limb::new(k).section(y);
        (Vec2::new(c.x, c.z), r - sunk)
    });
    let inside = |r: f32| {
        boughs.iter().fold(r - shaft, |d, &(c, br)| {
            let e = (ray * r).distance(c) - br;
            let h = (fill - (d - e).abs()).max(0.0) / fill;
            d.min(e) - h * h * fill * 0.25
        }) <= 0.01
    };
    let mut lo = shaft;
    while lo < 160.0 && inside(lo + 2.0) {
        lo += 2.0;
    }
    let mut hi = lo + 2.0;
    for _ in 0..7 {
        let mid = (lo + hi) * 0.5;
        if inside(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

impl Skin for Shaft {
    const ROUND: bool = true;

    fn across(&self, y: f32) -> f32 {
        TAU * shaft_r(y, 0.0)
    }

    /// Out of reach the furrows go deeper.
    fn bound(&self, out: f32, y: f32) -> f32 {
        let up = ease((y - 68.0) / 8.0);
        (out * (1.0 + 1.6 * up)).clamp(0.02 - IN - 0.8 * up, OUT - 0.04 + 0.2 * up)
    }

    fn at(&self, w: f32, y: f32, out: f32) -> (Vec3, Vec3) {
        let a = w * TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        // Over the roof the shaft goes on as it was under it.
        let low = y.min(m(ROOF));
        let r = webbed(low, a) + out;
        (d * r + Vec3::Y * y, d)
    }

    /// The furrows lean a little and gather to where each root leaves.
    fn gather(&self, w: f32, y: f32) -> f32 {
        let mut a = w * TAU + 0.0016 * y;
        for &(at, crest) in &self.leaves {
            let k = 0.55 * (-(y - crest * 0.7).max(0.0) / 34.0).exp();
            let d = (a - at + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
            a -= k * d * (-(d / 0.17).powi(2)).exp();
        }
        a / TAU
    }
}

/// The shaft in the open. Its folds follow the axes of the lake swells,
/// turning as they climb, and swell into the four elbows of the crown.
/// Keep the lower face against the solid until well above head height.
pub(super) struct Shoulder {
    base: Vec3,
    radius: f32,
    fork: f32,
    turn: f32,
    tip: f32,
}

impl Shoulder {
    const FLARE: f32 = 20.;
    const ROW_STEP: f32 = 2.;

    /// Continue the centre line through the topmost spray. Two kinks
    /// where it changes course, as the large lower branches leave it.
    pub(super) fn axis(&self, y: f32) -> Vec3 {
        let f = (y / self.fork).min(1.);
        let wild = ease((y - Self::FLARE) / (self.fork * 0.28));
        let lean = self.radius * wild * Vec3::new(0.19 * f, 0., -0.13 * (4. * f).sin());
        let u = ((y - self.fork) / (self.tip - self.fork)).clamp(0., 1.);
        let d = Vec3::new(self.turn.cos(), 0., self.turn.sin());
        let shift = d * (0.46 * (5. * u).sin() - 0.71 * u)
            + d.cross(Vec3::Y) * (0.22 * (8. * u).sin() + 0.27 * u);
        self.base + Vec3::Y * y + lean + shift * (self.tip - self.fork) * 0.26
    }
}

/// Bearing shared by the raised grain and the bough growing out of it.
pub(super) fn elbow(i: usize, turn: f32, fraction: f32) -> f32 {
    let (x, z, ..) = root::SWELLS[i];
    (z as f32).atan2(x as f32) + turn + fraction * 0.62
}

impl Skin for Shoulder {
    const ROUND: bool = true;

    fn across(&self, y: f32) -> f32 {
        TAU * self.radius * (1. - 0.5 * (y / self.fork).min(1.))
    }

    // Keep a ring at the start of the flare. A break in the previous
    // row can pull this ring down and draw a chord into the walk.
    fn held(&self, y: f32) -> bool {
        (Self::FLARE - Self::ROW_STEP..=Self::FLARE).contains(&y)
    }

    fn bound(&self, out: f32, y: f32) -> f32 {
        out.clamp(-0.26, OUT - 0.04) * (1. + 2. * ease((y - Self::FLARE) / 15.))
    }

    fn gather(&self, w: f32, y: f32) -> f32 {
        w + 0.62 * y / self.fork / TAU
    }

    fn at(&self, w: f32, y: f32, out: f32) -> (Vec3, Vec3) {
        let a = w * TAU;
        let d = Vec3::new(a.cos(), 0., a.sin());
        let f = y / self.fork;
        let wild = ease((y - Self::FLARE) / (self.fork * 0.28));
        let split = ((y - self.fork) / (self.tip - self.fork)).max(0.);
        let mut folds = -0.08;
        for i in 0..root::SWELLS.len() {
            let delta = a - elbow(i, self.turn, f);
            folds += 0.24 * (8. * (delta.cos() - 1.)).exp();
        }
        let taper = 1. - 0.94 * split;
        let r = self.radius * (1. - 0.5 * f.min(1.) + wild * folds) * taper;
        (self.axis(y) + d * (r + out * taper), d)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn shoulder(
    kit: &mut Kit,
    base: Vec3,
    radius: f32,
    fork: f32,
    turn: f32,
    tip: f32,
    seed: u32,
    moss: [f32; 3],
) -> Shoulder {
    let skin = Shoulder {
        base,
        radius,
        fork,
        turn,
        tip,
    };
    let great = radius > 20.;
    let tracks = if great { 80 } else { 32 };
    let ts = rows(0., tip, |y| {
        if y > fork {
            if great { 9. } else { 4.7 }
        } else if y < Shoulder::FLARE {
            Shoulder::ROW_STEP
        } else if great {
            5.
        } else {
            2.5
        }
    });
    let [_, high] = sheet(kit, &skin, seed, tracks, &ts, &|p, n, w, q| {
        // Work in tree space so crossing a streaming tile cannot change
        // the bark. Treat the first band above the soil like a damp root.
        let mut local = p - base;
        local.y = ((local.y - 9.).max(0.) + 2.).min(84.);
        bark_colour(seed, moss, local, n, w, q)
    });
    cap(kit, &high, Vec3::Y, growth::bark_at(fork));
    skin
}

/// A buttress root's face: from the bed on one side, over the crest, to the
/// bed on the other.
struct Buttress<'a> {
    r: &'a Root,
    probe: &'a Probe,
}

/// The points of a root's section.
const SECTION: usize = 14;
/// How far from a corner of the section the rounding starts, metres.
const ROUNDED: f32 = 1.3;

impl Buttress<'_> {
    /// Is it one of the toes at the water (`root::ROOTS`, the last four)?
    fn toe(&self) -> bool {
        ROOTS.iter().skip(8).any(|t| std::ptr::eq(t, self.r))
    }

    /// The section at `s` metres along: `(aside, height)` points with the
    /// corners rounded inward.
    fn section(&self, s: f32) -> [Vec2; SECTION] {
        let n = root::root_at(self.r, cm(s));
        let (bed, crest) = (m(BED), m(n.crest).max(m(BED) + 0.6));
        let p = [
            Vec2::new(-m(n.foot), bed),
            Vec2::new(-m(n.half), crest),
            Vec2::new(m(n.half), crest),
            Vec2::new(m(n.foot), bed),
        ];
        let mut out = [p[0]; SECTION];
        let mut k = 1;
        for c in 1..3 {
            let to = |q: Vec2| {
                let d = q - p[c];
                p[c] + d.normalize_or_zero() * ROUNDED.min(d.length() * 0.45)
            };
            let (a, b) = (to(p[c - 1]), to(p[c + 1]));
            // Three points of the flank or the top before the corner.
            let from = out[k - 1];
            for i in 1..=2 {
                out[k] = from.lerp(a, i as f32 / 2.0);
                k += 1;
            }
            for i in 1..=3 {
                let t = i as f32 / 3.0;
                out[k] = a.lerp(p[c], t).lerp(p[c].lerp(b, t), t);
                k += 1;
            }
        }
        let from = out[k - 1];
        for i in 1..=(SECTION - k) {
            out[k + i - 1] = from.lerp(p[3], i as f32 / (SECTION - 11) as f32);
        }
        out
    }

    fn length(&self) -> f32 {
        m(root::root_length(self.r))
    }

    /// The centre line's point at `s`, in the trunk's frame, and the way
    /// across it.
    fn line(&self, s: f32) -> (Vec3, Vec3) {
        let n = root::root_at(self.r, cm(s));
        let by = (m(n.foot) * 0.8).max(2.0);
        let (a, b) = (
            root::root_at(self.r, cm(s - by)),
            root::root_at(self.r, cm(s + by)),
        );
        let along = Vec3::new(m(b.x - a.x), 0.0, m(b.z - a.z)).normalize_or(Vec3::X);
        let at = Vec3::new(m(n.x), 0.0, m(n.z)) - axis();
        (at, Vec3::new(-along.z, 0.0, along.x))
    }

    /// The smooth point at a share `w` of the way round the section at `s`,
    /// and which way out of it is.
    fn smooth(&self, w: f32, s: f32) -> (Vec3, Vec3) {
        let sec = self.section(s);
        let total: f32 = sec.windows(2).map(|v| v[0].distance(v[1])).sum();
        let mut left = w.clamp(0.0, 1.0) * total;
        let mut k = 0;
        while k + 2 < SECTION && left > sec[k].distance(sec[k + 1]) {
            left -= sec[k].distance(sec[k + 1]);
            k += 1;
        }
        let len = sec[k].distance(sec[k + 1]).max(1e-4);
        let q = sec[k].lerp(sec[k + 1], (left / len).clamp(0.0, 1.0));
        // The normal turns smoothly from one stretch to the next.
        let normal = |k: usize| {
            let d = (sec[k + 1] - sec[k]).normalize_or(Vec2::X);
            Vec2::new(-d.y, d.x)
        };
        let f = (left / len).clamp(0.0, 1.0);
        let near = if f < 0.5 {
            normal(k.saturating_sub(1)).lerp(normal(k), f + 0.5)
        } else {
            normal(k).lerp(normal((k + 1).min(SECTION - 2)), f - 0.5)
        }
        .normalize_or(Vec2::Y);
        let (at, side) = self.line(s);
        (
            at + side * q.x + Vec3::Y * q.y,
            (side * near.x + Vec3::Y * near.y).normalize_or(Vec3::Y),
        )
    }
}

impl Skin for Buttress<'_> {
    const ROUND: bool = false;
    const ACROSS_FIRST: bool = true;

    /// A break that slants far cuts a chord across a root's bends.
    fn shear(&self) -> f32 {
        0.3
    }

    fn held(&self, s: f32) -> bool {
        let (from, to, _) = self.r.cleft;
        to > 0 && s > m(from) - 5.0 && s < m(to) + 5.0
    }

    fn across(&self, s: f32) -> f32 {
        let sec = self.section(s);
        sec.windows(2).map(|v| v[0].distance(v[1])).sum()
    }

    fn at(&self, w: f32, s: f32, out: f32) -> (Vec3, Vec3) {
        let (mut p, mut n) = self.smooth(w, s);
        // **A toe is a root awash, not a slab** (its solids are one straight
        // box): its ends are drawn in to a round, its back sags and humps,
        // and its corners are turned over -- all inside what may be cut
        // from a solid.
        if self.toe() {
            let (at, _) = self.line(s);
            let end = 1.0 - ease(s.min(self.length() - s) / 2.6);
            let lump = vnoise(0x70e, s / 1.7, w * 5.0, 61);
            let pull = 0.45 * end + 0.3 * lump;
            let inward = Vec3::new(at.x - p.x, 0.0, at.z - p.z).normalize_or_zero();
            p += inward * pull - Vec3::Y * (0.3 * end + 0.18 * (1.0 - lump));
            n = (n - inward * (1.2 * end)).normalize_or(n);
        }
        // **Held to the rule**: where the stepped solids stand off the
        // smooth face the drawing goes with them, here and half a row to
        // either side, so that no flat of the mesh cuts a step's corner.
        let (mut low, mut high) = (f32::MIN, f32::MAX);
        for by in [-0.5, 0.0, 0.5] {
            let (q, m) = if by == 0.0 {
                (p, n)
            } else {
                self.smooth(w, (s + by).clamp(0.0, self.length()))
            };
            if let Some(d) = self.probe.face(q, m) {
                low = low.max(d - IN + 0.07);
                high = high.min(d + OUT - 0.05);
            }
        }
        // Where a step is too tall for both, halfway.
        let out = if low <= high {
            out.clamp(low, high)
        } else {
            (low + high) * 0.5
        };
        (p + n * out, n)
    }
}

/// A bough of the head, out of the shaft and into the lid. Its head breaks
/// into ribs of unequal width with dark gaps between, and it swells and
/// hollows on the way, so that its outline is never one clean curve.
struct Limb {
    b: &'static Bough,
    k: u32,
}

impl Limb {
    fn new(k: usize) -> Limb {
        Limb {
            b: &BOUGHS[k],
            k: k as u32,
        }
    }

    fn section(&self, y: f32) -> (Vec3, f32) {
        let top = self.b.rows[self.b.rows.len() - 1].0;
        let low = self.b.rows[0].0;
        let (x, z, r) = root::bough_at(self.b, cm(y).clamp(low, top)).unwrap_or((0, 0, 100));
        (Vec3::new(m(x), y, m(z)), m(r))
    }

    /// How far into a gap between two ribs the bearing `a` is at `y`.
    fn gap(&self, a: f32, y: f32) -> f32 {
        let v = vnoise(
            4099 + self.k,
            a.cos() * 3.6 + 9.0 + y / 90.0,
            a.sin() * 3.6 + 9.0,
            240,
        );
        ease((0.46 - v) * 7.0) * ease((y - 104.0 - 14.0 * v) / 14.0)
    }

    /// The swellings, a knot and its hollow, metres off the smooth face.
    fn lumps(&self, a: f32, y: f32) -> f32 {
        let v = vnoise(
            7001 + self.k,
            a.cos() * 2.2 + 9.0,
            a.sin() * 2.2 + y / 13.0,
            241,
        );
        let grown = ease((y - 76.0) / 10.0);
        let at = hash01(self.k, 1, 242) * TAU;
        let high = 88.0 + 14.0 * hash01(self.k, 2, 242);
        let d = (a - at + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
        let from = (d * 4.0).hypot((y - high) / 6.0);
        // A ring proud round a sunken eye.
        let knot = 3.0 * ease(1.0 - (from - 1.0).abs()) - 2.5 * ease(1.0 - from);
        grown * ((v - 0.62) * 6.0 + knot)
    }
}

impl Skin for Limb {
    const ROUND: bool = true;

    fn across(&self, y: f32) -> f32 {
        TAU * self.section(y).1
    }

    fn bound(&self, out: f32, _y: f32) -> f32 {
        (out * 2.6).clamp(-1.3, 0.3)
    }

    fn dim(&self, w: f32, y: f32) -> f32 {
        let a = w * TAU;
        // And a long scar down one side.
        let at = hash01(self.k, 3, 243) * TAU;
        let d = (a - at + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
        let scar = ease(1.0 - (d * 9.0).hypot((y - 108.0) / 17.0));
        self.gap(a, y).max(scar)
    }

    fn at(&self, w: f32, y: f32, out: f32) -> (Vec3, Vec3) {
        let a = w * TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        let (c, r) = self.section(y);
        let shape = self.lumps(a, y) - 10.0 * self.gap(a, y);
        (c + d * (r + out + shape), d)
    }
}

/// **No flat of the shaft breaks the rule where it is reached**: a flat
/// between two columns cuts across a swell's crease or edge, outside it or
/// deep inside, so the corners of any that does are moved.
fn ease_shaft(kit: &mut Kit) {
    let key = |p: [f32; 3]| p.map(|v| (v * 100.0).round() as i32);
    // What each flat breaks the rule by, asked again only when it has moved.
    let mut found: Vec<Option<(f32, f32)>> = vec![None; kit.i.len() / 3];
    for _ in 0..12 {
        // By corner: how far it must go in, and how far out.
        let mut by = HashMap::<[i32; 3], (f32, f32)>::new();
        for (t, found) in kit.i.chunks(3).zip(&mut found) {
            let v = [0, 1, 2].map(|k| Vec3::from(kit.p[t[k] as usize]));
            let (over, under) = *found.get_or_insert_with(|| {
                let (mut over, mut under) = (0.0f32, 0.0f32);
                if v[0].y.min(v[1].y).min(v[2].y) <= 67.0 {
                    for u in 0..=6 {
                        for w in 0..=6 - u {
                            let q = v[0]
                                + (v[1] - v[0]) * (u as f32 / 6.0)
                                + (v[2] - v[0]) * (w as f32 / 6.0);
                            let d = proud(q);
                            over = over.max(d - (OUT - 0.07));
                            under = under.max(-d - (IN - 0.012));
                        }
                    }
                }
                (over, under)
            });
            if over > 0.0 || under > 0.0 {
                for p in v {
                    let e = by.entry(key(p.to_array())).or_insert((0.0, 0.0));
                    *e = (e.0.max(over), e.1.max(under));
                }
            }
        }
        if by.is_empty() {
            break;
        }
        let mut moved = vec![false; kit.p.len()];
        for (p, moved) in kit.p.iter_mut().zip(&mut moved) {
            if let Some(&(over, under)) = by.get(&key(*p)) {
                let q = Vec3::from(*p);
                let flat = Vec3::new(q.x, 0.0, q.z).normalize_or_zero();
                // A corner never goes past the rule itself.
                let d = proud(q);
                let to = (d - over + under).clamp(0.018 - IN, OUT - 0.09);
                let to = (q + flat * (to - d)).to_array();
                *moved = to != *p;
                *p = to;
            }
        }
        for (t, found) in kit.i.chunks(3).zip(&mut found) {
            if t.iter().any(|&v| moved[v as usize]) {
                *found = None;
            }
        }
    }
}

/// What [`ease_shaft`] could not move without breaking the rule the other
/// way is cut: every side of a flat that still breaks it gets a corner in its
/// middle, held to the rule, and the flats that share that side are cut with
/// it, so that there is no crack. The kit holds the shaft alone here.
fn split_shaft(kit: &mut Kit) {
    type Key = ([i32; 3], [i32; 3]);
    let key = |p: [f32; 3]| p.map(|v| (v * 100.0).round() as i32);
    let edge = |a: [f32; 3], b: [f32; 3]| -> Key {
        let (a, b) = (key(a), key(b));
        if a < b { (a, b) } else { (b, a) }
    };
    // Whether each flat is new, and so not yet measured.
    let mut fresh = vec![true; kit.i.len() / 3];
    for _ in 0..7 {
        let mut marked = std::collections::HashSet::<Key>::new();
        for (t, _) in kit.i.chunks(3).zip(&fresh).filter(|(_, fresh)| **fresh) {
            let v = [0, 1, 2].map(|k| Vec3::from(kit.p[t[k] as usize]));
            if v[0].y.min(v[1].y).min(v[2].y) > 67.0 {
                continue;
            }
            let bad = (0..=6).any(|u| {
                (0..=6 - u).any(|w| {
                    let q =
                        v[0] + (v[1] - v[0]) * (u as f32 / 6.0) + (v[2] - v[0]) * (w as f32 / 6.0);
                    let d = proud(q);
                    d > OUT - 0.01 || d < 0.01 - IN
                })
            });
            if bad {
                for k in 0..3 {
                    marked.insert(edge(v[k].to_array(), v[(k + 1) % 3].to_array()));
                }
            }
        }
        if marked.is_empty() {
            return;
        }
        let old = std::mem::take(&mut kit.i);
        fresh.clear();
        for t in old.chunks(3) {
            let v = [t[0], t[1], t[2]];
            let mid: [Option<u32>; 3] = std::array::from_fn(|k| {
                let (a, b) = (v[k] as usize, v[(k + 1) % 3] as usize);
                marked.contains(&edge(kit.p[a], kit.p[b])).then(|| {
                    let q = (Vec3::from(kit.p[a]) + Vec3::from(kit.p[b])) * 0.5;
                    let flat = Vec3::new(q.x, 0.0, q.z).normalize_or_zero();
                    let d = proud(q);
                    let q = q + flat * (d.clamp(0.06 - IN, OUT - 0.08) - d);
                    let n = (Vec3::from(kit.n[a]) + Vec3::from(kit.n[b])).normalize_or(flat);
                    let c = std::array::from_fn(|i| (kit.c[a][i] + kit.c[b][i]) * 0.5);
                    kit.p.push(q.to_array());
                    kit.n.push(n.to_array());
                    kit.c.push(c);
                    kit.p.len() as u32 - 1
                })
            });
            // Turned so that the cut sides come first.
            let cut = mid.iter().flatten().count();
            let first = (0..3)
                .find(|&k| match cut {
                    1 => mid[k].is_some(),
                    2 => mid[(k + 2) % 3].is_none(),
                    _ => true,
                })
                .unwrap_or(0);
            let [a, b, c] = std::array::from_fn(|k| v[(first + k) % 3]);
            let [ab, bc, ca] = std::array::from_fn(|k| mid[(first + k) % 3]);
            match (ab, bc, ca) {
                (Some(x), Some(y), Some(z)) => {
                    kit.i.extend([a, x, z, x, b, y, z, y, c, x, y, z]);
                }
                (Some(x), Some(y), None) => kit.i.extend([a, x, c, x, b, y, x, y, c]),
                (Some(x), None, None) => kit.i.extend([a, x, c, x, b, c]),
                _ => kit.i.extend([a, b, c]),
            }
            fresh.resize(kit.i.len() / 3, cut > 0);
        }
    }
}

/// The points of a limb's section.
const BRANCH: usize = 15;

/// A limb of the way: a flat back to run on, round shoulders, and a narrower
/// belly, as its solids are.
struct Branch<'a> {
    l: &'a root::Limb,
    probe: &'a Probe,
}

impl Branch<'_> {
    fn length(&self) -> f32 {
        m(root::limb_length(self.l))
    }

    /// The section at `s`: `(aside, height)`, from under the middle round by
    /// one side, over the back and down the other.
    fn section(&self, s: f32) -> [Vec2; BRANCH] {
        let n = root::limb_at(self.l, cm(s));
        let (h, top) = (m(n.half), m(n.top));
        let deep = m(root::limb_deep(n.half));
        // A thin end keeps its width all the way down.
        let (belly, under) = if h <= 2.0 { (0.96, 0.92) } else { (0.66, 0.6) };
        let r = (0.3 * h).min(0.7);
        let half = [
            (0.0, -deep),
            (under * h, -deep),
            (belly * h, -0.62 * deep),
            (belly.max(0.93) * h, -0.52 * deep),
            (h, -0.32 * deep),
            (h, -r),
            (h - r * 0.7, -r * 0.2),
            (h - r * 1.6, 0.0),
        ];
        std::array::from_fn(|k| {
            let (x, y) = half[if k < 8 { k } else { 14 - k }];
            let x = if k < 8 { -x } else { x };
            Vec2::new(x, top + y)
        })
    }

    fn line(&self, s: f32) -> (Vec3, Vec3) {
        let n = root::limb_at(self.l, cm(s));
        let by = m(n.half).max(1.0);
        let (a, b) = (
            root::limb_at(self.l, cm(s - by)),
            root::limb_at(self.l, cm(s + by)),
        );
        let along = Vec3::new(m(b.x - a.x), 0.0, m(b.z - a.z)).normalize_or(Vec3::X);
        let at = Vec3::new(m(n.x), 0.0, m(n.z)) - axis();
        (at, Vec3::new(-along.z, 0.0, along.x))
    }

    fn smooth(&self, w: f32, s: f32) -> (Vec3, Vec3) {
        let sec = self.section(s);
        let total: f32 = sec.windows(2).map(|v| v[0].distance(v[1])).sum();
        let mut left = w.rem_euclid(1.0) * total;
        let mut k = 0;
        while k + 2 < BRANCH && left > sec[k].distance(sec[k + 1]) {
            left -= sec[k].distance(sec[k + 1]);
            k += 1;
        }
        let f = (left / sec[k].distance(sec[k + 1]).max(1e-4)).clamp(0.0, 1.0);
        let q = sec[k].lerp(sec[k + 1], f);
        let d = (sec[k + 1] - sec[k]).normalize_or(Vec2::X);
        let n = Vec2::new(-d.y, d.x);
        let (at, side) = self.line(s);
        (
            at + side * q.x + Vec3::Y * q.y,
            (side * n.x + Vec3::Y * n.y).normalize_or(Vec3::Y),
        )
    }
}

/// The offset off a smooth point that keeps the rule, nearest to `out`.
fn held(probe: &Probe, p: Vec3, n: Vec3, out: f32) -> f32 {
    match probe.face(p, n) {
        Some(d) => out.clamp(d - IN + 0.1, d + OUT - 0.05),
        None => out,
    }
}

impl Skin for Branch<'_> {
    const ROUND: bool = true;
    const ACROSS_FIRST: bool = true;

    fn shear(&self) -> f32 {
        0.2
    }

    fn across(&self, s: f32) -> f32 {
        let sec = self.section(s);
        sec.windows(2).map(|v| v[0].distance(v[1])).sum()
    }

    fn at(&self, w: f32, s: f32, out: f32) -> (Vec3, Vec3) {
        let (p, n) = self.smooth(w, s);
        // The grain's furrows are shallow on a thing run along; the face is
        // held to its solids here and a little way to either side.
        let (mut low, mut high) = (f32::MIN, f32::MAX);
        for by in [-0.35, 0.0, 0.35] {
            let (q, m) = self.smooth(w, (s + by).clamp(0.0, self.length()));
            if let Some(d) = self.probe.face(q, m) {
                low = low.max(d - IN + 0.1);
                high = high.min(d + OUT - 0.05);
            }
        }
        let want = out * 0.5;
        let out = if low <= high {
            want.clamp(low, high)
        } else {
            (low + high) * 0.5
        };
        (p + n * out, n)
    }
}

/// A thing turned about its own upright: a collar, the burl, a shelf.
struct Turned<'a> {
    at: Vec3,
    /// `(radius, height)` from the middle underneath to the middle on top.
    profile: [Vec2; 6],
    /// How knobbed it is, metres.
    knobs: f32,
    kind: u8,
    probe: &'a Probe,
}

impl<'a> Turned<'a> {
    fn new(s: &Solid, kind: u8, knobs: f32, probe: &'a Probe) -> Turned<'a> {
        let f = |v: sim::Fx| v.to_f32_for_render();
        let sim::arena::Shape::Round { bottom, top, .. } = s.shape else {
            panic!("round");
        };
        let (under, r) = (f(bottom), f(top));
        let (low, high) = (f(s.min.y), f(s.max.y));
        let (x, z) = s.middle();
        let lip = (high - low) * 0.22;
        Turned {
            at: Vec3::new(f(x), 0.0, f(z)) - axis(),
            profile: [
                Vec2::new(0.05, low),
                Vec2::new(under, low),
                Vec2::new((under + r) * 0.5, (low + high) * 0.5),
                Vec2::new(r, high - lip),
                Vec2::new(r - lip.min(0.45), high),
                Vec2::new(0.05, high),
            ],
            knobs,
            kind,
            probe,
        }
    }

    fn length(&self) -> f32 {
        self.profile.windows(2).map(|v| v[0].distance(v[1])).sum()
    }

    fn point(&self, t: f32) -> (Vec2, Vec2) {
        let mut left = t.clamp(0.0, self.length());
        let mut k = 0;
        while k + 2 < self.profile.len() && left > self.profile[k].distance(self.profile[k + 1]) {
            left -= self.profile[k].distance(self.profile[k + 1]);
            k += 1;
        }
        let (a, b) = (self.profile[k], self.profile[k + 1]);
        let d = (b - a).normalize_or(Vec2::X);
        (
            a.lerp(b, (left / a.distance(b).max(1e-4)).clamp(0.0, 1.0)),
            Vec2::new(d.y, -d.x),
        )
    }
}

impl Skin for Turned<'_> {
    const ROUND: bool = true;

    fn kind(&self) -> u8 {
        self.kind
    }

    fn shear(&self) -> f32 {
        0.1
    }

    fn across(&self, t: f32) -> f32 {
        TAU * self.point(t).0.x.max(0.4)
    }

    fn at(&self, w: f32, t: f32, out: f32) -> (Vec3, Vec3) {
        let a = w * TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        let (q, n) = self.point(t);
        let p = self.at + d * q.x + Vec3::Y * q.y;
        let n = (d * n.x + Vec3::Y * n.y).normalize_or(Vec3::Y);
        let knob = vnoise(311, a.cos() * 4.0 + 9.0, a.sin() * 4.0 + t * 0.9, 312) - 0.5;
        let want = out * 0.5 + self.knobs * knob;
        (p + n * held(self.probe, p, n, want), n)
    }
}

/// A flat piece of bark of a kind, for the caps.
fn plain(kind: u8) -> Quad {
    Quad {
        role: 2,
        open: 0.0,
        tone: 0.5,
        kind,
        broken: false,
        dim: 0.0,
    }
}

/// **A splinter**: sides of unequal height, each running up to its own
/// tooth, inside its round solid. Pale heartwood streaked along the grain,
/// bark on the third of it that was the outside.
fn splinter(
    kit: &mut Kit,
    seed: u32,
    at: Vec3,
    (from, top): (f32, f32),
    (foot, point): (f32, f32),
    colour: &impl Fn(Vec3, Vec3, f32, Quad) -> [f32; 3],
) {
    const SIDES: usize = 9;
    let tall = top - from;
    let ring = |k: usize, up: f32| {
        let k = k % SIDES;
        let a = std::f32::consts::TAU * k as f32 / SIDES as f32;
        let r = foot + (point - foot) * up;
        let ragged = 0.75 + 0.3 * hash01(seed, k as u32, 1);
        at + Vec3::new(a.cos(), 0.0, a.sin()) * r * ragged + Vec3::Y * (from + tall * up)
    };
    for k in 0..SIDES {
        let high = 0.45 + 0.4 * hash01(seed, k as u32, 2);
        let tooth = (ring(k, high) + ring(k + 1, high)) * 0.5
            + Vec3::Y * tall * (0.15 + 0.4 * hash01(seed, k as u32, 3)).min(1.0 - high);
        let (a, b, c, d) = (
            ring(k, 0.0),
            ring(k + 1, 0.0),
            ring(k + 1, high),
            ring(k, high),
        );
        let out = ((a + b) * 0.5 - at).with_y(0.0).normalize_or(Vec3::X);
        let pale = look::tint::mix(
            growth::BARK_HEART,
            growth::SPLINTER_PALE,
            hash01(seed, k as u32, 4),
        );
        let (low, high_rgb) = if k < SIDES / 3 {
            let bark = colour((a + c) * 0.5, out, 0.3, plain(0));
            (bark, bark)
        } else {
            (look::tint::mix(pale, growth::BARK_HEART, 0.7), pale)
        };
        kit.poly(&[a, b, c, d], out, low);
        kit.poly(&[d, c, tooth], out, high_rgb);
    }
}

/// Both ends of a turned thing, closed.
fn closed(
    kit: &mut Kit,
    ends: &[Vec<Vec3>; 2],
    kind: u8,
    colour: &impl Fn(Vec3, Vec3, f32, Quad) -> [f32; 3],
) {
    for (ring, out) in [(&ends[0], Vec3::NEG_Y), (&ends[1], Vec3::Y)] {
        let at = ring.iter().sum::<Vec3>() / ring.len().max(1) as f32;
        cap(kit, ring, out, colour(at, out, 0.5, plain(kind)));
    }
}

/// The trunk's pieces as meshes of one kit, in the trunk's frame at map
/// heights. Each piece's first vertex is noted, the shaft's first.
fn tree(
    seed: u32,
    colour: &(impl Fn(Vec3, Vec3, f32, Quad) -> [f32; 3] + Sync),
) -> (Kit, Vec<usize>) {
    let end = m(ROOF) + EMBED;
    let probe = &Probe::new();
    // Each piece is built by itself, side by side where there are cores for
    // it (a page has one), and they are put together in this order.
    let mut pieces: Vec<Piece> = Vec::new();
    pieces.push(Box::new(move |kit, _| {
        let ys = rows(m(FOOT), end, |y| {
            if y < -1.0 {
                3.5
            } else if y < 16.0 {
                1.3
            } else if y < 66.0 {
                1.9
            } else {
                // Out of everybody's reach: longer rows.
                4.8
            }
        });
        let shaft = Shaft { leaves: leaves() };
        sheet(kit, &shaft, seed, 76, &ys, colour);
        ease_shaft(kit);
        split_shaft(kit);
    }));
    for (k, r) in ROOTS.iter().enumerate() {
        pieces.push(Box::new(move |kit, _| {
            let skin = Buttress { r, probe };
            let len = skin.length();
            // As many furrows as its girth at the bark wants.
            let girth = skin.across(0.0).min(150.0);
            let tracks = ((girth / 4.2) as usize).clamp(5, 30);
            let mut ss = rows(0.0, len, |_| 1.1);
            // **The cleft's two walls**: a row at each lip and one at each foot,
            // and none between them sheared, so that no bark crosses the gap.
            let (lo, hi, _) = r.cleft;
            if hi > 0 {
                let (lo, hi) = (m(lo), m(hi));
                ss.retain(|&s| [lo, hi].iter().all(|&e| (s - e).abs() > 0.5));
                ss.extend([lo, lo + 0.06, hi - 0.06, hi]);
                ss.sort_by(f32::total_cmp);
            }
            let ends = sheet(
                kit,
                &skin,
                seed ^ ((k as u32 + 1) * 7919),
                tracks,
                &ss,
                colour,
            );
            // Both ends: the one in the shaft and the one under the water.
            for (ring, at, back) in [(&ends[0], 0.0, 3.0f32.min(len)), (&ends[1], len, len - 3.0)] {
                let (here, side) = skin.line(at);
                let out = side.cross(Vec3::Y);
                let out = if out.dot(here - skin.line(back).0) < 0.0 {
                    -out
                } else {
                    out
                };
                // A toe's end is out in the open: bark, not the dark of a
                // hole.
                let rgb = if skin.toe() {
                    colour(here + Vec3::Y * 0.5, out, 0.5, plain(0))
                } else {
                    [0.05, 0.06, 0.05]
                };
                cap(kit, ring, out, rgb);
            }
        }));
    }
    for (k, l) in root::LIMBS.iter().enumerate() {
        pieces.push(Box::new(move |kit, from| {
            let skin = Branch { l, probe };
            let len = skin.length();
            let tracks = ((skin.across(0.0) / 2.8) as usize).clamp(7, 18);
            let seed = seed ^ ((k as u32 + 1) * 15_485_863);
            let ss = rows(0.0, len, |_| 0.8);
            let ends = sheet(kit, &skin, seed, tracks, &ss, colour);
            // The broken tip, and the butt.
            let (at, _) = skin.line(len);
            cap(
                kit,
                &ends[1],
                at - skin.line(len - 2.0).0,
                growth::BARK_HEART,
            );
            let (at, _) = skin.line(0.0);
            cap(kit, &ends[0], at - skin.line(2.0).0, growth::BARK_HEART);
            // The swollen collar it grows from.
            from.push(kit.len());
            let skin = Turned::new(&root::collar(l), 0, 0.5, probe);
            let ts = rows(0.0, skin.length(), |_| 0.9);
            let ends = sheet(kit, &skin, seed ^ 5, 16, &ts, colour);
            closed(kit, &ends, 0, colour);
        }));
    }
    for (k, r) in root::RESTS.iter().enumerate() {
        pieces.push(Box::new(move |kit, _| {
            let burl = k == 0;
            let (kind, knobs) = if burl { (2, 1.1) } else { (1, 0.25) };
            let skin = Turned::new(&root::rest_solid(r), kind, knobs, probe);
            let ts = rows(0.0, skin.length(), |_| 0.7);
            let ends = sheet(kit, &skin, seed ^ ((k as u32 + 9) * 7717), 22, &ts, colour);
            closed(kit, &ends, kind, colour);
        }));
    }
    // The splinters standing behind the broken stair: torn wood, pale
    // inside, with a strip of bark still on one side.
    pieces.push(Box::new(move |kit, _| {
        for (k, &(x, z, from, top, foot, point)) in root::SPLINTERS.iter().enumerate() {
            let at = Vec3::new(m(x), 0.0, m(z)) - axis();
            splinter(
                kit,
                seed ^ (0x51 + k as u32),
                at,
                (m(from), m(top)),
                (m(foot), m(point)),
                colour,
            );
        }
    }));
    // The knee in the east root's crotch: a burl, flat on top, where a body
    // stands.
    pieces.push(Box::new(move |kit, _| {
        let skin = Turned::new(&knee(), 2, 0.6, probe);
        let ts = rows(0.0, skin.length(), |_| 1.4);
        let ends = sheet(kit, &skin, seed ^ 0x6e33, 16, &ts, colour);
        closed(kit, &ends, 2, colour);
    }));
    for (k, bough) in BOUGHS.iter().enumerate() {
        pieces.push(Box::new(move |kit, _| {
            // All of a bough is out of reach: long rows.
            let ys = rows(m(bough.rows[0].0), end, |_| 4.6);
            let seed = seed ^ ((k as u32 + 1) * 104_729);
            let ends = sheet(kit, &Limb::new(k), seed, 38, &ys, colour);
            // Where it leaves the shaft its foot stands out of it: closed, from
            // below. Its head is in the roof.
            let (at, _) = Limb::new(k).section(m(bough.rows[0].0));
            let rgb = colour(at, Vec3::NEG_Y, 0.5, plain(0));
            cap(kit, &ends[0], Vec3::NEG_Y, rgb);
        }));
    }
    let (mut kit, mut from) = (Kit::new(), Vec::new());
    for (piece, inner) in built(pieces) {
        let base = kit.p.len() as u32;
        from.push(kit.len());
        from.extend(inner.iter().map(|v| v + base as usize));
        kit.p.extend(piece.p);
        kit.n.extend(piece.n);
        kit.c.extend(piece.c);
        kit.i.extend(piece.i.iter().map(|i| i + base));
    }
    // A flat with two corners in one place is nothing to draw.
    let p = &kit.p;
    let apart = |a: u32, b: u32| {
        Vec3::from(p[a as usize]).distance_squared(Vec3::from(p[b as usize])) > 1e-8
    };
    kit.i = kit
        .i
        .chunks(3)
        .filter(|t| apart(t[0], t[1]) && apart(t[1], t[2]) && apart(t[2], t[0]))
        .flatten()
        .copied()
        .collect();
    (kit, from)
}

/// What builds one piece of the trunk into its own kit, noting where any
/// part after its first begins.
type Piece<'a> = Box<dyn FnOnce(&mut Kit, &mut Vec<usize>) + Send + 'a>;

/// Every piece built, in the order given: side by side on the engine's task
/// pool, which in a page is one thread.
fn built(pieces: Vec<Piece>) -> Vec<(Kit, Vec<usize>)> {
    let pool = bevy::tasks::ComputeTaskPool::get_or_init(Default::default);
    pool.scope(|scope| {
        for piece in pieces {
            scope.spawn(async move {
                let (mut kit, mut from) = (Kit::new(), Vec::new());
                piece(&mut kit, &mut from);
                (kit, from)
            });
        }
    })
}

/// Is the drawing the plain grey of the shape alone?
const GREY: bool = false;

/// **The colour of one corner of the bark**: by height with no edge
/// anywhere, plate by plate, dark in the furrows and under the breaks, mossed
/// where the wet lies.
fn bark_colour(seed: u32, moss: [f32; 3], at: Vec3, n: Vec3, w: f32, q: Quad) -> [f32; 3] {
    if GREY {
        return [0.5, 0.5, 0.5];
    }
    let noise = |x: f32, z: f32, salt: u32| vnoise(seed ^ salt, x + 300.0, z + 300.0, salt);
    // The height the colour goes by wanders, so that nothing changes level;
    // little by the water, so that no crest a body walks is taken for foot.
    let wander = 22.0 * (noise(at.x / 23.0 + at.y / 41.0, at.z / 23.0, 230) - 0.5)
        + 8.0 * (noise(at.x / 7.0, at.z / 7.0 + at.y / 13.0, 231) - 0.5);
    let y = at.y + wander * ease((at.y - 2.0) / 18.0);
    let base = growth::bark_at(y);
    let streak = noise(w * 700.0, at.y / 9.0, 232);
    let patch = noise(at.x / 6.0 + at.y / 17.0, at.z / 6.0, 233);
    let tone = 0.65 * q.tone + 0.55 * streak - 0.1;
    let mut col = growth::bark_plate(base, tone, patch);
    let dark = growth::bark_furrow(base);
    col = match q.role {
        0 => look::tint::mix(col, dark, 0.1 + 0.9 * q.open),
        3 => look::tint::mix(col, dark, 0.05 + 0.65 * q.open),
        2 => col.map(|v| (v * 1.08).min(1.0)),
        _ => col,
    };
    if q.kind == 1 {
        // A shelf of fungus: pale, banded ring by ring, not bark's furrows.
        let ring = noise(at.x / 40.0, n.y * 3.0 + at.y * 2.3, 236);
        let band = noise((at.x + at.z) * 0.9, at.y * 4.0, 237);
        col = growth::shelf(ring, n.y);
        col = col.map(|v| (v * (0.85 + 0.3 * band)).clamp(0.0, 1.0));
    } else if q.kind == 2 {
        // The burl: knotted wood, whorl in whorl.
        let whorl = noise(at.x / 1.7 + at.y / 2.9, at.z / 1.7, 238);
        col = look::tint::mix(col, dark, ease(1.0 - (whorl - 0.5).abs() * 9.0));
    }
    if q.broken && q.kind == 0 {
        col = look::tint::mix(col, dark, 0.5);
    }
    col = look::tint::mix(col, dark, 0.85 * q.dim);
    // Moss in clumps: on the tops of roots, low on the wet side, and in the
    // shelter under a ledge of bark.
    let clump = 0.65 * noise(at.x / 4.5 + at.y / 11.0, at.z / 4.5, 234)
        + 0.35 * noise(at.x / 1.3, at.z / 1.3 + at.y / 1.9, 235);
    let fade = |from: f32, over: f32| ease((from - at.y) / over);
    let top = ease((n.y - 0.35) * 3.0) * ease((clump - 0.54) * 7.0) * fade(62.0, 30.0);
    let low = ease((clump - 0.6) * 6.0) * fade(22.0, 16.0);
    let under = if q.broken {
        ease((clump - 0.45) * 5.0) * fade(60.0, 30.0)
    } else {
        0.0
    };
    let grown = top.max(low).max(under);
    let green = moss.map(|v| (v * (0.45 + 0.9 * clump)).clamp(0.0, 1.0));
    col = look::tint::mix(col, green, 0.85 * grown);
    let wet = 1.0 - ease((at.y - 0.4 - 0.8 * patch) / 0.9);
    // A back just clear of the water dries: soaked dark it was a flat slab.
    let wet = wet * (1.0 - 0.75 * ease((n.y - 0.5) * 3.0));
    look::tint::mix(col, growth::BARK_WET, 0.8 * wet)
}

/// **The great trunk**, about its shaft's middle. **Built once and kept**
/// ([`load`]): the streaming draws a solid again each time a player comes
/// back to it, and gets a copy.
pub fn stem(s: &Solid, p: &Palette) -> Mesh {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let middle = (f(s.min.y) + f(s.max.y)) * 0.5;
    let mut mesh = load(p).clone();
    if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(ps)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        ps.iter_mut().for_each(|v| v[1] -= middle);
    }
    mesh
}

/// The bark's own seed: the one the tests hold to the solids.
const SEED: u32 = 7;

static BUILT: OnceLock<Mesh> = OnceLock::new();

/// **The trunk's mesh, at map heights, made if nobody has made it**: asked
/// for where a run that stands in the pit is loading, so that no frame in
/// play makes it.
pub fn load(p: &Palette) -> &'static Mesh {
    BUILT.get_or_init(|| build(SEED, p))
}

fn build(seed: u32, p: &Palette) -> Mesh {
    // The great fall is the light on this side of the basin: its bearing.
    let fall = &sim::underfall::rent::FALLS[0];
    let lit_from = Vec2::new(
        (fall.x[0] + fall.x[1]) as f32 * 0.5 - STEMS[0].0 as f32,
        fall.tip as f32 - STEMS[0].1 as f32,
    )
    .normalize_or(Vec2::X);
    let moss = p.moss();
    let colour = |at: Vec3, n: Vec3, w: f32, q: Quad| bark_colour(seed, moss, at, n, w, q);
    let (mut kit, _) = tree(seed, &colour);
    let lent = p.bounce(0.0);
    kit.recolour(0, |_, n, c| {
        let flat = Vec2::new(n.x, n.z).normalize_or(Vec2::X);
        let towards = 0.5 + 0.5 * flat.dot(lit_from);
        let lift = 0.56 + 0.5 * towards * towards + 0.2 * n.y.max(0.0);
        let gain = (lent.gain * lift).max(1.0);
        [
            c[0] * lent.tint[0],
            c[1] * lent.tint[1],
            c[2] * lent.tint[2],
            gain,
        ]
    });
    worn(&mut kit, lent.tint);
    kit.build()
}

/// **Two places the eye has to be told about.** The broken face of the forked
/// root is pale torn wood, not bark's dark planks; and the arched root's first
/// metres, which lie in the shade of the face where the eye should go on, are
/// worn pale on their back and catch the light off the water. All found from
/// the tables.
fn worn(kit: &mut Kit, tint: [f32; 3]) {
    // Under the pit's own light, as the bark round it is.
    let linear = |c: [f32; 3]| {
        let c = look::tint::linear(c);
        [c[0] * tint[0], c[1] * tint[1], c[2] * tint[2]]
    };
    let heart = linear(growth::BARK_HEART);
    let pale = linear(growth::SPLINTER_PALE);
    let mix = |a: [f32; 4], b: [f32; 3], t: f32| {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3],
        ]
    };
    // The lips of the forked root's cleft, each with the way along the root.
    let broken: Vec<(Vec3, Vec3, f32)> = ROOTS
        .iter()
        .filter(|r| r.name == "the forked root" && r.cleft.1 > 0)
        .flat_map(|r| {
            [r.cleft.0, r.cleft.1].map(|s| {
                let (n, on) = (root::root_at(r, s), root::root_at(r, s + 100));
                let at = Vec3::new(m(n.x), 0.0, m(n.z)) - axis();
                let along = Vec3::new(m(on.x - n.x), 0.0, m(on.z - n.z)).normalize_or(Vec3::X);
                (at, along, m(n.crest))
            })
        })
        .collect();
    let arch: Vec<Vec3> = root::LIMBS
        .iter()
        .filter(|l| l.name == root::ARCH)
        .flat_map(|l| l.nodes.windows(2))
        .flat_map(|w| {
            let at = |j: &root::Joint| Vec3::new(m(j.x), m(j.top), m(j.z)) - axis();
            let (a, b) = (at(&w[0]), at(&w[1]));
            (0..4).map(move |k| a.lerp(b, k as f32 / 4.0))
        })
        .collect();
    // The toes' own lines.
    let toes: Vec<Vec3> = ROOTS
        .iter()
        .skip(8)
        .flat_map(|r| {
            (0..=root::root_length(r)).step_by(150).map(move |s| {
                let n = root::root_at(r, s);
                Vec3::new(m(n.x), 0.0, m(n.z)) - axis()
            })
        })
        .collect();
    // The arch's far end is the burl's; its start is where one comes on to
    // it from the forked root: the tables write it from the burl down.
    let start = arch.last().copied().unwrap_or(Vec3::ZERO);
    kit.recolour(0, |p, n, c| {
        let mut c = c;
        for &(at, along, crest) in &broken {
            let off = Vec2::new(p.x - at.x, p.z - at.z).length();
            let facing = Vec2::new(n.x, n.z).dot(Vec2::new(along.x, along.z)).abs();
            if off < 6.5 && p.y < crest + 0.4 && p.y > 1.0 && facing > 0.45 {
                let grain = vnoise(0x9a1, p.x * 2.3 + p.z * 2.3, p.y * 0.25, 62);
                let torn = vnoise(0x9a2, p.x * 0.9, p.y * 1.4 + p.z * 0.9, 63);
                // Warm wood, streaked along the grain: dark splits, a
                // few pale fresh ones.
                let wood = [0, 1, 2].map(|i| {
                    let dark = heart[i] * 0.35;
                    let base = dark + (heart[i] - dark) * ease((grain - 0.25) * 4.0);
                    base + (pale[i] - base) * ease((grain - 0.68) * 6.0)
                });
                c = mix(c, wood, 0.7 * ease((torn - 0.12) * 4.0));
            }
        }
        // The toes: a back clear of the water is a lighter, warmer wood than
        // the shade it lies in, so that it is seen to be root.
        let toe = toes
            .iter()
            .map(|a| Vec2::new(a.x - p.x, a.z - p.z).length_squared())
            .fold(f32::MAX, f32::min)
            .sqrt();
        if toe < 4.0 && p.y < 2.0 && p.y > 0.1 {
            let back = ease((n.y - 0.3) * 2.0);
            let ridge = vnoise(0x9a3, p.x * 1.6, p.z * 1.6, 64);
            c = mix(c, heart, back * 0.45 * ease((ridge - 0.3) * 3.0));
            c[3] *= 1.0 + 0.8 * back;
        }
        let near = arch
            .iter()
            .map(|a| a.distance_squared(p))
            .fold(f32::MAX, f32::min)
            .sqrt();
        let lit = (1.0 - ease((near - 3.5) / 3.0)) * (1.0 - ease((p.distance(start) - 9.0) / 9.0));
        if lit > 0.0 {
            c = mix(c, heart, 0.55 * lit * ease((n.y - 0.3) * 2.0));
            c[3] *= 1.0 + 1.1 * lit;
        }
        c
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Every trunk of the table is drawn as a trunk, and nothing else
    /// is**: an 18 m round rock on a hill was drawn as a second giant tree.
    #[test]
    fn only_the_tables_stems_are_trunks() {
        let round = |x: i32, z: i32, r: i32, (low, high): (i32, i32)| {
            let f = sim::Fx::from_int;
            Solid {
                min: sim::V3::new(f(x - r), f(low), f(z - r)),
                max: sim::V3::new(f(x + r), f(high), f(z + r)),
                material: Material::Rock,
                shape: sim::arena::Shape::Round {
                    bottom: f(r),
                    top: f(r / 2),
                    hollow: sim::Fx::ZERO,
                },
            }
        };
        let roof = sim::underfall::layout::SHELF_UNDER;
        for (x, z, r, _) in STEMS {
            assert!(
                is_trunk(&round(x, z, r, (-5, roof))),
                "the stem at {x}, {z}"
            );
        }
        let (x, z, r, _) = STEMS[0];
        assert!(is_stem(&round(x, z, r, (-5, roof))));
        let stone = round(-100, 300, 6, (2, 20));
        assert!(!is_trunk(&stone) && !is_stem(&stone));
        let look = crate::arenas::PlaceLook::of(
            sim::arena::all()
                .find(|a| a.id == ArenaId::UNDERFALL)
                .expect("the pit"),
        );
        let (mesh, _, _) = crate::arenas::solid_mesh(&stone, Vec3::ZERO, false, &look, true)
            .expect("a tall rock is drawn");
        assert!(mesh.count_vertices() < 20_000, "drawn as the trunk");
    }

    /// **The trunk is inside its budget, drawn once**: at most 200 000
    /// triangles sent, and no empty mesh, which stops the browser.
    #[test]
    fn the_trunk_is_one_mesh_inside_its_budget() {
        let mesh = load(&look::palette::of(ArenaId::UNDERFALL));
        let tris = mesh.indices().map_or(0, |i| i.len() / 3);
        assert!(mesh.count_vertices() > 0 && tris > 0, "the trunk is empty");
        assert!(tris <= 200_000, "{tris} triangles");
    }

    /// The ways out from a point a face is looked for in.
    fn ways(n: Vec3) -> [Vec3; 15] {
        let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z).normalize_or(Vec3::Y);
        [
            n,
            -n,
            Vec3::X,
            -Vec3::X,
            Vec3::Y,
            -Vec3::Y,
            Vec3::Z,
            -Vec3::Z,
            d(n.x, 0.0, n.z),
            d(1.0, 1.0, 0.0),
            d(-1.0, 1.0, 0.0),
            d(0.0, 1.0, 1.0),
            d(0.0, 1.0, -1.0),
            d(1.0, 0.0, 1.0),
            d(-1.0, 0.0, -1.0),
        ]
    }

    /// The square of how far a point is from a triangle.
    fn off(p: Vec3, t: &[Vec3; 3]) -> f32 {
        let [a, b, c] = *t;
        let (ab, ac, ap) = (b - a, c - a, p - a);
        let n = ab.cross(ac);
        let nn = n.length_squared().max(1e-9);
        let u = ap.cross(ac).dot(n) / nn;
        let v = ab.cross(ap).dot(n) / nn;
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
            return (ap.dot(n)).powi(2) / nn;
        }
        [(a, b), (b, c), (c, a)]
            .iter()
            .map(|&(a, b)| {
                let d = b - a;
                let s = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                p.distance_squared(a + d * s)
            })
            .fold(f32::MAX, f32::min)
    }

    /// Points all over the faces of the shaft and of `solids`, each with the
    /// way out of its own face.
    fn faces(solids: &[Solid]) -> Vec<(Vec3, Vec3)> {
        let f = |v: sim::Fx| v.to_f32_for_render();
        let mut out = Vec::new();
        for k in 0..400 {
            let a = k as f32 / 400.0 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            for j in 0..69 {
                let y = -3.0 + j as f32;
                out.push((d * shaft_r(y, a) + Vec3::Y * y, d));
            }
        }
        for s in solids {
            let (lo, hi) = (f(s.min.y).max(-3.0), f(s.max.y).min(66.0));
            if hi <= lo {
                continue;
            }
            let (mx, mz) = s.middle();
            let mid = Vec3::new(f(mx), 0.0, f(mz)) - axis();
            let steps = |len: f32| (len / 0.9).ceil().max(1.0) as usize;
            // The sides and the top, as rings from the middle out.
            let mut put = |x: f32, z: f32, y: f32, n: Vec3| {
                out.push((mid + Vec3::new(x, y, z), n));
            };
            match s.shape {
                sim::arena::Shape::Round { bottom, top, .. } => {
                    let r = |y: f32| {
                        let t = (y - f(s.min.y)) / (f(s.max.y) - f(s.min.y));
                        f(bottom) + (f(top) - f(bottom)) * t
                    };
                    let round = steps(TAU * r(lo).max(r(hi)));
                    for k in 0..round {
                        let a = k as f32 / round as f32 * TAU;
                        let (c, sn) = (a.cos(), a.sin());
                        for j in 0..=steps(hi - lo) {
                            let y = lo + (hi - lo) * j as f32 / steps(hi - lo) as f32;
                            put(c * r(y), sn * r(y), y, Vec3::new(c, 0.0, sn));
                        }
                        if f(s.max.y) <= 66.0 {
                            for j in 0..steps(r(hi)) {
                                let q = r(hi) * j as f32 / steps(r(hi)) as f32;
                                put(c * q, sn * q, hi, Vec3::Y);
                            }
                        }
                    }
                }
                sim::arena::Shape::Turned {
                    half,
                    half_wide,
                    cos,
                    sin,
                } => {
                    let (h, w) = (f(half), f(half_wide));
                    let along = Vec3::new(f(cos), 0.0, f(sin));
                    let side = Vec3::new(-along.z, 0.0, along.x);
                    let (nu, nv) = (steps(2.0 * h), steps(2.0 * w));
                    for i in 0..=nu {
                        for k in 0..=nv {
                            let u = -h + 2.0 * h * i as f32 / nu as f32;
                            let v = -w + 2.0 * w * k as f32 / nv as f32;
                            let at = along * u + side * v;
                            if f(s.max.y) <= 66.0 {
                                put(at.x, at.z, hi, Vec3::Y);
                            }
                            let edge = (i == 0 || i == nu) || (k == 0 || k == nv);
                            if !edge {
                                continue;
                            }
                            let n = if i == 0 {
                                -along
                            } else if i == nu {
                                along
                            } else if k == 0 {
                                -side
                            } else {
                                side
                            };
                            for j in 0..=steps(hi - lo) {
                                let y = lo + (hi - lo) * j as f32 / steps(hi - lo) as f32;
                                put(at.x, at.z, y, n);
                            }
                        }
                    }
                }
                sim::arena::Shape::Box | sim::arena::Shape::Deck { .. } => {
                    panic!("no box in the trunk")
                }
            }
        }
        out
    }

    /// **The drawn face of the great trunk is where the solids are**, shaft
    /// and roots, wherever a body or a camera reaches: no point of the drawing
    /// more than [`OUT`] outside what is solid, and no point of the face of
    /// what is solid more than [`IN`] from the drawing.
    #[test]
    fn the_great_shaft_is_drawn_where_it_is_solid() {
        let (kit, from) = tree(7, &|_, _, _, _| [0.5; 3]);
        let (mut out, mut inside) = (0.0f32, 0.0f32);
        for t in kit.i.chunks(3) {
            if t[0] as usize >= from[1] {
                continue;
            }
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(kit.p[t[k] as usize]));
            const N: usize = 6;
            for u in 0..=N {
                for v in 0..=N - u {
                    let (u, v) = (u as f32 / N as f32, v as f32 / N as f32);
                    let q = a + (b - a) * u + (c - a) * v;
                    if q.y < m(FOOT) || q.y > 66.0 {
                        continue;
                    }
                    let d = q.x.hypot(q.z) - shaft_r(q.y, q.z.atan2(q.x));
                    out = out.max(d);
                    inside = inside.max(-d);
                }
            }
        }
        println!("shaft: out {out:.3} m, inside {inside:.3} m");
        assert!(out <= OUT, "drawn {out} m outside the solid");
        assert!(inside <= IN, "drawn {inside} m inside the solid");
    }

    /// The same asked of the roots, which their stepped solids do not let a
    /// smooth face keep everywhere (docs/world/look20/trunk/README.md). A
    /// measurement, not a check:
    /// `./scripts/cargo.sh test --release -p game forms::bark -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement for the engine lead"]
    fn the_great_trunks_roots_against_their_solids() {
        let (kit, from) = tree(7, &|_, _, _, _| [0.5; 3]);
        let probe = Probe::new();
        let boughs = from.len() - BOUGHS.len();
        let begun = std::time::Instant::now();
        let _ = tree(7, &|_, _, _, _| [0.5; 3]);
        println!("piece: the tree builds in {:?}", begun.elapsed());
        let mut proud = Vec::new();
        let mut asked = 0u32;
        let mut tris = Vec::new();
        let mut cells = std::collections::HashMap::<(i32, i32, i32), Vec<u32>>::new();
        let cell = |v: f32| (v / 3.0).floor() as i32;
        for t in kit.i.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(kit.p[t[k] as usize]));
            let n = Vec3::from(kit.n[t[0] as usize]);
            let piece = from.partition_point(|&v| v <= t[0] as usize) - 1;
            if a.y.min(b.y).min(c.y) > 68.0 {
                continue;
            }
            let (lo, hi) = (a.min(b).min(c) - IN, a.max(b).max(c) + IN);
            for x in cell(lo.x)..=cell(hi.x) {
                for y in cell(lo.y)..=cell(hi.y) {
                    for z in cell(lo.z)..=cell(hi.z) {
                        cells.entry((x, y, z)).or_default().push(tris.len() as u32);
                    }
                }
            }
            tris.push([a, b, c]);
            // The boughs are over the reach, and held by their own rows.
            if piece >= boughs {
                continue;
            }
            let longest = a.distance(b).max(b.distance(c)).max(c.distance(a));
            let cuts = ((longest / 1.2).ceil() as usize).clamp(1, 5);
            for u in 0..=cuts {
                for v in 0..=cuts - u {
                    let (u, v) = (u as f32 / cuts as f32, v as f32 / cuts as f32);
                    let q = a + (b - a) * u + (c - a) * v;
                    if q.y < -3.0 || q.y > 66.0 {
                        continue;
                    }
                    asked += 1;
                    let near = probe.near(q, 2.0);
                    if Probe::covered(&near, q) {
                        continue;
                    }
                    let by = [OUT, 0.3, 0.6, 1.0, 1.6]
                        .iter()
                        .position(|&by| ways(n).iter().any(|&d| Probe::covered(&near, q + d * by)));
                    if by != Some(0) {
                        proud.push((piece, q, by.unwrap_or(5)));
                    }
                }
            }
        }
        let mut shy = Vec::new();
        let mut shown = 0u32;
        for (p, n) in faces(&probe.solids) {
            if p.y < -3.0 || p.y > 66.0 {
                continue;
            }
            let near = probe.near(p, 0.5);
            if Probe::covered(&near, p + n * 0.05) {
                continue;
            }
            shown += 1;
            let d = cells
                .get(&(cell(p.x), cell(p.y), cell(p.z)))
                .map_or(f32::MAX, |l| {
                    l.iter()
                        .map(|&k| off(p, &tris[k as usize]))
                        .fold(f32::MAX, f32::min)
                });
            if d > IN * IN {
                shy.push((p, d.sqrt().min(9.0)));
            }
        }
        println!("outside: {} of {asked} drawn points", proud.len());
        for k in 0..from.len() {
            let mine: Vec<_> = proud.iter().filter(|p| p.0 == k).collect();
            if let Some(worst) = mine.iter().max_by_key(|p| p.2) {
                let classes: Vec<usize> = (1..6)
                    .map(|c| mine.iter().filter(|p| p.2 == c).count())
                    .collect();
                println!(
                    "  piece {k}: {classes:?} (to 0.3, 0.6, 1, 1.6, more), worst at {:?}",
                    worst.1 + axis()
                );
            }
        }
        println!(
            "inside: {} of {shown} points of the solids' faces",
            shy.len()
        );
        let over = |v: f32| shy.iter().filter(|p| p.1 > v).count();
        println!("  over 0.8: {}, over 1.2: {}", over(0.8), over(1.2));
        let mut worst = shy.clone();
        worst.sort_by(|a, b| b.1.total_cmp(&a.1));
        for p in worst.iter().step_by((worst.len() / 16).max(1)) {
            println!("  {:?} by {}", p.0 + axis(), p.1);
        }
        // By root and how far along it, what is over 0.3 m out or 0.8 m in.
        let bad = proud
            .iter()
            .filter(|p| p.2 >= 2)
            .map(|p| (p.1, "out"))
            .chain(shy.iter().filter(|p| p.1 > 0.8).map(|p| (p.0, "in")));
        let mut stretches = std::collections::BTreeMap::<(usize, &str), Vec<i32>>::new();
        for (p, way) in bad {
            let limb = root::LIMBS
                .iter()
                .enumerate()
                .flat_map(|(k, l)| {
                    let probe = &probe;
                    let skin = Branch { l, probe };
                    (0..=(skin.length() / 2.0) as usize).map(move |i| {
                        let n = root::limb_at(l, i as i32 * 200);
                        let at = Vec3::new(m(n.x), m(n.top), m(n.z)) - axis();
                        (
                            ROOTS.len() + k,
                            i as i32 * 2,
                            at.distance(p) - m(n.half) * 1.5,
                        )
                    })
                })
                .min_by(|a, b| a.2.total_cmp(&b.2));
            if let Some((k, s, d)) = limb
                && d < 0.0
            {
                stretches.entry((k, way)).or_default().push(s);
                continue;
            }
            let nearest = ROOTS
                .iter()
                .enumerate()
                .flat_map(|(k, r)| {
                    (0..=root::root_length(r) / 200)
                        .map(move |i| (k, i * 2, root::root_at(r, i * 200)))
                })
                .map(|(k, s, n)| {
                    let at = Vec3::new(m(n.x), p.y, m(n.z)) - axis();
                    (k, s, at.distance(p))
                })
                .min_by(|a, b| a.2.total_cmp(&b.2));
            if let Some((k, s, _)) = nearest {
                stretches.entry((k, way)).or_default().push(s);
            }
        }
        for ((k, way), mut s) in stretches {
            s.sort_unstable();
            let n = s.len();
            println!(
                "  {}: {way}, {n} points, {} to {} m along (half between {} and {})",
                ROOTS
                    .get(k)
                    .map_or_else(|| root::LIMBS[k - ROOTS.len()].name, |r| r.name),
                s[0],
                s[n - 1],
                s[n / 4],
                s[n * 3 / 4]
            );
        }
        println!("{} triangles", kit.i.len() / 3);
    }

    /// The long root's cleft is jumped: no bark crosses it.
    #[test]
    fn the_cleft_is_open() {
        let (kit, _) = tree(7, &|_, _, _, _| [0.5; 3]);
        let probe = Probe::new();
        let r = &ROOTS[0];
        let (from, to, floor) = r.cleft;
        let skin = Buttress { r, probe: &probe };
        for t in kit.i.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(kit.p[t[k] as usize]));
            for q in [
                (a + b + c) / 3.0,
                (a + b) / 2.0,
                (b + c) / 2.0,
                (c + a) / 2.0,
            ] {
                let mut s = m(from) + 0.8;
                while s < m(to) - 0.8 {
                    let (at, side) = skin.line(s);
                    let d = q - at;
                    let across = d.dot(side).abs();
                    assert!(
                        d.dot(side.cross(Vec3::Y)).abs() > 0.3
                            || across > 3.0
                            || q.y < m(floor) + 0.5
                            || q.y > m(floor) + 12.0,
                        "bark in the cleft at {:?}",
                        q + axis()
                    );
                    s += 0.5;
                }
            }
        }
    }
}
