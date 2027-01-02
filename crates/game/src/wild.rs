//! **The Underfall's bred creatures, as boxes** (`sim::breed::world`).
//!
//! The body drawn is the body the simulation fights with: each part of a
//! creature's built body is one box, posed from the snapshot's record by the
//! creature's own drive (`world::boxes`), so a windup, a stride and a strike
//! are the body doing them, and **the box you see is the box a blow is tested
//! against**. There is no gait smoothing between snapshots.
//!
//! **Its skin is its genes'** (`look::brood`): each part's box carries vertex
//! colours worked out once from the body at rest -- the coat of its hide,
//! darker above and pale below, its weapons in bone -- and the head carries
//! two eyes. Dead, the same skin is darkened. The meshes are painted a few a
//! frame ([`paint_some`]): the awake kinds, and the sleeping ones only from a
//! thread that has built them ([`painting_order`]); a kind not yet painted is
//! the plain box in its flank's colour.
//!
//! **A resting creature is drawn too**, at its home, by the same boxes
//! (`world::Pool::body_of`): each kind of a place has a body of the pool to
//! itself, so one that wakes or goes back to rest is the same boxes going on
//! from where they were. A body whose record is what it was is not touched, so
//! the resting ones cost their drawing and nothing else.
//!
//! A fixed pool of boxes is spawned at startup (`MOST_DRAWN` bodies of at most
//! `MAX_PARTS` parts) and moved; nothing is spawned in a fight.
//!
//! **Stone magic is drawn here, plainly** (`sim::breed::stone`, `look::magic`,
//! `docs/world/creatures/magic/look-wants.md`): a creature's `look.stone.*`
//! parts are drawn in the stone's own grey, and through a stone windup they
//! swell and their seams warm to ember; a slab is a box, cupped at the chest
//! through a hurl's windup and in the air through its flight. The floor marks
//! are `beast::signs`'. No new material type: the standard material, one for
//! each creature slot so that one creature's windup does not light another's.
//!
//! **A swarm is drawn as its members** (round 4): one record in the snapshot,
//! so its body is not drawn, and a second fixed pool of `MAX_MITES` boxes
//! (every swarm of the Underfall at once, 430) is placed where
//! `view::wild::mites` says -- each the biggest part of the creature's own
//! body, at the swarm's heading. A blow is tested against the ground they are
//! spread on, with one health for them all; a swarm that dies is drawn as that body.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use look::brood::{self, Coat, Part};
use look::magic::{self, StoneTell};
use sim::beast::MAX_PARTS;
use sim::breed::Hide;
use sim::breed::world::{self, ALL, LIVE, Live, MOST_DRAWN, PartBox};

use crate::still::SkinMaterial;
use sim::fixed::Fx;
use view::wild::{Lain, MAX_MITES, Mite, mites};

/// One box of the pool: which body (a row of the place's kinds), which part.
#[derive(Component)]
pub struct Piece(pub usize, pub usize);

/// One member of a swarm of the pool.
#[derive(Component)]
pub struct MitePiece(pub usize, pub u8);

/// Part of an eye: which body, which side, and whether the pupil.
#[derive(Component)]
pub struct EyePiece(pub usize, pub usize, pub bool);

/// How finely a part's box is cut for its paint, at the least and the most.
const CUT: (f32, f32) = (4.0, 12.0);

/// How finely a box of one of a herd is cut.
const HERD_CUTS: usize = 2;

/// How finely a box of a member of a swarm is cut: not at all. There are up to
/// four hundred and thirty of them, and at this cut a box is twelve triangles.
const SWARM_CUTS: usize = 1;

/// How many vertices are painted in a frame, and then the box in hand is
/// finished: what keeps a place's painting out of any one frame.
const VERTICES_A_FRAME: usize = 2000;

/// One kind's skin, painted a box at a time: a box a part, one for a swarm's
/// member, and where its eyes are.
struct KindSkin {
    /// Its body at rest, and the extent of it: how long, how high, and where
    /// its lowest point is.
    rest: Vec<PartBox>,
    length: f32,
    height: f32,
    floor: f32,
    coat: Coat,
    /// How big a swarm's member is.
    member_size: Vec3,
    /// The boxes painted so far, in the order of the parts.
    parts: Vec<Handle<Mesh>>,
    /// Painted last.
    member: Option<Handle<Mesh>>,
    /// **One animal of a herd**, every box in one mesh, standing on nought and
    /// looking along `+x`; and what of it is painted so far.
    animal: Option<Handle<Mesh>>,
    whole: Option<Mesh>,
    hide: usize,
    head: Option<usize>,
    eye: brood::Eye,
    /// The school it wears, and the marking on each box of `rest`.
    school: Option<sim::breed::Magic>,
    marks: [Option<brood::Mark>; MAX_PARTS],
}

/// The box a stone creature has in its hand, or has thrown: one a slot.
#[derive(Component)]
pub struct Slab(pub usize);

#[derive(Resource)]
pub struct Coats {
    /// The skin of a body darkened round its gathering light, a slot each.
    pub(crate) dim: [Handle<SkinMaterial>; LIVE],
    /// Every kind's colours, shared out over the roster once.
    coats: &'static [Coat],
    /// A kind's skin, begun once its place keeps its creatures.
    skins: Vec<Option<KindSkin>>,
    /// A kind's flank, on the plain box, for what is not painted yet.
    plain: Vec<Handle<SkinMaterial>>,
    /// The plain box: a slab, and a stone indicator, whose colour is its
    /// material's.
    cube: Handle<Mesh>,
    /// A material a hide: how it takes the light. The colour is the mesh's.
    alive: [Handle<SkinMaterial>; Hide::ALL.len()],
    /// What the stone indicator parts of each live slot are drawn in: a
    /// material a slot, because a windup changes it.
    stone: [Handle<SkinMaterial>; LIVE],
    /// And those of a resting one, which never changes.
    stone_at_rest: Handle<SkinMaterial>,
    /// Eyes are lit from within, so they are found in the dark: one for each
    /// [`brood::Iris`], and the pupil.
    irises: [Handle<StandardMaterial>; brood::Iris::ALL.len()],
    pupil: Handle<StandardMaterial>,
}

