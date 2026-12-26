//! **The one material everything standing still is drawn in.**
//!
//! Every box, floor, tree and slab carries its colour in its vertices, so what
//! a material has to do is light that colour: the sun through its shadow, the
//! fill, the ambient, the fog. The standard material does that and a great
//! deal more -- metal, reflectance, emission, clearcoat, transmission, a
//! texture lookup for each -- and reads all of it for every pixel on screen
//! whether or not the surface set any of it, which none of these do. Under
//! the software renderer, where a shader's cost can be read exactly, the main
//! pass was 110 ms a frame of that, the biggest pass by three times
//! (`docs/design/architecture.md`, "The valley's frame").
//!
//! So this is the standard material's lighting with everything unset taken
//! out: `paint.wgsl`, a few dozen lines. It keeps Bevy's own diffuse and
//! ambient terms, its shadow lookup, and its fog and tonemapping *by the same
//! function*, so a surface comes out the colour it did -- `look::palette::lit`
//! is a response curve measured off the screen, and this has to be the screen
//! it was measured off. It drops the specular lobe, a sheen on matte stone.
//!
//! Nothing here decides what a colour is. `look` does, and `shapes` and
//! `forms` put the answer in the vertices; this is the Bevy half, beside
//! `shapes.rs` and `sky.rs`.

use bevy::asset::weak_handle;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::mesh::MeshVertexBufferLayoutRef;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderRef, SpecializedMeshPipelineError,
};

const SHADER: Handle<Shader> = weak_handle!("7c1e5a2b-9d44-4f3e-8b6a-2e0f5c7d9a13");
/// The depth a windowed paint leaves in the prepass, with its window cut
/// ([`Paint::window`]).
const PREPASS: Handle<Shader> = weak_handle!("3e8d1f6a-2c57-4b09-a7e4-9f1b6c3d5e82");
/// The window itself, which both of the paint's passes import.
const CUT: Handle<Shader> = weak_handle!("b5c2e7d9-4a13-4f68-8d2e-6a9c1f4b7e30");
/// The vertex stage of ground cover (`cover.wgsl`): sway by the simulation's
/// frame and growing in and out of the ground by distance. Both of the paint's
/// passes use it, so the depth the prepass leaves is the depth the colour draws.
const COVER: Handle<Shader> = weak_handle!("d4a7f1c3-8e25-4b60-9c1d-5a3e7b2f6d98");
/// The brush strokes, baked (`look::strokes`, drawn by `build.rs`): a sheet
/// per rigidity and angle, as a texture array every paint reads.
const STROKES: Handle<Image> = weak_handle!("a1f3c9e2-5b7d-4c80-9e41-3d6f8a2b7c15");

/// **The crystals' light on the world** (`look::crystal`, `crate::crystal`):
/// the field baked from the Underfall's roof, a texture every paint reads
/// where [`Paint::glow`] says there is one.
pub const GLOW: Handle<Image> = weak_handle!("5b9e2d74-1c6a-4e83-a0f7-8d3c6e1b4a29");

/// **Ground cover's vertex stage** (`crate::cover`): which band of it a paint
/// draws. Blades are drawn from both sides and lit as the ground they stand
/// on (`PAINT_BLADES`), and each band fades by its own stretch of distance.
#[derive(Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Sway {
    /// Not cover: the standard vertex stage.
    #[default]
    None,
    /// Real blades, shrinking into the ground from 20 to 32 m.
    Near,
    /// Cards, growing in from 13 m and shrinking out from 92 to 118 m (not
    /// drawn: `cover::MID_BAND`).
    Mid,
    /// **The growth table's plants, a form each** (`crate::growth`): the near
    /// form of a tree sinks into the ground between 90 and 110 m, its far form
    /// rises out of it; the low growth's forms do the same between 28 and 36 m.
    /// Solid forms, lit as any other (no `PAINT_BLADES`, one-sided).
    TreeNear,
    TreeFar,
    LowNear,
    LowFar,
}

impl Sway {
    /// Is this the growth's, rather than the cover's?
    pub fn is_growth(self) -> bool {
        matches!(
            self,
            Sway::TreeNear | Sway::TreeFar | Sway::LowNear | Sway::LowFar
        )
    }
}

