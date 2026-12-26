//! **The great bones and the picked skeletons, drawn** (`sim::shelf::open`,
//! `bones` and `hole`): ribs, vertebrae, a skull and jaw, splinters and
//! broken rock. **The drawing sits on the boxes**: each rib is one tapering
//! curve through the boxes that are its solid, drawn by the lowest of them;
//! a vertebra stays in its drum, the skull and jaw in theirs. Colours are
//! `look::bone`.

use std::sync::OnceLock;

use super::*;
use sim::arena::Shape;
use std::f32::consts::TAU;

/// The ground the bones lie on, **as they are drawn**: a box of the bowl is
/// handed to the forms lowered by the bowl's datum (`stream::as_drawn`).
const TOP: f32 = 0.0;

/// **What one of the skeletons' solids is drawn as.**
pub enum Piece {
    /// A rib, through the boxes `through`, leaning along `inward`.
    Rib {
        through: Vec<Solid>,
        small: bool,
    },
    /// Part of a rib drawn with its lowest box.
    Carried,
    Vertebra {
        axis: Vec3,
        r: f32,
        h: f32,
    },
    /// The cranium and snout, `toward` the jaw; `wide` and `tall` scale it.
    Skull {
        toward: Vec3,
        wide: f32,
        tall: f32,
    },
    /// The lower jaw, its box's middle `ahead` of the skull's.
    Jaw {
        toward: Vec3,
        wide: f32,
        tall: f32,
        skull: Vec3,
    },
    /// A splinter of bone, or of rock.
    Chip,
    /// One of the pale round things in the ring of stones.
    Egg,
}

fn f(v: sim::Fx) -> f32 {
    v.to_f32_for_render()
}

fn centre(s: &Solid) -> Vec3 {
    (Vec3::new(f(s.min.x), f(s.min.y), f(s.min.z)) + Vec3::new(f(s.max.x), f(s.max.y), f(s.max.z)))
        * 0.5
}

/// A box as the forms are handed it: lowered by the bowl's datum.
fn lowered(s: &Solid) -> Solid {
    let down = sim::V3::new(
        sim::Fx::ZERO,
        sim::Fx::ratio(sim::underfall::bowl::DATUM, 100),
        sim::Fx::ZERO,
    );
    let mut low = *s;
    low.min = low.min.sub(down);
    low.max = low.max.sub(down);
    low
}

/// The solids of both lures, each with what it is.
fn all() -> &'static [(Solid, Piece)] {
    static ALL: OnceLock<Vec<(Solid, Piece)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out = Vec::new();
        for lure in [
            sim::shelf::open::bones::lure(),
            sim::shelf::open::hole::lure(),
        ] {
            let lowered: Vec<Solid> = lure.solids.iter().map(lowered).collect();
            told(&lowered, &mut out);
        }
        let eggs = sim::shelf::open::nest::lure().solids;
        for s in eggs.iter().filter(|s| s.material == Material::Snow) {
            out.push((lowered(s), Piece::Egg));
        }
        out
    })
}

/// Tell a lure's solids apart, in the order it lays them.
fn told(solids: &[Solid], out: &mut Vec<(Solid, Piece)>) {
    let mut i = 0;
    let mut skull: Option<(Vec3, f32, f32)> = None;
    while i < solids.len() {
        let s = solids[i];
        match s.shape {
            Shape::Turned { half_wide, .. } if f(half_wide) > 0.12 => {
                let small = f(half_wide) < 0.2;
                let n = if small { 3 } else { 6 };
                let through = solids[i..i + n].to_vec();
                out.push((s, Piece::Rib { through, small }));
                for &c in &solids[i + 1..i + n] {
                    out.push((c, Piece::Carried));
                }
                i += n;
                continue;
            }
            Shape::Turned { .. } => out.push((s, Piece::Chip)),
            Shape::Round { bottom, .. } => {
                let (r, h) = (f(bottom), f(s.max.y) - TOP);
                if r < 0.45 && r > 0.33 || r < 0.26 {
                    // A vertebra: its axis is toward its neighbour.
                    let near = |k: usize| {
                        solids.get(k).filter(|o| {
                            o.shape == s.shape && (centre(o) - centre(&s)).length() < 1.0
                        })
                    };
                    let other = near(i + 1).or_else(|| near(i.wrapping_sub(1)));
                    let axis = other.map_or(Vec3::X, |o| centre(o) - centre(&s));
                    let axis = Vec3::new(axis.x, 0.0, axis.z).normalize_or(Vec3::X);
                    out.push((s, Piece::Vertebra { axis, r, h }));
                } else if let Some((at, wide, tall)) = skull.take() {
                    let toward = centre(&s) - at;
                    let toward = Vec3::new(toward.x, 0.0, toward.z).normalize_or(Vec3::X);
                    // The skull before it is turned toward it.
                    if let Some((_, Piece::Skull { toward: t, .. })) = out.last_mut() {
                        *t = toward;
                    }
                    out.push((
                        s,
                        Piece::Jaw {
                            toward,
                            wide,
                            tall,
                            skull: at,
                        },
                    ));
                } else {
                    let (wide, tall) = (r / 1.4, h / 1.8);
                    skull = Some((centre(&s), wide, tall));
                    out.push((
                        s,
                        Piece::Skull {
                            toward: Vec3::X,
                            wide,
                            tall,
                        },
                    ));
                }
            }
            _ => {}
        }
        i += 1;
    }
}