fn srgb(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

/// The standard material a stone indicator is drawn in, for a tell.
fn stone_material(tell: &StoneTell) -> StandardMaterial {
    let glow = LinearRgba::from(srgb(tell.glow));
    StandardMaterial {
        base_color: srgb(tell.colour),
        emissive: LinearRgba::rgb(glow.red, glow.green, glow.blue) * 3.0,
        perceptual_roughness: 0.9,
        ..default()
    }
}

fn f(x: Fx) -> f32 {
    x.to_f32_for_render()
}

fn v(p: sim::V3) -> Vec3 {
    Vec3::new(f(p.x), f(p.y), f(p.z))
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut skins: ResMut<Assets<SkinMaterial>>,
) {
    // The skin the fighters and the grown creatures are drawn in, so the
    // boxes take a place's shade and its fill as every other body does.
    let mut body = |colour: brood::Rgb, (roughness, reflectance): (f32, f32)| {
        skins.add(crate::still::skin(StandardMaterial {
            base_color: srgb(colour),
            perceptual_roughness: roughness,
            reflectance,
            ..default()
        }))
    };
    // A painted mesh carries its own colour.
    let alive = std::array::from_fn(|i| body([1.0; 3], brood::sheen(Hide::ALL[i])));
    let dead = body(brood::DEAD, brood::DEAD_SHEEN);
    let coats = brood::coats();
    let plain = (0..ALL)
        .map(|k| {
            body(
                coats[k].flank,
                brood::sheen(world::genome_of(k).minors.hide),
            )
        })
        .collect();
    let cube = meshes.add(crate::shapes::soft_box(Vec3::ONE, 0.3, 6, None));
    let mut unlit = |c: brood::Rgb| {
        materials.add(StandardMaterial {
            base_color: srgb(c),
            unlit: true,
            ..default()
        })
    };
    let irises = brood::Iris::ALL.map(|i| unlit(i.colour()));
    let pupil = unlit(brood::PUPIL);
    let rest = magic::stone_tell(0.0, false);
    let stone = std::array::from_fn(|_| skins.add(crate::still::skin(stone_material(&rest))));
    let dim = std::array::from_fn(|_| {
        skins.add(crate::still::skin(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.8,
            reflectance: 0.2,
            ..default()
        }))
    });
    let stone_at_rest = skins.add(crate::still::skin(stone_material(&rest)));
    let slab = materials.add(StandardMaterial {
        base_color: srgb(magic::SLAB),
        // Lit a little from within, so it is found in the Underfall's dark.
        emissive: LinearRgba::from(srgb(magic::SLAB)) * 0.6,
        perceptual_roughness: 1.0,
        ..default()
    });
    for slot in 0..LIVE {
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(slab.clone()),
            Transform::default(),
            Visibility::Hidden,
            Slab(slot),
        ));
    }
    for body in 0..MOST_DRAWN {
        for part in 0..MAX_PARTS {
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(dead.clone()),
                Transform::default(),
                Visibility::Hidden,
                Piece(body, part),
            ));
        }
    }
    let ball = meshes.add(Sphere::new(1.0).mesh().uv(12, 8));
    for body in 0..MOST_DRAWN {
        for side in 0..2 {
            for pupil_of in [false, true] {
                commands.spawn((
                    Mesh3d(ball.clone()),
                    MeshMaterial3d(pupil.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    EyePiece(body, side, pupil_of),
                ));
            }
        }
    }
    for i in 0..MAX_MITES {
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(dead.clone()),
            Transform::default(),
            Visibility::Hidden,
            MitePiece(i, 0),
        ));
    }
    commands.insert_resource(Coats {
        coats,
        skins: (0..SKINS).map(|_| None).collect(),
        plain,
        cube,
        alive,
        stone,
        stone_at_rest,
        dim,
        irises,
        pupil,
    });
}

/// How many skins there are: a kind's own, and the first hunt's quarry's, which
/// has a body that is not its row's.
const SKINS: usize = sim::breed::homes::FIRST_SMALL[2] + 1;

/// Which skin a body wears: its row's, but for the first hunt's quarry, whose
/// body (its size, its plates, horns and spines) is its own.
fn skin_kind(kind: usize) -> usize {
    // (A small one shows its own body only for a dev pick, `BredStand1..3`.)
    if kind == sim::breed::homes::FIRST_HUNT
        || (sim::breed::homes::is_first_hunt_kind(kind) && sim::breed::stand::pick_of(kind) > 0)
    {
        kind
    } else {
        world::row_of(kind).min(ALL - 1)
    }
}

/// The colour of a point, linear, as a vertex carries it.
pub(crate) fn linear(c: brood::Rgb) -> [f32; 4] {
    let l = LinearRgba::from(srgb(c));
    [l.red, l.green, l.blue, 1.0]
}

impl Coats {
    /// Whether a skin is one of a bred body's (`cave::fill_bodies` caps the
    /// roofed fill on those and on no fighter's).
    pub(crate) fn holds(&self, id: AssetId<SkinMaterial>) -> bool {
        self.alive
            .iter()
            .chain(self.dim.iter())
            .chain(self.plain.iter())
            .chain(self.stone.iter())
            .chain(std::iter::once(&self.stone_at_rest))
            .any(|h| h.id() == id)
    }

    /// The skin a body of `kind` wears, alive or dead: the grown body's
    /// ([`crate::bredskin`]) as the boxes'.
    pub(crate) fn skin_of(&self, kind: usize) -> &Handle<SkinMaterial> {
        let hide = world::genome_of(kind).minors.hide;
        let at = Hide::ALL.iter().position(|h| *h == hide).unwrap_or(0);
        &self.alive[at]
    }
}

