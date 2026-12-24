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
use std::f32::consts::TAU;
use std::sync::OnceLock;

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

// ---- What is solid, asked by the drawing.

/// The shaft's radius at a height and a bearing in radians, metres.
fn shaft_r(y: f32, a: f32) -> f32 {
    let turn = (a.rem_euclid(TAU) / TAU * 65536.0) as u32 as u16;
    m(root::shaft_radius(cm(y), turn))
}

/// Where the trunk's axis is, map metres.
fn axis() -> Vec3 {
    Vec3::new(m(root::AXIS.0), 0.0, m(root::AXIS.1))
}

/// The shaft and the roots' solids, in the trunk's frame (the axis is the
/// upright through the origin).
struct Probe {
    solids: Vec<Solid>,
}

impl Probe {
    fn new() -> Probe {
        let mut solids = root::swells();
        solids.extend((0..ROOTS.len()).flat_map(root::root_solids));
        Probe { solids }
    }

    /// The solids near a point of the trunk's frame.
    fn near(&self, p: Vec3, by: f32) -> Vec<&Solid> {
        let q = p + axis();
        let f = |v: sim::Fx| v.to_f32_for_render();
        self.solids
            .iter()
            .filter(|s| {
                q.x >= f(s.min.x) - by
                    && q.x <= f(s.max.x) + by
                    && q.y >= f(s.min.y) - by
                    && q.y <= f(s.max.y) + by
                    && q.z >= f(s.min.z) - by
                    && q.z <= f(s.max.z) + by
            })
            .collect()
    }