/// **Is this solid one of a skeleton's?** (The Underfall's only: the caller
/// asks by arena.)
pub fn of(s: &Solid) -> Option<&'static Piece> {
    all()
        .iter()
        .find(|(a, _)| a.min == s.min && a.max == s.max && a.material == s.material)
        .map(|(_, p)| p)
}

/// The piece drawn about `s`'s middle, or nothing if another box draws it.
pub fn draw(piece: &Piece, s: &Solid, p: &Palette) -> Option<Mesh> {
    let mid = centre(s);
    let seed = super::seed_of(mid, Vec3::ZERO);
    let mut kit = Kit::new();
    match piece {
        Piece::Carried => return None,
        Piece::Rib { through, small } => rib(&mut kit, through, *small, mid, seed, p),
        Piece::Vertebra { axis, r, h } => vertebra(&mut kit, *axis, *r, *h, mid, seed, p),
        Piece::Skull { toward, wide, tall } => {
            let frame = Frame::new(mid, mid, *toward, *wide, *tall);
            skull(&mut kit, &frame, seed, p);
        }
        Piece::Jaw {
            toward,
            wide,
            tall,
            skull,
        } => {
            let frame = Frame::new(*skull, mid, *toward, *wide, *tall);
            jaw(&mut kit, &frame, seed, p);
        }
        Piece::Chip => chip(&mut kit, s, mid, seed, p),
        Piece::Egg => egg(&mut kit, s, mid, seed, p),
    }
    let mut mesh = kit.build();
    crate::shapes::lay_natural(&mut mesh, crate::shapes::NATURAL_STONE);
    crate::shapes::lay_bend(&mut mesh);
    Some(mesh)
}

// ---------------------------------------------------------------------------
// Parts
// ---------------------------------------------------------------------------

/// The lift of the ambient on a bone (`Kit::vert`'s alpha): its shaded side
/// stays clearly paler than the grey rock's.
const LIFT: f32 = 1.7;

/// **A skin over a grid**: `rows` rings of `round` points, closed round,
/// each with a colour; smooth normals from its neighbours.
fn skin(kit: &mut Kit, round: usize, at: &[Vec3], rgb: &[[f32; 3]]) {
    let rows = at.len() / round;
    let ring_mid: Vec<Vec3> = (0..rows)
        .map(|r| at[r * round..(r + 1) * round].iter().copied().sum::<Vec3>() / round as f32)
        .collect();
    let mut ids = Vec::with_capacity(at.len());
    for r in 0..rows {
        for i in 0..round {
            let v = |r: usize, i: usize| at[r * round + i % round];
            let along = v((r + 1).min(rows - 1), i) - v(r.saturating_sub(1), i);
            let across = v(r, i + 1) - v(r, i + round - 1);
            let out = v(r, i) - ring_mid[r];
            let n = along.cross(across);
            let n = if n.dot(out) < 0.0 { -n } else { n };
            let n = if n.length_squared() < 1e-10 { out } else { n };
            ids.push(kit.vert(v(r, i), n, rgb[r * round + i], LIFT));
        }
    }
    for r in 0..rows - 1 {
        for i in 0..round {
            let q = |r: usize, i: usize| ids[r * round + i % round];
            kit.tri(q(r, i), q(r, i + 1), q(r + 1, i + 1));
            kit.tri(q(r, i), q(r + 1, i + 1), q(r + 1, i));
        }
    }
}

/// A square-ish round: `c` pushed toward the corners.
fn squared(c: f32, e: f32) -> f32 {
    c.signum() * c.abs().powf(e)
}

/// A spike from a three-sided foot to a point.
fn spike(kit: &mut Kit, foot: Vec3, tip: Vec3, r: f32, rgb: [f32; 3]) {
    let axis = (tip - foot).normalize_or(Vec3::Y);
    let a = axis.cross(Vec3::X).normalize_or(Vec3::Z);
    let b = axis.cross(a);
    let ring: [Vec3; 3] = std::array::from_fn(|k| {
        let t = TAU * k as f32 / 3.0;
        foot + (a * t.cos() + b * t.sin()) * r
    });
    for k in 0..3 {
        let (u, v) = (ring[k], ring[(k + 1) % 3]);
        kit.poly(&[u, v, tip], (u + v) * 0.5 - foot, rgb);
    }
}

