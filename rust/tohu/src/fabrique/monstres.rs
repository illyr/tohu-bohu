// jeu/monstres.js in Rust: the four sleeping monsters and the god Tohu-Bohu, built part by part as the JS (pivots, chamfered boxes, balls, cones, spikes, sheets),
// then smoothed as it did: lissify (each joint's parts melted into signed distances, baked by lisse.rs), bake (a joint's meshes merged by material), soften
// (creased normals); written as assets/monstres.bin and dieu.bin (outils/exporter-monstres.mjs's format) for monstres/ and dieu/ to load.
use super::formes::{compose, quat_from_unit_vectors, Forme, Mat4, Quat, Trace, V3};
use super::lisse::{self, hypot, Layer, Sdf};
use super::scene::lin;
use crate::monde::fichier::{self, Fichier, Geo, Mat};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

type N = usize; // a node
type M = usize; // a material

#[derive(Clone, Copy, PartialEq)]
enum Sorte { Paint, Glow, Smooth } // kit.paint (flat-shaded standard), MeshBasicMaterial, lisse.SMOOTH
#[derive(Clone, Copy)]
struct Matiere { sorte: Sorte, hex: u32, emissive: u32, opacity: f64, transparent: bool, side: u8 }
// what shape() reads of a mesh: the box's size, the ball's radius, the cone or cylinder's (bottom, top, height); Autre: a sphere cap, a sheet
#[derive(Clone, Copy)]
enum Prim { Boite([f64; 3]), Ico(f64), Cup(f64, f64, f64), Autre }
struct Maille { geo: Forme, prim: Prim, mat: M, keep: bool }
struct Noeud { pos: V3, q: Quat, s: V3, visible: bool, kids: Vec<N>, mesh: Option<Maille>, abs: V3 }

// ---- three's maths the JS leans on
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn len(a: V3) -> f64 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn normalize(a: V3) -> V3 { let l = len(a); let k = 1.0 / if l == 0.0 { 1.0 } else { l }; [a[0] * k, a[1] * k, a[2] * k] }
fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
// Quaternion.setFromEuler, order XYZ (rotation.set)
fn euler(r: V3) -> Quat {
    let (c1, c2, c3, s1, s2, s3) = ((r[0] / 2.0).cos(), (r[1] / 2.0).cos(), (r[2] / 2.0).cos(), (r[0] / 2.0).sin(), (r[1] / 2.0).sin(), (r[2] / 2.0).sin());
    [s1 * c2 * c3 + c1 * s2 * s3, c1 * s2 * c3 - s1 * c2 * s3, c1 * c2 * s3 + s1 * s2 * c3, c1 * c2 * c3 - s1 * s2 * s3]
}
// Matrix4.invert, three r170's cofactors
fn invert(te: &Mat4) -> Mat4 {
    let [n11, n21, n31, n41, n12, n22, n32, n42, n13, n23, n33, n43, n14, n24, n34, n44] = *te;
    let t11 = n23 * n34 * n42 - n24 * n33 * n42 + n24 * n32 * n43 - n22 * n34 * n43 - n23 * n32 * n44 + n22 * n33 * n44;
    let t12 = n14 * n33 * n42 - n13 * n34 * n42 - n14 * n32 * n43 + n12 * n34 * n43 + n13 * n32 * n44 - n12 * n33 * n44;
    let t13 = n13 * n24 * n42 - n14 * n23 * n42 + n14 * n22 * n43 - n12 * n24 * n43 - n13 * n22 * n44 + n12 * n23 * n44;
    let t14 = n14 * n23 * n32 - n13 * n24 * n32 - n14 * n22 * n33 + n12 * n24 * n33 + n13 * n22 * n34 - n12 * n23 * n34;
    let det = n11 * t11 + n21 * t12 + n31 * t13 + n41 * t14;
    if det == 0.0 { return [0.0; 16]; }
    let d = 1.0 / det;
    [t11 * d, (n24 * n33 * n41 - n23 * n34 * n41 - n24 * n31 * n43 + n21 * n34 * n43 + n23 * n31 * n44 - n21 * n33 * n44) * d,
     (n22 * n34 * n41 - n24 * n32 * n41 + n24 * n31 * n42 - n21 * n34 * n42 - n22 * n31 * n44 + n21 * n32 * n44) * d,
     (n23 * n32 * n41 - n22 * n33 * n41 - n23 * n31 * n42 + n21 * n33 * n42 + n22 * n31 * n43 - n21 * n32 * n43) * d,
     t12 * d, (n13 * n34 * n41 - n14 * n33 * n41 + n14 * n31 * n43 - n11 * n34 * n43 - n13 * n31 * n44 + n11 * n33 * n44) * d,
     (n14 * n32 * n41 - n12 * n34 * n41 - n14 * n31 * n42 + n11 * n34 * n42 + n12 * n31 * n44 - n11 * n32 * n44) * d,
     (n12 * n33 * n41 - n13 * n32 * n41 + n13 * n31 * n42 - n11 * n33 * n42 - n12 * n31 * n43 + n11 * n32 * n43) * d,
     t13 * d, (n14 * n23 * n41 - n13 * n24 * n41 - n14 * n21 * n43 + n11 * n24 * n43 + n13 * n21 * n44 - n11 * n23 * n44) * d,
     (n12 * n24 * n41 - n14 * n22 * n41 + n14 * n21 * n42 - n11 * n24 * n42 - n12 * n21 * n44 + n11 * n22 * n44) * d,
     (n13 * n22 * n41 - n12 * n23 * n41 - n13 * n21 * n42 + n11 * n23 * n42 + n12 * n21 * n43 - n11 * n22 * n43) * d,
     t14 * d, (n13 * n24 * n31 - n14 * n23 * n31 + n14 * n21 * n33 - n11 * n24 * n33 - n13 * n21 * n34 + n11 * n23 * n34) * d,
     (n14 * n22 * n31 - n12 * n24 * n31 - n14 * n21 * n32 + n11 * n24 * n32 + n12 * n21 * n34 - n11 * n22 * n34) * d,
     (n12 * n23 * n31 - n13 * n22 * n31 + n13 * n21 * n32 - n11 * n23 * n32 - n12 * n21 * n33 + n11 * n22 * n33) * d]
}
fn apply_m4(e: &Mat4, [x, y, z]: V3) -> V3 {
    let w = 1.0 / (e[3] * x + e[7] * y + e[11] * z + e[15]);
    [(e[0] * x + e[4] * y + e[8] * z + e[12]) * w, (e[1] * x + e[5] * y + e[9] * z + e[13]) * w, (e[2] * x + e[6] * y + e[10] * z + e[14]) * w]
}
// geometry.boundingBox.applyMatrix4(m): its 8 corners moved, their box
fn bbox(g: &Forme, m: &Mat4) -> [V3; 2] {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in &g.pos { for i in 0..3 { lo[i] = lo[i].min(p[i] as f64); hi[i] = hi[i].max(p[i] as f64); } }
    let (mut a, mut b) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for k in 0..8 {
        let c = apply_m4(m, [if k & 4 != 0 { hi[0] } else { lo[0] }, if k & 2 != 0 { hi[1] } else { lo[1] }, if k & 1 != 0 { hi[2] } else { lo[2] }]);
        for i in 0..3 { a[i] = a[i].min(c[i]); b[i] = b[i].max(c[i]); }
    }
    [a, b]
}
fn matrix(n: &Noeud) -> Mat4 { compose(n.pos, n.q, n.s) }

