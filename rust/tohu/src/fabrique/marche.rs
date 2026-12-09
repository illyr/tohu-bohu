// What the walk needs from the world (outils/exporter-marche.mjs, from vignette.js groundAt/can/deep/soilAt and carte.js cells), into assets/marche.json:
// each 2 m cell's floor, type and zone (one height per cell, but where the floor is not flat: a 17 × 17 grid there), the solids, the pads, the rope bridges, the trunks
// and rocks a bot cannot see through, a 0.25 m grid of flags for the shapes finer than a cell (deep: lava, void, falls, the cold's holes; the soil: pack ice, powder,
// dunes), and the folk: the 8 bots where the world spawns them
use super::carte::{hash, Carte, Case, HALF, M, N, WADE};
use super::kit::{Parts, Solid};
use super::vignette::{bin, Boite, STURDY};
use base64::Engine;
use serde_json::{json, Value};
use std::collections::HashMap;

/// a rope bridge as the walk sees it: its cells, its deck's height, its solids (merged into the world's)
pub struct Corde { pub cells: Vec<(usize, usize)>, pub deck: f64, pub solids: Vec<Solid> }
/// the world's answers marche() samples: the floor, whether a point drops into lava, void, a fall or the ice's holes, the soil (0 none, 1 pack ice, 2 powder, 3 dune)
pub struct Sol<'a> { pub floor: &'a dyn Fn(f64, f64) -> f64, pub deep: &'a dyn Fn(f64, f64) -> bool, pub soil: &'a dyn Fn(f64, f64) -> u8 }

// each home's zone and the grounds its folk walk (vignette.js HOMES), its two species in SPECIES's order
const HOMES: [(&str, &[&str], [&str; 2]); 4] = [("froid", &["ground", "snowhigh"], ["Morse", "Manchot"]), ("desert", &["ground", "earth"], ["Fennec", "Varan"]), ("montagne", &["ground", "rockm"], ["Bouquetin", "Chouette"]), ("campagne", &["ground", "path"], ["Grenouille", "Lapin"])];
const AT: [f64; 4] = [40.0, -1.0, -90.0, 0.0]; // monde.html's data-at: where the eye starts