pub use press::{PRESSED, Press};

/// Its own module for the allowance: what `ShaderType` derives defines a
/// check it never calls.
mod press {
    #![allow(dead_code)]
    use bevy::prelude::*;
    use bevy::render::render_resource::ShaderType;

    /// The most places the grass is pressed at once.
    pub const PRESSED: usize = 32;

    /// Places the grass is pressed: `x`, `z` (the place's metres), radius and
    /// strength each, the box round them all, and how many there are.
    #[derive(ShaderType, Reflect, Debug, Clone, Copy, PartialEq)]
    pub struct Press {
        pub bounds: Vec4,
        pub count: UVec4,
        pub at: [Vec4; PRESSED],
    }

    impl Press {
        pub const NONE: Press = Press {
            bounds: Vec4::ZERO,
            count: UVec4::ZERO,
            at: [Vec4::ZERO; PRESSED],
        };
    }
}

/// A flat-lit material: its colour times the vertex colour, lit by the
/// scene's lights and nothing else.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[bind_group_data(PaintKey)]
pub struct Paint {
    /// Multiplied with the vertex colour; white where the vertices carry it
    /// all.
    #[uniform(0)]
    pub color: Vec4,
    /// **A hole along the line from the eye to the fighter**: where the
    /// fighter is (`xyz`, world) and how wide the hole is there (`w`,
    /// metres; zero, none). What lets a grown tree stand between the camera
    /// and the fighter without hiding them (`crate::grove`): the camera does
    /// not dodge a tree's wood, so the wood gets out of the way instead.
    /// Only a [`Paint::window`] paint cuts it all the way through.
    #[uniform(0)]
    pub cut: Vec4,
    /// Where the still world's shadow map is (`crate::still`), and
    /// whether there is one; the same for every paint, kept up by
    /// `still::tell`.
    #[uniform(0)]
    pub shade: crate::still::Shade,
    /// **The crystals' glow**: the map point the picture's origin is
    /// (`xy`) and whether the place has any (`w`, 0 or 1), kept up by
    /// `crystal::tell`; a place with none reads nothing, and is drawn as it
    /// was.
    #[uniform(0)]
    pub glow: Vec4,
    /// The baked brush strokes ([`STROKES`]); the same for every paint.
    #[texture(1, dimension = "2d_array")]
    #[sampler(2)]
    pub strokes: Handle<Image>,
    /// The strokes drawn as splats this frame (`crate::splats::TARGET`),
    /// read at the pixel; the same handle for every paint.
    #[texture(3)]
    pub splats: Handle<Image>,
    #[texture(4)]
    pub splats_odd: Handle<Image>,
    /// The still world's two shadow maps (`still::MAP_A`, `still::MAP_B`): one read while
    /// the other is drawn.
    #[texture(5)]
    pub map_a: Handle<Image>,
    #[texture(6)]
    pub map_b: Handle<Image>,
    /// The crystal field ([`GLOW`]); the same for every paint.
    #[texture(7)]
    #[sampler(8)]
    pub glow_map: Handle<Image>,
    /// **Where the grass is pressed down** (`crate::thread`), read by the
    /// ground cover's vertex stage alone (`cover.wgsl`).
    #[uniform(0)]
    pub press: Press,
    /// Which [`Paint::shade`] this was last told (`still::Maps`).
    pub stamp: u32,
    /// Drawn from both sides: the land's tiles, whose skirts face out
    /// either way round.
    pub two_sided: bool,
    /// **Its window cut in the depth too** ([`Paint::window`]): drawn
    /// alpha-masked, so the depth prepass runs `paint_prepass.wgsl` and
    /// cuts the same hole the colour does.
    pub windowed: bool,
    /// **Only the window, see-through** ([`Paint::ghost`]): drawn blended,
    /// over the hole a [`Paint::window`] cuts.
    pub ghost: bool,
    /// **Ground cover**: swayed by the frame and faded by distance in the
    /// vertex stage ([`Sway`]).
    pub sway: Sway,
}

impl Default for Paint {
    fn default() -> Self {
        Self::white()
    }
}

