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
    mouth: vec4<f32>,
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

// The surface's swells and ripples, carried down at `speed` metres a second.
// x: broad swell, y: long streaks, z: broken water.
fn carried(at: vec2<f32>, t: f32, speed: f32, fine: vec2<f32>) -> vec3<f32> {
    let along = at.y - speed * t;
    // The threads wander from side to side as they go.
    let x = at.x + 0.9 * (noise(vec2<f32>(at.x / 3.0, along / 5.0)) - 0.5);
    let p = vec2<f32>(x, along);
    let broad = water(p + vec2<f32>(3.0, 7.0), vec2<f32>(2.6, 6.0), fine);
    let streak = water(p, vec2<f32>(0.42, 3.2), fine);
    let broken = 0.6 * water(p + vec2<f32>(23.0, 31.0), vec2<f32>(0.6, 1.9), fine)
        + 0.4 * water(vec2<f32>(x - 0.3 * t, at.y - speed * 1.25 * t), vec2<f32>(0.26, 0.8), fine);
    return vec3<f32>(broad, streak, broken);
}

// One size of glint: a cell `size` metres may hold one thin dash, pointed at
// both ends, lying with the flow; each column of cells is slid its own way.
fn dashes(at: vec2<f32>, size: vec2<f32>, many: f32, fine: vec2<f32>, t: f32, seed: i32) -> f32 {
    let x = at.x / size.x;
    let column = i32(floor(x));
    let y = at.y / size.y + hash(vec2<i32>(column, 977 + seed));
    let cell = vec2<i32>(column + seed * 1013, i32(floor(y)));
    if (hash(cell) > many) {
        return 0.0;
    }
    let r = vec2<f32>(hash(cell + vec2<i32>(311, 17)), hash(cell + vec2<i32>(71, 523)));
    let p = vec2<f32>(fract(x), fract(y)) - 0.5;
    let long = 0.18 + 0.28 * r.x;
    let k = (p.y - (r.y - 0.5) * (0.98 - 2.0 * long)) / long;
    let end = max(1.0 - k * k, 0.0);
    let wide = (0.04 + 0.05 * r.y) * end;
    let off = abs(p.x - (r.x - 0.5) * 0.6);
    let soft = max(fine.x / size.x, 0.015);
    // It comes and goes.
    let lit = smoothstep(-0.3, 0.5, sin(t * (1.3 + 2.0 * r.y) + 6.28 * r.x));
    let keep = clamp(1.5 - 5.0 * soft, 0.0, 1.0);
    return keep * lit * (1.0 - smoothstep(wide - soft, wide + soft, off)) * step(0.001, end);
}

