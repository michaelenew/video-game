//! **A plain stopgap for the near trunk** until the drawing lead's bark,
//! roots and head are drawn from `sim::underfall::root` (`docs/world/trunk25`):
//! the whole tree as smooth lofted faces in one tone, hung from the shaft's
//! box. To be thrown away whole, with its one call in `arenas::solid_mesh`.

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

/// The whole tree, in the world's frame shifted by `offset`.
fn tree(offset: Vec3, bark: [f32; 3], brush: &Brush) -> Loft {
    let mut out = Loft::default();
    let axis = Vec3::new(m(root::AXIS.0), 0.0, m(root::AXIS.1)) - offset;
    // Turning from +x toward +z is clockwise from above, so a ring is taken
    // the other way round for its faces to look out.
    let ring = |y: i32, f: &dyn Fn(u16, Vec3) -> Vec3| -> Vec<Vec3> {
        (0..128u32)
            .map(|i| {
                let turn = ((65536 - i * 512) % 65536) as u16;
                let a = turn as f32 / 65536.0 * std::f32::consts::TAU;
                f(turn, Vec3::new(a.cos(), 0.0, a.sin())) + Vec3::Y * (m(y) - offset.y)
            })
            .collect()
    };
    let shaft = |y: i32| ring(y, &|turn, d| axis + d * m(root::shaft_radius(y, turn)));
    let mut y = root::FOOT;
    while y < root::ROOF {
        let next = (y + 400).min(root::ROOF);
        out.band(&shaft(y), &shaft(next), true, bark, brush);
        y = next;
    }
    for b in root::BOUGHS.iter() {
        let at = |y: i32| {
            let (x, z, r) = root::bough_at(b, y).unwrap_or((0, 0, 0));
            ring(y, &|_, d| axis + Vec3::new(m(x), 0.0, m(z)) + d * m(r))
        };
        let (mut y, top) = (b.rows[0].0, b.rows[b.rows.len() - 1].0);
        while y < top {
            let next = (y + 300).min(top);
            out.band(&at(y), &at(next), true, bark, brush);
            y = next;
        }
    }
    for r in root::ROOTS.iter() {
        let len = root::root_length(r);
        // One side's foot and crest, then the other's.
        let section = |s: i32| -> [Vec3; 4] {
            let n = root::root_at(r, s);
            let (a, b) = (root::root_at(r, s - 200), root::root_at(r, s + 200));
            let along = Vec3::new(m(b.x - a.x), 0.0, m(b.z - a.z)).normalize_or_zero();
            let side = Vec3::new(-along.z, 0.0, along.x);
            let p = Vec3::new(m(n.x), 0.0, m(n.z)) - offset;
            let at = |w: i32, y: i32| p + side * m(w) + Vec3::Y * m(y);
            [
                at(-n.foot, root::BED),
                at(-n.half, n.crest),
                at(n.half, n.crest),
                at(n.foot, root::BED),
            ]
        };
        let mut s = 0;
        while s < len {
            let next = (s + 150).min(len);
            out.band(&section(s), &section(next), false, bark, brush);
            s = next;
        }
        let e = section(len);
        out.face([e[0], e[1], e[2], e[3]], bark, brush);
    }
    // The way: the limbs leaning in underneath, the rests and the collars.
    let limb = look::tint::mix(bark, [0.86, 0.80, 0.66], 0.35);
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

/// What a solid of the near trunk is drawn as: the whole tree for its shaft,
/// nothing for the rest of it, and `None` for any other solid.
pub fn draw(solid: &Solid, offset: Vec3, bark: [f32; 3], brush: &Brush) -> Option<Option<Mesh>> {
    static PARTS: std::sync::OnceLock<Vec<Solid>> = std::sync::OnceLock::new();
    let shaft = matches!(solid.shape, Shape::Round { .. })
        && solid.middle() == (sim::arena::cm(root::AXIS.0), sim::arena::cm(root::AXIS.1))
        && solid.max.y.sub(solid.min.y) == sim::arena::cm(root::ROOF - root::FOOT);
    if shaft {
        let f = |v: sim::Fx| v.to_f32_for_render();
        let middle = (Vec3::new(f(solid.min.x), f(solid.min.y), f(solid.min.z))
            + Vec3::new(f(solid.max.x), f(solid.max.y), f(solid.max.z)))
            * 0.5
            - offset;
        return Some(Some(tree(offset, bark, brush).mesh(middle)));
    }
    PARTS
        .get_or_init(root::solids)
        .contains(solid)
        .then_some(None)
}
