// The mountain's gusts (vignette.js wind): each dash slides east at 26 m/s, bobbing, wrapped in a 60 × 14 × 60 m box round the eye; bright in its middle, faded at its ends.
import bevy_pbr::render::{mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};

struct Traits { amount: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> traits: Traits;

struct In { @location(0) position: vec3<f32>, @location(1) base: vec3<f32>, @location(2) uv: vec2<f32> }
struct Out { @builtin(position) clip: vec4<f32>, @location(0) u: f32 }

@vertex
fn vertex(v: In) -> Out {
    let t = globals.time; let eye = view.world_position;
    var b = v.base; b.x += t * 26.; b.y += sin(t * 3. + v.base.z) * 0.4;
    let box = vec3(60., 14., 60.); let half = vec3(30., 4., 30.);
    let q = b - eye + half; b = q - box * floor(q / box) - half + eye; // GLSL's mod
    var out: Out;
    out.clip = position_world_to_clip(b + v.position);
    out.u = v.uv.x;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    return vec4(1., 1., 1., 0.75 * traits.amount.x * in.u * (1. - in.u) * 4.);
}
