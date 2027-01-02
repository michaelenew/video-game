//! **The quarry's tail, drawn** (`sim::breed::quarry`,
//! `docs/world/creatures/quarry/design.md`).
//!
//! **The armour, 2027-01-02** (the pass breaker read as masonry, a flat slab
//! with no taper): a back plate is a *dome* across (`arch`, rolling down to a thin
//! lip that curls under) and arched along (thin where it tucks under the piece
//! before, crowning two thirds along, its trailing edge a rounded leaf that
//! falls over the next piece's front); every piece, plate and underhide alike,
//! is narrower at its tail end by the simulation's own `quarry::girth` (`taper`),
//! so the outline narrows continuously with no step at a joint. Meshes only: the
//! boxes, the paints, the colours (`look::hide`) and `crate::warm` are
//! unchanged. The drawing stands proud of the hit box by at most 0.02 of the
//! girth over the crown (a few centimetres), and 0.13 of a box's length at the
//! trailing edge (`LAPS`, as before). `armour` (tests) prints the numbers.
//!
//! As the bred creatures are (`crate::wild`), the body drawn is the body
//! fought: the simulation's own boxes, moved each frame, and **the armour is
//! what is seen**: a back plate and a plate down each flank of every piece,
//! each a flat-cut scute whose chipped trailing edge stands over the one after
//! it, on a hide that is pale underneath. Its colours come from
//! `look::hide` and the ochre of the terminal scales from `look::swatch`,
//! painted into the vertices at startup. A cracked
//! piece's three plates are split wide across, dark between broad pale lips:
//! **on a plate, pale means cracked**. One whose plate is off is raw red all
//! round, which is told from any side. The ground works before the tail comes
//! out of it and stays thrown up round its root, and a ring of dust stands where a slam's shake reaches, on
//! the frame it strikes: a blow with nothing to see is one nobody can answer.
//!
//! **Never a wall in front of the eye**: a piece that stands on the line from
//! the eye to the fighter, or about the eye, is drawn see-through in its own
//! colours (`view::through`), so a plate still shows whole, cracked, open or
//! off. The camera is not moved: aiming starts from it.
//!
//! The ground itself is drawn by `bowl_holes::breakage` from every
//! simulation step, so the trail stays behind after a turn.
//! The body is spawned at startup, hidden, in the fighters' own material
//! type, so it is warmed with the rest (`crate::warm`) and nothing is made in
//! a fight.

mod tip;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::PrimitiveTopology;
use bevy::render::view::{NoFrustumCulling, VisibilitySystems};
use look::hide::{self, Facet, Tailpiece};
use sim::beast::MAX_PARTS;
use sim::breed::quarry::{self, Doing, PLATES, Plate, Tail};
use sim::breed::world::{self, Live, PartBox};
use sim::tuning as t;
use view::through::{Faint, LEVELS, wanted};

use crate::still::{SkinMaterial, skin};

/// Puffs of dust in the ring where the ground shakes, and frames they stand.
const PUFFS: usize = 56;
const DUST: i32 = 24;
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One of the simulation's boxes, by its place among them.
    Box(usize),
    /// The flank plates the boxes have no room for: piece and side.
    Flank(usize, usize),
    /// The crown and the two movable fans on the very last scute.
    Tip(i8),
    /// Where the shake reaches: the line of it, and the dust along it.
    Ring,
    Puff(usize),
    /// **A pass's great back** (`quarry::PASS_GIRTH`): one smooth tube along
    /// the body, remade each frame from the simulation's own pieces.
    Pass,
    /// A scute of the keel down its spine, by its place along it.
    Scute(usize),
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
    core: Steps,
    bone: Steps,
    raw: Steps,
    /// A pass's great back and the scutes of its keel: the same skin, dark.
    pass: Steps,
}

impl Paints {
    /// Whether a skin is one of the tail's.
    pub fn holds(&self, id: AssetId<SkinMaterial>) -> bool {
        [&self.plate, &self.core, &self.bone, &self.raw]
            .iter()
            .any(|steps| steps.iter().any(|h| h.id() == id))
    }