/// A point of a polyline at a share of its length.
fn along(line: &[Vec3], lengths: &[f32], t: f32) -> Vec3 {
    let want = t * lengths[lengths.len() - 1];
    let k = lengths
        .partition_point(|&l| l < want)
        .clamp(1, line.len() - 1);
    let span = (lengths[k] - lengths[k - 1]).max(1e-5);
    line[k - 1].lerp(line[k], ((want - lengths[k - 1]) / span).clamp(0.0, 1.0))
}

/// Corners cut off a polyline, its ends kept.
fn smoothed(mut line: Vec<Vec3>) -> Vec<Vec3> {
    for _ in 0..3 {
        let mut next = vec![line[0]];
        for w in line.windows(2) {
            next.push(w[0].lerp(w[1], 0.25));
            next.push(w[0].lerp(w[1], 0.75));
        }
        next.push(line[line.len() - 1]);
        line = next;
    }
    line
}

/// **One rib**: a tapering curve from under the grass through its boxes,
/// leaning in. A rib of boxes under two metres is one snapped off, its end
/// splintered.
fn rib(kit: &mut Kit, through: &[Solid], small: bool, mid: Vec3, seed: u32, p: &Palette) {
    let c: Vec<Vec3> = through.iter().map(centre).collect();
    let n = c.len();
    let top = f(through[n - 1].max.y);
    let snapped = !small && top - TOP < 2.0;
    let Shape::Turned { cos, sin, .. } = through[0].shape else {
        return;
    };
    // Along the spine; the rib lies in the plane across it.
    let spine = Vec3::new(f(cos), 0.0, f(sin)).normalize_or(Vec3::X);
    let flat = |v: Vec3, y: f32| Vec3::new(v.x, y, v.z);
    // The way out from the root: toward the second box.
    let out = Vec3::new(c[1].x - c[0].x, 0.0, c[1].z - c[0].z).normalize_or(spine.cross(Vec3::Y));
    let foot = flat(c[0], TOP - 0.35);
    let h0 = f(through[0].max.y) - TOP;
    if small {
        return curled(kit, through, spine, out, mid, seed, p);
    }
    let mut line = vec![foot, flat(c[0], TOP + 0.65 * h0)];
    line.push(flat(c[0].lerp(c[1], 0.45), f(through[0].max.y) + 0.04 * h0));
    let upto = if snapped { 3 } else { n };
    for k in 1..upto {
        line.push(c[k]);
    }
    if !snapped {
        // The tip, out to the last box's far end.
        let last = c[n - 1];
        line.push(last - out * 0.24 - Vec3::Y * 0.06);
    }
    let line = smoothed(line);
    let mut lengths = vec![0.0];
    for w in line.windows(2) {
        lengths.push(lengths[lengths.len() - 1] + w[0].distance(w[1]));
    }
    let (rows, round) = (30, 12);
    // Half widths along the spine and across, at the foot and the tip.
    let (a0, a1, n0, n1) = (0.215, 0.11, 0.27, 0.12);
    let mut at = Vec::with_capacity(rows * round);
    let mut rgb = Vec::with_capacity(rows * round);
    for r in 0..rows {
        let t = r as f32 / (rows - 1) as f32;
        let here = along(&line, &lengths, t);
        let tangent = (along(&line, &lengths, (t + 0.03).min(1.0))
            - along(&line, &lengths, (t - 0.03).max(0.0)))
        .normalize_or(Vec3::Y);
        let across = spine.cross(tangent).normalize_or(out);
        let taper = if snapped { t * 0.3 } else { t };
        // A swelling at the root, and a little unevenness all the way up.
        let swell =
            1.0 + 0.12 * (1.0 - t / 0.18).max(0.0) + 0.1 * (vnoise(seed, t * 9.0, 0.3, 701) - 0.5);
        let (wa, wn) = (
            (a0 + (a1 - a0) * taper) * swell,
            (n0 + (n1 - n0) * taper) * swell,
        );
        let end = !snapped && r == rows - 1;
        let (wa, wn) = if end { (0.015, 0.015) } else { (wa, wn) };
        for i in 0..round {
            let a = TAU * i as f32 / round as f32;
            let v =
                here + spine * squared(a.cos(), 0.75) * wa + across * squared(a.sin(), 0.75) * wn;
            at.push(v - mid);
            // Streaks along the bone, a groove down each broad face, a few
            // cracks round it.
            let mut tone = 0.76
                + 0.4 * (vnoise(seed, i as f32 * 0.9, t * 3.0, 702) - 0.5)
                + 0.2 * (vnoise(seed, i as f32 * 2.3, t * 19.0, 703) - 0.5);
            if i == 0 || i == round / 2 {
                tone -= 0.18;
            }
            if vnoise(seed, t * 23.0, 0.7, 704) > 0.78 {
                tone -= 0.2;
            }
            rgb.push(look::bone::bone(p, tone, v.y - TOP));
        }
    }
    skin(kit, round, &at, &rgb);
    if !snapped {
        return;
    }
    // **The break**: teeth of bone round a darker heart, and two long
    // splinters, one bent in the way the rest of it went.
    let ring = &at[(rows - 1) * round..];
    let heart = ring.iter().copied().sum::<Vec3>() / round as f32;
    let room = top - (heart.y + mid.y);
    for i in 0..round {
        let (a, b) = (ring[i], ring[(i + 1) % round]);
        let long = room * (0.15 + 0.6 * hash01(seed, i as u32, 705));
        let tip = a.lerp(b, hash01(seed, i as u32, 706)).lerp(heart, 0.1) + Vec3::Y * long;
        let shade = hash01(seed, i as u32, 707);
        kit.poly(
            &[a, b, tip],
            (a + b) * 0.5 - heart,
            look::bone::bone(p, 0.8, 1.5),
        );
        kit.poly(
            &[a, tip, b],
            heart - (a + b) * 0.5,
            look::bone::broken(p, shade),
        );
        kit.poly(
            &[a, b, heart - Vec3::Y * 0.08],
            Vec3::Y,
            look::bone::broken(p, shade * 0.4),
        );
    }
    let up = |v: Vec3, y: f32| Vec3::new(v.x, y - mid.y, v.z);
    spike(
        kit,
        heart + out * 0.12,
        up(heart + out * 0.2, top),
        0.09,
        look::bone::bone(p, 0.75, 1.5),
    );
    spike(
        kit,
        heart - out * 0.1,
        up(heart - out * 0.62, top - 0.04),
        0.11,
        look::bone::bone(p, 0.66, 1.5),
    );
}

