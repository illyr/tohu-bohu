// The territories' dangers as vignette.js l.771–948 lays them, written as assets/dangers.json for dangers/ (outils/exporter-dangers.mjs made it from the JS before):
// the cold's icicles, the countryside's waves (kit.surf's crests and burst, vertex by vertex), the map's five danger zones (window.risques).
use super::batir::rough;
use super::carte::{hash, Carte, Case, EVENTS, SOLID};
use super::formes::Forme;
use super::kit::round;
use super::relief::DIRS;
use super::scene::{lin64, paint, Materiau};
use super::vignette::{Boite, Vignette};
use super::ville::Deck;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::f64::consts::PI;

/// what the dangers read of the world vignette() built: the ground's height, the cold's floes, the lava's glow, the torrent's water, the surf's spots, the town's decks
pub struct Terres<'a> {
    pub c: &'a Carte, pub b: &'a Boite, pub floor: &'a dyn Fn(f64, f64) -> f64, pub floe: &'a dyn Fn(f64, f64) -> bool,
    pub glow: Option<&'a Materiau>, pub flood: Option<&'a Materiau>, pub waves: Option<&'a [[f64; 5]]>, pub decks: &'a [Deck],
}

/// dangers.json beside the world's other files
pub fn ecrire_dangers(v: &Vignette, dir: &str) {
    std::fs::write(format!("{dir}/dangers.json"), v.dangers.to_string()).unwrap_or_else(|e| panic!("{dir}/dangers.json : {e}"));
}

// the exporter's arr(): a Float32Array's value, toFixed(5) (half away from zero; v × 1e5 is exact in f64 for an f32)
fn fix5(v: f32) -> f64 { let y = v as f64 * 1e5; (if y < 0.0 { -round(-y) } else { round(y) }) / 1e5 }
fn attr(size: usize, v: impl IntoIterator<Item = f32>) -> Value { json!({ "size": size, "v": v.into_iter().map(fix5).collect::<Vec<_>>() }) }
fn geo(g: &Forme) -> Value {
    let mut o = serde_json::Map::new();
    o.insert("position".into(), attr(3, g.pos.concat()));
    if !g.nor.is_empty() { o.insert("normal".into(), attr(3, g.nor.concat())); }
    if !g.uv.is_empty() { o.insert("uv".into(), attr(2, g.uv.concat())); }
    o.insert("index".into(), json!(g.idx));
    Value::Object(o)
}
// the exporter's mat(): monde.bin's fields, its map, ground and uniforms left out
fn mat(m: &Materiau) -> Value {
    let f = |a: [f32; 3]| a.map(f64::from);
    json!({ "kind": m.kind, "name": m.name, "color": f(m.color), "rough": m.rough as f64, "metal": m.metal as f64, "emissive": f(m.emissive), "opacity": m.opacity as f64, "transparent": m.transparent,
        "side": m.side, "flat": m.flat, "vcol": m.vcol, "alphaTest": m.alpha_test as f64, "map": null, "fog": m.fog, "depthWrite": m.depth_write, "noAO": true, "vent": 0, "sol": null, "uniforms": null })
}