    /// Whether a skin is a pass's great back's (`look::cave::PASS_FILL`).
    pub fn holds_pass(&self, id: AssetId<SkinMaterial>) -> bool {
        self.pass.iter().any(|h| h.id() == id)
    }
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
    /// A pass's back, remade each frame, and the scutes down its spine.
    pass: Handle<Mesh>,
    scutes: Vec<Handle<Mesh>>,
    /// The colour of every point of the tube, ring by ring (fixed).
    tube: Vec<[f32; 4]>,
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

/// The columns a scute is cut into across, of a box a unit across: two bevelled
/// edges, and a keel. How high each stands is [`arch`].
const COLUMNS: [f32; 11] = [
    -0.5, -0.465, -0.38, -0.2, -0.045, 0.0, 0.045, 0.2, 0.38, 0.465, 0.5,
];

/// **How high a back stands across it**, of a box a unit thick, half of which
/// is below the middle: a dome, round where the old one was two flat faces and
/// a ridge, rolling down at both edges to a thin lip that curls under the
/// body. Its crown is at most 0.04 of a thickness over the box (0.02 of the
/// girth, a few centimetres), and the keel along its middle 0.06 over that.
fn arch(z: f32) -> f32 {
    let c = (std::f32::consts::PI * z).cos().max(0.0).powf(0.8);
    let dome = -0.30 + 0.78 * c;
    if z == 0.0 { dome + 0.06 } else { dome }
}

/// What a piece's girth at a point along it is, of its girth at its middle:
/// the simulation's own `quarry::girth`, so that the outline narrows the way
/// the body does, with no step between one piece and the next. `x` is along
/// the box, a unit long, and `span` how many pieces' length a box is.
fn taper(u: f32, x: f32, span: f32) -> f32 {
    let girth = |u: f32| {
        quarry::girth(sim::Fx::from_raw((u.clamp(0.0, 1.0) * 65536.0) as i32)).to_f32_for_render()
    };
    girth(u + span * x / PLATES as f32) / girth(u)
}

/// How far its plate stands from a piece's axis, in thicknesses of the plate:
/// `quarry::PLATE_OUT` over twice `PLATE_THICK`. A plate that is wider at its
/// root end also stands further out there.
const RISE: f32 = 1.75;

/// A scute's box is this much of a piece long.
const SPAN: f32 = 0.92;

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
    let mut short = COLUMNS.map(|z| 0.5 * (2.0 * z.abs()).powf(1.6));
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
            (_, 0) => (-0.5, 0.2),
            (_, 1) => (-0.34, 0.5),
            (false, 2) => (rear - 0.34, 0.80),
            (false, 3) => (rear - 0.30, 0.83),
            (false, 4) => (rear - 0.15, 1.0),
            (false, _) => (rear, 0.6),
            (true, 2) => (cut - 0.17, 0.9),
            (true, 3) => (cut - 0.075, 0.86),
            (true, 4) => (cut, 0.3),
            (true, 5) => (cut + 0.075, 0.68),
            (true, 6) => (cut + 0.17, 0.72),
            (true, 7) => ((rear - 0.08).max(cut + 0.2), 0.8),
            (true, _) => (rear.max(cut + 0.24), 0.6),
        }
    };
    let rings: Vec<Ring> = (0..if cracked { 9 } else { 6 })
        .map(|i| {
            // Narrower at the tail end of every piece, by the girth's own fall.
            let at = |x: f32, y: f32, z: f32| {
                let f = taper(u, x * LAPS, SPAN);
                [x * LAPS, f * y + RISE * (f - 1.0), f * z]
            };
            let mut ring = vec![at(along(i, 0).0, -0.5, -0.5)];
            ring.extend(COLUMNS.iter().enumerate().map(|(j, &z)| {
                let (x, high) = along(i, j);
                at(x, -0.5 + (arch(z) + 0.5) * high, z)
            }));
            ring.push(at(along(i, 10).0, -0.5, 0.5));
            ring
        })
        .collect();
    // `j` is the column a flat starts at, one on; its sides and under are
    // outside the columns. The break goes over the top and down both sides.
    let facet = move |i: usize, j: usize| match (1..11).contains(&j).then(|| j - 1) {
        _ if cracked && j != COLUMNS.len() + 1 && (i == 3 || i == 4) => Facet::Break,
        _ if cracked && j != COLUMNS.len() + 1 && (i == 2 || i == 5) => Facet::Lip,
        None => Facet::Wall,
        // Along the keel, and the edge that drags.
        Some(4 | 5) if !cracked && i >= 1 => Facet::Worn,
        Some(0) if low < 0 && i >= 2 => Facet::Worn,
        Some(9) if low > 0 && i >= 2 => Facet::Worn,
        Some(0 | 1 | 8 | 9) => Facet::Bevel,
        Some(_) if i == 0 => Facet::Tuck,
        Some(_) if !cracked && i == 2 => Facet::Growth,
        // The bevel of its trailing edge, rubbed smooth.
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
    .map(|&(x, wide)| {
        // The core narrows by the same girth, a box being 1.08 of a piece.
        let wide = wide * taper(u, x, 1.08);
        ROUND.map(|(z, y)| [x, y * wide, z * wide]).to_vec()
    })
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

// ---------------------------------------------------------------------------
// A pass's great back (2027-01-02, the owner: "truly huge ... its midsection
// cresting"): one smooth tube along the body the simulation describes
// (`quarry::pieces`, a pass's girth `quarry::pass_girth`), with a keel of
// large overlapping scutes down its spine only. The flanks are hide.
// ---------------------------------------------------------------------------

/// How many rings close each end of the tube, and how many there are.
const CAPS: usize = 2;
const RINGS: usize = PLATES + 2 * CAPS;
/// Points round the tube from one flank over the spine to the other, and how
/// far round each side of the spine they go (radians): a little past its side,
/// down into the earth heaved up it.
const ROUND: usize = 13;
const SPREAD: f32 = 1.75;
/// The scutes of the keel: one on every second piece from the second.
pub const SCUTES: usize = PLATES / 2;

/// One ring of the tube: its middle, its radius, and its two directions.
#[derive(Clone, Copy)]
struct Round {
    at: Vec3,
    r: f32,
    up: Vec3,
    side: Vec3,
}

/// **The rings of a pass's back**, head to tail: the pieces' own, and two
/// closing each end to a point.
fn rings(pieces: &[quarry::Piece; PLATES]) -> [Round; RINGS] {
    let of = |p: &quarry::Piece, shift: f32, by: f32| {
        let (along, up) = (v(p.along), v(p.up));
        let r = if up == Vec3::ZERO {
            0.0
        } else {
            p.girth.to_f32_for_render() * by
        };
        Round {
            at: v(p.at) + along * (shift * p.long.to_f32_for_render()),
            r,
            up,
            side: along.cross(up),
        }
    };
    let (first, last) = (&pieces[0], &pieces[PLATES - 1]);
    std::array::from_fn(|i| match i {
        0 => of(first, -2.6, 0.25),
        1 => of(first, -1.6, 0.7),
        i if i < PLATES + CAPS => of(&pieces[i - CAPS], 0.0, 1.0),
        i if i == PLATES + CAPS => of(last, 1.6, 0.7),
        _ => of(last, 2.6, 0.25),
    })
}

/// The point `j` of a ring, and which way the surface faces there.
fn round(ring: &Round, j: usize) -> (Vec3, Vec3) {
    let a = -SPREAD + 2.0 * SPREAD * j as f32 / (ROUND - 1) as f32;
    let out = ring.up * a.cos() + ring.side * a.sin();
    (ring.at + out * ring.r, out)
}

/// **The colour of every point of the tube**, ring by ring: the hide's own
/// dark slate along the spine and earth down its flanks (`look::hide::pass_back`).
fn tube_colours() -> Vec<[f32; 4]> {
    let mut out = Vec::with_capacity(RINGS * ROUND);
    for i in 0..RINGS {
        for j in 0..ROUND {
            let rim = (j as f32 - (ROUND - 1) as f32 / 2.0).abs() / ((ROUND - 1) as f32 / 2.0);
            let n = grit(Vec3::new(i as f32 * 0.9, j as f32 * 0.7, 1.3) * 1.7, 90);
            let [r, g, b] = hide::pass_back(rim, n);
            out.push(Color::srgb(r, g, b).to_linear().to_f32_array());
        }
    }
    out
}

/// A tube's triangles: positions, normals and colours.
type Tube = (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>);

/// The tube as triangles: positions, normals and colours, the same number of
/// each, outward facing.
fn tube(rings: &[Round; RINGS], colours: &[[f32; 4]]) -> Tube {
    let n = (RINGS - 1) * (ROUND - 1) * 6;
    let (mut at, mut out, mut paint) = (
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
    );
    for i in 0..RINGS - 1 {
        for j in 0..ROUND - 1 {
            let corner = |i: usize, j: usize| {
                let (p, o) = round(&rings[i], j);
                (p, o, colours[i * ROUND + j])
            };
            let (a, b, c, d) = (
                corner(i, j),
                corner(i, j + 1),
                corner(i + 1, j + 1),
                corner(i + 1, j),
            );
            for t in [[a, b, d], [b, c, d]] {
                for (p, o, k) in t {
                    at.push(p.to_array());
                    out.push(o.to_array());
                    paint.push(k);
                }
            }
        }
    }
    (at, out, paint)
}

/// **A scute of the keel**: where its box stands on its piece, standing a
/// little proud of the back's crown and tucked into it at its edges.
fn scute_box(p: &quarry::Piece) -> PartBox {
    use sim::{Fx, V3};
    let side = p.along.cross(p.up);
    PartBox {
        centre: p.at.add(p.up.scale(p.girth.mul(Fx::ratio(49, 50)))),
        axes: [p.along, side, p.up],
        half: V3::new(
            p.long.mul(Fx::ratio(22, 10)),
            p.girth.mul(Fx::ratio(33, 100)),
            p.girth.mul(Fx::ratio(17, 200)),
        ),
        name: "scute",
    }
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
    mut paints: ResMut<Assets<crate::paint::Paint>>,
) {
    crate::bowl_holes::spawn_wake(&mut commands, &mut meshes, &mut paints);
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
    // The meshes carry the colour, a cracked plate being a mesh of its own;
    // the paint only lets a little of the hide's own colour show in the dark.
    let glow = lit(hide::QUARRY, 0.22);
    let plate = paint(white, glow);
    let core = paint(white, glow);
    let bone = paint(white, glow);
    let raw = paint(white, [0.5, 0.04, 0.03]);
    // A pass's great back: the hide's own colour in the vertices, and next to
    // no glow of its own.
    let pass = paint(white, lit(hide::QUARRY, 0.05));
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
        // Made at the size it is drawn, so that its pipeline is asked for now
        // and its bounds are about the place it is drawn.
        pass: {
            let colours = tube_colours();
            let flat = rings(&std::array::from_fn(|i| {
                let mid = (PLATES as f32 - 1.0) / 2.0;
                let g = sim::Fx::from_raw(((12.0 * 65536.0) as i32).max(1));
                quarry::Piece {
                    at: sim::V3::new(
                        sim::Fx::from_raw(((i as f32 - mid) * 3.4 * 65536.0) as i32),
                        sim::Fx::ZERO,
                        sim::Fx::ZERO,
                    ),
                    along: sim::V3::new(sim::Fx::ONE, sim::Fx::ZERO, sim::Fx::ZERO),
                    up: sim::V3::new(sim::Fx::ZERO, sim::Fx::ONE, sim::Fx::ZERO),
                    long: sim::Fx::ratio(17, 10),
                    girth: g,
                }
            }));
            let (at, out, paint) = tube(&flat, &colours);
            meshes.add(
                Mesh::new(
                    PrimitiveTopology::TriangleList,
                    RenderAssetUsages::default(),
                )
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, paint)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, out),
            )
        },
        scutes: (0..SCUTES)
            .map(|k| meshes.add(scute(Tailpiece::Back, 0, false, 0.9, 100 + k as u32)))
            .collect(),
        tube: tube_colours(),
    };
    commands.spawn((
        Mesh3d(shapes.pass.clone()),
        MeshMaterial3d(pass[0].clone()),
        Transform::default(),
        Visibility::Hidden,
        NoFrustumCulling,
        Part::Pass,
    ));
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
    }
    spawn(&meshes.add(tip::crown()), &plate[0], Part::Tip(0));
    for side in [-1, 1] {
        spawn(&meshes.add(tip::fan(side)), &plate[0], Part::Tip(side));
    }
    spawn(&ring, &dust[0], Part::Ring);
    for (k, mesh) in shapes.scutes.iter().enumerate() {
        spawn(mesh, &pass[0], Part::Scute(k));
    }
    for i in 0..PUFFS {
        spawn(&cube, &dust[0], Part::Puff(i));
    }
    commands.insert_resource(Paints {
        plate,
        core,
        bone,
        raw,
        pass,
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
    w.bred.live.iter().find(|l| quarry::is(l) && l.alive())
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

/// **Move each piece's faintness on** by the frames the simulation has made
/// since the last picture: the camera's arm says what each stands in front of.
fn give_way(given: &mut Given, l: &Live, frame: u32, boom: &crate::beast::Boom) {
    let frames = frame.wrapping_sub(given.frame);
    given.frame = frame;
    let pieces = quarry::pieces(l);
    let under = Tail::of(l).doing() == Doing::Under && Tail::of(l).cresting().is_none();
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
    mut meshes: ResMut<Assets<Mesh>>,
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
    // A directed eye aims at the action, often at the plate itself. Only
    // a player-controlled camera needs a clear path back to its fighter.
    if crate::tracked_eye(w.frame).is_some() || crate::story::eye(&sim).is_some() {
        given.faint.fill(Faint::default());
        given.frame = w.frame;
    } else {
        give_way(&mut given, l, w.frame, &boom);
    }
    let level = |n: usize| given.faint[n].level;
    let mut boxes = [blank; MAX_PARTS];
    world::boxes(l, w.frame as i32, w.map_origin(), &mut boxes);
    let tail = Tail::of(l);
    // Buried, it is the ground that is seen and not the boxes under it; a pass
    // breaker cresting is the plates standing out of it.
    let under = tail.doing() == Doing::Under && tail.cresting().is_none();
    // **A pass's back is drawn as its own great tube and keel**, not as the
    // tail's boxes: the boxes are still the simulation's, and are not seen.
    let passing = tail.cresting().is_some();
    let pieces = quarry::pieces(l);
    // The most faint a piece is: one tube cannot be part see-through.
    let faintest = (0..PLATES).map(level).max().unwrap_or(0);
    if passing && let Some(mesh) = meshes.get_mut(&shapes.pass) {
        let (at, out, paint) = tube(&rings(&pieces), &shapes.tube);
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, out);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, paint);
    }
    let flank = |n: usize, side: usize| {
        let s = if side == 0 { -1 } else { 1 };
        quarry::flank(&pieces[n], sim::Fx::from_int(s))
    };
    // How long since a slam's shake struck, and where its end lies.
    let shaken = (tail.doing() == Doing::Slam && tail.repelled_at().is_none())
        .then(|| tail.frame() - quarry::lands_at() - 1)
        .filter(|since| (0..DUST).contains(since));
    let tip = v(pieces[PLATES - 1].at);
    let middle = Vec3::new(tip.x, quarry::lies_at(l).to_f32_for_render(), tip.z);
    let reach = t::quarry_shock().to_f32_for_render();
    let gone = |n: usize| tail.plate(n) == Plate::Off;
    let split = |n: usize| (tail.plate(n) == Plate::Cracked) as usize;
    let armour = |n: usize| &paints.plate[level(n)];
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
                (!under && !passing && !off).then(|| at(&boxes[i]))
            }
            Part::Flank(n, side) => {
                wear(armour(n));
                shaped(&shapes.flank[n][side][split(n)]);
                (!under && !passing && !gone(n)).then(|| at(&flank(n, side)))
            }
            Part::Tip(side) => {
                let n = PLATES - 1;
                wear(armour(n));
                (!under && !passing && !gone(n))
                    .then(|| tip::placed(&boxes[n], &pieces[n - 1], side))
            }
            Part::Pass => {
                wear(&paints.pass[faintest]);
                passing.then(Transform::default)
            }
            Part::Scute(k) => {
                wear(&paints.pass[level(1 + 2 * k)]);
                passing.then(|| at(&scute_box(&pieces[1 + 2 * k])))
            }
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

