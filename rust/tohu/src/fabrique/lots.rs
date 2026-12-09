// kit.js batch: the still decor in few draws (02/12): paint() makes a material per call, so a market stall's 14 pieces were 14 draws, and as many again in the shadow pass.
// Meshes that never move, with alike materials (same kind, colour, textures, settings), are merged in world space, one mesh per 64 m block (culling kept). What moves, glows,
// is see-through, mirrored or carries userData of its own stays apart. After smoothWorld (final normals), before bakeAO (it patches what it finds).
// The JS's notions here: userData.lod, shadowOnly (and its layer) are lod, shadow_only; userData.cat is cat ("decor" for none); the `moves` groups are the rope bridges (pont)
// and the canal's falling bridge ("pont-faible"); hidden is !visible; a material's uuid is its Rc. No world mesh is unculled or drawn by an onBeforeRender but the water (cat).
use super::batir::CHUNK;
use super::formes::{Forme, Mat4, V3};
use super::scene::{Materiau, Objet, Scene};
use std::collections::HashMap;
use std::rc::Rc;

const UNFOLD: usize = 2000; // vertices, all copies together (the JS's ?unfold=)

// three's Vector3.applyMatrix4
fn at(e: &Mat4, [x, y, z]: V3) -> V3 {
    let w = 1.0 / (e[3] * x + e[7] * y + e[11] * z + e[15]);
    [(e[0] * x + e[4] * y + e[8] * z + e[12]) * w, (e[1] * x + e[5] * y + e[9] * z + e[13]) * w, (e[2] * x + e[6] * y + e[10] * z + e[14]) * w]
}
// Matrix4.determinant's sign: the upper 3 × 3's, the same for an affine matrix (the world's all are)
fn mirrored(m: &Mat4) -> bool { m[0] * (m[5] * m[10] - m[6] * m[9]) - m[4] * (m[1] * m[10] - m[2] * m[9]) + m[8] * (m[1] * m[6] - m[2] * m[5]) < 0.0 }
// Color.getHex: linear → sRGB, ×255 rounded
fn hex(c: [f32; 3]) -> u32 {
    c.iter().fold(0, |h, &v| { let v = v as f64; let s = if v < 0.0031308 { v * 12.92 } else { 1.055 * v.powf(0.41666) - 0.055 }; h << 8 | ((s * 255.0).clamp(0.0, 255.0) + 0.5).floor() as u32 })
}
// the JS's onBeforeCompile on a material: the wind's sway (vent), the ground's kinds (sol), roundedBlocks (the stones' and blocks' names), the fog's (own_fog)
fn patched(m: &Materiau) -> bool { m.vent != 0 || m.sol.is_some() || m.name.starts_with("rounded-") || m.own_fog }
// a glow may be breathed on (desert): kept to itself
fn mkey(m: &Rc<Materiau>) -> String {
    if m.kind != "MeshStandardMaterial" || patched(m) || hex(m.emissive) != 0 { return format!("{:p}", Rc::as_ptr(m)) }
    format!("{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{:?}", m.kind, m.flat, m.rough, m.metal, m.opacity, m.side, m.vcol, m.alpha_test, m.depth_write, m.fog, hex(m.color), m.map.as_ref().map(Rc::as_ptr))
}
fn own(m: &Rc<Materiau>) -> bool { mkey(m) == format!("{:p}", Rc::as_ptr(m)) }
// every attribute a Float32Array of its own size here: which are there, indexed or not
fn gkey(g: &Forme) -> [bool; 5] { [g.idx.is_some(), !g.col.is_empty(), !g.nor.is_empty(), !g.pos.is_empty(), !g.uv.is_empty()] }
// no userData but KEEP's (rock; cat for an instanced prop), shown, on layer 0
fn ok(o: &Objet, cat: bool) -> bool { o.lod == 0 && !o.shadow_only && (cat || o.cat == "decor") && !o.hidden && o.pont.is_none() && o.name != "pont-faible" }
// shortcut: a JS group (a market stall) is still when all its meshes are and takes its block from its box; here each mesh on its own: the stalls lie inside one block,
// carry a group when one straddles two
fn still(o: &Objet) -> bool { ok(o, false) && o.inst.is_none() && o.mats.iter().all(|m| !m.transparent) }
// the instanced props with few vertices in all (a lamp, a crate, three tufts): one draw each was dear for so little; unfolded, each copy its own colour in its vertices,
// into the block's merge (02/12; BatchedMesh tried: on ANGLE Metal each copy is a draw of its own, the GPU 8.5 → 17 ms). Instanced, all its copies lie in one 64 m block
fn small(o: &Objet) -> bool {
    o.inst.as_ref().is_some_and(|v| v.len() * o.geo.pos.len() <= UNFOLD) && ok(o, true) && o.mats.len() == 1 && !o.mats[0].transparent && !own(&o.mats[0]) && o.inst_seed.is_none()
}
// Box3.setFromObject(mesh).getCenter: the geometry's box, its 8 corners in the world
fn centre(o: &Objet) -> V3 {
    let (lo, hi) = o.geo.pos.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), p| ([0, 1, 2].map(|i| lo[i].min(p[i] as f64)), [0, 1, 2].map(|i| hi[i].max(p[i] as f64))));
    let mut b = ([f64::MAX; 3], [f64::MIN; 3]);
    for c in 0..8 {
        let w = at(&o.matrix, [if c & 1 > 0 { hi[0] } else { lo[0] }, if c & 2 > 0 { hi[1] } else { lo[1] }, if c & 4 > 0 { hi[2] } else { lo[2] }]);
        for i in 0..3 { b.0[i] = b.0[i].min(w[i]); b.1[i] = b.1[i].max(w[i]); }
    }
    [0, 1, 2].map(|i| (b.0[i] + b.1[i]) * 0.5)
}
// InstancedMesh.computeBoundingSphere's centre: the geometry's sphere by each instance (f32 matrices), Sphere.union after Sphere.union
fn sphere(g: &Forme, ms: &[Mat4]) -> V3 {
    let (lo, hi) = g.pos.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), p| ([0, 1, 2].map(|i| lo[i].min(p[i] as f64)), [0, 1, 2].map(|i| hi[i].max(p[i] as f64))));
    let c0 = [0, 1, 2].map(|i| (lo[i] + hi[i]) * 0.5);
    let d2 = |a: V3, b: V3| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
    let r0 = g.pos.iter().fold(0.0f64, |m, p| m.max(d2(c0, p.map(|v| v as f64)))).sqrt();
    let (mut c, mut r) = ([0.0; 3], -1.0);
    let expand = |c: &mut V3, r: &mut f64, p: V3| { // expandByPoint
        let v = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let l2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        if l2 > *r * *r { let l = l2.sqrt(); let d = (l - *r) * 0.5; for i in 0..3 { c[i] += v[i] * (d / l); } *r += d; }
    };
    for m in ms {
        let sc = at(m, c0);
        let sr = r0 * [m[0] * m[0] + m[1] * m[1] + m[2] * m[2], m[4] * m[4] + m[5] * m[5] + m[6] * m[6], m[8] * m[8] + m[9] * m[9] + m[10] * m[10]].iter().fold(f64::MIN, |a, &b| a.max(b)).sqrt();
        if sr < 0.0 { continue }
        if r < 0.0 { (c, r) = (sc, sr); continue }
        if c == sc { r = r.max(sr); continue }
        let v = [sc[0] - c[0], sc[1] - c[1], sc[2] - c[2]];
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let v = v.map(|x| x / l * sr); // setLength: divideScalar(length) then multiplyScalar
        expand(&mut c, &mut r, [sc[0] + v[0], sc[1] + v[1], sc[2] + v[2]]);
        expand(&mut c, &mut r, [sc[0] - v[0], sc[1] - v[1], sc[2] - v[2]]);
    }
    c
}
// one material's share of a multi-material geometry
fn part(g: &Forme, (start, count, _): (usize, usize, usize)) -> Forme {
    if let Some(ix) = &g.idx { return Forme { idx: Some(ix[start..start + count].to_vec()), groups: vec![], ..g.clone() } }
    let s = |a: &Vec<[f32; 3]>| if a.is_empty() { vec![] } else { a[start..start + count].to_vec() };
    Forme { pos: s(&g.pos), nor: s(&g.nor), uv: if g.uv.is_empty() { vec![] } else { g.uv[start..start + count].to_vec() }, col: s(&g.col), idx: None, groups: vec![] }
}