pub fn dangers(t: &Terres) -> Value {
    let (c, b, floor) = (t.c, t.b, t.floor);
    let [town, desert, froid, montagne, campagne] = b.built;
    let at = |k: &Case, a: i32, d: i32| c.at(k.i as i32 + a, k.j as i32 + d);
    // the cold's icicles: one at most a cell, over a drop of 2.5 m or more onto the cold's own ground (no floe), 12 m apart
    let mut icicles: Vec<([f64; 3], f64, f64, f64, f64)> = vec![]; // home, x, z, y0, y1
    if froid {
        for k in &c.cells {
            if k.zone != "froid" || !Carte::walkable(k) || ["stairs", "passage", "bridge", "path"].contains(&k.ty) || k.x < b.x0 || k.x > b.x1 || k.z < b.z0 || k.z > b.z1 || hash(k.i as i32, k.j as i32 + 130) > 0.35 { continue }
            for [a, d] in DIRS {
                let Some(n) = at(k, a, d) else { continue };
                let (y1, y0) = (floor(k.x, k.z), floor(n.x, n.z));
                if n.zone != "froid" || !Carte::walkable(n) || (t.floe)(n.x, n.z) || y1 - y0 < 2.5 || icicles.iter().any(|i| (i.1 - k.x).hypot(i.2 - k.z) < 12.0) { continue }
                let (a, d) = (a as f64, d as f64);
                icicles.push(([k.x + a * 1.45, y1 + 0.05, k.z + d * 1.45], k.x + a * 1.9, k.z + d * 1.9, y0, y1));
                break;
            }
        }
    }
    let cone = |r: f64, h: f64, n: usize, x: f64, y: f64, z: f64| Forme::cone(r, h, n, 1, false, 0.0, 2.0 * PI).rotate_x(PI).translate(x, y, z);
    let ice = Forme::merge_geometries(&[cone(0.45, 2.4, 6, 0.0, -1.2, 0.0), cone(0.24, 1.3, 5, 0.45, -0.65, 0.05), cone(0.2, 1.0, 5, -0.42, -0.5, -0.04)], false);

    // the danger zones
    let zr = |name: &str| EVENTS.iter().find(|e| e.0 == name).copied();
    let near = |k: &Case, e: (&str, f64, f64, f64), r: f64| (k.x - e.1).hypot(k.z - e.2) < r;
    let spread = |e: (&str, f64, f64, f64), src: &str, ok: [&str; 3], most: i32| -> Vec<(&Case, i32)> { // the cells a flood reaches, breadth first, each with its step (its sources dropped)
        let mut q: Vec<(&Case, i32)> = c.cells.iter().filter(|k| near(k, e, e.3) && k.ty == src).map(|k| (k, 0)).collect();
        let mut seen: HashMap<(usize, usize), ()> = q.iter().map(|(k, _)| ((k.i, k.j), ())).collect();
        let mut n = 0;
        while n < q.len() {
            let (k, s) = q[n];
            for [a, d] in DIRS { if let Some(m) = at(k, a, d) { if !seen.contains_key(&(m.i, m.j)) && s < most && near(m, e, e.3) && ok.contains(&m.ty) && m.level <= k.level { seen.insert((m.i, m.j), ()); q.push((m, s + 1)); } } }
            n += 1;
        }
        q.retain(|p| p.1 > 0);
        q
    };
    let tops = |k: &Case| [[-0.9, -0.9], [0.9, -0.9], [0.9, 0.9], [-0.9, 0.9]].iter().fold(floor(k.x, k.z), |m, [a, d]| m.max(floor(k.x + a, k.z + d))); // a sheet over the whole cell
    let pools = |d: &[(&Case, i32)], m: &Materiau| json!({ "list": d.iter().map(|&(k, s)| { let (i, j) = (k.i as i32, k.j as i32); json!({ "x": k.x, "z": k.z, "k": s, "y": tops(k),
        "r": 1.45 + hash(i, j + 41) * 0.5, "a": hash(j, i + 43) * 6.3, "jx": (hash(i + 47, j) - 0.5) * 0.6, "jz": (hash(i, j + 53) - 0.5) * 0.6 }) }).collect::<Vec<_>>(), "mat": mat(m) });
    let lave = if desert { spread(zr("Crue de lave").unwrap(), "lava", ["ground", "earth", "path"], 3) } else { vec![] };
    let river_e = campagne.then(|| zr("Crue du fleuve").unwrap());
    let fleuve = river_e.map_or(vec![], |e| spread(e, "torrent", ["ground", "wood", "path"], 3));
    let mut drain: Vec<(&Case, i32)> = vec![]; // the river's pull: steps to the falls or the void, through the torrent and the flooded banks
    if let Some(e) = river_e {
        drain = c.cells.iter().filter(|k| near(k, e, e.3 + 6.0) && (k.ty == "falls" || k.ty == "void")).map(|k| (k, 0)).collect();
        let mut seen: HashMap<(usize, usize), ()> = drain.iter().map(|(k, _)| ((k.i, k.j), ())).collect();
        let mut n = 0;
        while n < drain.len() {
            let (k, s) = drain[n];
            for [a, d] in DIRS { if let Some(m) = at(k, a, d) { if !seen.contains_key(&(m.i, m.j)) && (m.ty == "torrent" || m.ty == "bridge" || fleuve.iter().any(|f| std::ptr::eq(f.0, m))) { seen.insert((m.i, m.j), ()); drain.push((m, s + 1)); } } }
            n += 1;
        }
    }
    let pieds: Vec<&Case> = if montagne { let e = zr("Éboulement").unwrap(); c.cells.iter().filter(|k| near(k, e, e.3) && Carte::walkable(k) && k.ty != "stairs"
        && [[1, 0], [-1, 0], [0, 1], [0, -1], [2, 0], [-2, 0], [0, 2], [0, -2]].iter().any(|&[a, d]| at(k, a, d).is_some_and(|m| SOLID.contains(&m.ty) && m.level > k.level))).collect() } else { vec![] }; // at a cliff's foot
    let blocs: Vec<Value> = (0..3).map(|k| geo(&rough(&Forme::icosahedron(0.9 + k as f64 * 0.25, 1), 0.22, 300 + k))).collect();
    let shade = Materiau { kind: "MeshBasicMaterial", color: [0.0; 3], rough: 1.0, flat: false, transparent: true, opacity: 0.35, depth_write: false, ..paint(0x000000) };
    let weak = if town { t.decks.iter().find(|d| d.stones.is_some()) } else { None }; // the bridge that falls
    let pont = weak.map(|d| json!({ "x": (d.x0 + d.x1) / 2.0, "z": (d.z0 + d.z1) / 2.0, "cells": d.cells.iter().map(|&(i, j)| { let k = c.at(i as i32, j as i32).unwrap(); [k.x, k.z] }).collect::<Vec<_>>() }));
    let risques = json!({
        "zones": EVENTS.iter().map(|&(name, x, z, r)| json!({ "name": name, "x": x, "z": z, "r": r, "zone": c.cell_at(x, z).map(|k| k.zone) })).collect::<Vec<_>>(),
        "lave": pools(&lave, t.glow.filter(|_| desert).unwrap_or(&paint(0xff7a2a))), "fleuve": pools(&fleuve, t.flood.filter(|_| campagne).unwrap_or(&paint(0x4f9fb0))),
        "drain": drain.iter().map(|&(k, n)| json!([k.x, k.z, n, (k.ty == "torrent") as i32])).collect::<Vec<_>>(), "pieds": pieds.iter().map(|k| json!([k.x, k.z, tops(k)])).collect::<Vec<_>>(),
        "blocs": blocs, "pierre": mat(&paint(0x9a8468)), "neige": mat(&paint(0xf4f8ff)), "ombre": mat(&shade), "pont": pont,
    });
    json!({
        "risques": risques,
        "icicles": icicles.iter().map(|(home, x, z, y0, y1)| json!({ "home": home, "x": x, "z": z, "y0": y0, "y1": y1 })).collect::<Vec<_>>(),
        "ice": (!icicles.is_empty()).then(|| json!({ "geo": geo(&ice), "color": lin64(0x8FD6FF), "emissive": lin64(0x3a7ab0) })),
        "waves": t.waves.filter(|_| campagne).map(|s| surf(s, -1.2)), // campagne.js's OPEN: the open sea
    })
}

