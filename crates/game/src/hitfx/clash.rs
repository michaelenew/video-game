//! A cold crossed glint and an expanding ring on a Champion stopping a
//! moving plate. Follow the physical contact through hitstop. A guard,
//! an ordinary sword hit, or a heavy swing into air cannot light this.
use super::{flat, hoop, plane};
use bevy::{
    pbr::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};
use sim::breed::quarry::{self, Tail};

#[derive(Component)]
pub(super) struct Clash(bool);

pub(super) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paint: ResMut<Assets<StandardMaterial>>,
) {
    let mut rays = Vec::new();
    for k in 0..12 {
        let d = Vec2::from_angle(0.48 + k as f32 * std::f32::consts::TAU / 12.);
        let side = d.perp() * 0.046;
        let reach = match k % 3 {
            0 => 1.,
            1 => 0.38,
            _ => 0.23,
        };
        rays.push(([side, -side, d * reach], 1.));
    }
    for (ring, mesh, colour) in [
        (true, hoop(0.027), [0.15, 1.05, 2.5]),
        (false, plane(&rays), [2., 3., 4.]),
    ] {
        commands.spawn((
            Clash(ring),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paint.add(flat(colour, 0.9))),
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

fn contact(w: &sim::World) -> Option<(Vec3, f32)> {
    if !w.bred.on {
        return None;
    }
    let l = w
        .bred
        .live
        .iter()
        .find(|l| quarry::is(l) && Tail::of(l).repelled_at().is_some())?;
    let tail = Tail::of(l);
    let age = (tail.frame() - tail.repelled_at()?) as f32;
    let freeze = f32::from(sim::tuning::clash_freeze()).max(1.);
    if age >= freeze {
        return None;
    }
    let (_, p) = w.players.iter().enumerate().find(|(seat, p)| {
        l.struck & (1 << seat) != 0 && p.parried > 0 && p.class.uses_the_grid()
    })?;
    let chest = p
        .pos
        .add(sim::V3::new(sim::Fx::ZERO, sim::Fx::ONE, sim::Fx::ZERO));
    let piece = quarry::pieces(l)
        .into_iter()
        .min_by_key(|q| sim::math::wide_len(q.at.sub(chest)))?;
    let v = |p: sim::V3| {
        Vec3::new(
            p.x.to_f32_for_render(),
            p.y.to_f32_for_render(),
            p.z.to_f32_for_render(),
        )
    };
    let at = v(piece.at);
    let out = (v(chest) - at).normalize_or_zero();
    Some((at + out * piece.girth.to_f32_for_render(), age / freeze))
}

pub(super) fn draw(
    sim: Res<crate::Sim>,
    camera: Query<&Transform, (With<crate::MainCamera>, Without<Clash>)>,
    mut parts: Query<(&Clash, &mut Transform, &mut Visibility)>,
) {
    let hit = contact(&sim.cur);
    for (part, mut tf, mut visible) in &mut parts {
        let (Some((centre, t)), Ok(eye)) = (hit, camera.single()) else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        let size = if part.0 {
            0.2 + 1.7 * t
        } else {
            1.65 * (1. - t).powi(2)
        };
        tf.translation = centre + (eye.translation - centre).normalize_or_zero() * 0.15;
        tf.rotation = eye.rotation;
        tf.scale = if part.0 {
            Vec3::new(size, size * (1. - t), 1.)
        } else {
            Vec3::splat(size)
        };
        visible.set_if_neq(Visibility::Inherited);
    }
}
