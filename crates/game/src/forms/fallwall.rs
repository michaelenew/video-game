//! **The wall of the great fall's hole**, as one piece of rock following the
//! torn outline the solids are cut to (`rent::FALL_TORN`), in place of a
//! throat face on every box round it: the boxes there are rows 1 to 3 m deep,
//! and a lit face each was a comb of ribs.
//!
//! - **The lip** ([`lip`]) starts on the solid ground's own edge, step for
//!   step, so nobody stands on drawn air or walks on undrawn ground, and
//!   slopes to the curve [`LIP_DEEP`] metres down.
//! - **The wall** ([`wall`]) is beds and breaks several metres across, cut
//!   only back into the rock, down past the roof's underside.
//! - **The collar** under it turns back into the rock, over the ends of the
//!   boxes' undersides; what of those reaches into the hole is drawn back to
//!   the curve ([`held`]).

use super::*;
use sim::underfall::layout::{SHELF_TOP, SHELF_UNDER};
use sim::underfall::rent;
use std::sync::OnceLock;

type P2 = [f32; 2];

/// The great fall's lid and roof, in metres.
const TOP: f32 = SHELF_TOP as f32;
const UNDER: f32 = SHELF_UNDER as f32 - 0.3;
/// How far down the lip reaches the curve, and where the wall begins.
pub const LIP_DEEP: f32 = 3.5;
const WALL_FROM: f32 = 3.0;
/// The beds, from the top down, metres each.
const BEDS: [f32; 8] = [6.0, 4.5, 8.0, 5.5, 9.0, 6.5, 8.0, 7.0];
/// The furthest a bed is cut back into the rock, metres.
const CUT: f32 = 2.4;
/// How far back into the rock the collar reaches, metres.
const COLLAR: f32 = 5.2;
/// An open edge of the ground this near the curve is this hole's.
pub const REACH: f32 = 4.0;
const SEED: u32 = 0x7a11;

/// **The curve**: the torn outline, closed, each of its points and one
/// between each two, rounded off (Catmull-Rom); map metres.
pub fn curve() -> &'static [P2] {
    static CURVE: OnceLock<Vec<P2>> = OnceLock::new();
    CURVE.get_or_init(|| {
        let t: Vec<P2> = rent::FALL_TORN
            .iter()
            .map(|&(x, z)| [x as f32 / 100.0, z as f32 / 100.0])
            .collect();
        let n = t.len();
        let mut out = Vec::with_capacity(n * 2);
        for i in 0..n {
            let [a, b, c, d] = [t[(i + n - 1) % n], t[i], t[(i + 1) % n], t[(i + 2) % n]];
            out.push(b);
            out.push([0, 1].map(|k| (9.0 * (b[k] + c[k]) - a[k] - d[k]) / 16.0));
        }
        out
    })
}

/// The way from each point of the curve into the rock.
fn normals() -> &'static [P2] {
    static NORMALS: OnceLock<Vec<P2>> = OnceLock::new();
    NORMALS.get_or_init(|| {
        let c = curve();
        let n = c.len();
        let area: f32 = (0..n)
            .map(|i| c[i][0] * c[(i + 1) % n][1] - c[(i + 1) % n][0] * c[i][1])
            .sum();
        let turn = area.signum();
        (0..n)
            .map(|i| {
                let (a, b) = (c[(i + n - 1) % n], c[(i + 1) % n]);
                let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
                let l = dx.hypot(dz).max(1e-6);
                [turn * dz / l, -turn * dx / l]
            })
            .collect()
    })
}

/// The nearest point of the curve to a map point, and how far it is.
pub fn nearest(x: f32, z: f32) -> (P2, f32) {
    let c = curve();
    let mut best = (c[0], f32::MAX);
    for i in 0..c.len() {
        let (a, b) = (c[i], c[(i + 1) % c.len()]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let t =
            (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz).max(1e-6)).clamp(0.0, 1.0);
        let q = [a[0] + dx * t, a[1] + dz * t];
        let d = (x - q[0]).hypot(z - q[1]);
        if d < best.1 {
            best = (q, d);
        }
    }
    best
}

/// How far into the rock a map point is from the curve; less than nothing
/// out over the hole.
pub fn depth(x: f32, z: f32) -> f32 {
    // Well clear of the hole: nothing to ask.
    if !(-60.0..=50.0).contains(&x) || !(475.0..=605.0).contains(&z) {
        return f32::MAX;
    }
    let d = nearest(x, z).1;
    if look::lightwell::depth_in(curve(), x, z) > 0.0 {
        -d
    } else {
        d
    }
}

