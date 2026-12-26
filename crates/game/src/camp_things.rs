//! **What stands in the hunters' camp and its yard, drawn as what it is**, from
//! the camp's and the yard's own tables (`sim::harrow::camp`,
//! `sim::arena::yard`): each mesh is built inside the box or boxes a body
//! meets there, about that box's middle. `look::camp` has the colours.

use bevy::prelude::*;
use sim::arena::{ArenaId, Solid};
use sim::harrow::{Kind, camp};

use crate::forms::Kit;
use crate::shapes::hash01;
use look::camp as col;

/// What a box of the camp is drawn as: `None` for one that is not one of these
/// (it is drawn as any box is), `Some(None)` for one that another box's mesh
/// draws, and else the mesh, about the box's middle.
pub fn mesh(arena: ArenaId, s: &Solid, p: &look::Palette) -> Option<Option<Mesh>> {
    if arena != ArenaId::YARD {
        return None;
    }
    let (lo, hi) = (at(s.min), at(s.max));
    let mid = (lo + hi) * 0.5;
    let half = (hi - lo) * 0.5;
    let row = sim::arena::yard::ROWS
        .iter()
        .chain(camp::ROWS.iter())
        .find(|r| same(&r.solid(), s))
        .map(|r| r.kind);
    let mut k = Kit::new();
    let mut draw = Draw {
        k: &mut k,
        p,
        seed: (mid.x * 17.0 + mid.z * 31.0 + mid.y * 7.0) as i32 as u32,
    };
    match row {
        Some(Kind::Top) if half.y < 1.0 => draw.logs(half),
        Some(Kind::Top) if half.y < 2.0 => draw.stone_block(half),
        Some(Kind::Top) => draw.stage(half),
        Some(Kind::Post) => draw.mast(half),
        Some(_) => return None,
        None => return None,
    }
    Some(Some(k.build()))
}

/// Is a box the yard's practice mast, which is no tree?
pub fn mast(arena: ArenaId, s: &Solid) -> bool {
    arena == ArenaId::YARD
        && sim::arena::yard::ROWS
            .iter()
            .any(|r| r.kind == Kind::Post && same(&r.solid(), s))
}

fn at(v: sim::V3) -> Vec3 {
    Vec3::new(
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    )
}

fn same(a: &Solid, b: &Solid) -> bool {
    a.min == b.min && a.max == b.max
}

struct Draw<'a> {
    k: &'a mut Kit,
    p: &'a look::Palette,
    seed: u32,
}