impl KindSkin {
    /// Measure a kind's body at rest; nothing is painted yet.
    fn begin(kind: usize, coat: Coat) -> KindSkin {
        let g = world::genome_of(kind);
        let live = world::Live {
            kind: kind as u8,
            health: 1,
            ..world::Live::EMPTY
        };
        let blank = PartBox {
            centre: sim::V3::ZERO,
            axes: [sim::V3::ZERO; 3],
            half: sim::V3::ZERO,
            name: "",
        };
        let mut boxes = [blank; MAX_PARTS];
        let n = world::boxes(&live, 0, sim::V3::ZERO, &mut boxes);
        let rest = boxes[..n].to_vec();
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for b in &rest {
            let (turn, size) = placed(b);
            let h = size * 0.5;
            let m = Mat3::from_quat(turn);
            let reach = m.x_axis.abs() * h.x + m.y_axis.abs() * h.y + m.z_axis.abs() * h.z;
            lo = lo.min(v(b.centre) - reach);
            hi = hi.max(v(b.centre) + reach);
        }
        KindSkin {
            length: (hi.x - lo.x).max(0.3),
            height: (hi.y - lo.y).max(0.1),
            floor: lo.y,
            coat,
            member_size: {
                let h = world::member_half(kind);
                Vec3::new(f(h.x), f(h.z), f(h.y)) * 2.0
            },
            parts: Vec::with_capacity(rest.len()),
            member: None,
            animal: None,
            whole: None,
            hide: Hide::ALL
                .iter()
                .position(|h| *h == g.minors.hide)
                .unwrap_or(0),
            head: rest.iter().position(|b| b.name == "head"),
            eye: brood::eyes(g),
            school: brood::accent_of(g),
            marks: match brood::accent_of(g) {
                Some(_) => brood::marks(&std::array::from_fn::<_, MAX_PARTS, _>(|i| {
                    rest.get(i).map_or(brood::Shape::NONE, brood::Shape::of)
                })),
                None => [None; MAX_PARTS],
            },
            rest,
        }
    }

    fn done(&self) -> bool {
        self.member.is_some()
    }

    /// Paint the next box, and say how many vertices it took: nought once
    /// every box is painted.
    fn paint_next(&mut self, kind: usize, meshes: &mut Assets<Mesh>) -> usize {
        let next = self.parts.len();
        let (part, centre, turn, size) = match self.rest.get(next) {
            Some(b) => {
                let (turn, size) = placed(b);
                (Part::of(b.name), v(b.centre), turn, size)
            }
            None if self.member.is_none() => {
                // A swarm's member is one small body of the kind's own coat.
                let size = self.member_size;
                let middle = Vec3::new(0.0, self.floor + size.y * 0.5, 0.0);
                (Part::Body, middle, Quat::IDENTITY, size)
            }
            None => return 0,
        };
        let cuts = (size.max_element() / self.length * 30.0).clamp(CUT.0, CUT.1) as usize;
        let on = (part, centre, turn, size);
        let (mesh, painted) = self.painted(kind, next, on, cuts);
        if next < self.rest.len() {
            self.parts.push(meshes.add(mesh));
            // One of a herd, or a member of a swarm, is the whole animal in
            // one mesh, cut coarse: there are dozens or hundreds of it.
            let herd = sim::breed::herd::is(kind, true);
            if herd || world::is_swarm(kind) {
                let cuts = if herd { HERD_CUTS } else { SWARM_CUTS };
                let (mut coarse, _) = self.painted(kind, next, on, cuts);
                coarse.transform_by(Transform {
                    translation: centre - Vec3::Y * self.floor,
                    rotation: turn,
                    scale: size,
                });
                match self.whole.as_mut() {
                    Some(whole) => whole.merge(&coarse).expect("boxes of one make"),
                    None => self.whole = Some(coarse),
                }
            }
        } else {
            self.member = Some(match self.whole.take() {
                Some(whole) => {
                    self.animal = Some(meshes.add(whole));
                    meshes.add(mesh)
                }
                None => meshes.add(mesh),
            });
        }
        painted
    }

    /// Box `next` of the body, painted: the mesh, a unit box before it is placed,
    /// and how many vertices it has.
    fn painted(
        &self,
        kind: usize,
        next: usize,
        (part, centre, turn, size): (Part, Vec3, Quat, Vec3),
        cuts: usize,
    ) -> (Mesh, usize) {
        let g = world::genome_of(kind);
        // The marking on this box; a swarm's member wears none.
        let mark = (next < self.rest.len()).then(|| self.marks[next]).flatten();
        let (mut mesh, mut at, normal, grid) = gridded(cuts, mark);
        // A crest or a frill that is thin one way is drawn as a fan, inside
        // its box. A swarm's member has no part's name.
        let name = self.rest.get(next).map_or("", |b| b.name);
        if fanned(name, size) {
            for p in &mut at {
                *p = scalloped(*p, size.x < size.z);
            }
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at.clone());
        }
        // A horn, a tusk or a spine is drawn to a point, inside its box.
        if brood::pointed(name) {
            for p in &mut at {
                *p = Vec3::from(brood::taper(p.to_array()));
            }
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at.clone());
        }
        let school = self.school;
        let colours: Vec<[f32; 4]> = at
            .iter()
            .zip(&normal)
            .zip(&grid)
            .map(|((p, n), d)| {
                let p = *p;
                let world = centre + turn * (p * size);
                let up = (turn * (*n / size.max(Vec3::splat(1e-3))))
                    .normalize_or_zero()
                    .y;
                let worn = school.zip(mark.and_then(|m| m.at(d.to_array())));
                linear(brood::paint(
                    &self.coat,
                    g,
                    part,
                    brood::Point {
                        at: [world.x, world.y - self.floor, world.z],
                        up,
                        local: (p * 2.0).to_array(),
                        length: self.length,
                        height: self.height,
                        size: size.to_array(),
                        worn,
                    },
                ))
            })
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        (mesh, at.len())
    }
}

/// **What a frame's painting may take, in order**: the awake kinds, and then
/// the place's sleeping ones only on a thread that has already built them.
/// The simulation keeps each kind's body per thread, this system moves between
/// threads, and beginning a kind a thread has not built costs that build
/// (about 10 ms). An awake kind's is paid by drawing it anyway.
fn painting_order(
    awake: impl Iterator<Item = usize>,
    place: std::ops::Range<usize>,
    warm: bool,
) -> impl Iterator<Item = usize> {
    awake.chain(place.filter(move |_| warm))
}

