// The countryside's waves (kit.surf crests): each wave rolls in from 120 m to the cliff over 70 % of its period, rises, curls and breaks there.
// As in the JS it works in sRGB values and the fog mixes there; turned linear at the end for the sRGB target.
import bevy_pbr::render::{mesh_view_bindings::{view, globals}, view_transformations::{position_world_to_clip, position_world_to_view}};

struct Vague { fog: vec4<f32>, fog_range: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> vague: Vague;

struct In { @location(0) position: vec3<f32>, @location(1) spot: vec4<f32>, @location(2) wave: vec2<f32>, @location(3) local: vec3<f32>, @location(4) face: vec2<f32>, @location(5) tint: vec3<f32>, @location(6) nrm: vec4<f32> }
struct Out { @builtin(position) clip: vec4<f32>, @location(0) c: vec3<f32>, @location(1) n: vec3<f32>, @location(2) w: vec3<f32> }

fn lin(c: vec3<f32>) -> vec3<f32> { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(vec3(0.04045), c)); }
fn height(u: f32, c: f32, hm: f32, k: f32, wx: f32) -> f32 {
    let t = globals.time;
    return hm * (0.15 + 0.85 * pow(u, 1.5)) * (1. - smoothstep(0.68, 0.74, c)) * (1. - pow(k, 4.)) * (0.9 + 0.07 * sin(k * 4. + wx * 20. + t * 0.3) + 0.03 * sin(k * 17. + wx * 9.));
}

@vertex
fn vertex(v: In) -> Out {
    let t = globals.time;
    let p = 45. + v.wave.x * 20.; let c = fract(t / p + v.wave.x * 7.); let u = clamp(c / 0.7, 0., 1.);
    let hm = max(v.wave.y - v.position.y, 6.) + 4. + v.wave.x * 6.; let hw = 30. + v.wave.x * 20.;
    let dir = v.spot.zw; let side = vec2(-dir.y, dir.x);
    let k = v.local.x; let h = height(u, c, hm, k, v.wave.x); let s = 0.7 + h * 0.25;
    let e = select((k + 1.) * 0.5, (1. - k) * 0.5, v.wave.x > 0.5);
    let curl = clamp((u - 0.5 - 0.25 * e) / 0.2, 0., 1.);
    let d = mix(120., 2., u) + 1.8 * s;
    let dh = mix(v.face, v.local.yz, curl);
    let xz = v.spot.xy + dir * (d + dh.x * s) + side * (k * hw + sin(t * 0.4 + k * 2. + v.wave.x * 9.));
    let n2 = mix(v.nrm.xy, v.nrm.zw, curl);
    var out: Out;
    out.w = vec3(xz.x, v.position.y - 0.2 + dh.y * h, xz.y);
    out.clip = position_world_to_clip(out.w);
    out.c = v.tint * (0.85 + 0.15 * u);
    out.n = normalize(vec3(dir.x, 0., dir.y) * n2.x / s + vec3(0., n2.y / max(h, 0.3), 0.));
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    var n = normalize(in.n); n *= sign(n.y + 1e-3);
    var col = in.c * (0.8 + 0.12 * n.y + 0.12 * max(dot(n, normalize(vec3(0.3, 1., 0.5))), 0.));
    col = mix(col, vague.fog.rgb, smoothstep(vague.fog_range.x, vague.fog_range.y, -position_world_to_view(in.w).z));
    return vec4(lin(col), 1.);
}
