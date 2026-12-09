// The sparks (vignette.js sparks): three's round points, size 0.15 sized by depth (0.15 · half the view's height / depth pixels: 0.075 of the clip's half-height
// at any depth, whatever the field of view), here quads turned to the screen, a disc of each one's colour.
import bevy_pbr::render::{mesh_view_bindings::view, view_transformations::position_world_to_clip};

struct In { @location(0) position: vec3<f32>, @location(2) uv: vec2<f32>, @location(5) color: vec4<f32> }
struct Out { @builtin(position) clip: vec4<f32>, @location(0) c: vec2<f32>, @location(1) color: vec4<f32> }

@vertex
fn vertex(v: In) -> Out {
    var out: Out;
    out.clip = position_world_to_clip(v.position);
    out.clip = vec4(out.clip.xy + (v.uv * 2. - 1.) * 0.075 * vec2(view.viewport.w / view.viewport.z, 1.), out.clip.zw);
    out.c = v.uv;
    out.color = v.color;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let d = in.c - 0.5;
    if dot(d, d) > 0.25 { discard; }
    return vec4(in.color.rgb, 1.);
}