/// **A frame's painting**: the first kind in `order` not yet painted is begun
/// (and that is the frame's work: its body is measured), or has boxes painted
/// until [`VERTICES_A_FRAME`] are. `order` names the awake kinds first. The
/// vertices painted, or `None` when all of `order` is painted.
fn paint_some(
    coats: &[Coat],
    skins: &mut [Option<KindSkin>],
    mut order: impl Iterator<Item = usize>,
    meshes: &mut Assets<Mesh>,
) -> Option<usize> {
    let kind = order.find(|&k| !skins[k].as_ref().is_some_and(KindSkin::done))?;
    let Some(skin) = skins[kind].as_mut() else {
        let coat = if kind == sim::breed::homes::FIRST_HUNT
            || (sim::breed::homes::is_first_hunt_kind(kind) && sim::breed::stand::pick_of(kind) > 0)
        {
            // The first hunt's quarry, and a dev pick, have a coat of their own
            // genome's, not a row's.
            brood::coat_of_genome(&coat_genome(kind))
        } else {
            coats[world::row_of(kind).min(ALL - 1)]
        };
        skins[kind] = Some(KindSkin::begin(kind, coat));
        return Some(0);
    };
    let mut painted = 0;
    while painted < VERTICES_A_FRAME {
        match skin.paint_next(kind, meshes) {
            0 => break,
            n => painted += n,
        }
    }
    Some(painted)
}

/// A mesh, its positions, its normals and each vertex's place in the grid.
type Grid = (Mesh, Vec<Vec3>, Vec<Vec3>, Vec<Vec3>);

/// **A unit box with rounded edges, cut evenly**: the very surface of
/// `shapes::soft_box(Vec3::ONE, 0.3, ..)` -- the box a creature is drawn and
/// hit as -- with its vertices in a grid on each face. The soft box's own
/// crowd at its edges and leave a face's middle bare, which paint cannot be
/// put on. A marking's margin gets lines of its own, so it is as sharp on a
/// coarse box as on a fine one. The mesh, its positions and normals, and each
/// vertex's place in the grid (-1 to 1), which a marking is read off.
fn gridded(cuts: usize, mark: Option<brood::Mark>) -> Grid {
    // The soft box's surface is where this norm of a point is a half.
    const POWER: f32 = 2.0 / 0.3;
    let lines: [Vec<f32>; 3] = std::array::from_fn(|axis| {
        let mut l: Vec<f32> = (0..=cuts)
            .map(|i| i as f32 / cuts as f32 * 2.0 - 1.0)
            .collect();
        if let Some(m) = mark.filter(|m| m.axis == axis) {
            // Either side of the margin, and of the rim's far edge.
            for x in [m.from - brood::RIM, m.from] {
                for x in [x - 0.006, x + 0.006] {
                    let x = x * m.sign;
                    if x.abs() < 1.0 {
                        l.push(x);
                    }
                }
            }
            l.sort_by(f32::total_cmp);
        }
        l
    });
    let (mut at, mut normal, mut grid) = (Vec::new(), Vec::new(), Vec::new());
    let mut tris: Vec<u32> = Vec::new();
    for face in 0..6 {
        let (axis, sign) = (face / 2, if face % 2 == 0 { 1.0 } else { -1.0 });
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let base = at.len() as u32;
        for &u in &lines[a] {
            for &w in &lines[b] {
                let mut d = Vec3::ZERO;
                d[axis] = sign;
                d[a] = u;
                d[b] = w;
                grid.push(d);
                let norm = (0..3)
                    .map(|k| d[k].abs().powf(POWER))
                    .sum::<f32>()
                    .powf(1.0 / POWER);
                let p = d / norm * 0.5;
                at.push(p);
                let mut n = Vec3::ZERO;
                for k in 0..3 {
                    n[k] = p[k].signum() * (p[k] * 2.0).abs().powf(POWER - 1.0);
                }
                normal.push(n.normalize_or(Vec3::Y));
            }
        }
        let row = lines[b].len() as u32;
        for i in 0..lines[a].len() as u32 - 1 {
            for j in 0..row - 1 {
                let v = base + i * row + j;
                let (w, x, y) = (v + row, v + 1, v + row + 1);
                if sign > 0.0 {
                    tris.extend([v, w, y, v, y, x]);
                } else {
                    tris.extend([v, y, w, v, x, y]);
                }
            }
        }
    }
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at.clone())
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal.clone())
    .with_inserted_indices(Indices::U32(tris));
    (mesh, at, normal, grid)
}

/// Whether a part is drawn as a fan of tissue rather than its whole box.
fn fanned(name: &str, size: Vec3) -> bool {
    (name.ends_with("crest") || name.ends_with("frill")) && brood::fan(size.to_array())
}

/// **A point of the unit box, moved in to make a fan of it**: narrow at the
/// root, its top rounded and scalloped. Never outside the box, and the face
/// still covers most of it (a test holds it). `along_thin`: the box is thin
/// along the body, so the fan's width is its `z`; else its `x`.
fn scalloped(p: Vec3, along_thin: bool) -> Vec3 {
    let mut q = p;
    let lat = if along_thin { p.z } else { p.x } * 2.0;
    let rise = p.y + 0.5;
    let top =
        1.0 - 0.09 * lat.abs().powi(4) - 0.06 * (lat * std::f32::consts::PI * 2.5).sin().abs();
    q.y = -0.5 + rise * top;
    let t = (rise / 0.55).clamp(0.0, 1.0);
    let wide = 0.82 + 0.18 * t * t * (3.0 - 2.0 * t);
    if along_thin {
        q.z *= wide;
    } else {
        q.x *= wide;
    }
    q
}

/// How a part's box is turned and how big it is: its unit box's `x` along its
/// axis, `y` up and `z` across. `IDENTITY` and nothing for a box with no axis.
pub(crate) fn placed(b: &PartBox) -> (Quat, Vec3) {
    let along = v(b.axes[0]).normalize_or_zero();
    let up = (v(b.axes[2]) - along * v(b.axes[2]).dot(along)).normalize_or_zero();
    if along == Vec3::ZERO || up == Vec3::ZERO {
        return (Quat::IDENTITY, Vec3::ZERO);
    }
    (
        Quat::from_mat3(&Mat3::from_cols(along, up, along.cross(up))),
        Vec3::new(f(b.half.x) * 2.0, f(b.half.z) * 2.0, f(b.half.y) * 2.0),
    )
}

