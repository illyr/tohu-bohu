// The water (voxelfx.js waterMaterial): the sky mirrored, shaken by ripples, more of it the flatter one looks, over the water's own paint darkened.
// As in the JS, it works in sRGB values and the fog mixes there; turned linear at the end for the sRGB target.
import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_view};

struct Eau { top: vec4<f32>, hor: vec4<f32>, sun: vec4<f32>, sun_dir: vec4<f32>, map_t: vec4<f32>, map_o: vec4<f32>, fog: vec4<f32>, fog_range: vec4<f32> } // sun_dir.w: deep; map_o.z: fog on
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> eau: Eau;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var map_s: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var clouds: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var clouds_s: sampler;
struct Meteo { sky: vec4<f32>, ground: vec4<f32>, fog: vec4<f32>, nuage: vec4<f32>, gris: vec4<f32>, gk: vec4<f32> } // gris.rs: each region's grey (desert, froid, campagne, montagne); gk.x all, gk.y the eye's region
fn griser(c: vec3<f32>, g: f32) -> vec3<f32> { return mix(c, vec3(dot(c, vec3(0.2126, 0.7152, 0.0722))), g); } // vignette.js grisV, on the sRGB colour
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<storage, read> meteo: Meteo;

fn srgb(c: vec3<f32>) -> vec3<f32> { return mix(c * 12.92, 1.055 * pow(c, vec3(1. / 2.4)) - 0.055, step(vec3(0.0031308), c)); }
fn lin(c: vec3<f32>) -> vec3<f32> { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(vec3(0.04045), c)); }
// the sky as shown for a direction: the gradient, the clouds on a plane 260 m up, the sun's glow and disc
fn sky(d: vec3<f32>, eye: vec3<f32>, t: f32) -> vec3<f32> {
    let top = srgb(eau.top.rgb); let hor = srgb(eau.hor.rgb); let sun = srgb(eau.sun.rgb);
    let hn = max(length(d.xz), 1e-4); let el = d.y / hn; let s = select(sqrt(min(1., el * 1.6)), 0., el <= 0.);
    var c = mix(hor, top, s);
    if el > 0.015 {
        let p = eye.xz + d.xz / hn * (260. / el) + vec2(t * 4., t * 2.);
        let v = textureSampleLevel(clouds, clouds_s, (p / 9. + 0.5) / 256., 0.).r;
        let cover = smoothstep(0.5, 0.72, v) * smoothstep(0.015, 0.12, el) * 0.92; let shade = 1. - 0.4 * smoothstep(0.6, 0.85, v);
        c = mix(c, min(vec3(1.), hor * 0.55 + sun * 0.6 + vec3(30., 30., 36.) / 255.) * shade, cover);
    }
    let cs = dot(d, eau.sun_dir.xyz);
    if cs > 0. { c += sun * (pow(cs, 8.) * 0.22 + pow(cs, 64.) * 0.45 + select(0., 3., pow(cs, 768.) > 0.4)); }
    return min(c, vec3(1.));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = globals.time; let eye = view.world_position;
    let under = srgb(textureSample(map, map_s, mat2x2<f32>(eau.map_t.xy, eau.map_t.zw) * in.uv + eau.map_o.xy).rgb) * eau.sun_dir.w;
    let v = in.world_position.xyz - eye; let z = length(v); let w = in.world_position.xz;
    let rip = sin(w.x * 0.8 + t * 1.7) * cos(w.y * 0.6 - t * 1.3) + 0.5 * sin(w.x * 1.9 - w.y * 1.4 + t * 2.6);
    var r = reflect(v / z, vec3(0., 1., 0.)); r.y = max(r.y + rip * 0.02, 0.);
    let m = sky(normalize(r), eye, t);
    let f = max(0.45, 0.03 + 0.97 * pow(1. - abs(v.y) / z, 5.));
    var c = mix(under, m, f);
    if eau.map_o.z > 0.5 { c = mix(c, eau.fog.rgb, smoothstep(eau.fog_range.x, eau.fog_range.y, -position_world_to_view(in.world_position.xyz).z)); } // three's fog: by the view's depth
    return vec4(lin(griser(c, max(meteo.gk.x, meteo.gk.y))), 1.);
}
