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

use bevy::asset::weak_handle;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey, NotShadowCaster};
use bevy::prelude::*;
use bevy::render::mesh::{
    Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues,
};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderRef, SpecializedMeshPipelineError,
};
use look::Palette;
use look::lightwell::{
    BEAM_EDGE, BEAM_GAP, BEAM_NEAR, BEAM_POINTS, BEAM_ROUND, BEAM_SOFT, BEAM_TOP, BEAM_WAVES,
    FALL_DAYLIGHT, FEATHER, FEATHER_NEW, GLINT_COUNT, GLINT_FADE, GLINT_GAIN, GLINT_LENGTH,
    GLINT_PX, GLINT_RATE, GLINT_SIZE, GLINT_SPREAD, GLINT_THIN, PATCH_GAIN_FALL, PATCH_GAIN_NEW,
    Patch, SHAFT_GAIN, SPOT_FALL, SPOT_INNER_NEW, SPOT_NEW,
};

use crate::paint::Materials;
use crate::shapes::hash01;

const SHADER: Handle<Shader> = weak_handle!("7c2e91a4-5b3d-4f68-a0c7-3e8d1b6f9a25");

/// **Light in air**, as a material: the shaft's beams and the lake's glints
/// (`light.wgsl`). Added to the picture, both sides, never lit, never fogged
/// (it is light, and a thing 450 m off is the same light): what it varies by is in the
/// vertices (rgb and strength, `uv`, `uv_b`) and the simulation's frame, which is
/// the mesh's tag ([`clock`]).
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Light {
    /// `x`: 0 a beam, 1 a glint. `y`: how hard a beam fades as its face
    /// turns edge-on to the eye (an exponent). `z`: the share of a beam's
    /// brightness left between its waves.
    #[uniform(0)]
    pub look: Vec4,
    /// How many of each of a beam's three waves fit round its outline.
    #[uniform(1)]
    pub waves: Vec4,
    /// A beam: `x`: metres it fades over in front of anything solid; `y`:
    /// metres from the eye it fades in over.
    #[uniform(2)]
    pub soft: Vec4,
}

impl Light {
    const BEAM: f32 = 0.0;
    const GLINT: f32 = 1.0;
    pub(crate) const CLIMB: f32 = 2.0;

    /// The climb's lights (`climblight`): one look, each vertex saying what
    /// it is.
    pub(crate) fn climb() -> Self {
        Light {
            look: Vec4::new(Self::CLIMB, 0.0, 0.0, 1.0),
            waves: Vec4::ZERO,
            soft: Vec4::ZERO,
        }
    }
}

impl Material for Light {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(SHADER)
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    /// Faces wound toward the eye are drawn and the others are not: the
    /// shaft is wound inward, so it is one layer deep from wherever it is
    /// seen. Never in the depth prepass the outline reads: light has no outline.
    fn specialize(
        _pipeline: &MaterialPipeline<Self>,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = Some(bevy::render::render_resource::Face::Back);
        Ok(())
    }
}

pub struct LightPlugin;

impl Plugin for LightPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            SHADER.id(),
            Shader::from_wgsl(include_str!("light.wgsl"), "game/src/light.wgsl"),
        );
        app.add_plugins(MaterialPlugin::<Light> {
            prepass_enabled: false,
            shadows_enabled: false,
            ..default()
        })
        .add_systems(
            Update,
            (
                clock,
                day_down,
                pooled_haze,
                crate::forms::summit::show_the_top,
            ),
        );
    }
}

/// The shafts and glints painted down the holes, seen from the pit only.
#[derive(Component)]
pub struct DayDown;

/// The light the holes throw on the floor and the lake: it lies there
/// whichever storey it is looked at from.
#[derive(Component)]
pub struct Pooled;

