// **Light in air** (`lightwell.rs`): the shaft of daylight down the great fall's
// hole, and the glints on the lake under it. Added to the picture, never lit,
// never fogged.
//
// What the eye reads as a *thing* is an edge, so neither has one:
//
// - **A beam** is a shell of light round the hole's outline. Its colour is the
//   daylight's and its strength is in the vertex (full where the day comes in, nothing
//   at the floor). Here it is multiplied by how squarely the shell faces the eye
//   (`look.y`, the exponent on that cosine), so seen edge-on, as the sides of a panel
//   are, it is nothing at all -- a column with no side -- and broken into beams by
//   three waves laid round the outline (`waves`: whole numbers of them, so they meet
//   where the outline closes), drifting slowly.
// - **A glint** is a soft dash on the water. Its own phase and rate are in `uv_b`;
//   it flashes (a narrow peak of a sine) and goes out, so the lake shimmers and
//   there is never a ray.
//
// **Both run on the simulation's frame**: the mesh's tag (`MeshTag`, `lightwell::clock`).
// A rollback that rewinds the frame rewinds the shimmer.

#import bevy_pbr::{
    forward_io::{Vertex, VertexOutput, FragmentOutput},
    mesh_functions,
    view_transformations::position_world_to_clip,
    mesh_view_bindings::view,
    pbr_functions::main_pass_post_lighting_processing,
    pbr_types::{pbr_input_new, STANDARD_MATERIAL_FLAGS_ALPHA_MODE_ADD},
}
#ifdef DEPTH_PREPASS
#import bevy_pbr::prepass_utils
#endif

// x: 0 a beam, 1 a glint. y: the facing exponent. z: the share left between beams.
// w: a beam's gain.
@group(2) @binding(0) var<uniform> look: vec4<f32>;
// A beam: how many of each of its three waves fit round its outline. A glint:
// the slowest and the quickest of its flashes (a second), how thin a dash is against
// its length, and how many pixels long the smallest one is drawn.
@group(2) @binding(1) var<uniform> waves: vec4<f32>;
// A beam: x: metres it fades over in front of anything solid. y: metres from the
// eye it fades in over.
@group(2) @binding(2) var<uniform> soft: vec4<f32>;

const TAU: f32 = 6.2831853;

// **A glint is a speck of light seen from here**, not a shape lying on the water: a
// flat dash at a low angle has no height to the eye, and the lake's shimmer is a
// scatter of short bright strokes on the screen. So its four corners are one point,
// pushed apart on the screen by `uv` (the corner, -1 or 1): its length in the world
// (`uv_b.y`, metres) turned into pixels by its distance, never fewer than the least
// (`waves.w`), and a dash a third as thick as it is long.
@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
    var clip = position_world_to_clip(world.xyz);
#ifdef VERTEX_UVS_A
#ifdef VERTEX_UVS_B
    if (look.x > 0.5) {
        // Sized by the mesh's own scale too, so a primer (a speck at the
        // origin, `warm`) is a speck and not a flash of every fleck at once.
        let scale = length(world_from_local[0].xyz);
        let focal = view.clip_from_view[1][1] * view.viewport.w * 0.5;
        let long = scale * max(vertex.uv_b.y * focal / max(clip.w, 0.1), waves.w);
        let thick = max(long * waves.z, 1.2 * scale);
        let ndc = vec2<f32>(2.0 / view.viewport.z, 2.0 / view.viewport.w);
        clip = vec4<f32>(clip.xy + vec2<f32>(vertex.uv.x * long, vertex.uv.y * thick) * ndc * clip.w, clip.zw);
    }
#endif
#endif
    out.position = clip;
    out.world_position = world;
#ifdef VERTEX_UVS_A
    out.uv = vertex.uv;
#endif
#ifdef VERTEX_UVS_B
    out.uv_b = vertex.uv_b;
#endif
#ifdef VERTEX_NORMALS
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex.instance_index);
#endif
#ifdef VERTEX_COLORS
    out.color = vertex.color;
#endif
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = vertex.instance_index;
#endif
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var tint = vec3<f32>(1.0);
    var strength = 1.0;
    var uv = vec2<f32>(0.0);
    var own = vec2<f32>(0.0);
#ifdef VERTEX_COLORS
    tint = in.color.rgb;
    strength = in.color.a;
#endif
#ifdef VERTEX_UVS_A
    uv = in.uv;
#endif
#ifdef VERTEX_UVS_B
    own = in.uv_b;
#endif
    // Seconds of the simulation, not of the renderer.
    let t = f32(mesh_functions::get_tag(in.instance_index) & 0xffffffu) / 60.0;

    var a = 0.0;
    if (look.x < 0.5) {
        let n = normalize(in.world_normal);
        let eye = normalize(view.world_position.xyz - in.world_position.xyz);
        let face = pow(clamp(dot(n, eye), 0.0, 1.0), look.y);
        let u = uv.x * TAU;
        let w0 = 0.5 + 0.5 * sin(u * waves.x + 1.3 + t * 0.045);
        let w1 = 0.5 + 0.5 * sin(u * waves.y + 4.1 - t * 0.070 + uv.y * 1.5);
        let w2 = 0.5 + 0.5 * sin(u * waves.z + 2.2 + t * 0.110 + uv.y * 3.0);
        let comb = w0 * 0.5 + w1 * 0.3 + w2 * 0.2;
        let beams = look.z + (1.0 - look.z) * smoothstep(0.35, 0.85, comb);
        // A slow breath, out of step along the outline.
        let breath = 0.92 + 0.08 * sin(t * 0.6 + uv.x * TAU * 37.0);
        a = strength * look.w * face * beams * breath;
        a *= smoothstep(0.0, soft.y, distance(view.world_position.xyz, in.world_position.xyz));
#ifdef DEPTH_PREPASS
        // Air in front of rock: less of it the nearer the rock is behind, so
        // where the shell runs into the cliff there is no line. Depths are
        // reversed, near / distance.
        let near = view.clip_from_view[3][2];
        let behind = prepass_utils::prepass_depth(in.position, 0u);
        if (behind > 0.0) {
            a *= clamp((near / behind - near / in.position.z) / soft.x, 0.0, 1.0);
        }
#endif
    } else {
        let r2 = dot(uv, uv);
        let shape = pow(clamp(1.0 - r2, 0.0, 1.0), 1.6);
        // Each fleck's own beat, from its phase.
        let rate = mix(waves.x, waves.y, fract(own.x * 7.31));
        let flash = pow(0.5 + 0.5 * sin(TAU * (own.x + t * rate)), 8.0);
        a = strength * shape * flash;
    }
    a = clamp(a, 0.0, 1.0);

    var pbr_input = pbr_input_new();
    pbr_input.material.flags = STANDARD_MATERIAL_FLAGS_ALPHA_MODE_ADD;
    pbr_input.world_position = in.world_position;
    pbr_input.frag_coord = in.position;
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(tint, a));
    return out;
}
