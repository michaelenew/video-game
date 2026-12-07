//! **The light through the rent in the Underfall's lid**, drawn: a patch of
//! lit water and ground where the sun reaches the basin, and a faint shaft of
//! lit haze above it. The Bevy half of `look::lightwell`, which says where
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

    /// A grid of `cols` by `rows` cells between four corners.
    #[allow(clippy::too_many_arguments)]
    fn grid(
        &mut self,
        corners: [Vec3; 4],
        normal: Vec3,
        (cols, rows): (usize, usize),
        rgb: [f32; 3],
        strength: &dyn Fn(f32, f32) -> f32,
    ) {
        let base = self.p.len() as u32;
        for r in 0..=rows {
            for c in 0..=cols {
                let (u, v) = (c as f32 / cols as f32, r as f32 / rows as f32);
                let low = corners[0].lerp(corners[1], u);
                let high = corners[3].lerp(corners[2], u);
                self.vertex(low.lerp(high, v), normal, rgb, strength(u, v));
            }
        }
        let w = cols as u32 + 1;
        for r in 0..rows as u32 {
            for c in 0..cols as u32 {
                let a = base + r * w + c;
                self.i
                    .extend_from_slice(&[a, a + 1, a + w + 1, a, a + w + 1, a + w]);
            }
        }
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
/// says how far inside the light it is, so the pool bends over the slope at
/// its edge as the light does. Feathered all round and a little uneven, so
/// it is a pool of light and not a tile. Where nothing is lit the cells are
/// dark and add nothing.
fn pool(sun: Vec3, rent: ([f32; 2], [f32; 2]), under: f32, top: f32, rgb: [f32; 3]) -> Mesh {
    use sim::underfall::layout::land;
    let land = land();
    let (x0, z0, cell) = (-276i32, -12i32, 12i32);
    let (nx, nz) = (28usize, 32usize);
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

/// **The shaft**: the lit ground's footprint carried up along the sun to the
/// roof's underside, drawn as one shell of haze, faded at its corners,
/// thickest low down and thinning where it leaves the rent. Open at both
/// ends: it is air, not a pipe. **One shell**, because haze is paid for in
/// every pixel it covers and three shells of it cost a frame and a half of
/// overdraw (3.7 M fragments, measured), and its faces are culled so it is one layer deep.
fn shaft(patch: Patch, floor: f32, slide: [f32; 2], height: f32, rgb: [f32; 3]) -> Mesh {
    let mut sheet = Sheet::default();
    let mid = |a: [f32; 2]| (a[0] + a[1]) * 0.5;
    let (cx, cz) = (mid(patch.x), mid(patch.z));
    let (hx, hz) = (
        (patch.x[1] - patch.x[0]) * 0.5,
        (patch.z[1] - patch.z[0]) * 0.5,
    );
    let low = |sx: f32, sz: f32| Vec3::new(cx + sx * hx, floor, cz + sz * hz);
    let high = |sx: f32, sz: f32| {
        Vec3::new(
            cx + slide[0] + sx * hx,
            floor + height,
            cz + slide[1] + sz * hz,
        )
    };
    let gain = SHAFT_GAIN;
    // Four faces: for each, its low edge and its high edge.
    let faces = [
        ((-1.0, -1.0), (1.0, -1.0)),
        ((1.0, -1.0), (1.0, 1.0)),
        ((1.0, 1.0), (-1.0, 1.0)),
        ((-1.0, 1.0), (-1.0, -1.0)),
    ];
    for (a, b) in faces {
        let corners = [low(a.0, a.1), low(b.0, b.1), high(b.0, b.1), high(a.0, a.1)];
        sheet.grid(corners, Vec3::Y, (4, 6), rgb, &|u, v| {
            // Soft at the corners, thickest near the floor, gone at the
            // roof.
            let side = (u.min(1.0 - u) * 4.0).clamp(0.0, 1.0);
            gain * side * (1.0 - v).powf(1.2) * (0.35 + 0.65 * (1.0 - v))
        });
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

/// What lights the water and the air: the sun's direction, and the rent and
/// lid it comes through, from the simulation's layout. `centre` is where the
/// box these hang from has its middle, so the meshes can be in its own
/// coordinates.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    parent: Entity,
    centre: Vec3,
    palette: &Palette,
) {
    use sim::underfall::layout::{RENT, SHELF_TOP, SHELF_UNDER};
    let sun = crate::arenas::sun(sim::arena::ArenaId::UNDERFALL);
    let rent = (
        [RENT.0[0] as f32, RENT.0[1] as f32],
        [RENT.1[0] as f32, RENT.1[1] as f32],
    );
    let floor = look::lightwell::FLOOR;
    let Some(patch) = look::lightwell::patch(
        sun.to_array(),
        rent,
        SHELF_UNDER as f32,
        SHELF_TOP as f32,
        floor,
    ) else {
        return;
    };
    let k = (SHELF_UNDER as f32 - floor) / sun.y;
    let slide = [sun.x * k, sun.z * k];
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
    let ground = meshes.add(pool(
        sun,
        rent,
        SHELF_UNDER as f32,
        SHELF_TOP as f32,
        palette.lit_water(),
    ));
    let air = meshes.add(shaft(
        patch,
        floor + 0.6,
        slide,
        SHELF_UNDER as f32 - floor,
        palette.shaft(),
    ));
    // **Sky to look up at**: a few clouds high over the far side of the lid,
    // where the rent shows sky 25 to 45 degrees up from the Lip. Lit, and
    // not shadow casters.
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
    for (mesh, light) in [(ground, pool_light), (air, shaft_light)] {
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(light),
            local,
            bevy::pbr::NotShadowCaster,
            ChildOf(parent),
        ));
    }
}
