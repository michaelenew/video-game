// **The wind in the grass, and the grass growing out of the ground**: the
// vertex stage of `Paint` when it is drawn as ground cover (`Sway`,
// `crate::cover`). The fragment stage is `paint.wgsl`'s, so a blade is lit,
// shadowed, fogged and tonemapped exactly as the ground it stands on.
//
// A vertex carries `uv = (w, h)`: how far up its blade it is (0 at the root,
// 1 at the tip) and how tall the blade is, metres. That is all this needs.
//
// **Two things happen here and both are functions of numbers the simulation
// owns**, never of wall time:
//
// - **Sway.** The mesh's tag (`MeshTag`, set every frame by `cover::sway` to
//   the simulation's frame number) is the clock. A gust is a travelling wave
//   across the ground; the tip leans downwind by a share of the blade's
//   height, the root not at all (`w * w`), and a smaller, quicker flutter
//   rides on it. A rollback that rewinds the frame rewinds the wind.
// - **Thinning by distance, never by size** (the owner, 2026-12-16: "plants
//   that visibly shrink and regrow as you walk into range are wrong"). A band of
//   cover does not pop at its edges, and no plant is ever drawn at any size but
//   its own: **each tuft has a distance of its own** within the band, from its
//   hash (the mesh carries it in the vertex colour's alpha, and the tuft's
//   centre in the uv, packed: `crate::cover`), and is drawn whole inside it and
//   not at all beyond it. The band thins outward, as far grass does, and
//   nothing moves. A tuft that is not drawn has every vertex sent to one
//   point off-screen, so it costs the rasteriser nothing and stretches
//   nothing. **`SHRINK`** keeps the older way (the blades sink into the
//   ground over the band) for a more magical place; it is off.
//
// - **Pressed down** where the wounded hunter went (`crate::thread`): within
//   a mark's radius a blade is bent out from the middle and laid low.
//
// The numbers are `look::cover`'s; `crate::cover`'s tests hold that these
// constants are the same.

#ifdef PREPASS_PIPELINE
#import bevy_pbr::prepass_io::{Vertex, VertexOutput}
#else
#import bevy_pbr::forward_io::{Vertex, VertexOutput}
#endif
#import bevy_pbr::{
    mesh_functions,
    view_transformations::position_world_to_clip,
    mesh_view_bindings::view,
}
#import game::still

struct Press {
    bounds: vec4<f32>,
    count: vec4<u32>,
    at: array<vec4<f32>, 32>,
}
// `Paint`'s own uniform, as `paint.wgsl` declares it, with what is pressed
// after it: one uniform buffer a stage is all WebGL2 has room for.
struct CoverPaint {
    color: vec4<f32>,
    cut: vec4<f32>,
    shade: still::Shade,
    glow: vec4<f32>,
    press: Press,
}
@group(2) @binding(0) var<uniform> paint: CoverPaint;

// **How a band hands over.** false: by a hashed distance a plant, whole (the
// Underfall's rule). true: by sinking into the ground, as `look::cover::SHRINK`
// says, which a test holds the same.
const SHRINK: bool = false;
const NEAR_FADE: vec2<f32> = vec2<f32>(20.0, 32.0);
const MID_IN: vec2<f32> = vec2<f32>(13.0, 25.0);
const MID_OUT: vec2<f32> = vec2<f32>(92.0, 118.0);
const WIND_DIR: vec2<f32> = vec2<f32>(0.82, 0.57);
const WIND_SWAY: f32 = 0.16;
const WIND_RATE: f32 = 0.9;
// **The growth's hand-over** (`crate::growth`): a plant's near form sinks into
// the ground between these distances from the camera and its far form rises out of
// it, so a plant is drawn once, in one form or the other, never both.
const TREE_FADE: vec2<f32> = vec2<f32>(90.0, 110.0);
const LOW_FADE: vec2<f32> = vec2<f32>(28.0, 36.0);

// A number from 0 to 1 from two (Dave Hoskins' hash without sine).
fn hash12(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q = q + dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = vertex_no_morph;
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);
    var world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));

    var w = 0.0;
    var h = 0.0;
    // How far this blade is from the eye, flat, and so how much of it there is.
    var d = distance(view.world_position.xz, world.xz);
    // **This plant's own number**, 0 to 1, and its centre's distance: the same
    // for every vertex of it, so it is drawn whole or not at all.
    var luck = 0.0;
    // Where its tuft stands, and how far it is laid over.
    var centre = world.xz;
    var pressed = 0.0;
