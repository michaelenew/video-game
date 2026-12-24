//! **What a box is drawn as** (`docs/design/forms.md`): a wall of dressed
//! stone laid in courses, a dry-stone dyke, a cordwood fence, a fallen log, a
//! dead trunk, a carved column, a standing stone, a floating island of turf
//! on rock, a stepping stone that was once a column's drum, a scaffold of
//! planks -- rather than a box.
//!
//! **Every form stays inside its box.** The box is what a body collides
//! against (`sim::arena::Solid`), so a form that poked out of it would be
//! something you walk through, and one far inside it would be air you bump
//! into. Each is built in the box's own coordinates, `-size/2..size/2` about
//! its middle, with its top **at** the box's top wherever a body stands on
//! it; what hangs below a floating island (roots) is the one exception, and
//! it is a few thin strands. `tests::every_form_stays_in_its_box` holds this.
//!
//! Which form a box gets is [`form_of`]: what it is made of, its shape, and
//! where it is -- read off the same table the simulation collides against,
//! so nothing has to be kept in step. Colours are `look::Palette`'s; nothing
//! here decides one.
//!
//! Every form is one mesh, built of parts into a [`Kit`], so a wall of two
//! hundred stones is one draw.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use look::Palette;
use sim::arena::{ArenaId, Material, Solid};

use crate::shapes::hash01;

mod bark;
mod bluff;
pub mod cavern;
pub mod climb;
pub mod fallwall;
pub mod field;
pub mod growth;
pub mod ledge;
mod lid;
pub mod limb;
pub mod rubble;
pub mod shore;
pub mod stone;
pub mod summit;
pub mod throat;
pub mod trail;

pub use bark::stem;

/// **A mesh being built of parts**: flat-shaded pieces, each a colour, put
/// into one list of triangles.
#[derive(Default)]
pub struct Kit {
    p: Vec<[f32; 3]>,
    n: Vec<[f32; 3]>,
    c: Vec<[f32; 4]>,
    i: Vec<u32>,
}

/// A colour, in linear light, as a vertex colour.
fn lin(rgb: [f32; 3]) -> [f32; 4] {
    let c = look::tint::linear(rgb);
    [c[0], c[1], c[2], 1.0]
}

/// A colour a little off its own, by a number in 0..1: stones in a wall are
/// not one stone.
fn vary(rgb: [f32; 3], k: f32, by: f32) -> [f32; 3] {
    let m = 1.0 + by * (k - 0.5) * 2.0;
    [rgb[0] * m, rgb[1] * m, rgb[2] * m]
}

impl Kit {
    pub fn new() -> Kit {
        Kit::default()
    }

    /// One flat polygon (a triangle fan over `pts`), wound to face `out`.
    pub fn poly(&mut self, pts: &[Vec3], out: Vec3, rgb: [f32; 3]) {
        if pts.len() < 3 {
            return;
        }
        let raw = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
        let flip = raw.dot(out) < 0.0;
        let n = if raw.length_squared() > 1e-12 {
            let n = raw.normalize();
            if flip { -n } else { n }
        } else {
            out.normalize_or(Vec3::Y)
        };
        let base = self.p.len() as u32;
        let c = lin(rgb);
        for p in pts {
            self.p.push(p.to_array());
            self.n.push(n.to_array());
            self.c.push(c);
        }
        for t in 1..pts.len() as u32 - 1 {
            if flip {
                self.i.extend_from_slice(&[base, base + t + 1, base + t]);
            } else {
                self.i.extend_from_slice(&[base, base + t, base + t + 1]);
            }
        }
    }

    /// One flat polygon wound to face `out` but **lit as if it faced
    /// `normal`**: the underside of the Underfall's lid, which the basin
    /// lights from below (bounce off the meadow) and a downward normal would
    /// leave to the ambient alone.
    pub fn poly_lit(&mut self, pts: &[Vec3], out: Vec3, normal: Vec3, rgb: [f32; 3]) {
        let from = self.p.len();
        self.poly(pts, out, rgb);
        for n in &mut self.n[from..] {
            *n = normal.normalize().to_array();
        }
    }

    /// One polygon shaded smoothly: a normal and a colour at each corner,
    /// wound to face the first corner's normal. Stone that should read as
    /// worn, not cut: the Sleeper's arch.
    pub fn smooth_poly(&mut self, pts: &[Vec3], normals: &[Vec3], rgbs: &[[f32; 3]]) {
        if pts.len() < 3 {
            return;
        }
        let raw = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
        let flip = raw.dot(normals[0]) < 0.0;
        let base = self.p.len() as u32;
        for ((p, n), c) in pts.iter().zip(normals).zip(rgbs) {
            self.p.push(p.to_array());
            self.n.push(n.normalize_or(Vec3::Y).to_array());
            self.c.push(lin(*c));
        }
        for t in 1..pts.len() as u32 - 1 {
            if flip {
                self.i.extend_from_slice(&[base, base + t + 1, base + t]);
            } else {
                self.i.extend_from_slice(&[base, base + t, base + t + 1]);
            }
        }
    }

    /// A box between two corners, its six faces flat. `top` colours its top
    /// face, `rgb` the rest.
    pub fn cube(&mut self, lo: Vec3, hi: Vec3, rgb: [f32; 3], top: [f32; 3]) {
        self.cube_against(lo, hi, rgb, top, Vec3::ZERO);
    }

    /// [`Kit::cube`] laid **against** something on its `against` side -- a
    /// block proud of a wall's core, a flag on its top -- so that face, which
    /// nothing can ever see, is left out. A sixth of every block's triangles,
    /// in a form made of thousands of blocks, drawn six times a frame.
    pub fn cube_against(
        &mut self,
        lo: Vec3,
        hi: Vec3,
        rgb: [f32; 3],
        top: [f32; 3],
        against: Vec3,
    ) {
        let c = |x: f32, y: f32, z: f32| {
            Vec3::new(
                if x > 0.0 { hi.x } else { lo.x },
                if y > 0.0 { hi.y } else { lo.y },
                if z > 0.0 { hi.z } else { lo.z },
            )
        };
        let m = (lo + hi) * 0.5;
        for axis in 0..3 {
            for side in [-1.0f32, 1.0] {
                let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
                let pts: Vec<Vec3> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .iter()
                    .map(|&(a, b)| {
                        let mut k = [0.0f32; 3];
                        k[axis] = side;
                        k[u] = a;
                        k[w] = b;
                        c(k[0], k[1], k[2])
                    })
                    .collect();
                let mut out = Vec3::ZERO;
                out[axis] = side;
                if out.dot(against) > 0.5 {
                    continue;
                }
                let col = if axis == 1 && side > 0.0 { top } else { rgb };
                let _ = m;
                self.poly(&pts, out, col);
            }
        }
    }

    /// A box turned `yaw` radians about the vertical through `centre`.
    pub fn turned(&mut self, centre: Vec3, half: Vec3, yaw: f32, rgb: [f32; 3], top: [f32; 3]) {
        let start = self.p.len();
        self.cube(-half, half, rgb, top);
        let q = Quat::from_rotation_y(yaw);
        for k in start..self.p.len() {
            self.p[k] = (q * Vec3::from(self.p[k]) + centre).to_array();
            self.n[k] = (q * Vec3::from(self.n[k])).to_array();
        }
    }

    /// **A tube** from `a` to `b`: `sides` faces round, radius `ra` at `a`
    /// and `rb` at `b`, its ends capped or not. A log, a post, a column's
    /// shaft. `bulge` pushes every other side out by that share, for flutes
    /// or bark.
    #[allow(clippy::too_many_arguments)]
    pub fn tube(
        &mut self,
        a: Vec3,
        b: Vec3,
        ra: f32,
        rb: f32,
        sides: usize,
        rgb: [f32; 3],
        caps: Option<[f32; 3]>,
    ) {
        self.tube_topped(a, b, ra, rb, sides, (rgb, rgb), caps);
    }

    /// [`Kit::tube`] with its upward faces -- those facing more up than
    /// sideways -- coloured `colours.1`, the rest `colours.0`: a limb's
    /// footing on its bark.
    #[allow(clippy::too_many_arguments)]
    pub fn tube_topped(
        &mut self,
        a: Vec3,
        b: Vec3,
        ra: f32,
        rb: f32,
        sides: usize,
        colours: ([f32; 3], [f32; 3]),
        caps: Option<[f32; 3]>,
    ) {
        let (rgb, top) = colours;
        let axis = (b - a).normalize_or(Vec3::Y);
        let side = if axis.y.abs() < 0.9 {
            axis.cross(Vec3::Y).normalize()
        } else {
            axis.cross(Vec3::X).normalize()
        };
        let up = side.cross(axis).normalize();
        let ring = |at: Vec3, r: f32, k: usize| {
            let t = std::f32::consts::TAU * k as f32 / sides as f32;
            at + (side * t.cos() + up * t.sin()) * r
        };
        for k in 0..sides {
            let (p0, p1) = (ring(a, ra, k), ring(a, ra, k + 1));
            let (q0, q1) = (ring(b, rb, k), ring(b, rb, k + 1));
            let mid = (p0 + p1 + q0 + q1) * 0.25;
            let out = mid - (a + (b - a) * 0.5);
            let out = out - axis * out.dot(axis);
            let up = out.normalize_or(Vec3::X).y > 0.45;
            self.poly(&[p0, p1, q1, q0], out, if up { top } else { rgb });
        }
        if let Some(cap) = caps {
            let ends = [(a, ra, -axis), (b, rb, axis)];
            for (at, r, out) in ends {
                let pts: Vec<Vec3> = (0..sides).map(|k| ring(at, r, k)).collect();
                self.poly(&pts, out, cap);
            }
        }
    }

    /// A mesh made elsewhere, moved by `t`, every vertex `rgb`.
    pub fn mesh(&mut self, m: &Mesh, t: Transform, rgb: [f32; 3]) {
        let Some(ps) = m
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
        else {
            return;
        };
        let ns: Vec<[f32; 3]> = m
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|a| a.as_float3())
            .map(|n| n.to_vec())
            .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; ps.len()]);
        let base = self.p.len() as u32;
        let c = lin(rgb);
        let mat = t.compute_matrix();
        let nm = Mat3::from_mat4(mat).inverse().transpose();
        for (p, n) in ps.iter().zip(&ns) {
            self.p.push(mat.transform_point3(Vec3::from(*p)).to_array());
            self.n
                .push((nm * Vec3::from(*n)).normalize_or(Vec3::Y).to_array());
            self.c.push(c);
        }
        match m.indices() {
            Some(Indices::U32(ix)) => self.i.extend(ix.iter().map(|k| k + base)),
            Some(Indices::U16(ix)) => self.i.extend(ix.iter().map(|&k| k as u32 + base)),
            None => self.i.extend((0..ps.len() as u32).map(|k| k + base)),
        }
    }

    /// **A small stone**: an octahedron, its six points pulled about by
    /// `seed`, squashed to `size` -- eight faces, which at a pebble's size
    /// is a pebble.
    pub fn nugget(&mut self, centre: Vec3, size: Vec3, seed: u32, rgb: [f32; 3]) {
        let j = |k: u32| 0.75 + 0.5 * hash01(seed, k, 77);
        let half = size * 0.5;
        let pts = [
            Vec3::new(half.x * j(0), 0.0, 0.0),
            Vec3::new(-half.x * j(1), 0.0, 0.0),
            Vec3::new(0.0, half.y * j(2), 0.0),
            Vec3::new(0.0, -half.y * j(3), 0.0),
            Vec3::new(0.0, 0.0, half.z * j(4)),
            Vec3::new(0.0, 0.0, -half.z * j(5)),
        ];
        let turn = Quat::from_rotation_y(hash01(seed, 6, 77) * std::f32::consts::TAU);
        let p = pts.map(|q| centre + turn * q);
        let top = [rgb[0] * 1.08, rgb[1] * 1.08, rgb[2] * 1.08];
        for (a, b) in [(0, 4), (4, 1), (1, 5), (5, 0)] {
            for (y, c) in [(2, top), (3, rgb)] {
                let out = (p[a] + p[b] + p[y]) / 3.0 - centre;
                self.poly(&[p[a], p[b], p[y]], out, c);
            }
        }
    }

    /// **One smooth vertex**: its place, its normal, its colour (an albedo,
    /// at or under one) and the vertex alpha, which `paint.wgsl` reads as a
    /// lift of the ambient term alone (one is none; `Palette::bounce`). The
    /// index comes back, for [`Kit::tri`]. What a lump, a limb or a tier is
    /// made of: vertices shared between faces, so a crown of twenty clumps
    /// is a few hundred of them rather than a few thousand.
    pub fn vert(&mut self, p: Vec3, n: Vec3, rgb: [f32; 3], alpha: f32) -> u32 {
        let c = lin(rgb);
        self.p.push(p.to_array());
        self.n.push(n.normalize_or(Vec3::Y).to_array());
        self.c.push([c[0], c[1], c[2], alpha]);
        self.p.len() as u32 - 1
    }

    /// One triangle of three [`Kit::vert`]s, wound to face the way the
    /// vertices' normals do, so a caller never has to know its own winding.
    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        let (pa, pb, pc) = (
            Vec3::from(self.p[a as usize]),
            Vec3::from(self.p[b as usize]),
            Vec3::from(self.p[c as usize]),
        );
        let n = Vec3::from(self.n[a as usize])
            + Vec3::from(self.n[b as usize])
            + Vec3::from(self.n[c as usize]);
        if (pb - pa).cross(pc - pa).dot(n) < 0.0 {
            self.i.extend_from_slice(&[a, c, b]);
        } else {
            self.i.extend_from_slice(&[a, b, c]);
        }
    }

    /// One triangle of three [`Kit::vert`]s, wound to face **away from
    /// `centre`**: the outside of the thing, which is what the renderer
    /// culls by -- the vertices' *shading* normals are leaned on purpose (a
    /// crown's toward its whole) and may disagree with a face's own side.
    pub fn tri_about(&mut self, a: u32, b: u32, c: u32, centre: Vec3) {
        let (pa, pb, pc) = (
            Vec3::from(self.p[a as usize]),
            Vec3::from(self.p[b as usize]),
            Vec3::from(self.p[c as usize]),
        );
        let out = (pa + pb + pc) / 3.0 - centre;
        if (pb - pa).cross(pc - pa).dot(out) < 0.0 {
            self.i.extend_from_slice(&[a, c, b]);
        } else {
            self.i.extend_from_slice(&[a, b, c]);
        }
    }

    /// A mesh made elsewhere, moved by `t`, keeping the colours it has.
    pub fn keep(&mut self, m: &Mesh, t: Transform) {
        let from = self.p.len();
        self.mesh(m, t, [1.0, 1.0, 1.0]);
        if let Some(bevy::render::mesh::VertexAttributeValues::Float32x4(cs)) =
            m.attribute(Mesh::ATTRIBUTE_COLOR)
        {
            for (k, c) in cs.iter().enumerate() {
                if let Some(slot) = self.c.get_mut(from + k) {
                    *slot = *c;
                }
            }
        }
    }

    /// **Shade what is near the ground**: every vertex within `reach` of
    /// `floor` darkened, by `amount` at the floor -- the dark that collects
    /// at the foot of anything, which is most of what makes a thing stand on
    /// the ground rather than float over it.
    pub fn settle(&mut self, floor: f32, reach: f32, amount: f32) {
        for (p, c) in self.p.iter().zip(self.c.iter_mut()) {
            let t = ((p[1] - floor) / reach).clamp(0.0, 1.0);
            let k = 1.0 - amount * (1.0 - t) * (1.0 - t);
            c[0] *= k;
            c[1] *= k;
            c[2] *= k;
        }
    }

    /// **Tilt every normal added since `from` toward the sky** by `by`: what
    /// hangs under a lid is lit from below by the basin, and takes the light
    /// a top does.
    pub fn lift_normals(&mut self, from: usize, by: f32) {
        for n in &mut self.n[from..] {
            *n = (Vec3::from(*n) + Vec3::Y * by)
                .normalize_or(Vec3::Y)
                .to_array();
        }
    }

    /// Colour every vertex of what has been added since `from` by `f` of
    /// where it is and which way it faces.
    pub fn recolour(&mut self, from: usize, f: impl Fn(Vec3, Vec3, [f32; 4]) -> [f32; 4]) {
        for k in from..self.p.len() {
            self.c[k] = f(Vec3::from(self.p[k]), Vec3::from(self.n[k]), self.c[k]);
        }
    }

    /// How many vertices so far.
    pub fn len(&self) -> usize {
        self.p.len()
    }

    /// Is it empty?
    pub fn is_empty(&self) -> bool {
        self.p.is_empty()
    }

    pub fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.c)
        .with_inserted_indices(Indices::U32(self.i))
    }
}