// ---- the builder: monstres.js's put, box, ball, cone, cyl, spike, stick, sheet, oval, pivot; a RefCell so calls nest as the JS's arguments
pub struct Atelier { n: RefCell<Vec<Noeud>>, m: RefCell<Vec<Matiere>>, bevel: Forme }
const SMOOTH: M = 0;
const O: V3 = [0.0; 3];
impl Atelier {
    fn new() -> Atelier {
        let b = 0.22; // BEVEL = kit.chamfer(0.22)
        let s = 0.5 - b;
        let bevel = Forme::extrude(&Trace::from_points(&[[-s, -s], [s, -s], [s, s], [-s, s]]), 1.0 - 2.0 * b, 1, 12, Some((b, b, 1))).translate(0.0, 0.0, b - 0.5);
        Atelier { n: RefCell::new(vec![]), m: RefCell::new(vec![Matiere { sorte: Sorte::Smooth, hex: 0xffffff, emissive: 0, opacity: 1.0, transparent: false, side: 0 }]), bevel }
    }
    fn mat(&self, x: Matiere) -> M { let mut m = self.m.borrow_mut(); m.push(x); m.len() - 1 }
    fn paint(&self, hex: u32) -> M { self.mat(Matiere { sorte: Sorte::Paint, hex, emissive: 0, opacity: 1.0, transparent: false, side: 0 }) }
    fn ice(&self, hex: u32) -> M { self.mat(Matiere { sorte: Sorte::Paint, hex, emissive: 0, opacity: 0.85, transparent: true, side: 0 }) }
    fn glow(&self, hex: u32) -> M { self.mat(Matiere { sorte: Sorte::Glow, hex, emissive: 0, opacity: 1.0, transparent: false, side: 0 }) }
    fn node(&self, x: Noeud) -> N { let mut n = self.n.borrow_mut(); n.push(x); n.len() - 1 }
    fn put(&self, geo: Forme, prim: Prim, mat: M, p: V3, r: V3) -> N {
        self.node(Noeud { pos: p, q: euler(r), s: [1.0; 3], visible: true, kids: vec![], mesh: Some(Maille { geo, prim, mat, keep: false }), abs: O })
    }
    fn bx(&self, w: f64, h: f64, d: f64, m: M, p: V3) -> N { self.bxr(w, h, d, m, p, O) }
    fn bxr(&self, w: f64, h: f64, d: f64, m: M, p: V3, r: V3) -> N { self.put(self.bevel.clone().scale(w, h, d), Prim::Boite([w, h, d]), m, p, r) }
    fn ball(&self, r: f64, m: M, p: V3) -> N { self.ballx(r, m, p, [1.0; 3], 1) }
    fn ballx(&self, r: f64, m: M, p: V3, s: V3, det: usize) -> N { let n = self.put(Forme::icosahedron(r, det), Prim::Ico(r), m, p, O); self.n.borrow_mut()[n].s = s; n }
    fn bs(&self, r: f64, m: M, p: V3, s: V3) -> N { self.ballx(r, m, p, s, 1) }
    fn cone(&self, r: f64, h: f64, m: M, p: V3, n: usize) -> N { self.put(Forme::cone(r, h, n, 1, false, 0.0, TAU), Prim::Cup(r, 0.0, h), m, p, O) }
    fn cyl(&self, r0: f64, r1: f64, h: f64, m: M, p: V3, r: V3) -> N { self.put(Forme::cylinder(r1, r0, h, 8, 1, false, 0.0, TAU), Prim::Cup(r0, r1, h), m, p, r) } // r0 at the bottom
    fn aim(&self, id: N, a: V3, d: V3, l: f64) -> N {
        let dd = normalize(d);
        let mut ns = self.n.borrow_mut();
        ns[id].q = quat_from_unit_vectors([0.0, 1.0, 0.0], dd);
        ns[id].pos = [a[0] + dd[0] * (l / 2.0), a[1] + dd[1] * (l / 2.0), a[2] + dd[2] * (l / 2.0)];
        id
    }
    fn spike(&self, r: f64, h: f64, m: M, a: V3, d: V3, n: usize) -> N { let id = self.put(Forme::cone(r, h, n, 1, false, 0.0, TAU), Prim::Cup(r, 0.0, h), m, O, O); self.aim(id, a, d, h) }
    fn stick(&self, r0: f64, r1: f64, m: M, a: V3, b: V3, n: usize) -> N {
        let d = sub(b, a);
        let l = len(d);
        let id = self.put(Forme::cylinder(r1, r0, l, n, 1, false, 0.0, TAU), Prim::Cup(r0, r1, l), m, O, O);
        self.aim(id, a, d, l)
    }
    // a fan from the first point, each triangle cut in 8 and sagging between its outer corners
    fn sheet(&self, m: M, p: &[V3]) -> N {
        let mut dn = normalize(cross(sub(p[1], p[0]), sub(p[p.len() - 1], p[0])));
        if dn[1] > 0.0 { dn = [-dn[0], -dn[1], -dn[2]]; }
        let n = 8;
        let mut pos: Vec<[f32; 3]> = vec![];
        for k in 1..p.len() - 1 {
            let (a, ab, ac, sag) = (p[0], sub(p[k], p[0]), sub(p[k + 1], p[0]), 0.2 * len(sub(p[k], p[k + 1])));
            let at = |i: usize, j: usize| { let (u, v) = (i as f64 / n as f64, j as f64 / n as f64); let w = sag * 4.0 * u * v; std::array::from_fn(|c| (a[c] + ab[c] * u + ac[c] * v + dn[c] * w) as f32) };
            for i in 0..n { for j in 0..n - i {
                pos.extend([at(i, j), at(i + 1, j), at(i, j + 1)]);
                if j < n - i - 1 { pos.extend([at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]); }
            } }
        }
        let mut g = Forme { pos, ..Default::default() };
        g.compute_vertex_normals();
        self.put(g, Prim::Autre, m, O, O)
    }
    fn oval(&self, w: f64, h: f64, d: f64, m: M, p: V3, r: V3) -> N { let n = self.ballx(0.5, m, p, [w, h, d], 3); self.n.borrow_mut()[n].q = euler(r); n }
    fn pivot(&self, p: V3, kids: &[N]) -> N { self.node(Noeud { pos: p, q: [0.0, 0.0, 0.0, 1.0], s: [1.0; 3], visible: true, kids: kids.to_vec(), mesh: None, abs: O }) }
    fn add(&self, parent: N, kid: N) { self.n.borrow_mut()[parent].kids.push(kid); }
    fn keep(&self, n: N) -> N { self.n.borrow_mut()[n].mesh.as_mut().unwrap().keep = true; n }
    fn scale(&self, n: N, s: V3) -> N { self.n.borrow_mut()[n].s = s; n }
    fn quat(&self, n: N, q: Quat) -> N { self.n.borrow_mut()[n].q = q; n }
    fn at(&self, n: N, p: V3) -> N { self.n.borrow_mut()[n].pos = p; n }
    // the god's J: a joint at (x, y, z), its parts given in the world's coordinates
    fn j(&self, parent: N, x: f64, y: f64, z: f64, kids: &[N]) -> N {
        let pa = self.n.borrow()[parent].abs;
        let g = self.pivot([x - pa[0], y - pa[1], z - pa[2]], &[]);
        let mut ns = self.n.borrow_mut();
        ns[g].abs = [x, y, z];
        for &k in kids { for i in 0..3 { ns[k].pos[i] -= ns[g].abs[i]; } ns[g].kids.push(k); }
        ns[parent].kids.push(g);
        g
    }

    // grow: the body under a pivot, scaled, lissified, baked, softened
    fn grow(&self, body: N, s: f64, pas: f64) -> N {
        let g = self.pivot(O, &[body]);
        let (ns, ms) = (&mut *self.n.borrow_mut(), &*self.m.borrow());
        ns[body].s = [s; 3];
        lissify(ns, ms, body, pas);
        bake(ns, body);
        soften(ns, ms, body);
        g
    }
}

// shape(): a mesh's signed distance in its own frame, and its smallest size
fn shape(p: Prim) -> Option<(Box<dyn Fn(f64, f64, f64) -> f64>, f64)> {
    match p {
        Prim::Boite([w, h, d]) => {
            let r = 0.42 * w.min(h).min(d);
            let q = [w / 2.0 - r, h / 2.0 - r, d / 2.0 - r];
            Some((Box::new(move |x, y, z| { let (a, b, c) = (x.abs() - q[0], y.abs() - q[1], z.abs() - q[2]); hypot(&[a.max(0.0), b.max(0.0), c.max(0.0)]) + a.max(b).max(c).min(0.0) - r }), w.min(h).min(d)))
        }
        Prim::Ico(r) => Some((Box::new(move |x, y, z| hypot(&[x, y, z]) - r), 2.0 * r)),
        Prim::Cup(rb, rt, h) => { let rr = 0.2 * rb.min(h / 2.0); Some((lisse::cup([0.0, -h / 2.0, 0.0], h, rb.max(rr * 1.01), rt.max(rr * 1.01), rr).f, (2.0 * rb.max(rt)).min(h))) }
        Prim::Autre => None,
    }
}
// lissify: in each joint its plain painted parts melted together (lisse.bake), the small ones baked apart on finer grids, all one SMOOTH mesh
fn lissify(ns: &mut Vec<Noeud>, ms: &[Matiere], g: N, pas: f64) {
    struct Part { n: N, d: Sdf, c: u32, size: f64, vol: f64 }
    let mut parts: Vec<Part> = vec![];
    for c in ns[g].kids.clone() {
        let Some(m) = &ns[c].mesh else { lissify(ns, ms, c, pas); continue };
        let mt = ms[m.mat];
        if m.keep || mt.sorte != Sorte::Paint || mt.transparent || mt.emissive != 0 { continue; }
        let Some((f, size)) = shape(m.prim) else { continue };
        let mx = matrix(&ns[c]);
        let (e, s, bb) = (invert(&mx), ns[c].s[0].min(ns[c].s[1]).min(ns[c].s[2]), bbox(&m.geo, &mx));
        let d = lisse::sdf(move |x, y, z| f(e[0] * x + e[4] * y + e[8] * z + e[12], e[1] * x + e[5] * y + e[9] * z + e[13], e[2] * x + e[6] * y + e[10] * z + e[14]) * s, bb[0], bb[1]);
        parts.push(Part { n: c, d, c: mt.hex, size: size * s, vol: (0..3).fold(1.0, |a, i| a * (bb[1][i] - bb[0][i])) });
    }
    if parts.is_empty() { return; }
    let ext = |q: &Part| { let b = q.d.b.unwrap(); (0..3).map(|i| b[1][i] - b[0][i]).fold(f64::NEG_INFINITY, f64::max) };
    let big = parts.iter().map(ext).fold(f64::NEG_INFINITY, f64::max);
    let h = pas.max(0.14f64.min(big / 36.0));
    parts.sort_by(|a, b| b.vol.partial_cmp(&a.vol).unwrap()); // stable, as V8's
    let (mut main, mut small, mut used) = (vec![], vec![], vec![]);
    for q in parts {
        if !(q.size >= 3.0 * h || ext(&q) < 4.0 * q.size) { continue; } // a thin plate stays the chamfered box it was
        used.push(q.n);
        if q.size >= 3.0 * h { let k = 0.35f64.min(0.3 * q.size); main.push(Layer::new(q.d, q.c).k(k)); } else { small.push((q.size, Layer::new(q.d, q.c))); }
    }
    let mut geos = vec![];
    if !main.is_empty() { geos.push(lisse::bake(&main, h, 5000.0)); }
    for (size, l) in small { geos.push(lisse::bake(&[l], 0.008f64.max(size / if pas > 0.03 { 3.0 } else { 6.0 }), 400.0)); }
    if geos.is_empty() { return; }
    ns[g].kids.retain(|k| !used.contains(k));
    let geo = if geos.len() > 1 { Forme::merge_geometries(&geos, false) } else { geos.pop().unwrap() };
    let m = ns.len();
    ns.push(Noeud { pos: O, q: [0.0, 0.0, 0.0, 1.0], s: [1.0; 3], visible: true, kids: vec![], mesh: Some(Maille { geo, prim: Prim::Autre, mat: SMOOTH, keep: false }), abs: O });
    ns[g].kids.push(m);
}
// bake: a joint's meshes sharing a material merged into one (kit.merge: positions only, normals recomputed); the kept ones and the joints stay
fn bake(ns: &mut Vec<Noeud>, g: N) {
    let mut by: Vec<(M, Vec<Forme>)> = vec![];
    let mut stay = vec![];
    for c in ns[g].kids.clone() {
        match &ns[c].mesh {
            Some(m) if !m.keep => {
                let geo = m.geo.clone().apply_matrix4(&matrix(&ns[c]));
                match by.iter_mut().find(|b| b.0 == m.mat) { Some(b) => b.1.push(geo), None => by.push((m.mat, vec![geo])) }
            }
            Some(_) => stay.push(c),
            None => { bake(ns, c); stay.push(c); }
        }
    }
    ns[g].kids = stay;
    for (mat, mut gs) in by {
        let geo = if gs.len() > 1 {
            let mut f = Forme::merge_geometries(&gs.iter().map(|g| Forme { pos: if g.idx.is_some() { g.to_non_indexed().pos } else { g.pos.clone() }, ..Default::default() }).collect::<Vec<_>>(), false);
            f.compute_vertex_normals();
            f
        } else { gs.pop().unwrap() };
        let m = ns.len();
        ns.push(Noeud { pos: O, q: [0.0, 0.0, 0.0, 1.0], s: [1.0; 3], visible: true, kids: vec![], mesh: Some(Maille { geo, prim: Prim::Autre, mat, keep: false }), abs: O });
        ns[g].kids.push(m);
    }
}
// kit.soften: the flat-shaded paints' meshes get creased normals (their material is written smooth: flat false)
fn soften(ns: &mut Vec<Noeud>, ms: &[Matiere], g: N) {
    for c in ns[g].kids.clone() { soften(ns, ms, c); }
    if let Some(m) = &mut ns[g].mesh { if ms[m.mat].sorte == Sorte::Paint { m.geo = m.geo.creased(1.22); } }
}

