// What the rules need from the world (vignette.js RINGS and nests), written as assets/regles.json, which regles/ loads (outils/exporter-regles.mjs read it from the JS
// game before): each monument's rune ring (name, zone, where), and each home zone's nests, the cells where its dead come back (user 2026-11-30): 7–16 m from its
// monument while their region holds it (safe), else in exile, 45–70 m from it on the side away from the centre, the 24 farthest from the centre; never at the centre.
// The cells' tests are vignette.js on() and land(), worked out from the walk's file (marche.rs's marche(): its floor, box, solids and trunks).
use super::carte::{Carte, MONUMENTS, WADE};
use super::ecrits::{ecrire, js};
use super::vignette::bin;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

// each home's zone and the grounds its folk walk (vignette.js HOMES, as marche.rs's)
const HOMES: [(&str, &[&str]); 4] = [("froid", &["ground", "snowhigh"]), ("desert", &["ground", "earth"]), ("montagne", &["ground", "rockm"]), ("campagne", &["ground", "path"])];

/// the rings and nests from the map and the walk's file (marche.rs's Value: the floor of each cell, the box, the solids, the trunks and rocks)
pub fn regles(c: &Carte, marche: &Value) -> Value {
    let nums = |v: &Value| -> Vec<f64> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect() };
    let floor = nums(&marche["floor"]);
    let bx = nums(&marche["box"]);
    let solids: Vec<Vec<f64>> = marche["solids"].as_array().unwrap().iter().map(nums).collect();
    let mut bins: HashMap<(i64, i64), Vec<Vec<f64>>> = HashMap::new(); // vignette.js sturdy: each trunk or rock in its 4 m square's 3 × 3
    for s in marche["sturdy"].as_array().unwrap().iter().map(nums) { for a in [-1.0, 0.0, 1.0] { for b in [-1.0, 0.0, 1.0] { bins.entry(bin(s[0] + a * 4.0, s[2] + b * 4.0)).or_default().push(s.clone()); } } }
    let index = |k: &super::carte::Case| k.j * super::carte::N + k.i;
    // on(zone, types)(c) = its ground and land(c.x, c.z, zone, floor(c.x, c.z)); land's |floor(x, z) - y| < 0.5 holds there (the same floor)
    let land = |k: &super::carte::Case, zone: &str| -> bool {
        let (x, z, y) = (k.x, k.z, floor[index(k)]);
        let Some(k) = c.cell_at(x, z) else { return false };
        k.zone == zone && Carte::walkable(k) && !WADE.contains(&k.ty) && !["bridge", "stairs", "passage"].contains(&k.ty) && x > bx[0] + 2.0 && x < bx[2] - 2.0 && z > bx[1] + 2.0 && z < bx[3] - 2.0
            && !solids.iter().any(|s| x > s[0] && x < s[2] && z > s[1] && z < s[3] && s[4] > y + 0.1)
            && !bins.get(&bin(x, z)).is_some_and(|l| l.iter().any(|p| (p[0] - x).powi(2) + (p[2] - z).powi(2) < (p[3] * 0.6 + 0.2).powi(2)))
    };
    let mut rings = vec![];
    let mut nests = Map::new();
    for (zone, name, (mx, mz), _) in MONUMENTS {
        let m = c.cell_at(mx, mz).unwrap();
        assert!(!marche["bosses"].as_array().unwrap().iter().any(|b| b[0].as_f64() == Some(index(m) as f64)), "{name} : sol bosselé, sa hauteur n'est pas celle de sa case");
        rings.push(json!({ "name": name, "zone": zone, "x": js(mx), "y": js(floor[index(m)]), "z": js(mz) }));
        let types = HOMES.iter().find(|h| h.0 == zone).unwrap().1;
        let ok: Vec<&super::carte::Case> = c.cells.iter().filter(|k| k.zone == zone && types.contains(&k.ty) && land(k, zone)).collect();
        let d = |k: &super::carte::Case| (k.x - mx).hypot(k.z - mz);
        let safe: Vec<Value> = ok.iter().filter(|k| { let d = d(k); d > 7.0 && d < 16.0 }).map(|k| json!([js(k.x), js(k.z)])).collect();
        let mut exile: Vec<&&super::carte::Case> = ok.iter().filter(|k| { let d = d(k); d > 45.0 && d < 70.0 }).collect();
        exile.sort_by(|p, q| q.x.hypot(q.z).total_cmp(&p.x.hypot(p.z))); // stable, as the JS's sort: the farthest from the centre first
        let exile: Vec<Value> = exile.iter().take(24).map(|k| json!([js(k.x), js(k.z)])).collect();
        nests.insert(zone.into(), json!({ "safe": safe, "exile": exile }));
    }
    json!({ "rings": rings, "nests": nests })
}

/// writes <dir>/regles.json from the walk's file vignette() made (its `marche`)
pub fn ecrire_regles(dir: &str, marche: &Value) { ecrire(&format!("{dir}/regles.json"), &regles(&Carte::new(), marche), false); }

#[cfg(test)]
mod tests {
    #[test]
    fn regles_comme_le_js() {
        // the walk's file the JS's exporter took (marche.rs's test checks vignette() makes it)
        let marche = super::super::ecrits::temoin("marche-js.json");
        let d = super::super::ecrits::ecarts(&super::regles(&super::Carte::new(), &marche), &super::super::ecrits::temoin("regles-js.json"));
        assert!(d.is_empty(), "{} écarts : {:?}", d.len(), &d[..d.len().min(20)]);
    }
}