// ---------------------------------------------------------------------------
// Which form
// ---------------------------------------------------------------------------

/// What a box is drawn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Dressed stone, laid in courses, flagged on top.
    Masonry,
    /// Field stones stacked without mortar: a low wall of rock.
    DryStone,
    /// Logs stacked lengthways between posts: a fence of cordwood.
    Cordwood,
    /// A fallen trunk.
    Log,
    /// A dead tree, broken off.
    Trunk,
    /// A carved column: plinth, shaft, capital.
    Column,
    /// A standing stone.
    Menhir,
    /// A pillar of rock.
    Spire,
    /// A floating island: turf on a lump of rock.
    Island,
    /// A stepping stone: a column's drum, fallen.
    Drum,
    /// A scaffold: a deck of planks on beams and posts.
    Deck,
    /// **Basalt**: irregular hexagonal columns standing side by side, the
    /// box's top their tops -- the Waterfall (`sim::arena::waterfall`).
    Basalt,
    /// **A skyfall**: a column of water falling its whole height, spreading
    /// as it goes -- the Underfall's falls off the Shelf's edge.
    Skyfall,
    /// **A shelf of land overhead**: a lid of rock a kilometre across,
    /// hanging in the air -- the Underfall's Shelf. Seen from under: a
    /// broken rim with the light on it, an underside with relief, roots.
    Shelf,
    /// **The Underfall's lid over the Lip**, which has a rent in it: land
    /// with edges you can see from below -- turf over soil over strata, a
    /// ragged underside, roots -- and growth standing on it against the sky,
    /// all of it drawn from the rent's outline (`sim::underfall::rent`), as
    /// one mesh hung from the lid's last box. See [`lid`].
    Lid,
    /// **The Underfall's Lip**, the block of rim rock the fighters start on:
    /// turf and weathered rock with joints in it, a broken lip, a face of
    /// strata. Natural, so no ruled line; its top is exactly where the box's
    /// is under the spawn and only ever dips below it (see [`bluff`]).
    Bluff,
    /// **A heap of fallen rock** (`sim::underfall::spray::which_heap`,
    /// `debris::heap`): the Underfall's slides of broken rock, drawn as a heap of
    /// boulders and stones. See [`rubble`].
    Rubble,
    /// **A board of a giant's trunk** (`sim::underfall::columns`): a shelf of
    /// bracket fungus growing out of the bark, the spiral's climb. See [`limb`].
    Limb,
    /// **A perch at a giant's top**: a broad shelf of the same fungus. See [`limb`].
    Perch,
    /// Whatever `arenas::draw_solid` drew before there were forms: a rock,
    /// a cliff, a soft mound.
    Plain,
}

/// **Is this the box the Underfall's whole lid is drawn from?** The lid's
/// collision is a great many boxes tiled to the rent's outline
/// (`sim::underfall::layout::lid`), none of which is drawn as a box; the one
/// beyond the rent, out to the lid's end, carries the mesh.
fn is_lid(arena: ArenaId, s: &Solid) -> bool {
    use sim::underfall::layout::{SHELF_END_Z, SHELF_HALF, SHELF_TOP, SHELF_UNDER};
    if arena != ArenaId::UNDERFALL {
        return false;
    }
    let f = |v: sim::Fx| v.to_f32_for_render();
    f(s.min.y) == SHELF_UNDER as f32
        && f(s.max.y) == SHELF_TOP as f32
        && f(s.max.z) == SHELF_END_Z as f32
        && f(s.min.x) == -(SHELF_HALF as f32)
        && f(s.max.x) == SHELF_HALF as f32
}

/// **Is this the Underfall's Lip?** The one block of the place's own table
/// that is grass over rock, 260 m across (`sim::underfall::ARENA`).
fn is_lip(arena: ArenaId, s: &Solid) -> bool {
    use sim::underfall::layout::LIP_Y;
    if arena != ArenaId::UNDERFALL || s.material != Material::Grass {
        return false;
    }
    let f = |v: sim::Fx| v.to_f32_for_render();
    f(s.max.y) == LIP_Y as f32 && f(s.max.x) - f(s.min.x) == 260.0
}

/// Is this arena a jump course?
fn course(id: ArenaId) -> bool {
    (ArenaId::CLIMB_STAIR.0..=ArenaId::CLIMB_REACH.0).contains(&id.0)
        || id == ArenaId::CLIMB_WATERFALL
}

/// **Which form a box is drawn as**, from what it is made of, its size, and
/// whether it floats: one rule for every arena, so a new arena's walls come
/// out walls without anybody choosing.
pub fn form_of(arena: ArenaId, s: &Solid, hangs: bool) -> Form {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let size = Vec3::new(
        f(s.max.x) - f(s.min.x),
        f(s.max.y) - f(s.min.y),
        f(s.max.z) - f(s.min.z),
    );
    let (long, thin) = (size.x.max(size.z), size.x.min(size.z));
    let tall = size.y >= 2.5 && size.y >= 1.4 * long;
    // The Underfall's Lip is rim rock, not a block of turf.
    if is_lip(arena, s) {
        return Form::Bluff;
    }
    // The Underfall's fallen rock and the trees' boards are their own forms.
    if arena == ArenaId::UNDERFALL {
        if s.material == Material::Wood {
            if let Some(f) = limb::board_form(s) {
                return f;
            }
        } else if s.material == Material::Rock && rubble::heap_seed(s).is_some() {
            return Form::Rubble;
        }
    }
    // The Waterfall is basalt, wherever it is put down.
    if sim::arena::waterfall::part_of(s) {
        return Form::Basalt;
    }
    // A floating duel stage's islands (`sim::versus`): a lump of rock under
    // whatever its top is, as a course's are. Its hovering slabs are
    // masonry, as anywhere.
    let floats = sim::versus::of(arena).is_some_and(|st| st.pit.is_some());
    if floats && hangs && s.material != Material::Stone && size.y >= 2.0 {
        return Form::Island;
    }
    if course(arena) {
        return match s.material {
            Material::Grass | Material::Snow | Material::Wood if hangs => Form::Island,
            // Anything standing on the floor far below is a pillar of rock,
            // its top whatever it is made of.
            m if !hangs && tall && m != Material::Wood => Form::Spire,
            Material::Sand => Form::Drum,
            Material::Wood => Form::Deck,
            Material::Rock if tall => Form::Spire,
            Material::Stone => Form::Masonry,
            _ => Form::Plain,
        };
    }
    match s.material {
        Material::Stone if tall && size.y >= 6.0 && long <= 2.5 => Form::Column,
        Material::Stone if tall && long <= 2.5 => Form::Menhir,
        Material::Stone => Form::Masonry,
        Material::Rock if tall && !hangs => Form::Spire,
        // A long low run of rock: a dyke of field stones.
        Material::Rock if !hangs && size.y <= 3.5 && thin <= 2.0 && long >= 3.0 => Form::DryStone,
        Material::Wood if tall && long <= 2.5 => Form::Trunk,
        Material::Wood if size.y >= 2.0 && long >= 3.0 * thin => Form::Cordwood,
        Material::Wood if long >= 2.5 * thin && size.y <= 2.0 => Form::Log,
        Material::Wood if hangs => Form::Deck,
        // **A column of water taller than it is broad is falling**, not
        // standing: a pool is wide and shallow, so nothing but a fall ever
        // comes out this way. The Underfall's skyfalls off the Shelf's edge
        // (`sim::underfall::layout::extras`).
        Material::Water if tall => Form::Skyfall,
        // **A lid of land a long way across** (the Underfall's Shelf): a
        // slab hundreds of metres broad that hangs, not a stage's slab.
        Material::Rock if hangs && long >= 400.0 && size.y >= 20.0 => {
            if is_lid(arena, s) {
                Form::Lid
            } else {
                Form::Shelf
            }
        }
        // A slab of turf in the air, in the valley as on a course: the Sky
        // Road's islands (`sim::arena::heights`).
        Material::Grass if hangs && size.y <= 6.0 => Form::Island,
        _ => Form::Plain,
    }
}

/// A seed for a box: where it is, so the same box is the same every time.
/// **A round solid, drawn** (`sim::arena::Shape::Round`): a column of
/// faces, `radii.0` across its foot and `radii.1` across its top, `height`
/// tall, about its middle -- exactly the cone the simulation stands bodies on
/// and shoots -- with a hole `hollow` across down its middle when that is
/// above nothing. Bark ridged in alternate faces for timber, stone banded
/// every few metres. Its top is flat, where feet go.
pub fn round(radii: (f32, f32), hollow: f32, height: f32, material: Material, p: &Palette) -> Mesh {
    let (bottom, top) = radii;
    let mut kit = Kit::new();
    let r = bottom.max(top);
    let sides = ((r * 2.5) as usize).clamp(12, 64);
    let (side, cap) = match material {
        // A giant's bark is a step lighter than a sapling's: a trunk twenty
        // metres across is seen mostly from its shaded side.
        Material::Wood => {
            let bark = giant_bark(p);
            (bark, look::tint::mix(bark, p.moss(), 0.6))
        }
        Material::Rock => (p.crag(), p.moss()),
        Material::Stone => (p.of(Material::Stone), p.of(Material::Stone)),
        m => (p.of(m), p.of(m)),
    };
    let wood = material == Material::Wood;
    // Bands up the side: a few metres each, so a two-hundred-metre trunk
    // is not one stretched quad, and every other band a shade off.
    let bands = ((height / 4.0).ceil() as usize).clamp(1, 80);
    let y0 = -height * 0.5;
    let at = |k: usize, y: f32, rr: f32| {
        let a = k as f32 / sides as f32 * std::f32::consts::TAU;
        Vec3::new(a.cos() * rr, y, a.sin() * rr)
    };
    let outer = |y: f32| bottom + (top - bottom) * (y - y0) / height;
    for b in 0..bands {
        let ya = y0 + height * b as f32 / bands as f32;
        let yb = y0 + height * (b + 1) as f32 / bands as f32;
        for k in 0..sides {
            let shade = hash01(k as u32, b as u32, 17);
            let rgb = vary(side, shade, if wood { 0.16 } else { 0.06 });
            let (a0, a1) = (at(k, ya, outer(ya)), at(k + 1, ya, outer(ya)));
            let (b0, b1) = (at(k, yb, outer(yb)), at(k + 1, yb, outer(yb)));
            let mid = (a0 + a1 + b0 + b1) * 0.25;
            kit.poly(&[a0, a1, b1, b0], Vec3::new(mid.x, 0.0, mid.z), rgb);
            if hollow > 0.0 {
                let (a0, a1) = (at(k, ya, hollow), at(k + 1, ya, hollow));
                let (b0, b1) = (at(k, yb, hollow), at(k + 1, yb, hollow));
                let mid = (a0 + a1 + b0 + b1) * 0.25;
                kit.poly(
                    &[a0, a1, b1, b0],
                    Vec3::new(-mid.x, 0.0, -mid.z),
                    vary(rgb, 0.3, 0.2),
                );
            }
        }
    }
    for (y, face, rgb) in [(-y0, Vec3::Y, cap), (y0, -Vec3::Y, side)] {
        if hollow > 0.0 {
            for k in 0..sides {
                let q = [
                    at(k, y, hollow),
                    at(k + 1, y, hollow),
                    at(k + 1, y, outer(y)),
                    at(k, y, outer(y)),
                ];
                kit.poly(&q, face, rgb);
            }
        } else {
            let ring: Vec<Vec3> = (0..sides).map(|k| at(k, y, outer(y))).collect();
            kit.poly(&ring, face, rgb);
        }
    }
    kit.build()
}

/// **A giant's bark**: pale and grey, as an old redwood's is, and far
/// lighter than a sapling's (`Palette::bark`). A trunk twenty metres across is
/// seen mostly from its shaded side, where only the ambient reaches, and the
/// sapling's bark there was black (2026-10-15, the Great Wood's first
/// screenshot).
pub fn giant_bark(p: &Palette) -> [f32; 3] {
    look::tint::mix(p.of(Material::Wood), [0.80, 0.74, 0.66], 0.55)
}

/// **A mesh turned** about the upright by a solid's bearing
/// (`sim::arena::Shape::Turned`): its own length along `cos`, `sin` in the
/// floor plane, as the simulation turns it.
pub fn turn(mesh: &mut Mesh, cos: f32, sin: f32) {
    let spin = |v: &mut [f32; 3]| {
        let (x, z) = (v[0], v[2]);
        v[0] = x * cos - z * sin;
        v[2] = x * sin + z * cos;
    };
    for attr in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
        if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(vs)) =
            mesh.attribute_mut(attr)
        {
            vs.iter_mut().for_each(spin);
        }
    }
}

