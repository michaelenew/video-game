// **A bear of pale light** (`bear.rs`): the Champion's ability. Nothing here
// is solid: pale blue you see through, brightest where its surface turns away
// from the eye, so that its outline is drawn and its middle is not.
//
// `uv.x` is how high over the bear's own feet a point was built, so its legs
// thin into mist; `uv.y` is 1 on its eyes, which burn white.

#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_functions::main_pass_post_lighting_processing,
    pbr_types::pbr_input_new,
}

// rgb: its middle; a: how much of the picture behind it the middle covers.
@group(2) @binding(0) var<uniform> middle: vec4<f32>;
// rgb and cover of its outline.
@group(2) @binding(1) var<uniform> outline: vec4<f32>;
// xyz: its Champion's chest. w: how much of the bear is there, 0 to 1.
@group(2) @binding(2) var<uniform> hero: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var height = 3.0;
    var eye_of_it = 0.0;
#ifdef VERTEX_UVS_A
    height = in.uv.x;
    eye_of_it = in.uv.y;
#endif
    let n = normalize(in.world_normal);
    let to_eye = view.world_position.xyz - in.world_position.xyz;
    let far = length(to_eye);
    let v = to_eye / max(far, 0.001);
    let turned = 1.0 - clamp(abs(dot(n, v)), 0.0, 1.0);
    let edge = smoothstep(0.25, 0.95, turned);
    // A soft light from above, so that a leg in front of a belly is a leg.
    let lit = 0.55 + 0.55 * smoothstep(-0.7, 1.0, n.y + 0.35 * n.x);
    var colour = mix(middle.rgb * lit, outline.rgb, edge);
    var cover = mix(middle.a, outline.a, edge);
    // Its feet are mist.
    cover *= mix(0.5, 1.0, smoothstep(0.0, 1.4, height));
    colour = mix(colour, outline.rgb * 1.3, step(0.5, eye_of_it));
    cover = max(cover, step(0.5, eye_of_it) * 0.95);
    // **Between the eye and its Champion it gets out of the way**: what is
    // nearer than him is mostly outline, so that he is seen through it.
    let him = length(hero.xyz - view.world_position.xyz);
    let ahead = smoothstep(him - 1.2, him + 0.6, far);
    cover *= mix(mix(0.42, 0.8, edge), 1.0, ahead);
    // Thinned, it is bluer, or the ground through it turns it grey.
    colour *= mix(vec3<f32>(0.6, 0.85, 1.25), vec3<f32>(1.0), ahead);
    // And nothing fills the lens.
    cover *= smoothstep(0.4, 2.2, far);

    var pbr_input = pbr_input_new();
    pbr_input.world_position = in.world_position;
    pbr_input.frag_coord = in.position;
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(
        pbr_input,
        vec4<f32>(colour, clamp(cover * hero.w, 0.0, 1.0)),
    );
    return out;
}
