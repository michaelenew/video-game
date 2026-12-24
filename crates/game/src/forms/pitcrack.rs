//! **The cracks of the Underfall's roof**, along the geology's lines
//! (`sim::underfall::geology::line`): where water came down and left its
//! mineral, so that somebody looking up sees why the crystals are where they
//! are. Each is a strip laid on the roof's surface (`pitroof`): black inside,
//! sharp lips that stand down from the rock, and beside them the stain of
//! what came through -- pale mineral and damp for a seam, dark earth and root
//! hair where a root has got in. Short side cracks craze the rock off it.
//!
//! Drawn only; nothing stands on a crack.

use super::*;
use sim::underfall::geology::{self, CRACKS, Kind};
use sim::underfall::rent;

/// How far apart a crack is sampled along it, metres.
const STEP: f32 = 3.0;
/// How far under the surface the strip lies, so that no chord of it dips
/// into the rock.
const UNDER: f32 = 0.35;

/// A sample of a crack: its middle on the plan, the way across it, half its
/// open width, how deep its lips stand, and how far along it is.
#[derive(Clone, Copy)]
struct At {
    mid: Vec2,
    across: Vec2,
    half: f32,
    lip: f32,
    along: f32,
}

/// The samples of crack `k`: the table's jagged line, jagged again finely.
fn samples(k: usize) -> Vec<At> {
    let line = geology::line(k);
    let m = |v: i32| v as f32 / 100.0;
    let mut pts: Vec<(Vec2, f32)> = Vec::new();
    for w in line.windows(2) {
        let (a, b) = (
            Vec2::new(m(w[0].0), m(w[0].1)),
            Vec2::new(m(w[1].0), m(w[1].1)),
        );
        let n = (a.distance(b) / STEP).ceil().max(1.0) as usize;
        for j in 0..n {
            let t = j as f32 / n as f32;
            let width = m(w[0].2) + (m(w[1].2) - m(w[0].2)) * t;
            pts.push((a.lerp(b, t), width));
        }
    }
    let e = line[line.len() - 1];
    pts.push((Vec2::new(m(e.0), m(e.1)), m(e.2)));
    let mut along = 0.0;
    let salt = k as u32;
    (0..pts.len())
        .map(|i| {
            let (at, width) = pts[i];
            if i > 0 {
                along += pts[i - 1].0.distance(at);
            }
            let way = (pts[(i + 1).min(pts.len() - 1)].0 - pts[i.saturating_sub(1)].0)
                .normalize_or(Vec2::Y);
            let across = Vec2::new(-way.y, way.x);
            let jag = 3.0 * (vnoise(0xc4ac, along / 9.0, 0.5, salt) - 0.5)
                + 2.0 * (hash01(0xc4ac, i as u32, salt) - 0.5);
            // It gapes and closes as it goes.
            let gape = 0.45 + 1.1 * vnoise(0xc4ac, along / 13.0, 7.5, salt);
            At {
                mid: at + across * jag,
                across,
                half: 0.5 * width * gape,
                lip: (0.6 + 2.2 * hash01(0xc4ad, i as u32, salt)) * (width / 7.0).clamp(0.2, 1.3),
                along,
            }
        })
        .collect()
}

/// Is there rock over this point of the plan to crack?
fn rock_over(v: Vec2) -> bool {
    let (tx, tz, tr) = geology::TRUNK;
    !rent::open_to_sky(v.x.round() as i32, v.y.round() as i32)
        && super::fallwall::depth(v.x, v.y) > 1.0
        && v.distance(Vec2::new(tx as f32, tz as f32)) > tr as f32
}

/// The corners of one cross section, from one edge of the stain to the other:
/// where on the plan, how far under the surface, the colour and the gain.
fn section(p: &Palette, a: &At, kind: Kind) -> [(Vec3, ([f32; 3], f32)); 8] {
    use look::cave;
    let w = a.half;
    // The stain is ragged: each side runs out as far as the water did.
    let ragged = |salt: u32| {
        let slow = vnoise(0xc4b1, a.along / 21.0, 0.5, salt);
        (1.2 + 1.8 * w) * (0.25 + 2.2 * slow * slow)
    };
    let (stain_left, stain_right) = (ragged(1), ragged(2));
    let seam = kind == Kind::Seam;
    let patch = vnoise(0xc4ae, a.along / 6.0, w, 1);
    let at = |off: f32, down: f32| {
        let v = a.mid + a.across * off;
        Vec3::new(v.x, super::pitroof::height(v.x, v.y) - down, v.y)
    };
    // The outer edge is the rock's own colour, so that the stain has no rim.
    let rock = |v: Vec3| super::pitroof::shade(p, v, 0).0;
    let beside = |v: Vec3, k: f32| {
        let (own, gain) = rock(v);
        let (to, catch) = if seam {
            let damp = look::tint::mix(
                cave::SEAM_DAMP,
                cave::SEAM_MINERAL,
                smooth((patch - 0.35) * 3.0),
            );
            (damp, 1.0 + (cave::SEAM_CATCH - 1.0) * patch)
        } else {
            (cave::ROOT_EARTH, 1.0)
        };
        (look::tint::mix(own, to, k), gain * catch)
    };
    let lip_colour = if seam { cave::SEAM_LIP } else { cave::ROOT_LIP };
    let catch = if seam { cave::SEAM_CATCH } else { 1.0 };
    let crest = (lip_colour, catch);
    let deep = (cave::CRACK_DEEP, 1.0);
    let wall = (cave::CRACK_WALL, 1.0);
    let base = w + 0.5 + 0.35 * w;
    // One lip stands lower than the other.
    let (left, right) = (a.lip, a.lip * (0.35 + 0.5 * patch));
    // The lips are broken, each its own way.
    let chip = |salt: u32| 0.45 * (w + 1.0) * (vnoise(0xc4b2, a.along / 2.9, 1.5, salt) - 0.5);
    let (el, er) = (w + chip(3), w + chip(4));
    let out0 = at(-(base + stain_left), UNDER * 0.6);
    let out1 = at(base + stain_right, UNDER * 0.6);
    let l = at(-base, UNDER);
    let r = at(base, UNDER);
    [
        (out0, rock(out0)),
        (l, beside(l, 0.85)),
        (at(-el, UNDER + left), crest),
        (at(-0.6 * w, UNDER), wall),
        (at(0.6 * w, UNDER), deep),
        (at(er, UNDER + right), crest),
        (r, beside(r, 0.85)),
        (out1, rock(out1)),
    ]
}

