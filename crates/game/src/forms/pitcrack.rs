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
/// open width, half the width of a rock left standing in the middle of it,
/// how deep its lips stand, and how far along it is.
#[derive(Clone, Copy)]
struct At {
    mid: Vec2,
    across: Vec2,
    half: f32,
    isle: f32,
    lip: f32,
    along: f32,
}

/// Half the width below which a crack is shut: a dark hair and nothing else.
const SHUT: f32 = 0.45;

/// The samples of crack `k`: the table's jagged line, pinching shut, opening
/// round a rock left in it, and stepping aside as it goes.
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
            // It goes a way and steps sideways.
            const LEG: f32 = 47.0;
            let leg = (along / LEG).floor();
            let side = |leg: f32| 7.0 * (hash01(0xc4b3, leg as u32, salt) - 0.5);
            let turn = smooth((along - leg * LEG) / 5.0);
            let step = side(leg - 1.0) + (side(leg) - side(leg - 1.0)) * turn;
            let jag = step + 2.2 * (hash01(0xc4ac, i as u32, salt) - 0.5);
            // Where the great crystals are it stands open.
            let great = geology::GREAT
                .iter()
                .map(|g| at.distance(Vec2::new(g.at.0 as f32, g.at.1 as f32)))
                .fold(f32::MAX, f32::min);
            let held = 1.0 - smooth((great - 14.0) / 22.0);
            let shut = smooth((vnoise(0xc4ac, along / 34.0, 7.5, salt) - 0.34) / 0.22);
            let swell = 0.35 + 1.3 * vnoise(0xc4ac, along / 13.0, 2.5, salt);
            let gape = (shut * swell).max(held * 1.1);
            let mut half = (0.5 * width * gape).max(SHUT * (width / 3.0).min(1.0));
            // Sometimes it splits round a block that stayed.
            let split = smooth((vnoise(0xc4ac, along / 23.0, 11.5, salt) - 0.66) / 0.14);
            let isle = if half > 2.0 {
                half * 0.62 * split * (1.0 - held)
            } else {
                0.0
            };
            half += 0.7 * isle;
            At {
                mid: at + across * jag,
                across,
                half,
                isle,
                lip: (0.5 + 2.4 * hash01(0xc4ad, i as u32, salt)) * (half / 3.5).clamp(0.0, 1.3),
                along,
            }
        })
        .collect()
}

/// Every crack's samples, made once, as the roof is.
fn all() -> &'static [Vec<At>] {
    static ALL: std::sync::OnceLock<Vec<Vec<At>>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| (0..CRACKS.len()).map(samples).collect())
}

/// **How wide the crack at a point gapes**, half its width, metres: nothing
/// where no crack is near.
pub(super) fn open_at(v: Vec2) -> f32 {
    all()
        .iter()
        .flatten()
        .map(|a| (a.mid.distance(v), a.half))
        .filter(|(d, _)| *d < 6.0)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(0.0, |(_, half)| half)
}

/// Is there rock over this point of the plan to crack?
fn rock_over(v: Vec2) -> bool {
    let (tx, tz, tr) = geology::TRUNK;
    !rent::open_to_sky(v.x.round() as i32, v.y.round() as i32)
        && super::fallwall::depth(v.x, v.y) > 1.0
        && v.distance(Vec2::new(tx as f32, tz as f32)) > tr as f32
}