/// **A stone arch, drawn** (`sim::valley::dragon::arches`): one piece of
/// rock along a curve of points and radii -- the Sleeper's horn -- smoothed
/// between its points (a Catmull-Rom curve through them). Worn rather than
/// turned: its section wider than tall, as an eroded arch's is, swelling and
/// thinning in broad, slow undulations along it and round it, its feet
/// flaring where they go into the mountain; shaded smoothly, its colour the
/// mountain's crag fading to its snow on the faces that turn up. The rock
/// the simulation stands bodies on is boxes inside it (`dragon::arch_rock`),
/// hidden.
pub fn arch(points: &[(sim::V3, sim::Fx)], p: &Palette) -> Mesh {
    const PIECES: usize = 8;
    const SIDES: usize = 24;
    // Wider than tall, and how much it swells and thins, as shares of the
    // radius.
    const WIDE: f32 = 1.25;
    const TALL: f32 = 0.8;
    const SWELL: f32 = 0.12;
    // How far along from either end its feet flare, and by how much.
    const FOOT: f32 = 0.18;
    const FLARE: f32 = 0.7;
    let f = |v: sim::Fx| v.to_f32_for_render();
    let pts: Vec<(Vec3, f32)> = points
        .iter()
        .map(|(v, r)| (Vec3::new(f(v.x), f(v.y), f(v.z)), f(*r)))
        .collect();
    let mut curve = Vec::new();
    for i in 0..pts.len().saturating_sub(1) {
        let p0 = pts[i.saturating_sub(1)].0;
        let (p1, r1) = pts[i];
        let (p2, r2) = pts[i + 1];
        let p3 = pts[(i + 2).min(pts.len() - 1)].0;
        for k in 0..PIECES {
            let t = k as f32 / PIECES as f32;
            let (t2, t3) = (t * t, t * t * t);
            let at = 0.5
                * ((2.0 * p1)
                    + (p2 - p0) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3);
            curve.push((at, r1 + (r2 - r1) * t));
        }
    }
    if let Some(&last) = pts.last() {
        curve.push(last);
    }
    let n = curve.len();
    if n < 2 {
        return Kit::new().build();
    }
    // Each ring of the stone: its points round the curve there, and which
    // way the stone faces at each.
    let rings: Vec<Vec<(Vec3, Vec3)>> = (0..n)
        .map(|i| {
            let (at, r) = curve[i];
            let ahead = curve[(i + 1).min(n - 1)].0 - curve[i.saturating_sub(1)].0;
            let along = ahead.normalize_or(Vec3::Z);
            let side = along.cross(Vec3::Y).normalize_or(Vec3::X);
            let up = side.cross(along).normalize_or(Vec3::Y);
            let u = i as f32 / (n - 1) as f32;
            let foot = (1.0 - u.min(1.0 - u) / FOOT).max(0.0);
            let r = r * (1.0 + FLARE * foot * foot);
            (0..SIDES)
                .map(|k| {
                    let a = std::f32::consts::TAU * k as f32 / SIDES as f32;
                    // Broad, slow undulations, never a facet's worth.
                    let swell = 1.0
                        + SWELL
                            * (0.6 * (2.0 * a + 7.0 * u).sin()
                                + 0.4 * (3.0 * a - 11.0 * u + 1.3).sin());
                    let (c, s) = (a.cos(), a.sin());
                    let at = at + (side * c * WIDE + up * s * TALL) * r * swell;
                    // The ellipse's own normal: across it as wide, up as tall.
                    let normal = (side * c / WIDE + up * s / TALL).normalize_or(up);
                    (at, normal)
                })
                .collect()
        })
        .collect();
    let rock = look::tint::mix(p.crag(), p.of(Material::Rock), 0.5);
    let snow = p.of(Material::Snow);
    let colour = |normal: Vec3| {
        let t = ((normal.y - 0.55) / 0.35).clamp(0.0, 1.0);
        look::tint::mix(rock, snow, t * t * (3.0 - 2.0 * t))
    };
    let mut kit = Kit::new();
    for i in 0..n - 1 {
        for k in 0..SIDES {
            let k1 = (k + 1) % SIDES;
            let corners = [rings[i][k], rings[i][k1], rings[i + 1][k1], rings[i + 1][k]];
            let pts = corners.map(|c| c.0);
            let normals = corners.map(|c| c.1);
            let colours = normals.map(colour);
            kit.smooth_poly(&pts, &normals, &colours);
        }
    }
    kit.build()
}

pub fn seed_of(centre: Vec3, size: Vec3) -> u32 {
    (centre.x * 7.0 + centre.z * 13.0 + size.y * 3.0) as i32 as u32
}

/// **The form, built**: a mesh in the box's own coordinates, or `None` for
/// [`Form::Plain`], which `arenas::draw_solid` draws as it always has.
///
/// `near` is how closely it will be seen: a form far from the camera keeps
/// its colours, block by block, and loses relief nobody could see -- a block
/// five centimetres proud of its wall is under a pixel past fifty metres
/// (`crate::stream` decides which, by distance).
///
/// The second mesh, if there is one, is **relief that casts no shadow**:
/// the blocks of a wall, standing a few centimetres proud of a core that
/// casts the wall's shadow as well as they would. Ten triangles a block in
/// four shadow cascades was most of what the shadow passes drew in the
/// town; the core is twelve.
pub fn build_parts(
    form: Form,
    size: Vec3,
    seed: u32,
    material: Material,
    p: &Palette,
    near: bool,
) -> Option<(Mesh, Option<Mesh>)> {
    build_all(form, size, seed, material, p, near).map(|(body, relief, _)| (body, relief))
}

/// [`build_parts`], and the lid's third mesh: what is seen only from above it
/// (`summit::OnTheLid`).
pub fn build_all(
    form: Form,
    size: Vec3,
    seed: u32,
    material: Material,
    p: &Palette,
    near: bool,
) -> Option<(Mesh, Option<Mesh>, Option<Mesh>)> {
    let mut kit = Kit::new();
    let mut relief = Kit::new();
    let mut above = Kit::new();
    match form {
        Form::Masonry => masonry(&mut kit, &mut relief, size, seed, p, near),
        Form::DryStone => dry_stone(&mut kit, size, seed, p),
        Form::Cordwood => cordwood(&mut kit, size, seed, p),
        Form::Log => log(&mut kit, size, seed, p),
        Form::Trunk => trunk(&mut kit, size, seed, p),
        Form::Column => column(&mut kit, size, seed, p),
        Form::Menhir => menhir(&mut kit, size, seed, p),
        Form::Spire => spire(&mut kit, size, seed, material, p),
        Form::Island => island(&mut kit, size, seed, material, p),
        Form::Drum => drum(&mut kit, size, seed, material, p),
        Form::Deck => deck(&mut kit, size, seed, p),
        Form::Basalt => basalt(&mut kit, size, seed, material, p),
        Form::Skyfall => skyfall(&mut kit, size, seed, p),
        Form::Shelf => shelf(&mut kit, size, seed, p),
        Form::Lid => lid::lid(&mut kit, &mut relief, &mut above, size, seed, p),
        Form::Rubble => rubble::rubble(&mut kit, size, seed, p, near),
        Form::Limb => limb::shelf(&mut kit, size, seed, false, p, near),
        Form::Perch => limb::shelf(&mut kit, size, seed, true, p, near),
        // Whole, with its own normals and no settling at its foot.
        Form::Bluff => return Some((bluff::bluff(size, seed, p), None, None)),
        Form::Plain => return None,
    }
    let (floor, reach) = (-size.y * 0.5, 0.6_f32.min(size.y * 0.5));
    kit.settle(floor, reach, 0.3);
    relief.settle(floor, reach, 0.3);
    let mut mesh = kit.build();
    // Stone as it was found is brushed loosely and coloured by how it bends,
    // as the land is; dressed stone and timber keep the ruled stroke.
    if matches!(
        form,
        Form::DryStone | Form::Menhir | Form::Spire | Form::Island | Form::Basalt
    ) {
        crate::shapes::lay_natural(&mut mesh, crate::shapes::NATURAL_STONE);
        crate::shapes::lay_bend(&mut mesh);
    }
    Some((
        mesh,
        (!relief.is_empty()).then(|| relief.build()),
        (!above.is_empty()).then(|| above.build()),
    ))
}

// ---------------------------------------------------------------------------
// The forms
// ---------------------------------------------------------------------------

/// The four upright faces of a box: its outward normal, the axis it runs
/// along, and its length along it.
fn faces(size: Vec3) -> [(Vec3, Vec3, f32); 4] {
    [
        (Vec3::X, Vec3::Z, size.z),
        (Vec3::NEG_X, Vec3::Z, size.z),
        (Vec3::Z, Vec3::X, size.x),
        (Vec3::NEG_Z, Vec3::X, size.x),
    ]
}

/// **Dressed stone**: a core of mortar, every upright face laid in courses
/// of blocks a little proud of it, the top flagged. Blocks grow with the
/// face, so a wall of fifty metres is not ten thousand stones.
///
/// Seen from afar (`near` false) each block is only its face, flush with the
/// box: the same courses in the same colours, two triangles a block rather
/// than ten.
fn masonry(kit: &mut Kit, relief: &mut Kit, size: Vec3, seed: u32, p: &Palette, near: bool) {
    let half = size * 0.5;
    let skin = 0.05f32.min(size.min_element() * 0.2);
    let stone = p.of(Material::Stone);
    let mortar = p.mortar();
    let moss = p.moss();
    kit.cube(
        -half + Vec3::new(skin, 0.0, skin),
        half - Vec3::splat(skin),
        mortar,
        mortar,
    );
    let joint = 0.03;
    let course = (size.y / 28.0).max(0.34);
    for (fi, (out, along, length)) in faces(size).into_iter().enumerate() {
        let depth = (out * half).abs().max_element();
        let unit = (length / 36.0).max(0.55);
        let mut y = -half.y;
        let mut row = 0u32;
        while y < half.y - 0.02 {
            let h = (course * (0.8 + 0.45 * hash01(seed, row, 1 + fi as u32 * 7))).min(half.y - y);
            let mut a = -length * 0.5;
            let mut k = 0u32;
            // Each course starts a part-block in, so joints never line up.
            let shift = unit * hash01(seed, row, 3);
            let mut first = true;
            while a < length * 0.5 - 0.01 {
                let w = if first {
                    shift.max(0.2)
                } else {
                    unit * (0.7 + 0.7 * hash01(seed ^ row, k, 5 + fi as u32))
                };
                first = false;
                let b = (a + w).min(length * 0.5);
                let r = hash01(seed.wrapping_add(fi as u32 * 131), row * 97 + k, 9);
                let proud = skin * (0.55 + 0.45 * r);
                let lo_a = a + if a > -length * 0.5 + 0.001 {
                    joint
                } else {
                    0.0
                };
                if b - lo_a < 0.05 {
                    a = b;
                    k += 1;
                    continue;
                }
                let lo = out * (depth - proud) + along * lo_a + Vec3::Y * (y + joint * 0.5);
                let hi = out * depth + along * b + Vec3::Y * (y + h - joint * 0.5);
                let col = vary(stone, r, 0.10);
                // Old stone near the top greens over.
                let top_col = if y + h > half.y - 0.05 && r > 0.6 {
                    look::tint::mix(col, moss, 0.5)
                } else {
                    col
                };
                if near {
                    relief.cube_against(lo.min(hi), lo.max(hi), col, top_col, -out);
                } else {
                    let (y0, y1) = (lo.y, hi.y);
                    let face = out * depth;
                    let (a0, a1) = (along * lo_a, along * b);
                    relief.poly(
                        &[
                            face + a0 + Vec3::Y * y0,
                            face + a1 + Vec3::Y * y0,
                            face + a1 + Vec3::Y * y1,
                            face + a0 + Vec3::Y * y1,
                        ],
                        out,
                        col,
                    );
                }
                a = b;
                k += 1;
            }
            y += h;
            row += 1;
        }
    }
    // The top: flags, a hair under the box's top at the joints and level
    // with it on the stones.
    let unit = (size.x.max(size.z) / 24.0).clamp(0.6, 1.6);
    let nx = ((size.x / unit).ceil() as u32).max(1);
    let nz = ((size.z / unit).ceil() as u32).max(1);
    for j in 0..nz {
        for i in 0..nx {
            let x0 = -half.x + size.x * i as f32 / nx as f32;
            let x1 = -half.x + size.x * (i + 1) as f32 / nx as f32;
            let z0 = -half.z + size.z * j as f32 / nz as f32;
            let z1 = -half.z + size.z * (j + 1) as f32 / nz as f32;
            let r = hash01(seed, i * 131 + j, 21);
            let col = vary(stone, r, 0.08);
            let col = if r > 0.85 {
                look::tint::mix(col, moss, 0.35)
            } else {
                col
            };
            let (lo, hi) = (
                Vec3::new(x0 + joint * 0.5, half.y - skin, z0 + joint * 0.5),
                Vec3::new(x1 - joint * 0.5, half.y, z1 - joint * 0.5),
            );
            if near {
                relief.cube_against(lo, hi, col, col, Vec3::NEG_Y);
            } else {
                relief.poly(
                    &[
                        Vec3::new(lo.x, hi.y, lo.z),
                        Vec3::new(hi.x, hi.y, lo.z),
                        Vec3::new(hi.x, hi.y, hi.z),
                        Vec3::new(lo.x, hi.y, hi.z),
                    ],
                    Vec3::Y,
                    col,
                );
            }
        }
    }
}

/// **A dry-stone dyke**: field stones piled the length of the wall, each
/// through its thickness, the top course flat where it is stood on.
fn dry_stone(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    let half = size * 0.5;
    let rock = p.of(Material::Rock);
    let moss = p.moss();
    let along_x = size.x >= size.z;
    let (length, thick) = if along_x {
        (size.x, size.z)
    } else {
        (size.z, size.x)
    };
    // A dark core, for the gaps between stones.
    let core = vary(rock, 0.0, 0.25);
    kit.cube(
        -half + Vec3::new(0.12, 0.0, 0.12).min(half * 0.5),
        half - Vec3::new(0.12, 0.05, 0.12).min(half * 0.5),
        core,
        core,
    );
    let rows = ((size.y / 0.5).round() as u32).max(1);
    let h = size.y / rows as f32;
    for row in 0..rows {
        let mut a = -length * 0.5;
        let mut k = 0u32;
        while a < length * 0.5 - 0.05 {
            let w = (0.55 + 0.6 * hash01(seed, row * 211 + k, 2)).min(length * 0.5 - a);
            let r = hash01(seed, row * 211 + k, 4);
            let top = row + 1 == rows;
            let sz = if along_x {
                Vec3::new(w, h * (1.0 + 0.2 * r), thick)
            } else {
                Vec3::new(thick, h * (1.0 + 0.2 * r), w)
            };
            let sz = sz.min(size);
            let mut y = -half.y + h * row as f32 + sz.y * 0.5;
            if top {
                y = half.y - sz.y * 0.5;
            }
            let c = a + w * 0.5;
            let at = if along_x {
                Vec3::new(c, y, 0.0)
            } else {
                Vec3::new(0.0, y, c)
            };
            let stone = crate::shapes::rock(sz, seed ^ (row * 7919 + k), None);
            let col = vary(rock, r, 0.14);
            let col = if top && r > 0.45 {
                look::tint::mix(col, moss, 0.45)
            } else {
                col
            };
            kit.mesh(&stone, Transform::from_translation(at), col);
            a += w;
            k += 1;
        }
    }
}