struct Bucket { m: Rc<Materiau>, shadow: (bool, bool), cat: &'static str, list: Vec<(Option<usize>, Mat4, Forme)> } // (the mesh it comes from, unless an unfolded copy; its matrix; its geometry)

/// kit.batch on the smoothed world: the still meshes merged by 64 m block and alike material, removed from the scene, the merges added after what is left ("batch",
/// then "batch-rest": a multi-material mesh merged in part, its other parts each on their own). rocks: the indices kit.smoothWorld read, moved with what is left
pub fn batch(scene: &mut Scene, rocks: &mut Vec<usize>) {
    let mut buckets: Vec<Bucket> = vec![];
    let mut keys: HashMap<((i64, i64), String, [bool; 5], bool, bool, &'static str), usize> = HashMap::new();
    let mut put = |block: (i64, i64), src: Option<usize>, w: Mat4, cast: bool, recv: bool, cat: &'static str, g: Forme, m: Rc<Materiau>| {
        let k = *keys.entry((block, mkey(&m), gkey(&g), cast, recv, cat)).or_insert_with(|| { buckets.push(Bucket { m, shadow: (cast, recv), cat, list: vec![] }); buckets.len() - 1 });
        buckets[k].list.push((src, w, g));
        k
    };
    let mut vc: HashMap<*const Materiau, Rc<Materiau>> = HashMap::new();
    let mut unfolded = vec![];
    for (k, top) in scene.objets.iter().enumerate() {
        if small(top) {
            let mats: Vec<Mat4> = top.inst.as_ref().unwrap().iter().map(|m| m.map(|x| x as f32 as f64)).collect(); // instanceMatrix: a Float32Array; the top's matrixWorld the identity
            if mats.iter().any(mirrored) { continue }
            let (g0, n) = (&top.geo, top.geo.pos.len());
            let c = sphere(g0, &mats);
            let block = ((c[0] / CHUNK).floor() as i64, (c[2] / CHUNK).floor() as i64);
            let m = top.mats[0].clone();
            let tint = vc.entry(Rc::as_ptr(&m)).or_insert_with(|| if m.vcol { m.clone() } else { Rc::new(Materiau { vcol: true, ..(*m).clone() }) }).clone();
            let mut bk = 0;
            for (i, w) in mats.into_iter().enumerate() {
                let col = top.inst_col.as_ref().map_or([1.0; 3], |c| c[i].map(|v| v as f64));
                let from = |v: usize, j: usize| g0.col.get(v).map_or(1.0, |c| c[j] as f64);
                let g = Forme { col: (0..n).map(|v| [0, 1, 2].map(|j| (col[j] * from(v, j)) as f32)).collect(), ..(**g0).clone() };
                bk = put(block, None, w, top.cast, top.recv, top.cat, g, tint.clone());
            }
            unfolded.push((k, bk)); // an unfolded copy is never left alone: its mesh's copies share one bucket
            continue;
        }
        if !still(top) || mirrored(&top.matrix) { continue } // mirrored: its faces would turn inside out once baked
        let c = centre(top);
        let block = ((c[0] / CHUNK).floor() as i64, (c[2] / CHUNK).floor() as i64);
        if top.mats.len() > 1 { for gr in &top.geo.groups { put(block, Some(k), top.matrix, top.cast, top.recv, top.cat, part(&top.geo, *gr), top.mats[gr.2].clone()); } }
        else { put(block, Some(k), top.matrix, top.cast, top.recv, top.cat, (*top.geo).clone(), top.mats[0].clone()); }
    }
    let world = |w: &Mat4, g: &Forme| Forme { groups: vec![], ..g.clone().apply_matrix4(w) };
    let add = |g: Forme, b: &Bucket, name: &str| { let mut o = Objet::mesh(Rc::new(g), b.m.clone()); (o.cast, o.recv, o.name, o.cat) = (b.shadow.0, b.shadow.1, name.into(), b.cat); o };
    let (mut done, mut alone, mut out) = (vec![false; scene.objets.len()], vec![], vec![]); // the meshes merged (in whole or in part), the pieces left on their own
    for (bi, b) in buckets.iter().enumerate() {
        if b.list.len() < 2 { alone.push(bi); continue }
        out.push(add(Forme::merge_geometries(&b.list.iter().map(|(_, w, g)| world(w, g)).collect::<Vec<_>>(), false), b, "batch"));
        for (src, _, _) in &b.list { if let Some(k) = src { done[*k] = true; } }
    }
    for (k, bk) in unfolded { if buckets[bk].list.len() > 1 { done[k] = true; } }
    // a multi-material mesh merged in part: its other parts each on their own, else drawn twice
    for bi in alone { let b = &buckets[bi]; let (src, w, g) = &b.list[0]; if src.is_some_and(|k| done[k]) { out.push(add(world(w, g), b, "batch-rest")); } }
    let mut n = 0;
    let moved: Vec<Option<usize>> = done.iter().map(|&d| if d { None } else { n += 1; Some(n - 1) }).collect();
    *rocks = rocks.iter().filter_map(|&k| moved[k]).collect(); // a merged rock is no longer one (the JS's userData stays behind)
    let mut k = 0;
    scene.objets.retain(|_| { k += 1; !done[k - 1] });
    scene.objets.extend(out);
}
