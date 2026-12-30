//! The meadow grows continuously across a buried fault. Group its facets
//! into shelves, then clip against the actual opening. The same facet owns
//! its turf, roots and cut face all the way down.
use super::*;
use std::collections::BTreeMap;

type Key = [i32; 2];
fn key(p: Vec2) -> Key {
    (p * 1000.).round().as_ivec2().to_array()
}

#[derive(Default)]
struct Shelf {
    faces: Vec<[Vec2; 3]>,
    lip: BTreeMap<(Key, Key), [Vec2; 2]>,
    area: f32,
    moment: Vec2,
}

impl Shelf {
    fn add(&mut self, poly: &[Vec2]) {
        for i in 2..poly.len() {
            let (a, b, c) = (poly[0], poly[i - 1], poly[i]);
            let area = (b - a).perp_dot(c - a).abs() * 0.5;
            if area < 1e-6 {
                continue;
            }
            self.area += area;
            self.moment += (a + b + c) * (area / 3.);
            self.faces.push([a, b, c]);
            // Cancel shared edges, including cuts along rows of permanent rock.
            for [p, q] in [[a, b], [b, c], [c, a]] {
                let (u, v) = (key(p), key(q));
                if u != v && self.lip.remove(&(v, u)).is_none() {
                    self.lip.insert((u, v), [p, q]);
                }
            }
        }
    }

    fn finish(self, seed: u32) -> (Shard, Tris) {
        let centre = flat(self.moment / self.area);
        let mut tris = Tris::default();
        let mut seams = Vec::new();
        let h = |i| hash01(seed, i, 513);
        let depth = (1.1 + self.area.sqrt() * 0.48).min(9.) * (0.65 + 0.72 * h(4));
        // The lower layers shear away from the lip. Shared vertices use
        // the same depth and taper on the bottom as on the broken face.
        let bottom = |p: Vec3| {
            let [x, z] = key(p.xz());
            let grain = hash01(x as u32, z as u32, 141);
            p.lerp(centre, 0.24 + 0.22 * h(1)) - UP * depth * (0.75 + 0.42 * grain)
        };
        for tri in self.faces {
            let [a, b, c] = tri.map(flat);
            let m = (a + b + c) / 3.;
            let lie = crate::bowl_ground::lie(sim::atlas::underfall(), m.x, m.z);
            let kind = crate::bowl_ground::kind(m.x, m.z, 0., lie);
            let (_, mine) = crate::bowl_ground::patch(m.x, m.z);
            let rgb = look::bowl::ground(kind, mine, hash01(seed, m.x.to_bits(), m.z.to_bits()));
            let rgb = look::bowl::soaked(rgb, crate::river::soak(m.xz()));
            tris.tri([a, b, c], [rgb; 3]);
            grow(
                &mut tris,
                m,
                kind,
                mine,
                (b - a).cross(c - a).length() * 0.5,
            );
            tris.tri([bottom(c), bottom(b), bottom(a)], [CUT[4]; 3]);
        }
        for (i, [u, v]) in self.lip.into_values().enumerate() {
            let (a, b) = (flat(u), flat(v));
            if a.distance_squared(b) < 1e-6 {
                continue;
            }
            let [c, d] = [a, b].map(bottom);
            let soil = |p: Vec3| {
                let [x, z] = key(p.xz());
                p - UP * (0.36 + 0.4 * hash01(x as u32, z as u32, 368)).min(depth * 0.32)
            };
            let [e, f] = [a, b].map(soil);
            let [g, j] = [e.lerp(c, 0.28), f.lerp(d, 0.28)];
            let k = 0.76 + 0.45 * h(i as u32 + 15);
            face(&mut tris, a, b, f, e, shaded(CUT[0], k));
            face(&mut tris, e, f, j, g, shaded(CUT[1], k));
            face(&mut tris, g, j, d, c, shaded(CUT[3], k));
            let mid = a.midpoint(b);
            let out = (b - a).cross(UP).normalize_or_zero();
            if a.distance(b) > 0.45 {
                seams.push([a, b]);
                // Root fibres emerge under the sod and clear the
                // sloping clay face as a broken lip turns in profile.
                if h(i as u32 + 71) > 0.72 {
                    let start = mid - UP * 0.29;
                    let knuckle = start + out * 0.37 - UP * (0.52 * k);
                    let tip = knuckle - UP * k + out * (0.7 - k) + (b - a) * 0.23;
                    let width = (b - a).normalize() * 0.125;
                    face(
                        &mut tris,
                        start - width,
                        start + width,
                        knuckle + width * 0.4,
                        knuckle - width * 0.4,
                        shaded(ROOT, 0.75),
                    );
                    tris.tri(
                        [knuckle - width * 0.4, knuckle + width * 0.4, tip],
                        [ROOT; 3],
                    );
                }
            }
        }
        for p in &mut tris.at {
            *p = (Vec3::from(*p) - centre).to_array();
        }
        (
            Shard {
                centre,
                seed,
                seams,
            },
            tris,
        )
    }
}

