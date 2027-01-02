//! **What stands in the hunters' camp and its yard, drawn as what it is**, from
//! the camp's and the yard's own tables (`sim::harrow::camp`,
//! `sim::arena::yard`): each mesh is built inside the box or boxes a body
//! meets there, about that box's middle. `look::camp` has the colours.

use bevy::prelude::*;
use sim::arena::{ArenaId, Material, Solid};
use sim::harrow::{Kind, camp};

use crate::camp_wall::{self, Mason};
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
        Some(Kind::SittingLog) => draw.log(half.x, half.y, half.z),
        Some(Kind::FireStone) => {
            draw.nugget(Vec3::ZERO, half * 2.0, col::STONE);
        }
        Some(Kind::Screen) => draw.screen(half),
        Some(Kind::Board) => draw.board(half),
        Some(Kind::BoardPost) => draw.block(-half, half, col::BARK, col::SAWN, 0),
        Some(Kind::Forecourt) => {
            Mason::new(&mut k, p).paving(-half, half);
        }
        Some(Kind::LowWall | Kind::Pier) => Mason::new(&mut k, p).dressed(-half, half),
        Some(_) => return None,
        // The city's wall, all of it from one of its boxes.
        None if s.material == Material::Stone => {
            return Some(camp_wall::is_anchor(s).then(|| camp_wall::build(p, mid)));
        }
        None if camp_wall::is_doors(s) => return Some(None),
        None => return thing(s, p),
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

/// Is a box the hide frame standing just west of the yard's mouth, behind the
/// captain as a Recruit comes up the through road (2027-01-02: its shaded east
/// face was the dark stall he was seen against at 15 m)? Outside the yard's
/// bounds, so it is named rather than found by them.
/// How far its shaded face is lifted: more than the yard's wood, because a hide
/// is the palest thing in the shade behind him and read as black.
const HIDE_LIFT: f32 = 6.0;

fn hide_frame(s: &Solid) -> bool {
    let (lo, hi) = (at(s.min), at(s.max));
    let mid = (lo + hi) * 0.5;
    camp::THINGS.iter().any(|t| {
        t.kind == Kind::Rack
            && t.material == sim::arena::Material::Sand
            && (mid.x - t.x as f32 / 100.0).abs() < 0.05
            && (mid.z - t.z as f32 / 100.0).abs() < 0.05
    })
}

