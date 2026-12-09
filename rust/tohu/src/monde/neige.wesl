// The snow (vignette.js flakes): each flake falls and sways on its own, some blow along the ground; all wrap in a 50 m box round the eye.
// three draws them as points; here each is a quad, turned to the screen and sized in pixels as gl_PointSize, a white disc.
import bevy_pbr::render::{mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};

struct Neige { amount: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> neige: Neige;

struct In { @location(0) position: vec3<f32>, @location(2) uv: vec2<f32> }
struct Out { @builtin(position) clip: vec4<f32>, @location(0) c: vec2<f32>, @location(1) on: f32 }

@vertex
fn vertex(v: In) -> Out {
    let t = globals.time; let eye = view.world_position; let o = v.position;
    var p = o;
    let low = step(fract(p.x * 5.3), 0.12); // some blow along the ground instead of falling
    p.y -= t * (1.1 + fract(p.x * 7.13) * 0.7) * (1. - low);
    p.x += t * (2.5 + low * 6.) + 4. * sin(t * 0.35); // the wind, eastward, in gusts
    p = vec3(p.x + sin(t * 0.9 + p.z) * 0.5, p.y, p.z + cos(t * 0.7 + p.x) * 0.5);
    let q = p - eye + 25.; p = q - 50. * floor(q / 50.) - 25. + eye; // GLSL's mod
    if low > 0.5 { p.y = eye.y - 1.6 + fract(o.y * 1.7) * 0.7 + 0.2 * sin(t * 2. + o.z); } // shortcut: the feet 1.6 m under the eye, till the game has a walker
    var out: Out;
    out.clip = position_world_to_clip(p);
    let px = min(70. / out.clip.w, 7.); // gl_PointSize: 70 / the view depth, at most 7 px
    // shortcut: pixels of a 720-line view (the JS at pixel ratio 1, the laptop's window), so a Retina screen's flakes are not halved
    out.clip = vec4(out.clip.xy + (v.uv * 2. - 1.) * px / 720. * vec2(view.viewport.w / view.viewport.z, 1.) * out.clip.w, out.clip.zw);
    out.c = v.uv;
    out.on = step(fract(o.y * 3.7), neige.amount.x);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let d = in.c - 0.5;
    if dot(d, d) > 0.25 || in.on < 0.5 { discard; }
    return vec4(1., 1., 1., 0.9);
}