/// From over a hole the day's haze is not laid on the light on the lake.
fn pooled_haze(
    storey: Res<crate::storey::Storey>,
    pools: Query<&MeshMaterial3d<StandardMaterial>, With<Pooled>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let fogged = !storey.bowl();
    for m in &pools {
        if materials.get(&m.0).is_some_and(|m| m.fog_enabled != fogged)
            && let Some(m) = materials.get_mut(&m.0)
        {
            m.fog_enabled = fogged;
        }
    }
}

/// Hide it while the eye is over the bowl.
fn day_down(storey: Res<crate::storey::Storey>, mut lit: Query<&mut Visibility, With<DayDown>>) {
    let want = if storey.bowl() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut shown in &mut lit {
        shown.set_if_neq(want);
    }
}

/// A mesh whose shimmer runs on the simulation's frame.
#[derive(Component)]
pub struct Shimmer;

/// **A mesh's tag, sent to the card.** Bevy 0.16 does not ask after a
/// changed `MeshTag` when it gathers what to upload
/// (`extract_meshes_for_gpu_building`), so a tag written alone stays on the
/// machine and nothing moves by it: the entity is marked by a component it
/// does ask after. No allocation: a flag set on a component that is there.
pub fn send(tag: &mut Mut<MeshTag>, mark: &mut Mut<NotShadowCaster>, want: u32) {
    if tag.0 != want {
        tag.0 = want;
        mark.set_changed();
    }
}

/// **The shimmer's clock**: the simulation's frame, written to the mesh's tag
/// when it changes. A paused world holds still, and a rollback that rewinds the
/// frame rewinds the glints with it (`light.wgsl` reads the tag).
pub fn clock(
    sim: Res<crate::Sim>,
    mut tags: Query<(&mut MeshTag, &mut NotShadowCaster), With<Shimmer>>,
) {
    let frame = sim.cur.frame;
    for (mut tag, mut mark) in &mut tags {
        send(&mut tag, &mut mark, frame);
    }
}

/// A mesh being laid out: positions, vertex colours (rgb with the light's
/// strength in alpha), two triangles a cell.
#[derive(Default)]
pub(crate) struct Sheet {
    pub(crate) p: Vec<[f32; 3]>,
    n: Vec<[f32; 3]>,
    c: Vec<[f32; 4]>,
    /// Only for what `light.wgsl` draws: a beam's (metres along its outline,
    /// share of the way up), a glint's (across, along) and its own (phase, rate).
    uv: Vec<[f32; 2]>,
    uv_b: Vec<[f32; 2]>,
    pub(crate) i: Vec<u32>,
}

impl Sheet {
    pub(crate) fn vertex(&mut self, at: Vec3, normal: Vec3, rgb: [f32; 3], strength: f32) {
        self.p.push(at.to_array());
        self.n.push(normal.to_array());
        let c = look::tint::linear(rgb);
        self.c.push([c[0], c[1], c[2], strength]);
    }

    /// A vertex that `light.wgsl` draws.
    pub(crate) fn lit(
        &mut self,
        at: Vec3,
        normal: Vec3,
        rgb: [f32; 3],
        strength: f32,
        uv: [f32; 2],
        b: [f32; 2],
    ) {
        self.vertex(at, normal, rgb, strength);
        self.uv.push(uv);
        self.uv_b.push(b);
    }