impl Paint {
    /// The paint for a mesh that carries its own colour.
    pub fn white() -> Self {
        Self {
            color: Vec4::ONE,
            cut: Vec4::ZERO,
            shade: crate::still::Shade::NONE,
            glow: Vec4::ZERO,
            glow_map: GLOW,
            strokes: STROKES,
            splats: crate::splats::TARGET,
            splats_odd: crate::splats::TARGET_ODD,
            map_a: crate::still::MAP_A,
            map_b: crate::still::MAP_B,
            stamp: 0,
            two_sided: false,
            windowed: false,
            ghost: false,
            sway: Sway::None,
            press: Press::NONE,
        }
    }

    /// **The paint with a window in it**: this one, with [`Paint::cut`]
    /// cut through the depth prepass as well as the colour.
    ///
    /// A hole only in the colour is not a hole. The depth prepass draws
    /// every opaque surface first, and the colour pass draws only what is
    /// no further than that depth, so the fighter behind a tree cut in the
    /// colour alone still fails against the tree's depth and nothing is
    /// drawn there at all: the clear colour, the sky's. In play that was a
    /// white shape where the tree should have opened. The same goes for the
    /// inside of the far wall seen through the hole, which is why a
    /// windowed paint culls back faces in the prepass as the colour does
    /// ([`Material::specialize`]).
    pub fn window(self) -> Self {
        Self {
            windowed: true,
            ..self
        }
    }

    /// **The wood in the window, see-through**: the same mesh drawn a second
    /// time over a [`Paint::window`], with the same [`Paint::cut`], keeping
    /// only what the window cut away and blending it over what is behind --
    /// thinnest in the middle, solid at the rim where the window's own wood
    /// takes over (`cut.wgsl`). Without it the window was a clean hole, a
    /// bite out of the tree.
    pub fn ghost(self) -> Self {
        Self {
            ghost: true,
            ..self
        }
    }

    /// One colour, sRGB, for a mesh with no colours of its own.
    pub fn srgb(rgb: [f32; 3]) -> Self {
        let c = Color::srgb(rgb[0], rgb[1], rgb[2]).to_linear();
        Self {
            color: Vec4::new(c.red, c.green, c.blue, 1.0),
            cut: Vec4::ZERO,
            shade: crate::still::Shade::NONE,
            glow: Vec4::ZERO,
            glow_map: GLOW,
            strokes: STROKES,
            splats: crate::splats::TARGET,
            splats_odd: crate::splats::TARGET_ODD,
            map_a: crate::still::MAP_A,
            map_b: crate::still::MAP_B,
            stamp: 0,
            two_sided: false,
            windowed: false,
            ghost: false,
            sway: Sway::None,
            press: Press::NONE,
        }
    }
}

/// What the pipeline is specialised on.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PaintKey {
    two_sided: bool,
    windowed: bool,
    ghost: bool,
    sway: Sway,
}

impl From<&Paint> for PaintKey {
    fn from(p: &Paint) -> Self {
        Self {
            two_sided: p.two_sided,
            windowed: p.windowed,
            ghost: p.ghost,
            sway: p.sway,
        }
    }
}