/// **A small rib**: thin and pale, up out of the ground by the spine,
/// bowed wide through its boxes and curled back in at the top, as far as
/// the boxes let it. Its foot is swept a little along the spine and its tip
/// the other way, so it is a curve from the side too.
fn curled(
    kit: &mut Kit,
    through: &[Solid],
    spine: Vec3,
    out: Vec3,
    mid: Vec3,
    seed: u32,
    p: &Palette,
) {
    const ROWS: usize = 18;
    const ROUND: usize = 7;
    let c: Vec<Vec3> = through.iter().map(centre).collect();
    let at_y = |v: Vec3, y: f32| Vec3::new(v.x, y, v.z);
    let (h0, top) = (f(through[0].max.y) - TOP, f(through[2].max.y) - TOP);
    let line = smoothed(vec![
        // Out of the ground on the spine's side of the first box.
        at_y(c[0] - out * 0.36, TOP - 0.06) - spine * 0.1,
        at_y(c[0] - out * 0.14, TOP + 0.1) - spine * 0.08,
        at_y(c[0] + out * 0.08, TOP + h0 * 0.8) - spine * 0.09,
        at_y(c[1] + out * 0.14, TOP + top * 0.5),
        at_y(c[1] + out * 0.11, TOP + top * 0.78) + spine * 0.04,
        at_y(c[2], TOP + top * 0.98) + spine * 0.09,
        at_y(c[2] - out * 0.2, TOP + top * 0.9) + spine * 0.11,
    ]);
    let mut lengths = vec![0.0];
    for w in line.windows(2) {
        lengths.push(lengths[lengths.len() - 1] + w[0].distance(w[1]));
    }
    let mut at = Vec::new();
    let mut rgb = Vec::new();
    for r in 0..ROWS {
        let t = r as f32 / (ROWS - 1) as f32;
        let here = along(&line, &lengths, t);
        let tangent = (along(&line, &lengths, (t + 0.04).min(1.0))
            - along(&line, &lengths, (t - 0.04).max(0.0)))
        .normalize_or(Vec3::Y);
        let across = spine.cross(tangent).normalize_or(out);
        let wide = if r == ROWS - 1 {
            0.008
        } else {
            0.085 * (1.0 - 0.65 * t)
        };
        for i in 0..ROUND {
            let a = TAU * i as f32 / ROUND as f32;
            let v = here + spine * a.cos() * wide + across * a.sin() * wide * 1.15;
            at.push(v - mid);
            let tone = 0.82 + 0.3 * (vnoise(seed, i as f32, t * 8.0, 706) - 0.5);
            rgb.push(look::bone::bone(p, tone, v.y - TOP + 0.35));
        }
    }
    skin(kit, ROUND, &at, &rgb);
}