/// **A cordwood fence**: logs laid lengthways in rows, staggered, between
/// posts; the top row level with the box's top, where it is a ledge.
fn cordwood(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    let half = size * 0.5;
    let wood = p.of(Material::Wood);
    let bark = p.bark();
    let along_x = size.x >= size.z;
    let (length, thick) = if along_x {
        (size.x, size.z)
    } else {
        (size.z, size.x)
    };
    let dir = if along_x { Vec3::X } else { Vec3::Z };
    let across = if along_x { Vec3::Z } else { Vec3::X };
    // The dark between the logs.
    kit.cube(
        -half + Vec3::new(0.15, 0.0, 0.15).min(half * 0.5),
        half - Vec3::new(0.15, 0.1, 0.15).min(half * 0.5),
        vary(bark, 0.0, 0.3),
        bark,
    );
    let r = 0.22f32.min(thick * 0.25).min(size.y * 0.25);
    let rows = ((size.y / (2.0 * r)).floor() as u32).max(1);
    let cols = ((thick / (2.0 * r)).floor() as u32).max(1);
    let span = 3.2f32;
    for row in 0..rows {
        let y = half.y - r - row as f32 * (size.y - 2.0 * r) / (rows.max(2) - 1) as f32;
        for col in 0..cols {
            let off = -thick * 0.5 + r + col as f32 * (thick - 2.0 * r) / (cols.max(2) - 1) as f32;
            let off = if cols == 1 { 0.0 } else { off };
            let mut a = -length * 0.5 + span * hash01(seed, row * 31 + col, 1) * 0.6;
            let mut first = true;
            let mut k = 0;
            while a < length * 0.5 - 0.05 {
                let start = if first { -length * 0.5 } else { a };
                first = false;
                let end = (a + span * (0.8 + 0.4 * hash01(seed, row * 31 + col + k * 7, 2)))
                    .min(length * 0.5);
                let rr = r * (0.85 + 0.15 * hash01(seed, row + k * 13, col + 3));
                let shade = vary(bark, hash01(seed, row * 5 + k, col + 9), 0.18);
                kit.tube(
                    dir * start + across * off + Vec3::Y * y,
                    dir * end + across * off + Vec3::Y * y,
                    rr,
                    rr,
                    7,
                    shade,
                    Some(vary(wood, hash01(seed, k, row), 0.12)),
                );
                a = end;
                k += 1;
            }
        }
    }
    // Posts, both faces, every few metres.
    let posts = ((length / 3.5).round() as u32).max(1);
    for k in 0..=posts {
        let a = -length * 0.5 + length * k as f32 / posts as f32;
        // A wall shorter than two posts' 0.32 m would cross the bounds and panic.
        let room = (length * 0.5 - 0.16).max(0.0);
        let a = a.clamp(-room, room);
        for side in [-1.0f32, 1.0] {
            let at = dir * a + across * side * (thick * 0.5 - 0.15);
            kit.tube(
                at - Vec3::Y * half.y,
                at + Vec3::Y * (half.y - 0.02),
                0.15,
                0.13,
                6,
                vary(bark, 0.2, 0.1),
                Some(wood),
            );
        }
    }
}

/// **How many round things lie across** a section `long` by `short`, so that
/// each one's is about as wide as it is deep: never worse than 1.5 to 1
/// (`tests::a_round_form_keeps_a_round_section`).
pub(crate) fn logs_across(long: f32, short: f32) -> usize {
    let r = long / short.max(1e-3);
    if r <= 1.5 {
        1
    } else {
        (r.round() as usize).clamp(2, 40)
    }
}

/// Is a log's box so broad and flat that it is a deck of split logs?
fn is_split(size: Vec3) -> bool {
    size.x.min(size.z) > 1.5 * size.y
}

/// **Where a fallen log's box is drawn as logs**: the middle of each and its
/// size. One, where the box's section is near square; a row of split logs,
/// each flat on top and half round under, where it is broad and flat (so its
/// top is the box's, all over); a stack where it is tall and thin.
fn log_places(size: Vec3) -> Vec<(Vec3, Vec3)> {
    let along_x = size.x >= size.z;
    let thick = if along_x { size.z } else { size.x };
    let across = if along_x { Vec3::Z } else { Vec3::X };
    let (axis, step, n) = if thick >= size.y {
        // A split log is half as deep as it is wide.
        let n = if is_split(size) {
            ((thick / (2.0 * size.y)).round() as usize).clamp(1, 40)
        } else {
            1
        };
        (across, thick, n)
    } else {
        (Vec3::Y, size.y, logs_across(size.y, thick))
    };
    let each = step / n as f32;
    (0..n)
        .map(|i| {
            let at = axis * (each * (i as f32 + 0.5) - step * 0.5);
            let mut own = size;
            if axis.y > 0.5 {
                own.y = each;
            } else if along_x {
                own.z = each;
            } else {
                own.x = each;
            }
            (at, own)
        })
        .collect()
}

/// Logs in a log's box. **The Underfall's alone keep to [`log_places`]** (its
/// height tone is what no other place has): the rule changes the decks and logs
/// of versus stages, and there the light came through a deck's seams, so
/// elsewhere a log is still one, fitted to its box.
fn log(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    if p.height_tone <= 0.0 {
        return one_log(kit, size, seed, p, true);
    }
    for (i, (at, own)) in log_places(size).into_iter().enumerate() {
        let from = kit.len();
        let seed = seed.wrapping_add(i as u32 * 7919);
        if is_split(size) {
            split_log(kit, own, seed, p);
        } else {
            // Stacked, none has room over it for a branch or a root.
            one_log(kit, own, seed, p, own.y >= size.y);
        }
        for v in &mut kit.p[from..] {
            *v = (Vec3::from(*v) + at).to_array();
        }
    }
}

/// **A fallen trunk**: a log along the box's length, its section fitted to a
/// size [`log_places`] keeps near round, with its sawn or broken ends, a root plate
/// at one of them, and a few branch stubs.
fn one_log(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette, stubs: bool) {
    let half = size * 0.5;
    let bark = p.bark();
    let wood = p.of(Material::Wood);
    let along_x = size.x >= size.z;
    let (length, thick) = if along_x {
        (size.x, size.z)
    } else {
        (size.z, size.x)
    };
    let dir = if along_x { Vec3::X } else { Vec3::Z };
    let across = if along_x { Vec3::Z } else { Vec3::X };
    let (rw, rh) = (thick * 0.5, half.y);
    let sides = 10;
    let rings = ((length / 0.8).ceil() as usize).max(2);
    // The trunk, ring by ring, its section an ellipse that fits the box,
    // narrowing a little from the root end.
    let at = |t: f32, k: usize| {
        let a = std::f32::consts::TAU * k as f32 / sides as f32;
        let taper = 1.0 - 0.12 * t;
        let lump = 1.0 - 0.06 * hash01(seed, (t * 50.0) as u32, k as u32);
        dir * (-length * 0.5 + length * t)
            + across * a.cos() * rw * taper * lump
            + Vec3::Y * a.sin() * rh * taper * lump
    };
    for j in 0..rings {
        let (t0, t1) = (j as f32 / rings as f32, (j + 1) as f32 / rings as f32);
        for k in 0..sides {
            let quad = [at(t0, k), at(t0, k + 1), at(t1, k + 1), at(t1, k)];
            let mid = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25;
            let out = mid - dir * mid.dot(dir);
            let col = vary(bark, hash01(seed, j as u32, k as u32), 0.16);
            // The top of a log lying out greens over.
            let col = if out.y > 0.5 * rh && hash01(seed, j as u32, 77) > 0.5 {
                look::tint::mix(col, p.moss(), 0.4)
            } else {
                col
            };
            kit.poly(&quad, out, col);
        }
    }
    for (t, out) in [(0.0f32, -dir), (1.0, dir)] {
        let pts: Vec<Vec3> = (0..sides).map(|k| at(t, k)).collect();
        kit.poly(&pts, out, wood);
    }
    // A root plate at the near end: stubs of root reaching out, inside the
    // box.
    if !stubs {
        return;
    }
    for k in 0..6u32 {
        let a = std::f32::consts::TAU * k as f32 / 6.0 + hash01(seed, k, 3);
        let from = dir * (-length * 0.5 + 0.2);
        let reach = Vec3::new(0.0, a.sin() * rh * 0.92, 0.0) + across * a.cos() * rw * 0.92;
        kit.tube(from, from + reach - dir * 0.15, 0.09, 0.04, 5, bark, None);
    }
    // Stubs of branches, up and out, short enough to stay in.
    for k in 0..3u32 {
        let t = 0.3 + 0.5 * hash01(seed, k, 11);
        let from = dir * (-length * 0.5 + length * t) + Vec3::Y * rh * 0.6;
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let to = from + across * side * rw * 0.3 + Vec3::Y * rh * 0.35;
        kit.tube(from, to, 0.08, 0.05, 5, bark, Some(wood));
    }
}

/// **A log split down its middle and laid flat side up**: its top the box's
/// top, its belly half round, sawn at both ends.
fn split_log(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    let half = size * 0.5;
    let bark = p.bark();
    let wood = p.of(Material::Wood);
    let along_x = size.x >= size.z;
    let (length, thick) = if along_x {
        (size.x, size.z)
    } else {
        (size.z, size.x)
    };
    let dir = if along_x { Vec3::X } else { Vec3::Z };
    let across = if along_x { Vec3::Z } else { Vec3::X };
    const SIDES: usize = 6;
    let rings = ((length / 2.0).ceil() as usize).clamp(1, 24);
    let at = |t: f32, k: usize| {
        let a = std::f32::consts::PI * k as f32 / SIDES as f32;
        // Full width at the top, where it is walked; lumpy under.
        let lump = if k == 0 || k == SIDES {
            1.0
        } else {
            1.0 - 0.08 * hash01(seed, (t * 50.0) as u32, k as u32)
        };
        dir * (-length * 0.5 + length * t)
            + across * a.cos() * thick * 0.49 * lump
            + Vec3::Y * (half.y - a.sin() * size.y * lump)
    };
    for j in 0..rings {
        let (t0, t1) = (j as f32 / rings as f32, (j + 1) as f32 / rings as f32);
        for k in 0..SIDES {
            let quad = [at(t0, k), at(t0, k + 1), at(t1, k + 1), at(t1, k)];
            let mid = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25;
            let out = mid - dir * mid.dot(dir) - Vec3::Y * half.y;
            kit.poly(
                &quad,
                out,
                vary(bark, hash01(seed, j as u32, k as u32), 0.16),
            );
        }
        let top = [at(t0, 0), at(t0, SIDES), at(t1, SIDES), at(t1, 0)];
        let worn = vary(wood, hash01(seed, j as u32, 91), 0.12);
        kit.poly(&top, Vec3::Y, worn);
    }
    for (t, out) in [(0.0f32, -dir), (1.0, dir)] {
        let pts: Vec<Vec3> = (0..=SIDES).map(|k| at(t, k)).collect();
        kit.poly(&pts, out, vary(wood, 0.8, 0.15));
    }
}

/// **A cart's wheel stood on its rim** (`sim::underfall::cart_trail`), inside
/// its thin box: an iron-dark rim of eight lengths, its spokes and its hub.
pub fn wheel(size: Vec3, p: &Palette) -> Mesh {
    let mut kit = Kit::new();
    let across_x = size.x >= size.z;
    let (broad, thin) = if across_x {
        (size.x, size.z)
    } else {
        (size.z, size.x)
    };
    let dir = if across_x { Vec3::X } else { Vec3::Z };
    let r = thin * 0.5;
    let (a, b) = (broad * 0.5 - r, size.y * 0.5 - r);
    let at = |k: usize| {
        let t = std::f32::consts::TAU * k as f32 / 10.0;
        dir * a * t.cos() + Vec3::Y * b * t.sin()
    };
    let rim = vary(p.bark(), 0.7, 0.3);
    let wood = p.of(Material::Wood);
    for k in 0..10 {
        kit.tube(at(k), at(k + 1), r, r, 6, rim, Some(rim));
        if k % 2 == 0 {
            kit.tube(Vec3::ZERO, at(k), r * 0.55, r * 0.45, 5, wood, None);
        }
    }
    let side = if across_x { Vec3::Z } else { Vec3::X };
    kit.tube(-side * r, side * r, r * 2.2, r * 2.2, 8, rim, Some(wood));
    kit.build()
}

/// **A dead trunk**, broken off: tapering, its foot flared into roots, its
/// top a jagged break round a flat heart -- since its top is somewhere to
/// stand.
fn trunk(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    let half = size * 0.5;
    let bark = p.bark();
    let wood = p.of(Material::Wood);
    let r0 = half.x.min(half.z);
    let sides = 11;
    let rings = 8;
    let at = |t: f32, k: usize| -> Vec3 {
        let a = std::f32::consts::TAU * k as f32 / sides as f32;
        // Flared at the foot, tapering, ridged.
        let flare = 1.0 + 0.0 * t;
        let r = r0 * (0.68 + 0.32 * (1.0 - t).powi(6)) * flare * (1.0 - 0.18 * t);
        let ridge = 1.0 - 0.08 * ((k % 2) as f32);
        let jag = if t >= 1.0 {
            0.15 + 0.55 * hash01(seed, k as u32, 1)
        } else {
            0.0
        };
        Vec3::new(
            a.cos() * r * ridge,
            -half.y + size.y * t - jag,
            a.sin() * r * ridge,
        )
    };
    for j in 0..rings {
        let (t0, t1) = (j as f32 / rings as f32, (j + 1) as f32 / rings as f32);
        for k in 0..sides {
            let quad = [at(t0, k), at(t0, k + 1), at(t1, k + 1), at(t1, k)];
            let mid = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25;
            let col = vary(bark, hash01(seed, j, k as u32), 0.14);
            kit.poly(&quad, Vec3::new(mid.x, 0.0, mid.z), col);
        }
    }
    // The break: the jagged rim down to a flat heart at the box's top.
    let heart = r0 * 0.45;
    for k in 0..sides {
        let (a0, a1) = (at(1.0, k), at(1.0, k + 1));
        let ang = |k: usize| std::f32::consts::TAU * k as f32 / sides as f32;
        let h0 = Vec3::new(ang(k).cos() * heart, half.y, ang(k).sin() * heart);
        let h1 = Vec3::new(ang(k + 1).cos() * heart, half.y, ang(k + 1).sin() * heart);
        kit.poly(
            &[a0, a1, h1, h0],
            Vec3::Y,
            vary(wood, hash01(seed, k as u32, 5), 0.1),
        );
    }
    let hearts: Vec<Vec3> = (0..sides)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / sides as f32;
            Vec3::new(a.cos() * heart, half.y, a.sin() * heart)
        })
        .collect();
    kit.poly(&hearts, Vec3::Y, wood);
}

