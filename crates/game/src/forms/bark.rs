//! **The great trunk of the Underfall**: the one stem of the lid's that a
//! body can reach (`sim::underfall::layout::extras`, a round solid from the
//! lake's floor to the lid's underside), drawn as a giant's bark.
//!
//! **The rule** ([`OUT`], [`IN`]): from the lake's bed to the lid, the drawn
//! face stands at most [`OUT`] metres out past the solid ([`solid_radius`]:
//! the cone, and the flare at its head) and at most [`IN`] inside it, so
//! what is seen is what is walked into. Everything that says "tree" is inside
//! those: furrows two to four metres wide that run up it, wander, part and
//! close; long plates between them that split, and end in a small ledge; the
//! colour. The buttress ribs and beds of the head are told by colour alone,
//! eased in above [`BARK_TO`].

use super::*;
use look::growth::{
    STEM_EMBED, STEM_HEAD, STEM_SOLID_HEAD, stem_bed, stem_furrow, stem_groove, stem_plate,
};
use std::f32::consts::TAU;

/// How far out of the solid the drawing may stand, metres.
const OUT: f32 = 0.15;
/// How far inside it, metres.
const IN: f32 = 0.5;
/// Up to here, in the place's own heights, the rings are close enough to be
/// stood against and the bark is the bark's own colour.
const BARK_TO: f32 = 75.0;
/// Over how many metres above that the head's colour is eased in.
const EASE: f32 = 25.0;
/// Furrows round it.
const FURROWS: usize = 80;
/// The columns of one furrow and the plate after it: the furrow's lip, its
/// floor twice, the plate's edge, a split's three and a fissure's three.
const COLS: usize = 10;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One column at one ring: its bearing, how far out of the cone it is drawn,
/// and how open the furrow or split at it is (0..1).
#[derive(Clone, Copy, Default)]
struct At {
    a: f32,
    out: f32,
    open: f32,
}

/// The columns of the ring at height `y`, where the cone's radius is `r`.
fn ring(seed: u32, y: f32, r: f32) -> Vec<At> {
    let slow = |k: u32, i: usize, per: f32| vnoise(seed ^ k, i as f32 * 7.3 + 0.5, y / per, 210);
    let step = TAU / FURROWS as f32;
    let centre: Vec<f32> = (0..FURROWS)
        .map(|i| {
            let own = 0.24 * (hash01(seed, i as u32, 211) - 0.5);
            // A lean the whole trunk has, and each furrow's own wander.
            (i as f32 + own) * step + 0.0022 * y + 2.6 * (slow(1, i, 23.0) - 0.5) / r
        })
        .collect();
    let gap = |i: usize| {
        let d = centre[(i + 1) % FURROWS] - centre[i];
        d.rem_euclid(TAU) * r
    };
    // Half a furrow's width, metres: here and there closed altogether, so
    // that two plates join.
    let half: Vec<f32> = (0..FURROWS)
        .map(|i| {
            let w = 0.5 + 2.6 * slow(2, i, 19.0);
            let shut = ease((slow(3, i, 31.0) - 0.2) * 6.0);
            let room = gap(i).min(gap((i + FURROWS - 1) % FURROWS));
            (w * shut).max(0.06).min(0.36 * room)
        })
        .collect();
    let mut cols = vec![At::default(); FURROWS * COLS];
    for i in 0..FURROWS {
        let next = (i + 1) % FURROWS;
        let c = centre[i];
        let h = half[i];
        let wall = (0.45 * h).min(0.45);
        let open = ease((h - 0.25) / 1.0);
        // The plate after this furrow, from its edge to the next one's lip.
        let width = (gap(i) - h - half[next]).max(0.3);
        let split = ease((slow(4, i, 27.0) - 0.56) * 5.0) * ease((width - 1.5) / 1.5);
        let s = (0.45 * split).max(0.02).min(0.08 * width);
        let mid = h + width * (0.35 + 0.15 * hash01(seed, i as u32, 212));
        // A shallow fissure on the far side of it, for who stands close.
        let crack = ease((slow(5, i, 11.0) - 0.4) * 4.0) * ease((width - 2.0) / 1.5);
        let t = 0.2f32.min(0.08 * width);
        let mid2 = h + width * 0.78;
        // Plates end one over another: the foot of each stands proud.
        let lip = |i: usize| {
            let (seg, f) = plate(seed, i, y);
            let own = hash01(seed ^ seg, i as u32, 213);
            0.09 - 0.12 * f - 0.05 * own
        };
        let (near, far) = (lip((i + FURROWS - 1) % FURROWS), lip(i));
        let deep = -0.1 - 0.34 * open;
        let col = |m: f32, out: f32, open: f32| At {
            a: c + m / r,
            out,
            open,
        };
        let at = i * COLS;
        cols[at] = col(-h, near, 0.0);
        cols[at + 1] = col(-h + wall, near + (deep - near) * open, open);
        cols[at + 2] = col(h - wall, far + (deep - far) * open, open);
        cols[at + 3] = col(h, far, 0.0);
        cols[at + 4] = col(mid - s, far + 0.01, 0.0);
        cols[at + 5] = col(mid, far - 0.3 * split, split);
        cols[at + 6] = col(mid + s, far - 0.02, 0.0);
        cols[at + 7] = col(mid2 - t, far, 0.0);
        cols[at + 8] = col(mid2, far - 0.16 * crack, 0.6 * crack);
        cols[at + 9] = col(mid2 + t, far - 0.03, 0.0);
    }
    cols
}