pub fn marche(c: &Carte, b: &Boite, parts: &Parts, pads: &[[f64; 5]], ropes: &[Corde], sol: &Sol) -> Value {
    let floor = sol.floor;
    let mut types: Vec<&str> = vec![];
    let mut zones: Vec<&str> = vec![];
    for k in &c.cells { if !types.contains(&k.ty) { types.push(k.ty); } if !zones.contains(&k.zone) { zones.push(k.zone); } }
    let index = |v: &[&str], s: &str| v.iter().position(|t| *t == s).unwrap();
    // the trunks and rocks, in each 4 m bin and its 8 neighbours, the bins in the order first met (a Map's): [x, y, z, r, h]
    let (mut order, mut bins): (Vec<(i64, i64)>, HashMap<(i64, i64), Vec<[f64; 5]>>) = (vec![], HashMap::new());
    for p in &parts.props { if let Some(&(_, r, h)) = STURDY.iter().find(|s| s.0 == p.name) {
        for a in [-1.0, 0.0, 1.0] { for bb in [-1.0, 0.0, 1.0] { let k = bin(p.x + a * 4.0, p.z + bb * 4.0); bins.entry(k).or_insert_with(|| { order.push(k); vec![] }).push([p.x, p.y, p.z, r * p.s, h * p.s]); } }
    } }
    let under = |x: f64, z: f64| parts.solids.iter().filter(move |s| x > s.x0 && x < s.x1 && z > s.z0 && z < s.z1);
    let land = |x: f64, z: f64, zone: &str, y: f64| -> bool { // on its terrace, out of the water, off the steps and anything standing, round the trunks and rocks
        let Some(k) = c.cell_at(x, z) else { return false };
        k.zone == zone && Carte::walkable(k) && !WADE.contains(&k.ty) && !["bridge", "stairs", "passage"].contains(&k.ty) && x > b.x0 + 2.0 && x < b.x1 - 2.0 && z > b.z0 + 2.0 && z < b.z1 - 2.0
            && (floor(x, z) - y).abs() < 0.5 && !under(x, z).any(|s| s.y > y + 0.1) && !bins.get(&bin(x, z)).is_some_and(|l| l.iter().any(|&[px, _, pz, r, _]| (px - x).powi(2) + (pz - z).powi(2) < (r * 0.6 + 0.2).powi(2)))
    };
    let mut folk = vec![];
    for (j, (zone, grounds, names)) in HOMES.iter().enumerate() {
        if !b.has(zone) { continue }
        let salt = 400 + j as i32 * 10;
        let mut cells: Vec<&Case> = c.cells.iter().filter(|k| k.zone == *zone && grounds.contains(&k.ty) && land(k.x, k.z, zone, floor(k.x, k.z))).collect();
        cells.sort_by(|p, q| hash(p.i as i32, p.j as i32 + salt).total_cmp(&hash(q.i as i32, q.j as i32 + salt))); // stable, as the JS's sort
        let mut list: Vec<&Case> = vec![];
        for k in cells { if list.len() < 2 && !list.iter().any(|r| (r.x - k.x).hypot(r.z - k.z) < 15.0) && !pads.iter().any(|p| (p[0] - k.x).hypot(p[1] - k.z) < 4.0) { list.push(k); } }
        for (n, k) in list.iter().enumerate() { folk.push(json!({ "name": names[n], "x": k.x, "z": k.z, "h": hash(k.i as i32, k.j as i32 + 141) * 6.28 })); }
    }
    let (s, w) = (0.25, (2.0 * HALF / 0.25).round() as usize);
    let mut flags = vec![0u8; w * w];
    for j in 0..w { for i in 0..w { let (x, z) = ((i as f64 + 0.5) * s - HALF, (j as f64 + 0.5) * s - HALF); flags[j * w + i] = (sol.deep)(x, z) as u8 | ((sol.soil)(x, z) << 1); } }
    let cell_index = |(i, j): (usize, usize)| c.cells.iter().position(|k| k.i == i && k.j == j).unwrap();
    let ponts: Vec<Value> = ropes.iter().map(|r| {
        let ks: Vec<&Case> = r.cells.iter().map(|&ij| &c.cells[cell_index(ij)]).collect();
        let (x0, x1) = ks.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, z), k| (a.min(k.x), z.max(k.x)));
        let (z0, z1) = ks.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, z), k| (a.min(k.z), z.max(k.z)));
        json!({ "cases": r.cells.iter().map(|&ij| cell_index(ij)).collect::<Vec<_>>(), "deck": r.deck, "boite": [x0 - 1.0, z0 - 1.0, x1 + 1.0, z1 + 1.0],
            "solides": r.solids.iter().map(|s| parts.solids.iter().position(|t| t == s).unwrap()).collect::<Vec<_>>() })
    }).collect();
    let e = 1e-4;
    let bosses: Vec<Vec<f64>> = c.cells.iter().enumerate().filter_map(|(k, cl)| { // the cells whose floor is not flat (the mountain's gorge, its beach in humps): their heights on a 17 × 17 grid, corners included
        let g: Vec<f64> = (0..289).map(|q| floor(cl.x - M / 2.0 + e + (q % 17) as f64 * (M - 2.0 * e) / 16.0, cl.z - M / 2.0 + e + (q / 17) as f64 * (M - 2.0 * e) / 16.0)).collect();
        g.iter().any(|&y| y != g[144]).then(|| std::iter::once(k as f64).chain(g).collect())
    }).collect();
    json!({
        "half": HALF, "cell": M, "n": N, "box": [b.x0, b.z0, b.x1, b.z1], "types": types, "zones": zones,
        "floor": c.cells.iter().map(|k| floor(k.x, k.z)).collect::<Vec<_>>(), "type": c.cells.iter().map(|k| index(&types, k.ty)).collect::<Vec<_>>(), "zone": c.cells.iter().map(|k| index(&zones, k.zone)).collect::<Vec<_>>(),
        "solids": parts.solids.iter().map(|s| [s.x0, s.z0, s.x1, s.z1, s.y, s.y0.unwrap_or(0.0)]).collect::<Vec<_>>(),
        "pads": pads, "ponts": ponts, "at": AT,
        "sturdy": order.iter().flat_map(|k| bins[k].iter()).collect::<Vec<_>>(),
        "folk": folk,
        "fin": { "step": s, "w": w, "flags": base64::engine::general_purpose::STANDARD.encode(&flags) },
        "bosses": bosses,
    })
}

#[cfg(test)]
mod tests {
    use super::super::vignette::{vignette, BRUT};
    use super::*;

    #[test]
    fn marche_comme_le_js() {
        // against temoins/marche-js.json, the assets/marche.json outils/exporter-marche.mjs took from the JS game
        let want: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/marche-js.json")).unwrap()).unwrap();
        let t = std::time::Instant::now();
        let got = vignette(&Carte::new(), [true; 5], -165.0, -165.0, 165.0, 165.0, BRUT).marche;
        eprintln!("monde + marche en {:?}", t.elapsed());
        if let Ok(p) = std::env::var("TOHU_MARCHE_RUST") { std::fs::write(p, got.to_string()).unwrap(); }
        fn same(a: &Value, b: &Value) -> bool { match (a, b) {
            (Value::Number(x), Value::Number(y)) => { let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap()); (x - y).abs() <= 1e-9 * y.abs().max(1.0) }
            (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
            (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))),
            _ => a == b,
        } }
        for (k, w) in want.as_object().unwrap() {
            if k == "folk" { // where each spawns; the JS's h was read once the bots walked (atan2 to their way), the hash's at the spawn is the one to keep
                for (g, w) in got[k].as_array().unwrap().iter().zip(w.as_array().unwrap()) { for f in ["name", "x", "z"] { assert!(same(&g[f], &w[f]), "folk {f}: {g} ≠ {w}"); } }
                continue;
            }
            assert!(same(&got[k], w), "{k} diffère");
        }
    }
}