impl Draw<'_> {
    /// A colour of the camp's, in this place's light, a shade off by `n`.
    fn tint(&self, rgb: [f32; 3], n: u32) -> [f32; 3] {
        let k = 0.9 + 0.2 * hash01(self.seed, n, 191);
        self.p.surface(rgb).map(|v| (v * k).min(1.0))
    }

    fn block(&mut self, lo: Vec3, hi: Vec3, rgb: [f32; 3], top: [f32; 3], n: u32) {
        let (rgb, top) = (self.tint(rgb, n), self.tint(top, n));
        self.k.cube(lo, hi, rgb, top);
    }

    fn round(&mut self, a: Vec3, b: Vec3, r: f32, rgb: [f32; 3], end: [f32; 3], n: u32) {
        let (rgb, end) = (self.tint(rgb, n), self.tint(end, n));
        self.k.tube(a, b, r, r, 8, rgb, Some(end));
    }

    /// **Squared logs stacked**, a course one way and the next the other, the
    /// top course sawn pale.
    fn logs(&mut self, h: Vec3) {
        const COURSES: usize = 5;
        const ACROSS: usize = 8;
        let high = 2.0 * h.y / COURSES as f32;
        for c in 0..COURSES {
            let y = -h.y + c as f32 * high;
            let along_x = c % 2 == 0;
            let (long, wide) = if along_x { (h.x, h.z) } else { (h.z, h.x) };
            let each = 2.0 * wide / ACROSS as f32;
            for i in 0..ACROSS {
                let n = (c * ACROSS + i) as u32;
                let a = -wide + i as f32 * each;
                // Each log a hand short or long of the next, inside the box.
                let end = long - 0.12 * hash01(self.seed, n, 193);
                let (lo, hi) = if along_x {
                    (
                        Vec3::new(-end, y, a + 0.02),
                        Vec3::new(end, y + high - 0.03, a + each - 0.02),
                    )
                } else {
                    (
                        Vec3::new(a + 0.02, y, -end),
                        Vec3::new(a + each - 0.02, y + high - 0.03, end),
                    )
                };
                let top = if c + 1 == COURSES {
                    col::SAWN
                } else {
                    col::TIMBER
                };
                self.block(lo, hi, col::TIMBER, top, n);
            }
        }
    }

    /// **A block of cut stone**: three courses of two stones a side, the
    /// joints staggered, and a pale top.
    fn stone_block(&mut self, h: Vec3) {
        const COURSES: usize = 3;
        let high = 2.0 * h.y / COURSES as f32;
        for c in 0..COURSES {
            let y = -h.y + c as f32 * high;
            let top = if c + 1 == COURSES {
                h.y
            } else {
                y + high - 0.05
            };
            let split = if c % 2 == 0 { 0.25 } else { -0.3 };
            for (i, (x0, x1)) in [(-h.x, split), (split + 0.05, h.x)].into_iter().enumerate() {
                for (j, (z0, z1)) in [(-h.z, -split), (-split + 0.05, h.z)]
                    .into_iter()
                    .enumerate()
                {
                    let n = (c * 4 + i * 2 + j) as u32;
                    let cap = if c + 1 == COURSES {
                        col::STONE_TOP
                    } else {
                        col::STONE
                    };
                    self.block(
                        Vec3::new(x0, y, z0),
                        Vec3::new(x1, top, z1),
                        col::STONE,
                        cap,
                        n,
                    );
                }
            }
        }
    }

    /// **A timber stage**: corner posts, its sides boarded, two rails round
    /// them and a pale plank deck.
    fn stage(&mut self, h: Vec3) {
        const POST: f32 = 0.32;
        const BOARDS: usize = 9;
        let deck = h.y - 0.16;
        let inner = Vec3::new(h.x - 0.1, 0.0, h.z - 0.1);
        let each = 2.0 * inner.x / BOARDS as f32;
        for i in 0..BOARDS {
            let a = -inner.x + i as f32 * each;
            for side in [-1.0f32, 1.0] {
                let z = side * inner.z;
                self.block(
                    Vec3::new(a + 0.02, -h.y, z - 0.05),
                    Vec3::new(a + each - 0.02, deck, z + 0.05),
                    col::TIMBER,
                    col::TIMBER,
                    i as u32,
                );
                let x = side * inner.x;
                self.block(
                    Vec3::new(x - 0.05, -h.y, a + 0.02),
                    Vec3::new(x + 0.05, deck, a + each - 0.02),
                    col::TIMBER,
                    col::TIMBER,
                    40 + i as u32,
                );
            }
        }
        for (x, z) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let c = Vec3::new(x * (h.x - POST * 0.5), 0.0, z * (h.z - POST * 0.5));
            let r = Vec3::new(POST * 0.5, 0.0, POST * 0.5);
            self.block(
                c - r - Vec3::Y * h.y,
                c + r + Vec3::Y * deck,
                col::BARK,
                col::BARK,
                90,
            );
        }
        for y in [-h.y * 0.25, h.y * 0.45] {
            for side in [-1.0f32, 1.0] {
                let (x, z) = (side * (h.x - 0.05), side * (h.z - 0.05));
                self.block(
                    Vec3::new(-h.x, y, z - 0.05),
                    Vec3::new(h.x, y + 0.2, z + 0.05),
                    col::BARK,
                    col::BARK,
                    91,
                );
                self.block(
                    Vec3::new(x - 0.05, y, -h.z),
                    Vec3::new(x + 0.05, y + 0.2, h.z),
                    col::BARK,
                    col::BARK,
                    92,
                );
            }
        }
        let each = 2.0 * h.z / BOARDS as f32;
        for i in 0..BOARDS {
            let z = -h.z + i as f32 * each;
            self.block(
                Vec3::new(-h.x, deck, z + 0.015),
                Vec3::new(h.x, h.y, z + each - 0.015),
                col::SAWN,
                col::SAWN,
                100 + i as u32,
            );
        }
    }

    /// The practice mast: a bare pole.
    fn mast(&mut self, h: Vec3) {
        let (a, b) = (Vec3::NEG_Y * h.y, Vec3::Y * h.y);
        self.round(a, b, h.x, col::TIMBER, col::SAWN, 0);
    }
}