impl Material for Paint {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(SHADER)
    }

    /// Run only where the material may discard: a [`Paint::window`].
    /// Everything else keeps the prepass's depth-only draw.
    fn prepass_fragment_shader() -> ShaderRef {
        ShaderRef::Handle(PREPASS)
    }

    /// Masked is what makes Bevy run a fragment shader in the depth prepass
    /// at all; the mask's alpha is never read, the window discards.
    fn alpha_mode(&self) -> AlphaMode {
        if self.ghost {
            AlphaMode::Blend
        } else if self.windowed {
            AlphaMode::Mask(0.5)
        } else {
            AlphaMode::Opaque
        }
    }

    fn specialize(
        _pipeline: &MaterialPipeline<Self>,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let sway = key.bind_group_data.sway;
        if sway != Sway::None {
            // **Ground cover**: the vertex stage that sways and fades it, in
            // the depth prepass too; a blade seen from either side.
            descriptor.vertex.shader = COVER;
            let defs: &[&'static str] = match sway {
                Sway::Near => &["COVER_NEAR"],
                Sway::Mid => &["COVER_MID"],
                Sway::TreeNear => &["GROWTH", "GROWTH_TREE_NEAR"],
                Sway::TreeFar => &["GROWTH", "GROWTH_TREE_FAR"],
                Sway::LowNear => &["GROWTH", "GROWTH_LOW_NEAR"],
                _ => &["GROWTH", "GROWTH_LOW_FAR"],
            };
            for d in defs {
                descriptor.vertex.shader_defs.push((*d).into());
            }
            // `--no-growth-fade` (a dev flag): both forms whole, to see the
            // double drawing the fade removes.
            if sway.is_growth() && crate::platform::flag("--no-growth-fade") {
                descriptor.vertex.shader_defs.push("GROWTH_NO_FADE".into());
            }
            if !sway.is_growth() {
                descriptor.primitive.cull_mode = None;
            } else if key.bind_group_data.windowed || key.bind_group_data.ghost {
                // A windowed plant culls its back faces as any window does
                // (below): the far side of a crown stands in the depth
                // otherwise, and the hole is the sky.
                descriptor.primitive.cull_mode = Some(bevy::render::render_resource::Face::Back);
            }
        } else if key.bind_group_data.two_sided {
            descriptor.primitive.cull_mode = None;
        } else {
            // Bevy's prepass draws both faces unless the material says
            // otherwise, and the colour pass only the front. Wherever a back
            // face is in view the difference is on screen: it stands in the
            // depth, the colour never draws it, and the hole is the colour of
            // the sky -- the inside of a far wall through a window, and the
            // underside of the Underfall's roof boxes, which have no tops,
            // seen from over a hole.
            descriptor.primitive.cull_mode = Some(bevy::render::render_resource::Face::Back);
        }
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.shader_defs.extend(crate::wash::surface_defs());
            // `--profile --no-shadow-lookup`: what the still world's light
            // costs with its shadow read off something already baked.
            if crate::platform::flag("--no-shadow-lookup") {
                fragment.shader_defs.push("NO_SHADOW_LOOKUP".into());
            }
            if key.bind_group_data.ghost {
                fragment.shader_defs.push("PAINT_GHOST".into());
            }
            if sway != Sway::None && !sway.is_growth() {
                // Lit as the ground it stands on, from either side.
                fragment.shader_defs.push("PAINT_BLADES".into());
            }
        }
        Ok(())
    }
}

/// The material stores a scene is drawn from: the paint for what carries its
/// colour, and the standard material for what does not -- the translucent,
/// the glowing, the water.
pub struct Materials<'a> {
    pub standard: &'a mut Assets<StandardMaterial>,
    pub paint: &'a mut Assets<Paint>,
    /// Light in air: the Underfall's shaft and glints (`crate::lightwell`).
    pub lights: &'a mut Assets<crate::lightwell::Light>,
}

pub struct PaintPlugin;

impl Plugin for PaintPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            SHADER.id(),
            Shader::from_wgsl(include_str!("paint.wgsl"), "game/src/paint.wgsl"),
        );
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            COVER.id(),
            Shader::from_wgsl(include_str!("cover.wgsl"), "game/src/cover.wgsl"),
        );
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            PREPASS.id(),
            Shader::from_wgsl(
                include_str!("paint_prepass.wgsl"),
                "game/src/paint_prepass.wgsl",
            ),
        );
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            CUT.id(),
            Shader::from_wgsl(include_str!("cut.wgsl"), "game/src/cut.wgsl"),
        );
        app.world_mut()
            .resource_mut::<Assets<Image>>()
            .insert(STROKES.id(), strokes_image());
        app.world_mut()
            .resource_mut::<Assets<Image>>()
            .insert(GLOW.id(), crate::crystal::glow_image());
        app.add_plugins(MaterialPlugin::<Paint>::default())
            .add_systems(PostUpdate, both_sides);
    }
}

/// **Drawn from both sides**: a mesh whose thin folds are looked into, the
/// great trunk's (`forms::stem`). Each of its faces is sent once, and neither
/// side of it is culled.
#[derive(Component)]
pub struct BothSides;

