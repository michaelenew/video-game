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
    day: vec4<f32>,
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
    var reach = 1.0;
#ifdef VERTEX_COLORS
    reach = in.color.g;
#endif
    if (own.y > 1.5) {
        let look = view.world_position.xyz - in.world_position.xyz;
        let steep = smoothstep(0.03, 0.22, abs(look.y) / length(look));
        return lit(in, n.white.rgb, rings(uv, own.x, reach, now, steep));
    }
    let rope = step(0.5, own.y);
    let d = uv.y;
    let q = now - time_to_fall(d, mix(n.water.y, n.water.z, rope));
    // Each sheet its own water.
    let along = vec2<f32>(uv.x + 71.3 * rope, q + 13.7 * rope);
    let fine = vec2<f32>(fwidth(uv.x), fwidth(q));
    // It does not fall in straight lines: pushed sideways by what left with it.
    let u = along.x
        + 2.4 * (noise(vec2<f32>(along.x / 9.0, along.y / 1.3)) - 0.5)
        + 0.7 * (noise(vec2<f32>(along.x / 2.3 + 31.0, along.y / 0.35)) - 0.5);
    let at = vec2<f32>(u, along.y);
    // Gouts, ropes and threads, each longer the further it has fallen.
    let gout = water(at, vec2<f32>(5.0, 0.85), fine);
    let strand = water(at + vec2<f32>(17.0, 3.1), vec2<f32>(1.3, 0.36), fine);
    let thread = water(at + vec2<f32>(53.0, 9.7), vec2<f32>(0.45, 0.14), fine);
    let side = 1.0 - abs(own.x);
    let height = all - d;
    // Torn along its fall: long pointed slits of three sizes, nearly none
    // under the lip, more of them low down and at the sides.
    let torn = smoothstep(26.0, 110.0, d) * (0.75 + 0.25 * smoothstep(100.0, 180.0, d))
        + 0.55 * smoothstep(0.55, 0.15, side) * smoothstep(15.0, 45.0, d);
    // A ragged edge to every one of them.
    let rag = vec2<f32>(0.9 * (noise(vec2<f32>(along.x / 0.7, along.y / 0.11)) - 0.5), 0.0);
    let cut = at + rag * 0.6;
    var hole = slits(cut, vec2<f32>(4.6, 1.3), 0.55 * torn, fine, 0u);
    hole = max(hole, slits(cut + vec2<f32>(1.9, 0.37), vec2<f32>(2.3, 0.62), 0.75 * torn, fine, 1u));
    hole = max(hole, slits(cut + vec2<f32>(0.6, 0.11), vec2<f32>(1.0, 0.31), 0.85 * torn, fine, 2u));
    // Broken water is white: more of it the further it has fallen.
    let broken = smoothstep(14.0, 40.0, d);
    let lumps = 0.40 * gout + 0.38 * strand + 0.22 * thread;
    // Whole for the first metres off the lip: no blots, only long fine lines.
    let whole = 1.0 - smoothstep(12.0, 26.0, d);
    let line = water(vec2<f32>(along.x + 0.35 * u, along.y), vec2<f32>(0.55, 1.9), fine);
    var white = smoothstep(0.54 - 0.11 * broken, 0.66 - 0.08 * broken, lumps) * (1.0 - whole);
    white = max(white, whole * 0.75 * smoothstep(0.58, 0.74, line));
    // The sheet behind the white: blue-green, seen through, blue in its folds.
    let fold = smoothstep(0.38, 0.62, 0.6 * gout + 0.4 * strand);
    var rgb = mix(n.deep.rgb, n.body.rgb, fold * broken);
    // Warm where the day down the hole strikes: the top, and the side the
    // hole reaches further on.
    let day = max(smoothstep(12.0, 30.0, d) * (1.0 - smoothstep(55.0, 120.0, d)), 0.85 * smoothstep(0.1, -0.8, own.x));
    rgb = mix(rgb, mix(n.white.rgb, n.day.rgb, day), white);
    let sheet = mix(0.88, 0.50 + 0.22 * fold, broken);
    var a = mix(mix(sheet, 0.80, whole), 0.97, white);
    if (rope > 0.5) {
        // The ropes: only the white, sparser.
        rgb = mix(n.white.rgb, n.day.rgb, day);
        a = 0.9 * smoothstep(0.54, 0.68, lumps) * smoothstep(15.0, 40.0, d);
    }
    a *= 1.0 - 0.96 * hole;
    // **Each strand ends at a height of its own**: some reach the water whole,
    // some are gone to spray twenty metres up.
    let gone = 30.0 * smoothstep(0.32, 0.72, water(vec2<f32>(u + 3.7, along.y), vec2<f32>(2.4, 0.9), fine))
        + 9.0 * (noise(vec2<f32>(u / 0.7, along.y / 0.16)) - 0.45);
    let last = height - gone;
    a *= smoothstep(-3.0, 9.0, last + 16.0 * (lumps - 0.5)) * smoothstep(0.0, 1.5 + 2.0 * thread, height);
    // Its sides: torn by what is falling there, so the outline runs.
    let ragged = water(at + vec2<f32>(5.0, 41.0), vec2<f32>(2.6, 0.45), fine) - 0.5;
    a *= smoothstep(0.0, 0.1, side) * smoothstep(0.12, 0.30, side + 1.2 * ragged + 0.5 * (strand - 0.5));
    // The ropes' last metres are spray: small torn puffs thrown up and out that
    // fall back.
    if (rope > 0.5 && height < 20.0) {
        let spray = puffs(vec2<f32>(uv.x, height), now, fine.x);
        let cover = spray.x * smoothstep(0.0, 0.3, side);
        // Blue in the shade, white only where the day strikes its upper side.
        let white = mix(n.body.rgb, mix(n.white.rgb, n.day.rgb, day), spray.y);
        rgb = mix(rgb, white, clamp(cover * 3.0, 0.0, 1.0));
        a = max(a, cover);
    }
    // Far off the thrown drops are too small to see: what is left of them is
    // the white of water striking water, a churning bank low over the foot.
    let off = distance(view.world_position.xyz, in.world_position.xyz);
    if (rope > 0.5 && height < 28.0 && off > 60.0) {
        let churn = 0.6 * noise(vec2<f32>(uv.x / 6.0 + 1.3 * now, height / 5.0 - 1.7 * now))
            + 0.4 * noise(vec2<f32>(uv.x / 2.5 - 2.1 * now, height / 2.5 - 3.0 * now));
        let bank = (1.0 - smoothstep(2.0, 24.0, height + 22.0 * (churn - 0.5)))
            * smoothstep(60.0, 220.0, off) * smoothstep(0.0, 0.5, side);
        rgb = mix(rgb, mix(n.white.rgb, n.day.rgb, day), clamp(bank * 2.0, 0.0, 1.0));
        a = max(a, 0.85 * bank);
    }
    // **Near the eye it is threads**, narrow and broken, with the world behind
    // in its own colours between them, and nothing at all on the eye itself:
    // never a wall, never a grey wash.
    let away = distance(view.world_position.xyz, in.world_position.xyz);
    let near = 1.0 - smoothstep(10.0, 30.0, away);
    if (near > 0.0) {
        let line = water(at + vec2<f32>(7.0, 11.0), vec2<f32>(0.55, 0.22), fine);
        let run = water(at + vec2<f32>(29.0, 5.0), vec2<f32>(2.0, 0.55), fine);
        let threads = smoothstep(0.60, 0.72, line) * smoothstep(0.38, 0.60, run);
        a *= mix(1.0, threads, smoothstep(0.0, 0.85, near));
        rgb = mix(rgb, n.white.rgb, near * 0.8);
        a *= smoothstep(1.0, 3.5, away);
    }
    return lit(in, rgb, a);
}

