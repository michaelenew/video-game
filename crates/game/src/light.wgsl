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
// - **The climb's lights** (`climblight.rs`, `look.x` 2): each vertex says which
//   of five it is in the whole part of `uv_b.x` (its own phase is the rest): a
//   glow on a surface, a mote rising, light streaming down, or a rest's mark.
//   A vertex with a size in its normal is a speck: its four corners are one
//   point, pushed apart on the screen, never smaller than its least pixels, so
//   a light far off can still be counted. The tag carries a level with the
//   frame (the top byte): how awake a slab is, or which state a rest is in.
//
// **All run on the simulation's frame**: the mesh's tag (`MeshTag`, `lightwell::clock`).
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

// x: 0 a beam, 1 a glint, 2 the climb's. y: the facing exponent. z: the share left between beams.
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
// (`waves.w`). At the bank the same fleck can span metres. Bound both axes
// by the height of the picture so it stays a thin reflection up close.
@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
    var clip = position_world_to_clip(world.xyz);
    out.world_position = world;
#ifdef VERTEX_COLORS
    out.color = vertex.color;
#endif
#ifdef VERTEX_UVS_A
#ifdef VERTEX_UVS_B
#ifdef VERTEX_NORMALS
    if (look.x > 1.5) {
        let scale = length(world_from_local[0].xyz);
        let t = f32(mesh_functions::get_tag(vertex.instance_index) & 0xffffffu) / 60.0;
        // A mote rises from where it was laid and starts again.
        if (floor(vertex.uv_b.x) == 1.0) {
            let life = fract(fract(vertex.uv_b.x) + t * mote_rate(vertex.uv_b.x));
            let up = world + vec4<f32>(0.0, life * vertex.uv_b.y * scale, 0.0, 0.0);
            clip = position_world_to_clip(up.xyz);
        }
        // The shaft over the next rest: stood up from its foot, turned to the
        // eye, and taller, wider on the ground the further off it is seen, so
        // that it is three pixels across from the far side of the pit.
        if (floor(vertex.uv_b.x) == 5.0) {
            let eye = view.world_position.xyz - world.xyz;
            let far = length(eye);
            let focal = view.clip_from_view[1][1] * view.viewport.w * 0.5;
            let half = scale * max(0.3, 2.6 * far / focal);
            let tall = scale * clamp(far * 0.16, 12.0, 80.0);
            let side = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), eye));
            let at = world.xyz + side * half * vertex.uv.x + vec3<f32>(0.0, tall * vertex.uv.y, 0.0);
            clip = position_world_to_clip(at);
            out.world_position = vec4<f32>(at, 1.0);
        }
        // A thread along a segment of the way come: its local z, widened
        // square to the eye, never under a pixel and a half.
        if (floor(vertex.uv_b.x) == 6.0) {
            let along = world_from_local[2].xyz;
            let eye = view.world_position.xyz - world.xyz;
            let focal = view.clip_from_view[1][1] * view.viewport.w * 0.5;
            let half = max(0.05, 1.3 * length(eye) / focal);
            let side = normalize(cross(along, eye) + vec3<f32>(1e-5, 0.0, 0.0));
            let at = world.xyz + side * half * vertex.uv.x;
            clip = position_world_to_clip(at);
            out.world_position = vec4<f32>(at, 1.0);
        }
        // A speck: the normal is (metres, least pixels, metres toward the eye).
        if (vertex.normal.x > 0.0) {
            if (vertex.normal.z > 0.0) {
                // Further off, further: past the stones beside it.
                let eye = view.world_position.xyz - world.xyz;
                let toward = max(vertex.normal.z, length(eye) * 0.035 - 2.0);
                clip = position_world_to_clip(world.xyz + normalize(eye) * toward);
            }
            let focal = view.clip_from_view[1][1] * view.viewport.w * 0.5;
            // Sized by the mesh's y alone, so that drawing a cloud of them
            // wide does not swell each; and never more than a part of the
            // screen's height.
            let own = length(world_from_local[1].xyz);
            let size = min(own * max(vertex.normal.x * focal / max(clip.w, 0.1), vertex.normal.y), 0.17 * view.viewport.w);
#ifdef VERTEX_COLORS
            // **Nothing here may cover the eye**: gone as the eye comes into
            // it, whole three metres outside.
            let reach = own * vertex.normal.x;
            out.color.a = out.color.a * smoothstep(reach, reach + 3.0, distance(view.world_position.xyz, world.xyz));
#endif
            let ndc = vec2<f32>(2.0 / view.viewport.z, 2.0 / view.viewport.w);
            clip = vec4<f32>(clip.xy + vertex.uv * size * ndc * clip.w, clip.zw);
        }
    } else