/// **No underside comes nearer the hole than this**, so that none of it shows
/// between the wall's foot and the collar, which covers it from below.
const KEEP: f32 = 3.75;
/// The roof's underside is flat (the box's own plane, the collar's) this near
/// the curve.
pub const FLAT: f32 = 6.0;

/// **An underside's cell by the hole**, cut back from it: the parts of the
/// quad `q` (round it in order) that stay, each four corners as `(s, t)` in
/// `0..1` from corner 0 toward 1 and toward 3. `None` for a cell clear of the
/// hole, to be drawn whole.
pub fn cut_back(q: [P2; 4]) -> Option<Vec<[[f32; 2]; 4]>> {
    let mid = [0, 1].map(|k| q.iter().map(|p| p[k]).sum::<f32>() * 0.25);
    let half = q
        .iter()
        .map(|p| (p[0] - mid[0]).hypot(p[1] - mid[1]))
        .fold(0.0, f32::max);
    if depth(mid[0], mid[1]) > FLAT + half {
        return None;
    }
    let len = |a: usize, b: usize| (q[a][0] - q[b][0]).hypot(q[a][1] - q[b][1]);
    let parts = |l: f32| (l / 1.2).ceil().max(1.0) as usize;
    let (m, n) = (
        parts(len(0, 1).max(len(3, 2))),
        parts(len(0, 3).max(len(1, 2))),
    );
    let mut out = Vec::new();
    for j in 0..n {
        for i in 0..m {
            let (s0, s1) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
            let (t0, t1) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
            let c = between(q, (s0 + s1) * 0.5, (t0 + t1) * 0.5);
            if depth(c[0], c[1]) > KEEP {
                out.push([[s0, t0], [s1, t0], [s1, t1], [s0, t1]]);
            }
        }
    }
    Some(out)
}

/// The point of a quad at `(s, t)`.
pub fn between(q: [P2; 4], s: f32, t: f32) -> P2 {
    [0, 1].map(|k| {
        let near = q[0][k] + (q[1][k] - q[0][k]) * s;
        let far = q[3][k] + (q[2][k] - q[3][k]) * s;
        near + (far - near) * t
    })
}

/// **The rock's colour and its gain** at a height, `tone` as
/// `look::cave::rock`'s: as the throats', the day strongest under the lip.
fn rock(p: &Palette, y: f32, tone: f32, stain: f32) -> ([f32; 3], f32) {
    let share = ((y - UNDER) / (TOP - UNDER)).clamp(0.0, 1.0);
    // Nothing added at the very top, which is seen from the ground by day.
    let day = smooth((TOP - WALL_FROM - y) / 7.0);
    let gain = look::cave::THROAT_GAIN_FALL * share.powf(look::cave::THROAT_LIP) * day;
    // Toward the foot, the glow the underside round the hole has.
    let foot = smooth(1.0 - (y - UNDER) / 12.0) * (look::cave::THROAT_UNDER_GAIN - 1.0) * 0.45;
    // The pale of the lip's rock is for the shade below: the sun has the top.
    let bone = 0.6 * share * smooth((TOP - WALL_FROM - y) / 14.0);
    (
        look::tint::mix(
            look::cave::rock(tone, stain, 0.0),
            p.lip_rock(),
            bone.max(0.15),
        ),
        1.0 + gain.max(foot),
    )
}

/// One triangle of the rock: lit by how far it faces up, as a throat is, so
/// the beds' steps show. **Wound by the order of its corners** (`turn`, 1 or
/// -1, the same for a whole strip), never toward a guessed direction: a
/// twisted tread guessed wrong is a hole in the wall.
fn face(kit: &mut Kit, pts: [Vec3; 3], turn: f32, c: [([f32; 3], f32); 3]) {
    let raw = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
    let n = raw.normalize_or(Vec3::Y) * turn;
    let sky = (look::cave::THROAT_SKY[0] + look::cave::THROAT_SKY[1] * n.y)
        .clamp(look::cave::THROAT_SKY[2], look::cave::THROAT_SKY[3]);
    let flat = Vec3::new(n.x, 0.0, n.z).normalize_or_zero();
    let lit = (n + flat * look::cave::THROAT_FACET).normalize_or(n);
    kit.glow_tri(
        pts,
        n,
        lit,
        c.map(|(rgb, gain)| (rgb, 1.0 + (gain - 1.0) * sky)),
    );
}

