//! **The Underfall's bred creatures, as boxes** (`sim::breed::world`).
//!
//! The first slice draws the body the simulation fights with and nothing
//! more: each part of a creature's built body is one box, posed from the
//! snapshot's record by the creature's own drive (`world::boxes`), so a
//! windup, a stride and a strike are the body doing them, and **the box you
//! see is the box a blow is tested against**. There is no skin, no hide, no
//! eyes and no gait smoothing between snapshots: a bred creature here is a
//! creature of boxes, tinted by the row it is, and darkened once it is dead.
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
use look::magic::{self, StoneTell};
use sim::beast::MAX_PARTS;
use sim::breed::world::{self, ALL, LIVE, PartBox};
use sim::fixed::Fx;
use view::wild::{MAX_MITES, Mite, mites};

/// One box of the pool: which creature slot, which part.
#[derive(Component)]
pub struct Piece(pub usize, pub usize);

/// One member of a swarm of the pool.
#[derive(Component)]
pub struct MitePiece(pub usize);

/// The box a stone creature has in its hand, or has thrown: one a slot.
#[derive(Component)]
pub struct Slab(pub usize);

#[derive(Resource)]
pub struct Coats {
    alive: Vec<Handle<StandardMaterial>>,
    dead: Handle<StandardMaterial>,
    /// What the stone indicator parts of each live slot are drawn in: a
    /// material a slot, because a windup changes it.
    stone: [Handle<StandardMaterial>; LIVE],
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
) {
    let alive = (0..ALL)
        .map(|k| {
            // A hue a kind, by the golden angle so neighbours differ: which of
            // the pool's kinds it is, the Underfall's and the Wood's.
            let hue = (k as f32 * 0.618_034).fract() * 360.0;
            materials.add(StandardMaterial {
                base_color: Color::hsl(hue, 0.55, 0.5),
                perceptual_roughness: 0.8,
                ..default()
            })
        })
        .collect();
    let dead = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.15, 0.15),
        perceptual_roughness: 1.0,
        ..default()
    });
    let cube = meshes.add(crate::shapes::soft_box(Vec3::ONE, 0.3, 6, None));
    let rest = magic::stone_tell(0.0, false);
    let stone = std::array::from_fn(|_| materials.add(stone_material(&rest)));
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
    for i in 0..MAX_MITES {
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(dead.clone()),
            Transform::default(),
            Visibility::Hidden,
            MitePiece(i),
        ));
    }
    commands.insert_resource(Coats { alive, dead, stone });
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
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    mut scratch: Local<Vec<Mite>>,
) {
    let w = &sim.cur;
    let swarming = w.bred.on && w.bred.live.iter().any(|l| world::swarm_of(l).is_some());
    if !swarming {
        for (_, _, mut visible, _) in pieces.iter_mut() {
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
    for (piece, mut transform, mut visible, mut material) in pieces.iter_mut() {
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
        material.0 = coats.alive[kind.min(ALL - 1)].clone();
        *visible = Visibility::Inherited;
    }
}

/// Put every box of every awake creature where the snapshot says.
pub fn place(
    sim: Res<crate::Sim>,
    coats: Res<Coats>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut worn: Local<[Option<StoneTell>; LIVE]>,
    mut pieces: Query<(
        &Piece,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let w = &sim.cur;
    if !w.bred.on {
        for (_, _, mut visible, _) in pieces.iter_mut() {
            *visible = Visibility::Hidden;
        }
        return;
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
                *m = stone_material(&tells[slot]);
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
    for (piece, mut transform, mut visible, mut material) in pieces.iter_mut() {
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
        let along = v(b.axes[0]).normalize_or_zero();
        let up = (v(b.axes[2]) - along * v(b.axes[2]).dot(along)).normalize_or_zero();
        if along == Vec3::ZERO || up == Vec3::ZERO {
            *visible = Visibility::Hidden;
            continue;
        }
        let side = along.cross(up);
        // A stone look is the stone's, and swells through a stone windup.
        let stone = live.alive() && b.name.starts_with("look.stone.");
        let swell = if stone { tells[slot].swell } else { 1.0 };
        *transform = Transform {
            translation: v(b.centre),
            rotation: Quat::from_mat3(&Mat3::from_cols(along, up, side)),
            scale: Vec3::new(f(b.half.x) * 2.0, f(b.half.z) * 2.0, f(b.half.y) * 2.0) * swell,
        };
        material.0 = if stone {
            coats.stone[slot].clone()
        } else if live.alive() {
            coats.alive[(live.kind as usize).min(ALL - 1)].clone()
        } else {
            coats.dead.clone()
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