// ---- the monsters (monstres.js), one a territory
struct Bete { root: N, zone: &'static str, name: &'static str, kind: &'static str, fly: bool, foot: u32, joints: Vec<(&'static str, Vec<N>)> }
const T2: [f64; 2] = [-1.0, 1.0];

fn giant(a: &Atelier) -> Bete {
    let (skin, shade, ice, fur, fur_dark, leather, nail, teeth, mouth, eye) = (a.paint(0x8EC6E6), a.paint(0x6A9EC4), a.ice(0xE2F6FF), a.paint(0xEDE7DA), a.paint(0xC2B6A2), a.paint(0x5A4636), a.paint(0x2F4A62), a.paint(0xF6F3E8), a.paint(0x1E3448), a.glow(0x7ff4ff));
    let frost = a.mat(Matiere { sorte: Sorte::Paint, hex: 0xBEE8FF, emissive: 0x2a6a90, opacity: 1.0, transparent: false, side: 0 });
    let leg = |s: f64| {
        let mut k = vec![a.bx(1.7, 1.3, 1.8, skin, [0.0, -0.65, 0.0]), a.bx(2.15, 0.9, 2.25, fur, [0.0, -1.1, 0.05]), a.bx(2.0, 0.55, 2.8, shade, [0.0, -1.62, 0.45])];
        for x in [-0.62, 0.0, 0.62] { k.push(a.bx(0.5, 0.45, 0.55, skin, [x, -1.68, 1.95])); k.push(a.bx(0.38, 0.18, 0.2, nail, [x, -1.55, 2.25])); }
        let knee = a.pivot([0.0, -2.0, 0.0], &k);
        (a.pivot([s * 1.25, -0.5, 0.0], &[a.bx(1.9, 2.1, 2.0, skin, [0.0, -1.0, 0.0]), a.bx(2.1, 0.5, 2.2, fur_dark, [0.0, -0.1, 0.0]), knee]), knee)
    };
    let arm = |s: f64| {
        let mut k = vec![a.bx(1.5, 1.1, 2.0, shade, [0.0, -0.55, 0.0])];
        for z in [-0.66, -0.22, 0.22, 0.66] { k.push(a.bx(0.45, 1.0, 0.42, skin, [0.0, -1.5, z])); k.push(a.bx(0.3, 0.18, 0.34, nail, [0.0, -2.05, z])); }
        k.push(a.bx(0.5, 0.9, 0.45, skin, [-s * 0.5, -0.9, 1.05]));
        for z in [-0.5, 0.0, 0.5] { k.push(a.spike(0.18, 0.55, frost, [s * 0.75, -0.5, z], [s, 0.3, 0.0], 5)); }
        let hand = a.pivot([0.0, -2.2, 0.0], &k);
        let elbow = a.pivot([0.0, -2.5, 0.0], &[a.bx(1.9, 2.2, 1.9, skin, [0.0, -1.0, 0.0]), a.bx(2.2, 1.0, 2.2, frost, [0.0, -1.4, 0.0]), a.spike(0.3, 1.1, frost, [s * 1.05, -1.3, 0.0], [s, 0.25, 0.0], 5), hand]);
        let shoulder = a.pivot([s * 3.0, 4.0, 0.0], &[a.ball(1.2, skin, O), a.bs(1.4, fur, [0.0, 0.35, 0.0], [1.05, 0.6, 1.15]), a.spike(0.5, 1.9, frost, [s * 0.4, 0.7, 0.0], [s * 0.5, 1.0, 0.0], 5),
            a.spike(0.4, 1.3, ice, [s * 0.7, 0.5, -0.5], [s * 0.6, 0.8, -0.4], 5), a.spike(0.35, 1.1, frost, [s * 0.2, 0.7, 0.6], [s * 0.3, 1.0, 0.5], 5), a.bx(1.7, 2.4, 1.7, skin, [0.0, -1.3, 0.0]), elbow]);
        (shoulder, elbow)
    };
    let mut k = vec![a.bx(2.4, 0.7, 2.4, skin, [0.0, -0.35, 0.75])];
    for x in [-0.4, 0.0, 0.4] { k.push(a.bx(0.24, 0.24, 0.15, teeth, [x, 0.05, 1.85])); }
    for t in T2 { k.push(a.spike(0.2, 0.95, teeth, [t * 0.85, -0.1, 1.8], [t * 0.15, 1.0, 0.1], 5)); }
    for [x, z, h] in [[-0.7, 1.1, 1.0], [-0.25, 1.4, 1.3], [0.25, 1.3, 1.2], [0.7, 1.0, 0.9], [0.0, 1.2, 0.8]] { k.push(a.spike(0.24, h, ice, [x, -0.65, z], [0.0, -1.0, 0.15], 5)); }
    let jaw = a.pivot([0.0, 0.9, -0.3], &k);
    let mut k = vec![a.bx(1.6, 0.8, 1.6, skin, [0.0, 0.3, 0.0]), a.bx(2.6, 2.2, 2.4, skin, [0.0, 2.0, 0.2]), a.bxr(2.8, 0.55, 0.8, shade, [0.0, 2.6, 1.2], [-0.15, 0.0, 0.0]), a.bxr(0.6, 0.9, 0.6, shade, [0.0, 1.75, 1.5], [-0.2, 0.0, 0.0]), a.bx(2.0, 0.4, 1.8, mouth, [0.0, 1.0, 0.5])];
    for x in [-0.55, -0.2, 0.2, 0.55] { k.push(a.bx(0.22, 0.3, 0.15, teeth, [x, 0.85, 1.35])); }
    for t in T2 { k.extend([a.bx(0.5, 0.3, 0.15, eye, [t * 0.6, 2.25, 1.42]), a.bx(0.6, 0.5, 0.4, skin, [t * 1.05, 1.75, 1.3]), a.bx(0.3, 0.8, 0.6, skin, [t * 1.4, 2.1, 0.0])]); }
    for [x, z, dx, dz, r, h] in [[-0.8, -0.1, -0.3, -0.2, 0.45, 1.6], [0.0, -0.2, 0.0, -0.35, 0.55, 2.2], [0.8, -0.1, 0.3, -0.2, 0.45, 1.6], [-0.4, 0.6, -0.1, 0.2, 0.35, 1.2], [0.4, 0.6, 0.1, 0.2, 0.35, 1.2]] { k.push(a.spike(r, h, frost, [x, 3.05, z], [dx, 1.0, dz], 5)); } // an ice crown
    k.push(jaw);
    let head = a.pivot([0.0, 4.9, 0.3], &k);
    let (arms, legs): (Vec<_>, Vec<_>) = (T2.map(arm).to_vec(), T2.map(leg).to_vec());
    let mut k = vec![a.bx(4.0, 1.8, 3.0, skin, [0.0, 0.9, 0.1]), a.bx(5.0, 3.0, 3.4, skin, [0.0, 3.0, 0.0]), a.bx(5.6, 0.9, 3.8, fur, [0.0, 4.5, -0.1]), a.bxr(1.6, 1.0, 0.3, ice, [-1.3, 2.3, 1.75], [0.0, 0.0, 0.2])];
    for t in T2 { k.extend([a.bx(2.1, 1.2, 0.4, shade, [t * 1.15, 3.4, 1.72]), a.bx(0.9, 0.6, 0.3, shade, [t * 0.55, 1.4, 1.6]), a.bx(0.9, 0.6, 0.3, shade, [t * 0.55, 0.6, 1.6])]); }
    for [x, y, z, dx, dy, dz, r, h] in [[-1.2, 4.2, -1.6, -0.3, 0.8, -0.6, 0.9, 3.0], [0.5, 4.4, -1.7, 0.1, 1.0, -0.5, 1.1, 3.6], [1.8, 3.8, -1.5, 0.5, 0.7, -0.6, 0.8, 2.6], [-0.4, 2.6, -1.8, -0.2, 0.3, -1.0, 0.6, 2.0], [1.0, 2.2, -1.8, 0.3, 0.2, -1.0, 0.7, 2.2], [-1.9, 2.9, -1.6, -0.6, 0.4, -0.8, 0.6, 1.8]] {
        k.push(a.spike(r, h, frost, [x, y, z], [dx, dy, dz], 5)); // crystals grown on its back
    }
    k.push(head);
    k.extend(arms.iter().map(|x| x.0));
    let torso = a.pivot([0.0, 0.75, 0.0], &k);
    let mut k = vec![a.bx(4.2, 1.5, 2.9, skin, O), a.bx(4.6, 0.6, 3.2, leather, [0.0, 0.55, 0.0]), a.ballx(0.45, frost, [0.0, 0.55, 1.65], [1.0, 1.0, 0.5], 0), a.bxr(2.4, 2.2, 0.3, fur, [0.0, -1.0, 1.5], [-0.1, 0.0, 0.0]), a.bxr(3.4, 2.4, 0.3, fur, [0.0, -1.0, -1.5], [0.1, 0.0, 0.0]), torso];
    k.extend(legs.iter().map(|l| l.0));
    let hips = a.pivot([0.0, 4.4, 0.0], &k);
    Bete { root: a.grow(hips, 1.35, 0.03), zone: "froid", name: "le Géant de glace", kind: "freeze", fly: false, foot: 6,
        joints: vec![("hips", vec![hips]), ("torso", vec![torso]), ("head", vec![head]), ("jaw", vec![jaw]), ("hip", legs.iter().map(|l| l.0).collect()), ("knee", legs.iter().map(|l| l.1).collect()),
            ("shoulder", arms.iter().map(|x| x.0).collect()), ("elbow", arms.iter().map(|x| x.1).collect())] }
}