fn quad(kit: &mut Kit, q: [Vec3; 4], turn: f32, c: [([f32; 3], f32); 4]) {
    face(kit, [q[0], q[1], q[2]], turn, [c[0], c[1], c[2]]);
    face(kit, [q[0], q[2], q[3]], turn, [c[0], c[2], c[3]]);
}

/// The tone and the stain of the rock at a point, patches metres across.
fn mottle(x: f32, y: f32, z: f32) -> (f32, f32) {
    let tone = 0.2 + 0.6 * vnoise(SEED, (x + z) / 8.0, y / 6.0, 1);
    (tone, vnoise(SEED, (x - z) / 29.0, y / 15.0, 2))
}

/// **The lip under one stretch of the ground's open edge**, `a` to `b`, `n`
/// the way out of the solid; `o` the mesh's origin. False, and nothing drawn,
/// if the stretch is not this hole's.
pub(super) fn lip(kit: &mut Kit, p: &Palette, a: P2, b: P2, n: P2, o: Vec3) -> bool {
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    if mid[1] < 490.0 || nearest(mid[0], mid[1]).1 > REACH {
        return false;
    }
    let column = |q: P2| {
        let (w, _) = nearest(q[0], q[1]);
        let wob = vnoise(SEED, q[0] / 2.9, q[1] / 2.9, 3);
        let at = |f: f32, drop: f32| {
            Vec3::new(
                q[0] + (w[0] - q[0]) * f - o.x,
                TOP - drop - o.y,
                q[1] + (w[1] - q[1]) * f - o.z,
            )
        };
        // The last row a hand behind the wall that overlaps it.
        let mut foot = at(1.0, LIP_DEEP);
        foot.x -= n[0] * 0.15;
        foot.z -= n[1] * 0.15;
        // The middle row under the top metre and a half: nearer the ground
        // than that, nothing stands out over air.
        [at(0.0, 0.0), at(0.4 + 0.3 * wob, 1.6 + 0.9 * wob), foot]
    };
    let (ca, cb) = (column(a), column(b));
    // Along the stretch and down, against the way out of the solid.
    let turn = ((b[1] - a[1]) * n[0] - (b[0] - a[0]) * n[1]).signum();
    let (tone, stain) = mottle(mid[0], TOP, mid[1]);
    // The top row is the summit's own rock, as the ground beside it is; the
    // one under it goes over to the wall's.
    let top = look::summit::rock(p, 0.15 + 0.3 * tone);
    for j in 0..2 {
        let q = [ca[j], cb[j], cb[j + 1], ca[j + 1]];
        let c = if j == 0 {
            [(top, 1.0); 4]
        } else {
            let under = |v: Vec3| rock(p, v.y + o.y, tone * 0.7, stain);
            [(top, 1.0), (top, 1.0), under(q[2]), under(q[3])]
        };
        quad(kit, q, turn, c);
    }
    true
}