/// **A carved column**: a square plinth, a fluted shaft, a capital under a
/// square abacus at the box's top. Weathered: the stones of the shaft vary,
/// and moss climbs its foot.
fn column(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    let half = size * 0.5;
    let stone = p.of(Material::Stone);
    let w = half.x.min(half.z);
    let plinth = 0.45f32.min(size.y * 0.1);
    kit.cube(
        Vec3::new(-half.x, -half.y, -half.z),
        Vec3::new(half.x, -half.y + plinth, half.z),
        vary(stone, 0.4, 0.1),
        stone,
    );
    kit.cube(
        Vec3::new(-half.x * 0.86, -half.y + plinth, -half.z * 0.86),
        Vec3::new(half.x * 0.86, -half.y + plinth + 0.18, half.z * 0.86),
        vary(stone, 0.6, 0.1),
        stone,
    );
    let abacus = 0.3f32.min(size.y * 0.06);
    let top = half.y - abacus;
    let neck = top - 0.35;
    let foot = -half.y + plinth + 0.18;
    // The shaft, in drums.
    let drums = ((neck - foot) / 1.1).round().max(1.0) as u32;
    for d in 0..drums {
        let y0 = foot + (neck - foot) * d as f32 / drums as f32;
        let y1 = foot + (neck - foot) * (d + 1) as f32 / drums as f32;
        let r = w * 0.66;
        let col = vary(stone, hash01(seed, d, 3), 0.09);
        let col = if d == 0 {
            look::tint::mix(col, p.moss(), 0.35)
        } else {
            col
        };
        // Fluted: sixteen faces, every other one set back.
        let sides = 16;
        for k in 0..sides {
            let a0 = std::f32::consts::TAU * k as f32 / sides as f32;
            let a1 = std::f32::consts::TAU * (k + 1) as f32 / sides as f32;
            let rr = if k % 2 == 0 { r } else { r * 0.93 };
            let pt = |a: f32, y: f32, taper: f32| {
                Vec3::new(a.cos() * rr * taper, y, a.sin() * rr * taper)
            };
            let t0 = 1.0 - 0.06 * (y0 - foot) / (neck - foot);
            let t1 = 1.0 - 0.06 * (y1 - foot) / (neck - foot);
            let quad = [
                pt(a0, y0, t0),
                pt(a1, y0, t0),
                pt(a1, y1 - 0.02, t1),
                pt(a0, y1 - 0.02, t1),
            ];
            let mid = (quad[0] + quad[2]) * 0.5;
            kit.poly(&quad, Vec3::new(mid.x, 0.0, mid.z), col);
        }
    }
    // The capital: a flaring echinus, then the abacus flush with the top.
    kit.tube(
        Vec3::Y * neck,
        Vec3::Y * top,
        w * 0.62,
        w * 0.92,
        16,
        vary(stone, 0.7, 0.08),
        Some(stone),
    );
    kit.cube(
        Vec3::new(-half.x, top, -half.z),
        Vec3::new(half.x, half.y, half.z),
        vary(stone, 0.55, 0.08),
        vary(stone, 0.5, 0.05),
    );
}

/// **A standing stone**: a pillar of grey stone, rough, with a carved band
/// round it two-thirds up -- somebody set it there.
fn menhir(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    let stone = vary(p.of(Material::Stone), 0.35, 0.1);
    let m = unit_column(seed, size);
    let from = kit.len();
    kit.mesh(&m, Transform::IDENTITY, stone);
    let band = size.y * 0.16;
    let mortar = p.mortar();
    let moss = p.moss();
    kit.recolour(from, |pos, n, c| {
        let t = pos.y / size.y;
        if (t - band / size.y).abs() < 0.035 && n.y.abs() < 0.6 {
            lin(mortar)
        } else if t < -0.35 && n.y.abs() < 0.8 {
            let m = lin(moss);
            [
                c[0] * 0.5 + m[0] * 0.5,
                c[1] * 0.5 + m[1] * 0.5,
                c[2] * 0.5 + m[2] * 0.5,
                1.0,
            ]
        } else {
            c
        }
    });
}

/// `shapes::rock_column`, stretched to a box.
fn unit_column(seed: u32, size: Vec3) -> Mesh {
    let mut m = crate::shapes::rock_column(seed);
    if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(ps)) =
        m.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for q in ps.iter_mut() {
            *q = [q[0] * size.x, q[1] * size.y, q[2] * size.z];
        }
    }
    if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(ns)) =
        m.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
    {
        for n in ns.iter_mut() {
            let v = Vec3::new(n[0] / size.x, n[1] / size.y, n[2] / size.z).normalize_or(Vec3::Y);
            *n = v.to_array();
        }
    }
    m
}

/// **A pillar of rock**: a crag, banded -- grey rock, a little lighter in
/// layers, grass or snow on its top if that is what its top is.
fn spire(kit: &mut Kit, size: Vec3, seed: u32, material: Material, p: &Palette) {
    let rock = p.crag();
    let m = unit_column(seed, size);
    let from = kit.len();
    kit.mesh(&m, Transform::IDENTITY, rock);
    let top = p.of(material);
    let moss = p.moss();
    let half = size.y * 0.5;
    kit.recolour(from, |pos, n, c| {
        if n.y > 0.7 && pos.y > half - 0.05 {
            lin(top)
        } else {
            // Strata: lighter and darker layers up the face.
            let layer = ((pos.y * 0.7 + seed as f32 * 0.01).sin() * 0.5 + 0.5) * 0.14 + 0.93;
            let k = if n.y > 0.35 { 0.0 } else { 1.0 };
            let c = [c[0] * layer, c[1] * layer, c[2] * layer, 1.0];
            if k == 0.0 {
                let m = lin(moss);
                [
                    c[0] * 0.4 + m[0] * 0.6,
                    c[1] * 0.4 + m[1] * 0.6,
                    c[2] * 0.4 + m[2] * 0.6,
                    1.0,
                ]
            } else {
                c
            }
        }
    });
}

/// **A floating island**: a slab of turf (or snow) flat at the box's top
/// with a lip of soil, over a lump of rock tapering away beneath it, and a
/// few roots hanging out of the bottom.
fn island(kit: &mut Kit, size: Vec3, seed: u32, material: Material, p: &Palette) {
    let half = size * 0.5;
    let top = p.of(material);
    let soil = p.soil();
    let rock = p.of(Material::Rock);
    let spokes = 20usize;
    let rings = 6usize;
    let s = seed as f32 * 0.013;
    // The footprint at angle `a`: a rounded square, pulled in a little by
    // noise, so the island's edge is not a box's.
    let rim = |a: f32, k: f32| -> Vec3 {
        let (sa, ca) = a.sin_cos();
        let e = 0.45;
        let sx = ca.signum() * ca.abs().powf(e);
        let sz = sa.signum() * sa.abs().powf(e);
        let wob = 1.0 - 0.07 * (0.5 + 0.5 * ((a * 3.0 + s).sin() * (a * 5.0 - s).cos()));
        Vec3::new(sx * half.x * wob * k, 0.0, sz * half.z * wob * k)
    };
    // Profile, top down: the turf (0..turf), then the rock tapering to a
    // rounded point a little above the box's bottom.
    let turf = 0.35f32.min(size.y * 0.25);
    let profile = |j: usize| -> (f32, f32) {
        if j == 0 {
            (half.y, 1.0)
        } else if j == 1 {
            (half.y - turf, 0.98)
        } else {
            let t = (j - 1) as f32 / (rings - 1) as f32;
            let y = half.y - turf - (size.y - turf) * t;
            let k = (1.0 - t * t).max(0.0).sqrt() * 0.92 + 0.06;
            (y, k)
        }
    };
    let point = |j: usize, i: usize| -> Vec3 {
        let a = std::f32::consts::TAU * i as f32 / spokes as f32;
        let (y, k) = profile(j);
        let lump = if j >= 2 {
            1.0 - 0.18 * hash01(seed, (j * 31 + i) as u32, 3)
        } else {
            1.0
        };
        rim(a, k * lump) + Vec3::Y * y
    };
    for j in 0..rings {
        for i in 0..spokes {
            let quad = [
                point(j, i),
                point(j, i + 1),
                point(j + 1, i + 1),
                point(j + 1, i),
            ];
            let mid = (quad[0] + quad[2]) * 0.5;
            let col = if j == 0 {
                soil
            } else {
                vary(rock, hash01(seed, (j * 31 + i) as u32, 7), 0.12)
            };
            kit.poly(&quad, Vec3::new(mid.x, -0.3, mid.z), col);
        }
    }
    // The top, flat: turf or snow -- or, for the nest, a deck of planks laid
    // over the rock, its edge the island's.
    let pts: Vec<Vec3> = (0..spokes).map(|i| point(0, i)).collect();
    if material == Material::Wood {
        kit.poly(&pts, Vec3::Y, p.soil());
        let n = ((size.z / 0.45).floor() as u32).max(2);
        for k in 0..n {
            let z0 = -half.z * 0.86 + size.z * 0.86 * k as f32 / n as f32;
            let z1 = z0 + size.z * 0.86 / n as f32 - 0.04;
            let c = vary(top, hash01(seed, k, 12), 0.12);
            kit.cube(
                Vec3::new(-half.x * 0.86, half.y - 0.1, z0),
                Vec3::new(half.x * 0.86, half.y, z1),
                vary(c, 0.3, 0.1),
                c,
            );
        }
    } else {
        kit.poly(&pts, Vec3::Y, top);
    }
    // A few roots out of the underside: short, and allowed out.
    for k in 0..3u32 {
        let a = std::f32::consts::TAU * hash01(seed, k, 9);
        let at = rim(a, 0.45) + Vec3::Y * (half.y - turf - size.y * 0.35);
        let len = 0.5 + 1.0 * hash01(seed, k, 10);
        kit.tube(
            at,
            at + Vec3::new(0.12, -len, 0.08),
            0.09,
            0.03,
            5,
            vary(soil, 0.3, 0.1),
            None,
        );
    }
}

/// **A stepping stone**: a column's drum, fallen and set upright -- round,
/// fluted, its top flat and worn.
fn drum(kit: &mut Kit, size: Vec3, seed: u32, material: Material, p: &Palette) {
    let half = size * 0.5;
    let stone = p.of(material);
    let r = half.x.min(half.z);
    let sides = 18;
    let lip = 0.12f32.min(size.y * 0.2);
    for k in 0..sides {
        let a0 = std::f32::consts::TAU * k as f32 / sides as f32;
        let a1 = std::f32::consts::TAU * (k + 1) as f32 / sides as f32;
        let rr = if k % 2 == 0 { r } else { r * 0.94 };
        let chip = 1.0 - 0.1 * hash01(seed, k, 2);
        let pt = |a: f32, y: f32, f: f32| Vec3::new(a.cos() * rr * f, y, a.sin() * rr * f);
        let col = vary(stone, hash01(seed, k, 4), 0.08);
        kit.poly(
            &[
                pt(a0, -half.y, 0.9),
                pt(a1, -half.y, 0.9),
                pt(a1, half.y - lip, chip),
                pt(a0, half.y - lip, chip),
            ],
            Vec3::new(a0.cos() + a1.cos(), 0.0, a0.sin() + a1.sin()),
            col,
        );
        kit.poly(
            &[
                pt(a0, half.y - lip, chip),
                pt(a1, half.y - lip, chip),
                pt(a1, half.y, 0.9),
                pt(a0, half.y, 0.9),
            ],
            Vec3::new(a0.cos() + a1.cos(), 1.0, a0.sin() + a1.sin()),
            vary(stone, 0.7, 0.05),
        );
    }
    let pts: Vec<Vec3> = (0..sides)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / sides as f32;
            let rr = if k % 2 == 0 { r } else { r * 0.94 };
            Vec3::new(a.cos() * rr * 0.9, half.y, a.sin() * rr * 0.9)
        })
        .collect();
    kit.poly(&pts, Vec3::Y, vary(stone, 0.6, 0.04));
}

/// **A scaffold**: a deck of planks at the box's top, on beams, on posts
/// braced corner to corner.
fn deck(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    let half = size * 0.5;
    let wood = p.of(Material::Wood);
    let dark = p.framing();
    let plank = 0.12f32.min(size.y * 0.2);
    let along_x = size.x >= size.z;
    let n = (((if along_x { size.z } else { size.x }) / 0.4).floor() as u32).max(1);
    for k in 0..n {
        let t0 = k as f32 / n as f32;
        let t1 = (k + 1) as f32 / n as f32;
        let col = vary(wood, hash01(seed, k, 1), 0.12);
        let (lo, hi) = if along_x {
            (
                Vec3::new(-half.x, half.y - plank, -half.z + size.z * t0 + 0.02),
                Vec3::new(half.x, half.y, -half.z + size.z * t1 - 0.02),
            )
        } else {
            (
                Vec3::new(-half.x + size.x * t0 + 0.02, half.y - plank, -half.z),
                Vec3::new(-half.x + size.x * t1 - 0.02, half.y, half.z),
            )
        };
        kit.cube(lo, hi, vary(col, 0.3, 0.1), col);
    }
    // Beams under the planks, across them.
    let beam = 0.25f32.min(size.y * 0.25);
    let beams = (((if along_x { size.x } else { size.z }) / 1.6).ceil() as u32).max(2);
    for k in 0..=beams {
        let t = -0.5 + k as f32 / beams as f32;
        let (lo, hi) = if along_x {
            // A box thinner than the beam's 0.24 m would cross the bounds and panic.
            let room = (half.x - 0.12).max(0.0);
            let x = (t * size.x).clamp(-room, room);
            (
                Vec3::new(x - 0.12, half.y - plank - beam, -half.z),
                Vec3::new(x + 0.12, half.y - plank, half.z),
            )
        } else {
            let room = (half.z - 0.12).max(0.0);
            let z = (t * size.z).clamp(-room, room);
            (
                Vec3::new(-half.x, half.y - plank - beam, z - 0.12),
                Vec3::new(half.x, half.y - plank, z + 0.12),
            )
        };
        kit.cube(lo, hi, dark, dark);
    }
    // Posts at the corners, down to the box's bottom, and braces.
    let post = 0.16;
    let corners = [
        Vec3::new(-half.x + post, 0.0, -half.z + post),
        Vec3::new(half.x - post, 0.0, -half.z + post),
        Vec3::new(half.x - post, 0.0, half.z - post),
        Vec3::new(-half.x + post, 0.0, half.z - post),
    ];
    let floor = -half.y;
    let under = half.y - plank - beam;
    for c in corners {
        kit.tube(
            Vec3::new(c.x, floor, c.z),
            Vec3::new(c.x, under, c.z),
            post,
            post,
            6,
            dark,
            Some(dark),
        );
    }
    if under - floor > 1.0 {
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            kit.tube(
                Vec3::new(a.x, floor + 0.3, a.z),
                Vec3::new(b.x, under - 0.2, b.z),
                0.07,
                0.07,
                5,
                dark,
                None,
            );
        }
    }
}

