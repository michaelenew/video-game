// **The bowl's river** (`river.rs`, `look/src/river.rs`). The mesh says where
// each point is **across** the river and **along** it, downstream, and how deep
// the water is there; every pattern is a function of those and of the
// simulation's frame (the mesh's tag, `lightwell::clock`), so it all travels
// with the water. Three things by the colour's red: the sheet (0), the foam
// round a stone (1), the fall over the lip (2).

#import bevy_pbr::{
    forward_io::{Vertex, VertexOutput, FragmentOutput},
    mesh_functions,
    view_transformations::position_world_to_clip,
    mesh_view_bindings::view,
    pbr_functions::main_pass_post_lighting_processing,
    pbr_types::{pbr_input_new, STANDARD_MATERIAL_FLAGS_ALPHA_MODE_BLEND, STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT},
}

struct Numbers {
    deep: vec4<f32>,
    shallow: vec4<f32>,
    sky: vec4<f32>,
    foam: vec4<f32>,
    glint: vec4<f32>,
    wet: vec4<f32>,
    dark: vec4<f32>,
    // The great fall's own: its blue green, its blue, its white.
    fall_deep: vec4<f32>,
    fall_body: vec4<f32>,
    fall_white: vec4<f32>,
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

fn hash(c: vec2<i32>) -> f32 {
    var h = bitcast<u32>(c.x) * 0x9e3779b9u ^ bitcast<u32>(c.y) * 0x85ebca6bu;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    return f32((h ^ (h >> 16u)) >> 8u) / 16777216.0;
}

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
    let w = fine / size;
    let keep = clamp(1.6 - 1.6 * max(w.x, w.y), 0.0, 1.0);
    return mix(0.5, noise(p / size), keep);
}

// The surface's streaks and ripples, carried down at `speed` metres a second.
// x: broad swell, y: long streaks, z: small glints, w: broken water.
fn carried(at: vec2<f32>, t: f32, speed: f32, fine: vec2<f32>) -> vec4<f32> {
    let along = at.y - speed * t;
    // The threads wander from side to side as they go.
    let x = at.x + 0.9 * (noise(vec2<f32>(at.x / 3.0, along / 5.0)) - 0.5);
    let p = vec2<f32>(x, along);
    let broad = water(p + vec2<f32>(3.0, 7.0), vec2<f32>(2.6, 6.0), fine);
    let streak = water(p, vec2<f32>(0.42, 3.2), fine);
    // Glints flicker: two sheets sliding through one another.
    let spark = water(p + vec2<f32>(11.0, 5.0), vec2<f32>(0.22, 0.55), fine)
        * water(vec2<f32>(x + 0.4 * t, at.y - speed * 1.4 * t), vec2<f32>(0.3, 0.45), fine);
    let broken = 0.6 * water(p + vec2<f32>(23.0, 31.0), vec2<f32>(0.6, 1.9), fine)
        + 0.4 * water(vec2<f32>(x - 0.3 * t, at.y - speed * 1.25 * t), vec2<f32>(0.26, 0.8), fine);
    return vec4<f32>(broad, streak, spark, broken);
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var uv = vec2<f32>(0.0);
    var own = vec2<f32>(0.0);
    var kind = vec4<f32>(0.0);
#ifdef VERTEX_UVS_A
    uv = in.uv;
#endif
#ifdef VERTEX_UVS_B
    own = in.uv_b;
#endif
#ifdef VERTEX_COLORS
    kind = in.color;
#endif
    let tag = mesh_functions::get_tag(in.instance_index);
    let t = f32(tag & 0xffffffu) / 60.0;
    let fine = fwidth(uv);
    let look = view.world_position.xyz - in.world_position.xyz;
    let flat_on = abs(look.y) / max(length(look), 0.001);
    if (kind.r > 1.5) {
        return fall(in, uv, own, t, fine);
    }
    if (kind.r > 0.5) {
        return collar(in, uv, own, t);
    }
    let depth = own.x;
    let ford = kind.g;
    let steep = kind.b;
    let lip = kind.a;
    if (depth < -0.55) {
        discard;
    }
    // Slow in the pools, quick over the fords, the lip and down a face.
    let quick = clamp(max(max(ford, steep), lip), 0.0, 1.0);
    let slow = carried(uv, t, 1.1, fine);
    let fast = carried(uv, t, 2.8, fine);
    let c = mix(slow, fast, quick);
    let deep = smoothstep(0.12, 0.85, depth + 0.35 * (c.x - 0.5));
    var rgb = mix(n.shallow.rgb, n.deep.rgb, deep);
    var a = mix(0.50, 0.93, smoothstep(0.05, 0.75, depth));
    // Long swells darker and lighter, and the streaks on them.
    rgb *= 0.80 + 0.40 * c.x;
    let line = smoothstep(0.60, 0.74, c.y);
    rgb = mix(rgb, n.sky.rgb, 0.45 * line);
    rgb *= 1.0 - 0.28 * smoothstep(0.42, 0.28, c.y);
    // Seen low it gives the sky back.
    let low = 1.0 - smoothstep(0.02, 0.5, flat_on);
    rgb = mix(rgb, n.sky.rgb, 0.55 * low);
    a = max(a, 0.9 * low);
    // Glints riding down.
    let glint = smoothstep(0.40, 0.56, c.z);
    rgb = mix(rgb, n.glint.rgb, 0.9 * glint);
    a = max(a, glint);
    // Broken water over the fords, at the lip and down a face.
    let over = max(ford * 0.85, max(steep, lip));
    // Broken into patches: long quiet tongues between them.
    let broken_in = smoothstep(0.36, 0.62, noise(vec2<f32>(uv.x / 2.2, (uv.y - 0.5 * t) / 3.5)));
    let white = smoothstep(0.76 - 0.11 * over, 0.83 - 0.09 * over, c.w) * smoothstep(0.05, 0.45, over)
        * max(broken_in, max(steep, lip));
    rgb = mix(rgb, n.foam.rgb, white);
    a = max(a, 0.95 * white);
    // Over the lip the water takes the great fall's own colours.
    rgb = mix(rgb, mix(n.fall_deep.rgb, n.fall_white.rgb, white), 0.8 * lip);
    a = max(a, 0.9 * lip);
    // A thin lapping line where it meets the bank.
    let lap = noise(vec2<f32>(uv.x * 1.7, (uv.y - 0.7 * t) * 1.3));
    let shore = (1.0 - smoothstep(0.02, 0.07 + 0.07 * lap, depth)) * step(0.0, depth);
    rgb = mix(rgb, n.foam.rgb, 0.7 * shore);
    a = max(a, 0.75 * shore);
    // **The bank it has just left**, wet and dark.
    if (depth < 0.0) {
        rgb = n.wet.rgb;
        a = 0.62 * smoothstep(-0.55, -0.32, depth);
    }
    return lit(in, rgb, a);
}

