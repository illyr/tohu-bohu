// The sky (vignette.js's sky): a gradient from the horizon to the zenith by the view's height, unlit, without fog and without the film curve, as in the JS
import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::view};

struct Ciel { zenith: vec4<f32>, horizon: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> ciel: Ciel;
struct Meteo { sky: vec4<f32>, ground: vec4<f32>, fog: vec4<f32>, nuage: vec4<f32>, gris: vec4<f32>, gk: vec4<f32> } // gris.rs: each region's grey (desert, froid, campagne, montagne); gk.x all, gk.y the eye's region
fn griser(c: vec3<f32>, g: f32) -> vec3<f32> { return mix(c, vec3(dot(c, vec3(0.2126, 0.7152, 0.0722))), g); } // vignette.js grisV, on the sRGB colour
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> meteo: Meteo;
fn srgb(c: vec3<f32>) -> vec3<f32> { return mix(c * 12.92, 1.055 * pow(c, vec3(1. / 2.4)) - 0.055, step(vec3(0.0031308), c)); }
fn lin(c: vec3<f32>) -> vec3<f32> { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(vec3(0.04045), c)); }

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let c = mix(ciel.horizon.rgb, ciel.zenith.rgb, pow(max(d.y, 0.), 0.5));
    return vec4(lin(griser(srgb(c), max(meteo.gk.x, meteo.gk.y))), 1.);
}