/// The corners of one cross section, from one side of the crack to the
/// other: where on the plan, how far under the surface, the colour and the
/// gain.
fn section(p: &Palette, a: &At, kind: Kind) -> [(Vec3, ([f32; 3], f32)); 12] {
    use look::cave;
    let w = a.half;
    let seam = kind == Kind::Seam;
    let at = |off: f32, down: f32| {
        let v = a.mid + a.across * off;
        Vec3::new(v.x, super::pitroof::height(v.x, v.y) - down, v.y)
    };
    // The rock's own colour, so that nothing has a rim where it meets it.
    let rock = |v: Vec3| {
        let plate = super::pitroof::plate_at(v.x, v.z);
        super::pitroof::shade(p, v, 0, plate).0
    };
    // **A lip is pale only here and there**, each side its own way, and not
    // at all where the crack is shut.
    let pale = |salt: u32, v: Vec3| {
        let k = smooth((vnoise(0xc4b4, a.along / 13.0, 0.5, salt) - 0.4) / 0.25)
            * smooth((w - 0.8) / 1.5);
        let (own, gain) = rock(v);
        let (to, catch) = if seam {
            (cave::SEAM_LIP, cave::SEAM_CATCH)
        } else {
            (cave::ROOT_LIP, 1.0)
        };
        let k = 0.12 + 0.88 * k;
        (look::tint::mix(own, to, k), gain + (catch - gain) * k)
    };
    let deep = (cave::CRACK_DEEP, 1.0);
    let wall = (cave::CRACK_WALL, 1.0);
    // The lips are broken, each its own way.
    let chip = |salt: u32| 0.5 * w * (vnoise(0xc4b2, a.along / 2.9, 1.5, salt) - 0.5);
    let (el, er) = (w + chip(3), w + chip(4));
    let open = smooth((w - SHUT) / 1.0);
    let base = 0.4 + 1.25 * w;
    let out0 = at(-base - 0.8, UNDER * 0.5);
    let out1 = at(base + 0.8, UNDER * 0.5);
    let cl = at(-el, UNDER + a.lip);
    let cr = at(er, UNDER + a.lip * 0.55);
    let isle = a.isle;
    let il = at(-isle, UNDER + 0.35 * isle.min(2.0));
    let ir = at(isle, UNDER + 0.2 * isle.min(2.0));
    let on_isle = |v: Vec3| if isle > 0.05 { rock(v) } else { deep };
    let mid = isle + (w - isle) * 0.3;
    let mut all = [
        (out0, rock(out0)),
        (at(-base, UNDER), pale(5, at(-base, UNDER))),
        (cl, if open > 0.0 { pale(6, cl) } else { wall }),
        (at(-0.72 * w, UNDER), wall),
        (at(-mid.min(0.72 * w), UNDER), deep),
        (il, on_isle(il)),
        (ir, on_isle(ir)),
        (at(mid.min(0.72 * w), UNDER), deep),
        (at(0.72 * w, UNDER), deep),
        (cr, if open > 0.0 { pale(7, cr) } else { wall }),
        (at(base, UNDER), rock(at(base, UNDER))),
        (out1, rock(out1)),
    ];
    // Unsplit, its floor is one straight line from wall to wall: the points
    // along it are drawn on its ends, and their triangles are nothing.
    if isle <= 0.05 {
        for n in [5, 6, 7] {
            all[n] = all[8];
        }
    }
    all
}

