//! **The quarry's tail, drawn** (`sim::breed::quarry`,
//! `docs/world/creatures/quarry/design.md`).
//!
//! As the bred creatures are (`crate::wild`), the body drawn is the body
//! fought: the simulation's own boxes, moved each frame, and **the armour is
//! what is seen**: a back plate and a plate down each flank of every piece,
//! each a flat-cut scute whose chipped trailing edge stands over the one after
//! it, on a hide that is pale underneath. Every colour of it is
//! `look::hide`'s, painted into the vertices here at startup. A cracked
//! piece's three plates are split across, darkened and scratched pale; one whose plate is off is raw red all round, which is
//! told from any side. The ground works before the tail comes out of it and stays thrown up
//! round its root, and a ring of dust stands where a slam's shake reaches, on
//! the frame it strikes: a blow with nothing to see is one nobody can answer.
//!
//! **Never a wall in front of the eye**: a piece that stands on the line from
//! the eye to the fighter, or about the eye, is drawn see-through in its own
//! colours (`view::through`), so a plate still shows whole, cracked, open or
//! off. The camera is not moved: aiming starts from it.
//!
//! Everything is spawned at startup, hidden, in the fighters' own material
//! type, so it is warmed with the rest (`crate::warm`) and nothing is made in
//! a fight.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::PrimitiveTopology;
use bevy::render::view::VisibilitySystems;
use look::hide::{self, Facet, Tailpiece};
use sim::beast::MAX_PARTS;
use sim::breed::quarry::{self, Doing, PLATES, Plate, Tail};
use sim::breed::world::{self, Live, PartBox};
use sim::tuning as t;
use view::through::{Faint, LEVELS, wanted};

use crate::still::{SkinMaterial, skin};

/// Seam strokes on one cracked plate, and the plates of a piece.
const SEAMS: usize = 3;
const FACES: usize = 3;
/// Puffs of dust in the ring where the ground shakes, and frames they stand.
const PUFFS: usize = 56;
const DUST: i32 = 24;
/// Clods in the ring round the root, and in the middle of it.
const RING: usize = 18;
const HEAP: usize = 8;

#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One of the simulation's boxes, by its place among them.
    Box(usize),
    /// The flank plates the boxes have no room for: piece and side.
    Flank(usize, usize),
    /// A crack's stroke: piece, which of its plates, which stroke.
    Seam(usize, usize, usize),
    Clod(usize),
    /// The dark swelling over where it is.
    Swell,
    /// Where the shake reaches: the line of it, and the dust along it.
    Ring,
    Puff(usize),
}

/// A scute is drawn a little longer than its box, so that each lies over the
/// root end of the next.
const LAPS: f32 = 1.13;

/// How thick a paint is at each step of faintness.
const SHOWN: [f32; LEVELS] = [1.0, 0.55, 0.3, 0.14];

/// A colour at every step of faintness, solid first.
type Steps = [Handle<SkinMaterial>; LEVELS];

#[derive(Resource)]
pub struct Paints {
    plate: Steps,
    cracked: Steps,
    core: Steps,
    bone: Steps,
    raw: Steps,
    seam: Steps,
}

/// The meshes it is drawn in, each painted for its place along the tail.
#[derive(Resource)]
pub struct Shapes {
    core: Vec<Handle<Mesh>>,
    /// Whole, and cracked.
    back: Vec<[Handle<Mesh>; 2]>,
    flank: Vec<[[Handle<Mesh>; 2]; 2]>,
    socket: Handle<Mesh>,
    keel: Handle<Mesh>,
}