/// A smooth value noise in 0..1 over a lattice, for the Shelf's relief.
fn vnoise(seed: u32, x: f32, z: f32, salt: u32) -> f32 {
    let (fx, fz) = (x.floor(), z.floor());
    let (tx, tz) = (x - fx, z - fz);
    let (tx, tz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
    let h = |i: f32, j: f32| {
        hash01(
            seed ^ (i as i32 as u32).wrapping_mul(7919),
            j as i32 as u32,
            salt,
        )
    };
    let a = h(fx, fz) + (h(fx + 1.0, fz) - h(fx, fz)) * tx;
    let b = h(fx, fz + 1.0) + (h(fx + 1.0, fz + 1.0) - h(fx, fz + 1.0)) * tx;
    a + (b - a) * tz
}

/// **The Shelf**: land seen from underneath -- a lid of rock hanging in the
/// air (`sim::underfall::layout::extras`, 3000 m by 1520 m, 90 m thick).
///
/// What the eye has of it from the Lip, a kilometre off and above, is three
/// things, and they are what is built: the **rim**, which is broken -- bays
/// bitten into it, its top ragged, a mouth cut where the great fall leaves --
/// and which has the light on it (a turf lip over a soil band, pale, the one
/// line that says land and not ceiling); the **face** under that, a cliff of
/// strata that leans in; and the **underside**, a ceiling with relief
/// (pockets, hanging lobes) darkening away, with roots and drips hanging off
/// it. Nothing is detail you cannot see at that range: columns a few tens of
/// metres apart, roots metres thick.
///
/// Everything is inside the box, which is the collision: the rim is only ever
/// pulled *in*, the roots hang into the thickness the underside is lifted
/// out of.
fn shelf(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    let half = size * 0.5;
    let rock = p.of(Material::Rock);
    let turf = p.of(Material::Grass);
    let lit = p.lit_rim();
    let soil = p.soil();
    let under = p.overhang();
    let cols = 96usize;
    let rows = 9usize;
    let s = seed % 977;
    let x_of = |i: usize| -half.x + size.x * i as f32 / cols as f32;
    // The scale of things, in the Shelf's own thickness.
    let t = size.y;
    // Where the rim stands, in `z`, per column: bitten by bays, with the
    // mouth of the fall (at the middle, where the box's water is) cut in.
    let rim_z: Vec<f32> = (0..=cols)
        .map(|i| {
            let x = x_of(i);
            let n = 0.7 * vnoise(s, x / (size.x * 0.09), 0.5, 1)
                + 0.3 * vnoise(s, x / (size.x * 0.022), 0.5, 2);
            let bay = ((n - 0.38) / 0.62).max(0.0) * size.z * 0.1;
            let mouth = (1.0 - (x.abs() / (size.x * 0.05)).clamp(0.0, 1.0)).powi(2);
            let notch = size.z * 0.02;
            -half.z + bay * (1.0 - mouth) + notch * mouth
        })
        .collect();
    // How high the rim's top stands, per column: ragged, never past the
    // box's top.
    let top_y: Vec<f32> = (0..=cols)
        .map(|i| {
            let n = vnoise(s, x_of(i) / (size.x * 0.012), 3.5, 3);
            let crag = if hash01(s, i as u32, 4) > 0.9 {
                0.0
            } else {
                0.12
            };
            half.y - t * (crag * n + 0.04 * hash01(s, i as u32, 5))
        })
        .collect();
    // The rim's lower edge, where the cliff turns under into the ceiling.
    let bottom_y = -t * 0.111;
    // Face rows, top to bottom: each leans in a little more, and is a
    // little rough.
    let face_rows = 5usize;
    let face = |i: usize, j: usize| -> Vec3 {
        let f = j as f32 / face_rows as f32;
        let y = top_y[i] + (bottom_y - top_y[i]) * f;
        let lean = t * 0.2 * f * f;
        let rough = if j == 0 || j == face_rows {
            0.0
        } else {
            t * 0.06 * hash01(s, (i * 13 + j) as u32, 6)
        };
        Vec3::new(x_of(i), y, (rim_z[i] + lean + rough).min(half.z))
    };
    for i in 0..cols {
        for j in 0..face_rows {
            let quad = [
                face(i, j),
                face(i + 1, j),
                face(i + 1, j + 1),
                face(i, j + 1),
            ];
            let col = match j {
                // The turf lip, with the light on it.
                0 => vary(lit, hash01(s, i as u32, 8), 0.06).map(|c| c.min(1.0)),
                // Soil under it, torn.
                1 => vary(soil, hash01(s, i as u32, 9), 0.15),
                // Strata: rock, banded.
                _ => vary(rock, hash01(s, (i * 5 + j) as u32, 10), 0.16),
            };
            kit.poly(&quad, -Vec3::Z, col);
        }
    }
    // The underside: from the rim's lower edge back to the far side,
    // rows closer together near the rim (where it is seen).
    let lift_of = |x: f32, z: f32, from: f32| -> f32 {
        let ramp = ((z - from) / (size.z * 0.08)).clamp(0.0, 1.0);
        let n = 0.6 * vnoise(s, x / (size.x * 0.05), z / (size.z * 0.09), 11)
            + 0.4 * vnoise(s, x / (size.x * 0.016), z / (size.z * 0.03), 12);
        // Pockets (high) and lobes (low): most of it is lobe.
        ramp * t * 0.6 * ((n - 0.3).max(0.0) / 0.7)
    };
    let under_pt = |i: usize, k: usize| -> Vec3 {
        let from = rim_z[i] + t * 0.2;
        let from = from.min(half.z);
        let z = from + (half.z - from) * (k as f32 / rows as f32).powf(1.6);
        let x = x_of(i);
        Vec3::new(x, bottom_y + lift_of(x, z, from), z)
    };
    for i in 0..cols {
        for k in 0..rows {
            let quad = [
                under_pt(i, k),
                under_pt(i + 1, k),
                under_pt(i + 1, k + 1),
                under_pt(i, k + 1),
            ];
            let mid = (quad[0] + quad[2]) * 0.5;
            let hung = 1.0 - ((mid.y - bottom_y) / (t * 0.6)).clamp(0.0, 1.0);
            let col = vary(
                under,
                0.35 + 0.65 * hung * hash01(s, (i * 31 + k) as u32, 13),
                0.3,
            );
            kit.poly(&quad, -Vec3::Y, col);
        }
    }
    // The top, flat and turfed: nothing sees it from the Lip, but the
    // Shelf is land.
    for i in 0..cols {
        let (a, b) = (face(i, 0), face(i + 1, 0));
        let quad = [
            a,
            b,
            Vec3::new(b.x, half.y, half.z),
            Vec3::new(a.x, half.y, half.z),
        ];
        kit.poly(&quad, Vec3::Y, vary(turf, hash01(s, i as u32, 14), 0.1));
    }
    // Hanging masses: great blunt lumps of rock let down out of the ceiling
    // near the rim, which break its lower edge against the sky and overlap
    // the gap under it -- what says this is overhead and near.
    let mass =
        |kit: &mut Kit, a: Vec3, len: f32, r: f32, sway: Vec3, col: [f32; 3], sides: usize| {
            // Never out of the box's far or near side, whatever its size.
            let room = half.z - r - sway.z.abs();
            let wide = half.x - r - sway.x.abs();
            if room <= 0.0 || wide <= 0.0 || len < t * 0.05 {
                return;
            }
            let a = Vec3::new(a.x.clamp(-wide, wide), a.y, a.z.clamp(-room, room));
            // A tilted end cap dips by its radius times the tilt.
            let len = (len - r * 0.5).max(0.0);
            kit.tube(
                a,
                a - Vec3::Y * len + sway,
                r,
                r * 0.35,
                sides,
                col,
                Some(col),
            );
        };
    for d in 0..26u32 {
        let i = (1 + (hash01(s, d, 50) * (cols - 2) as f32) as usize).min(cols - 2);
        let k = (hash01(s, d, 51) * 2.0) as usize;
        let a = under_pt(i, k);
        let a = Vec3::new(a.x, a.y + t * 0.06, a.z + t * 0.1 * hash01(s, d, 52));
        let len = (a.y + half.y) * (0.6 + 0.4 * hash01(s, d, 53));
        let r = t * (0.1 + 0.12 * hash01(s, d, 54));
        let sway = Vec3::new(
            t * 0.1 * (hash01(s, d, 55) - 0.5),
            0.0,
            t * 0.05 * hash01(s, d, 56),
        );
        let col = vary(under, hash01(s, d, 57), 0.25);
        mass(kit, a, len, r, sway, col, 7);
    }
    // Roots and drips: tapered cones of earth hanging out of the rim and
    // the ceiling near it, down to the bottom of the box.
    for d in 0..70u32 {
        let i = (1 + (hash01(s, d, 20) * (cols - 2) as f32) as usize).min(cols - 2);
        let k = if d % 2 == 0 {
            0
        } else {
            1 + (hash01(s, d, 21) * 3.0) as usize
        };
        let a = under_pt(i, k);
        let a = Vec3::new(
            a.x + 0.5 * size.x / cols as f32,
            a.y + t * 0.02,
            a.z + t * 0.04 * hash01(s, d, 22),
        );
        let len = (a.y + half.y) * (0.45 + 0.55 * hash01(s, d, 23));
        let r = t * (0.035 + 0.05 * hash01(s, d, 24));
        let sway = Vec3::new(
            t * 0.05 * (hash01(s, d, 25) - 0.5),
            0.0,
            t * 0.04 * hash01(s, d, 26),
        );
        let col = vary(under, hash01(s, d, 27), 0.25);
        mass(kit, a, len, r, sway, col, 5);
    }
}

// ---------------------------------------------------------------------------
// The lid over the Lip
// ---------------------------------------------------------------------------

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn ceil1(c: [f32; 3]) -> [f32; 3] {
    c.map(|v| v.clamp(0.0, 1.0))
}

/// **Where each band of a cliff's face begins**, as a share of its height
/// `total` (metres), 0 to 1: turf, then soil, then strata of
/// `STRATUM_MIN..STRATUM_MAX` metres, thin ones commoner than thick, so that
/// the face is a stack of dozens of layers and says how tall it is.
fn face_bands(seed: u32, total: f32) -> Vec<f32> {
    use look::growth::{SOIL_DEPTH, STRATUM_MAX, STRATUM_MIN, TURF_DEPTH};
    let mut out = vec![0.0, TURF_DEPTH, SOIL_DEPTH];
    let mut d = SOIL_DEPTH;
    let mut j = 0u32;
    while d < total - 2.0 * STRATUM_MAX {
        d += STRATUM_MIN + (STRATUM_MAX - STRATUM_MIN) * hash01(seed, j, 95).powf(1.6);
        out.push(d);
        j += 1;
    }
    out.push(total);
    out.iter().map(|m| m / total).collect()
}

/// A smooth lumpy ball of leaves: a puff whose rings are pulled about by
/// `seed`, darker under than over.
fn crown(kit: &mut Kit, at: Vec3, radii: Vec3, seed: u32, rgb: [f32; 3]) {
    crown_of(kit, at, radii, seed, rgb, (3, 7));
}

/// A crown of the fewest faces that is still a lump: two rings of six, for a
/// canopy of hundreds.
fn crown_lo(kit: &mut Kit, at: Vec3, radii: Vec3, seed: u32, rgb: [f32; 3]) {
    crown_of(kit, at, radii, seed, rgb, (2, 6));
}

fn crown_of(
    kit: &mut Kit,
    at: Vec3,
    radii: Vec3,
    seed: u32,
    rgb: [f32; 3],
    (rings, segs): (usize, usize),
) {
    let point = |j: usize, k: usize| -> (Vec3, Vec3, [f32; 3]) {
        let v = std::f32::consts::PI * j as f32 / rings as f32;
        let a = std::f32::consts::TAU * (k % segs) as f32 / segs as f32;
        let n = Vec3::new(v.sin() * a.cos(), v.cos(), v.sin() * a.sin());
        let r = if j == 0 || j == rings {
            1.0
        } else {
            0.82 + 0.36 * hash01(seed, (j * 17 + k % segs) as u32, 61)
        };
        (at + n * radii * r, n, look::growth::crown_shade(rgb, n.y))
    };
    for j in 0..rings {
        for k in 0..segs {
            let q = [
                point(j, k),
                point(j, k + 1),
                point(j + 1, k + 1),
                point(j + 1, k),
            ];
            kit.smooth_poly(&q.map(|c| c.0), &q.map(|c| c.1), &q.map(|c| c.2));
        }
    }
}

/// **A small tree of the canopy**, 10 to 20 m: a thin trunk and either one
/// cone of needles or a crown of two or three lumps -- thirty-odd faces, so
/// that hundreds of them are one mesh and no cost. `lean` is how far its top
/// is carried off to the side.
#[allow(clippy::too_many_arguments)]
fn sapling_tree(
    kit: &mut Kit,
    base: Vec3,
    h: f32,
    conifer: bool,
    lean: Vec3,
    seed: u32,
    bark: [f32; 3],
    leaf: [f32; 3],
) {
    let r0 = (h * 0.025).max(0.18);
    let top = |f: f32| base + lean * f * f + Vec3::Y * h * f;
    if conifer {
        kit.tube(base, top(0.4), r0, r0 * 0.6, 4, bark, None);
        kit.tube(
            top(0.18),
            top(1.0),
            h * (0.15 + 0.06 * hash01(seed, 0, 140)),
            h * 0.01,
            5,
            ceil1(leaf),
            Some(look::growth::tier_floor(ceil1(leaf))),
        );
    } else {
        // A trunk into the crown and lumps round and above it, taller than
        // wide: a tree, not a cap on a stalk.
        kit.tube(base, top(0.55), r0, r0 * 0.55, 4, bark, None);
        let c = top(0.64);
        let rad = h * (0.2 + 0.06 * hash01(seed, 1, 140));
        crown_lo(kit, c, Vec3::new(rad, rad * 1.15, rad), seed, ceil1(leaf));
        for n in 0..2u32 {
            if hash01(seed, 2 + n, 140) < 0.85 {
                let a = hash01(seed, 3 + n, 140) * std::f32::consts::TAU;
                let up = 0.1 + 0.5 * n as f32;
                crown_lo(
                    kit,
                    c + Vec3::new(a.cos() * rad * 0.8, rad * up, a.sin() * rad * 0.8),
                    Vec3::new(rad * 0.75, rad * 0.8, rad * 0.75),
                    seed ^ (7 + n),
                    ceil1(vary(leaf, hash01(seed, 4 + n, 140), 0.12)),
                );
            }
        }
    }
}

/// A fine strand hanging from `from` in two lengths, a little out of the
/// vertical: a root, a vine, a rope of water. Three sides, thirty-odd
/// vertices; the point of it is that there are a great many.
fn hair(kit: &mut Kit, from: Vec3, len: f32, r: f32, rgb: [f32; 3], seed: u32) {
    let sway =
        |k: u32| Vec3::new(hash01(seed, k, 86) - 0.5, 0.0, hash01(seed, k, 87) - 0.5) * len * 0.12;
    let mid = from - Vec3::Y * len * 0.5 + sway(0);
    let tip = mid - Vec3::Y * len * 0.5 + sway(1);
    kit.tube(from, mid, r, r * 0.75, 3, ceil1(rgb), None);
    kit.tube(mid, tip, r * 0.75, r * 0.2, 3, ceil1(rgb), None);
}

/// **A mass of roots** hanging from `from`: a thick trunk of root that
/// leaves the earth and tapers, three branches off it, a rootlet or two off
/// each, none of them straight.
fn root_mass(kit: &mut Kit, from: Vec3, len: f32, r: f32, rgb: [f32; 3], seed: u32) {
    let sway =
        |k: u32, by: f32| Vec3::new(hash01(seed, k, 81) - 0.5, 0.0, hash01(seed, k, 82) - 0.5) * by;
    let mid = from - Vec3::Y * len * 0.45 + sway(0, len * 0.12);
    let tip = mid - Vec3::Y * len * 0.55 + sway(1, len * 0.12);
    kit.tube(from, mid, r, r * 0.6, 6, ceil1(rgb), None);
    kit.tube(mid, tip, r * 0.6, r * 0.1, 5, ceil1(rgb), Some(ceil1(rgb)));
    for b in 0..3u32 {
        let t = 0.2 + 0.25 * b as f32;
        let start = from.lerp(mid, t);
        let end =
            start - Vec3::Y * len * (0.3 + 0.25 * hash01(seed, b, 83)) + sway(b + 2, len * 0.35);
        kit.tube(
            start,
            end,
            r * 0.42,
            r * 0.07,
            4,
            ceil1(rgb),
            Some(ceil1(rgb)),
        );
        for j in 0..2u32 {
            let from2 = start.lerp(end, 0.5 + 0.2 * j as f32);
            let to2 = from2 - Vec3::Y * len * 0.2 + sway(b * 2 + j + 7, len * 0.2);
            kit.tube(from2, to2, r * 0.25, r * 0.06, 4, ceil1(rgb), None);
        }
    }
}

/// **A hanging lump of turf**: earth let down out of the ceiling, tapering,
/// with a ring of grass round the root where it leaves the lid.
fn turf_lump(
    kit: &mut Kit,
    from: Vec3,
    r: f32,
    len: f32,
    (earth, grass): ([f32; 3], [f32; 3]),
    seed: u32,
) {
    kit.tube(
        from,
        from - Vec3::Y * len,
        r,
        r * 0.3,
        7,
        ceil1(earth),
        Some(ceil1(earth)),
    );
    for k in 0..4u32 {
        let a = hash01(seed, k, 84) * std::f32::consts::TAU;
        let at = from + Vec3::new(a.cos(), 0.0, a.sin()) * r * 0.9 - Vec3::Y * r * 0.3;
        crown(
            kit,
            at,
            Vec3::new(r * 0.8, r * 0.6, r * 0.8),
            seed ^ k,
            vary(grass, hash01(seed, k, 85), look::growth::SPREAD_LEAF),
        );
    }
}

/// **A skyfall**: a river leaving an edge and falling its whole height --
/// the Underfall's falls off the Shelf (`docs/world/decisions/0003`). What
/// the eye has of one from a kilometre off is water, not a beam of light:
/// a **sheet** of dark water with ragged edges, broken by **ropes** of white
/// that start and stop at different heights and wander as they fall, a
/// white band at the foot, and a **plume** of mist where it lands (a veil of
/// its own, `crate::scale::mist`, not part of this mesh). All its colours are
/// `Palette`'s.
///
/// Nothing here moves. A fall at this distance is a silhouette in the haze;
/// the water that runs is `crate::falls`, which is drawn from a table and
/// close enough to see.
fn skyfall(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette) {
    /// How far behind its front face a fall's back face stands, metres.
    const BACK_OF_THE_SHEET: f32 = 0.05;
    let half = size.y * 0.5;
    let wide = size.x * 0.5;
    let s = seed % 977;
    // In the Underfall the sheet is seen close and lit: more rows, and its
    // edge and tone wander smoothly down it (`look::cave::fall_wander`) where
    // a fall a kilometre off has a row's own jitter.
    let close = p.height_tone > 0.0;
    let rows = if close { 72usize } else { 24 };
    let f_of = |j: usize| 1.0 - j as f32 / rows as f32;
    // It leans out from the cliff as it goes (the front is -z).
    let lean = |f: f32| -size.z * 0.5 * (1.0 - f);
    let y_of = |f: f32| -half + size.y * f;
    // The foam over the last rows.
    let foot = |j: usize| {
        let last = rows / 8;
        if j + last >= rows {
            (j + last + 1 - rows) as f32 / last as f32
        } else {
            0.0
        }
    };
    // The sheet: the same width all the way down but for the ragged edge,
    // which wanders a different amount at every row.
    let edge = |j: usize, side: u32| {
        let f = f_of(j);
        let w = wide * (0.85 + 0.15 * (1.0 - f));
        let wander = if close {
            look::cave::fall_wander(s ^ (30 + side), (1.0 - f) * size.y)
        } else {
            hash01(s, j as u32, 30 + side) - 0.5
        };
        w * (1.0 + 0.7 * wander)
    };
    // Each row is its own tone; in the Underfall, where the fall is the thing the
    // eye goes to and is lit by its own hole, the steps between rows are kept
    // small so the water reads as one sheet and not a stack of slats.
    let row_spread = if close { 0.08 } else { 0.25 };
    for j in 0..rows {
        let (f0, f1) = (f_of(j), f_of(j + 1));
        let q = [
            Vec3::new(-edge(j, 0), y_of(f0), lean(f0)),
            Vec3::new(edge(j, 1), y_of(f0), lean(f0)),
            Vec3::new(edge(j + 1, 1), y_of(f1), lean(f1)),
            Vec3::new(-edge(j + 1, 0), y_of(f1), lean(f1)),
        ];
        // Lighter at the top than at the foot (`Palette::down_the_height`:
        // nothing for any arena but the Underfall's).
        let tone = if close {
            0.5 + look::cave::fall_wander(s ^ 35, (1.0 - f0) * size.y)
        } else {
            hash01(s, j as u32, 35)
        };
        let shade = p.down_the_height(p.fall_shade(0.5 + row_spread * tone), (f0 + f1) * 0.5);
        let c = p.fall_foot(shade, foot(j));
        kit.poly(&q, -Vec3::Z, c);
        // **The back face stands a little behind the front.** The depth prepass
        // draws both faces of a material (the colour pass only the front), so two
        // coplanar sheets fight for the depth buffer, row by row, and the
        // outline pass (which reads depth alone) inks the fight as dark dashes
        // across the water. Behind the front it can never win from the front.
        let behind = Vec3::Z * BACK_OF_THE_SHEET;
        kit.poly(
            &[q[3] + behind, q[2] + behind, q[1] + behind, q[0] + behind],
            Vec3::Z,
            c,
        );
    }
    // The ropes: narrow, white, standing a little in front of the sheet,
    // each starting and stopping where it likes.
    let ahead = size.x * 0.01;
    // None in the Underfall: a rope standing off the sheet is a depth step the
    // outline pass inks, which shows as black dashes across a lit fall. The
    // fall's white is carried by `scale::streaks` there, blended and moving.
    let ropes = if p.height_tone > 0.0 { 0 } else { 22u32 };
    for r in 0..ropes {
        let u0 = (hash01(s, r, 36) - 0.5) * 2.0 * wide * 0.78;
        let wr = wide * (0.07 + 0.12 * hash01(s, r, 37));
        let j0 = (hash01(s, r, 38) * rows as f32 * 0.55) as usize;
        let j1 = (rows - (hash01(s, r, 39) * rows as f32 * 0.3) as usize).max(j0 + 4);
        let white = 0.85 + 0.15 * hash01(s, r, 32);
        for j in j0..j1.min(rows) {
            let (f0, f1) = (f_of(j), f_of(j + 1));
            let sway = |j: usize| wide * 0.05 * (hash01(s, r * 41 + j as u32, 33) - 0.5);
            let (c0, c1) = (u0 + sway(j), u0 + sway(j + 1));
            // Tapers where it starts and stops.
            let (w0, w1) = (
                wr * if j == j0 { 0.3 } else { 1.0 },
                wr * if j + 1 == j1 { 0.3 } else { 1.0 },
            );
            let q = [
                Vec3::new(c0 - w0, y_of(f0), lean(f0) - ahead),
                Vec3::new(c0 + w0, y_of(f0), lean(f0) - ahead),
                Vec3::new(c1 + w1, y_of(f1), lean(f1) - ahead),
                Vec3::new(c1 - w1, y_of(f1), lean(f1) - ahead),
            ];
            let tone = (white * (0.88 + 0.24 * hash01(s, r * 29 + j as u32, 34))).min(1.0);
            let c = p.fall_foot(
                p.down_the_height(p.fall_shade(tone), (f0 + f1) * 0.5),
                foot(j),
            );
            kit.poly(&q, -Vec3::Z, c);
            // The back stands behind the front, as the sheet's does.
            let behind = Vec3::Z * BACK_OF_THE_SHEET;
            kit.poly(
                &[q[3] + behind, q[2] + behind, q[1] + behind, q[0] + behind],
                Vec3::Z,
                c,
            );
        }
    }
    // **The Underfall's fall is lit by its own hole**: the ambient term's
    // gain, in the vertex alpha, as the rock's bounce is carried.
    // The gain rises from the foot to the lip (`FALL_TOP_GAIN`): the day comes
    // down the hole and strikes the top of the sheet first.
    if p.height_tone > 0.0 {
        for (c, at) in kit.c.iter_mut().zip(kit.p.iter()) {
            let tint = look::cave::FALL_TINT;
            let up = ((at[1] + half) / size.y).clamp(0.0, 1.0);
            *c = [
                c[0] * tint[0],
                c[1] * tint[1],
                c[2] * tint[2],
                look::cave::FALL_GAIN * (1.0 + look::cave::FALL_TOP_GAIN * up),
            ];
        }
    }
    // **No mist here**: it was solid puffs, and an opaque puff reads as a
    // boulder with an outline round it. The mist is a translucent veil of its
    // own (`crate::scale::mist`), hung from this box when it is drawn.
}

/// **Basalt columns** filling the box: a hexagonal grid over its footprint,
/// each cell's corners pulled about so no two columns are the same, clipped
/// to the box -- so its faces are the columns cut through and its edge is
/// where the collision is -- and each column's top a hand's breadth or less
/// under the box's, so feet stand on the highest. Large columns (about two
/// metres across, more on a big box) so a ledge is a few column tops and a
/// stepping stone one or two. A dark core under them all is the cracks.
fn basalt(kit: &mut Kit, size: Vec3, seed: u32, material: Material, p: &Palette) {
    let half = size * 0.5;
    let side = p.basalt();
    let top = p.basalt_top(material);
    // The cracks: a core a little inside the columns, darker.
    let crack = vary(side, 0.0, 0.5);
    let inset = Vec3::new(0.04, 0.0, 0.04).min(half * 0.2);
    kit.cube(
        -half + inset,
        Vec3::new(half.x, half.y - 0.12, half.z) - inset,
        crack,
        crack,
    );
    // Bigger columns on a bigger box: a ledge is a few column tops, a
    // cliff's top a pavement.
    let r = if size.x.min(size.z) < 3.5 {
        0.85
    } else if size.x * size.z > 200.0 {
        1.35
    } else {
        1.05
    };
    let (dx, dz) = (1.5 * r, 3f32.sqrt() * r);
    let (nx, nz) = (
        (size.x / dx).ceil() as i32 + 1,
        (size.z / dz).ceil() as i32 + 1,
    );
    // The grid is laid from a corner a little off the box's, by the seed, so
    // two boxes the same size are not tiled the same.
    let ox = -half.x + (hash01(seed, 1, 91) - 0.5) * dx;
    let oz = -half.z + (hash01(seed, 2, 91) - 0.5) * dz;
    // Shallow drops where feet go; deeper on a big rock's top.
    let deep = if matches!(material, Material::Rock) && size.y > 4.0 {
        0.18
    } else {
        0.07
    };
    for i in 0..=nx {
        for k in 0..=nz {
            let n = (i * 977 + k * 131) as u32;
            let cx = ox + i as f32 * dx;
            let cz = oz + k as f32 * dz + if i % 2 == 1 { dz * 0.5 } else { 0.0 };
            // Six corners, each pulled about: an irregular hexagon.
            let mut ring: Vec<Vec2> = (0..6)
                .map(|c| {
                    let a = (c as f32 + (hash01(seed, n + c, 7) - 0.5) * 0.35)
                        * std::f32::consts::TAU
                        / 6.0;
                    let rr = r * (0.88 + 0.12 * hash01(seed, n + c, 8));
                    Vec2::new(cx + rr * a.cos(), cz + rr * a.sin())
                })
                .collect();
            for (axis, lo, hi) in [(0, -half.x, half.x), (1, -half.z, half.z)] {
                ring = clip(&ring, axis, lo, true);
                ring = clip(&ring, axis, hi, false);
            }
            if ring.len() < 3 {
                continue;
            }
            let h = half.y - deep * hash01(seed, n, 9);
            let k_shade = hash01(seed, n, 10);
            let (wall, cap) = (vary(side, k_shade, 0.18), vary(top, k_shade, 0.12));
            let up: Vec<Vec3> = ring.iter().map(|q| Vec3::new(q.x, h, q.y)).collect();
            kit.poly(&up, Vec3::Y, cap);
            let mid = ring.iter().copied().sum::<Vec2>() / ring.len() as f32;
            for e in 0..ring.len() {
                let (a, b) = (ring[e], ring[(e + 1) % ring.len()]);
                let out = ((a + b) * 0.5 - mid).extend(0.0);
                let out = Vec3::new(out.x, 0.0, out.y);
                kit.poly(
                    &[
                        Vec3::new(a.x, -half.y, a.y),
                        Vec3::new(b.x, -half.y, b.y),
                        Vec3::new(b.x, h, b.y),
                        Vec3::new(a.x, h, a.y),
                    ],
                    out,
                    wall,
                );
            }
        }
    }
}

/// One side of a convex polygon's clip against a line `axis = at`: keep what
/// is above it (`keep_above`) or below.
fn clip(ring: &[Vec2], axis: usize, at: f32, keep_above: bool) -> Vec<Vec2> {
    let v = |q: Vec2| if axis == 0 { q.x } else { q.y };
    let inside = |q: Vec2| if keep_above { v(q) >= at } else { v(q) <= at };
    let mut out = Vec::with_capacity(ring.len() + 2);
    for e in 0..ring.len() {
        let (a, b) = (ring[e], ring[(e + 1) % ring.len()]);
        if inside(a) {
            out.push(a);
        }
        if inside(a) != inside(b) {
            let t = (at - v(a)) / (v(b) - v(a));
            out.push(a + (b - a) * t);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A round thing keeps a round section** (the owner: "a log that is
    /// clearly squished"): whatever box a log or a root is drawn in, no one
    /// of the round things in it is broader than one and a half times its
    /// depth, or deeper by as much, and together they fill the box they
    /// stand for.
    #[test]
    fn a_round_form_keeps_a_round_section() {
        for wide in 1..=80 {
            for deep in 1..=40 {
                let size = Vec3::new(9.0, deep as f32 * 0.1, wide as f32 * 0.1);
                let ratio = size.y.max(size.z) / size.y.min(size.z);
                if ratio > 10.0 {
                    continue;
                }
                for size in [size, Vec3::new(size.z, size.y, size.x)] {
                    let places = log_places(size);
                    let mut filled = 0.0;
                    for (at, own) in places {
                        let thick = own.x.min(own.z);
                        // A split log's section is half a round one's.
                        let deep = if is_split(size) { own.y * 2.0 } else { own.y };
                        let r = deep.max(thick) / deep.min(thick);
                        assert!(r <= 1.5 + 1e-3, "{size:?}: a section of {r} to 1");
                        filled += own.x * own.y * own.z;
                        let out = at.abs() + own * 0.5 - size * 0.5;
                        assert!(out.max_element() < 1e-4, "{size:?}: out of its box");
                    }
                    let whole = size.x * size.y * size.z;
                    assert!((filled - whole).abs() < whole * 1e-3, "{size:?}: {filled}");
                }
            }
        }
    }

    /// **A thin box never panics a form** (the Underfall lead's report,
    /// 2026-12-16: `stream` panicked, clamp min > max, on any box thinner than
    /// about 0.24 m -- the deck's beams and the cordwood's posts were spaced
    /// inside bounds that crossed).
    #[test]
    fn a_thin_box_never_panics_a_form() {
        let p = look::palette::of(ArenaId::GNAWERS);
        let forms = [
            Form::Masonry,
            Form::DryStone,
            Form::Cordwood,
            Form::Log,
            Form::Trunk,
            Form::Column,
            Form::Menhir,
            Form::Spire,
            Form::Island,
            Form::Drum,
            Form::Deck,
            Form::Basalt,
            Form::Skyfall,
            Form::Rubble,
            Form::Limb,
            Form::Perch,
        ];
        let thin = [
            Vec3::new(4.0, 1.0, 0.1),
            Vec3::new(0.1, 1.0, 4.0),
            Vec3::new(0.2, 0.2, 0.2),
            Vec3::new(0.05, 3.0, 0.05),
            Vec3::new(0.3, 0.02, 0.3),
        ];
        for form in forms {
            for size in thin {
                for near in [true, false] {
                    let _ = build_parts(form, size, 7, Material::Grass, &p, near);
                }
            }
        }
    }

    /// Every form's vertices lie in its box -- but an island's roots, which
    /// hang out of its bottom.
    #[test]
    fn every_form_stays_in_its_box() {
        let p = look::palette::of(ArenaId::GNAWERS);
        let forms = [
            Form::Masonry,
            Form::DryStone,
            Form::Cordwood,
            Form::Log,
            Form::Trunk,
            Form::Column,
            Form::Menhir,
            Form::Spire,
            Form::Island,
            Form::Drum,
            Form::Deck,
            Form::Basalt,
            Form::Skyfall,
            Form::Shelf,
            Form::Bluff,
            Form::Rubble,
            Form::Limb,
            Form::Perch,
        ];
        let sizes = [
            Vec3::new(30.0, 1.5, 1.0),
            Vec3::new(1.2, 8.0, 1.2),
            Vec3::new(8.0, 1.5, 1.0),
            Vec3::new(5.0, 3.0, 5.0),
            Vec3::new(36.0, 3.0, 1.5),
            Vec3::new(3.6, 88.0, 3.6),
            Vec3::new(6.3, 2.1, 6.2),
        ];
        for form in forms {
            // A shelf is a lid a long way across and thin: a box a metre wide
            // and eight tall is not one.
            let shelf_sizes = [
                Vec3::new(3000.0, 90.0, 1520.0),
                Vec3::new(600.0, 40.0, 300.0),
            ];
            // The Lip is a block 260 m across.
            let lip_sizes = [Vec3::new(260.0, 55.0, 95.0)];
            let sizes: &[Vec3] = if form == Form::Shelf {
                &shelf_sizes
            } else if form == Form::Bluff {
                &lip_sizes
            } else {
                &sizes
            };
            for (size, near) in sizes.iter().copied().flat_map(|s| [(s, true), (s, false)]) {
                let (body, relief) =
                    build_parts(form, size, 7, Material::Grass, &p, near).expect("a form");
                let ps: Vec<[f32; 3]> = [Some(body), relief]
                    .into_iter()
                    .flatten()
                    .flat_map(|mesh| {
                        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                            .and_then(|a| a.as_float3())
                            .expect("positions")
                            .to_vec()
                    })
                    .collect();
                let half = size * 0.5 + Vec3::splat(1e-3);
                for q in ps {
                    let v = Vec3::from(q);
                    let roots = form == Form::Island && v.y < 0.0;
                    if roots {
                        // An island's roots hang below its box.
                        continue;
                    }
                    if form == Form::Skyfall {
                        // A fall leans out from its cliff and spreads mist
                        // round its foot: it keeps under its box's top, and
                        // inside bounds a plume could not leave.
                        let m = size.x.min(size.y * 0.15);
                        assert!(v.y <= half.y, "a fall's vertex {v} is above its top");
                        assert!(v.y >= -half.y - m, "a fall's vertex {v} is below its foot");
                        assert!(
                            v.x.abs() <= 5.0 * half.x,
                            "a fall's vertex {v} is too wide for its box"
                        );
                        assert!(
                            v.z.abs() <= 0.5 * size.z + 1.7 * m,
                            "a fall's vertex {v} leans too far from its cliff"
                        );
                        continue;
                    }
                    if form == Form::Bluff {
                        // **The Lip is drawn from its carrier**, the back of
                        // it (`sim::underfall::lip::BACK_Z`); the mesh
                        // stands in the Lip's whole block, 260 m by 55 m by
                        // 95 m, in the carrier's coordinates.
                        use sim::underfall::{
                            layout::{FACE, LIP_Y},
                            lip,
                        };
                        let c = Vec3::new(
                            0.0,
                            (LIP_Y as f32 - 10.0) * 0.5,
                            (-70.0 + lip::BACK_Z as f32) * 0.5,
                        );
                        let (lo, hi) = (
                            Vec3::new(-130.0, -10.0, -70.0) - c,
                            Vec3::new(130.0, LIP_Y as f32, FACE as f32) - c,
                        );
                        let e = Vec3::splat(1e-3);
                        assert!(
                            v.cmpge(lo - e).all() && v.cmple(hi + e).all(),
                            "Bluff: a vertex at {v} is outside the Lip's block {lo}..{hi}"
                        );
                        continue;
                    }
                    assert!(
                        v.x.abs() <= half.x && v.y.abs() <= half.y && v.z.abs() <= half.z,
                        "{form:?} at {size} (near: {near}): a vertex at {v} is outside its box"
                    );
                }
            }
        }
    }

    /// The lid's boxes (`sim::underfall::layout::extras`): the ones of
    /// rock between its underside and top.
    fn lid_boxes() -> Vec<Solid> {
        use sim::underfall::layout::{SHELF_TOP, SHELF_UNDER, extras, land};
        extras(&land())
            .into_iter()
            .filter(|s| {
                s.material == Material::Rock
                    && matches!(s.shape, sim::arena::Shape::Box)
                    && s.min.y.to_f32_for_render() == SHELF_UNDER as f32
                    && s.max.y.to_f32_for_render() == SHELF_TOP as f32
            })
            .collect()
    }

    /// The Underfall's Lip is the one block of its own table that is a bluff.
    #[test]
    fn the_lip_is_a_bluff() {
        let table = &sim::underfall::ARENA.solids;
        let forms: Vec<Form> = table
            .iter()
            .map(|s| form_of(ArenaId::UNDERFALL, s, false))
            .collect();
        assert_eq!(forms[0], Form::Bluff, "{forms:?}");
        assert!(forms[1..].iter().all(|f| *f != Form::Bluff), "{forms:?}");
    }

    /// Of the lid's many boxes exactly one carries the lid's mesh: the one
    /// beyond the rent.
    #[test]
    fn one_box_carries_the_lid() {
        let boxes = lid_boxes();
        assert!(boxes.len() > 20, "the lid is tiled to the rent");
        let carriers: Vec<_> = boxes
            .iter()
            .filter(|s| form_of(ArenaId::UNDERFALL, s, true) == Form::Lid)
            .collect();
        assert_eq!(carriers.len(), 1);
        assert_eq!(
            carriers[0].max.z.to_f32_for_render(),
            sim::underfall::layout::SHELF_END_Z as f32
        );
        // And the plan leaves out every other one, and the pieces of the
        // Lip's block and edge that go before them.
        let (all, unseen) = sim::underfall::layout::parts(&sim::underfall::layout::land());
        assert_eq!(
            unseen.len(),
            boxes.len() - 1
                + sim::underfall::lip::pieces().len()
                + sim::underfall::ledge::pieces().1.len()
        );
        assert!(unseen.end <= all.len());
    }

    /// The lid is drawn from the rent's outline: its underside and top have
    /// no vertex over the rent but the edge's own lean and growth, which is
    /// a few metres, and every vertex of the body stays in the lid's volume.
    #[test]
    fn the_lid_is_cut_to_the_outline_and_stays_in_its_volume() {
        use sim::underfall::layout::{SHELF_END_Z, SHELF_TOP, SHELF_UNDER, extras, land};
        let p = look::palette::of(ArenaId::UNDERFALL);
        let carrier = lid_boxes()
            .into_iter()
            .find(|s| form_of(ArenaId::UNDERFALL, s, true) == Form::Lid)
            .expect("a carrier");
        let f = |v: sim::Fx| v.to_f32_for_render();
        let size = Vec3::new(
            f(carrier.max.x) - f(carrier.min.x),
            f(carrier.max.y) - f(carrier.min.y),
            f(carrier.max.z) - f(carrier.min.z),
        );
        let (body, growth) =
            build_parts(Form::Lid, size, 7, Material::Rock, &p, true).expect("a form");
        let o = lid::origin(size);
        assert_eq!(o.z, SHELF_END_Z as f32 - size.z * 0.5);
        let ps = body
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions")
            .to_vec();
        assert!(ps.len() > 1000, "{} vertices", ps.len());
        let outline: Vec<[f32; 2]> = sim::underfall::rent::OUTLINE
            .iter()
            .map(|&(x, z)| [x as f32, z as f32])
            .collect();
        let (lo, hi) = (SHELF_UNDER as f32 - o.y, SHELF_TOP as f32 - o.y);
        let ground = summit::Top::new();
        let mut deepest = 0.0f32;
        for q in &ps {
            let v = Vec3::from(*q);
            // But for the broken foot of the wall round the great fall's
            // hole, which hangs as the roof beside it does, and a little more.
            let by_the_fall = fallwall::nearest(v.x + o.x, v.z + o.z).1 < 6.0;
            let lo = if by_the_fall { lo - 2.0 } else { lo };
            assert!(
                v.y >= lo - 1e-3 && v.y <= hi + 1e-3,
                "a vertex at {v} is outside the lid's thickness"
            );
            // Near the top, nothing of the body is over air.
            let (x, z) = (v.x + o.x, v.z + o.z);
            if v.y > hi - 1.5 {
                assert!(
                    [-0.35f32, 0.0, 0.35].iter().any(|dx| {
                        [-0.35f32, 0.0, 0.35]
                            .iter()
                            .any(|dz| ground.solid(x + dx, z + dz))
                    }),
                    "a vertex at {v} is over air"
                );
            }
            // Over the rent: only by the lean and the lip, or on the roof
            // that fills it.
            let d = look::lightwell::depth_in(&outline, v.x, v.z + o.z);
            deepest = deepest.max(-d.min(0.0)).max(0.0);
            if d > 0.0 && v.y < hi - 7.0 && !by_the_fall {
                assert!(d < 9.5, "a vertex at {v} is {d} m into the rent");
            }
        }
        assert!(growth.is_some(), "nothing grows on the lid");
        let _ = extras(&land());
    }

    /// The falls' water stands at the notches of the outline.
    #[test]
    fn the_lids_falls_are_at_the_notches() {
        use sim::underfall::layout::{extras, land};
        let f = |v: sim::Fx| v.to_f32_for_render();
        let mut falls: Vec<[f32; 2]> = extras(&land())
            .iter()
            .filter(|s| s.material == Material::Water)
            .map(|s| [f(s.min.x), f(s.max.x)])
            .collect();
        falls.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let notches: Vec<[f32; 2]> = sim::underfall::rent::FALLS
            .iter()
            .map(|n| [n.x[0] as f32, n.x[1] as f32])
            .collect();
        assert_eq!(falls, notches);
    }

    #[test]
    fn walls_and_columns_are_what_they_look_like() {
        let s = |min: [i32; 3], max: [i32; 3], m: Material| Solid::cm(min, max, m);
        let g = ArenaId::GNAWERS;
        assert_eq!(
            form_of(g, &s([0, 0, 0], [3000, 150, 100], Material::Stone), false),
            Form::Masonry
        );
        assert_eq!(
            form_of(g, &s([0, 0, 0], [3000, 150, 100], Material::Rock), false),
            Form::DryStone
        );
        assert_eq!(
            form_of(g, &s([0, 0, 0], [120, 800, 120], Material::Stone), false),
            Form::Column
        );
        assert_eq!(
            form_of(g, &s([0, 0, 0], [120, 500, 120], Material::Wood), false),
            Form::Trunk
        );
        assert_eq!(
            form_of(g, &s([0, 0, 0], [800, 150, 100], Material::Wood), false),
            Form::Log
        );
        assert_eq!(
            form_of(g, &s([0, 0, 0], [3600, 300, 150], Material::Wood), false),
            Form::Cordwood
        );
        assert_eq!(
            form_of(
                ArenaId::CLIMB_FALLS,
                &s([0, 6000, 0], [500, 6300, 500], Material::Grass),
                true
            ),
            Form::Island
        );
    }
}