#ifdef GROWTH
    // A plant of the growth table: its uv is its centre (the chunk's own
    // coordinates, which are only moved, never turned: the translation is
    // the model matrix's last column). Every vertex of one plant is as far as
    // its centre, so a plant is in one form or the other, never both.
#ifdef VERTEX_UVS_A
    d = distance(view.world_position.xz, world_from_local[3].xz + vertex.uv);
    // Both forms of one plant carry the same centre, so they draw the same
    // number (rounded, so a hair of float cannot split them).
    // Near and far tile widths differ in the bowl. Their local UVs
    // cannot seed the swap or a whole tree can vanish between tiles.
    centre = world_from_local[3].xz + vertex.uv;
    luck = hash12(floor(centre * 8.0 + 0.5));
#endif
#else
#ifdef VERTEX_UVS_A
    // A cover vertex's uv is packed (`cover::Buffers::vertex`): `w + 2 kx`
    // and `h + 8 kz`, its tuft's centre in decimetres from the tile's corner.
    let kx = floor(vertex.uv.x / 2.0);
    let kz = floor(vertex.uv.y / 8.0);
    w = vertex.uv.x - 2.0 * kx;
    h = vertex.uv.y - 8.0 * kz;
    centre = world_from_local[3].xz + vec2<f32>(kx, kz) * 0.1;
    if (!SHRINK) {
        d = distance(view.world_position.xz, world_from_local[3].xz + vec2<f32>(kx, kz) * 0.1);
    }
#endif
#ifdef VERTEX_COLORS
    luck = vertex.color.a;
#endif
#endif

    var grow = 1.0;
    // Not drawn at all: this plant is out of its form's band.
    var hidden = false;
    // How far a vertex sinks when its form has handed over: a blade, its own
    // height; a plant of the growth, out of sight (a tree 40 m, the low
    // growth 4 m). Only when `SHRINK`.
    var drop = w * h + 0.08;
#ifdef COVER_NEAR
    if (SHRINK) {
        grow = 1.0 - smoothstep(NEAR_FADE.x, NEAR_FADE.y, d);
    } else {
        // Blades almost touching a low lens can cover the entire hunt.
        // Thin whole tufts by their shared centre and seed. Leave the
        // ground beneath a downward view intact, and never resize plants.
        let low = 1.0 - smoothstep(0.18, 0.65, abs(view.view_from_world[1].z));
        hidden = d < low * mix(0.85, 1.85, luck)
            || d >= mix(NEAR_FADE.x, NEAR_FADE.y, luck);
    }
#endif
#ifdef COVER_MID
    if (SHRINK) {
        grow = smoothstep(MID_IN.x, MID_IN.y, d) * (1.0 - smoothstep(MID_OUT.x, MID_OUT.y, d));
    } else {
        // Takes over at the near form's own distance, so one tuft is never drawn twice.
        hidden = d < mix(NEAR_FADE.x, NEAR_FADE.y, luck) || d >= mix(MID_OUT.x, MID_OUT.y, luck);
    }
#endif
#ifdef GROWTH_TREE_NEAR
    if (SHRINK) {
        grow = 1.0 - smoothstep(TREE_FADE.x, TREE_FADE.y, d);
        drop = 40.0;
    } else {
        hidden = d >= mix(TREE_FADE.x, TREE_FADE.y, luck);
    }
#endif
#ifdef GROWTH_TREE_FAR
    if (SHRINK) {
        grow = smoothstep(TREE_FADE.x, TREE_FADE.y, d);
        drop = 40.0;
    } else {
        hidden = d < mix(TREE_FADE.x, TREE_FADE.y, luck);
    }
#endif
#ifdef GROWTH_LOW_NEAR
    if (SHRINK) {
        grow = 1.0 - smoothstep(LOW_FADE.x, LOW_FADE.y, d);
        drop = 4.0;
    } else {
        hidden = d >= mix(LOW_FADE.x, LOW_FADE.y, luck);
    }
#endif
#ifdef GROWTH_LOW_FAR
    if (SHRINK) {
        grow = smoothstep(LOW_FADE.x, LOW_FADE.y, d);
        drop = 4.0;
    } else {
        hidden = d < mix(LOW_FADE.x, LOW_FADE.y, luck);
    }
#endif
#ifdef GROWTH_NO_FADE
    // `--no-growth-fade`: both forms whole, as before the hand-over was a fade.
    grow = 1.0;
    hidden = false;
