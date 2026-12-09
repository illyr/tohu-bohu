// The eye's views (camera.rs, keys 1–8; marche/ too), written as assets/vues.json: the JS audit's 5 (vignette.js makePerf's scenes: view(x, z, yaw°, pitch°) at the
// eye of the body 1, the Morse, 1.781 m over the floor) then the désert, the froid and the montagne, at 4.6 m. The turn as three's camera: Euler (pitch, yaw, 0), order YXZ.
use super::ecrits::{ecrire, js};
use serde_json::{json, Value};

// [name, position, yaw°, pitch°]
pub const VUES: [(&str, [f64; 3], f64, f64); 8] = [
    ("Dieu (8 mannequins debout)", [0.0, 1.7810000000000001, 16.5], 0.0, -4.0),
    ("Rue du centre", [10.0, 1.7810000000000001, 0.0], -90.0, -4.0),
    ("Porte de la campagne", [0.0, 1.7810000000000001, 44.0], 180.0, -4.0),
    ("Campagne", [6.0, 7.781000000000001, 92.0], 160.0, -4.0),
    ("Combat (8 héros dont 4 mourants)", [0.0, 1.7810000000000001, 17.5], 0.0, -6.0),
    ("Désert", [75.0, 4.6, 5.0], -90.0, -4.0),
    ("Froid", [-10.0, 4.6, -62.0], 0.0, -4.0),
    ("Montagne", [-66.89099999999985, 4.6, 5.0], 90.0, -4.0),
];
pub const FOV: f64 = 75.0;

pub fn vues() -> Value {
    Value::Array(VUES.iter().map(|&(_, pos, yaw, pitch)| {
        let (p, y) = ((pitch * std::f64::consts::PI) / 180.0 / 2.0, (yaw * std::f64::consts::PI) / 180.0 / 2.0); // view()'s radians, halved as setFromEuler does
        let (s1, c1, s2, c2) = (p.sin(), p.cos(), y.sin(), y.cos());
        json!({ "pos": pos.map(js), "quat": [js(s1 * c2), js(c1 * s2), js(-(s1 * s2)), js(c1 * c2)], "fov": js(FOV) })
    }).collect())
}

/// writes <dir>/vues.json
pub fn ecrire_vues(dir: &str) { ecrire(&format!("{dir}/vues.json"), &vues(), true); }

#[cfg(test)]
mod tests {
    #[test]
    fn vues_comme_le_js() {
        let d = super::super::ecrits::ecarts(&super::vues(), &super::super::ecrits::temoin("vues-js.json"));
        assert!(d.is_empty(), "{} écarts : {:?}", d.len(), d);
    }
}