/// **A vertebra** lying along the spine: a spool flared at both ends, a
/// blade standing up off it and a wing each side.
fn vertebra(kit: &mut Kit, axis: Vec3, r: f32, h: f32, mid: Vec3, seed: u32, p: &Palette) {
    const ROUND: usize = 12;
    let side = axis.cross(Vec3::Y);
    let base = Vec3::new(mid.x, TOP, mid.z) - mid;
    let heart = base + Vec3::Y * h * 0.2;
    // Along the axis as a share of `r`, the spool's radius as a share.
    let rows = [
        (-0.80, 0.05),
        (-0.84, 0.86),
        (-0.66, 1.0),
        (-0.34, 0.70),
        (0.34, 0.70),
        (0.66, 1.0),
        (0.84, 0.86),
        (0.80, 0.05),
    ];
    let mut at = Vec::new();
    let mut rgb = Vec::new();
    for (j, &(t, w)) in rows.iter().enumerate() {
        for i in 0..ROUND {
            let a = TAU * i as f32 / ROUND as f32;
            let lump = 1.0 + 0.12 * (hash01(seed, (j * ROUND + i) as u32, 710) - 0.5);
            let v = heart
                + axis * t * r
                + (side * a.cos() * r * 0.62 + Vec3::Y * a.sin() * h * 0.42) * w * lump;
            at.push(v);
            // The flared ends are worn pale, the waist stained.
            let tone = if w > 0.8 { 0.82 } else { 0.5 }
                + 0.22 * (hash01(seed, (j * ROUND + i) as u32, 711) - 0.5);
            rgb.push(look::bone::bone(p, tone, v.y + mid.y - TOP + 0.2));
        }
    }
    skin(kit, ROUND, &at, &rgb);
    let stone = |t: f32| look::bone::bone(p, t, 0.9);
    // A tapered block from one rectangle to another.
    let mut limb = |from: Vec3, to: Vec3, u: Vec3, v: Vec3, thin: f32, tone: f32| {
        let a = [from + u + v, from - u + v, from - u - v, from + u - v];
        let b = a.map(|c| to + (c - from) * thin);
        for i in 0..4 {
            let k = (i + 1) % 4;
            let out = (a[i] + a[k]) * 0.5 - from;
            kit.poly(
                &[a[i], a[k], b[k], b[i]],
                out,
                stone(tone + 0.07 * (i % 2) as f32),
            );
        }
        kit.poly(&b, to - from, stone(tone + 0.2));
    };
    // The blade, leaning back a little.
    let lean = -axis * r * (0.08 + 0.2 * hash01(seed, 1, 712));
    let tall = h * (0.9 + 0.1 * hash01(seed, 2, 712));
    limb(
        heart,
        base + Vec3::Y * tall + lean,
        axis * r * 0.3,
        side * r * 0.14,
        0.6,
        0.6,
    );
    // The wings, low and blunt.
    for way in [side, -side] {
        limb(
            heart + way * r * 0.4,
            base + way * r * 0.96 + Vec3::Y * h * 0.34,
            axis * r * 0.2,
            Vec3::Y * h * 0.11,
            0.7,
            0.62,
        );
    }
}

/// **Where a skull's own coordinates are**: `f` forward, `s` to its side,
/// `u` up over the ground, in the great skull's metres, scaled.
struct Frame {
    origin: Vec3,
    mid: Vec3,
    fwd: Vec3,
    side: Vec3,
    wide: f32,
    tall: f32,
}

impl Frame {
    fn new(skull: Vec3, mid: Vec3, fwd: Vec3, wide: f32, tall: f32) -> Frame {
        Frame {
            origin: Vec3::new(skull.x, TOP, skull.z),
            mid,
            fwd,
            side: fwd.cross(Vec3::Y),
            wide,
            tall,
        }
    }

    fn at(&self, f: f32, s: f32, u: f32) -> Vec3 {
        self.origin + (self.fwd * f + self.side * s) * self.wide + Vec3::Y * u * self.tall
            - self.mid
    }
}