// Spray thrown up where the strands break: in each two metres along the lip
// three small puffs, each living about a second and thrown again, up and aside,
// and falling back. `at` is along the lip and above the water, metres. How much
// of it covers this point, and how much the day lights that.
fn puffs(at: vec2<f32>, now: f32, fine: f32) -> vec2<f32> {
    let column = i32(floor(at.x / 2.0));
    var most = vec2<f32>(0.0);
    for (var k = 0; k < 9; k = k + 1) {
        let id = vec2<i32>(column + k / 3 - 1, 4001 + k % 3);
        let r = vec3<f32>(hash(id), hash(id + vec2<i32>(131, 7)), hash(id + vec2<i32>(17, 911)));
        let life = 0.8 + 0.8 * r.x;
        let turns = now / life + r.z;
        let age = fract(turns);
        let t = age * life;
        // Each throw its own place and its own way.
        let again = vec2<i32>(i32(floor(turns)), id.x * 3 + id.y);
        let luck = vec3<f32>(hash(again), hash(again + vec2<i32>(5, 3)), hash(again + vec2<i32>(41, 19)));
        let up = 4.0 + 6.0 * luck.z;
        let aside = 2.0 * (luck.y - 0.5);
        let centre = vec2<f32>((f32(id.x) + luck.x) * 2.0 + aside * t, 13.0 * r.y * r.y + up * t - 4.9 * t * t);
        // Drawn out along its flight.
        let flight = vec2<f32>(aside, up - 9.8 * t);
        let way = flight / max(length(flight), 0.01);
        let away = at - centre;
        let size = 0.16 + 0.28 * luck.y;
        let long = 1.6 + 0.3 * length(flight);
        let off = vec2<f32>(dot(away, vec2<f32>(-way.y, way.x)), dot(away, way) / long) / size;
        let far = dot(off, off);
        if (far < 1.0) {
            let grain = noise(off * vec2<f32>(2.6, 3.4) + vec2<f32>(r.z * 90.0, r.x * 90.0 + age * 3.0));
            let torn = smoothstep(0.0, 0.8, (1.0 - far) - 1.5 * (grain - 0.4));
            let cover = torn * (0.62 - 0.4 * age) * smoothstep(0.0, 0.12, age);
            if (cover > most.x) {
                most = vec2<f32>(cover, smoothstep(-0.7, 0.7, away.y / size + luck.x - 0.5));
            }
        }
    }
    return vec2<f32>(most.x * clamp(1.5 - fine, 0.3, 1.0), most.y);
}

