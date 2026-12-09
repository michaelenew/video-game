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
// - **Growing in and out by distance.** A band of cover does not pop at its
//   edges: its blades shrink into the ground over a stretch of distance
//   (`COVER_NEAR`: gone by the far edge; otherwise `COVER_MID`: grown in over
//   one stretch and shrunk out over another). A blade that has shrunk to
//   nothing is sent off-screen so it costs the rasteriser nothing.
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
#ifdef GROWTH
    // A plant of the growth table: its uv is its centre (the chunk's own
    // coordinates, which are only moved, never turned: the translation is
    // the model matrix's last column). Every vertex of one plant is as far as
    // its centre, so a plant is in one form or the other, never both.
#ifdef VERTEX_UVS_A
    d = distance(view.world_position.xz, world_from_local[3].xz + vertex.uv);
#endif
#else
#ifdef VERTEX_UVS_A
    w = vertex.uv.x;
    h = vertex.uv.y;
#endif
#endif

    var grow = 1.0;
    // How far a vertex sinks when its form has handed over: a blade, its own
    // height; a plant of the growth, out of sight (a tree 40 m, the low
    // growth 4 m).
    var drop = w * h + 0.08;
#ifdef COVER_NEAR
    grow = 1.0 - smoothstep(NEAR_FADE.x, NEAR_FADE.y, d);
#endif
#ifdef COVER_MID
    grow = smoothstep(MID_IN.x, MID_IN.y, d) * (1.0 - smoothstep(MID_OUT.x, MID_OUT.y, d));
#endif
#ifdef GROWTH_TREE_NEAR
    grow = 1.0 - smoothstep(TREE_FADE.x, TREE_FADE.y, d);
    drop = 40.0;
#endif
#ifdef GROWTH_TREE_FAR
    grow = smoothstep(TREE_FADE.x, TREE_FADE.y, d);
    drop = 40.0;
#endif
#ifdef GROWTH_LOW_NEAR
    grow = 1.0 - smoothstep(LOW_FADE.x, LOW_FADE.y, d);
    drop = 4.0;
#endif
#ifdef GROWTH_LOW_FAR
    grow = smoothstep(LOW_FADE.x, LOW_FADE.y, d);
    drop = 4.0;
#endif
#ifdef GROWTH_NO_FADE
    // `--no-growth-fade`: both forms whole, as before the hand-over was a fade.
    grow = 1.0;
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
#endif
    // A blade grown to nothing is sunk a hand under the ground, where the
    // ground's own depth hides it: a vertex sent off-screen instead would
    // stretch the triangles that straddle the edge across the picture.
    world.y = world.y - (1.0 - grow) * drop;

    out.world_position = world;
    out.position = position_world_to_clip(world.xyz);

#ifdef VERTEX_UVS_A
    out.uv = vertex.uv;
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
    out.color = vertex.color;
#endif
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = vertex_no_morph.instance_index;
#endif
    return out;
}
