//! **Dust where the ground breaks, drawn**: `view::dust` says which puffs
//! there are; this is the Bevy half.
//!
//! **One mesh, written over each frame**, [`MAX_PUFFS`] puffs of a few soft
//! shapes each: a ragged disc turned to the camera, full across its middle
//! and fading out at its edge, and thinned where it nears the ground so it
//! meets it without a line. Their colours are the land's cut earth and dust
//! (`look::Palette`), lit as ground is. The standard material, blended, which
//! `warm` primes as the mesh is made. Nothing is drawn or asked while the
//! world has no line.

use bevy::pbr::NotShadowCaster;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::{NoFrustumCulling, VisibilitySystems};
use look::palette::Cut;
use sim::Fx;
use sim::arena::Material;
use view::dust::{MAX_PUFFS, Puff, leaves, puffs};

use crate::land::palette_at;
use crate::stream::Stream;

/// How dark the dust is beside the earth it came off: it is lit from above
/// over its whole face, which a side of cut earth is not.
const SHADE: f32 = 0.55;

/// Shapes to a puff, and corners round each.
const LOBES: usize = 4;
const SIDES: usize = 9;
/// A shape's middle and two rings.
const EACH: usize = 1 + 2 * SIDES;
const VERTICES: usize = MAX_PUFFS * LOBES * EACH;
/// How far over the ground a shape comes to its full thickness, metres.
const MEETS: f32 = 0.8;

/// Where a puff's shapes sit, across and up, and how big, in its radius.
const SHAPES: [(f32, f32, f32); LOBES] = [
    (-0.55, -0.15, 0.68),
    (0.6, -0.1, 0.62),
    (0.05, 0.0, 0.85),
    (0.1, 0.45, 0.55),
];

#[derive(Resource)]
struct HeaveDust {
    entity: Entity,
    mesh: Handle<Mesh>,
    /// The earth and the dust of the line's place, linear, once asked.
    colours: Option<(u8, [f32; 3], [f32; 3])>,
    /// A record that has had no dust since this frame.
    bare: Option<(sim::heave::Heave, u32)>,
    positions: Vec<[f32; 3]>,
    tints: Vec<[f32; 4]>,
    /// For `--profile`: frames drawn, their time and the longest.
    cost: (u32, f64, f64),
}

/// Frames a record must have had no dust before it is not asked again: longer
/// than a clod flies.
const QUIET: u32 = 600;

pub struct HeaveDustPlugin;

impl Plugin for HeaveDustPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(
            PostUpdate,
            // With the camera where it is this frame.
            draw.before(TransformSystem::TransformPropagate)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut indices = Vec::with_capacity(MAX_PUFFS * LOBES * SIDES * 9);
    for shape in 0..MAX_PUFFS * LOBES {
        let middle = (shape * EACH) as u32;
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            let (a, b) = (middle + 1 + i as u32, middle + 1 + j as u32);
            let (c, d) = (a + SIDES as u32, b + SIDES as u32);
            indices.extend_from_slice(&[middle, a, b, a, c, d, a, d, b]);
        }
    }
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0_f32; 3]; VERTICES])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0_f32, 1.0, 0.0]; VERTICES])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0_f32; 4]; VERTICES])
    .with_inserted_indices(Indices::U32(indices));
    let mesh = meshes.add(mesh);
    let material = materials.add(StandardMaterial {
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        cull_mode: None,
        ..default()
    });
    let entity = commands
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            NoFrustumCulling,
            Name::new("dust off broken ground"),
        ))
        .id();
    commands.insert_resource(HeaveDust {
        entity,
        mesh,
        colours: None,
        bare: None,
        positions: vec![[0.0; 3]; VERTICES],
        tints: vec![[0.0; 4]; VERTICES],
        cost: (0, 0.0, 0.0),
    });
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A puff as it stands in the picture's coordinates.
#[derive(Clone, Copy, Default)]
struct Stood {
    at: Vec3,
    floor: f32,
    radius: f32,
    thick: f32,
    pale: f32,
    seed: u32,
    far: f32,
}