/// The great skull's sections, back to snout: along, half width, under, over.
const SKULL: [[f32; 4]; 12] = [
    [-1.28, 0.14, 0.35, 0.72],
    [-1.12, 0.66, 0.00, 1.26],
    [-0.78, 1.00, -0.30, 1.66],
    [-0.30, 1.10, -0.30, 1.80],
    [0.18, 1.12, -0.30, 1.80],
    [0.52, 1.16, -0.25, 1.66],
    [0.82, 0.86, -0.15, 1.22],
    [1.20, 0.56, 0.20, 1.06],
    [1.62, 0.50, 0.30, 0.90],
    [2.12, 0.46, 0.30, 0.80],
    [2.52, 0.30, 0.30, 0.62],
    [2.66, 0.03, 0.40, 0.46],
];

fn section(f: f32) -> [f32; 3] {
    let k = SKULL
        .partition_point(|s| s[0] < f)
        .clamp(1, SKULL.len() - 1);
    let (a, b) = (SKULL[k - 1], SKULL[k]);
    let t = ((f - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i + 1] + (b[i + 1] - a[i + 1]) * t)
}

/// A point of the skull's surface in its own metres: `(f, s, u)`, at `a`
/// round from the crown.
fn brow(f: f32, a: f32) -> Vec3 {
    let [w, lo, hi] = section(f);
    let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    Vec3::new(
        f,
        w * squared(a.sin(), 0.72),
        mid + half * squared(a.cos(), 0.72),
    )
}

/// **The cranium and the snout**: one skin, two deep sockets with a ridge
/// round each, nostrils, a seam down the crown and teeth along the lip.
fn skull(kit: &mut Kit, frame: &Frame, seed: u32, p: &Palette) {
    let small = frame.wide < 0.7;
    let (rows, round) = if small { (26, 28) } else { (48, 48) };
    // Socket and nostril: middle, how wide, how deep.
    let holes = [
        (brow(0.56, 0.98), 0.36, 0.34),
        (brow(0.56, -0.98), 0.36, 0.34),
        (brow(2.22, 0.55), 0.14, 0.14),
        (brow(2.22, -0.55), 0.14, 0.14),
    ];
    let mut at = Vec::with_capacity(rows * round);
    let mut rgb = Vec::with_capacity(rows * round);
    let dark = look::bone::hollow(p);
    for r in 0..rows {
        let f = SKULL[0][0] + (SKULL[11][0] - SKULL[0][0]) * r as f32 / (rows - 1) as f32;
        let [_, lo, hi] = section(f);
        for i in 0..round {
            let a = TAU * i as f32 / round as f32;
            let mut v = brow(f, a);
            let inward = Vec3::new(f, 0.0, (lo + hi) * 0.5);
            let out = (v - inward).normalize_or(Vec3::Z);
            let mut tone = 0.66
                + 0.45 * (vnoise(seed, v.x * 3.0 + v.y, v.z * 3.0, 720) - 0.5)
                + 0.22 * (vnoise(seed, v.x * 9.0, (v.y + v.z) * 9.0, 721) - 0.5);
            let mut deep = 0.0f32;
            for &(c, wide, by) in &holes {
                let d = v.distance(c);
                if d < wide {
                    let k = 1.0 - (d / wide).powi(4);
                    v -= out * by * k;
                    deep = deep.max((k * 2.2).min(1.0));
                } else if d < wide * 1.5 {
                    let k = 1.0 - (d - wide) / (wide * 0.5);
                    v += out * 0.07 * (wide / 0.36) * k;
                    tone += 0.25 * k;
                }
            }
            // The seam down the crown, wandering.
            let seam = v.y - 0.1 * (vnoise(seed, v.x * 7.0, 0.2, 722) - 0.5);
            if a.cos() > 0.0 && seam.abs() < 0.05 && v.x < 1.6 {
                tone -= 0.3;
            }
            at.push(frame.at(v.x, v.y, v.z));
            let c = look::bone::bone(p, tone, v.z * frame.tall);
            rgb.push(look::tint::mix(c, dark, deep));
        }
    }
    skin(kit, round, &at, &rgb);
    // The upper teeth.
    for k in 0..9 {
        let f = 1.1 + 1.3 * k as f32 / 8.0;
        for way in [1.0, -1.0] {
            let [w, lo, _] = section(f);
            let long = 0.18 + 0.12 * hash01(seed, k, 723);
            spike(
                kit,
                frame.at(f, way * w * 0.78, lo + 0.1),
                frame.at(f + 0.03, way * w * 0.84, lo - long),
                0.06 * frame.wide,
                look::bone::bone(p, 0.95, 1.5),
            );
        }
    }
}

