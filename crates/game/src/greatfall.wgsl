// **Water falling** (`greatfall.rs`, `look/src/fall.rs`). What is seen `d`
// metres down left the lip `T(d)` seconds ago, so everything here is a function
// of the place along the lip and of `q = now - T(d)`: it travels down at the
// water's speed, stretches as it goes and tears apart, and nothing stands in
// one spot. The outline is the pattern's too, never the mesh's.
//
// **The clock is the simulation's frame**, the mesh's tag (`lightwell::clock`).

#import bevy_pbr::{
    forward_io::{Vertex, VertexOutput, FragmentOutput},
    mesh_functions,
    view_transformations::position_world_to_clip,
    mesh_view_bindings::view,
    pbr_functions::main_pass_post_lighting_processing,
    pbr_types::{pbr_input_new, STANDARD_MATERIAL_FLAGS_ALPHA_MODE_BLEND, STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT},
}

struct Numbers {
    // x: the lip's speed, y: the body's terminal, z: the ropes', w: gravity.
    water: vec4<f32>,
    deep: vec4<f32>,
    body: vec4<f32>,
    white: vec4<f32>,
}

@group(2) @binding(0) var<uniform> n: Numbers;

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
    out.position = position_world_to_clip(world.xyz);
    out.world_position = world;
#ifdef VERTEX_UVS_A
    out.uv = vertex.uv;
#endif
#ifdef VERTEX_UVS_B
    out.uv_b = vertex.uv_b;
#endif
#ifdef VERTEX_COLORS
    out.color = vertex.color;
#endif
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = vertex.instance_index;
#endif
    return out;
}

// `look::fall::time_to_fall`.
fn time_to_fall(d: f32, terminal: f32) -> f32 {
    let a = atanh(n.water.x / terminal);
    let up = cosh(a) * exp(max(d, 0.0) * n.water.w / (terminal * terminal));
    return terminal / n.water.w * (acosh(max(up, 1.0)) - a);
}

fn hash(c: vec2<i32>) -> f32 {
    var h = bitcast<u32>(c.x) * 0x9e3779b9u ^ bitcast<u32>(c.y) * 0x85ebca6bu;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    return f32((h ^ (h >> 16u)) >> 8u) / 16777216.0;
}

// Value noise, 0..1.
fn noise(p: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = mix(hash(i), hash(i + vec2<i32>(1, 0)), s.x);
    let b = mix(hash(i + vec2<i32>(0, 1)), hash(i + vec2<i32>(1, 1)), s.x);
    return mix(a, b, s.y);
}

// The noise of cells `size` wide, faded to its middle where a cell is too
// small for the picture to hold, so that far water does not sparkle.
fn water(p: vec2<f32>, size: vec2<f32>, fine: vec2<f32>) -> f32 {
    let q = p / size;
    let w = fine / size;
    let keep = clamp(1.6 - 1.6 * max(w.x, w.y), 0.0, 1.0);
    return mix(0.5, noise(q), keep);
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var uv = vec2<f32>(0.0);
    var own = vec2<f32>(0.0);
    var all = 190.0;
#ifdef VERTEX_UVS_A
    uv = in.uv;
#endif
#ifdef VERTEX_UVS_B
    own = in.uv_b;
#endif
#ifdef VERTEX_COLORS
    all = in.color.r;
#endif
    let tag = mesh_functions::get_tag(in.instance_index);
    let now = f32(tag & 0xffffffu) / 60.0;
    let rope = step(0.5, own.y);
    let d = uv.y;
    let q = now - time_to_fall(d, mix(n.water.y, n.water.z, rope));
    // Each sheet its own water.
    let along = vec2<f32>(uv.x + 71.3 * rope, q + 13.7 * rope);
    let fine = vec2<f32>(fwidth(uv.x), fwidth(q));
    // It does not fall in straight lines: pushed sideways by what left with it.
    let u = along.x
        + 3.2 * (noise(vec2<f32>(along.x / 9.0, along.y / 1.3)) - 0.5)
        + 0.9 * (noise(vec2<f32>(along.x / 2.3 + 31.0, along.y / 0.35)) - 0.5);
    let at = vec2<f32>(u, along.y);
    // Gouts, ropes and threads, each longer the further it has fallen.
    let gout = water(at, vec2<f32>(5.5, 0.75), fine);
    let strand = water(at + vec2<f32>(17.0, 3.1), vec2<f32>(1.7, 0.27), fine);
    let thread = water(at + vec2<f32>(53.0, 9.7), vec2<f32>(0.5, 0.09), fine);
    let dense = 0.45 * gout + 0.35 * strand + 0.20 * thread;
    // Whole at the lip, torn into ropes and gaps as it falls.
    let torn = smoothstep(8.0, 100.0, d);
    let thresh = mix(mix(0.17, 0.43, torn), mix(0.50, 0.57, torn), rope);
    var a = smoothstep(thresh - 0.07, thresh + 0.09, dense);
    a *= mix(1.0, 0.92, torn);
    // Its sides: torn by what is falling there, so the outline runs.
    let side = 1.0 - abs(own.x);
    let ragged = water(at + vec2<f32>(5.0, 41.0), vec2<f32>(2.6, 0.33), fine) - 0.5;
    a *= smoothstep(0.0, 0.1, side) * smoothstep(0.12, 0.30, side + 1.2 * ragged + 0.5 * (strand - 0.5));
    // Dark and smooth where it leaves, whitening as it breaks.
    let broken = smoothstep(2.0, 45.0, d);
    let foam = smoothstep(0.45, 0.68, 0.3 * gout + 0.45 * strand + 0.25 * thread);
    var rgb = mix(n.deep.rgb, n.body.rgb, clamp(broken + 0.5 * foam, 0.0, 1.0));
    rgb = mix(rgb, n.white.rgb, foam * mix(0.35, 1.0, broken));
    rgb = mix(rgb, n.white.rgb, rope * 0.45);

    var pbr_input = pbr_input_new();
    pbr_input.material.flags = STANDARD_MATERIAL_FLAGS_ALPHA_MODE_BLEND | STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    pbr_input.world_position = in.world_position;
    pbr_input.frag_coord = in.position;
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(rgb, clamp(a, 0.0, 1.0)));
    return out;
}