/// A noise, nought to one, at a point: the same every run.
fn grit(p: Vec3, seed: u32) -> f32 {
    let hash = |x: i32, y: i32, z: i32| -> f32 {
        let mut h = (x as u32).wrapping_mul(0x8da6_b343)
            ^ (y as u32).wrapping_mul(0xd816_3841)
            ^ (z as u32).wrapping_mul(0xcb1a_b31f)
            ^ seed.wrapping_mul(0x9e37_79b9);
        h ^= h >> 13;
        h = h.wrapping_mul(0x5bd1_e995);
        h ^= h >> 15;
        (h & 0xffff) as f32 / 65535.0
    };
    let f = p.floor();
    let (x, y, z) = (f.x as i32, f.y as i32, f.z as i32);
    let t = p - f;
    let w = |a: f32, b: f32, k: f32| a + (b - a) * k;
    let at = |dy: i32, dz: i32| w(hash(x, y + dy, z + dz), hash(x + 1, y + dy, z + dz), t.x);
    w(w(at(0, 0), at(1, 0), t.y), w(at(0, 1), at(1, 1), t.y), t.z)
}

/// The columns a scute is cut into across, and how high its top stands at
/// each, of a box a unit across: bevelled edges, two flat faces and a keel.
const COLUMNS: [(f32, f32); 11] = [
    (-0.5, -0.08),
    (-0.465, 0.01),
    (-0.38, 0.22),
    (-0.2, 0.28),
    (-0.045, 0.34),
    (0.0, 0.54),
    (0.045, 0.34),
    (0.2, 0.28),
    (0.38, 0.22),
    (0.465, 0.01),
    (0.5, -0.08),
];

/// One ring of a piece: its points across, `[x, y, z]`.
type Ring = Vec<[f32; 3]>;