/// Put every member of every swarm where its record says: the swarm's
/// own body, which a blow is tested against, is not drawn while it lives.
pub fn place_mites(
    sim: Res<crate::Sim>,
    storey: Res<crate::storey::Storey>,
    coats: Res<Coats>,
    mut pieces: Query<(
        &mut MitePiece,
        &mut Transform,
        &mut Visibility,
        &mut Mesh3d,
        &mut MeshMaterial3d<SkinMaterial>,
    )>,
    mut scratch: Local<Vec<Mite>>,
    mut lain: Local<Lain>,
) {
    let w = &sim.cur;
    scratch.resize(MAX_MITES, Mite::default());
    let n = if w.bred.on && !storey.bowl() {
        let ground = w.terrain();
        let n = mites(w, &ground, &mut scratch);
        lain.lay(w, &ground, &mut scratch[..n]);
        n
    } else {
        0
    };
    if n == 0 {
        for (_, _, mut visible, _, _) in pieces.iter_mut() {
            if *visible != Visibility::Hidden {
                *visible = Visibility::Hidden;
            }
        }
        return;
    }
    let mut sizes = [Vec3::ZERO; ALL];
    for kind in world::drawn_in(w.arena).filter(|&k| world::is_swarm(k)) {
        let h = world::member_half(kind);
        sizes[kind] = Vec3::new(f(h.x) * 2.0, f(h.z) * 2.0, f(h.y) * 2.0);
    }
    for (mut piece, mut transform, mut visible, mut mesh, mut material) in pieces.iter_mut() {
        let Some(m) = scratch[..n].get(piece.0) else {
            if *visible != Visibility::Hidden {
                *visible = Visibility::Hidden;
            }
            continue;
        };
        let kind = (m.kind as usize).min(ALL - 1);
        piece.1 = kind as u8;
        let turns = m.yaw * std::f32::consts::TAU;
        let along = Vec3::new(turns.cos(), 0.0, turns.sin());
        let side = along.cross(Vec3::Y);
        *transform = Transform {
            translation: Vec3::from(m.at),
            rotation: Quat::from_mat3(&Mat3::from_cols(along, Vec3::Y, side)),
            scale: sizes[kind],
        };
        let skin = coats.skins[kind].as_ref();
        let animal = skin.and_then(|s| s.animal.as_ref());
        if !m.whole {
            // A member of a swarm is the animal at its own size, standing on
            // `at`; over on its back once it is struck off.
            if animal.is_some() {
                transform.scale = Vec3::ONE;
                if m.over > 0.0 {
                    let high = f(world::size_of(kind).1);
                    let turn = Quat::from_rotation_x(m.over * std::f32::consts::FRAC_PI_2);
                    // Rolled about its middle, not its feet.
                    let middle = Vec3::Y * high * 0.5;
                    let rolled = transform.rotation * turn * middle;
                    transform.translation += middle - rolled;
                    transform.rotation *= turn;
                }
            }
        } else {
            // Whole, and over on its side when it is dead. Till it is painted, a
            // plain box as big as its trunk.
            let grown = f(sim::tuning::herd_long_each()) / f(world::size_of(kind).0).max(0.1);
            let long = f(sim::tuning::herd_long_each());
            transform.scale = match animal {
                Some(_) => Vec3::splat(grown),
                None => Vec3::new(long, long * 0.4, long * 0.4),
            };
            transform.rotation *= Quat::from_rotation_x(m.over * std::f32::consts::FRAC_PI_2);
        }
        let painted = skin.and_then(|s| Some((animal.or(s.member.as_ref())?, s.hide)));
        let (member, skin) = match painted {
            Some((member, hide)) => (member, &coats.alive[hide]),
            None => (&coats.cube, &coats.plain[kind]),
        };
        if mesh.0 != *member {
            mesh.0 = member.clone();
        }
        material.0 = skin.clone();
        *visible = Visibility::Inherited;
    }
}

/// What a body of the pool was last put to: the record and the map's origin it
/// was posed from, and how many of its boxes were painted. The same again is
/// the same picture, so nothing of it is touched.
type Posed = (Live, sim::V3, usize, u32);

/// What [`place`] keeps from one frame to the next: each body's last posing,
/// and room to pose into.
#[derive(Default)]
pub struct Bodies {
    posed: Vec<Option<Posed>>,
    boxes: Vec<([PartBox; MAX_PARTS], usize)>,
}

const BLANK: PartBox = PartBox {
    centre: sim::V3::ZERO,
    axes: [sim::V3::ZERO; 3],
    half: sim::V3::ZERO,
    name: "",
};

