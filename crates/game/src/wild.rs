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
//! two eyes. Dead, the same skin is darkened. The meshes are made the first
//! frame a place keeps its creatures, never in a fight.
//!
//! A fixed pool of boxes is spawned at startup (four creatures of at most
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
//! body, at the swarm's heading. A blow is still tested against the one body at
//! the swarm's middle; a swarm that dies is drawn as that body.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use look::brood::{self, Coat, Part};
use look::magic::{self, StoneTell};
use sim::beast::MAX_PARTS;
use sim::breed::Hide;
use sim::breed::world::{self, ALL, LIVE, PartBox};

use crate::still::SkinMaterial;
use sim::fixed::Fx;
use view::wild::{MAX_MITES, Mite, mites};

/// One box of the pool: which creature slot, which part.
#[derive(Component)]
pub struct Piece(pub usize, pub usize);

/// One member of a swarm of the pool.
#[derive(Component)]
pub struct MitePiece(pub usize);

/// Part of an eye: which creature slot, which side, and whether the pupil.
#[derive(Component)]
pub struct EyePiece(pub usize, pub usize, pub bool);

/// How finely a part's box is cut for its paint, at the least and the most.
const CUT: (f32, f32) = (4.0, 12.0);

/// One kind's skin: a painted box a part, one for a swarm's member, and where
/// its eyes are.
struct KindSkin {
    parts: Vec<Handle<Mesh>>,
    member: Handle<Mesh>,
    hide: usize,
    head: Option<usize>,
    eye: brood::Eye,
}

/// The box a stone creature has in its hand, or has thrown: one a slot.
#[derive(Component)]
pub struct Slab(pub usize);

