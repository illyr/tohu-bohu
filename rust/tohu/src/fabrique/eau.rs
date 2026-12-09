// voxelfx.js's water (waterMaterial): the sky mirrored, shaken by ripples, over the water's own paint darkened. A ShaderMaterial as outils/exporter-monde.mjs
// writes one: its uniforms by name, the colours linear; monde/construire.rs draws it with its own shader (Eau) from them.
use super::scene::{lin64, paint, Materiau, Texture};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::rc::Rc;

/// map: the water's paint (a kit.flowing copy); deep: how dark it shows under the sky. Its texture rides in `map`, which Scene::fichier writes into the uniform
pub fn water_material(map: Rc<Texture>, deep: f64) -> Materiau {
    let [x, y, z] = [-50.0f64, 42.0, -35.0];
    let k = 1.0 / (x * x + y * y + z * z).sqrt(); // Vector3.normalize: times 1/length
    let u: [(&str, Value); 15] = [
        ("fogDensity", json!(0.00025)), ("fogNear", json!(1)), ("fogFar", json!(2000)), ("fogColor", json!([1, 1, 1])), // THREE.UniformsLib.fog
        ("vxTop", json!(lin64(0x2F8FE8))), ("vxHor", json!(lin64(0xE4F2DC))), ("vxSun", json!(lin64(0xFFF6DC))), ("vxSunDir", json!([x * k, y * k, z * k])), // U, shared by the sky and every water; the game sets them each frame
        ("vxT", json!(0)), ("vxClouds", json!({ "tex": null })), ("fireAt", json!([0, -1e4, 0])), ("fireGain", json!(0)), // the clouds' red DataTexture: monde/ makes its own
        ("map", json!({ "tex": null })), ("mapT", json!([1, 0, 0, 0, 1, 0, 0, 0, 1])), ("deep", json!(deep)), // mapT: the texture's matrix, identity until it slides
    ];
    Materiau { kind: "ShaderMaterial", color: [0.5; 3], rough: 1.0, flat: false, map: Some(map), uniforms: Some(u.into_iter().map(|(k, v)| (k.to_string(), v)).collect::<HashMap<_, _>>()), ..paint(0xffffff) }
}