/// Which length of the plate after furrow `i` height `y` is on, and how far
/// up it, 0..1.
fn plate(seed: u32, i: usize, y: f32) -> (u32, f32) {
    let long = 8.0 + 16.0 * hash01(seed, i as u32, 214);
    let u = (y + 60.0 * hash01(seed, i as u32, 215)) / long;
    (u.floor().max(0.0) as u32, u - u.floor())
}

/// **The radius of what is solid** at height `y`, where the shaft's cone has
/// radius `cone`: the cone, or the flare round its head where that is wider.
fn solid_radius(y: f32, cone: f32) -> f32 {
    let mut head = 0.0;
    for w in STEM_SOLID_HEAD.windows(2) {
        let ((y0, r0), (y1, r1)) = (w[0], w[1]);
        if y >= y0 {
            // The last taper runs on into the lid.
            head = r0 + (r1 - r0) * (y - y0) / (y1 - y0);
        }
    }
    cone.max(head)
}

/// The heights the rings are at, place metres: close where it is stood
/// against, one at [`BARK_TO`] exactly and one where each taper begins.
fn heights(foot: f32, end: f32) -> Vec<f32> {
    let mut ys = vec![foot];
    loop {
        let y = *ys.last().unwrap_or(&end);
        if y >= end {
            return ys;
        }
        let step = if y < 12.0 {
            1.0
        } else if y < 30.0 {
            1.5
        } else if y < BARK_TO {
            2.0
        } else {
            3.5
        };
        let next = STEM_SOLID_HEAD
            .iter()
            .map(|&(at, _)| at)
            .chain([BARK_TO, end])
            .filter(|&at| at > y)
            .fold(y + step, f32::min);
        ys.push(next);
    }
}

