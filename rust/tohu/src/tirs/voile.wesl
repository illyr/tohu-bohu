// The walker's wounds at the screen's edge (vignette.js flash, frost, scald): CSS radial-gradient(ellipse at center, transparent r0, colour) each,
// the farthest corner at 1; laid red, then rime, then the burn, then the stun's gold on top, as the page stacks its four veils.
struct Voile { c: array<vec4<f32>, 4>, r0: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> voile: Voile;

struct In { @location(2) uv: vec2<f32> }
struct Out { @builtin(position) clip: vec4<f32>, @location(0) uv: vec2<f32> }

@vertex
fn vertex(v: In) -> Out {
    var out: Out;
    out.clip = vec4(v.uv.x * 2. - 1., 1. - v.uv.y * 2., 1., 1.); // the whole screen, on the near plane (reversed depth: in front of all)
    out.uv = v.uv;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let r = length(in.uv - 0.5) * 1.41421356;
    var rgb = vec3(0.);
    var a = 0.;
    for (var k = 0; k < 4; k++) {
        let c = voile.c[k];
        let w = c.a * clamp((r - voile.r0[k]) / (1. - voile.r0[k]), 0., 1.);
        rgb = (rgb * a * (1. - w) + c.rgb * w) / max(a + w * (1. - a), 1e-4);
        a = a + w * (1. - a);
    }
    if a <= 0. { discard; }
    return vec4(rgb, a);
}