#endif
    if (look.x > 0.5) {
        // Sized by the mesh's own scale too, so a primer (a speck at the
        // origin, `warm`) is a speck and not a flash of every fleck at once.
        let scale = length(world_from_local[0].xyz);
        let focal = view.clip_from_view[1][1] * view.viewport.w * 0.5;
        let projected = vertex.uv_b.y * focal / max(clip.w, 0.1);
        let half_length = clamp(projected, waves.w, max(waves.w, 0.022 * view.viewport.w));
        let long = scale * half_length;
        let thick = scale * max(1.2, min(half_length * waves.z, 0.0035 * view.viewport.w));
        let ndc = vec2<f32>(2.0 / view.viewport.z, 2.0 / view.viewport.w);
        clip = vec4<f32>(clip.xy + vec2<f32>(vertex.uv.x * long, vertex.uv.y * thick) * ndc * clip.w, clip.zw);
    }
#endif
#endif
    out.position = clip;
#ifdef VERTEX_UVS_A
    out.uv = vertex.uv;
#endif
#ifdef VERTEX_UVS_B
    out.uv_b = vertex.uv_b;
#endif
#ifdef VERTEX_NORMALS
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex.instance_index);
#endif
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = vertex.instance_index;
#endif
    return out;
}

// Lives a second of a mote, each its own.
fn mote_rate(own: f32) -> f32 {
    return 0.20 + 0.10 * fract(fract(own) * 13.7);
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
    let tag = mesh_functions::get_tag(in.instance_index);
    let t = f32(tag & 0xffffffu) / 60.0;
    let level = f32(tag >> 24u) / 255.0;

    var a = 0.0;
    if (look.x > 1.5) {
        // A whole number interpolated can come out a hair under itself, so it
        // is read with room to spare (a phase is under 0.98).
        let sort = floor(own.x + 0.01);
        let phase = max(own.x - sort, 0.0);
        // A speck's soft round shape. A surface's corners carry nought, so it
        // is one all over (the streaming ribbons, sort 2, have their own).
        let shape = pow(clamp(1.0 - dot(uv, uv), 0.0, 1.0), 1.5);
        if (sort == 0.0) {
            // A glow: its own share of it while it waits, breathing slowly;
            // the whole when awake.
            let breath = 0.75 + 0.35 * sin(t * 1.4 + phase * TAU);
            a = strength * shape * mix(own.y * breath, 1.0, level);
        } else if (sort == 1.0) {
            let life = fract(phase + t * mote_rate(own.x));
            // Motes are a near thing: from far they would be white squares
            // brighter than any rest.
            let far = 1.0 - smoothstep(45.0, 110.0, distance(view.world_position.xyz, in.world_position.xyz));
            a = strength * far * shape * pow(clamp(sin(life * 3.14159265), 0.0, 1.0), 0.6) * (0.75 + 0.25 * level);
        } else if (sort == 2.0) {
            // Light streaming down: dashes that run from the slab to their end.
            let run = 0.5 + 0.5 * sin(TAU * (uv.y * own.y - t * 1.9 + phase));
            let side = clamp(1.0 - uv.x * uv.x, 0.0, 1.0);
            a = strength * level * side * (0.2 + 0.8 * run * run * run) * (1.0 - uv.y);
        } else if (sort == 4.0) {
            a = strength * shape;
        } else if (sort == 7.0) {
            // A row's light: bright in its turn, along the row, a whole run
            // every second and a half.
            let turn = 0.5 + 0.5 * cos(TAU * (t / 1.5 - phase));
            a = strength * shape * (0.12 + 0.88 * pow(turn, 6.0));
        } else if (sort == 6.0) {
            // The way come: fading with its age, which is its level.
            a = strength * level * clamp(1.0 - abs(uv.x), 0.0, 1.0);
        } else if (sort == 5.0) {
            // The shaft: a bright thread in a soft width, fading up, fuller
            // from far off; only over the next rest.
            if (abs(level * 2.0 - own.y) < 0.5) {
                let near = distance(view.world_position.xyz, in.world_position.xyz);
                let across = clamp(1.0 - abs(uv.x), 0.0, 1.0);
                let up = 1.0 - smoothstep(0.55, 1.0, uv.y);
                let breath = 0.85 + 0.15 * sin(t * 2.3);
                a = strength * mix(0.4, 1.0, smoothstep(10.0, 150.0, near)) * mix(across, 1.0, smoothstep(100.0, 400.0, near) * 0.5) * up * breath;
                let distant = smoothstep(100.0, 450.0, near);
                tint = mix(tint, vec3<f32>(1.0), (0.3 - 0.15 * distant) * across * across) * (1.0 + 1.6 * distant);
            }
        } else {
            // A rest's mark, shown only in its state: 0 unreached, 1 next,
            // 2 lit (the level: 0, a half, the whole).
            if (abs(level * 2.0 - own.y) < 0.5) {
                a = strength * shape;
                if (own.y == 1.0) {
                    a *= 0.62 + 0.38 * sin(t * 2.3);
                }
            }
        }
        // And every surface of it gives way to an eye near it: a pool, a
        // shaft or a blade of the streak that the camera stands in is not there.
        a *= look.w * smoothstep(1.0, 3.2, distance(view.world_position.xyz, in.world_position.xyz));
    } else if (look.x < 0.5) {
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
        // Fade the camera-facing fleck as the eye crosses the water.
        let near = smoothstep(1.0, 8.0, distance(view.world_position.xyz, in.world_position.xyz));
        a = strength * shape * flash * near;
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