/// **What the armour is, in numbers**, for whoever cannot take a picture: run
/// `./scripts/cargo.sh test -p game quarry::armour -- --nocapture`. A
/// straight pass breaker's back laid along x with the simulation's own boxes
/// (`quarry::pieces`' girth, `PLATE_*`), printing per piece its girth, the
/// plate's thickness and width, the back's crest over the axis and what the
/// trailing edge reaches over the next piece; then the side outline (highest
/// point of the body at each metre along it) and the half-width in plan.
#[cfg(test)]
mod armour {
    use super::*;

    fn points(mesh: &Mesh) -> Vec<[f32; 3]> {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .unwrap()
            .to_vec()
    }

    /// Highest `pick` of the triangle edges' crossings of each bucket of x.
    fn envelope(
        edges: &[([f32; 3], [f32; 3])],
        buckets: usize,
        step: f32,
        pick: fn([f32; 3]) -> f32,
    ) -> Vec<f32> {
        let mut top = vec![f32::MIN; buckets];
        for &(a, b) in edges {
            for (k, t) in top.iter_mut().enumerate() {
                let x = (k as f32 + 0.5) * step;
                let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
                if x < lo || x > hi {
                    continue;
                }
                let s = if hi > lo {
                    (x - a[0]) / (b[0] - a[0])
                } else {
                    0.
                };
                let p = [x, a[1] + (b[1] - a[1]) * s, a[2] + (b[2] - a[2]) * s];
                *t = t.max(pick(p));
            }
        }
        top
    }