fn turtle(a: &Atelier) -> Bete {
    let (shell_m, scute, rim, skin, skin_dark, beak, claw, moss, grass, bark, leaves, leaves2, rock, flower, nose, eye) = (a.paint(0x4E5E2C), a.paint(0x7E9046), a.paint(0x8A6A40), a.paint(0x9AA868), a.paint(0x76864C), a.paint(0xD8C890), a.paint(0xE8DCB8),
        a.paint(0x8DB048), a.paint(0xA6CC58), a.paint(0x6A4A2E), a.paint(0x4F8E36), a.paint(0x78AE48), a.paint(0x9A9488), a.paint(0xF2D04A), a.paint(0x3A2A1A), a.glow(0xffe46a));
    let (ax, by, cz) = (6.25, 4.0, 7.25); // the shell's half-axes
    let on = |th: f64, ph: f64, lift: f64| {
        let p = [ax * ph.sin() * th.sin(), by * ph.cos(), cz * ph.sin() * th.cos()];
        let n = normalize([p[0] / ax / ax, p[1] / by / by, p[2] / cz / cz]);
        ([p[0] + n[0] * lift, p[1] + n[1] * lift, p[2] + n[2] * lift], n)
    };
    let lay = |m: N, th: f64, ph: f64, lift: f64| { let (p, n) = on(th, ph, lift); a.at(m, p); a.quat(m, quat_from_unit_vectors([0.0, 1.0, 0.0], n)) };
    let shell = a.scale(a.put(Forme::sphere(1.0, 14, 7, 0.0, PI * 2.0, 0.0, PI / 2.0), Prim::Autre, shell_m, O, O), [ax, by, cz]);
    let skirt = a.scale(a.put(Forme::cylinder(1.03, 1.08, 0.9, 18, 1, false, 0.0, TAU), Prim::Cup(1.08, 1.03, 0.9), rim, O, O), [ax, 1.0, cz]);
    let mut sc = vec![[0.0, 0.0, 1.9]];
    sc.extend((0..6).map(|k| [(k as f64 * PI) / 3.0 + PI / 6.0, 0.62, 1.75]));
    sc.extend((0..10).map(|k| [(k as f64 * PI) / 5.0, 1.12, 1.5]));
    let scutes: Vec<N> = sc.iter().map(|&[th, ph, r]| lay(a.put(Forme::cylinder(r, r * 1.1, 0.4, 6, 1, false, 0.0, TAU), Prim::Cup(r * 1.1, r, 0.4), scute, O, O), th, ph, 0.05)).collect();
    let margins: Vec<N> = (0..18).map(|k| { let th = (k as f64 / 18.0) * PI * 2.0; let (p, _) = on(th, 1.45, 0.0); a.bxr(1.9, 1.0, 0.45, scute, [p[0], p[1] - 0.2, p[2]], [0.0, th, 0.0]) }).collect();
    let tree = |th: f64, ph: f64, h: f64, round: bool| {
        let (p, _) = on(th, ph, -0.2);
        let mut k = vec![a.cyl(0.35, 0.22, h, bark, [0.0, h / 2.0, 0.0], O)];
        if round { k.extend([a.bs(1.5, leaves, [0.0, h + 0.6, 0.0], [1.0, 0.85, 1.0]), a.ball(1.0, leaves2, [0.7, h + 1.2, 0.3]), a.ball(0.9, leaves2, [-0.6, h + 0.3, -0.5])]); }
        else { for i in 0..3 { k.push(a.cone(1.5 - i as f64 * 0.4, 1.6, if i % 2 == 1 { leaves2 } else { leaves }, [0.0, h + 0.3 + i as f64 * 0.9, 0.0], 6)); } }
        a.pivot(p, &k)
    };
    let trees = [tree(0.5, 0.3, 2.2, true), tree(3.5, 0.55, 1.8, false), tree(2.0, 0.78, 1.4, true)];
    let spots: Vec<[f64; 2]> = (0..22).map(|k| [k as f64 * 2.4, 0.25 + ((k as f64 * 0.37) % 1.0) * 1.0]).collect(); // grass and flowers spread over the dome
    let mut green: Vec<N> = [[1.0, 0.9], [5.2, 0.4], [2.6, 1.15], [4.0, 1.2]].iter().map(|&[th, ph]| lay(a.bs(1.3, moss, O, [1.0, 0.22, 1.0]), th, ph, 0.2)).collect();
    green.extend([[4.6, 0.7, 0.8], [4.9, 0.85, 0.55], [1.2, 0.95, 1.0]].iter().map(|&[th, ph, r]| lay(a.ballx(r, rock, O, [1.0, 0.6, 1.0], 0), th, ph, 0.2)));
    green.extend(spots.iter().map(|&[th, ph]| lay(a.cone(0.18, 0.7, grass, O, 4), th, ph, 0.4)));
    green.extend(spots.iter().step_by(3).map(|&[th, ph]| lay(a.ballx(0.18, flower, O, [1.0; 3], 0), th + 0.2, ph, 0.45)));
    let jaw = a.pivot([0.0, -0.25, 1.0], &[a.bx(1.2, 0.45, 1.3, beak, [0.0, -0.2, 0.9])]);
    let lids = T2.map(|t| a.keep(a.bxr(0.5, 0.5, 0.3, skin_dark, [t * 1.25, 0.6, 1.4], [0.0, t * 0.5, 0.0])));
    let mut k = vec![a.bs(1.5, skin, [0.0, 0.2, 0.6], [1.0, 0.85, 1.25]), a.bx(1.2, 0.25, 0.9, skin_dark, [0.0, 1.35, 0.4]), a.bx(1.3, 0.6, 0.9, beak, [0.0, 0.25, 2.15]), a.spike(0.32, 0.7, beak, [0.0, 0.1, 2.5], [0.0, -1.0, 0.6], 4)];
    for t in T2 { k.extend([a.bxr(0.8, 0.25, 0.7, skin_dark, [t * 0.75, 1.1, 0.9], [0.0, 0.0, -t * 0.4]), a.bxr(0.4, 0.4, 0.2, eye, [t * 1.25, 0.6, 1.4], [0.0, t * 0.5, 0.0]), a.bx(0.15, 0.12, 0.1, nose, [t * 0.25, 0.5, 2.62])]); }
    k.extend(lids);
    k.push(jaw);
    let head = a.pivot([0.0, 0.3, 2.0], &k);
    let neck = a.pivot([0.0, 0.6, 6.0], &[a.cyl(1.2, 1.35, 2.2, skin_dark, [0.0, 0.0, 1.0], [PI / 2.0, 0.0, 0.0]), a.cyl(1.45, 1.45, 0.3, skin, [0.0, 0.0, 0.4], [PI / 2.0, 0.0, 0.0]), a.cyl(1.4, 1.4, 0.3, skin, [0.0, 0.0, 1.4], [PI / 2.0, 0.0, 0.0]), head]);
    let legs: Vec<N> = [[-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]].iter().map(|&[sx, sz]| {
        let mut k = vec![a.cyl(1.5, 1.3, 2.6, skin, [0.0, -1.1, 0.0], O)];
        for (i, y) in [0.3, -0.5, -1.3].into_iter().enumerate() { k.push(a.bx(0.9 - i as f64 * 0.1, 0.55, 0.3, skin_dark, [0.0, y, 1.35])); }
        for y in [0.0, -0.8] { k.push(a.bx(0.3, 0.55, 0.8, skin_dark, [sx * 1.4, y, 0.0])); }
        k.push(a.cyl(1.75, 1.6, 0.6, skin_dark, [0.0, -2.3, 0.15], O));
        for x in [-0.6, 0.0, 0.6] { k.push(a.spike(0.24, 0.7, claw, [x, -2.45, 1.55], [0.0, -0.15, 1.0], 5)); }
        a.pivot([sx * 5.0, 0.2, sz * 4.6], &k)
    }).collect();
    let mut k = vec![a.spike(0.9, 3.2, skin, O, [0.0, -0.25, -1.0], 5)];
    for d in [0.6, 1.4, 2.2] { k.push(a.spike(0.22, 0.5, skin_dark, [0.0, 0.8 * (1.0 - d / 3.2) - 0.25 * d, -d], [0.0, 1.0, -0.3], 4)); }
    let tail = a.pivot([0.0, 0.2, -6.9], &k);
    let mut k = vec![shell, skirt];
    k.extend(scutes); k.extend(margins); k.extend(trees); k.extend(green); k.push(neck); k.extend(&legs); k.push(tail);
    let body = a.pivot(O, &k);
    Bete { root: a.grow(body, 1.4, 0.03), zone: "campagne", name: "la Tortue de terre", kind: "blunt", fly: false, foot: 12,
        joints: vec![("body", vec![body]), ("neck", vec![neck]), ("head", vec![head]), ("jaw", vec![jaw]), ("legs", legs), ("trees", trees.to_vec()), ("lids", lids.to_vec())] }
}