/// **A piece from its rings**, front to rear, each a loop going up its near
/// side, over the top and back underneath. Every triangle has its own points,
/// so each is flat and the line where two meet is sharp. `facet` says which
/// flat lies between ring `i` and the next, from point `j` to the next.
fn faceted(
    part: Tailpiece,
    rings: &[Ring],
    facet: impl Fn(usize, usize) -> Facet,
    u: f32,
    seed: u32,
) -> Mesh {
    let (mut at, mut colours) = (Vec::new(), Vec::new());
    let mut triangle = |p: [[f32; 3]; 3], of: Facet| {
        let middle = (Vec3::from(p[0]) + Vec3::from(p[1]) + Vec3::from(p[2])) / 3.0;
        for q in p {
            let n = grit(Vec3::from(q).lerp(middle, 0.3) * 5.0, seed);
            let [r, g, b] = hide::tail(part, of, u, n);
            at.push(q);
            colours.push(Color::srgb(r, g, b).to_linear().to_f32_array());
        }
    };
    let n = rings[0].len();
    for i in 0..rings.len() - 1 {
        for j in 0..n {
            let k = (j + 1) % n;
            let (a, b, c, d) = (rings[i][j], rings[i][k], rings[i + 1][k], rings[i + 1][j]);
            triangle([a, b, d], facet(i, j));
            triangle([b, c, d], facet(i, j));
        }
    }
    // The two ends.
    for (ring, rear) in [(&rings[0], false), (&rings[rings.len() - 1], true)] {
        let sum: Vec3 = ring.iter().map(|p| Vec3::from(*p)).sum();
        let middle = (sum / n as f32).to_array();
        for j in 0..n {
            let (a, b) = (ring[j], ring[(j + 1) % n]);
            let of = if rear { Facet::Wall } else { Facet::Tuck };
            triangle(if rear { [middle, a, b] } else { [middle, b, a] }, of);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh.compute_flat_normals();
    mesh
}

/// **A scute**: a slab with a keel along it and bevelled edges, thin where it
/// tucks under the one before and thick at its trailing edge, which is chipped
/// differently on each piece. `low` is which side of it drags on the ground,
/// one or less one, nought for neither. A cracked one is split across, its far
/// half dropped, and chipped far more.
fn scute(part: Tailpiece, low: i8, cracked: bool, u: f32, seed: u32) -> Mesh {
    let luck = |k: u32| grit(Vec3::new(k as f32 * 7.3, 0.5, 0.5), seed);
    // How far short of the box's end its trailing edge is, at each column.
    let mut short = COLUMNS.map(|(z, _)| 0.42 * (2.0 * z.abs()));
    let chips = if cracked { 5 } else { 2 };
    for k in 0..chips {
        let column = [2, 3, 4, 6, 7, 8, 1, 9][(luck(k) * 7.99) as usize];
        short[column] += 0.08 + 0.09 * luck(k + 20);
    }
    // Where the split crosses each column.
    let split: [f32; 11] =
        std::array::from_fn(|j| -0.06 + 0.2 * (luck(40 + j as u32) - 0.5) + 0.01 * j as f32);
    // Each ring at a column: where along, and how much of the full height.
    let along = |ring: usize, j: usize| -> (f32, f32) {
        let rear = 0.5 - short[j];
        let cut = split[j];
        match (cracked, ring) {
            (_, 0) => (-0.5, 0.25),
            (_, 1) => (-0.34, 0.55),
            (false, 2) => (rear - 0.3, 0.88),
            (false, 3) => (rear - 0.27, 0.89),
            (false, 4) => (rear - 0.08, 1.0),
            (false, _) => (rear, 0.74),
            (true, 2) => (cut - 0.085, 0.88),
            (true, 3) => (cut - 0.04, 0.84),
            (true, 4) => (cut, 0.38),
            (true, 5) => (cut + 0.04, 0.7),
            (true, 6) => (cut + 0.085, 0.74),
            (true, 7) => (rear - 0.08, 0.82),
            (true, _) => (rear, 0.6),
        }
    };
    let rings: Vec<Ring> = (0..if cracked { 9 } else { 6 })
        .map(|i| {
            let mut ring = vec![[along(i, 0).0 * LAPS, -0.5, -0.5]];
            ring.extend(COLUMNS.iter().enumerate().map(|(j, &(z, top))| {
                let (x, high) = along(i, j);
                [x * LAPS, -0.5 + (top + 0.5) * high, z]
            }));
            ring.push([along(i, 10).0 * LAPS, -0.5, 0.5]);
            ring
        })
        .collect();
    // `j` is the column a flat starts at, one on; its sides and under are
    // outside the columns.
    let facet = move |i: usize, j: usize| match (1..11).contains(&j).then(|| j - 1) {
        None => Facet::Wall,
        // Along the keel, and the edge that drags.
        Some(4 | 5) if !cracked && i >= 1 => Facet::Worn,
        Some(0) if low < 0 && i >= 2 => Facet::Worn,
        Some(9) if low > 0 && i >= 2 => Facet::Worn,
        Some(_) if cracked && (i == 3 || i == 4) => Facet::Break,
        Some(_) if cracked && (i == 2 || i == 5) => Facet::Lip,
        Some(0 | 1 | 8 | 9) => Facet::Bevel,
        Some(_) if i == 0 => Facet::Tuck,
        Some(_) if !cracked && i == 2 => Facet::Growth,
        // The bevel of its trailing edge, rubbed bright.
        Some(_) if i == if cracked { 7 } else { 4 } => Facet::Worn,
        Some(_) => Facet::Face,
    };
    faceted(part, &rings, facet, u, seed)
}

/// **The hide under the plates**: eight flats round, drawn in at each end so
/// that a piece and the next have a crease between them.
fn underhide(part: Tailpiece, u: f32, seed: u32) -> Mesh {
    const ROUND: [(f32, f32); 8] = [
        (-0.28, -0.5),
        (-0.5, -0.22),
        (-0.5, 0.25),
        (-0.3, 0.5),
        (0.3, 0.5),
        (0.5, 0.25),
        (0.5, -0.22),
        (0.28, -0.5),
    ];
    let rings: Vec<Ring> = [
        (-0.5, 0.86),
        (-0.42, 1.0),
        (-0.03, 1.0),
        (0.03, 0.97),
        (0.42, 1.0),
        (0.5, 0.86),
    ]
    .iter()
    .map(|&(x, wide)| ROUND.map(|(z, y)| [x, y * wide, z * wide]).to_vec())
    .collect();
    let facet = |i: usize, j: usize| match j {
        0 | 6 => Facet::Bevel,
        1 | 5 => Facet::Wall,
        2 | 4 => Facet::Tuck,
        3 => Facet::Face,
        _ if i < 2 => Facet::Under,
        _ => Facet::Band,
    };
    faceted(part, &rings, facet, u, seed)
}

/// **The knob of ridge on a back plate**, drawn lower than its box: a tall fin
/// would look like something to be hit by.
fn keel(u: f32, seed: u32) -> Mesh {
    let rings: Vec<Ring> = [(-0.5, -0.3), (0.1, 0.1), (0.5, -0.1)]
        .iter()
        .map(|&(x, high)| {
            [(-0.5, -0.5), (-0.1, high), (0.1, high), (0.5, -0.5)]
                .map(|(z, y): (f32, f32)| [x, y, z])
                .to_vec()
        })
        .collect();
    let facet = |_, j| if j == 1 { Facet::Worn } else { Facet::Face };
    faceted(Tailpiece::Keel, &rings, facet, u, seed)
}

/// Each piece's faintness, and the frame it was last moved on.
#[derive(Default)]
struct Given {
    faint: [Faint; PLATES],
    frame: u32,
}

pub struct QuarryPlugin;

impl Plugin for QuarryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(
            PostUpdate,
            // After the camera is where it is this frame: what gives way is
            // read off its arm.
            place
                .before(TransformSystem::TransformPropagate)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<SkinMaterial>>,
) {
    let mut paint = |[r, g, b]: [f32; 3], glow: [f32; 3]| -> Steps {
        SHOWN.map(|shown| {
            skins.add(skin(StandardMaterial {
                base_color: Color::srgba(r, g, b, shown),
                emissive: LinearRgba::from(Color::srgb(glow[0], glow[1], glow[2])),
                alpha_mode: if shown < 1.0 {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                },
                // Old horn and earth: matt, with no sheen to soften a
                // flat into a cushion.
                perceptual_roughness: 1.0,
                reflectance: 0.02,
                ..default()
            }))
        })
    };
    let lit = |c: [f32; 3], by: f32| c.map(|v| v * by);
    let flat = |c: [f32; 3], by: f32| (c, lit(c, by));
    let white = [1.0; 3];
    // The meshes carry the colour; the paint only dims a cracked plate and
    // lets a little of the hide's own colour show in the dark.
    let glow = lit(hide::QUARRY, 0.22);
    let plate = paint(white, glow);
    let cracked = paint([0.78, 0.74, 0.72], lit(glow, 0.5));
    let core = paint(white, glow);
    let bone = paint(white, glow);
    let raw = paint(white, [0.5, 0.04, 0.03]);
    let (c, g) = flat([0.98, 0.86, 0.74], 0.6);
    let seam = paint(c, g);
    let (c, g) = flat(hide::EARTH, 0.05);
    let earth = paint(c, g);
    let (c, g) = flat(lit(hide::EARTH, 0.4), 0.0);
    let dark = paint(c, g);
    let (c, g) = flat([0.66, 0.54, 0.36], 0.25);
    let dust = paint(c, g);
    let cube = meshes.add(crate::shapes::soft_box(Vec3::ONE, 0.3, 6, None));
    let along = |n: usize| (n as f32 + 0.5) / PLATES as f32;
    let back = (0..PLATES)
        .map(|n| {
            [false, true].map(|cracked| {
                meshes.add(scute(Tailpiece::Back, 0, cracked, along(n), n as u32 + 20))
            })
        })
        .collect();
    let flank = (0..PLATES)
        .map(|n| {
            [-1i8, 1].map(|low| {
                [false, true].map(|cracked| {
                    let seed = n as u32 + if low < 0 { 40 } else { 60 };
                    meshes.add(scute(Tailpiece::Flank, low, cracked, along(n), seed))
                })
            })
        })
        .collect();
    let shapes = Shapes {
        core: (0..PLATES)
            .map(|n| meshes.add(underhide(Tailpiece::Core, along(n), n as u32)))
            .collect(),
        back,
        flank,
        socket: meshes.add(underhide(Tailpiece::Socket, 0.5, 80)),
        keel: meshes.add(keel(0.5, 81)),
    };
    let disc = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(32));
    let shake = t::quarry_shock().to_f32_for_render();
    let ring = meshes.add(
        Torus::new(shake - 0.12, shake + 0.12)
            .mesh()
            .major_resolution(64),
    );
    let mut spawn = |mesh: &Handle<Mesh>, material: &Handle<SkinMaterial>, part: Part| {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            Visibility::Hidden,
            part,
        ));
    };
    for i in 0..quarry::BOXES {
        // In the order `quarry::boxes` writes them: the core, the plates, and
        // the spines last.
        let (mesh, material) = match i {
            _ if i < PLATES => (&shapes.core[i], &core),
            _ if i < 2 * PLATES => (&shapes.back[i - PLATES][0], &plate),
            _ if i < quarry::BOXES - 4 => {
                let k = i - 2 * PLATES;
                (&shapes.flank[k / 2][k % 2][0], &plate)
            }
            _ => (&shapes.keel, &bone),
        };
        spawn(mesh, &material[0], Part::Box(i));
    }
    for (n, flanks) in shapes.flank.iter().enumerate() {
        if n >= PLATES / 2 {
            for (side, mesh) in flanks.iter().enumerate() {
                spawn(&mesh[0], &plate[0], Part::Flank(n, side));
            }
        }
        for face in 0..FACES {
            for k in 0..SEAMS {
                spawn(&cube, &seam[0], Part::Seam(n, face, k));
            }
        }
    }
    for i in 0..RING + HEAP {
        spawn(&cube, &earth[0], Part::Clod(i));
    }
    spawn(&disc, &dark[0], Part::Swell);
    spawn(&ring, &dust[0], Part::Ring);
    for i in 0..PUFFS {
        spawn(&cube, &dust[0], Part::Puff(i));
    }
    commands.insert_resource(Paints {
        plate,
        cracked,
        core,
        bone,
        raw,
        seam,
    });
    commands.insert_resource(shapes);
}