/// kit.surf's two meshes, as its shaders read them: a crest per spot (33 slices along it × the profile's 11 points), 300 drops of burst per spot
fn surf(spots: &[[f64; 5]], y: f64) -> Value {
    // the crest's cross-section, sea side first: out, up, the band's colour, then where the lip curls to
    const PROFILE: [(f64, f64, u32, Option<(f64, f64)>); 11] = [(6.0, 0.0, 0x2E9EA8, None), (3.5, 0.35, 0x2A98A3, None), (1.8, 0.7, 0x2E9EA8, None), (0.6, 0.93, 0x3AA8B0, None), (-0.4, 1.0, 0x7CCFCB, None),
        (-1.4, 0.92, 0xF2FAF8, Some((-0.55, 0.85))), (-1.8, 0.72, 0xD8F2EF, Some((-0.7, 0.65))), (-1.0, 0.6, 0x9EDCD6, Some((-0.75, 0.5))), (-0.3, 0.45, 0x3FB0B4, Some((-0.8, 0.35))), (-0.4, 0.15, 0x2E9EA8, Some((-0.85, 0.15))), (-0.9, 0.0, 0xBFE9E4, None)];
    let n = PROFILE.len();
    let w: Vec<f64> = (0..33).map(|i| i as f64 / 16.0 - 1.0).collect();
    let bent = |k: usize, f: bool| { let p = |q: &(f64, f64, u32, Option<(f64, f64)>)| if f { q.3.unwrap_or((q.0, q.1)) } else { (q.0, q.1) }; let (a, b) = (p(&PROFILE[k.saturating_sub(1)]), p(&PROFILE[(k + 1).min(n - 1)])); [b.1 - a.1, a.0 - b.0] };
    let (mut pos, mut spot, mut wave, mut local, mut face, mut tint, mut index, mut nrm) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
    for (f, &[x, z, a, b, top]) in spots.iter().enumerate() {
        let (f, base) = (f as i32, pos.len() as u32 / 3);
        for (i, &wi) in w.iter().enumerate() { for (j, &(d, h, colour, fc)) in PROFILE.iter().enumerate() {
            let (i, jj) = (i as i32, j as i32);
            let (fd, fh) = fc.unwrap_or((d, h));
            let k = 0.94 + hash(jj + f * 17, i + 176) * 0.12;
            let col = lin64(if d > 1.0 && hash(i + f * 31, jj + 175) < 0.2 { 0x5FC2C0 } else { colour }).map(|v| v * k); // foam streaks down its back, every face its own shade
            pos.extend([x, y, z]); spot.extend([x, z, a, b]); wave.extend([hash(f, 160), top]); local.extend([wi, d, h]); face.extend([fd, fh]); tint.extend(col); nrm.extend(bent(j, true)); nrm.extend(bent(j, false));
        } }
        for i in 0..w.len() as u32 - 1 { for j in 0..n as u32 - 1 { let p = base + i * n as u32 + j; let q = p + n as u32; index.extend([p, q, p + 1, p + 1, q, q + 1]); } }
    }
    let a = |size: usize, v: &[f64]| attr(size, v.iter().map(|&x| x as f32));
    let crests = json!({ "position": a(3, &pos), "spot": a(4, &spot), "wave": a(2, &wave), "local": a(3, &local), "face": a(2, &face), "tint": a(3, &tint), "nrm": a(4, &nrm), "index": index });
    let (mut pp, mut ps, mut pw, mut seed) = (vec![], vec![], vec![], vec![]);
    for (f, &[x, z, a, b, top]) in spots.iter().enumerate() { for k in 0..300 { pp.extend([x, y, z]); ps.extend([x, z, a, b]); pw.extend([hash(f as i32, 160), top]); seed.push(hash(k, f as i32 + 161)); } }
    let burst = json!({ "position": a(3, &pp), "spot": a(4, &ps), "wave": a(2, &pw), "seed": a(1, &seed), "index": null });
    json!({ "spots": spots, "crests": crests, "burst": burst })
}