/// **The great trunk**, about its solid's middle.
pub fn stem(s: &Solid, seed: u32, p: &Palette) -> Mesh {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let sim::arena::Shape::Round { bottom, top, .. } = s.shape else {
        return Kit::new().build();
    };
    let (bottom, top) = (f(bottom), f(top));
    let (foot, roof) = (f(s.min.y), f(s.max.y));
    let height = roof - foot;
    let middle = (foot + roof) * 0.5;
    let cone = |y: f32| bottom + (top - bottom) * (y - foot) / height;
    // The great fall is the light on this side of the basin: its bearing.
    let fall = &sim::underfall::rent::FALLS[0];
    let lit_from = {
        let x = (fall.x[0] + fall.x[1]) as f32 * 0.5 - (f(s.min.x) + f(s.max.x)) * 0.5;
        let z = fall.tip as f32 - (f(s.min.z) + f(s.max.z)) * 0.5;
        z.atan2(x)
    };

    // ---- The head's ribs, like buttress roots: colour only.
    let ribs = 6 + (seed % 4) as usize;
    let phase = hash01(seed, 1, 201) * TAU;
    let head_of = |y: f32| ((y - (roof - STEM_HEAD)) / STEM_HEAD).clamp(0.0, 1.25);
    let rib_at = |a: f32, y: f32| {
        let h = head_of(y).min(1.0);
        (0.5 + 0.5 * (ribs as f32 * a + phase + 1.1 * h).cos()).powf(2.4)
    };

    // ---- The rings.
    let ys = heights(foot, roof + STEM_EMBED);
    let held = ys
        .iter()
        .position(|&y| y >= BARK_TO)
        .unwrap_or(ys.len() - 1);
    let cols: Vec<Vec<At>> = ys
        .iter()
        .map(|&y| ring(seed, y, solid_radius(y, cone(y))))
        .collect();
    let pt = |j: usize, k: usize| {
        let y = ys[j];
        let c = cols[j][k % (FURROWS * COLS)];
        let own = c.out.clamp(0.02 - IN, OUT - 0.05);
        let r = solid_radius(y, cone(y)) + own;
        Vec3::new(c.a.cos() * r, y - middle, c.a.sin() * r)
    };

    // ---- The colours.
    let rock = p.stem_rock();
    let moss = p.moss();
    let damp = [0.16, 0.17, 0.13];
    let shaft = (height - STEM_HEAD).max(1.0);
    // The colour of the strip between columns `k` and `k + 1` at ring `j`:
    // flat across it, so a furrow's edge is a line, and shaded along it.
    let colour = |j: usize, k: usize| -> [f32; 3] {
        let y = ys[j];
        let (i, c) = (k / COLS % FURROWS, k % COLS);
        let here = cols[j][k % (FURROWS * COLS)];
        let there = cols[j][(k + 1) % (FURROWS * COLS)];
        let (a, open) = (here.a, here.open.max(there.open));
        // A furrow belongs to the plate on either side; its lips to the one
        // before it.
        let of = if c < 2 {
            (i + FURROWS - 1) % FURROWS
        } else {
            i
        };
        let (seg, _) = plate(seed, of, y);
        let own = hash01(seed ^ seg.wrapping_mul(977), of as u32, 216);
        // Long streaks up the grain, and a broad wash of warmer and greyer
        // bark a quarter of the way round.
        let streak = vnoise(seed, k as f32 * 0.9, y / 7.0, 217);
        let wash = vnoise(seed, a.cos() * 3.0 + y / 40.0, a.sin() * 3.0, 218);
        let tone = 0.45 * own + 0.7 * wash - 0.05 + 0.3 * (streak - 0.5);
        let mut col = stem_plate(rock, tone);
        col = col.map(|v| (v * (0.84 + 0.32 * streak)).clamp(0.0, 1.0));
        let dark = stem_furrow(col);
        col = match c {
            // The furrow's two walls, one a little paler: an edge to see.
            0 => look::tint::mix(col, dark, 0.8 * open),
            1 => look::tint::mix(col, dark, open),
            2 => look::tint::mix(col, dark, 0.45 * open),
            4 | 5 => look::tint::mix(col, dark, 0.85 * open),
            7 | 8 => look::tint::mix(col, dark, open),
            _ => col,
        };
        // The dark under the foot of the next plate up.
        let (seg_up, _) = plate(seed, of, ys[(j + 1).min(ys.len() - 1)]);
        if seg_up != seg && c >= 3 {
            col = col.map(|v| v * 0.45);
        }
        // Moss low down and up the side the spray comes to, in ragged
        // patches; the foot damp.
        let side = 0.5 + 0.5 * (a - lit_from - 0.5).cos();
        let patch =
            vnoise(seed, a * 23.0, y / 5.0, 219) * 0.6 + vnoise(seed, a * 71.0, y / 1.7, 220) * 0.4;
        let reach = 4.0 + 24.0 * side * side;
        let grown = ease((patch - 0.6 + 0.24 * (1.0 - y / reach).clamp(-1.0, 1.0)) * 6.0)
            * ease((reach - y) / 8.0 + 0.3);
        let green = moss.map(|v| (v * (0.75 + 0.6 * patch)).clamp(0.0, 1.0));
        col = look::tint::mix(col, green, 0.75 * grown);
        let wet = 1.0 - ease((y - 0.5) / (1.5 + 4.0 * patch));
        col = look::tint::mix(col, damp, 0.5 * wet);
        col = look::tint::mix(col, p.down_the_height(col, (y - foot) / shaft), 0.4);
        // The head's own colour, ribbed and bedded, eased in.
        let up = ease((y - BARK_TO) / EASE);
        if up > 0.0 {
            let head = head_of(y).min(1.0);
            let tone = vnoise(seed, y * 0.11, 0.5, 205);
            let old = stem_groove(stem_bed(rock, tone, head), rib_at(a, y));
            col = look::tint::mix(col, old, up);
        }
        col
    };

    let mut kit = Kit::new();
    let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
    for j in 0..held {
        for k in 0..FURROWS * COLS {
            let q = [pt(j, k), pt(j, k + 1), pt(j + 1, k + 1), pt(j + 1, k)];
            let out = flat(q[0] + q[2]);
            let n = (q[2] - q[0]).cross(q[3] - q[1]).normalize_or(out);
            let n = if n.dot(out) < 0.0 { -n } else { n };
            let (low, high) = (colour(j, k), colour(j + 1, k));
            kit.smooth_poly(&q, &[n; 4], &[low, low, high, high]);
        }
    }
    // Above what is stood against, one column to a furrow; the first band
    // is stitched to all seven below it, so that there is no crack.
    for j in held..ys.len() - 1 {
        for i in 0..FURROWS {
            let k = i * COLS;
            let mut face = vec![pt(j + 1, k)];
            if j == held {
                face.extend((0..=COLS).map(|n| pt(j, k + n)));
            } else {
                face.extend([pt(j, k), pt(j, k + COLS)]);
            }
            face.push(pt(j + 1, k + COLS));
            kit.poly(&face, flat(face[0] + face[1]), colour(j, k + 3));
        }
    }
    // **Lit by the basin** (`Palette::bounce`): the side of the fall the
    // most, the side turned from it the least.
    let lent = p.bounce(0.0);
    kit.recolour(0, |at, _, c| {
        let towards = 0.5 + 0.5 * (at.z.atan2(at.x) - lit_from).cos();
        let y = at.y + middle;
        let gain = (lent.gain * (0.22 + 0.75 * towards * towards)).max(1.0);
        let gain = gain + (1.0 - gain) * ease((y - BARK_TO) / EASE);
        let t = ease((y - BARK_TO) / EASE);
        let tint = lent.tint.map(|v| v + (1.0 - v) * t);
        [c[0] * tint[0], c[1] * tint[1], c[2] * tint[2], gain]
    });
    kit.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::Shape;

    fn great_trunk() -> Solid {
        let land = sim::underfall::layout::land();
        let near: Vec<Solid> = sim::underfall::layout::extras(&land)
            .into_iter()
            .filter(|s| {
                matches!(s.shape, Shape::Round { .. })
                    && s.material == Material::Rock
                    && s.max.y.to_f32_for_render() - s.min.y.to_f32_for_render() > 100.0
                    && s.min.z.to_f32_for_render() <= sim::underfall::roof::WALL_Z as f32
            })
            .collect();
        assert_eq!(near.len(), 1, "one stem is in sight");
        near[0]
    }

    /// **The drawn face of the great trunk is where the solid is**, from the
    /// lake's bed to the lid: never more than [`OUT`] outside it nor [`IN`]
    /// inside, asked at points all over every face, not only at its corners;
    /// and every bearing at every height has a face.
    #[test]
    fn the_great_trunk_is_drawn_where_it_is_solid() {
        let s = great_trunk();
        let f = |v: sim::Fx| v.to_f32_for_render();
        let Shape::Round { bottom, top, .. } = s.shape else {
            panic!("round");
        };
        let (foot, roof) = (f(s.min.y), f(s.max.y));
        let mesh = stem(&s, 7, &look::palette::of(ArenaId::UNDERFALL));
        let ps: Vec<Vec3> = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions")
            .iter()
            .map(|&v| Vec3::from(v))
            .collect();
        let idx: Vec<usize> = mesh.indices().expect("indices").iter().collect();
        let (mut out, mut inside) = (0.0f32, 0.0f32);
        const BEARINGS: usize = 360;
        let rows = (roof - foot) as usize;
        let mut covered = vec![false; BEARINGS * rows];
        for t in idx.chunks(3) {
            let [a, b, c] = [ps[t[0]], ps[t[1]], ps[t[2]]];
            const N: usize = 6;
            for u in 0..=N {
                for v in 0..=N - u {
                    let (u, v) = (u as f32 / N as f32, v as f32 / N as f32);
                    let q = a + (b - a) * u + (c - a) * v;
                    let y = q.y + (foot + roof) * 0.5;
                    let cone = f(bottom) + (f(top) - f(bottom)) * (y - foot) / (roof - foot);
                    let d = q.x.hypot(q.z) - solid_radius(y, cone);
                    if y <= roof + 1e-3 {
                        out = out.max(d);
                        inside = inside.max(-d);
                    }
                }
            }
            // Which bearings and heights this face spans, its bearings
            // taken about its first corner so that none wraps.
            let at = |q: Vec3| (q.z.atan2(q.x).rem_euclid(TAU), q.y + (foot + roof) * 0.5);
            let [a, b, c] = [at(a), at(b), at(c)];
            let near = |x: f32| a.0 + (x - a.0 + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
            let (b, c) = ((near(b.0), b.1), (near(c.0), c.1));
            let lo = a.0.min(b.0).min(c.0);
            let hi = a.0.max(b.0).max(c.0);
            let (ylo, yhi) = (a.1.min(b.1).min(c.1), a.1.max(b.1).max(c.1));
            let n = |a: f32| (a / TAU * BEARINGS as f32).floor() as i32;
            let row = |y: f32| ((y - foot).max(0.0) as usize).min(rows - 1);
            for i in n(lo)..=n(hi) {
                for j in row(ylo)..=row(yhi) {
                    covered[j * BEARINGS + i.rem_euclid(BEARINGS as i32) as usize] = true;
                }
            }
        }
        println!(
            "out {out:.3} m, inside {inside:.3} m, {} triangles",
            idx.len() / 3
        );
        assert!(out <= OUT, "drawn {out} m outside the solid");
        assert!(inside <= IN, "drawn {inside} m inside the solid");
        assert!(covered.iter().all(|&c| c), "a hole in the bark");
    }
}