#[allow(clippy::too_many_arguments)] // a Bevy system: its arguments are its resources
fn draw(
    sim: Res<crate::Sim>,
    stream: Res<Stream>,
    boom: Res<crate::beast::Boom>,
    mut st: ResMut<HeaveDust>,
    mut meshes: ResMut<Assets<Mesh>>,
    cameras: Query<&Transform, With<crate::MainCamera>>,
    mut drawn: Query<(&mut Transform, &mut Visibility), Without<crate::MainCamera>>,
) {
    let st = &mut *st;
    let Ok((mut place, mut seen)) = drawn.get_mut(st.entity) else {
        return;
    };
    let w = &sim.cur;
    let (Some(origin), Ok(camera)) = (stream.origin(), cameras.single()) else {
        seen.set_if_neq(Visibility::Hidden);
        return;
    };
    let quiet = st
        .bare
        .is_some_and(|(h, since)| h == w.heave && w.frame.wrapping_sub(since) > QUIET);
    if w.heave.line == 0 || quiet {
        seen.set_if_neq(Visibility::Hidden);
        return;
    }
    let started = Instant::now();
    let mut list = [Puff::default(); MAX_PUFFS];
    let n = puffs(&w.heave, w.frame, sim.clock.alpha(), &mut list);
    if n == 0 {
        if st.bare.is_none_or(|b| b.0 != w.heave) {
            st.bare = Some((w.heave, w.frame));
        }
        seen.set_if_neq(Visibility::Hidden);
        return;
    }
    st.bare = None;
    let atlas = sim::atlas::of(w.arena);
    let (earth, dust) = match st.colours {
        Some((line, earth, dust)) if line == w.heave.line => (earth, dust),
        _ => {
            let at = sim::heave::along(w.heave.line, Fx::ZERO).0;
            let palette = palette_at(
                atlas,
                at.x.to_f32_for_render(),
                at.z.to_f32_for_render(),
                &mut Default::default(),
            );
            // The cut earth, warmed with the topsoil's brown.
            let cut = palette.cut_earth(Cut::Earth);
            let top = palette.cut_earth(Cut::Topsoil);
            let earth = look::tint::linear(look::tint::mix(cut, top, 0.75));
            let dust = look::tint::linear(palette.dust(Material::Ground));
            st.colours = Some((w.heave.line, earth, dust));
            (earth, dust)
        }
    };
    let fx = |v: f32| Fx::from_raw((v as f64 * 65536.0) as i32);
    let eye = camera.translation;
    let to = boom.to;
    let mut stood = [Stood::default(); MAX_PUFFS];
    let mut m = 0;
    for p in &list[..n] {
        let still = atlas
            .relief_at(sim::atlas::lower_land(fx(p.at[0]), fx(p.at[2])))
            .to_f32_for_render();
        let at = Vec3::new(p.at[0], p.at[1] + still, p.at[2]) - origin;
        let thick = p.thick * leaves(at.to_array(), p.radius, eye.to_array(), to.to_array());
        if thick > 0.004 {
            stood[m] = Stood {
                at,
                floor: p.floor + still - origin.y,
                radius: p.radius,
                thick,
                pale: p.pale,
                seed: p.seed,
                far: at.distance_squared(eye),
            };
            m += 1;
        }
    }
    let stood = &mut stood[..m];
    // Blended: the furthest first.
    stood.sort_unstable_by(|a, b| b.far.total_cmp(&a.far));
    let Some(mesh) = meshes.get_mut(&st.mesh) else {
        return;
    };
    let anchor = stood.iter().map(|p| p.at).sum::<Vec3>() / m.max(1) as f32;
    let (right, up) = (camera.right().as_vec3(), camera.up().as_vec3());
    let toward = -camera.forward().as_vec3();
    st.positions.fill([0.0; 3]);
    st.tints.fill([0.0; 4]);
    for (slot, p) in stood.iter().enumerate() {
        for (l, &(x, y, size)) in SHAPES.iter().enumerate() {
            let base = (slot * LOBES + l) * EACH;
            let seed = p
                .seed
                .rotate_left(l as u32 * 8 + 3)
                .wrapping_mul(0x2545_F491);
            let jitter = |k: u32| ((seed.rotate_right(k * 5) & 0xff) as f32 / 255.0) - 0.5;
            let middle = p.at
                + right * ((x + 0.3 * jitter(0)) * p.radius)
                + up * ((y + 0.25 * jitter(1)) * p.radius * 0.7)
                + toward * (l as f32 * 0.04);
            // The low shapes of the earth's colour, the high ones paler.
            let pale = (p.pale + 0.35 * y + 0.2 * jitter(2)).clamp(0.0, 1.0);
            // Between the earth and the dust, and never as pale as that:
            // lit from above it is brighter than it is mixed, and reads as
            // cloud.
            let rgb: [f32; 3] =
                std::array::from_fn(|k| (earth[k] + (dust[k] - earth[k]) * pale * 0.22) * SHADE);
            let mut put = |i: usize, at: Vec3, alpha: f32| {
                let met = smooth((at.y - p.floor + 0.1) / MEETS);
                st.positions[base + i] = (at - anchor).to_array();
                st.tints[base + i] = [rgb[0], rgb[1], rgb[2], alpha * met];
            };
            put(0, middle, p.thick);
            for i in 0..SIDES {
                let ragged = (seed.rotate_right(i as u32 * 7) & 0xff) as f32 / 255.0;
                let turn = i as f32 / SIDES as f32 * std::f32::consts::TAU + jitter(3) * 2.0;
                // Wider than it is high: a bank that rolls, not a ball.
                let out = (right * turn.cos() * 1.15 + up * turn.sin() * 0.62)
                    * (size * p.radius * (0.75 + 0.55 * ragged));
                put(1 + i, middle + out * 0.66, p.thick * 0.8);
                put(1 + SIDES + i, middle + out * 1.08, 0.0);
            }
        }
    }
    if let Some(VertexAttributeValues::Float32x3(to)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        to.copy_from_slice(&st.positions);
    }
    if let Some(VertexAttributeValues::Float32x4(to)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
        to.copy_from_slice(&st.tints);
    }
    place.translation = anchor;
    seen.set_if_neq(Visibility::Inherited);
    let us = started.elapsed().as_secs_f64() * 1e6;
    st.cost = (st.cost.0 + 1, st.cost.1 + us, st.cost.2.max(us));
    if st.cost.0 >= 60 {
        if crate::platform::flag("--profile") {
            crate::platform::log(&format!(
                "heave dust: {} frames, {:.0} us each, worst {:.0}",
                st.cost.0,
                st.cost.1 / st.cost.0 as f64,
                st.cost.2
            ));
        }
        st.cost = (0, 0.0, 0.0);
    }
}