#[cfg(test)]
mod tests {
    use super::super::{carte::Carte, vignette::{vignette, BRUT}};
    use serde_json::Value;
    // a and b alike: numbers within 1e-6, arrays as long, the same keys; the largest gap a path, the paths that differ
    fn diff(a: &Value, b: &Value, path: &str, worst: &mut (f64, String), bad: &mut Vec<String>) {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => { let g = (x.as_f64().unwrap() - y.as_f64().unwrap()).abs(); if g > worst.0 { *worst = (g, path.into()); } if g > 1e-6 { bad.push(format!("{path}: {x} ≠ {y}")); } }
            (Value::Array(x), Value::Array(y)) => { if x.len() != y.len() { bad.push(format!("{path}: {} ≠ {} éléments", x.len(), y.len())); } for (k, (p, q)) in x.iter().zip(y).enumerate() { diff(p, q, &format!("{path}[{k}]"), worst, bad); } }
            (Value::Object(x), Value::Object(y)) => {
                let (mut kx, mut ky): (Vec<_>, Vec<_>) = (x.keys().collect(), y.keys().collect());
                kx.sort(); ky.sort();
                if kx != ky { bad.push(format!("{path}: clés {kx:?} ≠ {ky:?}")); }
                for (k, p) in x { if let Some(q) = y.get(k) { diff(p, q, &format!("{path}.{k}"), worst, bad); } }
            }
            _ => if a != b { bad.push(format!("{path}: {a} ≠ {b}")); },
        }
    }
    #[test]
    fn dangers_comme_le_js() {
        let v = vignette(&Carte::new(), [true; 5], -165.0, -165.0, 165.0, 165.0, BRUT);
        let dir = std::env::temp_dir().join(format!("tohu-dangers-essai-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        super::ecrire_dangers(&v, dir.to_str().unwrap());
        let got: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("dangers.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let mut want: Value = serde_json::from_str(&std::fs::read_to_string(format!("{}/temoins/dangers-js.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
        // the lava's glow breathes in the JS (desert.js: 0.85 ± 0.12 a tick): the export caught one breath, the Rust writes its rest
        want["risques"]["lave"]["mat"]["emissive"] = serde_json::json!([0.85, 0.85, 0.85]);
        let (mut worst, mut bad) = ((0.0, String::new()), vec![]);
        diff(&got, &want, "", &mut worst, &mut bad);
        println!("dangers: plus grand écart {:e} à {}; {} glaçons, {} vagues", worst.0, worst.1, got["icicles"].as_array().unwrap().len(), got["waves"]["spots"].as_array().unwrap().len());
        assert!(bad.is_empty(), "{} écarts, dont {:#?}", bad.len(), &bad[..bad.len().min(20)]);
    }
}
