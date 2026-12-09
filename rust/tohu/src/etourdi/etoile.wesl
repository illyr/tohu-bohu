// One of the stunned walker's stars (etourdi/mod.rs): a quad laid on the screen at its centre, turned and sized in pixels, its picture times its opacity.
// No tonemapping here: the page's stars are drawn over the 3D, not mapped with it.
struct Etoile { at: vec4<f32>, c: vec4<f32> } // at: centre (clip), half size (clip x, y); c: cos, sin of its turn, opacity
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> e: Etoile;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var smp: sampler;

struct In { @location(2) uv: vec2<f32> }
struct Out { @builtin(position) clip: vec4<f32>, @location(0) uv: vec2<f32> }

@vertex
fn vertex(v: In) -> Out {
    var out: Out;
    let p = vec2(v.uv.x * 2. - 1., 1. - v.uv.y * 2.);
    let q = vec2(p.x * e.c.x - p.y * e.c.y, p.x * e.c.y + p.y * e.c.x); // turned in pixels (square), then to clip units
    out.clip = vec4(e.at.xy + q * e.at.zw, 1., 1.); // on the near plane (reversed depth: in front of all)
    out.uv = v.uv;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let t = textureSample(tex, smp, in.uv);
    if t.a * e.c.z <= 0. { discard; }
    return vec4(t.rgb, t.a * e.c.z);
}