#endif

#ifdef GROWTH_TREE_NEAR
#ifdef VERTEX_COLORS
    // Only the leaves and the free ends of hanging growth. Keep the
    // entire crown still by the distance at which the far form takes over.
    if (vertex.color.a < 0.0 && d < TREE_FADE.x) {
        let time = f32(mesh_functions::get_tag(vertex_no_morph.instance_index) & 0xffffffu) / 60.0;
        let phase = dot(world.xz, WIND_DIR) * 0.11 + time * WIND_RATE;
        let flutter = sin(time * 2.7 + world.y * 0.68 + world.z * 0.44);
        let motion = (0.084 * sin(phase) + 0.024 * flutter) * (1.0 - smoothstep(52.0, TREE_FADE.x, d));
        world.x = world.x + WIND_DIR.x * motion;
        world.z = world.z + WIND_DIR.y * motion;
    }
#endif
#endif
#ifndef GROWTH
    // The wind: the simulation's frame, sixty to the second.
    let t = f32(mesh_functions::get_tag(vertex_no_morph.instance_index) & 0xffffffu) / 60.0;
    let along = dot(world.xz, WIND_DIR);
    let gust = 0.5 + 0.5 * sin(t * WIND_RATE + along * 0.11) * (0.65 + 0.35 * sin(t * 0.37 + along * 0.021));
    let flutter = sin(t * 3.1 * WIND_RATE + world.x * 0.9 + world.z * 0.7);
    let bend = w * w * h * WIND_SWAY * (gust + 0.12 * flutter);
    world.x = world.x + WIND_DIR.x * bend;
    world.z = world.z + WIND_DIR.y * bend;
    // Out of the ground and back into it: the blade's height, shrunk.
    // Laid over where it was walked through: a whole tuft by its own place,
    // so the edge is ragged tufts and never a line.
    let bounds = paint.press.bounds;
    if (paint.press.count.x > 0u && all(centre >= bounds.xy) && all(centre <= bounds.zw)) {
        var out_of = vec2<f32>(0.0, 0.0);
        let ragged = 1.0 + 0.7 * (hash12(floor(centre * 7.0)) - 0.5);
        for (var i = 0u; i < paint.press.count.x; i = i + 1u) {
            let p = paint.press.at[i];
            let off = centre - p.xy;
            let far = length(off) * ragged / max(p.z, 0.001);
            let here = p.w * (1.0 - smoothstep(0.55, 1.0, far));
            if (here > pressed) {
                pressed = here;
                out_of = off / max(length(off), 0.001);
            }
        }
        let lay = w * h * pressed;
        world.x = world.x + out_of.x * lay * 0.85;
        world.z = world.z + out_of.y * lay * 0.85;
        world.y = world.y - lay * 0.72;
    }
#endif
    // A blade grown to nothing is sunk a hand under the ground, where the
    // ground's own depth hides it: a vertex sent off-screen instead would
    // stretch the triangles that straddle the edge across the picture.
    world.y = world.y - (1.0 - grow) * drop;

    out.world_position = world;
    out.position = position_world_to_clip(world.xyz);
    if (hidden) {
        // Every vertex of the plant to one point outside the view: a triangle
        // with no area, and none of them stretched toward it.
        out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    }

#ifdef VERTEX_UVS_A
#ifdef GROWTH
    out.uv = vertex.uv;
#else
    // Unpacked: the fragment stage reads the blade's own (`w`, `h`).
    out.uv = vec2<f32>(w, h);
#endif
#endif
#ifdef VERTEX_UVS_B
    out.uv_b = vertex.uv_b;
#endif
#ifdef VERTEX_NORMALS
#ifdef PREPASS_PIPELINE
#ifdef NORMAL_PREPASS_OR_DEFERRED_PREPASS
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_no_morph.instance_index);
#endif
#else
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_no_morph.instance_index);
#endif
#endif
#ifdef VERTEX_COLORS
#ifdef GROWTH
    out.color = vec4<f32>(vertex.color.rgb, abs(vertex.color.a));
#else
    // The alpha was the tuft's number; the colour is opaque, as it was.
    // Laid grass is dead and pale.
    let laid = mix(vertex.color.rgb, vec3<f32>(0.34, 0.32, 0.095), 0.8 * pressed);
    out.color = vec4<f32>(laid, 1.0);
#endif
#endif
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = vertex_no_morph.instance_index;
#endif
    return out;
}