fn dragon(a: &Atelier) -> Bete {
    let (skin, dark, belly, horn) = (a.paint(0xC8402A), a.paint(0x7E2420), a.paint(0xF2C46A), a.paint(0xF2E6C8));
    let membrane = a.paint(0xA8382A); a.m.borrow_mut()[membrane].side = 2;
    let spade = a.paint(0x7E2420); a.m.borrow_mut()[spade].side = 2;
    let (teeth, mouth, eye) = (a.paint(0xFFF8E8), a.paint(0x3A0E0A), a.glow(0xffd040));
    let fire = a.keep(a.ballx(0.55, a.glow(0xffa020), [0.0, -0.3, 2.7], [1.0; 3], 0));
    let ell = |z: f64| { let q = z / 3.4; 0f64.max(1.0 - q * q).sqrt() };
    let mut k = vec![a.bx(1.1, 0.4, 2.6, skin, [0.0, -0.15, 1.25]), a.bx(0.9, 0.2, 2.2, belly, [0.0, -0.38, 1.1])];
    for i in 0..3 { for t in T2 { k.push(a.spike(0.09, 0.3, teeth, [t * 0.42, 0.05, 1.6 + 0.4 * i as f64], [0.0, 1.0, 0.0], 4)); } }
    k.push(a.spike(0.15, 0.6, dark, [0.0, -0.4, 0.3], [0.0, -0.6, -1.0], 4));
    let jaw = a.pivot([0.0, -0.35, 0.0], &k);
    let mut k = vec![a.bx(1.6, 1.2, 1.8, skin, [0.0, 0.2, 0.4]), a.bx(1.2, 0.75, 1.6, skin, [0.0, 0.05, 1.9]), a.bx(1.0, 0.3, 2.2, mouth, [0.0, -0.3, 1.3]), a.spike(0.2, 0.7, dark, [0.0, 0.8, 0.1], [0.0, 1.0, -0.8], 4)];
    for t in T2 {
        k.extend([a.oval(0.6, 0.4, 1.15, dark, [t * 0.6, 0.85, 0.5], O), a.bx(0.18, 0.15, 0.1, mouth, [t * 0.3, 0.35, 2.72]), a.bxr(0.32, 0.22, 0.12, eye, [t * 0.81, 0.55, 0.9], [0.0, t * 0.3, 0.0]),
            a.spike(0.3, 1.8, horn, [t * 0.55, 0.75, -0.2], [t * 0.3, 0.55, -1.0], 5), a.spike(0.18, 0.9, horn, [t * 0.8, 0.3, -0.2], [t * 0.6, 0.0, -1.0], 5), a.spike(0.2, 0.9, dark, [t * 0.8, -0.05, 0.3], [t, 0.2, -0.6], 4)]);
        for i in 0..3 { k.push(a.spike(0.1, 0.35, teeth, [t * 0.5, -0.3, 1.4 + 0.4 * i as f64], [0.0, -1.0, 0.0], 4)); }
    }
    k.extend([jaw, fire]);
    let head = a.pivot([0.0, 0.0, 1.0], &k);
    let neck: Vec<N> = (0..4).map(|i| { let f = i as f64; a.pivot([0.0, if i > 0 { 0.0 } else { 0.7 }, if i > 0 { 1.0 } else { 3.0 }], &[a.bs(0.85 - f * 0.07, skin, [0.0, 0.0, 0.5], [1.0, 1.0, 1.7]), a.bx(0.8 - f * 0.05, 0.2, 0.8, belly, [0.0, -0.68 + f * 0.04, 0.5]), a.spike(0.22, 0.7, dark, [0.0, 0.7 - f * 0.05, 0.3], [0.0, 1.0, -0.5], 4)]) }).collect();
    for w in neck.windows(2) { a.add(w[0], w[1]); }
    a.add(neck[3], head);
    let tail: Vec<N> = (0..6).map(|i| { let f = i as f64; a.pivot([0.0, if i > 0 { 0.0 } else { 0.1 }, if i > 0 { -1.15 } else { -3.0 }], &[a.bs(0.85 - f * 0.11, skin, [0.0, 0.0, -0.6], [1.0, 0.9, 2.0]), a.spike(0.2, 0.65 - f * 0.05, dark, [0.0, 0.72 - f * 0.1, -0.4], [0.0, 1.0, -0.6], 4)]) }).collect();
    for w in tail.windows(2) { a.add(w[0], w[1]); }
    a.add(tail[5], a.sheet(spade, &[[0.0, 0.0, -0.6], [0.9, 0.0, -1.3], [0.0, 0.0, -2.8], [-0.9, 0.0, -1.3]]));
    let leg = |x: f64, z: f64, big: bool| { // tucked back in flight
        let mut k = vec![a.bs(if big { 0.85 } else { 0.55 }, skin, [0.0, -0.2, 0.0], [1.0, 1.3, 1.0]), a.stick(if big { 0.4 } else { 0.28 }, if big { 0.3 } else { 0.2 }, skin, [0.0, -0.6, 0.0], [0.0, -1.4, -0.9], 6), a.bx(if big { 0.7 } else { 0.5 }, 0.3, 0.9, dark, [0.0, -1.5, -1.3])];
        for t in [-1.0, 0.0, 1.0] { k.push(a.spike(0.1, 0.5, horn, [t * 0.22, -1.55, -1.75], [0.0, -0.2, -1.0], 4)); }
        a.pivot([x, -0.8, z], &k)
    };
    let wing = |s: f64, l1: f64, l2: f64| {
        let (w, bk) = ([s * l1, 0.5, 0.2], [s * l1 * 0.55, 0.1, -2.6]);
        let back = sub(bk, w);
        let tips: Vec<V3> = [0.12f64, 0.5, 0.9, 1.3].iter().enumerate().map(|(i, &an)| { let f = 1.0 - i as f64 * 0.12; [s * l2 * f * an.cos(), 0.1 - i as f64 * 0.1, -l2 * f * an.sin()] }).collect();
        let mut fan = vec![O];
        for (i, t) in tips.iter().enumerate() { let n = tips.get(i + 1).copied().unwrap_or(back); fan.push(*t); fan.push(std::array::from_fn(|j| ((t[j] + n[j]) / 2.0) * if j == 1 { 1.0 } else { 0.72 })); } // scalloped between the fingers
        fan.push(back);
        let mut k: Vec<N> = tips.iter().map(|&t| a.stick(0.18, 0.05, skin, O, t, 6)).collect();
        k.push(a.sheet(membrane, &fan));
        k.push(a.spike(0.16, 0.8, horn, [0.0, 0.1, 0.1], [0.0, 0.6, 1.0], 4));
        let outer = a.pivot(w, &k);
        let inner = a.pivot([s * 1.3, 0.9, 0.8], &[a.stick(0.35, 0.22, skin, O, w, 6), a.sheet(membrane, &[[0.0, 0.0, 0.4], w, std::array::from_fn(|i| ((w[i] + bk[i]) / 2.0) * if i == 1 { 1.0 } else { 0.85 }), bk, [0.0, 0.0, -3.0]]), outer]);
        (inner, outer)
    };
    let wings = T2.map(|s| wing(s, 4.0, 5.4));
    let mut k = vec![a.bs(2.0, skin, O, [1.0, 0.85, 1.7])];
    for (i, z) in [2.2, 1.2, 0.2, -0.8, -1.8].into_iter().enumerate() { k.push(a.bx(1.7 - i as f64 * 0.12, 0.25, 0.85, belly, [0.0, -1.7 * ell(z) - 0.02, z])); }
    for (i, z) in [2.4, 1.4, 0.4, -0.6, -1.6, -2.6].into_iter().enumerate() { k.push(a.spike(0.32, 1.1 - i as f64 * 0.08, dark, [0.0, 1.7 * ell(z) - 0.15, z], [0.0, 1.0, -0.5], 4)); }
    k.extend([neck[0], tail[0], leg(-1.3, -1.6, true), leg(1.3, -1.6, true), leg(-1.0, 2.0, false), leg(1.0, 2.0, false)]);
    k.extend(wings.iter().map(|w| w.0));
    let torso = a.pivot(O, &k);
    Bete { root: a.grow(torso, 1.4, 0.03), zone: "desert", name: "le Dragon", kind: "melt", fly: true, foot: 0,
        joints: vec![("inner", wings.iter().map(|w| w.0).collect()), ("outer", wings.iter().map(|w| w.1).collect()), ("neck", neck), ("head", vec![head]), ("jaw", vec![jaw]), ("fire", vec![fire]), ("tail", tail), ("mouth", vec![fire])] }
}

fn eagle(a: &Atelier) -> Bete {
    let (brown, dark, light, white, cream, beak, foot, talon, eye) = (a.paint(0x6A4A2A), a.paint(0x3E2A18), a.paint(0x8A6438), a.paint(0xF4F0E6), a.paint(0xD8D0BE), a.paint(0xF2C030), a.paint(0xE8B830), a.paint(0x2A2420), a.glow(0xfff2a0));
    let under = |x: f64, z: f64| { let (p, q) = (x / 1.71, z / 2.7); -1.44 * 0f64.max(1.0 - p * p - q * q).sqrt() };
    let jaw = a.pivot([0.0, -0.32, 0.9], &[a.bx(0.45, 0.2, 0.7, beak, [0.0, -0.05, 0.3])]);
    let mut k = vec![a.bs(1.1, white, O, [1.0, 0.95, 1.15]), a.bx(0.6, 0.25, 0.35, beak, [0.0, 0.2, 0.95]), a.bx(0.55, 0.5, 0.9, beak, [0.0, -0.05, 1.3]), a.spike(0.24, 0.8, beak, [0.0, -0.05, 1.7], [0.0, -1.0, 0.55], 4)];
    for t in T2 { k.extend([a.bxr(0.55, 0.22, 0.6, cream, [t * 0.55, 0.55, 0.75], [0.15, 0.0, t * 0.35]), a.bxr(0.3, 0.24, 0.12, eye, [t * 0.78, 0.26, 0.85], [0.0, t * 0.6, 0.0]), a.bxr(0.12, 0.12, 0.06, talon, [t * 0.85, 0.26, 0.9], [0.0, t * 0.6, 0.0]), a.spike(0.22, 0.8, white, [t * 0.25, 0.6, -0.4], [t * 0.2, 0.4, -1.0], 4)]); }
    k.push(jaw);
    let head = a.pivot([0.0, 0.8, 2.6], &k);
    let wing = |s: f64, l1: f64, l2: f64| {
        let prim: Vec<N> = (0..6).map(|i| { let f = i as f64; let an = -0.12 + 0.16 * f; let l = l2 * (0.95 - (f - 1.5).abs() * 0.07); let r = l2 * 0.3 + l / 2.0; a.oval(l * 1.08, 0.14, 0.75, dark, [s * r * an.cos(), -0.02 * f, -r * an.sin() - 0.3], [0.0, s * an, 0.0]) }).collect(); // the long fingers at the tip
        let mut k = vec![a.oval(l2 * 0.55, 0.36, 3.3, brown, [s * l2 * 0.22, 0.0, -0.6], O), a.oval(l2 * 0.48, 0.16, 2.0, light, [s * l2 * 0.2, 0.16, 0.0], O)];
        k.extend(prim);
        let outer = a.pivot([s * l1, 0.0, 0.0], &k);
        let mut k = vec![a.oval(l1 * 1.15, 0.46, 3.7, brown, [(s * l1) / 2.0, 0.0, -0.4], O), a.oval(l1 * 1.0, 0.18, 2.2, light, [s * l1 * 0.45, 0.2, 0.0], O)];
        for i in 0..6 { let f = i as f64; k.push(a.oval(l1 / 4.6, 0.14, 3.1, dark, [s * (0.3 + (f * l1) / 6.2), -0.05, -2.8], [0.0, s * 0.05 * f, 0.0])); }
        k.push(outer);
        (a.pivot([s * 1.2, 0.5, 0.4], &k), outer)
    };
    let wings = T2.map(|s| wing(s, 5.0, 6.6));
    let mut k = vec![a.oval(1.6, 0.4, 1.0, brown, [0.0, 0.1, 0.2], O)];
    for i in 0..7 { let f = i as f64; let b = (f - 3.0) * 0.14; k.push(a.oval(0.62, 0.14, 3.3, white, [b.sin() * 1.5, -0.01 * (f - 3.0).abs(), -1.5 * b.cos()], [0.0, -b, 0.0])); }
    let tail = a.pivot([0.0, 0.1, -2.3], &k);
    let legs = T2.map(|t| {
        let mut k = vec![a.bs(0.6, brown, O, [1.0, 1.3, 1.0]), a.stick(0.18, 0.15, foot, [0.0, -0.5, 0.0], [0.0, -0.8, -0.8], 6), a.bx(0.45, 0.2, 0.4, foot, [0.0, -0.82, -0.85])];
        for x in [-1.0, 0.0, 1.0] { k.push(a.spike(0.1, 0.55, talon, [x * 0.18, -0.85, -0.95], [x * 0.3, -0.4, -1.0], 4)); }
        a.pivot([t * 0.7, -1.1, -0.7], &k)
    });
    let mut k = vec![a.bs(1.8, brown, O, [0.95, 0.8, 1.5])];
    for r in 0..3 { for c in [-1.0, 0.0, 1.0] { let (x, z) = (c * 0.6, 1.9 - r as f64 * 0.8); k.push(a.oval(0.9, 0.16, 0.7, light, [x, under(x, z) - 0.02, z], [-0.3, 0.0, 0.0])); } } // the chest's feather chevrons
    for z in [1.0, 0.1, -0.8, -1.7] { for x in [-0.55, 0.55] { k.push(a.oval(1.0, 0.16, 1.0, dark, [x, -under(x, z) + 0.02, z], [0.2, 0.0, 0.0])); } }
    for i in 0..8 { let an = (i as f64 * PI) / 4.0; let (c, s) = (an.cos(), an.sin()); k.push(a.spike(0.35, 1.1, white, [c * 0.9, 0.5 + s * 0.8, 2.0], [c * 0.6, s * 0.6, -1.0], 5)); } // a white ruff round the neck
    k.extend([head, tail]);
    k.extend(legs);
    k.extend(wings.iter().map(|w| w.0));
    let torso = a.pivot(O, &k);
    Bete { root: a.grow(torso, 1.3, 0.03), zone: "montagne", name: "le Grand Aigle", kind: "cut", fly: true, foot: 0,
        joints: vec![("inner", wings.iter().map(|w| w.0).collect()), ("outer", wings.iter().map(|w| w.1).collect()), ("head", vec![head]), ("jaw", vec![jaw]), ("tail", vec![tail]), ("legs", legs.to_vec()), ("mouth", vec![head])] }
}