#[derive(Resource)]
pub struct Coats {
    /// A kind's skin, made when its place first keeps its creatures.
    skins: Vec<Option<KindSkin>>,
    /// The plain box: a slab, and a stone indicator, whose colour is its
    /// material's.
    cube: Handle<Mesh>,
    /// A material a hide: how it takes the light. The colour is the mesh's.
    alive: [Handle<SkinMaterial>; Hide::ALL.len()],
    dead: Handle<SkinMaterial>,
    /// What the stone indicator parts of each live slot are drawn in: a
    /// material a slot, because a windup changes it.
    stone: [Handle<SkinMaterial>; LIVE],
    /// Eyes are lit from within, so they are found in the dark: the two
    /// sighted irises, the clouded one, and the pupil.
    irises: [(brood::Rgb, Handle<StandardMaterial>); 3],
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
    let alive = std::array::from_fn(|i| {
        let (roughness, reflectance) = match Hide::ALL[i] {
            Hide::Slick => (0.22, 0.5),
            Hide::Chitin => (0.34, 0.45),
            Hide::Shell => (0.5, 0.35),
            Hide::Plates => (0.66, 0.25),
            Hide::Skin => (0.78, 0.2),
            Hide::Feathers => (0.9, 0.12),
            Hide::Fur => (0.97, 0.06),
        };
        skins.add(crate::still::skin(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: roughness,
            reflectance,
            ..default()
        }))
    });
    let dead = skins.add(crate::still::skin(StandardMaterial {
        base_color: Color::srgb(0.30, 0.28, 0.28),
        perceptual_roughness: 1.0,
        ..default()
    }));
    let cube = meshes.add(crate::shapes::soft_box(Vec3::ONE, 0.3, 6, None));
    let mut unlit = |c: brood::Rgb| {
        materials.add(StandardMaterial {
            base_color: srgb(c),
            unlit: true,
            ..default()
        })
    };
    let irises = [[1.0, 0.56, 0.14], [1.0, 0.86, 0.36], [0.80, 0.83, 0.86]].map(|c| (c, unlit(c)));
    let pupil = unlit([0.05, 0.03, 0.03]);
    let rest = magic::stone_tell(0.0, false);
    let stone = std::array::from_fn(|_| skins.add(crate::still::skin(stone_material(&rest))));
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
    for slot in 0..LIVE {
        for part in 0..MAX_PARTS {
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(dead.clone()),
                Transform::default(),
                Visibility::Hidden,
                Piece(slot, part),
            ));
        }
    }
    let ball = meshes.add(Sphere::new(1.0).mesh().uv(12, 8));
    for slot in 0..LIVE {
        for side in 0..2 {
            for pupil_of in [false, true] {
                commands.spawn((
                    Mesh3d(ball.clone()),
                    MeshMaterial3d(pupil.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    EyePiece(slot, side, pupil_of),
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
            MitePiece(i),
        ));
    }
    commands.insert_resource(Coats {
        skins: (0..ALL).map(|_| None).collect(),
        cube,
        alive,
        dead,
        stone,
        irises,
        pupil,
    });
}

/// The colour of a point, linear, as a vertex carries it.
fn linear(c: brood::Rgb) -> [f32; 4] {
    let l = LinearRgba::from(srgb(c));
    [l.red, l.green, l.blue, 1.0]
}

/// **A kind's skin**: its body at rest, each part's unit box painted where it
/// lies on that body.
fn skin_of(kind: usize, meshes: &mut Assets<Mesh>) -> KindSkin {
    let g = world::genome_of(kind);
    let coat = Coat::of(g);
    let rest = world::Live {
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
    let n = world::boxes(&rest, 0, sim::V3::ZERO, &mut boxes);
    let boxes = &boxes[..n];
    // The body's own extent: how long it is, how high it stands.
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for b in boxes {
        let (turn, size) = placed(b);
        let h = size * 0.5;
        let m = Mat3::from_quat(turn);
        let reach = m.x_axis.abs() * h.x + m.y_axis.abs() * h.y + m.z_axis.abs() * h.z;
        lo = lo.min(v(b.centre) - reach);
        hi = hi.max(v(b.centre) + reach);
    }
    let (length, height) = ((hi.x - lo.x).max(0.3), (hi.y - lo.y).max(0.1));
    let paint = |part: Part, centre: Vec3, turn: Quat, size: Vec3| {
        let cuts = (size.max_element() / length * 30.0).clamp(CUT.0, CUT.1) as usize;
        let (mut mesh, at, normal) = gridded(cuts);
        let colours: Vec<[f32; 4]> = at
            .iter()
            .zip(&normal)
            .map(|(p, n)| {
                let p = *p;
                let world = centre + turn * (p * size);
                let up = (turn * (*n / size.max(Vec3::splat(1e-3))))
                    .normalize_or_zero()
                    .y;
                linear(brood::paint(
                    &coat,
                    g,
                    part,
                    brood::Point {
                        at: [world.x, world.y - lo.y, world.z],
                        up,
                        local: (p * 2.0).to_array(),
                        length,
                        height,
                    },
                ))
            })
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        mesh
    };
    let parts = boxes
        .iter()
        .map(|b| {
            let (turn, size) = placed(b);
            meshes.add(paint(Part::of(b.name), v(b.centre), turn, size))
        })
        .collect();
    // A swarm's member is one small body of the kind's own coat.
    let h = world::member_half(kind);
    let size = Vec3::new(f(h.x), f(h.z), f(h.y)) * 2.0;
    let middle = Vec3::new(0.0, lo.y + size.y * 0.5, 0.0);
    KindSkin {
        parts,
        member: meshes.add(paint(Part::Body, middle, Quat::IDENTITY, size)),
        hide: Hide::ALL
            .iter()
            .position(|h| *h == g.minors.hide)
            .unwrap_or(0),
        head: boxes.iter().position(|b| b.name == "head"),
        eye: brood::eyes(g),
    }
}

/// **A unit box with rounded edges, cut evenly**: the very surface of
/// `shapes::soft_box(Vec3::ONE, 0.3, ..)` -- the box a creature is drawn and
/// hit as -- with its vertices in a grid on each face. The soft box's own
/// crowd at its edges and leave a face's middle bare, which paint cannot be
/// put on. The mesh, and its positions and normals.
fn gridded(cuts: usize) -> (Mesh, Vec<Vec3>, Vec<Vec3>) {
    // The soft box's surface is where this norm of a point is a half.
    const POWER: f32 = 2.0 / 0.3;
    let (mut at, mut normal) = (Vec::new(), Vec::new());
    let mut tris: Vec<u32> = Vec::new();
    for face in 0..6 {
        let (axis, sign) = (face / 2, if face % 2 == 0 { 1.0 } else { -1.0 });
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let base = at.len() as u32;
        for i in 0..=cuts {
            for j in 0..=cuts {
                let mut d = Vec3::ZERO;
                d[axis] = sign;
                d[a] = i as f32 / cuts as f32 * 2.0 - 1.0;
                d[b] = j as f32 / cuts as f32 * 2.0 - 1.0;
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
        let row = cuts as u32 + 1;
        for i in 0..cuts as u32 {
            for j in 0..cuts as u32 {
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
    (mesh, at, normal)
}

/// How a part's box is turned and how big it is: its unit box's `x` along its
/// axis, `y` up and `z` across. `IDENTITY` and nothing for a box with no axis.
fn placed(b: &PartBox) -> (Quat, Vec3) {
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

/// Put every member of every awake swarm where its record says: the swarm's
/// own body, which a blow is tested against, is not drawn while it lives.
pub fn place_mites(
    sim: Res<crate::Sim>,
    coats: Res<Coats>,
    mut pieces: Query<(
        &MitePiece,
        &mut Transform,
        &mut Visibility,
        &mut Mesh3d,
        &mut MeshMaterial3d<SkinMaterial>,
    )>,
    mut scratch: Local<Vec<Mite>>,
) {
    let w = &sim.cur;
    let swarming = w.bred.on && w.bred.live.iter().any(|l| world::swarm_of(l).is_some());
    if !swarming {
        for (_, _, mut visible, _, _) in pieces.iter_mut() {
            if *visible != Visibility::Hidden {
                *visible = Visibility::Hidden;
            }
        }
        return;
    }
    scratch.resize(MAX_MITES, Mite::default());
    let ground = w.terrain();
    let n = mites(w, &ground, &mut scratch);
    let halves: [Vec3; LIVE] = std::array::from_fn(|slot| {
        let l = &w.bred.live[slot];
        if world::swarm_of(l).is_none() {
            return Vec3::ZERO;
        }
        let h = world::member_half(l.kind as usize);
        Vec3::new(f(h.x) * 2.0, f(h.z) * 2.0, f(h.y) * 2.0)
    });
    for (piece, mut transform, mut visible, mut mesh, mut material) in pieces.iter_mut() {
        let Some(m) = scratch[..n].get(piece.0) else {
            if *visible != Visibility::Hidden {
                *visible = Visibility::Hidden;
            }
            continue;
        };
        let turns = m.yaw * std::f32::consts::TAU;
        let along = Vec3::new(turns.cos(), 0.0, turns.sin());
        let side = along.cross(Vec3::Y);
        *transform = Transform {
            translation: Vec3::from(m.at),
            rotation: Quat::from_mat3(&Mat3::from_cols(along, Vec3::Y, side)),
            scale: halves[m.slot as usize],
        };
        let kind = w.bred.live[m.slot as usize].kind as usize;
        let Some(skin) = coats.skins[kind.min(ALL - 1)].as_ref() else {
            continue;
        };
        if mesh.0 != skin.member {
            mesh.0 = skin.member.clone();
        }
        material.0 = coats.alive[skin.hide].clone();
        *visible = Visibility::Inherited;
    }
}

/// Put every box of every awake creature where the snapshot says.
pub fn place(
    sim: Res<crate::Sim>,
    mut coats: ResMut<Coats>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SkinMaterial>>,
    mut worn: Local<[Option<StoneTell>; LIVE]>,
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
    if !w.bred.on {
        for (_, _, mut visible, _, _) in pieces.iter_mut() {
            *visible = Visibility::Hidden;
        }
        for (_, _, mut visible, _) in eyes.iter_mut() {
            *visible = Visibility::Hidden;
        }
        return;
    }
    // Every skin of this place's kinds, made the first frame it keeps them.
    for kind in world::kinds_of(w.arena) {
        if coats.skins[kind].is_none() {
            coats.skins[kind] = Some(skin_of(kind, &mut meshes));
        }
    }
    let origin = w.map_origin();
    // What each slot's stone indicator is doing: swelling and warming
    // through a stone windup, resting in grey otherwise.
    let ground = w.terrain();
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
    let blank = PartBox {
        centre: sim::V3::ZERO,
        axes: [sim::V3::ZERO; 3],
        half: sim::V3::ZERO,
        name: "",
    };
    let mut boxes = [[blank; MAX_PARTS]; LIVE];
    let mut counts = [0usize; LIVE];
    for slot in 0..LIVE {
        counts[slot] = world::boxes(&w.bred.live[slot], w.frame as i32, origin, &mut boxes[slot]);
    }
    for (piece, mut transform, mut visible, mut mesh, mut material) in pieces.iter_mut() {
        let Piece(slot, part) = *piece;
        if part >= counts[slot] {
            *visible = Visibility::Hidden;
            continue;
        }
        let live = &w.bred.live[slot];
        // A swarm that lives is drawn as its members (`place_mites`).
        if world::swarm_of(live).is_some() {
            *visible = Visibility::Hidden;
            continue;
        }
        let b = &boxes[slot][part];
        let (turn, size) = placed(b);
        if size == Vec3::ZERO {
            *visible = Visibility::Hidden;
            continue;
        }
        let Some(skin) = coats.skins[(live.kind as usize).min(ALL - 1)].as_ref() else {
            *visible = Visibility::Hidden;
            continue;
        };
        // A stone look is the stone's, and swells through a stone windup.
        let stone = live.alive() && b.name.starts_with("look.stone.");
        let swell = if stone { tells[slot].swell } else { 1.0 };
        *transform = Transform {
            translation: v(b.centre),
            rotation: turn,
            scale: size * swell,
        };
        let painted = if stone {
            &coats.cube
        } else {
            skin.parts.get(part).unwrap_or(&coats.cube)
        };
        if mesh.0 != *painted {
            mesh.0 = painted.clone();
        }
        material.0 = if stone {
            coats.stone[slot].clone()
        } else if live.alive() {
            coats.alive[skin.hide].clone()
        } else {
            coats.dead.clone()
        };
        *visible = Visibility::Inherited;
    }
    // Two eyes on the head of each creature that stands as one body.
    for (eye, mut transform, mut visible, mut material) in eyes.iter_mut() {
        let EyePiece(slot, side, pupil) = *eye;
        let live = &w.bred.live[slot];
        let seen = (live.alive() && world::swarm_of(live).is_none())
            .then(|| coats.skins[(live.kind as usize).min(ALL - 1)].as_ref())
            .flatten()
            .and_then(|skin| Some((skin, skin.head.filter(|&h| h < counts[slot])?)));
        let Some((skin, head)) = seen.filter(|(s, _)| !pupil || s.eye.pupil.is_some()) else {
            *visible = Visibility::Hidden;
            continue;
        };
        let b = &boxes[slot][head];
        let (turn, size) = placed(b);
        let out = if side == 0 { -1.0 } else { 1.0 };
        let r = (size.y.min(size.z) * 0.5 * skin.eye.size).clamp(0.035, 0.24);
        // Forward and high on the side of the head, standing a little proud.
        let mut at = Vec3::new(0.24, 0.14, 0.47 * out) * size;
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
            coats
                .irises
                .iter()
                .find(|(c, _)| *c == skin.eye.iris)
                .map_or_else(|| coats.pupil.clone(), |(_, m)| m.clone())
        };
        *visible = Visibility::Inherited;
    }
}

/// **The slab a stone creature holds, and throws**: cupped at the chest
/// through a hurl's windup, in the air through its flight (the cue's, which is
/// where the blow is). Hidden otherwise.
pub fn place_slabs(
    sim: Res<crate::Sim>,
    mut slabs: Query<(&Slab, &mut Transform, &mut Visibility)>,
) {
    let w = &sim.cur;
    let ground = w.terrain();
    let origin = w.map_origin();
    let now = w.frame as i32;
    for (slab, mut transform, mut visible) in slabs.iter_mut() {
        let cue = w
            .bred
            .on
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The painted box is the box that was there: the same surface, facing
    /// out.
    #[test]
    fn the_painted_box_is_the_soft_box() {
        let (mesh, at, normal) = gridded(6);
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
