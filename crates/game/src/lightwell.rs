//! **The daylight down the Underfall's two holes**, drawn: under each, a patch
//! of lit water and ground where the day reaches the pit, a faint shaft of
//! lit haze above it, and one spot light for what moves (the roof is solid
//! everywhere else, so nothing but a hole lights the pit by day). The Bevy half of `look::lightwell`, which says where
//! the sun gets through and in what colours; nothing here decides either.
//!
//! Both are **light, not things**: added to the picture rather than laid
//! over it, so the water and the ground under them stay in view -- a pale
//! slab drawn on the lake was taken for a walkway (decision 0006) -- and
//! feathered, so that neither has an edge to stand on. Neither is solid, and
//! neither casts a shadow. Two meshes, one material each, no allocation
//! after they are made.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use look::Palette;
use look::lightwell::{FEATHER, PATCH_GAIN, Patch, SHAFT_GAIN};

use crate::paint::Materials;
use crate::shapes::hash01;

/// A mesh being laid out: positions, vertex colours (rgb with the light's
/// strength in alpha), two triangles a cell.
#[derive(Default)]
struct Sheet {
    p: Vec<[f32; 3]>,
    n: Vec<[f32; 3]>,
    c: Vec<[f32; 4]>,
    i: Vec<u32>,
}

impl Sheet {
    fn vertex(&mut self, at: Vec3, normal: Vec3, rgb: [f32; 3], strength: f32) {
        self.p.push(at.to_array());
        self.n.push(normal.to_array());
        let c = look::tint::linear(rgb);
        self.c.push([c[0], c[1], c[2], strength]);
    }

