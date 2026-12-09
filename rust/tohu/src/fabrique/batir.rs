// kit.build's instanced drawing: a list of (matrix, colour) cut into one instanced mesh per 64 m block (16 m for the stones, which have a far LOD: their plain box
// past LOD_D), each with its shadow proxy (a plain box only the sun sees). The stones and blocks rounded by the shader (roundedBlocks): their material is named for it.
use super::carte::hash;
use super::formes::{Forme, Mat4};
use super::kit::{round, Parts};
use super::formes::Bezier3;
use super::carte::shade;
use super::kit::{fence_posts, fence_spans, place, post_tall, Prop};
use super::props;
use super::scene::{lin, paint, Materiau, Objet, Scene, Texture};
use super::textures;
use std::collections::HashMap;
use std::rc::Rc;

pub const CHUNK: f64 = 64.0;
pub const LOD_CELL: f64 = 16.0;
// only positions and face normals, so any pieces merge together
pub fn solid(g: &Forme) -> Forme { let mut g = if g.idx.is_some() { g.to_non_indexed() } else { g.clone() }; (g.nor, g.uv, g.col) = (vec![], vec![], vec![]); g.groups.clear(); g.compute_vertex_normals(); g }
// every corner moved a little: the jitter from the corner's place, so faces sharing it stay joined
pub fn rough(g: &Forme, amount: f64, seed: i32) -> Forme {
    let mut g = solid(g);
    for p in g.pos.iter_mut() {
        let [x, y, z] = p.map(|v| v as f64);
        let q = (round(x * 1000.0) * 7.0 + round(y * 1000.0) * 13.0 + round(z * 1000.0) * 31.0) as i32 + seed;
        *p = [(x + (hash(q, 1) - 0.5) * amount) as f32, (y + (hash(q, 2) - 0.5) * amount) as f32, (z + (hash(q, 3) - 0.5) * amount) as f32];
    }
    g.compute_vertex_normals();
    g
}
// solid() keeps three's groups? toNonIndexed keeps them, deleteAttribute does not touch them: put them back
fn solid_keep(g: &Forme) -> Forme { let gr = g.groups.clone(); let mut s = solid(g); s.groups = gr; s }
fn rough_keep(g: &Forme, amount: f64, seed: i32) -> Forme { let gr = g.groups.clone(); let mut s = rough(g, amount, seed); s.groups = gr; s }

pub struct Geos { pub stones: Rc<Forme>, pub blocks: Rc<Forme>, pub boxe: Rc<Forme>, pub proxy: Rc<Materiau> }
impl Geos {
    pub fn new() -> Geos {
        let rb = Forme::rounded_box(1.0, 1.0, 1.0, 1, 0.25);
        let proxy = Materiau { kind: "MeshBasicMaterial", flat: false, rough: 1.0, ..paint(0xffffff) };
        Geos { stones: Rc::new(rough_keep(&rb, 0.06, 1)), blocks: Rc::new(solid_keep(&rb)), boxe: Rc::new(Forme::cuboid(1.0, 1.0, 1.0, 1, 1, 1)), proxy: Rc::new(proxy) }
    }
}