    /// Is a point of the trunk's frame in the shaft's wood or in one of
    /// `near`?
    fn covered(near: &[&Solid], p: Vec3) -> bool {
        if p.y >= m(FOOT) && p.y <= m(ROOF) && p.x.hypot(p.z) < shaft_r(p.y, p.z.atan2(p.x)) {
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
        const FAR: f32 = 1.6;
        let near = self.near(p, FAR);
        let in_it = Self::covered(&near, p);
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
            if at.abs() >= FAR {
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
    /// How many metres one of `w` is at `t`.
    fn across(&self, t: f32) -> f32;
    /// The point `out` metres off the smooth face, and which way out is.
    fn at(&self, w: f32, t: f32, out: f32) -> (Vec3, Vec3);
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
    /// The break between one plate and the next up.
    broken: bool,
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
) {
    let rows = ts.len();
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
            let wide = noise(i, 15.0, 2);
            let shut = ease((noise(i, 29.0, 4) - 0.18) * 5.0);
            let half = (0.15 + 2.6 * wide * wide) * shut;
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
        let mut t = ts[0] + 3.0 + 12.0 * hash01(seed, i as u32, 214);
        let mut n = 0u32;
        while t < ts[0] + span - 3.0 {
            if let Some(j) = ts.iter().position(|&v| v >= t)
                && j + 2 < rows
            {
                let slant = (hash01(seed, i as u32 * 131 + n, 215) - 0.5) * 7.0;
                breaks.push((j, slant));
            }
            t += 6.0 + 20.0 * hash01(seed, i as u32 * 131 + n, 216);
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
            skin.at(skin.gather(u, t), t, out.clamp(0.02 - IN, OUT - 0.04))
        };
        let mut low: [(Vec3, Vec3); COLS + 1] = std::array::from_fn(|c| corner(c, 0));
        for j in 0..rows - 1 {
            let up: [(Vec3, Vec3); COLS + 1] = std::array::from_fn(|c| corner(c, j + 1));
            let at = j * (tracks + 1);
            for c in 0..COLS {
                let q = [low[c].0, low[c + 1].0, up[c + 1].0, up[c].0];
                let hint = low[c].1 + up[c + 1].1;
                let mut n = (q[2] - q[0]).cross(q[3] - q[1]).normalize_or(hint);
                if n.dot(hint) < 0.0 {
                    n = -n;
                }
                let what = Quad {
                    role: c as u8,
                    open: match c {
                        0 => ease((h[at + i] - 0.1) / 0.9),
                        3 => ease((h[at + i + 1] - 0.1) / 0.9),
                        _ => 0.0,
                    },
                    tone: tone(j),
                    broken: (c == 1 || c == 2) && breaks.iter().any(|b| b.0 == j),
                };
                let rgb = q.map(|p| colour(p, n, (i as f32 + c as f32 * 0.25) * step, what));
                kit.smooth_poly(&q, &[n; 4], &rgb);
            }
            low = up;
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

impl Skin for Shaft {
    const ROUND: bool = true;

    fn across(&self, y: f32) -> f32 {
        TAU * shaft_r(y, 0.0)
    }

    fn at(&self, w: f32, y: f32, out: f32) -> (Vec3, Vec3) {
        let a = w * TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        // Over the roof the shaft goes on as it was under it.
        let r = shaft_r(y.min(m(ROOF)), a) + out;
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

    fn held(&self, s: f32) -> bool {
        let (from, to, _) = self.r.cleft;
        to > 0 && s > m(from) - 5.0 && s < m(to) + 5.0
    }

    fn across(&self, s: f32) -> f32 {
        let sec = self.section(s);
        sec.windows(2).map(|v| v[0].distance(v[1])).sum()
    }

    fn at(&self, w: f32, s: f32, out: f32) -> (Vec3, Vec3) {
        let (p, n) = self.smooth(w, s);
        // Held to the rule: where the stepped solids stand off the smooth
        // face, the drawing goes with them.
        let out = match self.probe.face(p, n) {
            Some(d) => out.clamp(d - IN + 0.07, d + OUT - 0.04),
            None => out,
        };
        (p + n * out, n)
    }
}

/// A bough of the head, out of the shaft and into the lid.
struct Limb<'a>(&'a Bough);

impl Limb<'_> {
    fn section(&self, y: f32) -> (Vec3, f32) {
        let top = self.0.rows[self.0.rows.len() - 1].0;
        let low = self.0.rows[0].0;
        let (x, z, r) = root::bough_at(self.0, cm(y).clamp(low, top)).unwrap_or((0, 0, 100));
        (Vec3::new(m(x), y, m(z)), m(r))
    }
}

impl Skin for Limb<'_> {
    const ROUND: bool = true;

    fn across(&self, y: f32) -> f32 {
        TAU * self.section(y).1
    }

    fn at(&self, w: f32, y: f32, out: f32) -> (Vec3, Vec3) {
        let a = w * TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        let (c, r) = self.section(y);
        (c + d * (r + out), d)
    }
}

/// The trunk's pieces as meshes of one kit, in the trunk's frame at map
/// heights. Each piece's first vertex is noted, the shaft's first.
fn tree(seed: u32, colour: &impl Fn(Vec3, Vec3, f32, Quad) -> [f32; 3]) -> (Kit, Vec<usize>) {
    let mut kit = Kit::new();
    let mut from = Vec::new();
    let end = m(ROOF) + EMBED;
    from.push(kit.len());
    let ys = rows(m(FOOT), end, |y| {
        if y < -1.0 {
            3.5
        } else if y < 16.0 {
            1.3
        } else if y < 66.0 {
            1.9
        } else {
            3.6
        }
    });
    let shaft = Shaft { leaves: leaves() };
    sheet(&mut kit, &shaft, seed, 104, &ys, colour);
    let probe = Probe::new();
    for (k, r) in ROOTS.iter().enumerate() {
        from.push(kit.len());
        let skin = Buttress { r, probe: &probe };
        let len = skin.length();
        // As many furrows as its girth at the bark wants.
        let girth = skin.across(0.0).min(150.0);
        let tracks = ((girth / 4.5) as usize).clamp(5, 26);
        let mut ss = rows(0.0, len, |_| 1.5);
        // **The cleft's two walls**: a row at each lip and one at each foot,
        // and none between them sheared, so that no bark crosses the gap.
        let (lo, hi, _) = r.cleft;
        if hi > 0 {
            let (lo, hi) = (m(lo), m(hi));
            ss.retain(|&s| [lo, hi].iter().all(|&e| (s - e).abs() > 0.5));
            ss.extend([lo, lo + 0.06, hi - 0.06, hi]);
            ss.sort_by(f32::total_cmp);
        }
        sheet(
            &mut kit,
            &skin,
            seed ^ (k as u32 + 1) * 7919,
            tracks,
            &ss,
            colour,
        );
        // The end, under the water.
        let sec = skin.section(len);
        let (at, side) = skin.line(len);
        let face: Vec<Vec3> = sec
            .iter()
            .map(|q| at + side * q.x + Vec3::Y * q.y)
            .collect();
        let out = side.cross(Vec3::Y);
        let out = if out.dot(at - skin.line(len - 3.0).0) < 0.0 {
            -out
        } else {
            out
        };
        kit.poly(&face, out, [0.05, 0.06, 0.05]);
    }
    for (k, b) in BOUGHS.iter().enumerate() {
        from.push(kit.len());
        let ys = rows(m(b.rows[0].0), end, |_| 3.6);
        sheet(
            &mut kit,
            &Limb(b),
            seed ^ (k as u32 + 1) * 104_729,
            40,
            &ys,
            colour,
        );
    }
    (kit, from)
}

/// Is the drawing the plain grey of the shape alone?
const GREY: bool = true;

/// **The colour of one corner of the bark**: by height with no edge
/// anywhere, plate by plate, dark in the furrows and under the breaks, mossed
/// where the wet lies.
fn bark_colour(seed: u32, moss: [f32; 3], at: Vec3, n: Vec3, w: f32, q: Quad) -> [f32; 3] {
    if GREY {
        return [0.5, 0.5, 0.5];
    }
    let noise = |x: f32, z: f32, salt: u32| vnoise(seed ^ salt, x + 300.0, z + 300.0, salt);
    // The height the colour goes by wanders, so that nothing changes level.
    let y = at.y
        + 22.0 * (noise(at.x / 23.0 + at.y / 41.0, at.z / 23.0, 230) - 0.5)
        + 8.0 * (noise(at.x / 7.0, at.z / 7.0 + at.y / 13.0, 231) - 0.5);
    let base = growth::bark_at(y);
    let streak = noise(w * 700.0, at.y / 9.0, 232);
    let patch = noise(at.x / 6.0 + at.y / 17.0, at.z / 6.0, 233);
    let tone = 0.65 * q.tone + 0.55 * streak - 0.1;
    let mut col = growth::bark_plate(base, tone, patch);
    let dark = growth::bark_furrow(base);
    col = match q.role {
        0 => look::tint::mix(col, dark, 0.2 + 0.75 * q.open),
        3 => look::tint::mix(col, dark, 0.05 + 0.5 * q.open),
        2 => col.map(|v| (v * 1.08).min(1.0)),
        _ => col,
    };
    if q.broken {
        col = look::tint::mix(col, dark, 0.8);
    }
    // Moss in clumps: on the tops of roots, low on the wet side, and in the
    // shelter under a ledge of bark.
    let clump = 0.65 * noise(at.x / 4.5 + at.y / 11.0, at.z / 4.5, 234)
        + 0.35 * noise(at.x / 1.3, at.z / 1.3 + at.y / 1.9, 235);
    let fade = |from: f32, over: f32| ease((from - at.y) / over);
    let top = ease((n.y - 0.35) * 3.0) * ease((clump - 0.4) * 5.0) * fade(62.0, 30.0);
    let low = ease((clump - 0.54) * 6.0) * fade(22.0, 16.0);
    let under = if q.broken {
        ease((clump - 0.45) * 5.0) * fade(60.0, 30.0)
    } else {
        0.0
    };
    let grown = top.max(low).max(under);
    let green = moss.map(|v| (v * (0.45 + 0.9 * clump)).clamp(0.0, 1.0));
    col = look::tint::mix(col, green, 0.85 * grown);
    let wet = 1.0 - ease((at.y - 0.6 - 3.5 * patch) / 3.0);
    look::tint::mix(col, growth::BARK_WET, 0.8 * wet)
}

/// **The great trunk**, about its shaft's middle.
pub fn stem(s: &Solid, seed: u32, p: &Palette) -> Mesh {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let middle = (f(s.min.y) + f(s.max.y)) * 0.5;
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
        let lift = 0.2 + 0.75 * towards * towards + 0.25 * n.y.max(0.0);
        let gain = (lent.gain * lift).max(1.0);
        [
            c[0] * lent.tint[0],
            c[1] * lent.tint[1],
            c[2] * lent.tint[2],
            gain,
        ]
    });
    let mut mesh = kit.build();
    if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(ps)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        ps.iter_mut().for_each(|v| v[1] -= middle);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// Is a point well inside the smooth section of root `k`?
    fn in_root(probe: &Probe, k: usize, p: Vec3, by: f32) -> bool {
        let skin = Buttress {
            r: &ROOTS[k],
            probe,
        };
        let len = skin.length();
        let mut s = 0.0;
        while s <= len {
            let n = root::root_at(&ROOTS[k], cm(s));
            let (at, side) = skin.line(s);
            let d = p - at;
            let along = side.cross(Vec3::Y);
            if d.dot(along).abs() < 1.0
                && p.y < m(n.crest) - by
                && d.dot(side).abs() < m(root::root_half(&n, cm(p.y))) - by
            {
                return true;
            }
            s += 1.0;
        }
        false
    }

    /// **The drawn face of the great trunk is where the solids are**, shaft
    /// and roots, wherever a body or a camera reaches: never more than [`OUT`]
    /// outside them, nor, where it can be seen, more than [`IN`] inside.
    #[test]
    fn the_great_trunk_is_drawn_where_it_is_solid() {
        let (kit, from) = tree(7, &|_, _, _, _| [0.5; 3]);
        let probe = Probe::new();
        let boughs = from.len() - BOUGHS.len();
        let (mut proud, mut shy) = (Vec::new(), Vec::new());
        let mut asked = 0u32;
        for t in kit.i.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(kit.p[t[k] as usize]));
            let n = Vec3::from(kit.n[t[0] as usize]);
            let piece = from.partition_point(|&v| v <= t[0] as usize) - 1;
            // The boughs are over the reach, and held below.
            if piece >= boughs || a.y.min(b.y).min(c.y) > 66.0 {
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
                    let near = probe.near(q, IN + OUT);
                    if !Probe::covered(&near, q) {
                        if !ways(n).iter().any(|&d| Probe::covered(&near, q + d * OUT)) {
                            proud.push((piece, q, probe.face(q, n)));
                        }
                        continue;
                    }
                    if ways(n).iter().any(|&d| !Probe::covered(&near, q + d * IN)) {
                        continue;
                    }
                    // Deep in the solid: that is right only if it is also
                    // inside another piece of the drawing, and not seen.
                    let in_shaft = q.x.hypot(q.z) < shaft_r(q.y, q.z.atan2(q.x)) - 0.3;
                    let hidden = (piece > 0 && in_shaft)
                        || (0..ROOTS.len()).any(|k| k + 1 != piece && in_root(&probe, k, q, 0.3));
                    if !hidden {
                        shy.push((piece, q, probe.face(q, n)));
                    }
                }
            }
        }
        for (what, list) in [("outside", &proud), ("inside", &shy)] {
            println!("{what}: {} of {asked} points", list.len());
            for k in 0..=ROOTS.len() {
                let mine: Vec<_> = list.iter().filter(|p| p.0 == k).collect();
                if let Some(p) = mine.first() {
                    println!(
                        "  piece {k}: {} points, first at {:?} (face {:?})",
                        mine.len(),
                        p.1 + axis(),
                        p.2
                    );
                }
            }
        }
        println!("{} triangles", kit.i.len() / 3);
        assert!(proud.is_empty(), "drawn outside the solids");
        assert!(shy.is_empty(), "drawn inside the solids");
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
                            || q.y < m(floor) + 0.3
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