/// **What came down with the water**, or the earth with a root: a patch
/// beside the crack of its own size and shape, some with a long drip off it.
fn patch(kit: &mut Kit, p: &Palette, origin: Vec3, a: &At, kind: Kind, seed: u32) {
    use look::cave;
    let h = |n: u32| hash01(0xc4b5, seed, n);
    let side = if h(0) < 0.5 { -1.0 } else { 1.0 };
    let out = a.across * side;
    let way = Vec2::new(a.across.y, -a.across.x);
    let (long, wide) = (1.5 + 7.0 * h(1) * h(1), 1.0 + 3.5 * h(2) * h(2));
    let centre = a.mid + out * (a.half + wide * 0.7) + way * (h(3) - 0.5) * 3.0;
    let depth = 0.16 + 0.12 * h(4);
    let drip = if h(5) < 0.3 { 4.0 + 12.0 * h(6) } else { 0.0 };
    let corner = |v: Vec2, k: f32| {
        let q = Vec3::new(v.x, super::pitroof::height(v.x, v.y) - depth, v.y);
        let plate = super::pitroof::plate_at(v.x, v.y);
        let (own, gain) = super::pitroof::shade(p, q, 0, plate).0;
        let (to, catch) = if kind == Kind::Seam {
            let to = look::tint::mix(cave::SEAM_DAMP, cave::SEAM_MINERAL, h(7));
            (to, 1.0 + (cave::SEAM_CATCH - 1.0) * h(7))
        } else {
            (cave::ROOT_EARTH, 1.0)
        };
        (q, (look::tint::mix(own, to, k), gain + (catch - gain) * k))
    };
    const ROUND: usize = 9;
    let rim: [(Vec3, ([f32; 3], f32)); ROUND] = std::array::from_fn(|n| {
        let t = std::f32::consts::TAU * n as f32 / ROUND as f32;
        let r = 0.55 + 0.9 * h(10 + n as u32);
        let mut v = centre + way * t.cos() * long * r + out * t.sin() * wide * r;
        // One corner draws out into the drip.
        if n == 2 {
            v = centre + out * (wide + drip) + way * (h(8) - 0.5) * drip * 0.6;
        }
        corner(v, 0.34)
    });
    let heart = corner(centre, 0.85);
    for n in 0..ROUND {
        tri(kit, origin, [heart, rim[n], rim[(n + 1) % ROUND]]);
    }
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
        let own = |v: Vec3| super::pitroof::shade(p, v, 0, super::pitroof::plate_at(v.x, v.z)).0;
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
        let at = &all()[k];
        for (i, w) in at.windows(2).enumerate() {
            let (a, b) = (&w[0], &w[1]);
            if !rock_over(a.mid) || !rock_over(b.mid) || a.half + b.half < 0.3 {
                continue;
            }
            let (sa, sb) = (section(p, a, c.kind), section(p, b, c.kind));
            strip(kit, origin, &sa, &sb);
            let seed = (k * 4096 + i) as u32;
            let h = |n: u32| hash01(0xc4b0, seed, n);
            // The water left its mineral in places, with long stretches of
            // none.
            let wet = vnoise(0xc4b6, a.along / 41.0, 0.5, k as u32) > 0.56;
            if wet && i % 2 == 0 && a.half > 1.0 && h(20) < 0.75 {
                patch(kit, p, origin, a, c.kind, seed);
            }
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

/// **The broken lips of the folds** (`geology::FOLDS`): along each one's
/// lowest line a slab of the bed stands out below the roof, on the side of
/// its steep face a ragged wall in shadow, and behind it its own underside,
/// lit, with its beds across it: an overhang, at a hard edge.
pub(super) fn lips(kit: &mut Kit, p: &Palette, origin: Vec3) {
    use look::cave;
    const EVERY: f32 = 5.0;
    for (k, f) in geology::FOLDS.iter().enumerate() {
        // The way to the steep side of a segment going `d`.
        let steep = |d: Vec2| {
            if f.left < f.right {
                Vec2::new(d.y, -d.x)
            } else {
                Vec2::new(-d.y, d.x)
            }
        };
        let mut pts: Vec<(Vec2, f32, Vec2)> = Vec::new();
        for w in f.points.windows(2) {
            let a = Vec2::new(w[0].0 as f32, w[0].1 as f32);
            let b = Vec2::new(w[1].0 as f32, w[1].1 as f32);
            let n = (a.distance(b) / EVERY).ceil().max(1.0) as usize;
            let out = steep((b - a).normalize_or(Vec2::Y));
            for j in 0..n {
                let t = j as f32 / n as f32;
                let hang = (w[0].2 as f32 + (w[1].2 - w[0].2) as f32 * t) / 100.0;
                pts.push((a.lerp(b, t), hang, out));
            }
        }
        let salt = k as u32;
        // The cross section at a sample: from the wall's root out to the lip
        // and back under to the roof. `None` where the bed has not broken.
        let section = |i: usize| -> [Vec3; 8] {
            let (at, hang, _) = pts[i];
            let out = (pts[i.saturating_sub(1)].2 + pts[i].2 + pts[(i + 1).min(pts.len() - 1)].2)
                .normalize_or(pts[i].2);
            let h = |n: u32| hash01(0xf01d ^ salt, i as u32, n);
            let along = i as f32 * EVERY;
            let grown = smooth((hang - 2.0) / 6.0)
                * smooth((vnoise(0xf01e, along / 26.0, 0.5, salt) - 0.22) / 0.25);
            // Blocks of it: the edge steps in and out and up and down.
            let block = |n: u32, long: f32| hash01(0xf01f ^ salt, (along / long) as u32, n);
            let drop = grown * (2.0 + 3.5 * block(1, 17.0) + 2.0 * h(2));
            let lip = at + out * (2.0 + 5.0 * block(3, 11.0) + 1.5 * h(4));
            let back = (9.0 + 13.0 * block(5, 23.0)) * grown;
            let low = super::pitroof::height(at.x, at.y);
            let on =
                |v: Vec2, below: f32| Vec3::new(v.x, super::pitroof::height(v.x, v.y) - below, v.y);
            let edge = Vec3::new(lip.x, low - drop, lip.y);
            let root = on(lip + out * 1.0, 0.25 * grown);
            let under = |t: f32| {
                let v = lip - out * back * t;
                let y = super::pitroof::height(v.x, v.y) - 0.4;
                Vec3::new(v.x, edge.y + (y - edge.y) * t * t, v.y)
            };
            [
                root,
                root.lerp(edge, 0.4),
                root.lerp(edge, 0.7),
                edge,
                under(0.28),
                under(0.52),
                under(0.76),
                under(1.0),
            ]
        };
        let mut last = section(0);
        for i in 1..pts.len() {
            let next = section(i);
            let v = Vec2::new(next[3].x, next[3].z);
            // Shut where nothing has broken off.
            if rock_over(v) && (last[0].y - last[3].y).max(next[0].y - next[3].y) > 0.8 {
                for j in 0..7 {
                    let colour = |q: Vec3| {
                        if j < 3 {
                            (cave::LIP_WALL[j], 1.0)
                        } else if j < 6 {
                            (cave::LIP_UNDER[j - 3], cave::LIP_CATCH)
                        } else {
                            let plate = super::pitroof::plate_at(q.x, q.z);
                            super::pitroof::shade(p, q, 0, plate).0
                        }
                    };
                    let c = |q: Vec3| (q, colour(q));
                    tri(kit, origin, [c(last[j]), c(last[j + 1]), c(next[j + 1])]);
                    tri(kit, origin, [c(last[j]), c(next[j + 1]), c(next[j])]);
                }
            }
            last = next;
        }
    }
}