/// what the JS made once at its module's load and shared: geometries, textures, the stone bodies' and roofs' materials, the façade atlases
pub struct Atelier { pub geos: Geos, parts: HashMap<(&'static str, usize), Rc<Forme>>, pub stone: Rc<Texture>, pub plank: Rc<Texture>, pub tile: Rc<Texture>, pub tiles: Rc<Texture>, pub flags: Rc<Texture>, pub stone_body: Rc<Materiau>, roofs: HashMap<u32, Rc<Materiau>>, atlases: HashMap<(u32, u32), Rc<Texture>> }
impl Atelier {
    pub fn new() -> Atelier {
        let t = |d| Texture::new(Rc::new(d));
        let stone = t(textures::stone());
        Atelier { geos: Geos::new(), parts: HashMap::new(), stone_body: Rc::new(Materiau { map: Some(stone.clone()), ..paint(0xffffff) }), stone, plank: t(textures::plank()), tile: t(textures::tile()), tiles: t(textures::terrace(true)), flags: t(textures::terrace(false)), roofs: HashMap::new(), atlases: HashMap::new() }
    }
    pub fn roof(&mut self, colour: u32) -> Rc<Materiau> { let t = self.tile.clone(); self.roofs.entry(colour).or_insert_with(|| Rc::new(Materiau { map: Some(t), ..paint(colour) })).clone() }
    pub fn atlas(&mut self, stucco: u32, frame: u32) -> Rc<Texture> { self.atlases.entry((stucco, frame)).or_insert_with(|| Texture::new(Rc::new(textures::atlas(stucco, frame)))).clone() }
    pub fn terrace(&self, kind: &str) -> Rc<Texture> { match kind { "planks" => self.plank.clone(), "tiles" => self.tiles.clone(), _ => self.flags.clone() } }
}

// kit.fence: posts (props) and the ropes between them, sagging, one mesh
pub fn fence(scene: &mut Scene, props: &mut Vec<Prop>, segments: &[[[f64; 2]; 2]], y: f64) {
    fence_posts(props, segments, y);
    let hf = |a: f64, b: f64| hash(a as i32, b as i32); // hash on JS numbers: Math.imul truncates them
    let mut ropes = vec![];
    for &[a, b] in segments {
        let (n, f, at) = fence_spans(a, b);
        for k in 0..n {
            let (p, q) = (at(f(k)), at(f(k + 1)));
            let (sag, yp, yq) = (0.08 + hf(a[0] + k as f64, b[1]) * 0.16, y + 0.92 * post_tall(p), y + 0.92 * post_tall(q));
            ropes.push(solid(&Forme::tube(&Bezier3 { v0: [p[0], yp, p[1]], v1: [(p[0] + q[0]) / 2.0, (yp + yq) / 2.0 - 2.0 * sag, (p[1] + q[1]) / 2.0], v2: [q[0], yq, q[1]] }, 8, 0.04, 4)));
        }
    }
    if ropes.is_empty() { return }
    let o = scene.add(Objet::mesh(Rc::new(Forme::merge_geometries(&ropes, false)), Rc::new(paint(0xC8B080))));
    o.cast = true;
}

/// kit.instances: by block in the order the list first meets them; far: the plain box drawn past LOD_D (lod 2), the rounded one near (lod 1)
pub fn instances(scene: &mut Scene, geo: &Rc<Forme>, mat: &Rc<Materiau>, list: &[(Mat4, Option<u32>)], shadow: bool, proxy: Option<(&Rc<Forme>, &Rc<Materiau>)>, far: Option<&Rc<Forme>>, cat: &'static str) {
    let cell = if far.is_some() { LOD_CELL } else { CHUNK };
    let mut by: Vec<((i64, i64), Vec<usize>)> = vec![];
    for (k, (m, _)) in list.iter().enumerate() {
        let key = ((m[12] / cell).floor() as i64, (m[14] / cell).floor() as i64);
        match by.iter_mut().find(|(b, _)| *b == key) { Some((_, v)) => v.push(k), None => by.push((key, vec![k])) }
    }
    for (_, ks) in by {
        let ms: Vec<Mat4> = ks.iter().map(|&k| list[k].0).collect();
        let cols = if ks.iter().any(|&k| list[k].1.is_some()) { Some(ks.iter().map(|&k| list[k].1.map_or([0.0; 3], lin)).collect()) } else { None }; // three's instanceColor starts at 0
        let mut o = Objet::mesh(geo.clone(), mat.clone());
        (o.cat, o.cast, o.recv, o.inst, o.inst_col) = (cat, shadow && proxy.is_none(), true, Some(ms.clone()), cols.clone());
        if far.is_some() { o.lod = 1; }
        scene.add(o);
        if let Some(f) = far {
            let mut o = Objet::mesh(f.clone(), mat.clone());
            (o.cat, o.recv, o.lod, o.inst, o.inst_col) = (cat, true, 2, Some(ms.clone()), cols);
            scene.add(o);
        }
        if let (true, Some((pg, pm))) = (shadow, proxy) {
            let mut o = Objet::mesh(pg.clone(), pm.clone());
            (o.cat, o.cast, o.shadow_only, o.inst) = (cat, true, true, Some(ms));
            scene.add(o);
        }
    }
}

/// kit.build's stones and blocks (the props: props.rs)
pub fn build_stones(scene: &mut Scene, g: &Geos, parts: &Parts) {
    let named = |n: &str| Rc::new(Materiau { name: n.into(), ..paint(0xffffff) }); // shortcut: the name tells monde/ to round them as roundedBlocks does (not done there yet), when the shader learns it
    let (sm, bm) = (named("rounded-stones"), named("rounded-blocks"));
    let l = |v: &[(Mat4, u32)]| -> Vec<(Mat4, Option<u32>)> { v.iter().map(|(m, c)| (*m, Some(*c))).collect() };
    instances(scene, &g.stones, &sm, &l(&parts.stones), true, Some((&g.boxe, &g.proxy)), Some(&g.boxe), "decor");
    if !parts.blocks.is_empty() { instances(scene, &g.blocks, &bm, &l(&parts.blocks), true, Some((&g.boxe, &g.proxy)), Some(&g.boxe), "decor"); }
}

// the props the debug's perf panel counts as vegetation
const VEG: [&str; 33] = ["bush", "shrub", "tuft", "tree", "pine", "agave", "log", "fronds", "fungus", "planter", "ivy", "palm", "deadtree", "deadpalm", "stump", "branch", "twig", "mushroom", "cactus", "fir", "stripetree", "bareshrub", "budtree", "birch", "bulbtree", "giant", "pot", "moss", "flowers", "rush", "bracken", "dry", "patch"];
/// kit.build: the stones and blocks, then the props, one instanced mesh per part of each prop (and per block), each instance its part's colour a little off
pub fn build(scene: &mut Scene, at: &mut Atelier, parts: &Parts) {
    build_stones(scene, &at.geos, parts);
    let mut by: Vec<(&'static str, Vec<&Prop>)> = vec![];
    for p in &parts.props { match by.iter_mut().find(|(n, _)| *n == p.name) { Some((_, l)) => l.push(p), None => by.push((p.name, vec![p])) } }
    for (name, list) in by {
        for (n, part) in props::props()[name].iter().enumerate() {
            let geo = at.parts.entry((name, n)).or_insert_with(|| Rc::new(part.geo.clone())).clone();
            let l: Vec<(Mat4, Option<u32>)> = list.iter().enumerate().map(|(k, p)| (place(p.x, p.y, p.z, p.s, p.s, p.s, p.ry), Some(shade(part.colour, (hash(k as i32, n as i32 + 40) - 0.5) * 0.16)))).collect();
            instances(scene, &geo, &Rc::new(props::materiau(part)), &l, name != "mat", None, None, if VEG.contains(&name) { "veg" } else { "decor" });
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::fabrique::scene::Objet;
    // outils/recenser-monde.mjs's census of a mesh: counts, weighted sums, box in the world, flags
    pub(crate) fn census(o: &Objet) -> serde_json::Value {
        let r3 = |v: f64| (v * 1000.0).round() / 1000.0; // shortcut: Rust's round is half away from zero, JS's half up: differs only on exact negative halves
        let sum = |a: Vec<f32>| -> Option<f64> { if a.is_empty() { None } else { Some(r3(a.iter().enumerate().fold(0.0, |s, (i, v)| s + *v as f64 * ((i % 7) + 1) as f64))) } };
        let g = &o.geo;
        let (lo, hi) = g.pos.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), p| ([0, 1, 2].map(|i| lo[i].min(p[i] as f64)), [0, 1, 2].map(|i| hi[i].max(p[i] as f64))));
        let mut b = ([f64::MAX; 3], [f64::MIN; 3]);
        for m in o.inst.clone().unwrap_or(vec![o.matrix]) {
            for c in 0..8 { // Box3.applyMatrix4: the 8 corners
                let p = [if c & 1 > 0 { hi[0] } else { lo[0] }, if c & 2 > 0 { hi[1] } else { lo[1] }, if c & 4 > 0 { hi[2] } else { lo[2] }];
                let w = [0, 1, 2].map(|i| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i]);
                for i in 0..3 { b.0[i] = b.0[i].min(w[i]); b.1[i] = b.1[i].max(w[i]); }
            }
        }
        serde_json::json!({ "n": o.inst.as_ref().map_or(1, |v| v.len()), "verts": g.pos.len(), "idx": g.idx.as_ref().map(|i| i.len()), "groups": g.groups.len(),
            "pos": sum(g.pos.concat()), "nor": sum(g.nor.concat()), "uv": sum(g.uv.concat()), "col": sum(g.col.concat()),
            "box": (b.0.iter().chain(&b.1).map(|v| r3(*v)).collect::<Vec<_>>()), "cast": o.cast, "recv": o.recv, "lod": o.lod, "shadowOnly": o.shadow_only,
            "inst": o.inst.as_ref().map(|v| r3(v.iter().flat_map(|m| m.map(|x| x as f32)).enumerate().fold(0.0, |s, (i, v)| s + v as f64 * ((i % 7) + 1) as f64))) })
    }
    // as pareil, objects too, numbers within the census's rounding (sums kept to 3 decimals, f32 sums over 10⁵ terms)
    pub(crate) fn proche(a: &serde_json::Value, b: &serde_json::Value) -> bool {
        use serde_json::Value::*;
        match (a, b) {
            (Number(x), Number(y)) => { let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap()); (x - y).abs() <= 2e-3 + 1e-6 * y.abs() }
            (Array(x), Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| proche(x, y)),
            (Object(x), Object(y)) => y.iter().all(|(k, v)| x.get(k).is_some_and(|u| proche(u, v))),
            _ => a == b,
        }
    }
    #[test]
    fn pierres_comme_le_js() {
        // kit.build of the town's kerbs (stones) and edgings (as blocks), against temoins/kit.json's census of the JS's
        let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/kit.json")).unwrap()).unwrap();
        let st = |k: &str| -> Vec<(Mat4, u32)> { j[k].as_array().unwrap().iter().map(|e| (serde_json::from_value::<Mat4>(e[0].clone()).unwrap(), e[1].as_u64().unwrap() as u32)).collect() };
        let parts = Parts { stones: st("kerbs"), blocks: st("edgingOut"), ..Default::default() };
        let mut s = Scene::default();
        build_stones(&mut s, &Geos::new(), &parts);
        let want = j["build"].as_array().unwrap();
        assert_eq!(s.objets.len(), want.len());
        for (o, w) in s.objets.iter().zip(want) {
            let c = census(o);
            assert!(proche(&c, &w["c"]), "{c}\n≠ {}", w["c"]);
            let col = o.inst_col.as_ref().map(|v| v.concat().iter().enumerate().fold(0.0, |s, (i, v)| s + *v as f64 * ((i % 7) + 1) as f64));
            assert!(proche(&serde_json::json!(col), &w["col"]), "couleurs {col:?} ≠ {}", w["col"]);
            assert_eq!(o.mats[0].kind, w["mat"].as_str().unwrap());
        }
    }
}
