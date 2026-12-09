// lisse.js and lisse-calcul.js: signed-distance primitives melted together, baked once into a mesh by surface nets (the smooth vegetation, kit.js's soft).
// The JS's numbers kept: f64 everywhere, the grid's samples in an f32 array as its Float32Array, V8's Math.hypot. lisse-travail.js's worker pool is only
// parallelism: the sync path (cuire) is the one ported.
use super::formes::{Forme, V3};

/// a distance and its box [lo, hi] for the bake's grid (none for a paint, which only colours)
pub struct Sdf { pub f: Box<dyn Fn(f64, f64, f64) -> f64>, pub b: Option<[V3; 2]> }
pub fn sdf(f: impl Fn(f64, f64, f64) -> f64 + 'static, lo: V3, hi: V3) -> Sdf { Sdf { f: Box::new(f), b: Some([lo, hi]) } }

/// a layer: melted into what is before it by k (0 sharp), or a paint that colours what lies within fade/2 of it; fine: baked apart on that grid (0 none)
pub struct Layer { pub d: Sdf, pub c: u32, pub k: f64, pub paint: bool, pub fade: f64, pub fine: f64 }
impl Layer {
    pub fn new(d: Sdf, c: u32) -> Layer { Layer { d, c, k: 0.0, paint: false, fade: 0.008, fine: 0.0 } }
    pub fn k(self, k: f64) -> Layer { Layer { k, ..self } }
    pub fn fine(self, fine: f64) -> Layer { Layer { fine, ..self } }
    pub fn paint(f: impl Fn(f64, f64, f64) -> f64 + 'static, c: u32, fade: f64) -> Layer { Layer { d: Sdf { f: Box::new(f), b: None }, c, k: 0.0, paint: true, fade, fine: 0.0 } }
}

/// V8's Math.hypot: scaled by the largest, Kahan-summed (not libm's hypot: the bake's signs must fall as the JS's)
pub fn hypot(v: &[f64]) -> f64 {
    let (mut max, mut nan) = (0f64, false);
    for &x in v { if x.is_nan() { nan = true } else if x.abs() > max { max = x.abs() } }
    if max == f64::INFINITY { return max; }
    if nan { return f64::NAN; }
    if max == 0.0 { return 0.0; }
    let (mut sum, mut comp) = (0f64, 0f64);
    for &x in v { let n = x.abs() / max; let s = n * n - comp; let p = sum + s; comp = (p - sum) - s; sum = p; }
    sum.sqrt() * max
}
fn sign(v: f64) -> f64 { if v == 0.0 { 0.0 } else { v.signum() } } // JS's Math.sign: 0 at 0
// new THREE.Color(hex).toArray(): linear, in f64
fn rgb(hex: u32) -> [f64; 3] {
    let c = |v: u32| { let c = (v & 255) as f64 / 255.0; if c < 0.04045 { c * 0.0773993808 } else { (c * 0.9478672986 + 0.0521327014).powf(2.4) } };
    [c(hex >> 16), c(hex >> 8), c(hex)]
}

// ---- the primitives
pub fn ell(c: V3, r: V3) -> Sdf {
    sdf(move |x, y, z| {
        let (px, py, pz) = ((x - c[0]) / r[0], (y - c[1]) / r[1], (z - c[2]) / r[2]);
        let (k0, k1) = (hypot(&[px, py, pz]), hypot(&[px / r[0], py / r[1], pz / r[2]]));
        if k1 < 1e-9 { -r[0].min(r[1]).min(r[2]) } else { (k0 * (k0 - 1.0)) / k1 }
    }, std::array::from_fn(|i| c[i] - r[i]), std::array::from_fn(|i| c[i] + r[i]))
}
pub fn ball(c: V3, r: f64) -> Sdf { ell(c, [r, r, r]) }
/// a cone with a ball at each end, r1 at a and r2 at b (Inigo Quilez's exact one)
pub fn cone(a: V3, b: V3, r1: f64, r2: f64) -> Sdf {
    sdf(move |x, y, z| {
        let (bx, by, bz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let l2 = bx * bx + by * by + bz * bz;
        let rr = r1 - r2;
        let (a2, il2) = (l2 - rr * rr, 1.0 / l2);
        let (px, py, pz) = (x - a[0], y - a[1], z - a[2]);
        let yy = px * bx + py * by + pz * bz;
        let zz = yy - l2;
        let (xx, xy, xz) = (px * l2 - bx * yy, py * l2 - by * yy, pz * l2 - bz * yy);
        let (x2, y2, z2) = (xx * xx + xy * xy + xz * xz, yy * yy * l2, zz * zz * l2);
        let k = sign(rr) * rr * rr * x2;
        if sign(zz) * a2 * z2 > k { return (x2 + z2).sqrt() * il2 - r2; }
        if sign(yy) * a2 * y2 < k { return (x2 + y2).sqrt() * il2 - r1; }
        (((x2 * a2) * il2).sqrt() + yy * rr) * il2 - r1
    }, std::array::from_fn(|i| (a[i] - r1).min(b[i] - r2)), std::array::from_fn(|i| (a[i] + r1).max(b[i] + r2)))
}
/// a standing cut cone, its foot at c, hh high, r1 at the foot and r2 at the top, every edge rounded by rr (IQ's capped cone)
pub fn cup(c: V3, hh: f64, r1: f64, r2: f64, rr: f64) -> Sdf {
    let m = r1.max(r2);
    sdf(move |x, y, z| {
        let (a, b, h) = (r1 - rr, r2 - rr, hh / 2.0 - rr);
        let (qx, qy) = (hypot(&[x - c[0], z - c[2]]), y - c[1] - hh / 2.0);
        let cax = qx - qx.min(if qy < 0.0 { a } else { b });
        let cay = qy.abs() - h;
        let (k2x, k2y) = (b - a, 2.0 * h);
        let t = (((b - qx) * k2x + (h - qy) * k2y) / (k2x * k2x + k2y * k2y)).max(0.0).min(1.0);
        let (cbx, cby) = (qx - b + k2x * t, qy - h + k2y * t);
        let s = if cbx < 0.0 && cay < 0.0 { -1.0 } else { 1.0 };
        s * (cax * cax + cay * cay).min(cbx * cbx + cby * cby).sqrt() - rr
    }, [c[0] - m, c[1], c[2] - m], [c[0] + m, c[1] + hh, c[2] + m])
}
/// a tapering chain of cones through the points
pub fn chain(pts: &[V3], r0: f64, r1: f64) -> Vec<Sdf> {
    let n = (pts.len() - 1) as f64;
    (1..pts.len()).map(|q| { let k = (q - 1) as f64; cone(pts[q - 1], pts[q], r0 + ((r1 - r0) * k) / n, r0 + ((r1 - r0) * (k + 1.0)) / n) }).collect()
}

/// mirrored in x: what is written for +x is on both sides
pub fn x2(f: Sdf) -> Sdf { let ([lo, hi], g) = (f.b.unwrap(), f.f); sdf(move |x, y, z| g(x.abs(), y, z), [-hi[0], lo[1], lo[2]], hi) }
/// squashed to a slab th thick round the plane n·p = o (ears): n a unit vector
pub fn slab(f: Sdf, n: V3, o: f64, th: f64) -> Sdf { let ([lo, hi], g) = (f.b.unwrap(), f.f); sdf(move |x, y, z| g(x, y, z).max((x * n[0] + y * n[1] + z * n[2] - o).abs() - th), lo, hi) }

// ---- the bake
struct L<'a> { d: &'a Sdf, rgb: [f64; 3], k: f64, paint: bool, fade: f64 }
fn field(ls: &[L], x: f64, y: f64, z: f64, mut col: Option<&mut [f64; 3]>) -> f64 {
    let mut d = 1e9;
    for l in ls {
        if !l.paint && d < 1e8 {
            let [lo, hi] = l.d.b.unwrap();
            let (gx, gy, gz) = ((lo[0] - x).max(0.0).max(x - hi[0]), (lo[1] - y).max(0.0).max(y - hi[1]), (lo[2] - z).max(0.0).max(z - hi[2]));
            let (m, g2) = (d + l.k, gx * gx + gy * gy + gz * gz);
            if g2 > 0.0 && (m <= 0.0 || g2 >= m * m) { continue; } // its box farther than what is there: it changes nothing
        }
        let e = (l.d.f)(x, y, z);
        if l.paint {
            let f = l.fade;
            if let Some(c) = col.as_deref_mut() { if e < f / 2.0 { let w = ((f / 2.0 - e) / f).min(1.0); for i in 0..3 { c[i] += (l.rgb[i] - c[i]) * w; } } }
            continue;
        }
        if l.k == 0.0 { if e < d { d = e; if let Some(c) = col.as_deref_mut() { *c = l.rgb; } } continue; }
        let h = (0.5 + (0.5 * (e - d)) / l.k).max(0.0).min(1.0); // IQ's smooth min, the colour mixed with it
        d = e + (d - e) * h - l.k * h * (1.0 - h);
        if let Some(c) = col.as_deref_mut() { for i in 0..3 { c[i] = l.rgb[i] + (c[i] - l.rgb[i]) * h; } }
    }
    d
}
// the field sampled every h in its box, a vertex per cell the surface crosses (the mean of its crossings), a quad per crossed grid edge
fn nets(ls: &[L], h: f64) -> Forme {
    let solid: Vec<&L> = ls.iter().filter(|l| !l.paint).collect();
    let pad = 2.0 * h + solid.iter().fold(0f64, |m, l| m.max(l.k));
    let lo: V3 = std::array::from_fn(|i| solid.iter().fold(f64::INFINITY, |m, l| m.min(l.d.b.unwrap()[0][i])) - pad);
    let hi: V3 = std::array::from_fn(|i| solid.iter().fold(f64::NEG_INFINITY, |m, l| m.max(l.d.b.unwrap()[1][i])) + pad);
    let n: [usize; 3] = std::array::from_fn(|i| ((hi[i] - lo[i]) / h).ceil() as usize + 1);
    let at = |i: usize, j: usize, k: usize| i + n[0] * (j + n[1] * k);
    let mut val = vec![0f32; n[0] * n[1] * n[2]];
    let step = 1.5 * h; // far from the surface the distance drops by at most a step a step: read again only once it may be near
    for k in 0..n[2] { for j in 0..n[1] {
        let (mut est, mut sg) = (0f64, 1f64);
        for i in 0..n[0] {
            if est > 2.0 * h { val[at(i, j, k)] = (sg * est) as f32; est -= step; continue; }
            let v = field(ls, lo[0] + i as f64 * h, lo[1] + j as f64 * h, lo[2] + k as f64 * h, None);
            val[at(i, j, k)] = v as f32;
            sg = if v < 0.0 { -1.0 } else { 1.0 };
            est = v.abs() - step;
        }
    } }
    const C: [[usize; 3]; 8] = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [1, 1, 0], [0, 0, 1], [1, 0, 1], [0, 1, 1], [1, 1, 1]];
    const E: [[usize; 2]; 12] = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
    let (mut vert, mut f, mut col, e) = (vec![-1i32; val.len()], Forme::default(), [0f64; 3], h * 0.25);
    let mut idx: Vec<u32> = vec![];
    for k in 0..n[2] - 1 { for j in 0..n[1] - 1 { for i in 0..n[0] - 1 {
        let v: [f64; 8] = std::array::from_fn(|c| val[at(i + C[c][0], j + C[c][1], k + C[c][2])] as f64);
        if v.iter().all(|&s| s < 0.0) || v.iter().all(|&s| s >= 0.0) { continue; }
        let (mut s, mut m) = ([0f64; 3], 0f64);
        for [a, b] in E { if (v[a] < 0.0) != (v[b] < 0.0) {
            let t = v[a] / (v[a] - v[b]);
            for q in 0..3 { s[q] += C[a][q] as f64 + (C[b][q] as f64 - C[a][q] as f64) * t; }
            m += 1.0;
        } }
        let (x, y, z) = (lo[0] + (i as f64 + s[0] / m) * h, lo[1] + (j as f64 + s[1] / m) * h, lo[2] + (k as f64 + s[2] / m) * h);
        let g = [field(ls, x + e, y, z, None) - field(ls, x - e, y, z, None), field(ls, x, y + e, z, None) - field(ls, x, y - e, z, None), field(ls, x, y, z + e, None) - field(ls, x, y, z - e, None)];
        let gl = match hypot(&g) { l if l == 0.0 || l.is_nan() => 1.0, l => l };
        field(ls, x, y, z, Some(&mut col)); // col carries over from the last vertex, as the JS's
        vert[at(i, j, k)] = f.pos.len() as i32;
        f.pos.push([x as f32, y as f32, z as f32]);
        f.nor.push([(g[0] / gl) as f32, (g[1] / gl) as f32, (g[2] / gl) as f32]);
        f.col.push(col.map(|c| c as f32));
    } } }
    // each crossed edge: the four cells round it, turned so the face looks out
    let mut quad = |a: i32, b: i32, c: i32, d: i32, out: bool| { let [a, b, c, d] = [a, b, c, d].map(|v| v as u32); if out { idx.extend([a, b, c, a, c, d]) } else { idx.extend([a, c, b, a, d, c]) } };
    for k in 1..n[2] - 1 { for j in 1..n[1] - 1 { for i in 1..n[0] - 1 {
        let s = val[at(i, j, k)] < 0.0;
        if s != (val[at(i + 1, j, k)] < 0.0) { quad(vert[at(i, j - 1, k - 1)], vert[at(i, j, k - 1)], vert[at(i, j, k)], vert[at(i, j - 1, k)], s); }
        if s != (val[at(i, j + 1, k)] < 0.0) { quad(vert[at(i - 1, j, k - 1)], vert[at(i - 1, j, k)], vert[at(i, j, k)], vert[at(i, j, k - 1)], s); }
        if s != (val[at(i, j, k + 1)] < 0.0) { quad(vert[at(i - 1, j - 1, k)], vert[at(i, j - 1, k)], vert[at(i, j, k)], vert[at(i - 1, j, k)], s); }
    } } }
    f.idx = Some(idx);
    f
}
// at most about `most` triangles: the grid coarsened to fit
fn fit(ls: &[L], h: f64, most: f64) -> Forme {
    let g = nets(ls, h);
    let n = g.idx.as_ref().unwrap().len() as f64 / 3.0;
    if n > most * 1.15 { nets(ls, h * (n / most).sqrt()) } else { g }
}
/// lisse.bake: the layers grouped by fine (each its own grid), each group fitted to most triangles, all in one mesh (pos, nor, col, indexed)
/// shortcut: h one step, not [x, y, z] steps; no prop uses those (the beasts' wings do), port them with the beasts
pub fn bake(layers: &[Layer], h: f64, most: f64) -> Forme {
    let mut groups: Vec<(f64, f64, Vec<L>)> = vec![]; // (grid, its first layer's fine, layers)
    for l in layers {
        let k = if l.fine == 0.0 { 0.0 } else if l.fine < 0.5 { l.fine } else { h.min(0.0045) };
        let it = L { d: &l.d, rgb: rgb(l.c), k: l.k, paint: l.paint, fade: l.fade };
        match groups.iter_mut().find(|g| g.0 == k) { Some(g) => g.2.push(it), None => groups.push((k, l.fine, vec![it])) }
    }
    let gs: Vec<Forme> = groups.iter().map(|(k, fine, ls)| if *k != 0.0 { fit(ls, *k, if *fine < 0.5 { most } else { most.max(1500.0) }) } else { fit(ls, h, most) }).collect();
    if gs.len() > 1 { Forme::merge_geometries(&gs, false) } else { gs.into_iter().next().unwrap() }
}
