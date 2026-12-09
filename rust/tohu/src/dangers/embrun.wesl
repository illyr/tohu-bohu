// The waves' spray (kit.surf burst): each point flung up from the cliff when its wave breaks, or a few blown off the crest while it rolls in.
// three's points as screen quads (local.yz the corner), sized for a 720-line view as the snow's.
import bevy_pbr::render::{mesh_view_bindings::{view, globals}, view_transformations::{position_world_to_clip, position_world_to_view}};

struct Embrun { fog: vec4<f32>, fog_range: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> embrun: Embrun;

struct In { @location(0) position: vec3<f32>, @location(1) spot: vec4<f32>, @location(2) wave: vec2<f32>, @location(3) local: vec3<f32> }
struct Out { @builtin(position) clip: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) a: f32, @location(2) w: vec3<f32> }

fn lin(c: vec3<f32>) -> vec3<f32> { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(vec3(0.04045), c)); }
fn height(u: f32, c: f32, hm: f32, k: f32, wx: f32) -> f32 {
    let t = globals.time;
    return hm * (0.15 + 0.85 * pow(u, 1.5)) * (1. - smoothstep(0.68, 0.74, c)) * (1. - pow(k, 4.)) * (0.9 + 0.07 * sin(k * 4. + wx * 20. + t * 0.3) + 0.03 * sin(k * 17. + wx * 9.));
}

@vertex
fn vertex(v: In) -> Out {
    let time = globals.time; let seed = v.local.x;
    let per = 45. + v.wave.x * 20.; let c = fract(time / per + v.wave.x * 7.); let u = clamp(c / 0.7, 0., 1.);
    let hm = max(v.wave.y - v.position.y, 6.) + 4. + v.wave.x * 6.; let hw = 30. + v.wave.x * 20.;
    let dir = v.spot.zw; let side = vec2(-dir.y, dir.x);
    let t = (c - 0.68 - seed * 0.05) / 0.27;
    var p = v.position; var a = 0.; var s = 1.;
    if t > 0. && t < 1. {
        let peak = (v.wave.y - v.position.y) * 0.5 + hm * (0.2 + fract(seed * 7.7) * 0.4);
        p.y += peak * sin(3.14159265 * pow(t, 0.55));
        let xz = v.spot.xy + dir * (0.8 + fract(seed * 13.1) * 6. - t * 4.5 * fract(seed * 5.3)) + side * (fract(seed * 29.7) - 0.5) * 2. * hw * (0.7 + t * 0.6);
        p = vec3(xz.x, p.y, xz.y);
        a = (1. - t) * min(1., t * 10.) * 0.85;
    } else if c < 0.68 && seed < 0.35 {
        let k = fract(seed * 29.7) * 1.6 - 0.8; let h = height(u, c, hm, k, v.wave.x); let sc = 0.7 + h * 0.25;
        let f = fract(time * 0.35 + seed * 17.);
        let crest = v.spot.xy + dir * (mix(120., 2., u) + 1.4 * sc + f * 9.) + side * k * hw;
        p = vec3(crest.x, v.position.y + h * 0.97 + f * 2.5, crest.y);
        a = (1. - f) * min(1., f * 6.) * 0.55 * smoothstep(0.3, 0.7, u);
        s = 0.35;
    }
    var out: Out;
    out.clip = position_world_to_clip(p);
    let px = select(0., min(256., s * (3000. + seed * 6000.) * (0.6 + max(t, 0.)) / -position_world_to_view(p).z), a > 0.);
    out.clip = vec4(out.clip.xy + (v.local.yz * 2. - 1.) * px / 720. * vec2(view.viewport.w / view.viewport.z, 1.) * out.clip.w, out.clip.zw);
    out.uv = v.local.yz; out.a = a; out.w = p;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let d = in.uv - 0.5; let r = dot(d, d) * 4.;
    if r > 1. || in.a < 0.01 { discard; }
    let col = mix(vec3(0.97, 0.99, 1.), embrun.fog.rgb, smoothstep(embrun.fog_range.x, embrun.fog_range.y, -position_world_to_view(in.w).z));
    return vec4(lin(col), in.a * (1. - r * r));
}