/// One triangle facing down into the pit.
fn tri(kit: &mut Kit, origin: Vec3, v: [(Vec3, ([f32; 3], f32)); 3]) {
    let at = v.map(|(q, _)| Vec3::new(q.x, super::pitroof::FLAT + q.y, q.z) - origin);
    let lit = Vec3::new(0.0, 0.5, 0.0);
    kit.glow_tri(at, Vec3::NEG_Y, lit, v.map(|(_, c)| c));
}

/// A strip between two cross sections.
fn strip<const N: usize>(
    kit: &mut Kit,
    origin: Vec3,
    a: &[(Vec3, ([f32; 3], f32)); N],
    b: &[(Vec3, ([f32; 3], f32)); N],
) {
    for i in 0..N - 1 {
        tri(kit, origin, [a[i], a[i + 1], b[i + 1]]);
        tri(kit, origin, [a[i], b[i + 1], b[i]]);
    }
}

/// **A short side crack** off `a`: the rock split as the big one opened, wide
/// at its mouth, forking to nothing, with a pale edge on one side.
fn craze(kit: &mut Kit, p: &Palette, origin: Vec3, a: &At, seed: u32) {
    let h = |n: u32| hash01(0xc4af, seed, n);
    let side = if h(0) < 0.5 { -1.0 } else { 1.0 };
    let way = Vec2::new(a.across.y, -a.across.x);
    let mut dir = (a.across * side + way * (h(1) - 0.5) * 2.4).normalize_or(Vec2::X);
    let mut at = a.mid + a.across * side * a.half * 0.8;
    let long = 7.0 + 12.0 * h(2);
    let mut half = 0.35 * a.half + 0.6 * h(3);
    const PARTS: usize = 5;
    let cross = |at: Vec2, dir: Vec2, half: f32| {
        let n = Vec2::new(-dir.y, dir.x);
        let point = |off: f32, down: f32| {
            let v = at + n * off;
            Vec3::new(v.x, super::pitroof::height(v.x, v.y) - down, v.y)
        };
        let edge = point(-half - 1.2, UNDER * 0.5);
        let far = point(half + 0.8, UNDER * 0.5);
        let own = |v: Vec3| super::pitroof::shade(p, v, 0).0;
        [
            (edge, own(edge)),
            (
                point(-half, UNDER + 0.5 * half),
                (look::cave::SEAM_MINERAL, 1.0),
            ),
            (point(0.0, UNDER * 0.8), (look::cave::CRACK_DEEP, 1.0)),
            (point(half, UNDER * 0.8), (look::cave::CRACK_WALL, 1.0)),
            (far, own(far)),
        ]
    };
    let mut last = cross(at, dir, half);
    for n in 0..PARTS {
        dir = Vec2::from_angle((h(10 + n as u32) - 0.5) * 1.5).rotate(dir);
        at += dir * long / PARTS as f32;
        half *= 0.6;
        if !rock_over(at) {
            return;
        }
        let next = cross(at, dir, half);
        strip(kit, origin, &last, &next);
        last = next;
    }
}

/// **All the cracks**, into a mesh whose own origin stands at `origin` on the
/// map.
pub(super) fn cracks(kit: &mut Kit, p: &Palette, origin: Vec3) {
    let hair_colour = look::growth::root(p.soil());
    for (k, c) in CRACKS.iter().enumerate() {
        let at = samples(k);
        for (i, w) in at.windows(2).enumerate() {
            let (a, b) = (&w[0], &w[1]);
            if !rock_over(a.mid) || !rock_over(b.mid) || a.half + b.half < 0.3 {
                continue;
            }
            let (sa, sb) = (section(p, a, c.kind), section(p, b, c.kind));
            strip(kit, origin, &sa, &sb);
            let seed = (k * 4096 + i) as u32;
            let h = |n: u32| hash01(0xc4b0, seed, n);
            if h(0) < 0.09 && a.half > 0.8 {
                craze(kit, p, origin, a, seed);
            }
            // Root hair off the lips of a crack a root is in.
            if c.kind == Kind::Rooted {
                for n in 0..3u32 {
                    if h(1 + n) < 0.45 {
                        let v = a.mid.lerp(b.mid, h(4 + n))
                            + a.across * a.half * (2.4 * h(7 + n) - 1.2);
                        let y = super::pitroof::FLAT + super::pitroof::height(v.x, v.y);
                        let long = 1.5 + 5.0 * h(10 + n) * h(10 + n);
                        super::hair(
                            kit,
                            Vec3::new(v.x, y, v.y) - origin,
                            long,
                            0.09 + 0.08 * h(13 + n),
                            look::growth::rootlet(hair_colour, h(16 + n)),
                            seed ^ n,
                        );
                    }
                }
            }
        }
    }
}