    fn build(self) -> Mesh {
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

/// **The lit ground**: the basin's floor round the patch, one cell a dozen
/// metres, each vertex on the ground there (the land's own height, or the
/// lake's surface) and as bright as the sun reaches it -- `look::lightwell`
/// says how far inside the light it is, **through the rent's own outline**,
/// so the pool is that torn shape slid along the sun and bends over the
/// slope at its edge as the light does. Feathered all round and a little
/// uneven, so it is a pool of light and not a tile. Where nothing is lit the
/// cells are dark and add nothing. The grid covers `patch`, and the feather
/// round it.
fn pool(sun: Vec3, rent: &[[f32; 2]], patch: Patch, under: f32, top: f32, rgb: [f32; 3]) -> Mesh {
    use sim::underfall::layout::land;
    let land = land();
    let cell = 12i32;
    let pad = FEATHER;
    let (x0, z0) = (
        ((patch.x[0] - pad) / cell as f32).floor() as i32 * cell,
        ((patch.z[0] - pad) / cell as f32).floor() as i32 * cell,
    );
    let nx = (((patch.x[1] + pad) - x0 as f32) / cell as f32).ceil() as usize;
    let nz = (((patch.z[1] + pad) - z0 as f32) / cell as f32).ceil() as usize;
    let mut sheet = Sheet::default();
    for r in 0..=nz {
        for c in 0..=nx {
            let (x, z) = (x0 + c as i32 * cell, z0 + r as i32 * cell);
            let s = land.sample(sim::Fx::from_int(x), sim::Fx::from_int(z));
            let ground = s.height.to_f32_for_render();
            let y = s
                .water
                .map_or(ground, |w| w.to_f32_for_render().max(ground));
            let m =
                look::lightwell::margin(sun.to_array(), rent, under, top, [x as f32, y, z as f32]);
            let t = (m / FEATHER).clamp(0.0, 1.0);
            let soft = t * t * (3.0 - 2.0 * t);
            // Light through a ragged hole: a little uneven.
            let k = hash01(3, (c * 97 + r) as u32, 71);
            sheet.vertex(
                Vec3::new(x as f32, y + 0.5, z as f32),
                Vec3::Y,
                rgb,
                PATCH_GAIN * soft * (0.75 + 0.25 * k),
            );
        }
    }
    let w = nx as u32 + 1;
    for r in 0..nz as u32 {
        for c in 0..nx as u32 {
            let a = r * w + c;
            sheet
                .i
                .extend_from_slice(&[a, a + 1, a + w + 1, a, a + w + 1, a + w]);
        }
    }
    sheet.build()
}

/// **The shaft**: the rent's outline carried down along the sun to the
/// floor, drawn as one shell of haze, thickest low down and thinning where
/// it leaves the rent. Open at both ends: it is air, not a pipe. **One
/// shell**, because haze is paid for in every pixel it covers and three
/// shells of it cost a frame and a half of overdraw (3.7 M fragments,
/// measured): its faces are wound inward and culled from behind, so it is
/// one layer deep from wherever it is seen.
fn shaft(
    rent: &[[f32; 2]],
    floor: f32,
    slide: [f32; 2],
    height: f32,
    gain: f32,
    rgb: [f32; 3],
) -> Mesh {
    let mut sheet = Sheet::default();
    let n = rent.len();
    // Which way round the outline goes, so the faces can face in.
    let area: f32 = (0..n)
        .map(|i| {
            let (a, b) = (rent[i], rent[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let turn = if area >= 0.0 { 1.0 } else { -1.0 };
    let levels = 6usize;
    let at = |i: usize, v: f32| {
        let p = rent[i % n];
        // At the roof (v = 1) the rent itself; at the floor, slid back.
        Vec3::new(
            p[0] - slide[0] * (1.0 - v),
            floor + height * v,
            p[1] - slide[1] * (1.0 - v),
        )
    };
    let gain = SHAFT_GAIN * gain;
    let strength = |v: f32| gain * (1.0 - v).powf(1.2) * (0.35 + 0.65 * (1.0 - v));
    for i in 0..n {
        let (a, b) = (rent[i], rent[(i + 1) % n]);
        // Inward, in the ground's plane, for a counter-clockwise outline.
        let inward = Vec3::new(-(b[1] - a[1]) * turn, 0.0, (b[0] - a[0]) * turn);
        for l in 0..levels {
            let (v0, v1) = (l as f32 / levels as f32, (l + 1) as f32 / levels as f32);
            let q = [at(i, v0), at(i + 1, v0), at(i + 1, v1), at(i, v1)];
            let base = sheet.p.len() as u32;
            for (k, p) in q.iter().enumerate() {
                let v = if k < 2 { v0 } else { v1 };
                sheet.vertex(*p, Vec3::Y, rgb, strength(v));
            }
            let facing = (q[1] - q[0]).cross(q[3] - q[0]).dot(inward);
            if facing >= 0.0 {
                sheet
                    .i
                    .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            } else {
                sheet
                    .i
                    .extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
            }
        }
    }
    sheet.build()
}

/// Where the clouds are, in map metres, and how big: 25 to 45 degrees up
/// from the Lip's spawn, so the rent shows them above the far rim. Hundreds
/// of metres across -- that is what says how far off the sky is.
const CLOUDS: [(Vec3, Vec3); 6] = [
    (
        Vec3::new(-120.0, 520.0, 760.0),
        Vec3::new(300.0, 90.0, 170.0),
    ),
    (
        Vec3::new(140.0, 640.0, 1000.0),
        Vec3::new(380.0, 100.0, 200.0),
    ),
    (Vec3::new(60.0, 430.0, 640.0), Vec3::new(200.0, 60.0, 120.0)),
    (
        Vec3::new(-260.0, 760.0, 1250.0),
        Vec3::new(440.0, 110.0, 220.0),
    ),
    (
        Vec3::new(-40.0, 900.0, 900.0),
        Vec3::new(340.0, 90.0, 180.0),
    ),
    (
        Vec3::new(260.0, 560.0, 1500.0),
        Vec3::new(420.0, 100.0, 220.0),
    ),
];

/// What lights the water and the air: for each of the roof's two holes, the
/// light that comes down it, from the simulation's layout. `centre` is where
/// the box these hang from has its middle, so the meshes can be in its own
/// coordinates.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    parent: Entity,
    centre: Vec3,
    palette: &Palette,
) {
    use sim::underfall::layout::{SHELF_TOP, SHELF_UNDER};
    let (under, top) = (SHELF_UNDER as f32, SHELF_TOP as f32);
    // The pool is seen from above only; the shaft from outside and inside,
    // by its faces' own winding (inward), so it is one layer of haze deep
    // from wherever it is seen, not two.
    let material = |materials: &mut Materials,
                    cull: Option<bevy::render::render_resource::Face>| {
        materials.standard.add(StandardMaterial {
            base_color: Color::WHITE,
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: cull,
            double_sided: cull.is_none(),
            ..default()
        })
    };
    let pool_light = material(materials, None);
    let shaft_light = material(materials, Some(bevy::render::render_resource::Face::Back));
    // Everything is built in world coordinates and moved into the box's own.
    let local = Transform::from_translation(-centre);
    for hole in look::lightwell::holes() {
        let sun = Vec3::from(hole.to_sun).normalize();
        let Some(patch) = look::lightwell::patch(
            sun.to_array(),
            look::lightwell::bounds(&hole.outline),
            under,
            top,
            hole.floor,
        ) else {
            continue;
        };
        let k = (under - hole.floor) / sun.y;
        let slide = [sun.x * k, sun.z * k];
        let ground = meshes.add(pool(
            sun,
            &hole.outline,
            patch,
            under,
            top,
            palette.lit_water(),
        ));
        let air = meshes.add(shaft(
            &hole.outline,
            hole.floor + 0.6,
            slide,
            under - hole.floor,
            hole.shaft,
            palette.shaft(),
        ));
        for (mesh, light) in [(ground, pool_light.clone()), (air, shaft_light.clone())] {
            commands.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(light),
                local,
                bevy::pbr::NotShadowCaster,
                ChildOf(parent),
            ));
        }
        // **The spot light down the hole**, for what moves (the pool and the
        // shaft are drawn, and light nothing): from the hole's middle at the
        // roof's underside, along the way the day goes, its cone just wide
        // enough for the hole's own far edge at the floor. No shadows: the
        // fighter in the pool is lit by it, and the roof is not drawn into
        // a map to catch what is not in the beam.
        let (bx, bz) = look::lightwell::bounds(&hole.outline);
        let middle = Vec3::new((bx[0] + bx[1]) * 0.5, under - 1.0, (bz[0] + bz[1]) * 0.5);
        let radius = ((bx[1] - bx[0]).max(bz[1] - bz[0])) * 0.5;
        let reach = (under - hole.floor) / sun.y;
        let outer = ((radius * 1.1) / reach).atan().clamp(0.2, 1.2);
        // The light on the axis: an illuminance at the floor's distance, as
        // lumens (candela is lumens over four pi, and falls off with the
        // square of the distance).
        let lumens = look::cave::DAYLIGHT_LUX * reach * reach * 4.0 * std::f32::consts::PI;
        let c = look::cave::DAYLIGHT;
        commands.spawn((
            SpotLight {
                color: Color::srgb(c[0], c[1], c[2]),
                intensity: lumens,
                range: reach * 2.2,
                radius: 0.0,
                shadows_enabled: false,
                inner_angle: outer * 0.55,
                outer_angle: outer,
                ..default()
            },
            Transform::from_translation(middle - centre).looking_to(-sun, Vec3::X),
            ChildOf(parent),
        ));
    }
    // **Sky to look up at**: a few clouds high over the far side of the lid,
    // where the holes show sky. Lit, and not shadow casters.
    let horizon = look::skies::of(sim::arena::ArenaId::UNDERFALL)
        .resolved()
        .horizon;
    let white = palette.cloud(horizon);
    let cloud = materials.standard.add(StandardMaterial {
        base_color: Color::srgb(white[0], white[1], white[2]),
        emissive: LinearRgba::rgb(white[0] * 0.6, white[1] * 0.6, white[2] * 0.6),
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        ..default()
    });
    let cloud_mesh = meshes.add(crate::fx::cloud());
    for (at, size) in CLOUDS {
        commands.spawn((
            Mesh3d(cloud_mesh.clone()),
            MeshMaterial3d(cloud.clone()),
            Transform {
                translation: at - centre,
                scale: size,
                ..default()
            },
            bevy::pbr::NotShadowCaster,
            ChildOf(parent),
        ));
    }
}