// The foam round a stone: `uv` in the stone's radii, across and downstream.
fn collar(in: VertexOutput, uv: vec2<f32>, own: vec2<f32>, t: f32) -> FragmentOutput {
    let seed = own.x * 17.0;
    let r = length(uv);
    let churn = noise(vec2<f32>(uv.x * 3.0 + seed, uv.y * 2.2 - 3.5 * t));
    // Piled up against it upstream and hugging its sides.
    let ring = (1.0 - smoothstep(1.05, 1.35 + 0.5 * churn, r)) * smoothstep(0.55, 0.85, r)
        * (1.0 - 0.5 * smoothstep(0.2, 1.0, uv.y));
    // Trailing away behind it in two threads that spread.
    let down = uv.y - 0.6;
    let side = abs(abs(uv.x + 0.35 * (churn - 0.5)) - (0.55 + 0.22 * down));
    let wake = (1.0 - smoothstep(0.08, 0.34, side)) * step(0.0, down) * (1.0 - smoothstep(0.8, 4.0, down))
        * smoothstep(0.35, 0.62, churn);
    return lit(in, n.foam.rgb, 0.92 * max(ring * smoothstep(0.22, 0.55, churn + 0.15), wake));
}

// Falling: `uv` is metres across and metres fallen, `own.x` -1 to 1 across.
fn fall(in: VertexOutput, uv: vec2<f32>, own: vec2<f32>, t: f32, fine: vec2<f32>) -> FragmentOutput {
    let d = uv.y;
    // When the water seen here left the lip.
    let q = t - sqrt(0.2 * max(d, 0.0) + 0.04);
    let x = uv.x + 0.8 * (noise(vec2<f32>(uv.x / 4.0, q * 1.4)) - 0.5);
    let at = vec2<f32>(x, q);
    let f = vec2<f32>(fine.x, fwidth(q));
    let gout = water(at, vec2<f32>(2.6, 0.6), f);
    let strand = water(at + vec2<f32>(17.0, 3.0), vec2<f32>(0.75, 0.3), f);
    let lumps = 0.45 * gout + 0.55 * strand;
    let broken = smoothstep(0.3, 6.0, d);
    var rgb = mix(n.fall_deep.rgb, n.fall_body.rgb, smoothstep(0.35, 0.65, gout) * broken);
    let white = smoothstep(0.55 - 0.08 * broken, 0.66, lumps);
    rgb = mix(rgb, n.fall_white.rgb, max(white, 0.6 * (1.0 - smoothstep(0.0, 1.2, d))));
    var a = mix(0.82, 0.96, white);
    // Torn apart further down, and at its sides.
    let torn = smoothstep(4.0, 34.0, d);
    a *= 1.0 - torn * (1.0 - smoothstep(0.40, 0.60, lumps));
    let side = 1.0 - abs(own.x);
    a *= smoothstep(0.0, 0.16, side + 0.5 * (strand - 0.5));
    // Down into the dark of the hole.
    let sunk = smoothstep(8.0, 48.0, d);
    rgb = mix(rgb, n.dark.rgb, sunk);
    a *= 1.0 - smoothstep(34.0, 58.0, d);
    return lit(in, rgb, a);
}

fn lit(in: VertexOutput, rgb: vec3<f32>, a: f32) -> FragmentOutput {
    var pbr_input = pbr_input_new();
    pbr_input.material.flags = STANDARD_MATERIAL_FLAGS_ALPHA_MODE_BLEND | STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    pbr_input.world_position = in.world_position;
    pbr_input.frag_coord = in.position;
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(rgb, clamp(a, 0.0, 1.0)));
    return out;
}