/// **A scripted run's camera follows the script**, so a film is taken from
/// where the fighter is looking: its turn eased, so a dodge does not snap it,
/// and lifted while the tail stands over her.
pub fn follow(look: &mut crate::Look, input: sim::Input, w: &sim::World) {
    let Some(l) = of(w) else {
        return;
    };
    let want = input.aim as f32 / 65536.0 * std::f32::consts::TAU;
    let off = (want - look.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    look.yaw += off * 0.08;
    let up = match Tail::of(l).down() {
        true => -0.22,
        false => -0.04,
    };
    look.pitch += (up - look.pitch) * 0.05;
}

/// The tail of this world, if it has one.
pub fn of(w: &sim::World) -> Option<&Live> {
    if !w.bred.on {
        return None;
    }
    w.bred.live.iter().find(|l| quarry::is(l))
}

fn v(p: sim::V3) -> Vec3 {
    Vec3::new(
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    )
}

/// A box of the drawing where a `PartBox` says.
fn at(b: &PartBox) -> Transform {
    let (rotation, scale) = crate::wild::placed(b);
    Transform {
        translation: v(b.centre),
        rotation,
        scale,
    }
}

/// **The ground round the root**: how far through working it is, nought to
/// one, and whether it is shaking. `None` shows nothing.
fn ground(tail: &Tail) -> (f32, bool) {
    let warns = t::quarry_warns().max(1);
    match tail.doing() {
        // A small swelling that travels with it.
        Doing::Under => (0.25, true),
        Doing::Burst if tail.frame() < warns => {
            (0.3 + 0.7 * tail.frame() as f32 / warns as f32, true)
        }
        _ => (1.0, false),
    }
}

/// Clod `i` of the ground, when it has worked `far` of the way.
fn clod(i: usize, root: Vec3, far: f32, shaking: bool, frame: u32) -> Transform {
    let radius = t::quarry_thick().to_f32_for_render() * 1.5;
    let (turn, out, size) = if i < RING {
        let turn = i as f32 / RING as f32 * std::f32::consts::TAU;
        (
            turn,
            radius * (0.95 + 0.12 * ((i * 7) % 5) as f32 / 4.0),
            1.1,
        )
    } else {
        let k = i - RING;
        let turn = k as f32 / HEAP as f32 * std::f32::consts::TAU + 0.4;
        (turn, radius * (0.25 + 0.3 * (k % 3) as f32 / 2.0), 0.8)
    };
    let size = size * far * (0.75 + 0.5 * ((i * 5) % 4) as f32 / 3.0);
    let jump = if shaking {
        // A third of a second a hop, no two together.
        ((frame as f32 * 0.31 + i as f32 * 2.3).sin()).abs() * 0.6 * far
    } else {
        0.0
    };
    Transform {
        translation: root + Vec3::new(turn.cos() * out, size * 0.25 + jump, turn.sin() * out),
        rotation: Quat::from_euler(EulerRot::YXZ, -turn, 0.3 + jump, 0.2 * (i % 3) as f32),
        scale: Vec3::new(size, size * 0.6, size * 0.8),
    }
}

/// **Move each piece's faintness on** by the frames the simulation has made
/// since the last picture: the camera's arm says what each stands in front of.
fn give_way(given: &mut Given, l: &Live, frame: u32, boom: &crate::beast::Boom) {
    let frames = frame.wrapping_sub(given.frame);
    given.frame = frame;
    let pieces = quarry::pieces(l);
    let under = Tail::of(l).doing() == Doing::Under;
    for (faint, p) in given.faint.iter_mut().zip(&pieces) {
        // As long as its box, and as far round as its plates stand.
        let half = v(p.along) * p.long.to_f32_for_render();
        let at = v(p.at);
        let round = p.girth.to_f32_for_render() * 1.4;
        let want = wanted(
            (at - half).to_array(),
            (at + half).to_array(),
            round,
            boom.eye.to_array(),
            boom.to.to_array(),
        );
        // Under the ground nothing is drawn to be in the way.
        let want = if under { 0.0 } else { want };
        faint.toward(want, frames);
    }
}

fn place(
    sim: Res<crate::Sim>,
    boom: Res<crate::beast::Boom>,
    mut given: Local<Given>,
    paints: Res<Paints>,
    shapes: Res<Shapes>,
    mut parts: Query<(
        &Part,
        &mut Transform,
        &mut Visibility,
        &mut Mesh3d,
        &mut MeshMaterial3d<SkinMaterial>,
    )>,
) {
    let w = &sim.cur;
    let Some(l) = of(w) else {
        for (_, _, mut seen, _, _) in parts.iter_mut() {
            seen.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let blank = PartBox {
        centre: sim::V3::ZERO,
        axes: [sim::V3::ZERO; 3],
        half: sim::V3::ZERO,
        name: "",
    };
    give_way(&mut given, l, w.frame, &boom);
    let level = |n: usize| given.faint[n].level;
    let mut boxes = [blank; MAX_PARTS];
    world::boxes(l, w.frame as i32, w.map_origin(), &mut boxes);
    let tail = Tail::of(l);
    let root = v(l.pos());
    let (far, shaking) = ground(&tail);
    // Buried, it is the ground that is seen and not the boxes under it.
    let under = tail.doing() == Doing::Under;
    let pieces = quarry::pieces(l);
    let flank = |n: usize, side: usize| {
        let s = if side == 0 { -1 } else { 1 };
        quarry::flank(&pieces[n], sim::Fx::from_int(s))
    };
    // How long since a slam's shake struck, and where its end lies.
    let shaken = (tail.doing() == Doing::Slam)
        .then(|| tail.frame() - quarry::lands_at() - 1)
        .filter(|since| (0..DUST).contains(since));
    let tip = v(pieces[PLATES - 1].at);
    let middle = Vec3::new(tip.x, root.y, tip.z);
    let reach = t::quarry_shock().to_f32_for_render();
    let gone = |n: usize| tail.plate(n) == Plate::Off;
    let split = |n: usize| (tail.plate(n) == Plate::Cracked) as usize;
    let armour = |n: usize| match tail.plate(n) {
        Plate::Cracked => &paints.cracked[level(n)],
        _ => &paints.plate[level(n)],
    };
    for (part, mut transform, mut visible, mut mesh, mut material) in parts.iter_mut() {
        // What it is painted in, as its piece's plate is.
        let mut wear = |want: &Handle<SkinMaterial>| {
            if material.0 != *want {
                material.0 = want.clone();
            }
        };
        let mut shaped = |want: &Handle<Mesh>| {
            if mesh.0 != *want {
                mesh.0 = want.clone();
            }
        };
        let next = match *part {
            Part::Box(i) => {
                // The core shows raw where its plate is off, and its flanks
                // go with it.
                let mut off = false;
                if i < PLATES {
                    let (shape, paint) = match gone(i) {
                        true => (&shapes.socket, &paints.raw),
                        false => (&shapes.core[i], &paints.core),
                    };
                    wear(&paint[level(i)]);
                    shaped(shape);
                    // Seen through, the core is left out under its plates:
                    // one coat over another is a wall again.
                    off = !gone(i) && level(i) > 1;
                } else if i < 2 * PLATES {
                    wear(armour(i - PLATES));
                    shaped(&shapes.back[i - PLATES][split(i - PLATES)]);
                } else if i < quarry::BOXES - 4 {
                    let n = (i - 2 * PLATES) / 2;
                    off = gone(n);
                    wear(armour(n));
                    shaped(&shapes.flank[n][i % 2][split(n)]);
                } else {
                    wear(&paints.bone[level([1, 4, 7, 10][i - (quarry::BOXES - 4)])]);
                }
                (!under && !off).then(|| at(&boxes[i]))
            }
            Part::Flank(n, side) => {
                wear(armour(n));
                shaped(&shapes.flank[n][side][split(n)]);
                (!under && !gone(n)).then(|| at(&flank(n, side)))
            }
            Part::Seam(n, face, k) => (!under && tail.plate(n) == Plate::Cracked).then(|| {
                // A crack is what says where to strike: it stays a step
                // plainer than the plate.
                wear(&paints.seam[level(n).saturating_sub(1)]);
                // A crooked line down the length of the plate, standing just
                // proud of it.
                let mut b = at(&match face {
                    0 => boxes[PLATES + n],
                    _ => flank(n, face - 1),
                });
                let s = b.scale;
                let step = k as f32 - 1.0;
                let lean = if k == 1 { -1.0 } else { 1.0 };
                b.translation +=
                    b.rotation * Vec3::new(step * s.x * 0.3, s.y * 0.29, lean * s.z * 0.12);
                b.rotation *= Quat::from_rotation_y(lean * 0.65);
                b.scale = Vec3::new(s.x * 0.34, 0.04, (s.z * 0.04).max(0.06));
                b
            }),
            Part::Ring => shaken.map(|_| Transform::from_translation(middle + Vec3::Y * 0.25)),
            Part::Puff(i) => shaken.map(|since| {
                let turn = i as f32 / PUFFS as f32 * std::f32::consts::TAU;
                let age = since as f32 / DUST as f32;
                let size = (0.28 + 0.3 * ((i * 7) % 4) as f32 / 3.0) * (1.0 - 0.6 * age);
                let out = reach - 0.3 * ((i * 5) % 3) as f32 / 2.0;
                Transform {
                    translation: middle
                        + Vec3::new(turn.cos() * out, 0.3 + 1.1 * age, turn.sin() * out),
                    rotation: Quat::from_rotation_y(turn * 3.0 + age),
                    scale: Vec3::splat(size),
                }
            }),
            Part::Clod(i) => Some(clod(i, root, far, shaking, w.frame)),
            Part::Swell => {
                let r = t::quarry_thick().to_f32_for_render() * 1.5 * far;
                Some(Transform {
                    translation: root + Vec3::Y * 0.04,
                    scale: Vec3::new(r, 0.08 + if shaking { 0.25 * far } else { 0.0 }, r),
                    ..default()
                })
            }
        };
        match next {
            Some(next) => {
                transform.set_if_neq(next);
                visible.set_if_neq(Visibility::Inherited);
            }
            None => {
                visible.set_if_neq(Visibility::Hidden);
            }
        }
    }
}