// the god of the centre, a lilac hippo lying where the fountain was (monstres.js dieu: built in the world's metres, J moves each part into its joint)
fn dieu_bati(a: &Atelier) -> (N, Vec<(&'static str, Vec<N>)>, [V3; 2]) {
    let p = |h: u32| a.paint(h);
    let (skin, belly, snout, inner, dark, white, tooth) = (p(0xA993C0), p(0xDAC6E0), p(0xD9A7C2), p(0x6A2A3A), p(0x2A1E2E), p(0xFBF7EE), p(0xF4EEDC));
    let (knit, knit2, wool, ice) = (p(0x86B9E2), p(0x6A9ED0), p(0xF3F6FB), a.ice(0xE2F6FF));
    let (sand, sand2, cactus, bloom) = (p(0xE2C185), p(0xCDA669), p(0x5C9A52), p(0xF27BA8));
    let (rock, rock2, moss, moss2, grass, grass2) = (p(0x8E877C), p(0x6F685F), p(0x6F9A48), p(0x8DB45A), p(0x7DB24E), p(0x5E9440));
    let petals = [p(0xF6D04A), p(0xF28CB0), p(0xFFFFFF), p(0xB58CE8)];
    let root = a.pivot(O, &[]);
    let roule = a.j(root, 0.0, 1.6, 0.6, &[]); // rolls on his back round his long axis
    let assis = a.j(roule, 0.0, 0.15, 3.4, &[a.bs(1.0, skin, [0.0, 1.6, 0.6], [2.35, 1.6, 3.0]), a.bs(1.0, belly, [0.1, 0.95, 0.3], [2.05, 1.05, 2.6]), a.bs(1.0, skin, [0.1, 1.85, -2.0], [1.95, 1.45, 1.3]), a.bs(1.0, skin, [-0.3, 1.4, 2.2], [2.0, 1.3, 1.5]),
        a.bs(1.0, sand, [0.45, 3.0, 1.0], [1.35, 0.9, 1.55]), a.bs(0.6, sand2, [-0.35, 3.0, 1.9], [1.1, 0.6, 1.0]), a.bs(0.18, sand2, [-0.55, 3.45, 0.4], [1.3, 0.7, 1.0]),
        a.oval(1.1, 0.12, 0.32, sand2, [0.1, 3.82, 0.6], [0.15, 0.5, 0.12]), a.oval(0.8, 0.1, 0.28, sand2, [0.55, 3.7, 1.75], [0.1, -0.3, -0.2]),
        a.cyl(0.24, 0.2, 1.2, cactus, [0.75, 4.25, 1.2], [0.0, 0.0, -0.12]), a.stick(0.13, 0.11, cactus, [0.8, 4.3, 1.2], [1.25, 4.38, 1.15], 6), a.stick(0.12, 0.1, cactus, [1.25, 4.38, 1.15], [1.3, 4.85, 1.1], 6),
        a.stick(0.11, 0.09, cactus, [0.7, 4.0, 1.25], [0.38, 4.06, 1.3], 6), a.stick(0.1, 0.08, cactus, [0.38, 4.06, 1.3], [0.32, 4.4, 1.36], 6), a.bs(0.17, bloom, [0.62, 4.9, 1.18], [1.0, 0.7, 1.0])]);
    let cuisse: Vec<N> = T2.iter().enumerate().map(|(i, &s)| { let o = if i > 0 { 0.0 } else { 0.35 }; // le Rocabrupt: the hind legs, the left one splayed further
        let mut k = vec![a.bxr(1.3, 1.1, 1.5, rock, [s * (2.25 + o * 0.5), 0.55, 3.1 + o * 0.3], [0.0, s * 0.4, 0.0]), a.bxr(1.1, 0.8, 1.0, rock2, [s * (2.75 + o), 0.4, 3.75 + o * 0.4], [0.1, s * 0.6, 0.0])];
        for (k2, d) in [-0.35, 0.0, 0.35].into_iter().enumerate() { k.push(a.ball(0.2 + 0.03 * k2 as f64, rock2, [s * (3.05 + o) + d * 0.5, 0.25, 4.2 + o * 0.4 - d * 0.6])); }
        k.extend([a.bs(0.36, moss, [s * (2.2 + o * 0.4), 1.12, 3.0], [1.2, 0.42, 1.1]), a.bs(0.2, moss2, [s * (2.6 + o), 0.85, 3.55], [1.0, 0.5, 1.0])]);
        a.j(assis, s * 1.9, 0.9, 2.6, &k)
    }).collect();
    let arms: Vec<(N, N, N)> = T2.iter().enumerate().map(|(i, &s)| { // the front legs, which serve as arms
        let x = s * (2.15 + 0.1 * i as f64);
        let ep = a.j(assis, s * 1.7, 1.35, -1.5, &[a.bxr(1.2, 1.55, 1.2, rock, [s * 1.95, 0.95, -2.15], [0.85, 0.0, s * 0.1]), a.bs(0.42, moss, [s * 1.85, 1.75, -1.75], [1.3, 0.45, 1.2]), a.bs(0.22, moss2, [s * 2.2, 1.55, -2.3], [1.0, 0.5, 1.0])]);
        let mut k = vec![a.bx(1.0, 0.85, 1.8, rock, [x, 0.48, -3.7]), a.bs(0.3, moss2, [x - s * 0.1, 0.92, -3.4], [1.2, 0.45, 1.0]), a.bs(0.62, rock2, [x, 0.45, -4.75], [1.2, 0.72, 1.1])];
        for (k2, d) in [-0.38f64, 0.0, 0.36].into_iter().enumerate() { k.push(a.bs(0.15 + 0.02 * (k2 % 2) as f64, tooth, [x + d, 0.32, -5.4 + d.abs() * 0.35], [1.0, 0.7, 1.0])); }
        let co = a.j(ep, x, 0.6, -2.85, &k);
        let po = a.j(co, x - s * 0.55, 0.55, -4.55, &[a.stick(0.19, 0.15, rock2, [x - s * 0.55, 0.55, -4.55], [x - s * 0.95, 0.7, -4.95], 6), a.bs(0.13, tooth, [x - s * 0.98, 0.74, -5.0], [1.0, 0.7, 1.0])]);
        (ep, co, po)
    }).collect();
    let mut k = vec![a.bs(1.0, skin, [0.0, 2.75, -3.35], [1.45, 1.2, 1.35]), a.bs(1.0, snout, [0.0, 2.2, -4.65], [1.75, 0.95, 1.15]), a.ball(0.7, snout, [-0.95, 1.95, -4.3]), a.ball(0.62, snout, [1.0, 2.0, -4.4]),
        a.ball(0.34, snout, [-0.55, 2.95, -5.3]), a.ball(0.3, snout, [0.6, 2.9, -5.35]), a.oval(0.26, 0.12, 0.17, dark, [-0.6, 3.22, -5.45], [-0.4, 0.2, 0.0]), a.oval(0.22, 0.11, 0.15, dark, [0.62, 3.14, -5.5], [-0.4, -0.2, 0.0]),
        a.ball(0.48, skin, [-0.75, 3.5, -4.05]), a.ball(0.45, skin, [0.78, 3.45, -4.1]), a.bs(0.32, skin, [-1.38, 3.5, -3.3], [0.55, 1.1, 0.8]), a.bs(0.3, skin, [1.42, 3.45, -3.25], [0.55, 1.05, 0.8]),
        a.oval(0.2, 0.34, 0.08, snout, [-1.43, 3.53, -3.47], [0.0, 0.5, 0.0]), a.oval(0.18, 0.3, 0.08, snout, [1.47, 3.47, -3.41], [0.0, -0.5, 0.0]),
        a.bs(1.0, inner, [0.0, 1.75, -4.45], [1.35, 0.32, 0.9]),
        a.cyl(1.1, 0.66, 1.0, knit, [-0.12, 4.1, -2.7], [-0.12, 0.0, 0.22]), a.bs(0.3, knit2, [0.3, 4.25, -3.3], [1.2, 0.7, 0.5]), a.bs(0.25, knit2, [-0.55, 4.35, -2.25], [1.0, 0.8, 0.6])];
    for i in 0..10 { let an = (i as f64 / 10.0) * PI * 2.0 + 0.2; let r = 0.27 + 0.07 * ((i * 7) % 3) as f64; k.push(a.ball(r, wool, [-0.12 + an.cos() * 1.08, 3.62 + 0.24 * an.cos() + 0.12 * an.sin() + 0.05 * (i % 2) as f64, -2.7 + an.sin() * 1.02])); }
    k.extend([a.bs(0.22, wool, [0.3, 4.58, -2.8], [1.3, 0.6, 1.1]), a.bs(0.16, wool, [-0.45, 4.6, -2.45], [1.2, 0.6, 1.0])]);
    let tete = a.j(assis, 0.0, 2.2, -2.5, &k); // la Grelotte on his head: the bonnet and the beard
    let pompon = a.j(tete, -0.5, 4.52, -2.65, &[a.stick(0.58, 0.3, knit, [-0.5, 4.52, -2.65], [-1.25, 4.95, -2.45], 6), a.stick(0.3, 0.17, knit2, [-1.25, 4.95, -2.45], [-1.68, 4.6, -2.3], 6), a.ball(0.42, wool, [-1.8, 4.4, -2.28])]);
    let oeil: Vec<N> = T2.iter().enumerate().map(|(i, &s)| a.j(tete, s * 0.77, 3.8, -4.32, &[a.ball(0.3, white, [s * 0.77, 3.8, -4.32]), a.ball(0.13, dark, [s * 0.8 + if i > 0 { 0.02 } else { -0.04 }, 3.83 + if i > 0 { 0.0 } else { 0.04 }, -4.59])])).collect();
    let mut k = vec![a.bs(1.0, snout, [0.0, 1.3, -4.5], [1.55, 0.5, 1.05]), a.bs(1.0, inner, [0.0, 1.62, -4.45], [1.3, 0.22, 0.85]), a.bs(0.5, snout, [0.1, 1.15, -5.15], [1.4, 0.6, 0.8]),
        a.spike(0.18, 0.62, tooth, [-0.8, 1.6, -5.15], [-0.1, 1.0, -0.15], 5), a.spike(0.14, 0.42, tooth, [0.78, 1.58, -5.2], [0.15, 1.0, -0.1], 5)];
    for (i, [x, z, h]) in [[-0.85, -4.3, 0.55], [-0.45, -4.9, 0.8], [0.0, -5.2, 0.68], [0.42, -5.0, 0.9], [0.82, -4.45, 0.5], [0.15, -4.65, 0.42], [-0.22, -5.35, 0.5], [0.62, -5.25, 0.4]].into_iter().enumerate() {
        let f = i as f64;
        k.push(a.spike(0.12 + 0.06 * h, h, ice, [x, 0.95, z], [0.08 * (f * 2.3).sin(), -1.0, 0.08 * (f * 1.7).cos()], 5));
    }
    let machoire = a.j(tete, 0.0, 1.7, -3.5, &k);
    let mut k = vec![a.ball(0.5, skin, [0.1, 1.6, 3.85]), a.ball(0.36, skin, [0.25, 1.5, 4.25])]; // la Verdouille: a tuft of grass, flowers in it
    for i in 0..11 { let an = (i as f64 / 11.0) * PI * 2.0; let h = 1.05 + 0.5 * ((i * 5) % 4) as f64 / 3.0; k.push(a.spike(0.14 + 0.04 * (i % 3) as f64, h, if i % 2 == 1 { grass } else { grass2 }, [0.32, 1.5, 4.45], [an.cos() * 0.8, 0.6 + an.sin() * 0.7, 1.0], 5)); }
    for (i, [x, y, z]) in [[1.25, 2.35, 5.4], [-0.45, 2.25, 5.5], [0.75, 0.85, 5.45], [0.1, 2.65, 5.1], [1.35, 1.45, 5.35], [-0.5, 1.2, 5.3]].into_iter().enumerate() { k.push(a.bs(0.17, petals[i % 4], [x, y, z], [1.0, 0.75, 1.0])); }
    let queue = a.j(assis, 0.1, 1.7, 3.55, &k);
    let papillons: Vec<N> = (0..3).map(|i| { let y = 2.6 + 0.3 * i as f64; a.j(root, 0.3, y, 4.6, &T2.map(|s| a.keep(a.oval(0.4, 0.03, 0.3, petals[(i + 1) % 4], [0.3 + s * 0.18, y, 4.6], [0.0, 0.0, s * 0.35])))) }).collect();
    let g = a.grow(root, 1.0, 0.12);
    let ns = a.n.borrow();
    let epaule = [ns[arms[0].0].abs, ns[arms[1].0].abs];
    (g, vec![("roule", vec![roule]), ("assis", vec![assis]), ("tete", vec![tete]), ("machoire", vec![machoire]), ("pompon", vec![pompon]), ("queue", vec![queue]), ("oeil", oeil), ("cuisse", cuisse), ("papillons", papillons),
        ("epaule", arms.iter().map(|x| x.0).collect()), ("coude", arms.iter().map(|x| x.1).collect()), ("pouce", arms.iter().map(|x| x.2).collect())], epaule)
}

// ---- the files (outils/exporter-monstres.mjs): the nodes in three's traverse order, each geometry once, each material once in first-seen order
struct Sortie { geos: Vec<Geo>, mats: Vec<Mat>, blob: Vec<u8>, mat_of: HashMap<M, usize> }
impl Sortie {
    fn put(&mut self, b: &[u8], n: usize) -> fichier::Span { let o = self.blob.len(); self.blob.extend_from_slice(b); self.blob.resize(self.blob.len().div_ceil(4) * 4, 0); Some((o, n)) }
    fn floats(&mut self, v: &[[f32; 3]]) -> fichier::Span { if v.is_empty() { return None; } let b: Vec<u8> = v.iter().flatten().flat_map(|x| x.to_le_bytes()).collect(); self.put(&b, v.len() * 3) }
    fn nodes(&mut self, ns: &[Noeud], ms: &[Matiere], root: N) -> (Vec<Value>, HashMap<N, usize>) {
        let (mut out, mut at) = (vec![], HashMap::new());
        let mut stack = vec![(root, -1i64)];
        while let Some((n, parent)) = stack.pop() {
            let me = out.len();
            at.insert(n, me);
            let x = &ns[n];
            let mesh = x.mesh.as_ref().map(|m| {
                let g = &m.geo;
                let geo = Geo { pos: self.floats(&g.pos), nor: self.floats(&g.nor), col: self.floats(&g.col), col_size: if g.col.is_empty() { 0 } else { 3 }, uv: None,
                    idx: g.idx.as_ref().and_then(|i| { let b: Vec<u8> = i.iter().flat_map(|x| x.to_le_bytes()).collect(); self.put(&b, i.len()) }), groups: vec![] };
                self.geos.push(geo);
                let mat = *self.mat_of.entry(m.mat).or_insert_with(|| { self.mats.push(materiau(&ms[m.mat])); self.mats.len() - 1 });
                json!({ "geo": self.geos.len() - 1, "mat": mat, "cast": true })
            });
            out.push(json!({ "parent": parent, "pos": x.pos, "rot": x.q, "scale": x.s, "visible": x.visible, "mesh": mesh }));
            for &k in x.kids.iter().rev() { stack.push((k, me as i64)); }
        }
        (out, at)
    }
}
fn materiau(m: &Matiere) -> Mat {
    let (kind, color, rough, vcol) = match m.sorte { Sorte::Paint => ("MeshStandardMaterial", lin(m.hex), 0.9, false), Sorte::Glow => ("MeshBasicMaterial", lin(m.hex), 1.0, false), Sorte::Smooth => ("MeshStandardMaterial", lin(0xffffff), 0.85, true) };
    Mat { kind: kind.into(), name: String::new(), color, rough, metal: 0.0, emissive: lin(m.emissive), opacity: m.opacity as f32, transparent: m.transparent, side: m.side, flat: false, vcol,
        depth_write: true, alpha_test: 0.0, map: None, fog: true, no_ao: true, vent: 0, sol: None, uniforms: None }
}
fn joints(js: &[(&str, Vec<N>)], at: &HashMap<N, usize>) -> Value { Value::Object(js.iter().map(|(k, v)| (k.to_string(), json!(v.iter().map(|n| at[n]).collect::<Vec<_>>()))).collect()) }

// where each sleeps: vignette.js's lair() over the walkable world, and its yaw, as the JS's export saw them; flyers circle there
// shortcut: lair() not ported (it needs the walk's can/floor/road), its results kept; port it over marche's Sol when the map changes
const PLACES: [(&str, usize, V3, Option<f64>); 4] = [("froid", 0, [-10.595542117971743, 9.0, -130.79432438975405], Some(1.3584073464102058)), ("desert", 1, [134.0, 55.0, -15.0], None),
    ("montagne", 2, [-143.0, 55.0, -14.0], None), ("campagne", 3, [-38.728463601791624, 9.0, 145.31017203016427], Some(2.2584073464102055))];

/// monstres.bin: the four monsters, froid, desert, montagne, campagne (the rings' order), each at its lair
pub fn monstres() -> Fichier<Value> {
    let a = Atelier::new();
    let betes = [giant(&a), dragon(&a), eagle(&a), turtle(&a)];
    let mut ns = a.n.into_inner();
    let ms = a.m.into_inner();
    let mut o = Sortie { geos: vec![], mats: vec![], blob: vec![], mat_of: HashMap::new() };
    let mut list = vec![];
    for b in &betes {
        let &(_, ring, lair, yaw) = PLACES.iter().find(|p| p.0 == b.zone).unwrap();
        ns[b.root].pos = lair;
        if let Some(y) = yaw { ns[b.root].q = euler([0.0, y, 0.0]); } // shortcut: a flyer's root written at its lair, unbanked, where the JS caught it mid-circle; monstres/ moves it from its first frame, check its start pose if a flyer pops at load
        let (nodes, at) = o.nodes(&ns, &ms, b.root);
        list.push(json!({ "zone": b.zone, "ring": ring, "name": b.name, "kind": b.kind, "fly": b.fly, "foot": b.foot, "lair": lair, "nodes": nodes, "joints": joints(&b.joints, &at) }));
    }
    Fichier { monde: json!({ "geometries": o.geos, "materials": o.mats, "monstres": list }), blob: o.blob }
}
/// dieu.bin: the god at rest, where vignette.js sets him (0, 0.14, 0) at kit.DIEU_TAILLE
// shortcut: vignette.js's placement copied here, not read from ville.rs's fountain; move both together if the god moves
pub fn dieu() -> Fichier<Value> {
    let a = Atelier::new();
    let (g, js, epaule) = dieu_bati(&a);
    let mut ns = a.n.into_inner();
    let ms = a.m.into_inner();
    (ns[g].pos, ns[g].s) = ([0.0, 0.14, 0.0], [super::ville::DIEU_TAILLE; 3]);
    let mut o = Sortie { geos: vec![], mats: vec![], blob: vec![], mat_of: HashMap::new() };
    let (nodes, at) = o.nodes(&ns, &ms, g);
    Fichier { monde: json!({ "geometries": o.geos, "materials": o.mats, "dieu": { "nodes": nodes, "joints": joints(&js, &at), "epaule": epaule } }), blob: o.blob }
}
/// both files into dir (assets/ for the game)
pub fn ecrire(dir: &str) {
    let t = std::time::Instant::now();
    fichier::ecrire(&format!("{dir}/monstres.bin"), &monstres());
    fichier::ecrire(&format!("{dir}/dieu.bin"), &dieu());
    println!("monstres et dieu bâtis et écrits dans {dir} en {:?}", t.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monstres::poses::{poser, Joints};
    use bevy::prelude::{Quat as BQuat, Transform, Vec3};

    fn oracle(name: &str) -> Fichier<Value> { fichier::lire(&format!("{}/temoins/{name}-js.bin", env!("CARGO_MANIFEST_DIR"))) }
    // through the file and back, as the game reads it
    fn relu(f: Fichier<Value>, name: &str) -> Fichier<Value> {
        let p = std::env::temp_dir().join(format!("tohu-{name}-rust-{}.bin", std::process::id()));
        fichier::ecrire(p.to_str().unwrap(), &f);
        let g = fichier::lire(p.to_str().unwrap());
        let _ = std::fs::remove_file(&p);
        g
    }
    fn v3(v: &Value) -> Vec<f64> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect() }
    fn tr(n: &Value) -> Transform { let f = |k: &str| v3(&n[k]).iter().map(|&x| x as f32).collect::<Vec<_>>(); let (p, r, s) = (f("pos"), f("rot"), f("scale")); Transform { translation: Vec3::new(p[0], p[1], p[2]), rotation: BQuat::from_xyzw(r[0], r[1], r[2], r[3]), scale: Vec3::new(s[0], s[1], s[2]) } }

    #[derive(Default)]
    struct Bilan { meshes: usize, exact: usize, gap: f64, nor: f64, col: f64, faux: Vec<String> }
    fn near(a: &[f64], b: &[f64], e: f64) -> bool { a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= e) }
    fn mat_pareil(w: &Value, g: &Value) -> bool {
        ["kind", "transparent", "side", "flat", "vcol", "depthWrite", "fog", "noAO", "map"].iter().all(|k| w[k] == g[k])
            && ["color", "emissive"].iter().all(|k| near(&v3(&w[*k]), &v3(&g[*k]), 1e-6)) && ["rough", "opacity", "metal", "alphaTest"].iter().all(|k| (w[k].as_f64().unwrap() - g[k].as_f64().unwrap()).abs() < 1e-6)
    }
    // the nodes alike: the tree, the transforms (wt/gt when posed, else from the file), each mesh's geometry and material
    fn nodes(wf: &Fichier<Value>, gf: &Fichier<Value>, wn: &[Value], gn: &[Value], posed: Option<(&[Transform], &[Transform], &[bool], &[bool])>, skip: &dyn Fn(usize, &str) -> bool, b: &mut Bilan, who: &str) {
        assert_eq!(wn.len(), gn.len(), "{who}: nœuds");
        let (wg, gg): (Vec<Geo>, Vec<Geo>) = (serde_json::from_value(wf.monde["geometries"].clone()).unwrap(), serde_json::from_value(gf.monde["geometries"].clone()).unwrap());
        for (i, (w, g)) in wn.iter().zip(gn).enumerate() {
            assert_eq!(w["parent"], g["parent"], "{who} {i}: parent");
            let vis = posed.map_or((w["visible"].as_bool().unwrap(), g["visible"].as_bool().unwrap()), |p| (p.2[i], p.3[i]));
            assert_eq!(vis.0, vis.1, "{who} {i}: visible");
            for (k, (wv, gv)) in ["pos", "rot", "scale"].iter().zip(match posed {
                Some((wt, gt, ..)) => [(wt[i].translation.to_array().map(|x| x as f64).to_vec(), gt[i].translation.to_array().map(|x| x as f64).to_vec()), (wt[i].rotation.to_array().map(|x| x as f64).to_vec(), gt[i].rotation.to_array().map(|x| x as f64).to_vec()), (wt[i].scale.to_array().map(|x| x as f64).to_vec(), gt[i].scale.to_array().map(|x| x as f64).to_vec())],
                None => [(v3(&w["pos"]), v3(&g["pos"])), (v3(&w["rot"]), v3(&g["rot"])), (v3(&w["scale"]), v3(&g["scale"]))],
            }) {
                if !skip(i, k) { assert!(near(&wv, &gv, 1e-6), "{who} {i}: {k} {gv:?} ≠ {wv:?}"); }
            }
            assert_eq!(w["mesh"].is_null(), g["mesh"].is_null(), "{who} {i}: maillage");
            if w["mesh"].is_null() { continue; }
            assert_eq!(w["mesh"]["cast"], g["mesh"]["cast"]);
            let (wm, gm) = (&wf.monde["materials"][w["mesh"]["mat"].as_u64().unwrap() as usize], &gf.monde["materials"][g["mesh"]["mat"].as_u64().unwrap() as usize]);
            assert!(mat_pareil(wm, gm), "{who} {i}: matériau {gm} ≠ {wm}");
            let (a, c) = (&wg[w["mesh"]["geo"].as_u64().unwrap() as usize], &gg[g["mesh"]["geo"].as_u64().unwrap() as usize]);
            b.meshes += 1;
            let (wp, gp) = (wf.f32s(a.pos), gf.f32s(c.pos));
            let counts = (wp.len(), wf.u32s(a.idx).len(), a.col.is_some(), a.nor.is_some()) == (gp.len(), gf.u32s(c.idx).len(), c.col.is_some(), c.nor.is_some());
            if !counts { b.faux.push(format!("{who} {i}: {} sommets {} indices ≠ JS {} {}", gp.len() / 3, gf.u32s(c.idx).len(), wp.len() / 3, wf.u32s(a.idx).len())); continue; }
            let gap = |x: Vec<f32>, y: Vec<f32>| x.iter().zip(&y).map(|(p, q)| (p - q).abs() as f64).fold(0.0, f64::max);
            let d = gap(wp, gp);
            b.gap = b.gap.max(d);
            b.nor = b.nor.max(gap(wf.f32s(a.nor), gf.f32s(c.nor)));
            b.col = b.col.max(gap(wf.f32s(a.col), gf.f32s(c.col)));
            if d <= 1e-4 { b.exact += 1; } else { b.faux.push(format!("{who} {i}: positions à {d}")); }
        }
    }
    fn fin(b: Bilan, who: &str, t: std::time::Duration) {
        eprintln!("{who}: bâti en {t:?}, {} maillages, {} exacts (positions ≤ 1e-4), écart max positions {:e}, normales {:e}, couleurs {:e}", b.meshes, b.exact, b.gap, b.nor, b.col);
        for f in b.faux.iter().take(20) { eprintln!("  {f}"); }
        assert!(b.faux.is_empty(), "{who}: {} maillages différents", b.faux.len());
    }
    fn mats(w: &Fichier<Value>, g: &Fichier<Value>, who: &str) {
        let (wm, gm) = (w.monde["materials"].as_array().unwrap(), g.monde["materials"].as_array().unwrap());
        assert_eq!((wm.len(), w.monde["geometries"].as_array().unwrap().len()), (gm.len(), g.monde["geometries"].as_array().unwrap().len()), "{who}: matériaux, géométries");
        for (i, (x, y)) in wm.iter().zip(gm).enumerate() { assert!(mat_pareil(x, y), "{who}: matériau {i} {y} ≠ {x}"); }
    }

    #[test]
    fn monstres_comme_le_js() {
        let t = std::time::Instant::now();
        let built = monstres();
        let t = t.elapsed();
        let (w, g) = (oracle("monstres"), relu(built, "monstres"));
        mats(&w, &g, "monstres");
        let mut b = Bilan::default();
        for (wm, gm) in w.monde["monstres"].as_array().unwrap().iter().zip(g.monde["monstres"].as_array().unwrap()) {
            let zone = wm["zone"].as_str().unwrap();
            for k in ["zone", "ring", "name", "kind", "fly", "foot", "joints"] { assert_eq!(wm[k], gm[k], "{zone}: {k}"); }
            assert!(near(&v3(&wm["lair"]), &v3(&gm["lair"]), 1e-9), "{zone}: lair");
            // the JS's export caught them posed at its clock: both posed alike by the game's poses (asleep, u = 0)
            let j: Joints = serde_json::from_value(wm["joints"].clone()).unwrap();
            let (wn, gn) = (wm["nodes"].as_array().unwrap(), gm["nodes"].as_array().unwrap());
            let (mut wt, mut gt): (Vec<Transform>, Vec<Transform>) = (wn.iter().map(tr).collect(), gn.iter().map(tr).collect());
            let (mut wv, mut gv): (Vec<bool>, Vec<bool>) = (wn.iter().map(|n| n["visible"].as_bool().unwrap()).collect(), gn.iter().map(|n| n["visible"].as_bool().unwrap()).collect());
            poser(zone, 0.0, 0.0, &j, &mut wt, &mut wv);
            poser(zone, 0.0, 0.0, &j, &mut gt, &mut gv);
            let (fly, fire) = (wm["fly"] == true, j.get("fire").map(|f| f[0]));
            // a flyer's root is where the JS's caught it on its circle, banked; the fire's size is drawn at random each frame
            let skip = move |i: usize, k: &str| (i == 0 && fly) || (Some(i) == fire && k == "scale");
            nodes(&w, &g, wn, gn, Some((&wt, &gt, &wv, &gv)), &skip, &mut b, zone);
        }
        fin(b, "monstres", t);
    }

    #[test]
    fn dieu_comme_le_js() {
        let t = std::time::Instant::now();
        let built = dieu();
        let t = t.elapsed();
        let (w, g) = (oracle("dieu"), relu(built, "dieu"));
        mats(&w, &g, "dieu");
        let (wd, gd) = (&w.monde["dieu"], &g.monde["dieu"]);
        assert_eq!(wd["joints"], gd["joints"], "dieu: joints");
        for k in 0..2 { assert!(near(&v3(&wd["epaule"][k]), &v3(&gd["epaule"][k]), 1e-9), "dieu: épaule"); }
        let mut b = Bilan::default();
        nodes(&w, &g, wd["nodes"].as_array().unwrap(), gd["nodes"].as_array().unwrap(), None, &|_, _| false, &mut b, "dieu");
        fin(b, "dieu", t);
    }
}