/// Give what was spawned [`BothSides`] its paint's two-sided twin, made once
/// for each paint.
fn both_sides(
    mut paints: ResMut<Assets<Paint>>,
    mut made: Local<Option<(AssetId<Paint>, Handle<Paint>)>>,
    mut added: Query<&mut MeshMaterial3d<Paint>, Added<BothSides>>,
) {
    for mut material in &mut added {
        let from = material.0.id();
        if made.as_ref().is_none_or(|(of, _)| *of != from) {
            let Some(paint) = paints.get(from) else {
                continue;
            };
            let twin = Paint {
                two_sided: true,
                ..paint.clone()
            };
            *made = Some((from, paints.add(twin)));
        }
        if let Some((_, twin)) = made.as_ref() {
            material.0 = twin.clone();
        }
    }
}

/// The baked strokes as a texture array: the PNG `build.rs` drew, the sheets
/// stacked, cut into layers. Linear, not sRGB: a texel is a shade and two
/// colour shifts, -1 to 1, not a colour. On a plain picture, which never
/// reads it, a single grey texel so the binding exists.
fn strokes_image() -> Image {
    use bevy::render::render_asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    if crate::wash::painted() {
        return baked_strokes();
    }
    Image::new_fill(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: layers(),
        },
        TextureDimension::D2,
        &[128, 128, 128, 255],
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The baked sheets, as the painted looks read them.
fn baked_strokes() -> Image {
    use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
    use bevy::render::render_asset::RenderAssetUsages;
    let mut image = Image::from_buffer(
        &crate::platform::sheet(crate::platform::Sheet::Strokes),
        bevy::image::ImageType::Extension("png"),
        bevy::image::CompressedImageFormats::NONE,
        false,
        ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            mag_filter: bevy::image::ImageFilterMode::Linear,
            min_filter: bevy::image::ImageFilterMode::Linear,
            ..default()
        }),
        RenderAssetUsages::RENDER_WORLD,
    )
    .expect("the strokes are a png the build script drew");
    // The spare sheet, blank, under the drawn ones.
    let spare = layers() as usize - look::strokes::LAYERS;
    let sheet = look::strokes::SIZE * look::strokes::SIZE * 4;
    if let Some(data) = image.data.as_mut() {
        data.extend(std::iter::repeat_n(128, spare * sheet));
    }
    image.texture_descriptor.size.height += (spare * look::strokes::SIZE) as u32;
    image.reinterpret_stacked_2d_as_array(layers());
    image
}

/// **How many layers the strokes texture has**: the sheets, and one blank
/// one more when their count is a multiple of six.
///
/// wgpu's WebGL backend has to pick a texture's kind when it is made, and
/// guesses: square layers in a multiple of six are a cube map. Twenty-four
/// square sheets were made as a cube-map array, which WebGL2 does not have,
/// so every upload and every bind of them was an `INVALID_ENUM` -- thousands
/// a second, on every frame of the browser build (2026-10-18). The spare
/// layer is never read.
fn layers() -> u32 {
    let n = look::strokes::LAYERS as u32;
    if n % 6 == 0 { n + 1 } else { n }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Square layers in a multiple of six are made as a cube map by the
    /// browser's backend, which cannot then bind them as an array.
    #[test]
    fn the_strokes_are_not_a_cube_map() {
        for image in [baked_strokes(), strokes_image()] {
            let size = image.texture_descriptor.size;
            assert!(
                size.width != size.height || size.depth_or_array_layers % 6 != 0,
                "{size:?} reads as a cube map to WebGL"
            );
        }
    }

    /// The sheets have to arrive as square layers, not one tall image: read
    /// as one, every stroke is stretched along the sheet.
    #[test]
    fn the_strokes_are_square_sheets() {
        let image = baked_strokes();
        let size = image.texture_descriptor.size;
        assert_eq!(size.width, look::strokes::SIZE as u32);
        assert_eq!(size.height, look::strokes::SIZE as u32);
        assert_eq!(size.depth_or_array_layers, layers());
        // And a texel of the first sheet is the generator's.
        let want = look::strokes::sheet(0.0, 0.0)[7 * look::strokes::SIZE + 11];
        let data = image.data.as_ref().expect("texels");
        let at = (7 * look::strokes::SIZE + 11) * 4;
        assert_eq!(&data[at..at + 4], &want);
    }
}