// Glints of three sizes, `many` of them.
fn glints(at: vec2<f32>, t: f32, speed: f32, many: f32, fine: vec2<f32>) -> f32 {
    let x = at.x + 0.5 * (noise(vec2<f32>(at.x / 2.0, (at.y - speed * t) / 4.0)) - 0.5);
    let a = dashes(vec2<f32>(x, at.y - speed * t), vec2<f32>(0.9, 4.5), many, fine, t, 1);
    let b = dashes(vec2<f32>(x + 0.4, at.y - speed * 1.15 * t), vec2<f32>(0.55, 2.3), many, fine, t, 2);
    let c = dashes(vec2<f32>(x + 0.2, at.y - speed * 0.9 * t), vec2<f32>(0.34, 1.1), 1.2 * many, fine, t, 3);
    return max(a, max(b, 0.8 * c));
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
    if (kind.r > 5.5) {
        return spray(in, uv, own, t);
    }
    if (kind.r > 4.5) {
        return churn(in, uv, own, t, fine);
    }
    if (kind.r > 3.5) {
        return mouth(in, uv);
    }
    if (kind.r > 2.5) {
        return strand(in, uv, own, t, fine, kind.g);
    }
    if (kind.r > 1.5) {
        return fall(in, uv, own, t, fine, kind.g);
    }
    if (kind.r > 0.5) {
        return collar(in, uv, own, t);
    }
    let depth = own.x;
    let riffle = kind.g;
    let steep = kind.b;
    let lip = kind.a;
    if (depth < -0.55) {
        discard;
    }
    // Slow in the pools, quick over the riffles, the lip and down a face.
    let quick = clamp(max(max(riffle, steep), lip), 0.0, 1.0);
    // Shallow water runs brisker than a pool.
    let shallow = 1.0 - smoothstep(0.3, 0.7, depth);
    let slow = carried(uv, t, 1.1, fine);
    let fast = carried(uv, t, 2.8, fine);
    let c = mix(slow, fast, quick);
    let deep = smoothstep(0.1, 0.8, depth + 0.3 * (c.x - 0.5));
    var rgb = mix(n.shallow.rgb, n.deep.rgb, deep);
    // Thin over the shallows: the bed and its stones are seen through it.
    var a = mix(0.32, 0.93, smoothstep(0.15, 0.95, depth));
    // Long swells darker and lighter, and the streaks on them.
    rgb *= 0.84 + 0.32 * c.x;
    let line = smoothstep(0.62, 0.76, c.y);
    rgb = mix(rgb, n.sky.rgb, 0.30 * line);
    rgb *= 1.0 - 0.22 * smoothstep(0.42, 0.28, c.y);
    a += 0.10 * line;
    // Seen low it gives the sky back.
    let low = 1.0 - smoothstep(0.02, 0.35, flat_on);
    rgb = mix(rgb, n.sky.rgb, 0.45 * low);
    a = max(a, 0.82 * low);
    // Glints riding down: few in the pools, more where it hurries.
    let many = 0.05 + 0.11 * max(shallow, quick);
    let glint = mix(glints(uv, t, 1.1, many, fine), glints(uv, t, 2.8, many, fine), step(0.5, quick));
    rgb = mix(rgb, n.glint.rgb, 0.85 * glint);
    a = max(a, 0.9 * glint);
    // Broken water on the shallowest line of a ford, at the lip and down a
    // face; behind the stones it is their own (`collar`).
    let over = max(riffle, max(steep, 0.6 * lip));
    let ragged = c.z + 0.12 * noise(vec2<f32>(uv.x / 1.3, uv.y / 0.6));
    let white = smoothstep(0.80 - 0.14 * over, 0.88 - 0.12 * over, ragged) * smoothstep(0.15, 0.55, over);
    // The riffle itself: short standing breaks, big enough to be seen from
    // a way off.
    let row = water(vec2<f32>(uv.x, uv.y - 0.6 * t), vec2<f32>(0.9, 1.3), fine);
    let broke = max(white, smoothstep(0.50, 0.62, row) * smoothstep(0.45, 0.8, riffle));
    rgb = mix(rgb, n.foam.rgb, broke);
    a = max(a, 0.92 * broke);
    // Over the lip the water takes the great fall's own colours.
    rgb = mix(rgb, mix(n.fall_deep.rgb, n.fall_white.rgb, max(broke, 0.7 * glint)), 0.85 * lip);
    a = max(a, 0.92 * lip);
    // A thin lapping line where it meets the bank.
    let lap = noise(vec2<f32>(uv.x * 1.7, (uv.y - 0.7 * t) * 1.3));
    let shore = (1.0 - smoothstep(0.015, 0.04 + 0.05 * lap, depth)) * step(0.0, depth);
    rgb = mix(rgb, n.foam.rgb, 0.55 * shore);
    a = max(a, 0.6 * shore);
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

// Falling: `uv` is metres across and metres fallen, `own.x` -1 to 1 across,
// `sheet` 0 the body and 1 the loose water ahead of it.
fn fall(in: VertexOutput, uv: vec2<f32>, own: vec2<f32>, t: f32, fine: vec2<f32>, sheet: f32) -> FragmentOutput {
    let d = uv.y;
    // When the water seen here left the lip.
    let q = t - sqrt(0.2 * max(d, 0.0) + 0.04);
    let x = uv.x + 0.8 * (noise(vec2<f32>(uv.x / 4.0, q * 1.4)) - 0.5) * smoothstep(0.0, 3.0, d);
    let at = vec2<f32>(x, q);
    let f = vec2<f32>(fine.x, fwidth(q));
    let gout = water(at, vec2<f32>(2.6, 0.6), f);
    let strand = water(at + vec2<f32>(17.0, 3.0), vec2<f32>(0.55, 0.45), f);
    let lumps = 0.45 * gout + 0.55 * strand;
    let broken = smoothstep(0.3, 5.0, d);
    var rgb = mix(n.fall_deep.rgb, n.fall_body.rgb, smoothstep(0.35, 0.65, gout) * broken);
    let white = smoothstep(0.58 - 0.12 * broken, 0.70 - 0.04 * broken, lumps) * smoothstep(0.1, 1.2, d);
    rgb = mix(rgb, n.fall_white.rgb, white);
    // Whole and nearly solid as it goes over, then thinner and thinner.
    var a = mix(0.93 - 0.24 * smoothstep(3.0, 28.0, d), 0.96, white);
    a *= 1.0 - 0.25 * smoothstep(6.0, 30.0, d);
    let torn = smoothstep(3.0, 32.0, d);
    a *= 1.0 - torn * (1.0 - smoothstep(0.38, 0.62, lumps));
    let side = 1.0 - abs(own.x);
    a *= smoothstep(0.0, 0.14, side + 0.5 * (strand - 0.5) * smoothstep(0.0, 2.0, d));
    // The loose water ahead begins once it has left the edge.
    a *= mix(1.0, 0.7 * smoothstep(1.5, 6.0, d) * smoothstep(0.45, 0.65, strand), step(0.5, sheet));
    // Down into the dark of the hole.
    let sunk = smoothstep(8.0, 48.0, d);
    rgb = mix(rgb, n.dark.rgb, sunk);
    a *= 1.0 - smoothstep(34.0, 58.0, d);
    if (a < 0.04) {
        discard;
    }
    return lit(in, rgb, a);
}

// The source's mouth, `uv.x` -1 to 1 across, `uv.y` 0 to 1 up: the dark of
// a hollow, ragged at its top and sides, a little of the water's light low in
// it.
fn mouth(in: VertexOutput, uv: vec2<f32>) -> FragmentOutput {
    let ragged = 0.22 * (noise(vec2<f32>(uv.x * 5.0, uv.y * 4.0)) - 0.5) + 0.12 * (noise(uv * 17.0) - 0.5);
    let r = length(vec2<f32>(uv.x * 0.96, max(uv.y - 0.35, 0.0) * 1.55)) + ragged;
    let a = 1.0 - smoothstep(0.96, 1.02, r);
    if (a < 0.04) {
        discard;
    }
    // Rock dimly seen at the sides of it, black further in.
    let deep = smoothstep(0.35, 0.95, r + 0.25 * (noise(uv * 6.0) - 0.5));
    var rgb = mix(n.mouth.rgb, n.wet.rgb * 0.45, deep);
    let low = (1.0 - smoothstep(0.2, 0.55, uv.y)) * (1.0 - smoothstep(0.3, 0.9, abs(uv.x)));
    rgb = mix(rgb, n.fall_deep.rgb * 0.35, 0.6 * low);
    return lit(in, rgb, a);
}

// The source's water: `uv` metres across and along from the mouth, `own.x` -1
// to 1 across, `own.y` how steeply it is falling here; `sheet` 0 the body and
// 1 the loose water thrown off the edges.
fn strand(in: VertexOutput, uv: vec2<f32>, own: vec2<f32>, t: f32, fine: vec2<f32>, sheet: f32) -> FragmentOutput {
    let drop = own.y;
    let q = uv.y - 6.5 * t;
    let at = vec2<f32>(uv.x + 0.5 * (noise(vec2<f32>(uv.x / 1.5, q / 3.0)) - 0.5), q);
    let gout = water(at, vec2<f32>(1.7, 2.6), fine);
    let strands = water(at + vec2<f32>(13.0, 5.0), vec2<f32>(0.45, 1.9), fine);
    let fleck = water(at + vec2<f32>(41.0, 17.0), vec2<f32>(0.24, 0.55), fine);
    let lumps = 0.35 * gout + 0.45 * strands + 0.20 * fleck;
    // It bursts from the mouth white.
    let burst = 1.0 - smoothstep(2.0, 8.0, uv.y + 4.0 * (gout - 0.5));
    let falling = max(smoothstep(0.05, 0.45, drop), burst);
    // White where it falls; on a ledge it runs green between patches of foam.
    let white = smoothstep(0.57 - 0.11 * falling, 0.69 - 0.09 * falling, lumps + 0.05 * (gout - 0.5));
    var rgb = mix(n.fall_deep.rgb, n.fall_body.rgb, smoothstep(0.3, 0.75, 0.55 * falling + gout * 0.6));
    rgb = mix(rgb, n.fall_white.rgb, max(white, 0.55 * falling * smoothstep(0.35, 0.6, strands)));
    // The shadow under each edge, seen between the strands.
    rgb = mix(rgb, n.fall_deep.rgb * 0.55, falling * (1.0 - smoothstep(0.30, 0.46, strands)));
    let side = 1.0 - abs(own.x);
    let edge = smoothstep(0.02, 0.22, side + 0.45 * (strands - 0.5) + 0.25 * (gout - 0.5));
    var a = mix(0.90, 0.98, white) * edge;
    if (sheet > 0.5) {
        rgb = n.fall_white.rgb;
        a = 0.85 * edge * falling * smoothstep(0.52, 0.66, lumps) * (1.0 - 0.5 * burst);
    }
    if (a < 0.05) {
        discard;
    }
    return lit(in, rgb, a);
}

// The boil where it meets the river: `uv` metres across and out from the foot,
// `own.x` the water's half width.
fn churn(in: VertexOutput, uv: vec2<f32>, own: vec2<f32>, t: f32, fine: vec2<f32>) -> FragmentOutput {
    let off = vec2<f32>(max(abs(uv.x) - 0.7 * own.x, 0.0), uv.y);
    let r = length(off);
    let roll = 0.5 * water(uv + vec2<f32>(1.3 * t, -2.6 * t), vec2<f32>(2.2, 2.2), fine)
        + 0.5 * water(uv + vec2<f32>(-1.9 * t, -1.1 * t), vec2<f32>(0.9, 0.9), fine);
    let boil = smoothstep(0.36, 0.60, roll + 0.22 * (1.0 - smoothstep(0.0, 4.0, r))) * (1.0 - smoothstep(2.0, 8.0, r + 7.0 * (roll - 0.5)));
    // Rings of foam riding out and away.
    let ring = water(vec2<f32>(uv.x, r - 2.2 * t), vec2<f32>(1.8, 0.7), fine);
    let rings = smoothstep(0.60, 0.72, ring) * (1.0 - smoothstep(5.0, 11.0, r)) * smoothstep(2.0, 4.0, r);
    let a = max(0.96 * boil, 0.7 * rings) * smoothstep(-2.5, -0.5, uv.y);
    if (a < 0.05) {
        discard;
    }
    return lit(in, n.foam.rgb, a);
}

// Spray standing over the foot: `uv.x` metres across, `uv.y` 0 to 1 up,
// `own.x` -1 to 1 across.
fn spray(in: VertexOutput, uv: vec2<f32>, own: vec2<f32>, t: f32) -> FragmentOutput {
    let p = vec2<f32>(uv.x, uv.y * 3.2 - 1.7 * t);
    let puff = 0.6 * noise(p * vec2<f32>(0.75, 0.9)) + 0.4 * noise(p * 2.3 + vec2<f32>(0.0, -t));
    let top = smoothstep(0.0, 0.5, 1.0 - uv.y + 0.9 * (puff - 0.6));
    let a = 0.62 * smoothstep(0.38, 0.72, puff) * top * (1.0 - smoothstep(0.55, 1.0, abs(own.x)));
    if (a < 0.05) {
        discard;
    }
    return lit(in, n.fall_white.rgb, a);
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