// One size of tear. A cell `size` (metres of the lip, seconds of falling) may
// hold one slit, pointed at both ends and bowed, wholly inside it; each column
// of cells is slid its own way along. 1 inside a slit.
fn slits(at: vec2<f32>, size: vec2<f32>, many: f32, fine: vec2<f32>, seed: u32) -> f32 {
    let x = at.x / size.x;
    let column = i32(floor(x));
    let y = at.y / size.y + hash(vec2<i32>(column, 977 + i32(seed)));
    let cell = vec2<i32>(column + i32(seed) * 1013, i32(floor(y)));
    if (hash(cell) > many) {
        return 0.0;
    }
    let r = vec2<f32>(hash(cell + vec2<i32>(311, 17)), hash(cell + vec2<i32>(71, 523)));
    let p = vec2<f32>(fract(x), fract(y)) - 0.5;
    let long = 0.30 + 0.19 * r.x;
    let t = (p.y - (r.y - 0.5) * (0.98 - 2.0 * long)) / long;
    let end = max(1.0 - t * t, 0.0);
    let wide = (0.11 + 0.17 * r.y) * end * sqrt(end);
    let off = abs(p.x - (r.x - 0.5) * 0.3 - (r.y - 0.5) * 0.25 * t * t);
    let soft = max(fine.x / size.x, 0.02);
    // Too small for the picture to hold: a thinning, and no sparkle.
    let keep = clamp(1.6 - 2.5 * soft, 0.0, 1.0);
    return keep * (1.0 - smoothstep(wide - soft, wide + soft, off)) * step(0.001, end);
}

// The water round the foot: a boil where it lands, and rings going out from it.
fn rings(at: vec2<f32>, half: f32, reach: f32, now: f32, steep: f32) -> f32 {
    let fine = fwidth(at);
    let off = vec2<f32>(max(abs(at.x) - 0.7 * half, 0.0), at.y - 2.0);
    let r = length(off);
    // Round the foot, and out from it.
    let round = atan2(at.x, at.y + half) * (half + 8.0);
    let out = r - 5.0 * now;
    let wave = 0.65 * water(vec2<f32>(round, out), vec2<f32>(5.0, 2.4), fine)
        + 0.35 * water(vec2<f32>(round + 19.0, out), vec2<f32>(2.5, 1.0), fine);
    let ring = smoothstep(0.55, 0.70, wave) * (1.0 - smoothstep(0.35 * reach, reach, r));
    let churn = 0.5 * water(at + vec2<f32>(2.0 * now, -3.1 * now), vec2<f32>(3.2, 3.2), fine)
        + 0.5 * water(at + vec2<f32>(-2.7 * now, -1.3 * now), vec2<f32>(1.5, 1.5), fine);
    let boil = smoothstep(0.34, 0.66, churn) * (1.0 - smoothstep(4.0, 15.0, r + 9.0 * (churn - 0.5)));
    // Nothing at the mesh's own edges.
    let edge = 1.0 - smoothstep(0.8, 1.0, abs(at.x) / (half + reach));
    return max(0.6 * steep * ring, 0.95 * boil) * edge * smoothstep(-4.0, 0.0, at.y);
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
