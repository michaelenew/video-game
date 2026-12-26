// **A bear of pale light** (`bear.rs`): the Champion's ability. Nothing here
// is solid. It is **light added** (premultiplied, taking away less of what is
// behind than it puts in), so that it stays pale blue over sand as over sky;
// brightest where its surface turns from the eye, and streaked along its fur.
//
// `uv.x` is how much of the animal a point is (its head, forequarters and
// paws whole, nothing by the hips); `uv.y` is how far out along a tuft of fur
// it is (0 to 0.45), or 1 on an eye. The vertex colour is where the point was
// built, so that the fur stays on the animal as it moves.

#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
}

// rgb: its middle; a: how much of it there is where it is densest.
@group(2) @binding(0) var<uniform> middle: vec4<f32>;
// rgb and cover of its outline.
@group(2) @binding(1) var<uniform> outline: vec4<f32>;
// xyz: its Champion's chest. w: how much of the bear is there, 0 to 1.
@group(2) @binding(2) var<uniform> hero: vec4<f32>;
// x: seconds. yz: which way it faces along the floor.
@group(2) @binding(3) var<uniform> time: vec4<f32>;

fn hash(p: vec3<f32>) -> f32 {
    return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453);
}

fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let x00 = mix(hash(i), hash(i + vec3<f32>(1.0, 0.0, 0.0)), u.x);
    let x10 = mix(hash(i + vec3<f32>(0.0, 1.0, 0.0)), hash(i + vec3<f32>(1.0, 1.0, 0.0)), u.x);
    let x01 = mix(hash(i + vec3<f32>(0.0, 0.0, 1.0)), hash(i + vec3<f32>(1.0, 0.0, 1.0)), u.x);
    let x11 = mix(hash(i + vec3<f32>(0.0, 1.0, 1.0)), hash(i + vec3<f32>(1.0, 1.0, 1.0)), u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var dense = 1.0;
    var mark = 0.0;
    var built = vec3<f32>(0.0);
#ifdef VERTEX_UVS_A
    dense = in.uv.x;
    mark = in.uv.y;
#endif
#ifdef VERTEX_COLORS
    built = in.color.xyz;
#endif
    let eye = step(0.75, mark);
    let tip = clamp(mark / 0.45, 0.0, 1.0) * (1.0 - eye);
    let n = normalize(in.world_normal);
    let to_eye = view.world_position.xyz - in.world_position.xyz;
    let far = length(to_eye);
    let v = to_eye / max(far, 0.001);
    let turned = 1.0 - clamp(abs(dot(n, v)), 0.0, 1.0);
    let edge = smoothstep(0.35, 0.95, turned);

    // **The fur**: streaks along the way the hair lies (down and back),
    // drifting down it slowly, two sizes.
    let lie = normalize(vec3<f32>(0.0, -0.75, -0.66));
    let along = dot(built, lie);
    let over = built - lie * along;
    // Squeezed along the hair, so that a blot of noise is a streak.
    let p = over * 7.0 + lie * (along * 1.4 - time.x * 0.8);
    let coarse = noise(p);
    let fine = noise(over * 15.0 + lie * (along * 3.0 - time.x * 1.7));
    let streak = smoothstep(0.5, 0.8, coarse * 0.65 + fine * 0.35);

    // A soft light from above, so that a leg in front of a belly is a leg.
    let lit = 0.55 + 0.55 * smoothstep(-0.7, 1.0, n.y + 0.35 * n.x);
    var colour = mix(middle.rgb * lit, outline.rgb, max(edge * 0.9, streak * 0.8));
    var cover = mix(middle.a * (0.55 + 0.65 * streak), outline.a, edge);
    // Thinned away to the hips: the middle goes first, the rim lingers.
    cover *= mix(mix(0.02, 0.32, edge), 1.0, dense);
    // A tuft goes out to nothing.
    colour = mix(colour, outline.rgb, tip * 0.6);
    cover *= 1.0 - tip * 0.8;
    colour = mix(colour, vec3<f32>(1.6, 1.8, 2.0), eye);
    cover = max(cover, eye * 0.95);

    // **Its Champion stays clear**: what passes close by him on the screen and
    // nearer than him is all but gone, its rim left.
    let to_him = hero.xyz - view.world_position.xyz;
    let him = length(to_him);
    // How far from his chest the line of sight to this point passes.
    let past = length(to_him - v * dot(to_him, v));
    let nearer = 1.0 - smoothstep(him - 1.0, him + 1.0, far);
    let over_him = (1.0 - smoothstep(1.0, 2.8, past)) * nearer;
    // **From behind him** -- the player's own camera, and no other -- all of
    // it that is not well out in front of him is emptied, its rim left, but
    // for the head and shoulders standing clear over his head. From the side
    // and the front it is whole.
    let over_head = smoothstep(1.0, 2.2, in.world_position.y - hero.y) * dense;
    let flat_way = normalize(vec2<f32>(to_him.x, to_him.z) + vec2<f32>(0.0001, 0.0));
    let behind = smoothstep(0.3, 0.8, dot(flat_way, time.yz));
    let ahead = smoothstep(1.5, 3.5, dot(in.world_position.xz - hero.xz, time.yz));
    let between = behind * (1.0 - ahead);
    cover *= 1.0 - between * mix(0.93, 0.35, edge) * (1.0 - 0.35 * over_head);
    cover *= 1.0 - over_him * (1.0 - over_head) * mix(0.8, 0.35, edge);
    // And nothing fills the lens.
    cover *= smoothstep(0.4, 2.2, far) * hero.w;
    cover = clamp(cover, 0.0, 1.0);

    var out: FragmentOutput;
    // Premultiplied: all of its colour, and only part of what is behind taken.
    out.color = vec4<f32>(colour * cover, cover * 0.8);
    return out;
}