/// Put every box of every creature where its record says, awake or resting.
#[allow(clippy::too_many_arguments)]
pub fn place(
    sim: Res<crate::Sim>,
    herd: Res<crate::bredskin::Herd>,
    stricken: Res<crate::hitfx::Stricken>,
    mut coats: ResMut<Coats>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SkinMaterial>>,
    boom: Res<crate::beast::Boom>,
    mut cut: Local<Vec<bool>>,
    mut worn: Local<[Option<StoneTell>; LIVE]>,
    mut kept: Local<Bodies>,
    camera: Query<&GlobalTransform, With<crate::MainCamera>>,
    storey: Res<crate::storey::Storey>,
    mut pieces: Query<(
        &Piece,
        &mut Transform,
        &mut Visibility,
        &mut Mesh3d,
        &mut MeshMaterial3d<SkinMaterial>,
    )>,
    mut eyes: Query<
        (
            &EyePiece,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<Piece>,
    >,
) {
    let w = &sim.cur;
    let Bodies { posed, boxes } = &mut *kept;
    posed.resize(MOST_DRAWN, None);
    boxes.resize(MOST_DRAWN, ([BLANK; MAX_PARTS], 0));
    if !w.bred.on || storey.bowl() {
        posed.fill(None);
        for (_, _, mut visible, _, _) in pieces.iter_mut() {
            *visible = Visibility::Hidden;
        }
        for (_, _, mut visible, _) in eyes.iter_mut() {
            *visible = Visibility::Hidden;
        }
        return;
    }
    let origin = w.map_origin();
    let ground = w.terrain();
    let high = world::on_the_lid(w);
    // Every body to draw this frame, a row of the place's kinds each: the
    // resting ones as far as the simulation counts one as seen.
    let eye = camera
        .single()
        .map_or_else(|_| v(w.players[0].pos), |c| c.translation());
    let mut rows = w.bred.drawn(w.arena);
    let shown: [Option<Live>; MOST_DRAWN] = std::array::from_fn(|_| {
        let kind = rows.next()?;
        let live = w
            .bred
            .body_of(kind, w.frame as i32, origin, &ground, high)?;
        let awake = w.bred.slot_of(kind).is_some();
        (awake || v(live.pos()).distance(eye) < f(world::SEEN_FROM)).then_some(live)
    });
    // The skins, a little of them each frame: the awake kinds first, then the
    // nearest resting one that is not painted, then the rest of the place's.
    let awake = w
        .bred
        .live
        .iter()
        .filter(|l| l.here())
        .map(|l| skin_kind(l.kind as usize));
    let kinds = world::kinds_of(w.arena);
    // The Underfall's kinds are the table's first rows, the Wood's after them.
    let warm = if kinds.start == 0 {
        world::is_warm()
    } else {
        world::is_wood_warm()
    };
    let coats = &mut *coats;
    let nearest = shown
        .iter()
        .flatten()
        .filter(|l| {
            !coats.skins[skin_kind(l.kind as usize)]
                .as_ref()
                .is_some_and(KindSkin::done)
        })
        .min_by(|a, b| {
            let off = |l: &Live| v(l.pos()).distance(eye);
            off(a).total_cmp(&off(b))
        })
        .map(|l| skin_kind(l.kind as usize));
    // The first hunt's quarry has a body of its own, painted when it is laid.
    let laid = w.bred.first_hunt != sim::breed::world::FirstHunt::Off;
    paint_some(
        coats.coats,
        &mut coats.skins,
        painting_order(
            awake.chain(nearest).chain(
                (sim::breed::homes::FIRST_HUNT..=sim::breed::homes::FIRST_SMALL[2]).filter(
                    move |&k| {
                        laid && (k == sim::breed::homes::FIRST_HUNT
                            || sim::breed::stand::pick_of(k) > 0)
                    },
                ),
            ),
            kinds,
            warm,
        ),
        &mut meshes,
    );
    // What each slot's stone indicator is doing: swelling and warming
    // through a stone windup, resting in grey otherwise.
    let now = w.frame as i32;
    let tells: [StoneTell; LIVE] = std::array::from_fn(|slot| {
        match world::stone_cue(&w.bred.live[slot], now, origin, &ground) {
            Some(c) => magic::stone_tell(f(c.progress), c.live),
            None => magic::stone_tell(0.0, false),
        }
    });
    for slot in 0..LIVE {
        if worn[slot] != Some(tells[slot]) {
            if let Some(m) = materials.get_mut(&coats.stone[slot]) {
                m.base = stone_material(&tells[slot]);
            }
            worn[slot] = Some(tells[slot]);
        }
    }
    // Which bodies have changed since they were last put anywhere.
    let mut moved = [false; MOST_DRAWN];
    for (body, live) in shown.iter().enumerate() {
        let now = live.map(|l| {
            let painted = coats.skins[skin_kind(l.kind as usize)]
                .as_ref()
                .map_or(0, |s| s.parts.len());
            // A grown body arriving for the kind hides its boxes, resting
            // or not.
            let grown = herd.draws(skin_kind(l.kind as usize)) as usize * 2 * MAX_PARTS;
            (
                l,
                origin,
                painted + grown,
                stricken.bred(w, l.kind as usize).stamp,
            )
        });
        if posed[body] == now {
            continue;
        }
        posed[body] = now;
        moved[body] = true;
        let (into, n) = &mut boxes[body];
        *n = live.map_or(0, |l| {
            let n = world::boxes(&l, w.frame as i32, origin, into);
            view::wild::fall(&l, &ground, &mut into[..n]);
            crate::flash::swell_gland(w, &l, &mut into[..n]);
            n
        });
        if let Some(l) = live
            && let Some(dim) = crate::flash::body_dim(w, l)
            && let Some(slot) = w.bred.slot_of(l.kind as usize)
        {
            // The body darkens a little round its gathering light.
            let want = Color::srgb(dim, dim, dim);
            if materials
                .get(&coats.dim[slot])
                .is_some_and(|m| m.base.base_color != want)
                && let Some(m) = materials.get_mut(&coats.dim[slot])
            {
                m.base.base_color = want;
            }
        }
    }
    cut.resize(MOST_DRAWN * MAX_PARTS, false);
    for (piece, mut transform, mut visible, mut mesh, mut material) in pieces.iter_mut() {
        let Piece(body, part) = *piece;
        let at = body * MAX_PARTS + part;
        // **Drawn away where the camera's arm runs through it**, so a body
        // beside the fighter does not fill the screen between the eye and them
        // (the owner's close-range camera). Not the gland, which is the
        // flash's warning, and not a part this frame did not put anywhere
        // unless the arm has moved on it.
        let through = |t: &Transform| {
            boom.cuts(
                t.translation,
                t.rotation * Vec3::X,
                t.rotation * Vec3::Y,
                t.scale,
            ) && !boxes[body].0[part.min(MAX_PARTS - 1)]
                .name
                .starts_with("gland")
        };
        if !moved[body] {
            // Not put anywhere afresh: only the arm can have changed.
            if cut[at] && !through(&transform) {
                *visible = Visibility::Inherited;
                cut[at] = false;
            } else if !cut[at] && *visible == Visibility::Inherited && through(&transform) {
                *visible = Visibility::Hidden;
                cut[at] = true;
            }
            continue;
        }
        cut[at] = false;
        let Some(live) = shown[body].as_ref().filter(|_| part < boxes[body].1) else {
            if *visible != Visibility::Hidden {
                *visible = Visibility::Hidden;
            }
            continue;
        };
        let slot = w.bred.slot_of(live.kind as usize);
        // A swarm is drawn as its members (`place_mites`), alive or dead.
        if world::is_swarm(live.kind as usize) {
            *visible = Visibility::Hidden;
            continue;
        }
        let b = &boxes[body].0[part];
        let (turn, size) = placed(b);
        if size == Vec3::ZERO {
            *visible = Visibility::Hidden;
            continue;
        }
        let kind = world::row_of(live.kind as usize).min(ALL - 1);
        let skin_at = skin_kind(live.kind as usize);
        // A grown body stands in for every box but the stone's
        // (`crate::bredskin`).
        if herd.draws(skin_at) && !b.name.starts_with("look.stone.") {
            *visible = Visibility::Hidden;
            continue;
        }
        let skin = coats.skins[skin_at].as_ref();
        // A stone look is the stone's, and swells through a stone windup.
        let stone = live.alive() && b.name.starts_with("look.stone.");
        let swell = match slot {
            Some(slot) if stone => tells[slot].swell,
            _ => 1.0,
        };
        *transform = Transform {
            translation: v(b.centre),
            rotation: turn,
            scale: size * swell,
        };
        // Not painted yet: the plain box in the flank's colour.
        let own = skin.and_then(|s| Some((s.parts.get(part)?, s.hide)));
        let painted = match own {
            Some((painted, _)) if !stone => painted,
            _ => &coats.cube,
        };
        if mesh.0 != *painted {
            mesh.0 = painted.clone();
        }
        let dimmed = slot.filter(|_| crate::flash::body_dim(w, live).is_some());
        material.0 = if let (Some(slot), Some(_), false) = (dimmed, own, stone) {
            coats.dim[slot].clone()
        } else if stone {
            slot.map_or(&coats.stone_at_rest, |s| &coats.stone[s])
                .clone()
        } else if let Some((_, hide)) = own {
            coats.alive[hide].clone()
        } else {
            coats.plain[kind].clone()
        };
        *visible = Visibility::Inherited;
        if through(&transform) {
            *visible = Visibility::Hidden;
            cut[at] = true;
        }
    }
    // Two eyes on the head of each creature that stands as one body.
    for (eye, mut transform, mut visible, mut material) in eyes.iter_mut() {
        let EyePiece(body, side, pupil) = *eye;
        if !moved[body] {
            continue;
        }
        let kind = shown[body].map_or(0, |l| skin_kind(l.kind as usize));
        let seen = shown[body]
            .filter(|l| l.alive() && world::swarm_of(l).is_none())
            .and_then(|l| coats.skins[skin_kind(l.kind as usize)].as_ref())
            .and_then(|skin| Some((skin, skin.head.filter(|&h| h < boxes[body].1)?)));
        let Some((skin, head)) = seen.filter(|(s, _)| !pupil || s.eye.pupil) else {
            *visible = Visibility::Hidden;
            continue;
        };
        let b = &boxes[body].0[head];
        let (turn, size) = placed(b);
        let out = if side == 0 { -1.0 } else { 1.0 };
        let r = (size.y.min(size.z) * 0.5 * skin.eye.size).clamp(0.035, 0.24);
        // Forward and high on the side of the head, standing a little proud.
        let wide = herd.eye_out(kind);
        // A grown head's eyes are set into its skin, further back than a
        // box's, which stand proud on its side.
        let mut at = match wide {
            Some(wide) => {
                let [along, up] = crate::bredskin::EYE_AT;
                Vec3::new(along, up, out * (wide - r * 0.4 / size.z.max(1e-3))) * size
            }
            None => Vec3::new(0.24, 0.14, 0.47 * out) * size,
        };
        if pupil {
            at += Vec3::new(r * 0.25, 0.0, r * 0.62 * out);
        }
        *transform = Transform {
            translation: v(b.centre) + turn * at,
            rotation: turn,
            scale: if pupil {
                Vec3::new(r * 0.42, r * 0.62, r * 0.42)
            } else {
                Vec3::new(r, r, r * 0.75)
            },
        };
        material.0 = if pupil {
            coats.pupil.clone()
        } else {
            coats.irises[skin.eye.iris as usize].clone()
        };
        *visible = Visibility::Inherited;
    }
}

/// **The slab a stone creature holds, and throws**: cupped at the chest
/// through a hurl's windup, in the air through its flight (the cue's, which is
/// where the blow is). Hidden otherwise.
pub fn place_slabs(
    sim: Res<crate::Sim>,
    storey: Res<crate::storey::Storey>,
    mut slabs: Query<(&Slab, &mut Transform, &mut Visibility)>,
) {
    let w = &sim.cur;
    let ground = w.terrain();
    let origin = w.map_origin();
    let now = w.frame as i32;
    for (slab, mut transform, mut visible) in slabs.iter_mut() {
        let cue = (w.bred.on && !storey.bowl())
            .then(|| world::stone_cue(&w.bred.live[slab.0], now, origin, &ground))
            .flatten()
            .and_then(|c| c.slab.map(|s| (c, s)));
        let Some((cue, (at, radius))) = cue else {
            if *visible != Visibility::Hidden {
                *visible = Visibility::Hidden;
            }
            continue;
        };
        // A cupped slab grows in the hand as the windup goes; in the air it is
        // the size the blow is.
        let size = f(radius) * 2.0 * (0.4 + 0.6 * f(cue.progress));
        *transform = Transform {
            translation: v(at),
            rotation: Quat::from_rotation_y(cue.frame as f32 * 0.12),
            scale: Vec3::new(size, size * 0.7, size * 0.9),
        };
        *visible = Visibility::Inherited;
    }
}

/// The genome a body's coat is worked out from: the first hunt's quarry's is the
/// generator's draw (`first_hunt::drawn`), so a gene the hunt needs of its mind
/// does not move its colour; any other body's is its own.
pub(crate) fn coat_genome(kind: usize) -> sim::breed::Genome {
    if kind == sim::breed::homes::FIRST_HUNT && sim::breed::stand::pick_of(kind) == 0 {
        sim::breed::first_hunt::drawn()
    } else {
        *world::genome_of(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fan stays inside the box a blow is tested against and covers most
    /// of its face.
    #[test]
    fn a_fan_fills_most_of_its_box_and_never_leaves_it() {
        const N: usize = 200;
        let at = |i: usize, j: usize| {
            let f = |k: usize| k as f32 / N as f32 - 0.5;
            scalloped(Vec3::new(0.0, f(j), f(i)), true)
        };
        // The face, a quad at a time: twice each's area by the shoelace.
        let mut area = 0.0;
        for i in 0..N {
            for j in 0..N {
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let twice: f32 = (0..4)
                    .map(|k| q[k].z * q[(k + 1) % 4].y - q[(k + 1) % 4].z * q[k].y)
                    .sum();
                area += twice.abs() * 0.5;
                for p in q {
                    assert!(p.abs().max_element() <= 0.5 + 1e-5, "{p}");
                }
            }
        }
        assert!(area > 0.85, "{area}");
    }

    /// Every kind of the Underfall gets painted, the awake one first, and no
    /// frame paints more than its share and the box in hand.
    #[test]
    fn a_places_skins_are_painted_a_little_at_a_time_the_awake_first() {
        let mut meshes = Assets::<Mesh>::default();
        let mut skins: Vec<Option<KindSkin>> = (0..ALL).map(|_| None).collect();
        let awake = 7;
        let order = || std::iter::once(awake).chain(0..3);
        let mut frames = 0;
        let coats = brood::coats();
        while let Some(painted) = paint_some(coats, &mut skins, order(), &mut meshes) {
            assert!(painted < VERTICES_A_FRAME + 6 * 17 * 17);
            let others = skins.iter().take(3).any(Option::is_some);
            assert!(!others || skins[awake].as_ref().is_some_and(KindSkin::done));
            frames += 1;
            assert!(frames < 1000);
        }
        for k in order() {
            let s = skins[k].as_ref().expect("begun");
            assert_eq!(s.parts.len(), s.rest.len());
            assert!(s.member.is_some());
        }
    }

    #[test]
    fn a_thread_that_has_built_nothing_begins_no_sleeping_kind() {
        // The harness gives a test its own thread: nothing is built on it.
        assert!(!world::is_warm());
        let mut meshes = Assets::<Mesh>::default();
        let mut skins: Vec<Option<KindSkin>> = (0..ALL).map(|_| None).collect();
        let order = || painting_order([7].into_iter(), 0..world::KINDS, world::is_warm());
        let coats = brood::coats();
        while paint_some(coats, &mut skins, order(), &mut meshes).is_some() {}
        let begun: Vec<usize> = (0..ALL).filter(|&k| skins[k].is_some()).collect();
        assert_eq!(begun, [7]);
        // Warm, the sleeping ones follow.
        world::warm();
        assert_eq!(order().count(), 1 + world::KINDS);
    }

    /// What painting the Underfall costs, frame by frame:
    /// `cargo test --release -p game --bin game skin_paint_report -- --ignored --nocapture`
    #[test]
    #[ignore = "a report"]
    fn skin_paint_report() {
        let mut meshes = Assets::<Mesh>::default();
        let mut skins: Vec<Option<KindSkin>> = (0..ALL).map(|_| None).collect();
        let coats = brood::coats();
        for pass in ["cold", "warm"] {
            skins.iter_mut().for_each(|s| *s = None);
            meshes = Assets::default();
            let (mut ms, mut begins) = (Vec::new(), Vec::new());
            loop {
                let from = std::time::Instant::now();
                let painted = paint_some(coats, &mut skins, 0..world::KINDS, &mut meshes);
                let t = from.elapsed().as_secs_f64() * 1000.0;
                match painted {
                    None => break,
                    Some(0) => begins.push(t),
                    Some(_) => ms.push(t),
                }
            }
            let most = |v: &[f64]| v.iter().cloned().fold(0.0, f64::max);
            let sum = |v: &[f64]| v.iter().sum::<f64>();
            let (mut verts, mut bytes) = (0, 0);
            for (_, m) in meshes.iter() {
                verts += m.count_vertices();
                bytes += m.get_vertex_buffer_size() + m.indices().map_or(0, |i| i.len() * 4);
            }
            eprintln!(
                "{pass}: {} meshes, {verts} vertices, {bytes} bytes; {:.1} ms in all; \
                 {} begin frames, worst {:.2} ms; {} paint frames, worst {:.2} ms",
                meshes.len(),
                sum(&ms) + sum(&begins),
                begins.len(),
                most(&begins),
                ms.len(),
                most(&ms),
            );
        }
        // And the large kinds `docs/world/look15/bodies` times a frame with.
        for k in [7, 11, 14, 29] {
            if let Some(s) = &skins[k] {
                let n: usize = s
                    .parts
                    .iter()
                    .filter_map(|h| meshes.get(h))
                    .map(Mesh::count_vertices)
                    .sum();
                let plain = crate::shapes::soft_box(Vec3::ONE, 0.3, 6, None).count_vertices()
                    * s.rest.len();
                eprintln!(
                    "kind {k}: {} boxes, {n} vertices painted, {plain} plain",
                    s.rest.len()
                );
            }
        }
    }

    /// The painted box is the box that was there: the same surface, facing
    /// out.
    #[test]
    fn the_painted_box_is_the_soft_box() {
        let (mesh, at, normal, _) = gridded(6, None);
        for (p, n) in at.iter().zip(&normal) {
            let r: f32 = (0..3).map(|k| (p[k] * 2.0).abs().powf(2.0 / 0.3)).sum();
            assert!((r - 1.0).abs() < 1e-3, "{p}");
            assert!(n.dot(*p) > 0.0);
        }
        let Some(Indices::U32(t)) = mesh.indices() else {
            panic!("indices");
        };
        for t in t.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| at[t[k] as usize]);
            assert!((b - a).cross(c - a).dot(a + b + c) >= 0.0);
        }
    }
}
