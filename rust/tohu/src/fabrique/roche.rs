// The cliffs' rock, shared by the four territories (kit.js: ROCK, crag, cragged, massif, cliffRows): a side in six columns, rows a metre apart, each point
// pushed out along the side's normal by crag(), a function of the place alone, so a point two sides share moves the same (user 02/12: « des reliefs différents, du chaos »)
use super::carte::{hash, noise};

pub const COLS: [f64; 7] = [0.0, 1.0 / 6.0, 2.0 / 6.0, 3.0 / 6.0, 4.0 / 6.0, 5.0 / 6.0, 1.0];
pub const SPANS: [[f64; 2]; 4] = [[0.0, 0.25], [0.25, 0.5], [0.5, 0.75], [0.75, 1.0]]; // a rim's side in four: the quarter points run on a corner's circle
pub fn cspans() -> impl Iterator<Item = [f64; 2]> { COLS.windows(2).map(|w| [w[0], w[1]]) }
pub fn cliff_rows(y0: f64, y1: f64, l: f64) -> Vec<f64> {
    let mut ys = vec![y0];
    let mut y = y0.floor() + 1.0;
    while y < y1 - l * 0.8 - 0.35 { if y > y0 + 0.35 { ys.push(y) } y += 1.0; }
    ys.push(y1);
    ys
}

// each territory its own rock: bed the strata's height, ledge their jut, run their stretch along the wall, spur the buttresses, crack the clefts, grain the fine relief
pub struct Rock { pub bed: f64, pub ledge: f64, pub run: f64, pub spur: f64, pub crack: f64, pub grain: f64 }
pub const DESERT: Rock = Rock { bed: 1.4, ledge: 1.1, run: 6.0, spur: 0.6, crack: 0.35, grain: 0.25 }; // thin strata jutting in long shelves, the mesas' layer cake
pub const FROID: Rock = Rock { bed: 3.2, ledge: 0.5, run: 3.0, spur: 1.25, crack: 0.5, grain: 0.45 }; // tall blocks, deep buttresses, rough, as if frost-split
pub const MONTAGNE: Rock = Rock { bed: 2.4, ledge: 0.45, run: 2.2, spur: 1.1, crack: 1.1, grain: 0.3 }; // narrow spires between deep clefts
pub const CAMPAGNE: Rock = Rock { bed: 2.2, ledge: 0.7, run: 3.5, spur: 0.7, crack: 0.25, grain: 0.15 }; // rounded granite blocks, few clefts
pub fn rock(zone: &str) -> &'static Rock { match zone { "froid" => &FROID, "montagne" => &MONTAGNE, "campagne" => &CAMPAGNE, _ => &DESERT } }

// how far out the face stands at (x, y, z), a side facing (a, b)
pub fn crag(x: f64, y: f64, z: f64, a: f64, b: f64, k: &Rock) -> f64 {
    let (s, f) = (if a != 0.0 { z } else { x }, (if a != 0.0 { 3.0 } else { 0.0 }) + (if a + b > 0.0 { 7.0 } else { 0.0 })); // along the wall; each facing its own pattern
    let zone = noise(s, f + 90.0, 31.0);
    let yb = y / (k.bed * (0.75 + zone * 0.5)) + (noise(s, f, 9.0) - 0.5) * 0.9; // the beds thicker or thinner from one stretch of wall to the next
    let (bed, t) = (yb.floor(), yb - yb.floor());
    let run = |kk: f64| hash((kk * 31.0 + f) as i32, (s / (k.run * (0.6 + hash(kk as i32, (f + 5.0) as i32) * 0.8)) + noise(s, kk + f, 6.0) * 1.5).floor() as i32); // a bed's jut over its stretch
    let jut = run(bed) + (run(bed + 1.0) - run(bed)) * (0f64).max((t - 0.8) / 0.2).powi(2); // the bed's top rounds over into the next
    let buttress = (noise(s, f + 40.0, 7.0 * (0.7 + zone * 0.6)) - 0.45) * k.spur + (noise(s, y * 0.7 + f, 2.2) - 0.5) * k.grain;
    let crack = (0f64).max(1.0 - (noise(s, y * (0.12 + zone * 0.3) + f + 80.0, 1.8 + zone * 2.5) - 0.5).abs() * 9.0); // clefts that lean
    let slab = (0f64).max(noise(s, y * 0.25 + f + 120.0, 13.0) - 0.62) * 2.2; // now and then a big fallen-in bay
    ((jut - 0.27) * 0.75 * k.ledge + buttress - crack * 0.55 * k.crack - slab).clamp(-0.6, 1.2)
}
pub fn cragged(x: f64, y: f64, z: f64, a: f64, b: f64, y1: f64, k: &Rock) -> f64 { crag(x, y, z, a, b, k) * ((y1 - 0.45 - y) / 1.2).clamp(0.0, 1.0) } // none from just under the rim up

// the world's edge (desert, froid): its height u metres in from the last walkable cell, s along it; a skirt to the face's foot, then tiers of 3–8 m with ledges of 1–6 m
pub fn massif(u: f64, s: f64, base: f64, crest: f64) -> f64 {
    let gully = (1.0 - (2.0 * noise(s + u * 0.3, 7.0, 16.0) - 1.0).abs()).powi(8) * (5.0 + noise(s, 62.0, 37.0) * 18.0);
    let bay = noise(s, 40.0, 45.0) * 6.0 + (noise(s, 63.0, 29.0) - 0.55).max(0.0) * 28.0;
    let (back, foot, slope) = (2.0 + gully + bay, base + (crest - base) * (0.12 + noise(s, 64.0, 19.0) * 0.3), 4.0 + noise(s, 61.0, 23.0) * 7.0);
    if u < back { return base + (u / back).powi(2) * (foot - base) }
    let (mut d, mut h) = (u - back, foot);
    for n in 0..12 {
        if h >= crest { break }
        let n = n as f64;
        let (t, w) = (3.0 + noise(s, 70.0 + n * 3.0, 11.0) * 5.0, (noise(s, 71.0 + n * 3.0, 9.0) * 7.0 - 1.0).max(0.0));
        let up = t / slope;
        if d < up { return crest.min(h + d * slope) }
        d -= up; h += t;
        if d < w { return crest.min(h + d * 0.3) } // the ledge, sloping a little back
        d -= w; h += w * 0.3;
    }
    crest.min(h + d * slope)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comme_le_js() {
        // against temoins/kit.json (outils/exporter-kit.mjs: kit.js run in node)
        let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/kit.json")).unwrap()).unwrap();
        let f = |v: &serde_json::Value| v.as_f64().unwrap();
        for c in j["crag"].as_array().unwrap() {
            let (k, [x, y, z, a, b, y1]) = (rock(c[0].as_str().unwrap()), [1, 2, 3, 4, 5, 6].map(|i| f(&c[i])));
            assert!((crag(x, y, z, a, b, k) - f(&c[7])).abs() < 1e-9 && (cragged(x, y, z, a, b, y1, k) - f(&c[8])).abs() < 1e-9, "crag {c} → {} {}", crag(x, y, z, a, b, k), cragged(x, y, z, a, b, y1, k));
        }
        for m in j["massif"].as_array().unwrap() { assert!((massif(f(&m[0]), f(&m[1]), f(&m[2]), f(&m[3])) - f(&m[4])).abs() < 1e-9, "massif {m}"); }
        for r in j["cliffRows"].as_array().unwrap() {
            let ys: Vec<f64> = r[3].as_array().unwrap().iter().map(f).collect();
            assert_eq!(cliff_rows(f(&r[0]), f(&r[1]), f(&r[2])), ys);
        }
    }
}