/// **Lift the side of the yard's wood and stone that the sun does not reach**:
/// the vertex colour's alpha, which `paint.wgsl` reads as a lift of the shade's
/// light alone, as on the bowl's rock. Its sunlit faces are left as they are.
pub fn lift_shade(arena: ArenaId, s: &Solid, mesh: &mut Mesh) {
    use bevy::render::mesh::VertexAttributeValues;
    let b = sim::arena::yard::ARENA.bounds;
    let inside = s.min.x >= b.lo_x && s.max.x <= b.hi_x && s.min.z >= b.lo_z && s.max.z <= b.hi_z;
    let frame = hide_frame(s);
    if arena != ArenaId::YARD || !(inside || frame) {
        return;
    }
    let sun = Vec3::from(look::skies::CAMP_SUN).normalize();
    let Some(normals) = mesh
        .attribute(Mesh::ATTRIBUTE_NORMAL)
        .and_then(|a| a.as_float3())
        .map(<[_]>::to_vec)
    else {
        return;
    };
    let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    else {
        return;
    };
    for (c, n) in colours.iter_mut().zip(normals) {
        if Vec3::from(n).dot(sun) < 0.15 {
            c[3] = if frame { HIDE_LIFT } else { 2.0 };
        }
    }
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

/// The camp's turned things and its tents, known by where they stand.
fn thing(s: &Solid, p: &look::Palette) -> Option<Option<Mesh>> {
    let (lo, hi) = (at(s.min), at(s.max));
    let mid = (lo + hi) * 0.5;
    let here = |x: i32, z: i32| {
        (mid.x - x as f32 / 100.0).abs() < 0.05 && (mid.z - z as f32 / 100.0).abs() < 0.05
    };
    let level = |v: f32, cm: i32| (v - cm as f32 / 100.0).abs() < 0.05;
    let cm = |v: i32| v as f32 / 100.0;
    let mut k = Kit::new();
    let mut draw = Draw {
        k: &mut k,
        p,
        seed: (mid.x * 17.0 + mid.z * 31.0 + mid.y * 7.0) as i32 as u32,
    };
    if let Some(t) = camp::TENTS.iter().find(|t| here(t.x, t.z)) {
        // The whole tent from its lowest step, the others from none.
        if !level(lo.y, 0) {
            return Some(None);
        }
        draw.tent(cm(t.half), cm(t.wide), cm(t.high), mid.y);
        draw.turn(0, t.yaw);
        return Some(Some(k.build()));
    }
    let t = camp::THINGS
        .iter()
        .find(|t| here(t.x, t.z) && level(lo.y, t.y.0) && level(hi.y, t.y.1))?;
    let (long, wide, high) = (cm(t.half), cm(t.wide), (hi.y - lo.y) * 0.5);
    let half = Vec3::new(long, high, wide);
    match t.kind {
        Kind::Fire => draw.fire(half),
        Kind::Log => draw.log(long, high, wide),
        Kind::Table => draw.table(half),
        Kind::Crate => draw.crate_of(half),
        Kind::Barrel => draw.barrel(long, high),
        Kind::Woodpile => draw.woodpile(half),
        Kind::Banner if long > 0.3 => draw.cloth(half),
        Kind::Banner => draw.pole(long, high),
        // A rack's parts: posts, the bars on them, and the hide frame.
        Kind::Rack if t.material == sim::arena::Material::Sand => draw.hide(half),
        Kind::Rack if long < 0.2 => draw.pole(long, high),
        Kind::Rack => draw.bar(half, mid.y),
        _ => return None,
    }
    draw.turn(0, t.yaw);
    Some(Some(k.build()))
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

    /// Turn everything drawn from the `from`th vertex on to a yaw, degrees
    /// from +x toward +z, about the middle.
    fn turn(&mut self, from: usize, yaw: i32) {
        self.k
            .rotate(from, Quat::from_rotation_y(-(yaw as f32).to_radians()));
    }

    fn block(&mut self, lo: Vec3, hi: Vec3, rgb: [f32; 3], top: [f32; 3], n: u32) {
        let (rgb, top) = (self.tint(rgb, n), self.tint(top, n));
        self.k.cube(lo, hi, rgb, top);
    }

    fn round(&mut self, a: Vec3, b: Vec3, r: f32, rgb: [f32; 3], end: [f32; 3], n: u32) {
        let (rgb, end) = (self.tint(rgb, n), self.tint(end, n));
        self.k.tube(a, b, r, r, 8, rgb, Some(end));
    }

    fn nugget(&mut self, mid: Vec3, size: Vec3, rgb: [f32; 3]) {
        let rgb = self.tint(rgb, 1);
        self.k.nugget(mid, size, self.seed, rgb);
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
        let tall = h.y > h.x.max(h.z) * 2.0;
        let foot = if tall {
            // A stone footing under the uprights. This is the first mesh
            // in the stage's kit. Its centre starts at the origin.
            self.stone_block(Vec3::new(h.x, 1.0, h.z));
            self.k.shift(Vec3::Y * (1.0 - h.y));
            -h.y + 2.0
        } else {
            -h.y
        };
        // Each face spans its own width. The tall stage is rectangular.
        // Dark backing keeps daylight out of the seams between planks.
        let inner = Vec3::new(h.x - 0.14, 0.0, h.z - 0.14);
        self.block(
            -inner + Vec3::Y * foot,
            inner + Vec3::Y * (deck + 0.10),
            col::MOUTH,
            col::TIMBER,
            1,
        );
        for (axis, normal, span, depth) in [
            (Vec3::X, Vec3::Z, inner.x, inner.z),
            (Vec3::Z, Vec3::X, inner.z, inner.x),
        ] {
            let boards = (2.0 * span / 0.43).round() as u32;
            let width = 2.0 * span / boards as f32;
            for side in [-1.0, 1.0] {
                let offset = normal * (side * depth);
                for i in 0..boards {
                    let a = -span + i as f32 * width;
                    self.block(
                        offset + axis * (a + 0.012) - normal * 0.04 + Vec3::Y * foot,
                        offset + axis * (a + width - 0.012) + normal * 0.04 + Vec3::Y * deck,
                        if tall { col::WEATHERED } else { col::TIMBER },
                        col::TIMBER,
                        i,
                    );
                }
                if tall {
                    self.tower_face(normal * side, span, depth, foot, deck);
                }
            }
        }
        for (x, z) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let c = Vec3::new(x * (h.x - POST * 0.5), 0.0, z * (h.z - POST * 0.5));
            let r = Vec3::new(POST * 0.5, 0.0, POST * 0.5);
            self.block(
                c - r + Vec3::Y * foot,
                c + r + Vec3::Y * deck,
                col::BARK,
                col::BARK,
                90,
            );
        }
        for y in [-h.y * 0.25, h.y * 0.45].into_iter().filter(|_| !tall) {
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

    /// Keep the timbers almost flush with the wall. The landing is on
    /// the deck, with no intermediate ledges on the way up.
    fn tower_face(&mut self, out: Vec3, span: f32, depth: f32, foot: f32, deck: f32) {
        let across = out.cross(Vec3::Y);
        let at = |x: f32, y: f32| out * (depth + 0.05) + across * x + Vec3::Y * y;
        let bay = (deck - foot) / 5.0;
        let timber = self.tint(col::BARK, 92);
        let rail = self.tint(col::TIMBER, 95);
        for level in 0..=5 {
            let y = foot + level as f32 * bay;
            let end = span - 0.08;
            if level < 4 {
                let x = if level % 2 == 0 { end } else { -end };
                self.k.tube(
                    at(-x, y + 0.15) - out * 0.11,
                    at(x, y + bay - 0.15) - out * 0.11,
                    0.19,
                    0.19,
                    6,
                    timber,
                    None,
                );
            }
            let centre = at(0., y.clamp(foot + 0.19, deck - 0.19));
            let half = across.abs() * end + Vec3::Y * 0.19 + out.abs() * 0.08;
            self.k.cube(centre - half, centre + half, rail, timber);
        }
        // A strip of the yard's red cloth, bound at the beam and
        // hanging to a point. The blue pennants belong to the lookout.
        let cloth = self.tint(col::ROOF[1], 1);
        let hem = self.tint(col::SAWN, 2);
        let top = deck - 0.35;
        for side in [-1., 1.] {
            let p = |u: f32, v: f32| {
                at(side * span * 0.67 * u, top - bay * v) + out * (0.075 - 0.04 * u)
            };
            for (a, b, colour) in [(0., 0.55, cloth), (0.55, 0.60, hem), (0.60, 0.80, cloth)] {
                self.k
                    .poly(&[p(0., a), p(1., a), p(1., b), p(0., b)], out, colour);
            }
            self.k
                .poly(&[p(0., 0.8), p(1., 0.8), p(0., 0.88)], out, cloth);
        }
    }

    /// A screen: level planks between three posts, weathered.
    fn screen(&mut self, h: Vec3) {
        const PLANKS: usize = 8;
        const POST: f32 = 0.22;
        let each = 2.0 * h.y / PLANKS as f32;
        for i in 0..PLANKS {
            let y = -h.y + i as f32 * each;
            self.block(
                Vec3::new(-h.x * 0.45, y + 0.015, -h.z),
                Vec3::new(h.x * 0.45, y + each - 0.015, h.z),
                col::WEATHERED,
                col::SAWN,
                i as u32,
            );
        }
        for z in [-h.z + POST, 0.0, h.z - POST] {
            self.block(
                Vec3::new(-h.x, -h.y, z - POST),
                Vec3::new(h.x, h.y, z + POST),
                col::BARK,
                col::SAWN,
                20,
            );
        }
    }

    /// The time board: a pale face of boards in a dark frame.
    fn board(&mut self, h: Vec3) {
        const FRAME: f32 = 0.14;
        let each = 2.0 * (h.y - FRAME) / 4.0;
        for i in 0..4 {
            let y = -h.y + FRAME + i as f32 * each;
            self.block(
                Vec3::new(-h.x * 0.6, y, -h.z + FRAME),
                Vec3::new(h.x * 0.6, y + each - 0.02, h.z - FRAME),
                col::SAWN,
                col::SAWN,
                i,
            );
        }
        for y in [-h.y, h.y - FRAME] {
            self.block(
                Vec3::new(-h.x, y, -h.z),
                Vec3::new(h.x, y + FRAME, h.z),
                col::BARK,
                col::BARK,
                10,
            );
        }
        for z in [-h.z, h.z - FRAME] {
            self.block(
                Vec3::new(-h.x, -h.y, z),
                Vec3::new(h.x, h.y, z + FRAME),
                col::BARK,
                col::BARK,
                11,
            );
        }
    }

    /// An iron shoe and a red cloth wrapped in two turns of hemp.
    fn mast(&mut self, h: Vec3) {
        let r = h.x.min(h.z);
        self.pole(r * 0.90, h.y);
        for (lo, hi, colour) in [
            (-h.y, -h.y + 0.65, col::IRON),
            (h.y - 1.05, h.y - 0.15, col::ROOF[1]),
            (h.y - 1.14, h.y - 1.05, col::SAWN),
            (h.y - 0.15, h.y - 0.06, col::SAWN),
        ] {
            self.round(Vec3::Y * lo, Vec3::Y * hi, r, colour, colour, 3);
        }
    }

    fn pole(&mut self, r: f32, high: f32) {
        self.round(
            Vec3::NEG_Y * high,
            Vec3::Y * high,
            r,
            col::TIMBER,
            col::SAWN,
            0,
        );
    }

    /// A log lying along x, its sawn ends pale; one more under it where the
    /// box is tall.
    fn log(&mut self, long: f32, high: f32, wide: f32) {
        let r = high.min(wide);
        let mut at = |y: f32, n: u32| {
            let y = Vec3::Y * y;
            self.round(
                y - Vec3::X * long,
                y + Vec3::X * long,
                r,
                col::BARK,
                col::SAWN,
                n,
            );
        };
        at(high - r, 0);
        if high - r > 0.05 {
            at(r - high, 1);
        }
    }

    /// A bar along x, and on a weapon rack's the spears leaning at it.
    fn bar(&mut self, h: Vec3, at: f32) {
        let r = h.y.min(h.z);
        self.round(
            Vec3::NEG_X * h.x,
            Vec3::X * h.x,
            r,
            col::TIMBER,
            col::SAWN,
            0,
        );
        // The spit over the fire is bare.
        if h.x < 1.4 || at > 2.0 || h.z < 0.06 {
            return;
        }
        for i in 0..4 {
            let x = h.x * (-0.6 + 0.4 * i as f32);
            let foot = Vec3::new(x, -at, 0.25);
            let head = Vec3::new(x, 2.2 - at, 0.04);
            self.round(foot, head, 0.03, col::SAWN, col::SAWN, i);
            let tip = head + (head - foot).normalize() * 0.3;
            let iron = self.tint(col::IRON, i);
            self.k.tube(head, tip, 0.07, 0.0, 4, iron, None);
        }
    }

    /// A stretched hide in its frame of poles.
    fn hide(&mut self, h: Vec3) {
        for x in [-h.x, h.x] {
            let x = x * 0.95;
            self.round(
                Vec3::new(x, -h.y - 0.4, 0.0),
                Vec3::new(x, h.y, 0.0),
                0.06,
                col::TIMBER,
                col::SAWN,
                1,
            );
        }
        for y in [-h.y, h.y - 0.06] {
            self.round(
                Vec3::new(-h.x, y, 0.0),
                Vec3::new(h.x, y, 0.0),
                0.05,
                col::TIMBER,
                col::SAWN,
                2,
            );
        }
        self.block(
            Vec3::new(-h.x * 0.75, -h.y * 0.75, -0.02),
            Vec3::new(h.x * 0.75, h.y * 0.75, 0.02),
            col::HIDE,
            col::HIDE,
            3,
        );
    }

    /// The banner's cloth, hanging still.
    fn cloth(&mut self, h: Vec3) {
        self.block(
            Vec3::new(-h.x, -h.y, -0.02),
            Vec3::new(h.x, h.y, 0.02),
            col::BANNER,
            col::BANNER,
            0,
        );
        // The same uphill chevron marks the stores and their lookout.
        let linen = self.tint(col::CANVAS, 1);
        self.round(
            Vec3::new(-h.x - 0.12, h.y, 0.),
            Vec3::new(h.x + 0.08, h.y, 0.),
            0.045,
            col::TIMBER,
            col::SAWN,
            3,
        );
        for face in [-1., 1.] {
            let at = |u: f32, v: f32| Vec3::new(u * h.x, v * h.y, face * 0.03);
            for side in [-1., 1.] {
                self.k.poly(
                    &[
                        at(0., 0.54),
                        at(side * 0.8, 0.01),
                        at(side * 0.8, -0.21),
                        at(0., 0.31),
                    ],
                    Vec3::Z * face,
                    linen,
                );
            }
            self.k.poly(
                &[at(-1., -0.78), at(1., -0.78), at(1., -0.88), at(-1., -0.88)],
                Vec3::Z * face,
                linen,
            );
        }
    }

    /// A tent along x, its mouth at the +x end; `mid` its box's middle's
    /// height.
    fn tent(&mut self, half: f32, wide: f32, high: f32, mid: f32) {
        let cloth_source = if self.seed % 3 == 0 {
            col::CANVAS_GREEN
        } else {
            col::CANVAS
        };
        let cloth = self.tint(cloth_source, 0);
        let dark = self.tint(col::MOUTH, 0);
        let (foot, ridge) = (-mid, high - mid);
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        // The ridgepole carries four widths of cloth. Each hangs slack
        // between its seams, pulled out where the lashings meet the pegs.
        // Keep the ends straight so the door meets both roof panels.
        let binding = self.tint(col::BANNER, 3);
        let hemp = self.tint(col::SAWN, 7);
        for side in [-1.0f32, 1.0] {
            let normal = p(0.0, wide, side * high).normalize();
            let panel = |u: f32, v: f32| {
                let slack = 0.07 * (1.0 - u * u) * (4.0 * v * (1.0 - v));
                p(half * u, foot + high * v, side * wide * (1.0 - v)) - normal * slack
            };
            for bay in 0..4 {
                let a = bay as f32 * 0.5 - 1.0;
                let b = a + 0.5;
                let sheet = self.tint(cloth_source, 9 + bay);
                for (lo, hi, dye) in [
                    (0., 0.09, cloth.map(|v| v * 0.65)),
                    (0.09, 0.14, binding),
                    (0.14, 0.52, sheet),
                    (0.52, 0.96, sheet),
                    (0.96, 1., binding),
                ] {
                    self.k.poly(
                        &[panel(a, lo), panel(b, lo), panel(b, hi), panel(a, hi)],
                        normal,
                        dye,
                    );
                }
                if bay != 0 {
                    for (lo, hi) in [(0.14, 0.52), (0.52, 0.96)] {
                        let offset = normal * 0.009;
                        self.k.poly(
                            &[
                                panel(a - 0.011, lo) + offset,
                                panel(a + 0.011, lo) + offset,
                                panel(a + 0.011, hi) + offset,
                                panel(a - 0.011, hi) + offset,
                            ],
                            normal,
                            sheet.map(|v| v * 0.74),
                        );
                    }
                }
            }
            for u in [-1., 0., 1.] {
                let peg = p(u * (half + 0.16), foot + 0.19, side * (wide + 0.35));
                let pull = panel(u, 0.52);
                self.round(
                    peg - Vec3::Y * 0.22,
                    peg + Vec3::Y * 0.06,
                    0.052,
                    col::BARK,
                    col::SAWN,
                    2,
                );
                self.k.tube(pull, peg, 0.022, 0.024, 5, hemp, None);
            }
        }
        for end in [-1.0f32, 1.0] {
            let x = end * half;
            self.k.poly(
                &[p(x, foot, -wide), p(x, foot, wide), p(x, ridge, 0.0)],
                p(end, 0.0, 0.0),
                cloth.map(|v| v * 0.85),
            );
        }
        let x = half + 0.02;
        self.k.poly(
            &[
                p(x, foot, -wide * 0.45),
                p(x, foot, wide * 0.45),
                p(x, foot + high * 0.7, 0.0),
            ],
            p(1.0, 0.0, 0.0),
            dark,
        );
        // A rolled flap frames the dark opening. Lash the far end to
        // the ridge too, so approaching from the back still reads canvas.
        for side in [-1., 1.] {
            let lip = p(x + 0.045, foot, side * wide * 0.45);
            let peak = p(x + 0.045, foot + high * 0.7, 0.);
            self.k.tube(lip, peak, 0.10, 0.065, 7, cloth, Some(hemp));
            for v in [0.22, 0.68] {
                self.k.tube(
                    lip.lerp(peak, v),
                    lip.lerp(peak, v + 0.036),
                    0.108,
                    0.108,
                    6,
                    binding,
                    None,
                );
            }
            let top = p(-x, ridge - 0.04, 0.);
            let toe = p(-x, foot, side * wide * 0.62);
            self.k.tube(top, toe, 0.055, 0.07, 6, hemp, None);
        }
        self.k.poly(
            &[
                p(-x - 0.01, foot + high * 0.70, 0.),
                p(-x - 0.01, foot + high * 0.52, wide * 0.16),
                p(-x - 0.01, foot + high * 0.52, -wide * 0.16),
            ],
            -Vec3::X,
            dark,
        );
        self.round(
            p(-x - 0.08, foot, 0.),
            p(-x - 0.08, ridge + 0.14, 0.),
            0.06,
            col::TIMBER,
            col::SAWN,
            4,
        );
        self.round(
            p(-half - 0.3, ridge, 0.0),
            p(half + 0.3, ridge, 0.0),
            0.06,
            col::TIMBER,
            col::SAWN,
            5,
        );
    }

    /// A fire in its ring: charred logs leaning in, and its flames.
    fn fire(&mut self, h: Vec3) {
        for i in 0..5 {
            let a = i as f32 * std::f32::consts::TAU / 5.0;
            let foot = Vec3::new(a.cos() * h.x, -h.y + 0.05, a.sin() * h.z);
            let top = Vec3::new(0.0, -h.y + 0.3, 0.0);
            self.round(foot, top, 0.07, col::CHAR, col::CHAR, i);
        }
        // Flames are bright of themselves, whatever the shade.
        for (r, tall, rgb, off) in [
            (0.24, 0.75, col::FLAME, Vec3::ZERO),
            (0.13, 0.5, col::FLAME_CORE, Vec3::new(0.1, 0.0, 0.08)),
            (0.12, 0.45, col::FLAME, Vec3::new(-0.2, 0.0, -0.1)),
        ] {
            let a = off + Vec3::Y * (-h.y + 0.2);
            self.k.tube(a, a + Vec3::Y * tall, r, 0.0, 5, rgb, None);
        }
    }

    fn table(&mut self, h: Vec3) {
        self.block(
            Vec3::new(-h.x, h.y - 0.1, -h.z),
            h,
            col::TIMBER,
            col::SAWN,
            0,
        );
        for (x, z) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let c = Vec3::new(x * (h.x - 0.15), 0.0, z * (h.z - 0.12));
            let r = Vec3::new(0.07, 0.0, 0.07);
            self.block(
                c - r - Vec3::Y * h.y,
                c + r + Vec3::Y * (h.y - 0.1),
                col::BARK,
                col::BARK,
                1,
            );
        }
    }

    /// A crate: its boards, a darker frame on its edges, a pale lid.
    fn crate_of(&mut self, h: Vec3) {
        let inner = h - Vec3::splat(0.03);
        self.block(-inner, inner, col::TIMBER, col::SAWN, 0);
        const T: f32 = 0.05;
        for axis in 0..3 {
            let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
            for (a, b) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let mut c = Vec3::ZERO;
                c[u] = a * (h[u] - T);
                c[w] = b * (h[w] - T);
                let mut r = Vec3::splat(T);
                r[axis] = h[axis];
                self.block(c - r, c + r, col::BARK, col::BARK, 1);
            }
        }
    }

    fn barrel(&mut self, r: f32, high: f32) {
        let y = Vec3::Y * high;
        self.round(-y, y, r * 0.94, col::TIMBER, col::SAWN, 0);
        for at in [-0.6f32, 0.6] {
            let c = Vec3::Y * high * at;
            let iron = self.tint(col::IRON, 1);
            self.k
                .tube(c - Vec3::Y * 0.05, c + Vec3::Y * 0.05, r, r, 8, iron, None);
        }
    }

    /// Split wood stacked, its ends showing along both long sides.
    fn woodpile(&mut self, h: Vec3) {
        let rows = (2.0 * h.y / 0.3).round().max(1.0) as usize;
        let across = (2.0 * h.x / 0.3).round().max(1.0) as usize;
        let (w, t) = (2.0 * h.x / across as f32, 2.0 * h.y / rows as f32);
        for j in 0..rows {
            for i in 0..across {
                let x = -h.x + (i as f32 + 0.5) * w;
                let y = -h.y + (j as f32 + 0.5) * t;
                let n = (j * across + i) as u32;
                let z = h.z - 0.1 * hash01(self.seed, n, 197);
                self.round(
                    Vec3::new(x, y, -z),
                    Vec3::new(x, y, z),
                    w.min(t) * 0.5,
                    col::BARK,
                    col::SAWN,
                    n,
                );
            }
        }
    }
}