    #[test]
    fn the_armour_tapers_arches_and_overlaps() {
        // A straight body of 33 m (`CRESTS`), a piece 33 / PLATES long.
        let piece = 33.0 / PLATES as f32;
        let girth = |n: usize| {
            quarry::girth(sim::Fx::ratio(2 * n as i32 + 1, 2 * PLATES as i32)).to_f32_for_render()
        };
        let mut edges = Vec::new();
        println!(
            "piece  girth  plate-thick  plate-wide  leaf/front  crest-over-axis  trailing-reach-over-next"
        );
        let (mut crest, mut wide) = (Vec::new(), Vec::new());
        for n in 0..PLATES {
            let u = (n as f32 + 0.5) / PLATES as f32;
            let g = girth(n);
            let mesh = scute(Tailpiece::Back, 0, false, u, n as u32 + 20);
            let at = points(&mesh);
            // The box: 0.92 of a piece long, 0.56 g thick, 1.24 g wide; its
            // middle 0.98 g over the axis.
            let (lx, ty, wz) = (2.0 * SPAN * piece / 2.0, 0.56 * g, 1.24 * g);
            let centre = [(n as f32 + 0.5) * piece, 0.98 * g];
            let world: Vec<[f32; 3]> = at
                .iter()
                .map(|p| [centre[0] + p[0] * lx, centre[1] + p[1] * ty, p[2] * wz])
                .collect();
            let top = world.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            let half = world.iter().map(|p| p[2].abs()).fold(0., f32::max);
            let rear = world.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
            let over = rear - (n as f32 + 1.0) * piece;
            let near_front = world
                .iter()
                .filter(|p| p[0] < centre[0] - 0.4 * lx)
                .map(|p| p[2].abs())
                .fold(0., f32::max);
            let near_rear = world
                .iter()
                .filter(|p| p[0] > centre[0] + 0.3 * lx)
                .map(|p| p[2].abs())
                .fold(0., f32::max);
            println!(
                "{n:>4}  {g:>5.2}  {ty:>11.2}  {:>10.2}  {:>10.2}  {top:>15.2}  {over:>24.2}",
                2.0 * half,
                near_rear / near_front
            );
            crest.push(top);
            wide.push(half);
            assert!(near_rear < near_front, "piece {n} narrows toward its tail");
            // The crown stands at most 0.04 of a thickness over its box.
            assert!(top <= centre[1] + ty * 0.6 + 1e-3, "piece {n} stands proud");
            for tri in world.chunks(3) {
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    edges.push((tri[a], tri[b]));
                }
            }
        }
        // The body's outline.
        let buckets = 33;
        let side = envelope(&edges, buckets, 1.0, |p| p[1]);
        let plan = envelope(&edges, buckets, 1.0, |p| p[2].abs());
        println!("\nside outline, highest metre-by-metre (m over the axis), head to tail:");
        println!(
            "{}",
            side.iter()
                .map(|v| format!("{v:.1}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        println!("half-width of the back plates in plan (m):");
        println!(
            "{}",
            plan.iter()
                .map(|v| format!("{v:.1}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        for (k, row) in (1..=8).rev().enumerate() {
            let h = row as f32 * 0.5;
            let line: String = side
                .iter()
                .map(|&v| if v >= h { '#' } else { ' ' })
                .collect();
            println!("{:>4.1} |{line}", h + 0.0 * k as f32);
        }
        println!(
            "taper: plate width root {:.2} m, tip {:.2} m, ratio {:.2}; crest root {:.2}, tip {:.2}",
            2.0 * wide[0],
            2.0 * wide[PLATES - 1],
            wide[PLATES - 1] / wide[0],
            crest[0],
            crest[PLATES - 1]
        );
        assert!(wide.windows(2).all(|w| w[1] < w[0]), "narrows every piece");
        assert!(wide[PLATES - 1] / wide[0] < 0.4);
    }
}
