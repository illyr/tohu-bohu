// A paw baked (heros/pattes.rs): its picture, the screen's size and already toned, shown over the whole view at the nearest depth, shifted by what only moves the paw.
struct Affiche { dx: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> a: Affiche;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var img: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var smp: sampler;

struct In { @location(0) position: vec3<f32>, @location(2) uv: vec2<f32> }
struct Out { @builtin(position) clip: vec4<f32>, @location(0) uv: vec2<f32> }

@vertex
fn vertex(v: In) -> Out { return Out(vec4(v.position.xy * 2. + a.dx.xy, 1., 1.), v.uv); }

@fragment
fn fragment(o: Out) -> @location(0) vec4<f32> { return textureSample(img, smp, o.uv); }
