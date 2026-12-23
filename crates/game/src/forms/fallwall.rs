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
const COLLAR: f32 = 4.5;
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

/// A map point, drawn back to the curve if it is out over the hole.
pub fn held(x: f32, z: f32) -> P2 {
    // Well clear of the hole: nothing to ask.
    if !(-45.0..=35.0).contains(&x) || z < 490.0 {
        return [x, z];
    }
    if look::lightwell::depth_in(curve(), x, z) > 0.0 {
        nearest(x, z).0
    } else {
        [x, z]
    }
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
        // Coloured and lit as the roof's underside beside it, so the two are
        // one ceiling up to the hole's edge.
        let under = |v: Vec3| {
            let (x, z) = (v.x + o.x, v.z + o.z);
            // Dimmed: the slabs beside it take theirs from corners in the rock.
            let k = super::cavern::opening(x, z).0 * 0.15;
            let (tone, stain) = mottle(x, z, x);
            (
                look::tint::mix(
                    look::cave::rock(0.15 + 0.5 * tone, stain, 0.0),
                    p.lip_rock(),
                    k * 0.8,
                ),
                1.0 + (look::cave::THROAT_UNDER_GAIN - 1.0) * k,
            )
        };
        let q = [
            at(i, last[0].0, last[0].1),
            at(k, last[1].0, last[1].1),
            at(k, COLLAR, UNDER - 0.06),
            at(i, COLLAR, UNDER - 0.06),
        ];
        for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            let raw = (t[1] - t[0]).cross(t[2] - t[0]);
            kit.glow_tri(t, raw * turn, Vec3::Y, t.map(under));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let top = summit::Top::new();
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
