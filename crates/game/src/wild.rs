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

use bevy::prelude::*;
use sim::beast::MAX_PARTS;
use sim::breed::world::{self, DOZEN, LIVE, PartBox};
use sim::fixed::Fx;

/// One box of the pool: which creature slot, which part.
#[derive(Component)]
pub struct Piece(pub usize, pub usize);

#[derive(Resource)]
pub struct Coats {
    alive: Vec<Handle<StandardMaterial>>,
    dead: Handle<StandardMaterial>,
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
    let alive = (0..DOZEN)
        .map(|k| {
            // Twelve hues round the wheel: which of the dozen it is.
            let hue = k as f32 / DOZEN as f32 * 360.0;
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
    commands.insert_resource(Coats { alive, dead });
}

/// Put every box of every awake creature where the snapshot says.
pub fn place(
    sim: Res<crate::Sim>,
    coats: Res<Coats>,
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
        let b = &boxes[slot][part];
        let along = v(b.axes[0]).normalize_or_zero();
        let up = (v(b.axes[2]) - along * v(b.axes[2]).dot(along)).normalize_or_zero();
        if along == Vec3::ZERO || up == Vec3::ZERO {
            *visible = Visibility::Hidden;
            continue;
        }
        let side = along.cross(up);
        *transform = Transform {
            translation: v(b.centre),
            rotation: Quat::from_mat3(&Mat3::from_cols(along, up, side)),
            scale: Vec3::new(f(b.half.x) * 2.0, f(b.half.z) * 2.0, f(b.half.y) * 2.0),
        };
        material.0 = if live.alive() {
            coats.alive[(live.kind as usize).min(DOZEN - 1)].clone()
        } else {
            coats.dead.clone()
        };
        *visible = Visibility::Inherited;
    }
}
