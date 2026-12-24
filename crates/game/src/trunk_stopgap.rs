//! **A plain stopgap for the way up the near trunk** (its limbs, burl and
//! shelves, `sim::underfall::root`), which are still being reshaped: smooth
//! lofted faces in one tone. The shaft, roots and boughs are
//! `forms::bark`'s. To be thrown away whole when the way is drawn.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use sim::arena::{Shape, Solid};
use sim::underfall::root;

use crate::shapes::Brush;

#[derive(Default)]
struct Loft {
    at: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
    index: Vec<u32>,
}

impl Loft {
    /// A flat four-cornered face, wound `a b c d` counter-clockwise from out.
    fn face(&mut self, q: [Vec3; 4], base: [f32; 3], brush: &Brush) {
        let n = (q[2] - q[0]).cross(q[3] - q[1]).normalize_or_zero();
        let first = self.at.len() as u32;
        for v in q {
            self.at.push(v.to_array());
            self.normal.push(n.to_array());
            self.colour.push(brush.at(base, 10.0, n.y, v.y));
        }
        self.index
            .extend([0, 1, 2, 0, 2, 3].map(|k| first + k as u32));
    }

    /// Faces between one line of points and the next.
    fn band(&mut self, a: &[Vec3], b: &[Vec3], closed: bool, base: [f32; 3], brush: &Brush) {
        let n = a.len();
        for i in 0..if closed { n } else { n - 1 } {
            let j = (i + 1) % n;
            self.face([a[i], a[j], b[j], b[i]], base, brush);
        }
    }

    fn mesh(mut self, middle: Vec3) -> Mesh {
        for v in &mut self.at {
            *v = (Vec3::from_array(*v) - middle).to_array();
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.at);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colour);
        mesh.insert_indices(Indices::U32(self.index));
        mesh
    }
}

fn m(v: i32) -> f32 {
    v as f32 / 100.0
}

/// The way's limbs, rests and collars, in the world's frame shifted by
/// `offset`.
fn way(offset: Vec3, bark: [f32; 3], brush: &Brush) -> Loft {
    let mut out = Loft::default();
    // The way: the limbs leaning in underneath, the rests and the collars.
    let limb = bark;
    for l in root::LIMBS.iter() {
        let len = root::limb_length(l);
        let section = |s: i32| -> [Vec3; 4] {
            let n = root::limb_at(l, s);
            let (a, b) = (root::limb_at(l, s - 200), root::limb_at(l, s + 200));
            let along = Vec3::new(m(b.x - a.x), 0.0, m(b.z - a.z)).normalize_or_zero();
            let side = Vec3::new(-along.z, 0.0, along.x);
            let p = Vec3::new(m(n.x), 0.0, m(n.z)) - offset;
            let at = |w: i32, y: i32| p + side * m(w) + Vec3::Y * (m(y) - offset.y);
            let low = n.top - root::limb_deep(n.half);
            [
                at(-n.half * 2 / 3, low),
                at(-n.half, n.top),
                at(n.half, n.top),
                at(n.half * 2 / 3, low),
            ]
        };
        let mut s = 0;
        while s < len {
            let next = (s + 150).min(len);
            out.band(&section(s), &section(next), true, limb, brush);
            s = next;
        }
        for e in [section(0), section(len)] {
            out.face([e[0], e[1], e[2], e[3]], limb, brush);
            out.face([e[3], e[2], e[1], e[0]], limb, brush);
        }
    }
    let rounds = root::RESTS
        .iter()
        .map(root::rest_solid)
        .chain(root::LIMBS.iter().map(root::collar));
    for s in rounds {
        let Shape::Round { bottom, top, .. } = s.shape else {
            continue;
        };
        let f = |v: sim::Fx| v.to_f32_for_render();
        let (x, z) = s.middle();
        let c = Vec3::new(f(x), 0.0, f(z)) - offset;
        let ring = |r: f32, y: f32| -> Vec<Vec3> {
            (0..24)
                .map(|i| {
                    let a = -(i as f32) / 24.0 * std::f32::consts::TAU;
                    c + Vec3::new(a.cos(), 0.0, a.sin()) * r + Vec3::Y * (y - offset.y)
                })
                .collect()
        };
        let (low, high) = (ring(f(bottom), f(s.min.y)), ring(f(top), f(s.max.y)));
        out.band(&low, &high, true, limb, brush);
        out.band(&high, &ring(0.0, f(s.max.y)), true, limb, brush);
        out.band(&ring(0.0, f(s.min.y)), &low, true, limb, brush);
    }
    out
}

/// What a solid of the way is drawn as: all of it for the first limb's
/// collar, nothing for the rest, and `None` for any other solid.
pub fn draw(
    solid: &Solid,
    offset: Vec3,
    bark: [f32; 3],
    lent: look::palette::Bounce,
    brush: &Brush,
) -> Option<Option<Mesh>> {
    static PARTS: std::sync::OnceLock<Vec<Solid>> = std::sync::OnceLock::new();
    let parts = PARTS.get_or_init(root::way_solids);
    if !parts.contains(solid) {
        return None;
    }
    if *solid != root::collar(&root::LIMBS[0]) {
        return Some(None);
    }
    let f = |v: sim::Fx| v.to_f32_for_render();
    let middle = (Vec3::new(f(solid.min.x), f(solid.min.y), f(solid.min.z))
        + Vec3::new(f(solid.max.x), f(solid.max.y), f(solid.max.z)))
        * 0.5
        - offset;
    let mut way = way(offset, bark, brush);
    // Lit as the trunk's own shaded side is, or it glows in the fog.
    for c in &mut way.colour {
        let t = lent.tint;
        let gain = (lent.gain * 0.5).max(1.0);
        *c = [c[0] * t[0], c[1] * t[1], c[2] * t[2], gain];
    }
    Some(Some(way.mesh(middle)))
}