// More closely jointed over the creature's tunnel. Wider, long shelves
// survive further up the bank, interspersed with occasional loose splinters.
fn joints() -> Vec<Vec2> {
    let mut sites = Vec::new();
    let (x, z) = bowl::BODY[0];
    let mouth = Vec2::new(x as f32, z as f32) * 0.01;
    for i in 0..200 {
        let h = |k| hash01(i, k, 433);
        let p = Vec2::new(
            X[0] + (X[1] - X[0]) * h(1),
            Z[0][0] + (Z[0][1] - Z[0][0]) * h(2),
        );
        sites.push(p);
        if p.distance(mouth) < 30. || h(3) < 0.14 {
            for j in 0..3 {
                sites.push(p + Vec2::from_angle(h(4 + j) * 6.) * (2. + 4. * h(7 + j)));
            }
        }
    }
    sites
}

pub(super) fn shards() -> Vec<(Shard, Tris)> {
    let mut parts: BTreeMap<u32, Shelf> = BTreeMap::new();
    // A staggered lattice lets fissures take steps and branch between
    // facets. Clip each triangle to the exact spans, including the bites
    // taken out of the ragged rim by permanent ledges.
    const STEP: f32 = 2.;
    let vertex = |x: i32, z: i32| {
        let h = |k| hash01(x as u32, z as u32, k) - 0.5;
        Vec2::new(
            x as f32 + 0.42 * (z & 1) as f32 + 0.33 * h(1),
            z as f32 + 0.38 * h(2),
        ) * STEP
    };
    for &[lo, hi, near, far] in &Open::get().rects {
        if near < Z[0][0] || far > Z[0][1] {
            continue;
        }
        for x in (lo / STEP).floor() as i32 - 1..=(hi / STEP).ceil() as i32 {
            for z in (near / STEP).floor() as i32 - 1..=(far / STEP).ceil() as i32 {
                let (a, b, c, d) = (
                    vertex(x, z),
                    vertex(x, z + 1),
                    vertex(x + 1, z + 1),
                    vertex(x + 1, z),
                );
                let pairs = if z & 1 == 0 {
                    [[a, b, d], [d, b, c]]
                } else {
                    [[a, b, c], [c, d, a]]
                };
                for tri in pairs {
                    let p = half(&half(&tri, |p| p.y - near), |p| far - p.y);
                    if p.len() < 3 {
                        continue;
                    }
                    let p = half(&half(&p, |p| p.x - lo), |p| hi - p.x);
                    if p.len() < 3 {
                        continue;
                    }
                    let mid = (tri[0] + tri[1] + tri[2]) / 3.;
                    let i = owner(mid);
                    parts.entry(i).or_default().add(&p);
                }
            }
        }
    }
    parts
        .into_iter()
        .filter(|(_, s)| s.area > 0.0001)
        .map(|(i, s)| s.finish(i))
        .collect()
}

pub(super) fn owner(mid: Vec2) -> u32 {
    static SITES: std::sync::OnceLock<Vec<Vec2>> = std::sync::OnceLock::new();
    let sites = SITES.get_or_init(joints);
    let cost = |s: Vec2| {
        let d = s - mid;
        d.length_squared() + (d.x + d.y).powi(2)
    };
    let i = (0..sites.len())
        .min_by(|&i, &j| cost(sites[i]).total_cmp(&cost(sites[j])))
        .unwrap();
    i as u32
}

// Use the meadow's blade colours and the same patches of long grass as
// the streamed outskirts. A tuft belongs to its facet even in free fall.
fn grow(tris: &mut Tris, m: Vec3, kind: look::bowl::Kind, mine: f32, area: f32) {
    use look::bowl::Kind::*;
    if !matches!(kind, Meadow | Straw | Clover | Lush) {
        return;
    }
    let h = |k| hash01(m.x.to_bits(), m.z.to_bits(), k);
    let thick = patches(m.x, m.z, 4.5, 167);
    if h(1) > area * (0.18 + 0.52 * thick) {
        return;
    }
    let [root, tip, _] = look::bowl::blade(kind, mine, 0);
    let tall = patches(m.x, m.z, 9., 177) > 0.67;
    let height = if tall { 0.74 } else { 0.32 + 0.22 * thick };
    for i in 0..6 {
        let angle = std::f32::consts::TAU * h(2 + i);
        let d = Vec3::new(angle.cos(), 0., angle.sin());
        let foot = m + d * 0.11 - UP * 0.017;
        let w = UP.cross(d) * 0.044;
        let end = foot + (d * 0.48 + UP) * (height * (0.55 + 0.68 * h(9 + i)));
        tris.tri([foot - w, foot + w, end], [root, root, tip]);
    }
}