/// **The wall and its collar**, into the lid's body; `o` the mesh's origin.
pub(super) fn wall(kit: &mut Kit, p: &Palette, o: Vec3) {
    let (c, normals) = (curve(), normals());
    let n = c.len();
    // Along the curve, in metres, at each point.
    let mut along = Vec::with_capacity(n);
    let mut s = 0.0;
    for i in 0..n {
        along.push(s);
        let b = c[(i + 1) % n];
        s += (b[0] - c[i][0]).hypot(b[1] - c[i][1]);
    }
    // The heights of the beds' edges at a column: level beds that waver.
    let heights: Vec<[f32; BEDS.len() + 1]> = (0..n)
        .map(|i| {
            let mut y = TOP - WALL_FROM;
            let mut ys = [y; BEDS.len() + 1];
            for (j, deep) in BEDS.iter().enumerate() {
                y -= deep;
                ys[j + 1] =
                    y + 3.2 * (vnoise(SEED, c[i][0] / 13.0, c[i][1] / 13.0 + j as f32, 4) - 0.5);
            }
            // The broken foot, under the roof's underside.
            ys[BEDS.len()] = UNDER - 0.3 - 1.4 * vnoise(SEED, c[i][0] / 6.0, c[i][1] / 6.0, 5);
            ys
        })
        .collect();
    // How far a bed is cut back at a column: in blocks a few metres long, so
    // that one breaks off against the next.
    let cut = |i: usize, j: usize| {
        let block = ((along[i] + 5.0 * hash01(SEED, j as u32, 6)) / (7.0 + (j % 3) as f32 * 2.0))
            .floor() as u32;
        let own = hash01(SEED, block, 7 + j as u32);
        let wander = vnoise(SEED, c[i][0] / 5.0, c[i][1] / 5.0 + 3.0 * j as f32, 8);
        CUT * (0.65 * own + 0.35 * wander)
    };
    let at = |i: usize, back: f32, y: f32| {
        Vec3::new(
            c[i][0] + normals[i][0] * back - o.x,
            y - o.y,
            c[i][1] + normals[i][1] * back - o.z,
        )
    };
    let col = |i: usize, y: f32, shade: f32| {
        let (tone, stain) = mottle(c[i][0], y, c[i][1]);
        rock(p, y, tone * shade, stain)
    };
    // Along the curve and down faces the hole or the rock, as the curve goes
    // round.
    let turn = {
        let a = [c[1][0] - c[0][0], c[1][1] - c[0][1]];
        -(a[1] * normals[0][0] - a[0] * normals[0][1]).signum()
    };
    for i in 0..n {
        let k = (i + 1) % n;
        // The top edge is on the curve, under the lip.
        let mut last = [(0.0, heights[i][0]), (0.0, heights[k][0])];
        for j in 0..BEDS.len() {
            let (ya, yb) = (heights[i], heights[k]);
            let (da, db) = (cut(i, j), cut(k, j));
            // The tread or overhang to this bed from the one above.
            let tread = [
                at(i, last[0].0, last[0].1),
                at(k, last[1].0, last[1].1),
                at(k, db, yb[j]),
                at(i, da, ya[j]),
            ];
            quad(
                kit,
                tread,
                turn,
                [
                    col(i, ya[j], 1.0),
                    col(k, yb[j], 1.0),
                    col(k, yb[j], 1.0),
                    col(i, ya[j], 1.0),
                ],
            );
            // The bed's face, leaning a little: its foot less cut than its
            // head, or more.
            let lean =
                |i: usize| 0.9 * (vnoise(SEED, c[i][0] / 4.0, c[i][1] / 4.0 + j as f32, 9) - 0.5);
            let (fa, fb) = ((da + lean(i)).max(0.0), (db + lean(k)).max(0.0));
            let q = [
                at(i, da, ya[j]),
                at(k, db, yb[j]),
                at(k, fb, yb[j + 1]),
                at(i, fa, ya[j + 1]),
            ];
            let shade = 0.75 + 0.5 * hash01(SEED, j as u32, 10);
            quad(
                kit,
                q,
                turn,
                [
                    col(i, ya[j], shade),
                    col(k, yb[j], shade),
                    col(k, yb[j + 1], shade),
                    col(i, ya[j + 1], shade),
                ],
            );
            last = [(fa, ya[j + 1]), (fb, yb[j + 1])];
        }
        // ---- The collar -------------------------------------------------
        // From the wall's foot back under the roof, at the roof's own plane
        // and in the roof's own colour there, darker only toward the wall:
        // so it has no outer border. How far the dark reaches is uneven,
        // in places hardly at all.
        let reach = |i: usize| {
            let v = vnoise(SEED, c[i][0] / 7.0, c[i][1] / 7.0, 11);
            (3.4 * smooth((v - 0.3) / 0.5)).max(0.1)
        };
        // Each row: how far back, how high, how dark.
        let rows = |i: usize, foot: (f32, f32)| {
            let meet = (foot.0 + 0.8).min(COLLAR - 1.0);
            let dark_to = (foot.0 + reach(i)).clamp(meet + 0.05, COLLAR - 0.5);
            let at_meet = (1.0 - (meet - foot.0) / reach(i)).max(0.0);
            [
                (foot.0, foot.1, 1.0),
                (meet, UNDER - 0.03, at_meet),
                (dark_to, UNDER - 0.03, 0.0),
                (COLLAR, UNDER - 0.03, 0.0),
            ]
        };
        let (ra, rb) = (rows(i, last[0]), rows(k, last[1]));
        for r in 0..3 {
            let corner = |i: usize, v: (f32, f32, f32)| (at(i, v.0, v.1), v.2);
            let q = [
                corner(i, ra[r]),
                corner(k, rb[r]),
                corner(k, rb[r + 1]),
                corner(i, ra[r + 1]),
            ];
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let pts = t.map(|v| v.0);
                let raw = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
                let m = (pts[0] + pts[1] + pts[2]) / 3.0 + o;
                let rock = super::cavern::under_rock(m, 0.0);
                let col = t.map(|(v, dark)| {
                    let (rgb, gain) = super::cavern::under_colour(p, rock, v.x + o.x, v.z + o.z);
                    let keep = 1.0 - 0.45 * dark;
                    (rgb.map(|c| c * keep), 1.0 + (gain - 1.0) * keep)
                });
                kit.glow_tri(pts, raw * turn, Vec3::Y, col);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **No underside of the roof or the lid shows between the wall's foot
    /// and the collar's outer edge**: none comes nearer the hole than the
    /// foot's furthest cut, and the collar reaches past where it begins.
    #[test]
    fn no_underside_lies_between_the_walls_foot_and_the_collar() {
        // A bed's furthest cut and its lean.
        const FOOT: f32 = CUT + 0.45;
        const _: () = assert!(KEEP > FOOT && COLLAR > KEEP + 1.0);
        let p = look::palette::of(ArenaId::UNDERFALL);
        let f = |v: sim::Fx| v.to_f32_for_render();
        let mut seen = 0;
        for s in sim::underfall::roof::near()
            .iter()
            .chain(&sim::underfall::roof::infill())
            .filter(|s| super::super::cavern::is_roof(s))
        {
            let lo = Vec3::new(f(s.min.x), f(s.min.y), f(s.min.z));
            let hi = Vec3::new(f(s.max.x), f(s.max.y), f(s.max.z));
            if depth((lo.x + hi.x) * 0.5, (lo.z + hi.z) * 0.5) > 100.0 {
                continue;
            }
            let centre = (lo + hi) * 0.5;
            let mesh = super::super::cavern::roof(lo, hi, &p, true);
            let ps = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .expect("positions");
            let ix: Vec<usize> = mesh.indices().expect("indices").iter().collect();
            assert!(!ix.is_empty(), "a roof box wholly cut away: {lo} {hi}");
            for t in ix.chunks(3) {
                let v = [0, 1, 2].map(|k| Vec3::from(ps[t[k]]) + centre);
                let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
                // Level enough to be a ceiling: the underside and its cap.
                if n.y.abs() < 0.5 {
                    continue;
                }
                for q in [v[0], v[1], v[2], (v[0] + v[1] + v[2]) / 3.0] {
                    let d = depth(q.x, q.z);
                    seen += usize::from(d < 6.0);
                    assert!(d > FOOT, "an underside {d} m from the hole at {q}");
                }
            }
        }
        assert!(seen > 100, "the roof comes up to the collar: {seen}");
    }

    /// **The wall is on the whole table**, and **no further from the solid's
    /// own outline than a row's step**: every edge of `FALL_TORN` is followed
    /// by the curve, every open edge of the ground by the hole is one the lip
    /// takes, and the two are within a few metres both ways.
    #[test]
    fn the_wall_follows_the_table_and_the_solid_outline() {
        let t = rent::FALL_TORN;
        for i in 0..t.len() {
            let (a, b) = (t[i], t[(i + 1) % t.len()]);
            for k in 0..=4 {
                let f = k as f32 / 4.0;
                let x = (a.0 as f32 + (b.0 - a.0) as f32 * f) / 100.0;
                let z = (a.1 as f32 + (b.1 - a.1) as f32 * f) / 100.0;
                let d = nearest(x, z).1;
                assert!(d < 0.6, "edge {i} of the table: {d} m off the wall");
            }
        }
        let top = summit::Top::of(sim::underfall::layout::ROOF_TOP as f32);
        let edges = top.edges();
        let (mut over, mut under) = (0.0f32, 0.0f32);
        let mut ours = Vec::new();
        for &(a, b, _) in &edges {
            let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            if mid[1] < 490.0 || nearest(mid[0], mid[1]).1 > REACH {
                continue;
            }
            ours.push((a, b));
            for q in [a, b, mid] {
                let d = nearest(q[0], q[1]).1;
                if look::lightwell::depth_in(curve(), q[0], q[1]) > 0.0 {
                    over = over.max(d);
                } else {
                    under = under.max(d);
                }
            }
        }
        // Every point of the curve has the solid's edge near it.
        let mut bare = 0.0f32;
        for q in curve() {
            let d = ours.iter().fold(f32::MAX, |m, &(a, b)| {
                let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
                let f = (((q[0] - a[0]) * dx + (q[1] - a[1]) * dz) / (dx * dx + dz * dz))
                    .clamp(0.0, 1.0);
                m.min((q[0] - a[0] - dx * f).hypot(q[1] - a[1] - dz * f))
            });
            bare = bare.max(d);
        }
        println!("solid over the wall {over} m, short of it {under} m, curve to solid {bare} m");
        assert!(
            over < 2.0 && under < 2.0 && bare < 2.0,
            "{over} {under} {bare}"
        );
    }
}
