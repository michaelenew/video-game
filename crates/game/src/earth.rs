//! **Thrown earth and trees that go over, drawn** (`sim::heave::scenery`):
//! the clods, the crumbs that go with them, and the trial line's trees. Where
//! everything is is `view::heave`'s; this is the Bevy half. A clod is a lump
//! of the earth the plates' sides show, grass on top of some; a tree is the
//! mountain pine of the heights on a trunk as thick as the one that is solid.

use std::sync::Arc;

use bevy::prelude::*;
use look::palette::Cut;
use sim::Fx;
use sim::atlas::Atlas;
use view::heave::{CRUMBS, ClodPose, TreePose};

use crate::heave::Broken;
use crate::land::palette_at;
use crate::paint::Paint;
use crate::stream::Stream;

#[derive(Component, Clone, Copy)]
enum Piece {
    Clod(usize),
    Crumb(usize, usize),
    Trunk(usize, usize),
    Crown(usize),
    Joint(usize, usize),
}

#[derive(Resource, Default)]
struct Earth {
    of: Option<Arc<Broken>>,
    root: Option<Entity>,
    /// Each tree's height as its crown was built.
    high: Vec<f32>,
}

pub struct EarthPlugin;

impl Plugin for EarthPlugin {
    fn build(&self, app: &mut App) {
        crate::bowl_trees::install(app);
        app.init_resource::<Earth>()
            .add_systems(Update, draw.after(crate::stream::stream));
    }
}

fn still(atlas: &Atlas, x: f32, z: f32) -> f32 {
    let fx = |v: f32| Fx::from_raw((v as f64 * 65536.0) as i32);
    atlas
        .relief_at(sim::atlas::lower_land(fx(x), fx(z)))
        .to_f32_for_render()
}

/// A point with its height over the still ground, as a point of the map.
fn on(atlas: &Atlas, p: [f32; 3]) -> Vec3 {
    Vec3::new(p[0], p[1] + still(atlas, p[0], p[2]), p[2])
}