    pub(crate) fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.c)
        .with_inserted_indices(Indices::U32(self.i));
        if !self.uv.is_empty() {
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_UV_0,
                VertexAttributeValues::Float32x2(self.uv),
            );
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_UV_1,
                VertexAttributeValues::Float32x2(self.uv_b),
            );
        }
        mesh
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
fn pool(
    sun: Vec3,
    rent: &[[f32; 2]],
    patch: Patch,
    under: f32,
    top: f32,
    (rgb, gain, feather): ([f32; 3], f32, f32),
) -> Mesh {
    use sim::underfall::layout::land;
    let land = land();
    let cell = 12i32;
    let pad = feather;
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
            let t = (m / feather).clamp(0.0, 1.0);
            let soft = t * t * (3.0 - 2.0 * t);
            // Light through a ragged hole: a little uneven.
            let k = hash01(3, (c * 97 + r) as u32, 71);
            sheet.vertex(
                Vec3::new(x as f32, y + 0.5, z as f32),
                Vec3::Y,
                rgb,
                gain * soft * (0.75 + 0.25 * k),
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

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// **The shaft**: the rent's outline, its teeth taken off
/// (`look::lightwell::rounded`), carried down along the sun to the floor, drawn
/// as one shell of light, brightest where the day comes in and gone by the
/// floor. **It is air, not a panel**: the shell is round, each point of it
/// carries the surface's own inward normal, and `light.wgsl` fades the light
/// by how squarely the shell faces the eye, so that seen edge-on it is nothing
/// and there is no side to it; fades it where it runs into rock; and breaks it
/// into beams along the outline, drifting on the simulation's frame. **One
/// layer**, because haze is paid for in every pixel it covers and three shells
/// of it cost a frame and a half of overdraw (3.7 M fragments, measured): its
/// faces are wound inward and culled from behind, so it is one layer deep from
/// wherever it is seen.
///
/// Returns the mesh and how many beams of each wave fit round its outline
/// (whole numbers, so the beams meet where the outline closes).
fn shaft(
    rent: &[[f32; 2]],
    floor: f32,
    slide: [f32; 2],
    height: f32,
    gain: f32,
    high: f32,
    rgb: [f32; 3],
) -> (Mesh, Vec4) {
    let rent = look::lightwell::rounded(rent, BEAM_POINTS, BEAM_ROUND);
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
    let levels = 16usize;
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
    // Brightest where the day comes in (`Hole::high`), or thickest low down
    // (as it always was), **nothing at the floor**, a soft foot, and soft too
    // just under the lid.
    let strength = |v: f32| {
        let foot = 1.0 + high * (smooth(v / 0.35) - 1.0);
        gain * foot
            * smooth((1.0 - v) / BEAM_TOP)
            * ((1.0 - high) * (1.0 - v).powf(1.2) * (0.35 + 0.65 * (1.0 - v)) + high * v.powf(1.2))
    };
    // Square to the surface, which leans along the sun: the way round it
    // crossed with the way down it, turned inward.
    let axis = Vec3::new(slide[0], height, slide[1]);
    let normal = |i: usize| {
        let (a, b) = (rent[(i + n - 1) % n], rent[(i + 1) % n]);
        let round = Vec3::new(b[0] - a[0], 0.0, b[1] - a[1]);
        let inward = Vec3::new(-round.z * turn, 0.0, round.x * turn);
        let out = round.cross(axis).normalize_or(Vec3::X);
        if out.dot(inward) < 0.0 { -out } else { out }
    };
    let mut along = vec![0.0f32; n + 1];
    for i in 0..n {
        let (a, b) = (rent[i], rent[(i + 1) % n]);
        along[i + 1] = along[i] + (b[0] - a[0]).hypot(b[1] - a[1]);
    }
    let round = along[n].max(1.0);
    for (i, &run) in along.iter().enumerate() {
        for l in 0..=levels {
            let v = l as f32 / levels as f32;
            sheet.lit(
                at(i, v),
                normal(i % n),
                rgb,
                strength(v),
                [run / round, v],
                [0.0, 0.0],
            );
        }
    }
    let row = levels as u32 + 1;
    for i in 0..n {
        for l in 0..levels as u32 {
            let q = |di: u32, dl: u32| (i as u32 + di) * row + l + dl;
            let (a, b, c, d) = (q(0, 0), q(1, 0), q(1, 1), q(0, 1));
            let p = |k: u32| Vec3::from(sheet.p[k as usize]);
            let facing = (p(b) - p(a)).cross(p(d) - p(a)).dot(normal(i));
            if facing >= 0.0 {
                sheet.i.extend_from_slice(&[a, b, c, a, c, d]);
            } else {
                sheet.i.extend_from_slice(&[a, c, b, a, d, c]);
            }
        }
    }
    let waves = BEAM_WAVES.map(|w| (round / w).round().max(1.0));
    (sheet.build(), Vec4::new(waves[0], waves[1], waves[2], 0.0))
}

/// **The glint on the lake**, from the great fall's foot toward the Lip: flecks of the
/// fall's own daylight on the water, the way a low sun's path lies on a lake -- short,
/// scattered, each one a small soft dash that flashes and goes out on its own beat, thicker
/// and lengthening as they come toward the eye, so the eye runs along them to the fall
/// (`docs/world/fallgoal`). Nothing continuous: **no ray** reaches from one end to the other.
/// Added light on the water's surface; built once, in the box's own coordinates (`centre` is
/// its middle), and flashed by the simulation's frame (`Shimmer`, `light.wgsl`).
fn glint(centre: Vec3, gain: f32, length: f32) -> Mesh {
    use sim::underfall::layout::land;
    let land = land();
    let fall = sim::underfall::rent::FALLS[0];
    let x_mid = (fall.x[0] + fall.x[1]) as f32 * 0.5;
    let z0 = fall.tip as f32 - 6.0;
    let mut sheet = Sheet::default();
    // The water's surface, or nothing where there is none: a glint is on water.
    let water = |x: f32, z: f32| {
        land.sample(sim::Fx::from_int(x as i32), sim::Fx::from_int(z as i32))
            .water
            .map(|w| w.to_f32_for_render() + 0.3)
    };
    let mut made = 0u32;
    for k in 0..GLINT_COUNT * 3 {
        if made >= GLINT_COUNT {
            break;
        }
        let h = |salt: u32| hash01(13, k, salt);
        // How far along the path, thinning with distance from the fall.
        let t = h(1).powf(1.25);
        let side = h(2) * 2.0 - 1.0;
        // The path is a fan of loose lanes, not a cone filled in: flecks gather
        // toward a handful of lines and are rarer between them.
        let lane = ((side * 3.0).round() / 3.0 + side) * 0.5;
        let cx = x_mid + lane * (8.0 + GLINT_SPREAD * t) + (h(3) - 0.5) * (4.0 + 18.0 * t);
        let z = z0 - length * t;
        let Some(y) = water(cx, z) else { continue };
        made += 1;
        // Nothing hot at the foot, where all the lanes meet.
        let open = (t / 0.12).clamp(0.0, 1.0);
        let open = open * open * (3.0 - 2.0 * open);
        let strength = gain * (1.0 - t).powf(GLINT_FADE) * open * (0.4 + 0.6 * h(4));
        // Its length in the world, longer far off; the screen shapes it
        // (`light.wgsl`), all four corners being this one point.
        let long = GLINT_SIZE[0] + GLINT_SIZE[1] * t;
        let phase = h(7);
        let base = sheet.p.len() as u32;
        for (u, v) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            sheet.lit(
                Vec3::new(cx, y, z) - centre,
                Vec3::Y,
                FALL_DAYLIGHT,
                strength,
                [u, v],
                [phase, long],
            );
        }
        // Wound to face the eye: counter-clockwise on the screen.
        sheet
            .i
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    sheet.build()
}

/// **The light each hole lays on the floor and the lake**, in map
/// coordinates: spawned with the holes, so that it lies there whichever
/// storey it is looked at from.
pub fn pools(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    origin: Vec3,
    scenery: impl Bundle + Clone,
) {
    use sim::underfall::layout::{SHELF_TOP, SHELF_UNDER};
    let palette = look::palette::of(sim::arena::ArenaId::UNDERFALL);
    let (under, top) = (SHELF_UNDER as f32, SHELF_TOP as f32);
    let light = materials.standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    for (i, hole) in look::lightwell::holes().into_iter().enumerate() {
        let fall = i == 1;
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
        let (rgb, gain, feather) = if fall {
            (FALL_DAYLIGHT, PATCH_GAIN_FALL, FEATHER)
        } else {
            (
                look::lightwell::new_pool(palette.lit_water()),
                PATCH_GAIN_NEW,
                FEATHER_NEW,
            )
        };
        let mesh = pool(sun, &hole.outline, patch, under, top, (rgb, gain, feather));
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(light.clone()),
            Transform::from_translation(-origin),
            NotShadowCaster,
            Pooled,
            scenery.clone(),
        ));
    }
}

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
    // **The light in the air is the day as the pit sees it** ([`DayDown`]):
    // from over a hole it is not there. What it lays on the floor is
    // [`pools`].
    let parent = commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            ChildOf(parent),
            DayDown,
        ))
        .id();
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
    // Everything is built in world coordinates and moved into the box's own.
    let local = Transform::from_translation(-centre);
    // Index 1 is the great fall's hole (`look::lightwell::holes`): its pool
    // and shaft are the daylight's own warm colour and brighter, the new
    // hole's are as they were.
    for (i, hole) in look::lightwell::holes().into_iter().enumerate() {
        let fall = i == 1;
        let sun = Vec3::from(hole.to_sun).normalize();
        if look::lightwell::patch(
            sun.to_array(),
            look::lightwell::bounds(&hole.outline),
            under,
            top,
            hole.floor,
        )
        .is_none()
        {
            continue;
        }
        let k = (under - hole.floor) / sun.y;
        let slide = [sun.x * k, sun.z * k];
        let shaft_rgb = if fall { FALL_DAYLIGHT } else { palette.shaft() };
        let (air, waves) = shaft(
            &hole.outline,
            hole.floor + 0.6,
            slide,
            under - hole.floor,
            hole.shaft,
            hole.high,
            shaft_rgb,
        );
        let beams = materials.lights.add(Light {
            look: Vec4::new(Light::BEAM, BEAM_EDGE, BEAM_GAP, 1.0),
            waves,
            soft: Vec4::new(BEAM_SOFT, BEAM_NEAR, 0.0, 0.0),
        });
        commands.spawn((
            Mesh3d(meshes.add(air)),
            MeshMaterial3d(beams),
            local,
            MeshTag(0),
            Shimmer,
            NotShadowCaster,
            ChildOf(parent),
        ));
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
        let share = if fall { SPOT_FALL } else { SPOT_NEW };
        let lumens = look::cave::DAYLIGHT_LUX * share * reach * reach * 4.0 * std::f32::consts::PI;
        let c = look::cave::DAYLIGHT;
        commands.spawn((
            SpotLight {
                color: Color::srgb(c[0], c[1], c[2]),
                intensity: lumens,
                range: reach * 2.2,
                radius: 0.0,
                shadows_enabled: false,
                inner_angle: outer * if fall { 0.55 } else { SPOT_INNER_NEW },
                outer_angle: outer,
                ..default()
            },
            Transform::from_translation(middle - centre).looking_to(-sun, Vec3::X),
            ChildOf(parent),
        ));
    }
    // **The glint on the lake** leading from the fall's foot toward the Lip.
    {
        commands.spawn((
            Mesh3d(meshes.add(glint(centre, GLINT_GAIN, GLINT_LENGTH))),
            MeshMaterial3d(materials.lights.add(Light {
                look: Vec4::new(Light::GLINT, 0.0, 0.0, 1.0),
                waves: Vec4::new(GLINT_RATE[0], GLINT_RATE[1], GLINT_THIN, GLINT_PX),
                soft: Vec4::ZERO,
            })),
            Transform::default(),
            MeshTag(0),
            Shimmer,
            NotShadowCaster,
            ChildOf(parent),
        ));
    }
    // **Sky to look up at**: soft cloud high over each hole, where the day
    // is seen (`scale::clouds`). Light, not lit things: a lit cloud under a
    // roof with the sun off is a black speck on the sky.
    let horizon = look::skies::of(sim::arena::ArenaId::UNDERFALL)
        .resolved()
        .horizon;
    crate::scale::clouds(
        commands, meshes, materials, parent, centre, palette, horizon,
    );
}