/// **The lower jaw**: a bar each side from behind the sockets to the chin,
/// and its teeth.
fn jaw(kit: &mut Kit, frame: &Frame, seed: u32, p: &Palette) {
    const ROUND: usize = 8;
    for way in [1.0f32, -1.0] {
        // The back end stands up to where it hinged.
        let line = smoothed(
            [
                (-0.55, 1.02, 0.62),
                (-0.15, 1.08, 0.18),
                (0.7, 0.88, 0.10),
                (1.6, 0.52, 0.08),
                (2.34, 0.30, 0.12),
                (2.62, 0.0, 0.16),
            ]
            .iter()
            .map(|&(f, s, u)| Vec3::new(f, way * s, u))
            .collect(),
        );
        let mut lengths = vec![0.0];
        for w in line.windows(2) {
            lengths.push(lengths[lengths.len() - 1] + w[0].distance(w[1]));
        }
        const ROWS: usize = 18;
        let mut at = Vec::new();
        let mut rgb = Vec::new();
        for r in 0..ROWS {
            let t = r as f32 / (ROWS - 1) as f32;
            let here = along(&line, &lengths, t);
            let tangent = (along(&line, &lengths, (t + 0.04).min(1.0))
                - along(&line, &lengths, (t - 0.04).max(0.0)))
            .normalize_or(Vec3::X);
            let across = tangent.cross(Vec3::Z).normalize_or(Vec3::Y);
            let up = across.cross(tangent).normalize_or(Vec3::Z);
            let thick = if r == 0 {
                0.03
            } else {
                0.13 + 0.05 * (1.0 - t)
            };
            for i in 0..ROUND {
                let a = TAU * i as f32 / ROUND as f32;
                let v = here + across * a.cos() * thick * 0.8 + up * a.sin() * thick * 1.2;
                at.push(frame.at(v.x, v.y, v.z));
                let tone = 0.55 + 0.4 * (vnoise(seed, i as f32, t * 9.0, 724) - 0.5);
                rgb.push(look::bone::bone(p, tone, v.z * frame.tall));
            }
        }
        skin(kit, ROUND, &at, &rgb);
        for k in 0..7 {
            let f = 1.15 + 1.2 * k as f32 / 6.0;
            let s = way * (0.64 - 0.26 * (f - 1.15));
            let tall = 0.22 + 0.2 * hash01(seed, k + 9 * (way > 0.0) as u32, 725);
            spike(
                kit,
                frame.at(f, s, 0.2),
                frame.at(f - 0.02, s * 1.04, 0.2 + tall),
                0.065 * frame.wide,
                look::bone::bone(p, 0.92, 1.5),
            );
        }
    }
}

/// **What lies round**: a splinter of bone, pointed at both ends, or a run
/// of broken rock, inside its flat box.
fn chip(kit: &mut Kit, s: &Solid, mid: Vec3, seed: u32, p: &Palette) {
    let Shape::Turned { half, cos, sin, .. } = s.shape else {
        return;
    };
    let along = Vec3::new(f(cos), 0.0, f(sin)).normalize_or(Vec3::X);
    let side = along.cross(Vec3::Y);
    let half = f(half);
    let proud = f(s.max.y) - TOP;
    let base = Vec3::new(mid.x, TOP, mid.z) - mid;
    if hash01(seed, 0, 730) < 0.55 {
        const ROUND: usize = 6;
        let kink = (hash01(seed, 1, 730) - 0.5) * 0.08;
        let mut at = Vec::new();
        let mut rgb = Vec::new();
        for (r, &(t, w)) in [
            (-1.0f32, 0.1f32),
            (-0.8, 1.0),
            (-0.5, 0.65),
            (0.1, 0.55),
            (0.65, 0.8),
            (1.0, 0.1),
        ]
        .iter()
        .enumerate()
        {
            for i in 0..ROUND {
                let a = TAU * i as f32 / ROUND as f32;
                let v = base
                    + along * t * half
                    + side * (a.cos() * w * 0.085 + kink * (1.0 - t * t))
                    + Vec3::Y * (proud * 0.35 + a.sin() * w * proud * 0.65);
                at.push(v);
                let tone = 0.62 + 0.4 * (hash01(seed, (r * ROUND + i) as u32, 731) - 0.5);
                rgb.push(look::bone::bone(p, tone, 0.7));
            }
        }
        skin(kit, ROUND, &at, &rgb);
    } else {
        let n = (half * 5.0).ceil() as usize;
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let big = 0.6 + 0.4 * hash01(seed, k as u32, 732);
            let at = base + along * t * (half - 0.1) + Vec3::Y * proud * 0.25;
            let stone = look::summit::rock(p, 0.65 + 0.35 * hash01(seed, k as u32, 733));
            let at = at + side * 0.06 * (hash01(seed, k as u32, 734) - 0.5);
            kit.nugget(
                at,
                Vec3::new(0.42 * big, proud * 1.5 * big, 0.26 * big),
                seed + k as u32,
                stone,
            );
        }
    }
}