fn build(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    paints: &mut Assets<Paint>,
    atlas: &Atlas,
    root: Entity,
    w: &sim::World,
) -> Vec<f32> {
    let mut palettes = std::collections::HashMap::new();
    let start = sim::heave::along(w.heave.line, Fx::ZERO).0;
    let (x, z) = (start.x.to_f32_for_render(), start.z.to_f32_for_render());
    let palette = palette_at(atlas, x, z, &mut palettes);
    let rgb = |c: [f32; 3], k: f32| [c[0] * k, c[1] * k, c[2] * k];
    let lumps: Vec<Handle<Mesh>> = (0..4)
        .map(|k| meshes.add(crate::shapes::rock(Vec3::ONE, 41 + k, None)))
        .collect();
    let cap = meshes.add(Sphere::new(0.5).mesh().ico(1).unwrap());
    let earth: Vec<Handle<Paint>> = [(Cut::Topsoil, 1.0), (Cut::Earth, 0.85), (Cut::Earth, 1.0)]
        .iter()
        .map(|&(c, k)| paints.add(Paint::srgb(rgb(palette.cut_earth(c), k))))
        .collect();
    let turf = paints.add(Paint::srgb(palette.of(sim::arena::Material::Grass)));
    let hidden = || (Transform::default(), Visibility::Hidden);
    for k in 0..w.heave.clods() {
        let lump = commands
            .spawn((
                Mesh3d(lumps[k % lumps.len()].clone()),
                MeshMaterial3d(earth[k % earth.len()].clone()),
                hidden(),
                Piece::Clod(k),
                ChildOf(root),
            ))
            .id();
        // Grass still on top of some.
        if k % 5 < 2 {
            commands.spawn((
                Mesh3d(cap.clone()),
                MeshMaterial3d(turf.clone()),
                Transform::from_xyz(0.0, 0.34, 0.0).with_scale(Vec3::new(0.82, 0.3, 0.78)),
                ChildOf(lump),
            ));
        }
        for j in 0..CRUMBS {
            commands.spawn((
                Mesh3d(lumps[(k + j) % lumps.len()].clone()),
                MeshMaterial3d(earth[(k + j) % earth.len()].clone()),
                hidden(),
                Piece::Crumb(k, j),
                ChildOf(root),
            ));
        }
    }
    let trunk = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(9));
    let bark = paints.add(Paint::srgb(palette.bark()));
    let white = paints.add(Paint {
        two_sided: true,
        ..Paint::white()
    });
    (0..w.heave.trees())
        .map(|k| {
            let t = w.heave.tree(k, w.frame).expect("a tree of the line");
            let high = t.high.to_f32_for_render();
            let mut kit = crate::forms::Kit::new();
            crate::forms::summit::pine(
                &mut kit,
                Vec3::ZERO,
                high * 1.12,
                Vec3::ZERO,
                k as u32 * 97 + 5,
                &palette,
            );
            commands.spawn((
                Mesh3d(meshes.add(kit.build())),
                MeshMaterial3d(white.clone()),
                Transform::default(),
                Visibility::Inherited,
                Piece::Crown(k),
                ChildOf(root),
            ));
            for i in 0..sim::heave::scenery::LOG_PIECES {
                commands.spawn((
                    Mesh3d(trunk.clone()),
                    MeshMaterial3d(bark.clone()),
                    Transform::default(),
                    Visibility::Inherited,
                    Piece::Trunk(k, i),
                    ChildOf(root),
                ));
            }
            for i in 0..sim::heave::scenery::LOG_PIECES - 1 {
                commands.spawn((
                    Mesh3d(trunk.clone()),
                    MeshMaterial3d(bark.clone()),
                    hidden(),
                    Piece::Joint(k, i),
                    ChildOf(root),
                ));
            }
            high
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    sim: Res<crate::Sim>,
    stream: Res<Stream>,
    mut st: ResMut<Earth>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
    mut roots: Query<&mut Transform, Without<Piece>>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>,
) {
    // The pit can reserve its terrain before the first step. Its clods
    // and trees need the actual line and cannot be built from Heave::NONE.
    let now = stream.broken().filter(|_| sim.cur.heave.line != 0);
    let same = match (&st.of, now) {
        (None, None) => true,
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => false,
    };
    if !same {
        if let Some(root) = st.root.take() {
            commands.entity(root).despawn();
        }
        st.of = None;
    }
    let (Some(broken), Some(origin)) = (now.cloned(), stream.origin()) else {
        return;
    };
    let w = &sim.cur;
    let atlas = sim::atlas::of(w.arena);
    let Some(root) = st.root else {
        let root = commands
            .spawn((
                Transform::from_translation(-origin),
                Visibility::default(),
                Name::new("thrown earth and trees"),
            ))
            .id();
        st.high = build(&mut commands, &mut meshes, &mut paints, atlas, root, w);
        st.root = Some(root);
        st.of = Some(broken);
        return;
    };
    if let Ok(mut t) = roots.get_mut(root) {
        t.translation = -origin;
    }
    let was = (sim.prev.heave, sim.prev.frame);
    let is = (w.heave, w.frame);
    let alpha = sim.clock.alpha();
    // A clod and its crumbs, and a tree's four parts, ask the same: kept for
    // the one before.
    let mut lump: Option<(usize, Option<ClodPose>)> = None;
    let mut tree: Option<(usize, Option<TreePose>)> = None;
    for (&piece, mut place, mut seen) in &mut pieces {
        let next = match piece {
            Piece::Clod(k) | Piece::Crumb(k, _) => {
                if lump.is_none_or(|l| l.0 != k) {
                    lump = Some((k, view::heave::clod(was, is, k, alpha)));
                }
                let pose = lump.and_then(|l| l.1);
                match (piece, pose) {
                    (Piece::Clod(_), Some(p)) => Some(
                        Transform::from_translation(on(atlas, p.at))
                            .with_rotation(
                                Quat::from_axis_angle(Vec3::from(p.about), p.turn)
                                    * Quat::from_rotation_y((p.seed % 628) as f32 / 100.0),
                            )
                            .with_scale(Vec3::splat(p.size)),
                    ),
                    (Piece::Crumb(_, j), Some(p)) => {
                        let under = w.heave.lift(
                            w.frame,
                            Fx::from_raw((p.at[0] as f64 * 65536.0) as i32),
                            Fx::from_raw((p.at[2] as f64 * 65536.0) as i32),
                        );
                        view::heave::crumb(&p, j, under.to_f32_for_render()).map(|(at, size)| {
                            Transform::from_translation(on(atlas, at))
                                .with_rotation(Quat::from_euler(
                                    EulerRot::XYZ,
                                    p.turn * 1.7 + j as f32,
                                    j as f32 * 2.1,
                                    p.turn,
                                ))
                                .with_scale(Vec3::splat(size))
                        })
                    }
                    _ => None,
                }
            }
            Piece::Trunk(k, _) | Piece::Crown(k) | Piece::Joint(k, _) => {
                if tree.is_none_or(|t| t.0 != k) {
                    tree = Some((k, view::heave::tree(was, is, k, alpha)));
                }
                let rod = |(a, b, r): ([f32; 3], [f32; 3], f32)| {
                    let (a, b) = (on(atlas, a), on(atlas, b));
                    Transform::from_translation((a + b) * 0.5)
                        .with_rotation(Quat::from_rotation_arc(
                            Vec3::Y,
                            (b - a).normalize_or(Vec3::Y),
                        ))
                        .with_scale(Vec3::new(r, a.distance(b), r))
                };
                tree.and_then(|t| t.1).and_then(|p| match piece {
                    Piece::Trunk(_, i) => Some(rod(p.trunk[i])),
                    Piece::Joint(_, i) => p.joint(i).map(rod),
                    _ => {
                        let (a, b) = (on(atlas, p.foot), on(atlas, p.tip));
                        // Its boughs crush under it as it comes to lie.
                        let thin = 1.0 - 0.6 * p.down * p.down;
                        let turned =
                            Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y));
                        let long = a.distance(b) / st.high[k].max(0.1);
                        Some(
                            Transform::from_translation(a)
                                .with_rotation(turned)
                                .with_scale(Vec3::new(thin, long, thin)),
                        )
                    }
                })
            }
        };
        match next {
            Some(t) => {
                place.set_if_neq(t);
                seen.set_if_neq(Visibility::Inherited);
            }
            None => {
                seen.set_if_neq(Visibility::Hidden);
            }
        }
    }
}