/// **An egg** in its drum: fatter below, sat in the ground, speckled.
fn egg(kit: &mut Kit, s: &Solid, mid: Vec3, seed: u32, p: &Palette) {
    const ROUND: usize = 14;
    const ROWS: usize = 10;
    let Shape::Round { bottom, .. } = s.shape else {
        return;
    };
    let (r, h) = (f(bottom), f(s.max.y) - TOP);
    let base = Vec3::new(mid.x, TOP, mid.z) - mid;
    let lean = Vec3::new(hash01(seed, 1, 740) - 0.5, 0.0, hash01(seed, 2, 740) - 0.5) * r * 0.3;
    let mut at = Vec::new();
    let mut rgb = Vec::new();
    for j in 0..ROWS {
        // From under the ground up to the crown.
        let t = j as f32 / (ROWS - 1) as f32;
        let a = -0.42 * std::f32::consts::PI + t * 0.91 * std::f32::consts::PI;
        let y = h * (0.47 + 0.53 * a.sin());
        let wide = r * a.cos().max(0.03) * (1.0 - 0.1 * a.sin());
        for i in 0..ROUND {
            let q = TAU * i as f32 / ROUND as f32;
            at.push(base + Vec3::new(q.cos() * wide, y, q.sin() * wide) + lean * t * t);
            let speck = hash01(seed, (j * ROUND + i) as u32, 741);
            let tone = if speck > 0.86 {
                0.25
            } else {
                0.8 + 0.2 * speck
            };
            rgb.push(look::bone::shell(p, tone, y));
        }
    }
    skin(kit, ROUND, &at, &rgb);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far a point is outside a solid, metres.
    fn outside(s: &Solid, v: Vec3) -> f32 {
        let c = centre(s);
        let dy = (v.y - f(s.max.y)).max(f(s.min.y) - v.y).max(0.0);
        let flat = match s.shape {
            Shape::Turned {
                half,
                half_wide,
                cos,
                sin,
            } => {
                let (x, z) = (v.x - c.x, v.z - c.z);
                let a = (x * f(cos) + z * f(sin)).abs() - f(half);
                let b = (z * f(cos) - x * f(sin)).abs() - f(half_wide);
                a.max(0.0).hypot(b.max(0.0))
            }
            Shape::Round { bottom, top, .. } => {
                let t = ((v.y - f(s.min.y)) / (f(s.max.y) - f(s.min.y))).clamp(0.0, 1.0);
                let r = f(bottom) + (f(top) - f(bottom)) * t;
                ((v.x - c.x).hypot(v.z - c.z) - r).max(0.0)
            }
            _ => 0.0,
        };
        flat.hypot(dy)
    }

    #[test]
    fn the_bones_stay_on_their_solids() {
        let p = look::palette::of(sim::arena::ArenaId::UNDERFALL);
        let all = all();
        let (mut tris, mut worst, mut drawn) = (0, 0.0f32, 0);
        for (s, piece) in all {
            let Some(mesh) = draw(piece, s, &p) else {
                continue;
            };
            drawn += 1;
            tris += mesh.indices().map_or(0, |i| i.len()) / 3;
            let ps = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .expect("positions");
            assert!(!ps.is_empty());
            for &v in ps {
                let v = Vec3::from(v) + centre(s);
                // What is under the ground is nobody's concern.
                if v.y < TOP + 0.05 {
                    continue;
                }
                let off = all
                    .iter()
                    .map(|(s, _)| outside(s, v))
                    .fold(f32::MAX, f32::min);
                worst = worst.max(off);
            }
        }
        println!("{drawn} pieces, {tris} triangles, {worst:.2} m proud at most");
        assert!(drawn > 60, "{drawn}");
        assert!(worst < 0.3, "{worst} m outside every solid");
    }

    /// Vertebrae, skulls and jaws are told apart.
    #[test]
    fn a_spine_is_not_a_row_of_heads() {
        let count = |want: fn(&Piece) -> bool| all().iter().filter(|(_, p)| want(p)).count();
        assert_eq!(count(|p| matches!(p, Piece::Skull { .. })), 3);
        assert_eq!(count(|p| matches!(p, Piece::Jaw { .. })), 3);
        assert_eq!(count(|p| matches!(p, Piece::Vertebra { .. })), 34);
    }

    /// Every rib of the great skeleton is drawn by one box, and one of them
    /// is the snapped one.
    #[test]
    fn a_rib_is_one_curve() {
        let ribs: Vec<usize> = all()
            .iter()
            .filter_map(|(_, p)| match p {
                Piece::Rib {
                    through,
                    small: false,
                } => Some(through.len()),
                _ => None,
            })
            .collect();
        assert_eq!(ribs, vec![6; 14]);
    }
}
