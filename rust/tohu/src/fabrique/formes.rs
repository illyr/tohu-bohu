// three.js's geometries (0.170, the JS game's) as jeu/kit.js and the regions build them: a BufferGeometry's attributes in f32, every sum in f64 from those f32,
// in three's own order, so a shape comes out as three's to the bit, or within an ulp where Rust's trig differs from V8's (test: temoins/formes.json, outils/exporter-formes.mjs).
use std::collections::HashMap;
use std::f64::consts::PI;

pub type V3 = [f64; 3];
pub type P2 = [f64; 2];
pub type Mat4 = [f64; 16]; // three's Matrix4.elements: column after column
pub type Quat = [f64; 4]; // x, y, z, w

/// three's BufferGeometry: an empty Vec is an attribute it lacks; idx None, not indexed; groups (start, count, materialIndex)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Forme { pub pos: Vec<[f32; 3]>, pub nor: Vec<[f32; 3]>, pub uv: Vec<[f32; 2]>, pub col: Vec<[f32; 3]>, pub idx: Option<Vec<u32>>, pub groups: Vec<(usize, usize, usize)> }

// ---- three's Vector3 / Matrix4 / Quaternion, each formula as three writes it
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn len(a: V3) -> f64 { dot(a, a).sqrt() }
fn normalize(a: V3) -> V3 { let l = len(a); let s = 1.0 / if l == 0.0 { 1.0 } else { l }; [a[0] * s, a[1] * s, a[2] * s] } // divideScalar: times 1/length
fn d3(a: [f32; 3]) -> V3 { [a[0] as f64, a[1] as f64, a[2] as f64] }
fn f3(a: V3) -> [f32; 3] { [a[0] as f32, a[1] as f32, a[2] as f32] }
fn sign(v: f64) -> f64 { if v == 0.0 { 0.0 } else { v.signum() } } // JS's Math.sign: 0 at 0
fn int32(v: f64) -> i32 { if v.is_finite() { v.trunc().rem_euclid(4294967296.0) as u32 as i32 } else { 0 } } // JS's ~~v
use super::kit::round as js_round;

/// Matrix4.set: the arguments row by row
pub fn mat4(r: [f64; 16]) -> Mat4 { std::array::from_fn(|k| r[(k % 4) * 4 + k / 4]) }
pub fn translation(x: f64, y: f64, z: f64) -> Mat4 { mat4([1.0, 0.0, 0.0, x, 0.0, 1.0, 0.0, y, 0.0, 0.0, 1.0, z, 0.0, 0.0, 0.0, 1.0]) }
pub fn scaling(x: f64, y: f64, z: f64) -> Mat4 { mat4([x, 0.0, 0.0, 0.0, 0.0, y, 0.0, 0.0, 0.0, 0.0, z, 0.0, 0.0, 0.0, 0.0, 1.0]) }
pub fn rotation_x(t: f64) -> Mat4 { let (c, s) = (t.cos(), t.sin()); mat4([1.0, 0.0, 0.0, 0.0, 0.0, c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0]) }
pub fn rotation_y(t: f64) -> Mat4 { let (c, s) = (t.cos(), t.sin()); mat4([c, 0.0, s, 0.0, 0.0, 1.0, 0.0, 0.0, -s, 0.0, c, 0.0, 0.0, 0.0, 0.0, 1.0]) }
pub fn rotation_z(t: f64) -> Mat4 { let (c, s) = (t.cos(), t.sin()); mat4([c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]) }
// Matrix4.makeRotationAxis, the axis of unit length
fn rotation_axis(a: V3, angle: f64) -> Mat4 {
    let (c, s) = (angle.cos(), angle.sin());
    let (t, [x, y, z]) = (1.0 - c, a);
    let (tx, ty) = (t * x, t * y);
    mat4([tx * x + c, tx * y - s * z, tx * z + s * y, 0.0, tx * y + s * z, ty * y + c, ty * z - s * x, 0.0, tx * z - s * y, ty * z + s * x, t * z * z + c, 0.0, 0.0, 0.0, 0.0, 1.0])
}
/// Matrix4.compose: an Object3D's matrix from its position, quaternion and scale
pub fn compose(p: V3, q: Quat, s: V3) -> Mat4 {
    let [x, y, z, w] = q;
    let (x2, y2, z2) = (x + x, y + y, z + z);
    let (xx, xy, xz, yy, yz, zz) = (x * x2, x * y2, x * z2, y * y2, y * z2, z * z2);
    let (wx, wy, wz) = (w * x2, w * y2, w * z2);
    [(1.0 - (yy + zz)) * s[0], (xy + wz) * s[0], (xz - wy) * s[0], 0.0, (xy - wz) * s[1], (1.0 - (xx + zz)) * s[1], (yz + wx) * s[1], 0.0,
     (xz + wy) * s[2], (yz - wx) * s[2], (1.0 - (xx + yy)) * s[2], 0.0, p[0], p[1], p[2], 1.0]
}
/// Quaternion.setFromUnitVectors: the turn taking unit vector a onto unit vector b
pub fn quat_from_unit_vectors(a: V3, b: V3) -> Quat {
    let r = dot(a, b) + 1.0;
    let q = if r < f64::EPSILON { if a[0].abs() > a[2].abs() { [-a[1], a[0], 0.0, 0.0] } else { [0.0, -a[2], a[1], 0.0] } } else { let c = cross(a, b); [c[0], c[1], c[2], r] };
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l == 0.0 { [0.0, 0.0, 0.0, 1.0] } else { let l = 1.0 / l; [q[0] * l, q[1] * l, q[2] * l, q[3] * l] }
}
fn apply_m4(e: &Mat4, [x, y, z]: V3) -> V3 {
    let w = 1.0 / (e[3] * x + e[7] * y + e[11] * z + e[15]);
    [(e[0] * x + e[4] * y + e[8] * z + e[12]) * w, (e[1] * x + e[5] * y + e[9] * z + e[13]) * w, (e[2] * x + e[6] * y + e[10] * z + e[14]) * w]
}
// Matrix3.getNormalMatrix: the inverse transpose of m's upper 3 × 3
fn normal_matrix(m: &Mat4) -> [f64; 9] {
    let [n11, n21, n31, n12, n22, n32, n13, n23, n33] = [m[0], m[1], m[2], m[4], m[5], m[6], m[8], m[9], m[10]];
    let (t11, t12, t13) = (n33 * n22 - n32 * n23, n32 * n13 - n33 * n12, n23 * n12 - n22 * n13);
    let det = n11 * t11 + n21 * t12 + n31 * t13;
    if det == 0.0 { return [0.0; 9]; }
    let di = 1.0 / det;
    let i = [t11 * di, (n31 * n23 - n33 * n21) * di, (n32 * n21 - n31 * n22) * di, t12 * di, (n33 * n11 - n31 * n13) * di, (n31 * n12 - n32 * n11) * di, t13 * di, (n21 * n13 - n23 * n11) * di, (n22 * n11 - n21 * n12) * di];
    [i[0], i[3], i[6], i[1], i[4], i[7], i[2], i[5], i[8]]
}

impl Forme {
    /// applyMatrix4: the positions by m, the normals by its normal matrix, renormalised
    pub fn apply_matrix4(mut self, m: &Mat4) -> Self {
        for p in &mut self.pos { *p = f3(apply_m4(m, d3(*p))); }
        let e = normal_matrix(m);
        for n in &mut self.nor { let [x, y, z] = d3(*n); *n = f3(normalize([e[0] * x + e[3] * y + e[6] * z, e[1] * x + e[4] * y + e[7] * z, e[2] * x + e[5] * y + e[8] * z])); }
        self
    }
    pub fn apply_quaternion(self, q: Quat) -> Self { self.apply_matrix4(&compose([0.0; 3], q, [1.0; 3])) }
    pub fn rotate_x(self, a: f64) -> Self { self.apply_matrix4(&rotation_x(a)) }
    pub fn rotate_y(self, a: f64) -> Self { self.apply_matrix4(&rotation_y(a)) }
    pub fn rotate_z(self, a: f64) -> Self { self.apply_matrix4(&rotation_z(a)) }
    pub fn translate(self, x: f64, y: f64, z: f64) -> Self { self.apply_matrix4(&translation(x, y, z)) }
    pub fn scale(self, x: f64, y: f64, z: f64) -> Self { self.apply_matrix4(&scaling(x, y, z)) }

    /// computeVertexNormals: each corner the sum of its faces' cross products (summed in f32, as three), normalised
    pub fn compute_vertex_normals(&mut self) {
        let p = &self.pos;
        let mut n = vec![[0f32; 3]; p.len()];
        let face = |a: usize, b: usize, c: usize| { let pb = d3(p[b]); cross(sub(d3(p[c]), pb), sub(d3(p[a]), pb)) };
        match &self.idx {
            Some(ix) => for t in ix.chunks_exact(3) {
                let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
                let cb = face(a, b, c);
                let [na, nb, nc] = [add(d3(n[a]), cb), add(d3(n[b]), cb), add(d3(n[c]), cb)]; // all read before any is written, as three
                (n[a], n[b], n[c]) = (f3(na), f3(nb), f3(nc));
            },
            None => for k in (0..p.len() / 3 * 3).step_by(3) { let cb = f3(face(k, k + 1, k + 2)); (n[k], n[k + 1], n[k + 2]) = (cb, cb, cb); },
        }
        self.nor = n;
        self.normalize_normals();
    }
    fn normalize_normals(&mut self) { for n in &mut self.nor { *n = f3(normalize(d3(*n))); } }

    /// toNonIndexed: every corner its own vertex, the groups as they were (the same numbers now count vertices)
    pub fn to_non_indexed(&self) -> Forme {
        let Some(ix) = &self.idx else { return self.clone() };
        fn pick<T: Copy>(a: &[T], ix: &[u32]) -> Vec<T> { if a.is_empty() { vec![] } else { ix.iter().map(|&i| a[i as usize]).collect() } }
        Forme { pos: pick(&self.pos, ix), nor: pick(&self.nor, ix), uv: pick(&self.uv, ix), col: pick(&self.col, ix), idx: None, groups: self.groups.clone() }
    }

    // ---- the constructors
    /// BoxGeometry (box is a Rust keyword): six planes, a group each, +x −x +y −y +z −z
    pub fn cuboid(w: f64, h: f64, d: f64, ws: usize, hs: usize, ds: usize) -> Forme {
        let mut f = Forme { idx: Some(vec![]), ..Default::default() };
        let (mut start, mut nv) = (0, 0u32);
        let planes = [(2, 1, 0, -1.0, -1.0, d, h, w, ds, hs), (2, 1, 0, 1.0, -1.0, d, h, -w, ds, hs), (0, 2, 1, 1.0, 1.0, w, d, h, ws, ds),
                      (0, 2, 1, 1.0, -1.0, w, d, -h, ws, ds), (0, 1, 2, 1.0, -1.0, w, h, d, ws, hs), (0, 1, 2, -1.0, -1.0, w, h, -d, ws, hs)];
        for (m, (u, v, a, udir, vdir, pw, ph, pd, gx, gy)) in planes.into_iter().enumerate() {
            let (sw, sh, gx1) = (pw / gx as f64, ph / gy as f64, gx as u32 + 1);
            for iy in 0..=gy { for ix in 0..=gx {
                let mut p = [0.0; 3];
                p[u] = (ix as f64 * sw - pw / 2.0) * udir;
                p[v] = (iy as f64 * sh - ph / 2.0) * vdir;
                p[a] = pd / 2.0;
                let mut n = [0.0; 3];
                n[a] = if pd > 0.0 { 1.0 } else { -1.0 };
                f.pos.push(f3(p)); f.nor.push(f3(n));
                f.uv.push([(ix as f64 / gx as f64) as f32, (1.0 - iy as f64 / gy as f64) as f32]);
            } }
            let ix = f.idx.as_mut().unwrap();
            for iy in 0..gy as u32 { for x in 0..gx as u32 {
                let (a, b, c, d) = (nv + x + gx1 * iy, nv + x + gx1 * (iy + 1), nv + x + 1 + gx1 * (iy + 1), nv + x + 1 + gx1 * iy);
                ix.extend([a, b, d, b, c, d]);
            } }
            f.groups.push((start, gx * gy * 6, m));
            start += gx * gy * 6;
            nv += gx1 * (gy as u32 + 1);
        }
        f
    }
    /// PlaneGeometry: in the xy plane, facing +z
    pub fn plane(w: f64, h: f64, ws: usize, hs: usize) -> Forme {
        let mut f = Forme::default();
        let (sw, sh, gx1) = (w / ws as f64, h / hs as f64, ws as u32 + 1);
        for iy in 0..=hs { for ix in 0..=ws {
            let (x, y) = (ix as f64 * sw - w / 2.0, iy as f64 * sh - h / 2.0);
            f.pos.push(f3([x, -y, 0.0])); f.nor.push([0.0, 0.0, 1.0]);
            f.uv.push([(ix as f64 / ws as f64) as f32, (1.0 - iy as f64 / hs as f64) as f32]);
        } }
        let mut ix = vec![];
        for iy in 0..hs as u32 { for x in 0..ws as u32 { ix.extend([x + gx1 * iy, x + gx1 * (iy + 1), x + 1 + gx1 * iy, x + gx1 * (iy + 1), x + 1 + gx1 * (iy + 1), x + 1 + gx1 * iy]); } }
        f.idx = Some(ix);
        f
    }
    /// SphereGeometry
    pub fn sphere(r: f64, ws: usize, hs: usize, phi0: f64, phi_len: f64, theta0: f64, theta_len: f64) -> Forme {
        let (ws, hs) = (ws.max(3), hs.max(2));
        let theta_end = (theta0 + theta_len).min(PI);
        let mut f = Forme::default();
        for iy in 0..=hs {
            let v = iy as f64 / hs as f64;
            let off = if iy == 0 && theta0 == 0.0 { 0.5 / ws as f64 } else if iy == hs && theta_end == PI { -0.5 / ws as f64 } else { 0.0 };
            for ix in 0..=ws {
                let u = ix as f64 / ws as f64;
                let p = [-r * (phi0 + u * phi_len).cos() * (theta0 + v * theta_len).sin(), r * (theta0 + v * theta_len).cos(), r * (phi0 + u * phi_len).sin() * (theta0 + v * theta_len).sin()];
                f.pos.push(f3(p)); f.nor.push(f3(normalize(p))); f.uv.push([(u + off) as f32, (1.0 - v) as f32]);
            }
        }
        let g = |iy: usize, ix: usize| (iy * (ws + 1) + ix) as u32;
        let mut ix = vec![];
        for iy in 0..hs { for x in 0..ws {
            let (a, b, c, d) = (g(iy, x + 1), g(iy, x), g(iy + 1, x), g(iy + 1, x + 1));
            if iy != 0 || theta0 > 0.0 { ix.extend([a, b, d]); }
            if iy != hs - 1 || theta_end < PI { ix.extend([b, c, d]); }
        } }
        f.idx = Some(ix);
        f
    }
    /// PolyhedronGeometry: each face cut detail times, pushed out onto the sphere; flat normals at detail 0, round above
    pub fn polyhedron(vs: &[f64], faces: &[usize], radius: f64, detail: usize) -> Forme {
        let at = |i: usize| [vs[i * 3], vs[i * 3 + 1], vs[i * 3 + 2]];
        let lerp = |a: V3, b: V3, t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
        let mut buf: Vec<V3> = vec![];
        let cols = detail + 1;
        for t in faces.chunks_exact(3) {
            let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
            let v: Vec<Vec<V3>> = (0..=cols).map(|i| {
                let (aj, bj, rows) = (lerp(a, c, i as f64 / cols as f64), lerp(b, c, i as f64 / cols as f64), cols - i);
                (0..=rows).map(|j| if j == 0 && i == cols { aj } else { lerp(aj, bj, j as f64 / rows as f64) }).collect()
            }).collect();
            for i in 0..cols { for j in 0..2 * (cols - i) - 1 {
                let k = j / 2;
                buf.extend(if j % 2 == 0 { [v[i][k + 1], v[i + 1][k], v[i][k]] } else { [v[i][k + 1], v[i + 1][k + 1], v[i + 1][k]] });
            } }
        }
        for p in &mut buf { let n = normalize(*p); *p = [n[0] * radius, n[1] * radius, n[2] * radius]; }
        let azimuth = |p: V3| p[2].atan2(-p[0]);
        let mut uv: Vec<P2> = buf.iter().map(|&p| [1.0 - ((-p[1]).atan2((p[0] * p[0] + p[2] * p[2]).sqrt()) / PI + 0.5), azimuth(p) / 2.0 / PI + 0.5]).map(|[v, u]| [u, v]).collect();
        for t in 0..buf.len() / 3 {
            let c = add(add(buf[t * 3], buf[t * 3 + 1]), buf[t * 3 + 2]);
            let azi = azimuth([c[0] * (1.0 / 3.0), c[1] * (1.0 / 3.0), c[2] * (1.0 / 3.0)]);
            for k in t * 3..t * 3 + 3 {
                if azi < 0.0 && uv[k][0] == 1.0 { uv[k][0] -= 1.0; }
                if buf[k][0] == 0.0 && buf[k][2] == 0.0 { uv[k][0] = azi / 2.0 / PI + 0.5; }
            }
        }
        for t in uv.chunks_exact_mut(3) { // the seam: a face straddling u = 0 / 1 brought whole to the right
            let (max, min) = (t[0][0].max(t[1][0]).max(t[2][0]), t[0][0].min(t[1][0]).min(t[2][0]));
            if max > 0.9 && min < 0.1 { for p in t.iter_mut() { if p[0] < 0.2 { p[0] += 1.0; } } }
        }
        let pos: Vec<[f32; 3]> = buf.iter().map(|&p| f3(p)).collect();
        let mut f = Forme { nor: pos.clone(), pos, uv: uv.iter().map(|p| [p[0] as f32, p[1] as f32]).collect(), ..Default::default() };
        if detail == 0 { f.compute_vertex_normals() } else { f.normalize_normals() }
        f
    }
    pub fn icosahedron(r: f64, detail: usize) -> Forme {
        let t = (1.0 + 5f64.sqrt()) / 2.0;
        Forme::polyhedron(&[-1.0, t, 0.0, 1.0, t, 0.0, -1.0, -t, 0.0, 1.0, -t, 0.0, 0.0, -1.0, t, 0.0, 1.0, t, 0.0, -1.0, -t, 0.0, 1.0, -t, t, 0.0, -1.0, t, 0.0, 1.0, -t, 0.0, -1.0, -t, 0.0, 1.0],
            &[0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1, 8, 3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1], r, detail)
    }
    pub fn dodecahedron(r: f64, detail: usize) -> Forme {
        let t = (1.0 + 5f64.sqrt()) / 2.0;
        let s = 1.0 / t;
        Forme::polyhedron(&[-1.0, -1.0, -1.0, -1.0, -1.0, 1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, 1.0, -1.0, 1.0, 1.0, 1.0,
            0.0, -s, -t, 0.0, -s, t, 0.0, s, -t, 0.0, s, t, -s, -t, 0.0, -s, t, 0.0, s, -t, 0.0, s, t, 0.0, -t, 0.0, -s, t, 0.0, -s, -t, 0.0, s, t, 0.0, s],
            &[3, 11, 7, 3, 7, 15, 3, 15, 13, 7, 19, 17, 7, 17, 6, 7, 6, 15, 17, 4, 8, 17, 8, 10, 17, 10, 6, 8, 0, 16, 8, 16, 2, 8, 2, 10, 0, 12, 1, 0, 1, 18, 0, 18, 16,
              6, 10, 2, 6, 2, 13, 6, 13, 15, 2, 16, 18, 2, 18, 3, 2, 3, 13, 18, 1, 9, 18, 9, 11, 18, 11, 3, 4, 14, 12, 4, 12, 0, 4, 0, 8, 11, 9, 5, 11, 5, 19, 11, 19, 7,
              19, 5, 14, 19, 14, 4, 19, 4, 17, 1, 12, 14, 1, 14, 5, 1, 5, 9], r, detail)
    }
    pub fn tetrahedron(r: f64, detail: usize) -> Forme { Forme::polyhedron(&[1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, -1.0], &[2, 1, 0, 0, 3, 2, 1, 3, 0, 2, 3, 1], r, detail) }
    pub fn octahedron(r: f64, detail: usize) -> Forme {
        Forme::polyhedron(&[1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0], &[0, 2, 4, 0, 4, 3, 0, 3, 5, 0, 5, 2, 1, 2, 5, 1, 5, 3, 1, 3, 4, 1, 4, 2], r, detail)
    }
    /// TorusGeometry: round z, arc radians of it
    pub fn torus(r: f64, tube: f64, radial: usize, tubular: usize, arc: f64) -> Forme {
        let mut f = Forme::default();
        for j in 0..=radial { for i in 0..=tubular {
            let (u, v) = (i as f64 / tubular as f64 * arc, j as f64 / radial as f64 * PI * 2.0);
            let p = [(r + tube * v.cos()) * u.cos(), (r + tube * v.cos()) * u.sin(), tube * v.sin()];
            f.pos.push(f3(p)); f.nor.push(f3(normalize(sub(p, [r * u.cos(), r * u.sin(), 0.0]))));
            f.uv.push([(i as f64 / tubular as f64) as f32, (j as f64 / radial as f64) as f32]);
        } }
        let (t1, mut ix) = (tubular as u32 + 1, vec![]);
        for j in 1..=radial as u32 { for i in 1..=tubular as u32 { let (a, b, c, d) = (t1 * j + i - 1, t1 * (j - 1) + i - 1, t1 * (j - 1) + i, t1 * j + i); ix.extend([a, b, d, b, c, d]); } }
        f.idx = Some(ix);
        f
    }
    /// CylinderGeometry: its side (group 0), its top (1) and bottom (2) caps unless open or of no radius
    pub fn cylinder(rt: f64, rb: f64, h: f64, radial: usize, hsegs: usize, open: bool, theta0: f64, theta_len: f64) -> Forme {
        let mut f = Forme::default();
        let (mut ix, mut index, mut start, half) = (vec![], 0u32, 0, h / 2.0);
        let slope = (rb - rt) / h;
        let mut rows = vec![];
        for y in 0..=hsegs {
            let v = y as f64 / hsegs as f64;
            let r = v * (rb - rt) + rt;
            rows.push((0..=radial).map(|x| {
                let u = x as f64 / radial as f64;
                let th = u * theta_len + theta0;
                let (s, c) = (th.sin(), th.cos());
                f.pos.push(f3([r * s, -v * h + half, r * c])); f.nor.push(f3(normalize([s, slope, c]))); f.uv.push([u as f32, (1.0 - v) as f32]);
                index += 1;
                index - 1
            }).collect::<Vec<u32>>());
        }
        for x in 0..radial { for y in 0..hsegs {
            let (a, b, c, d) = (rows[y][x], rows[y + 1][x], rows[y + 1][x + 1], rows[y][x + 1]);
            if rt > 0.0 || y != 0 { ix.extend([a, b, d]); }
            if rb > 0.0 || y != hsegs - 1 { ix.extend([b, c, d]); }
        } }
        f.groups.push((0, ix.len(), 0));
        start += ix.len();
        for top in [true, false] {
            let (r, sg) = if top { (rt, 1.0) } else { (rb, -1.0) };
            if open || r <= 0.0 { continue; }
            let c0 = index;
            for _ in 1..=radial { f.pos.push(f3([0.0, half * sg, 0.0])); f.nor.push(f3([0.0, sg, 0.0])); f.uv.push([0.5, 0.5]); index += 1; }
            let e0 = index;
            for x in 0..=radial {
                let th = x as f64 / radial as f64 * theta_len + theta0;
                let (c, s) = (th.cos(), th.sin());
                f.pos.push(f3([r * s, half * sg, r * c])); f.nor.push(f3([0.0, sg, 0.0])); f.uv.push([(c * 0.5 + 0.5) as f32, (s * 0.5 * sg + 0.5) as f32]);
                index += 1;
            }
            for x in 0..radial as u32 { let (c, i) = (c0 + x, e0 + x); ix.extend(if top { [i, i + 1, c] } else { [i + 1, i, c] }); }
            f.groups.push((start, radial * 3, if top { 1 } else { 2 }));
            start += radial * 3;
        }
        f.idx = Some(ix);
        f
    }
    /// ConeGeometry: a cylinder of no top
    pub fn cone(r: f64, h: f64, radial: usize, hsegs: usize, open: bool, theta0: f64, theta_len: f64) -> Forme { Forme::cylinder(0.0, r, h, radial, hsegs, open, theta0, theta_len) }
    /// CircleGeometry: a fan round its centre, facing +z
    pub fn circle(r: f64, segs: usize, theta0: f64, theta_len: f64) -> Forme {
        let segs = segs.max(3);
        let mut f = Forme { pos: vec![[0.0; 3]], nor: vec![[0.0, 0.0, 1.0]], uv: vec![[0.5, 0.5]], ..Default::default() };
        for s in 0..=segs {
            let a = theta0 + s as f64 / segs as f64 * theta_len;
            let (x, y) = (r * a.cos(), r * a.sin());
            f.pos.push(f3([x, y, 0.0])); f.nor.push([0.0, 0.0, 1.0]); f.uv.push([((x / r + 1.0) / 2.0) as f32, ((y / r + 1.0) / 2.0) as f32]);
        }
        f.idx = Some((1..=segs as u32).flat_map(|i| [i, i + 1, 0]).collect());
        f
    }
    /// RingGeometry: a disc with a hole, facing +z
    pub fn ring(r0: f64, r1: f64, tsegs: usize, psegs: usize, theta0: f64, theta_len: f64) -> Forme {
        let (tsegs, psegs) = (tsegs.max(3), psegs.max(1));
        let (mut f, mut r, step) = (Forme::default(), r0, (r1 - r0) / psegs as f64);
        for _ in 0..=psegs {
            for i in 0..=tsegs {
                let a = theta0 + i as f64 / tsegs as f64 * theta_len;
                let (x, y) = (r * a.cos(), r * a.sin());
                f.pos.push(f3([x, y, 0.0])); f.nor.push([0.0, 0.0, 1.0]); f.uv.push([((x / r1 + 1.0) / 2.0) as f32, ((y / r1 + 1.0) / 2.0) as f32]);
            }
            r += step;
        }
        let (t, mut ix) = (tsegs as u32, vec![]);
        for j in 0..psegs as u32 { for i in 0..t { let s = i + j * (t + 1); ix.extend([s, s + t + 1, s + 1, s + t + 1, s + t + 2, s + 1]); } }
        f.idx = Some(ix);
        f
    }
    /// LatheGeometry: the profile (x out, y up) turned round y
    pub fn lathe(pts: &[P2], segs: usize, phi0: f64, phi_len: f64) -> Forme {
        let phi_len = phi_len.clamp(0.0, PI * 2.0);
        let (n, mut init, mut prev) = (pts.len(), vec![], [0.0; 3]);
        for j in 0..n {
            if j == n - 1 && j != 0 { init.push(prev); continue; }
            let (dx, dy) = (pts[j + 1][0] - pts[j][0], pts[j + 1][1] - pts[j][1]);
            let cur = [dy * 1.0, -dx, dy * 0.0];
            init.push(normalize(if j == 0 { cur } else { add(cur, prev) }));
            prev = cur;
        }
        let mut f = Forme::default();
        for i in 0..=segs {
            let phi = phi0 + i as f64 * (1.0 / segs as f64) * phi_len;
            let (s, c) = (phi.sin(), phi.cos());
            for j in 0..n {
                f.pos.push(f3([pts[j][0] * s, pts[j][1], pts[j][0] * c]));
                f.uv.push([(i as f64 / segs as f64) as f32, (j as f64 / (n - 1) as f64) as f32]);
                f.nor.push(f3([init[j][0] * s, init[j][1], init[j][0] * c]));
            }
        }
        let (n, mut ix) = (n as u32, vec![]);
        for i in 0..segs as u32 { for j in 0..n - 1 { let a = j + i * n; ix.extend([a, a + n, a + 1, a + n + 1, a + 1, a + n]); } }
        f.idx = Some(ix);
        f
    }
    /// CapsuleGeometry (0.170's: a lathe of two quarter arcs and the line between)
    pub fn capsule(r: f64, l: f64, cap_segs: usize, radial: usize) -> Forme {
        let mut p = Trace::default();
        p.absarc(0.0, -l / 2.0, r, PI * 1.5, 0.0, false).absarc(0.0, l / 2.0, r, 0.0, PI * 0.5, false);
        Forme::lathe(&p.points(cap_segs), radial, 0.0, PI * 2.0)
    }
    /// TubeGeometry along a curve, open: rings of radial corners on three's Frenet frames
    pub fn tube(path: &impl Courbe3, tubular: usize, radius: f64, radial: usize) -> Forme {
        let (lens, mut f) = (path.lengths(), Forme::default());
        let ts: Vec<V3> = (0..=tubular).map(|i| path.tangent(path.u_to_t(&lens, i as f64 / tubular as f64))).collect();
        let (mut ns, mut bs) = (vec![[0.0; 3]; tubular + 1], vec![[0.0; 3]; tubular + 1]);
        let [tx, ty, tz] = ts[0].map(f64::abs);
        let mut min = f64::MAX;
        let mut normal = [0.0; 3];
        if tx <= min { min = tx; normal = [1.0, 0.0, 0.0]; }
        if ty <= min { min = ty; normal = [0.0, 1.0, 0.0]; }
        if tz <= min { normal = [0.0, 0.0, 1.0]; }
        let vec = normalize(cross(ts[0], normal));
        ns[0] = cross(ts[0], vec);
        bs[0] = cross(ts[0], ns[0]);
        for i in 1..=tubular {
            ns[i] = ns[i - 1];
            let v = cross(ts[i - 1], ts[i]);
            if len(v) > f64::EPSILON { ns[i] = apply_m4(&rotation_axis(normalize(v), dot(ts[i - 1], ts[i]).clamp(-1.0, 1.0).acos()), ns[i]); }
            bs[i] = cross(ts[i], ns[i]);
        }
        for i in 0..=tubular {
            let p = path.point(path.u_to_t(&lens, i as f64 / tubular as f64));
            let (n, b) = (ns[i], bs[i]);
            for j in 0..=radial {
                let v = j as f64 / radial as f64 * PI * 2.0;
                let (s, c) = (v.sin(), -v.cos());
                let nn = normalize([c * n[0] + s * b[0], c * n[1] + s * b[1], c * n[2] + s * b[2]]);
                f.nor.push(f3(nn)); f.pos.push(f3([p[0] + radius * nn[0], p[1] + radius * nn[1], p[2] + radius * nn[2]]));
                f.uv.push([(i as f64 / tubular as f64) as f32, (j as f64 / radial as f64) as f32]);
            }
        }
        let (r1, mut ix) = (radial as u32 + 1, vec![]);
        for j in 1..=tubular as u32 { for i in 1..=radial as u32 { let (a, b, c, d) = (r1 * (j - 1) + i - 1, r1 * j + i - 1, r1 * j + i, r1 * (j - 1) + i); ix.extend([a, b, d, b, c, d]); } }
        f.idx = Some(ix);
        f
    }
    /// ShapeGeometry of one shape: its outline and holes filled flat at z 0, world uvs
    pub fn shape(s: &Trace, curve_segs: usize) -> Forme {
        let mut pts = s.points(curve_segs);
        let mut holes: Vec<Vec<P2>> = s.holes.iter().map(|h| h.points(curve_segs)).collect();
        if !clockwise(&pts) { pts.reverse(); }
        for h in &mut holes { if clockwise(h) { h.reverse(); } }
        let faces = triangulate(&mut pts, &mut holes);
        let mut f = Forme::default();
        for p in pts.iter().chain(holes.iter().flatten()) { f.pos.push(f3([p[0], p[1], 0.0])); f.nor.push([0.0, 0.0, 1.0]); f.uv.push([p[0] as f32, p[1] as f32]); }
        f.idx = Some(faces.iter().flatten().map(|&i| i as u32).collect());
        f
    }
    /// ExtrudeGeometry of one shape along +z (depth, in steps), bevel (thickness, size, segments) when given; caps group 0, sides 1; not indexed, face normals
    pub fn extrude(s: &Trace, depth: f64, steps: usize, curve_segs: usize, bevel: Option<(f64, f64, usize)>) -> Forme {
        let (bt, bsz, bseg) = bevel.unwrap_or((0.0, 0.0, 0));
        let mut pts = s.points(curve_segs);
        let mut holes: Vec<Vec<P2>> = s.holes.iter().map(|h| h.points(curve_segs)).collect();
        if !clockwise(&pts) { pts.reverse(); for h in &mut holes { if clockwise(h) { h.reverse(); } } } // holes turned only with the outline, as three
        let faces = triangulate(&mut pts, &mut holes);
        let rings: Vec<&Vec<P2>> = std::iter::once(&pts).chain(holes.iter()).collect();
        let moves: Vec<Vec<P2>> = rings.iter().map(|c| (0..c.len()).map(|i| bevel_vec(c[i], c[(i + c.len() - 1) % c.len()], c[(i + 1) % c.len()])).collect()).collect();
        let vlen: usize = rings.iter().map(|c| c.len()).sum();
        let at = |p: P2, m: P2, d: f64| [p[0] + m[0] * d, p[1] + m[1] * d];
        let mut ph: Vec<V3> = vec![];
        let layer = |ph: &mut Vec<V3>, b: usize, back: bool| {
            let t = b as f64 / bseg as f64;
            let (z, d) = (bt * (t * PI / 2.0).cos(), bsz * (t * PI / 2.0).sin() + 0.0);
            for (c, m) in rings.iter().zip(&moves) { for (p, v) in c.iter().zip(m) { let q = at(*p, *v, d); ph.push([q[0], q[1], if back { depth + z } else { -z }]); } }
        };
        for b in 0..bseg { layer(&mut ph, b, false); }
        for s in 0..=steps {
            let z = if s == 0 { 0.0 } else { depth / steps as f64 * s as f64 };
            for (c, m) in rings.iter().zip(&moves) { for (p, v) in c.iter().zip(m) { let q = if bevel.is_some() { at(*p, *v, bsz + 0.0) } else { *p }; ph.push([q[0], q[1], z]); } }
        }
        for b in (0..bseg).rev() { layer(&mut ph, b, true); }
        let (mut vs, mut uvs): (Vec<V3>, Vec<P2>) = (vec![], vec![]);
        let top = if bevel.is_some() { vlen * (steps + bseg * 2) } else { vlen * steps };
        for t in &faces { for k in [2, 1, 0] { vs.push(ph[t[k]]); } }
        for t in &faces { for k in [0, 1, 2] { vs.push(ph[t[k] + top]); } }
        uvs.extend(vs.iter().map(|p| [p[0], p[1]]));
        let mut f = Forme { groups: vec![(0, vs.len(), 0)], ..Default::default() };
        let (mut lo, start) = (0, vs.len());
        for c in &rings {
            for i in (0..c.len()).rev() {
                let k = if i == 0 { c.len() - 1 } else { i - 1 };
                for s in 0..steps + bseg * 2 {
                    let (a, b, cc, d) = (ph[lo + i + vlen * s], ph[lo + k + vlen * s], ph[lo + k + vlen * (s + 1)], ph[lo + i + vlen * (s + 1)]);
                    vs.extend([a, b, d, b, cc, d]);
                    let j = if (a[1] - b[1]).abs() < (a[0] - b[0]).abs() { 0 } else { 1 }; // the side's uvs: along x or y, by its first edge
                    let uv = [a, b, cc, d].map(|p| [p[j], 1.0 - p[2]]);
                    uvs.extend([uv[0], uv[1], uv[3], uv[1], uv[2], uv[3]]);
                }
            }
            lo += c.len();
        }
        f.groups.push((start, vs.len() - start, 1));
        f.pos = vs.iter().map(|&p| f3(p)).collect();
        f.uv = uvs.iter().map(|p| [p[0] as f32, p[1] as f32]).collect();
        f.compute_vertex_normals();
        f
    }
    /// RoundedBoxGeometry (examples/jsm): a box of 2·segments + 1 a side, its corners pushed onto spheres of radius; not indexed, the box's groups kept
    pub fn rounded_box(w: f64, h: f64, d: f64, segments: usize, radius: f64) -> Forme {
        let segs = segments * 2 + 1;
        let radius = (w / 2.0).min(h / 2.0).min(d / 2.0).min(radius);
        let mut f = Forme::cuboid(1.0, 1.0, 1.0, segs, segs, segs);
        if segs == 1 { return f; }
        f = f.to_non_indexed();
        let bx = [w * 0.5 - radius, h * 0.5 - radius, d * 0.5 - radius];
        let (face_tris, half) = (f.pos.len() as f64 * 3.0 / 6.0, 0.5 / segs as f64);
        let uv = |dir: V3, n: V3, ua: usize, pa: usize, side: f64| {
            let tot = 2.0 * PI * radius / 4.0;
            let centre = (side - 2.0 * radius).max(0.0);
            let mut t = n;
            t[pa] = 0.0;
            let t = normalize(t);
            let ratio = 0.5 * tot / (tot + centre);
            let den = (dot(t, t) * dot(dir, dir)).sqrt();
            let angle = if den == 0.0 { PI / 2.0 } else { (dot(t, dir) / den).clamp(-1.0, 1.0).acos() };
            let a = 1.0 - angle / (PI / 4.0);
            if sign(t[ua]) == 1.0 { a * ratio } else { centre / (tot + centre) + ratio + ratio * (1.0 - a) }
        };
        for k in 0..f.pos.len() {
            let p = d3(f.pos[k]);
            let n = normalize([p[0] - sign(p[0]) * half, p[1] - sign(p[1]) * half, p[2] - sign(p[2]) * half]);
            f.pos[k] = f3([bx[0] * sign(p[0]) + n[0] * radius, bx[1] * sign(p[1]) + n[1] * radius, bx[2] * sign(p[2]) + n[2] * radius]);
            f.nor[k] = f3(n);
            let (u, v) = match ((k * 3) as f64 / face_tris).floor() as usize {
                0 => (uv([1.0, 0.0, 0.0], n, 2, 1, d), 1.0 - uv([1.0, 0.0, 0.0], n, 1, 2, h)),
                1 => (1.0 - uv([-1.0, 0.0, 0.0], n, 2, 1, d), 1.0 - uv([-1.0, 0.0, 0.0], n, 1, 2, h)),
                2 => (1.0 - uv([0.0, 1.0, 0.0], n, 0, 2, w), uv([0.0, 1.0, 0.0], n, 2, 0, d)),
                3 => (1.0 - uv([0.0, -1.0, 0.0], n, 0, 2, w), 1.0 - uv([0.0, -1.0, 0.0], n, 2, 0, d)),
                4 => (1.0 - uv([0.0, 0.0, 1.0], n, 0, 1, w), 1.0 - uv([0.0, 0.0, 1.0], n, 1, 0, h)),
                _ => (uv([0.0, 0.0, -1.0], n, 0, 1, w), 1.0 - uv([0.0, 0.0, -1.0], n, 1, 0, h)),
            };
            f.uv[k] = [u as f32, v as f32];
        }
        f
    }

    // ---- BufferGeometryUtils, and the game's weld
    /// mergeGeometries: one after the other, all with the same attributes and all indexed or none; with groups, one per piece
    pub fn merge_geometries(gs: &[Forme], groups: bool) -> Forme {
        let g0 = &gs[0];
        let has = |g: &Forme| [!g.pos.is_empty(), !g.nor.is_empty(), !g.uv.is_empty(), !g.col.is_empty(), g.idx.is_some()];
        assert!(gs.iter().all(|g| has(g) == has(g0)), "mergeGeometries: des formes aux attributs différents");
        let mut f = Forme { idx: g0.idx.as_ref().map(|_| vec![]), ..Default::default() };
        for (i, g) in gs.iter().enumerate() {
            let n = g.idx.as_ref().map_or(g.pos.len(), |ix| ix.len());
            if groups { f.groups.push((f.groups.last().map_or(0, |l: &(usize, usize, usize)| l.0 + l.1), n, i)); }
            if let (Some(a), Some(b)) = (f.idx.as_mut(), &g.idx) { let o = f.pos.len() as u32; a.extend(b.iter().map(|&k| k + o)); }
            f.pos.extend(&g.pos); f.nor.extend(&g.nor); f.uv.extend(&g.uv); f.col.extend(&g.col);
        }
        f
    }
    /// mergeVertices: the vertices alike within tolerance (every attribute) shared, the first kept; the result indexed, its groups kept
    pub fn merge_vertices(&self, tolerance: f64) -> Forme {
        let tol = tolerance.max(f64::EPSILON);
        let mult = 10f64.powf((1.0 / tol).log10());
        let add = tol * 0.5 * mult;
        let n = self.idx.as_ref().map_or(self.pos.len(), |ix| ix.len());
        let (mut seen, mut ix) = (HashMap::new(), Vec::with_capacity(n));
        let mut f = Forme { idx: None, groups: self.groups.clone(), ..Default::default() };
        for i in 0..n {
            let v = self.idx.as_ref().map_or(i, |ix| ix[i] as usize);
            let key: Vec<i32> = self.pos.get(v).into_iter().flatten().chain(self.nor.get(v).into_iter().flatten()).chain(self.uv.get(v).into_iter().flatten()).chain(self.col.get(v).into_iter().flatten())
                .map(|&c| int32(c as f64 * mult + add)).collect();
            let k = *seen.entry(key).or_insert_with(|| {
                if !self.pos.is_empty() { f.pos.push(self.pos[v]); }
                if !self.nor.is_empty() { f.nor.push(self.nor[v]); }
                if !self.uv.is_empty() { f.uv.push(self.uv[v]); }
                if !self.col.is_empty() { f.col.push(self.col[v]); }
                f.pos.len().max(f.nor.len()).max(f.uv.len()).max(f.col.len()) as u32 - 1
            });
            ix.push(k);
        }
        f.idx = Some(ix);
        f
    }
    /// toCreasedNormals: not indexed, each corner the mean of the faces round its point (to 1 cm) bent less than crease radians from its own
    pub fn creased(&self, crease: f64) -> Forme {
        let mut f = self.to_non_indexed();
        let (cd, m) = (crease.cos(), (1.0 + 1e-10) * 1e2);
        let key = |p: [f32; 3]| (int32(p[0] as f64 * m), int32(p[1] as f64 * m), int32(p[2] as f64 * m));
        let faces: Vec<V3> = f.pos.chunks_exact(3).map(|t| { let b = d3(t[1]); normalize(cross(sub(d3(t[2]), b), sub(d3(t[0]), b))) }).collect();
        let mut at: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
        for (k, p) in f.pos.iter().enumerate().take(faces.len() * 3) { at.entry(key(*p)).or_default().push(k / 3); }
        f.nor = vec![[0.0; 3]; f.pos.len()];
        for k in 0..faces.len() * 3 {
            let mut s = [0.0; 3];
            for &o in &at[&key(f.pos[k])] { if dot(faces[k / 3], faces[o]) > cd { s = add(s, faces[o]); } }
            f.nor[k] = f3(normalize(s));
        }
        f
    }
    /// kit.js weld (soudure.js souder): a non-indexed shape's exact copies (every attribute alike to 1e-4) shared through an index, the groups kept
    pub fn weld(&self) -> Forme {
        if self.idx.is_some() { return self.clone(); }
        let mut f = Forme { groups: self.groups.clone(), ..Default::default() };
        let (mut seen, mut ix) = (HashMap::new(), vec![]);
        for v in 0..self.pos.len() {
            let key: Vec<i64> = self.pos[v].iter().chain(self.nor.get(v).into_iter().flatten()).chain(self.uv.get(v).into_iter().flatten()).chain(self.col.get(v).into_iter().flatten())
                .map(|&c| js_round(c as f64 * 1e4) as i64).collect();
            ix.push(*seen.entry(key).or_insert_with(|| {
                f.pos.push(self.pos[v]);
                if !self.nor.is_empty() { f.nor.push(self.nor[v]); }
                if !self.uv.is_empty() { f.uv.push(self.uv[v]); }
                if !self.col.is_empty() { f.col.push(self.col[v]); }
                f.pos.len() as u32 - 1
            }));
        }
        f.idx = Some(ix);
        f
    }
}

// ---- curves: three's Path / Shape (moveTo, lineTo, quadraticCurveTo, absarc; holes), and the tube's QuadraticBezierCurve3
#[derive(Clone, Debug)]
pub enum Courbe { Line(P2, P2), Quad(P2, P2, P2), Cubic(P2, P2, P2, P2), Ellipse { c: P2, r: P2, a0: f64, a1: f64, cw: bool } }

impl Courbe {
    fn at(&self, t: f64) -> P2 {
        match *self {
            Courbe::Line(a, b) => if t == 1.0 { b } else { [(b[0] - a[0]) * t + a[0], (b[1] - a[1]) * t + a[1]] },
            Courbe::Quad(a, b, c) => { let k = 1.0 - t; let q = |i: usize| k * k * a[i] + 2.0 * (1.0 - t) * t * b[i] + t * t * c[i]; [q(0), q(1)] }
            Courbe::Cubic(a, b, c, d) => { let k = 1.0 - t; let q = |i: usize| k * k * k * a[i] + 3.0 * k * k * t * b[i] + 3.0 * (1.0 - t) * t * t * c[i] + t * t * t * d[i]; [q(0), q(1)] }
            Courbe::Ellipse { c, r, a0, a1, cw } => {
                let (two, mut d) = (PI * 2.0, a1 - a0);
                let same = d.abs() < f64::EPSILON;
                while d < 0.0 { d += two; }
                while d > two { d -= two; }
                if d < f64::EPSILON { d = if same { 0.0 } else { two }; }
                if cw && !same { d = if d == two { -two } else { d - two }; }
                let a = a0 + t * d;
                [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
            }
        }
    }
}

/// three's Path, a Shape when it has holes
#[derive(Clone, Debug, Default)]
pub struct Trace { pub curves: Vec<Courbe>, pub at: P2, pub holes: Vec<Trace> }

impl Trace {
    /// new Shape(points) / new Path(points): a line through them
    pub fn from_points(p: &[P2]) -> Trace { let mut t = Trace::default(); t.move_to(p[0][0], p[0][1]); for q in &p[1..] { t.line_to(q[0], q[1]); } t }
    pub fn move_to(&mut self, x: f64, y: f64) -> &mut Self { self.at = [x, y]; self }
    pub fn line_to(&mut self, x: f64, y: f64) -> &mut Self { self.curves.push(Courbe::Line(self.at, [x, y])); self.at = [x, y]; self }
    pub fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) -> &mut Self { self.curves.push(Courbe::Quad(self.at, [cx, cy], [x, y])); self.at = [x, y]; self }
    pub fn bezier_curve_to(&mut self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) -> &mut Self { self.curves.push(Courbe::Cubic(self.at, [c1x, c1y], [c2x, c2y], [x, y])); self.at = [x, y]; self }
    /// absarc: a line to its start first unless the path starts there or is there already
    pub fn absarc(&mut self, x: f64, y: f64, r: f64, a0: f64, a1: f64, cw: bool) -> &mut Self { self.absellipse(x, y, r, r, a0, a1, cw) }
    /// absellipse (unturned): as absarc, two radii
    pub fn absellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, a0: f64, a1: f64, cw: bool) -> &mut Self {
        let c = Courbe::Ellipse { c: [x, y], r: [rx, ry], a0, a1, cw };
        let first = c.at(0.0);
        if !self.curves.is_empty() && first != self.at { self.line_to(first[0], first[1]); }
        self.at = c.at(1.0);
        self.curves.push(c);
        self
    }
    /// getPoints: divisions per curve (twice on an arc, one on a line), no point twice in a row
    pub fn points(&self, divisions: usize) -> Vec<P2> {
        let mut out: Vec<P2> = vec![];
        for c in &self.curves {
            let n = match c { Courbe::Ellipse { .. } => divisions * 2, Courbe::Line(..) => 1, Courbe::Quad(..) | Courbe::Cubic(..) => divisions };
            for d in 0..=n { let p = c.at(d as f64 / n as f64); if out.last() != Some(&p) { out.push(p); } }
        }
        out
    }
}

/// QuadraticBezierCurve3
pub struct Bezier3 { pub v0: V3, pub v1: V3, pub v2: V3 }

impl Bezier3 {
    pub fn point(&self, t: f64) -> V3 { let k = 1.0 - t; std::array::from_fn(|i| k * k * self.v0[i] + 2.0 * (1.0 - t) * t * self.v1[i] + t * t * self.v2[i]) }
}
impl Courbe3 for Bezier3 { fn point(&self, t: f64) -> V3 { Bezier3::point(self, t) } }

/// CatmullRomCurve3, open, centripetal (three's defaults)
pub struct CatmullRom3(pub Vec<V3>);

impl Courbe3 for CatmullRom3 {
    fn point(&self, t: f64) -> V3 {
        let (pts, l) = (&self.0, self.0.len());
        let p = (l - 1) as f64 * t;
        let (mut i, mut w) = (p.floor() as usize, p - p.floor());
        if w == 0.0 && i == l - 1 { (i, w) = (l - 2, 1.0); }
        let p0 = if i > 0 { pts[i - 1] } else { add(sub(pts[0], pts[1]), pts[0]) };
        let (p1, p2) = (pts[i], pts[i + 1]);
        let p3 = if i + 2 < l { pts[i + 2] } else { add(sub(pts[l - 1], pts[l - 2]), pts[l - 1]) };
        let d2 = |a: V3, b: V3| { let d = sub(a, b); d[0] * d[0] + d[1] * d[1] + d[2] * d[2] };
        let (mut dt0, mut dt1, mut dt2) = (d2(p0, p1).powf(0.25), d2(p1, p2).powf(0.25), d2(p2, p3).powf(0.25));
        if dt1 < 1e-4 { dt1 = 1.0; }
        if dt0 < 1e-4 { dt0 = dt1; }
        if dt2 < 1e-4 { dt2 = dt1; }
        std::array::from_fn(|k| { // CubicPoly's initNonuniformCatmullRom, then calc
            let (x0, x1, x2, x3) = (p0[k], p1[k], p2[k], p3[k]);
            let t1 = ((x1 - x0) / dt0 - (x2 - x0) / (dt0 + dt1) + (x2 - x1) / dt1) * dt1;
            let t2 = ((x2 - x1) / dt1 - (x3 - x1) / (dt1 + dt2) + (x3 - x2) / dt2) * dt1;
            let (c0, c1, c2, c3) = (x1, t1, -3.0 * x1 + 3.0 * x2 - 2.0 * t1 - t2, 2.0 * x1 - 2.0 * x2 + t1 + t2);
            let (w2, w3) = (w * w, w * w * w);
            c0 + c1 * w + c2 * w2 + c3 * w3
        })
    }
}

/// three's Curve in 3D: getPoint, with its arc-length mapping (200 divisions) and finite-difference tangent
pub trait Courbe3 {
    fn point(&self, t: f64) -> V3;
    fn lengths(&self) -> Vec<f64> {
        let (mut out, mut last, mut sum) = (vec![0.0], self.point(0.0), 0.0);
        for p in 1..=200 { let c = self.point(p as f64 / 200.0); sum += len(sub(c, last)); out.push(sum); last = c; }
        out
    }
    fn u_to_t(&self, lens: &[f64], u: f64) -> f64 {
        let il = lens.len() as i64;
        let target = u * lens[il as usize - 1];
        let (mut low, mut high) = (0i64, il - 1);
        while low <= high {
            let i = low + (high - low) / 2;
            let c = lens[i as usize] - target;
            if c < 0.0 { low = i + 1; } else if c > 0.0 { high = i - 1; } else { high = i; break; }
        }
        let i = high as usize;
        if lens[i] == target { return i as f64 / (il - 1) as f64; }
        (i as f64 + (target - lens[i]) / (lens[i + 1] - lens[i])) / (il - 1) as f64
    }
    fn tangent(&self, t: f64) -> V3 { let (a, b) = (self.point((t - 0.0001).max(0.0)), self.point((t + 0.0001).min(1.0))); normalize(sub(b, a)) }
}

// ---- ShapeUtils and the extrusion's bevel
fn clockwise(c: &[P2]) -> bool {
    let n = c.len();
    let (mut a, mut p) = (0.0, n.wrapping_sub(1));
    for q in 0..n { a += c[p][0] * c[q][1] - c[q][0] * c[p][1]; p = q; }
    a * 0.5 < 0.0
}
// triangulateShape: the outline and its holes (their last point dropped when it repeats the first) into triangles over their points in that order
fn triangulate(contour: &mut Vec<P2>, holes: &mut [Vec<P2>]) -> Vec<[usize; 3]> {
    let dedup = |c: &mut Vec<P2>| if c.len() > 2 && c[c.len() - 1] == c[0] { c.pop(); };
    dedup(contour);
    let (mut data, mut his): (Vec<f64>, Vec<usize>) = (contour.iter().flatten().copied().collect(), vec![]);
    for h in holes.iter_mut() { dedup(h); his.push(data.len() / 2); data.extend(h.iter().flatten()); }
    earcut(&data, &his).chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect()
}
// ExtrudeGeometry's getBevelVec: where a corner moves as the bevel grows, from its two edges
fn bevel_vec(p: P2, prev: P2, next: P2) -> P2 {
    let (vpx, vpy, vnx, vny) = (p[0] - prev[0], p[1] - prev[1], next[0] - p[0], next[1] - p[1]);
    let vp2 = vpx * vpx + vpy * vpy;
    let (tx, ty, shrink);
    if (vpx * vny - vpy * vnx).abs() > f64::EPSILON {
        let (vpl, vnl) = (vp2.sqrt(), (vnx * vnx + vny * vny).sqrt());
        let (psx, psy, nsx, nsy) = (prev[0] - vpy / vpl, prev[1] + vpx / vpl, next[0] - vny / vnl, next[1] + vnx / vnl);
        let sf = ((nsx - psx) * vny - (nsy - psy) * vnx) / (vpx * vny - vpy * vnx);
        (tx, ty) = (psx + vpx * sf - p[0], psy + vpy * sf - p[1]);
        let t2 = tx * tx + ty * ty;
        if t2 <= 2.0 { return [tx, ty]; }
        shrink = (t2 / 2.0).sqrt();
    } else {
        let same = if vpx > f64::EPSILON { vnx > f64::EPSILON } else if vpx < -f64::EPSILON { vnx < -f64::EPSILON } else { sign(vpy) == sign(vny) };
        if same { (tx, ty, shrink) = (-vpy, vpx, vp2.sqrt()); } else { (tx, ty, shrink) = (vpx, vpy, (vp2 / 2.0).sqrt()); }
    }
    [tx / shrink, ty / shrink]
}

// ---- three's Earcut (mapbox earcut 2.2.4, 2D): the nodes in one Vec, linked by their numbers; i is the point's x in data
struct Node { i: usize, x: f64, y: f64, prev: usize, next: usize, z: i32, pz: Option<usize>, nz: Option<usize>, steiner: bool }
struct Ear { n: Vec<Node>, tri: Vec<usize> }

fn earcut(data: &[f64], holes: &[usize]) -> Vec<usize> {
    let mut e = Ear { n: vec![], tri: vec![] };
    let outer_len = holes.first().map_or(data.len(), |h| h * 2);
    let Some(mut outer) = e.linked(data, 0, outer_len, true) else { return vec![] };
    if e.n[outer].next == e.n[outer].prev { return vec![]; }
    if !holes.is_empty() { outer = e.eliminate_holes(data, holes, outer); }
    let (mut minx, mut miny, mut inv) = (0.0, 0.0, 0.0);
    if data.len() > 80 * 2 { // many points: the ears looked for along a z-order curve
        let (mut maxx, mut maxy) = (data[0], data[1]);
        (minx, miny) = (data[0], data[1]);
        for i in (2..outer_len).step_by(2) { let (x, y) = (data[i], data[i + 1]); if x < minx { minx = x; } if y < miny { miny = y; } if x > maxx { maxx = x; } if y > maxy { maxy = y; } }
        inv = (maxx - minx).max(maxy - miny);
        inv = if inv != 0.0 { 32767.0 / inv } else { 0.0 };
    }
    e.earcut_linked(Some(outer), minx, miny, inv, 0);
    e.tri
}
fn signed_area(d: &[f64], start: usize, end: usize) -> f64 {
    let (mut sum, mut j) = (0.0, end - 2);
    for i in (start..end).step_by(2) { sum += (d[j] - d[i]) * (d[i + 1] + d[j + 1]); j = i; }
    sum
}
fn z_order(x: f64, y: f64, minx: f64, miny: f64, inv: f64) -> i32 {
    let spread = |v: i32| { let v = (v | (v << 8)) & 0x00FF00FF; let v = (v | (v << 4)) & 0x0F0F0F0F; let v = (v | (v << 2)) & 0x33333333; (v | (v << 1)) & 0x55555555 };
    spread(((x - minx) * inv) as i32) | (spread(((y - miny) * inv) as i32) << 1)
}
fn in_triangle(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64, px: f64, py: f64) -> bool {
    (cx - px) * (ay - py) >= (ax - px) * (cy - py) && (ax - px) * (by - py) >= (bx - px) * (ay - py) && (bx - px) * (cy - py) >= (cx - px) * (by - py)
}
fn sgn(v: f64) -> i32 { if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 } }

impl Ear {
    fn area(&self, p: usize, q: usize, r: usize) -> f64 { let (p, q, r) = (&self.n[p], &self.n[q], &self.n[r]); (q.y - p.y) * (r.x - q.x) - (q.x - p.x) * (r.y - q.y) }
    fn equals(&self, a: usize, b: usize) -> bool { self.n[a].x == self.n[b].x && self.n[a].y == self.n[b].y }
    fn prev(&self, p: usize) -> usize { self.n[p].prev }
    fn next(&self, p: usize) -> usize { self.n[p].next }
    fn node(&mut self, i: usize, x: f64, y: f64) -> usize { let p = self.n.len(); self.n.push(Node { i, x, y, prev: p, next: p, z: 0, pz: None, nz: None, steiner: false }); p }
    fn insert(&mut self, i: usize, x: f64, y: f64, last: Option<usize>) -> usize {
        let p = self.node(i, x, y);
        if let Some(l) = last { let ln = self.n[l].next; self.n[p].next = ln; self.n[p].prev = l; self.n[ln].prev = p; self.n[l].next = p; }
        p
    }
    fn remove(&mut self, p: usize) {
        let Node { prev, next, pz, nz, .. } = self.n[p];
        self.n[next].prev = prev;
        self.n[prev].next = next;
        if let Some(a) = pz { self.n[a].nz = nz; }
        if let Some(b) = nz { self.n[b].pz = pz; }
    }
    fn linked(&mut self, d: &[f64], start: usize, end: usize, cw: bool) -> Option<usize> {
        let mut last = None;
        if cw == (signed_area(d, start, end) > 0.0) { for i in (start..end).step_by(2) { last = Some(self.insert(i, d[i], d[i + 1], last)); } }
        else { for i in (start..end).step_by(2).rev() { last = Some(self.insert(i, d[i], d[i + 1], last)); } }
        if let Some(l) = last && self.equals(l, self.next(l)) { self.remove(l); last = Some(self.next(l)); }
        last
    }
    // filterPoints: drops the repeated and the collinear points
    fn filter(&mut self, start: Option<usize>, end: Option<usize>) -> Option<usize> {
        let start = start?;
        let (mut end, mut p) = (end.unwrap_or(start), start);
        loop {
            let mut again = false;
            if !self.n[p].steiner && (self.equals(p, self.next(p)) || self.area(self.prev(p), p, self.next(p)) == 0.0) {
                self.remove(p);
                p = self.prev(p);
                end = p;
                if p == self.next(p) { break; }
                again = true;
            } else { p = self.next(p); }
            if !again && p == end { break; }
        }
        Some(end)
    }
    fn earcut_linked(&mut self, ear: Option<usize>, minx: f64, miny: f64, inv: f64, pass: u8) {
        let Some(mut ear) = ear else { return };
        if pass == 0 && inv != 0.0 { self.index_curve(ear, minx, miny, inv); }
        let mut stop = ear;
        while self.prev(ear) != self.next(ear) {
            let (prev, next) = (self.prev(ear), self.next(ear));
            if if inv != 0.0 { self.is_ear_hashed(ear, minx, miny, inv) } else { self.is_ear(ear) } {
                self.tri.extend([self.n[prev].i / 2, self.n[ear].i / 2, self.n[next].i / 2]);
                self.remove(ear);
                ear = self.next(next);
                stop = ear;
                continue;
            }
            ear = next;
            if ear == stop {
                match pass {
                    0 => { let f = self.filter(Some(ear), None); self.earcut_linked(f, minx, miny, inv, 1); }
                    1 => { let f = self.filter(Some(ear), None).unwrap(); let c = self.cure(f); self.earcut_linked(c, minx, miny, inv, 2); }
                    _ => self.split_earcut(ear, minx, miny, inv),
                }
                break;
            }
        }
    }
    fn bounds(&self, a: usize, b: usize, c: usize) -> [f64; 4] {
        let (ax, bx, cx, ay, by, cy) = (self.n[a].x, self.n[b].x, self.n[c].x, self.n[a].y, self.n[b].y, self.n[c].y);
        [if ax < bx { if ax < cx { ax } else { cx } } else if bx < cx { bx } else { cx }, if ay < by { if ay < cy { ay } else { cy } } else if by < cy { by } else { cy },
         if ax > bx { if ax > cx { ax } else { cx } } else if bx > cx { bx } else { cx }, if ay > by { if ay > cy { ay } else { cy } } else if by > cy { by } else { cy }]
    }
    // a point p of the ring inside the triangle a b c (prev, ear, next), p itself not reflex
    fn blocks(&self, p: usize, a: usize, c: usize, ear: usize, [x0, y0, x1, y1]: [f64; 4]) -> bool {
        let (q, na, nb, nc) = (&self.n[p], &self.n[a], &self.n[ear], &self.n[c]);
        q.x >= x0 && q.x <= x1 && q.y >= y0 && q.y <= y1 && in_triangle(na.x, na.y, nb.x, nb.y, nc.x, nc.y, q.x, q.y) && self.area(self.prev(p), p, self.next(p)) >= 0.0
    }
    fn is_ear(&self, ear: usize) -> bool {
        let (a, c) = (self.prev(ear), self.next(ear));
        if self.area(a, ear, c) >= 0.0 { return false; }
        let b = self.bounds(a, ear, c);
        let mut p = self.next(c);
        while p != a { if self.blocks(p, a, c, ear, b) { return false; } p = self.next(p); }
        true
    }
    fn is_ear_hashed(&self, ear: usize, minx: f64, miny: f64, inv: f64) -> bool {
        let (a, c) = (self.prev(ear), self.next(ear));
        if self.area(a, ear, c) >= 0.0 { return false; }
        let b = self.bounds(a, ear, c);
        let (min_z, max_z) = (z_order(b[0], b[1], minx, miny, inv), z_order(b[2], b[3], minx, miny, inv));
        let hit = |p: usize| p != a && p != c && self.blocks(p, a, c, ear, b);
        let (mut p, mut n) = (self.n[ear].pz, self.n[ear].nz);
        while let (Some(pp), Some(nn)) = (p, n) {
            if !(self.n[pp].z >= min_z && self.n[nn].z <= max_z) { break; }
            if hit(pp) { return false; }
            p = self.n[pp].pz;
            if hit(nn) { return false; }
            n = self.n[nn].nz;
        }
        while let Some(pp) = p.filter(|&pp| self.n[pp].z >= min_z) { if hit(pp) { return false; } p = self.n[pp].pz; }
        while let Some(nn) = n.filter(|&nn| self.n[nn].z <= max_z) { if hit(nn) { return false; } n = self.n[nn].nz; }
        true
    }
    fn cure(&mut self, start: usize) -> Option<usize> {
        let (mut p, mut start) = (start, start);
        loop {
            let (a, pn) = (self.prev(p), self.next(p));
            let b = self.next(pn);
            if !self.equals(a, b) && self.intersects(a, p, pn, b) && self.locally_inside(a, b) && self.locally_inside(b, a) {
                self.tri.extend([self.n[a].i / 2, self.n[p].i / 2, self.n[b].i / 2]);
                self.remove(p);
                self.remove(pn);
                (p, start) = (b, b);
            }
            p = self.next(p);
            if p == start { break; }
        }
        self.filter(Some(p), None)
    }
    fn split_earcut(&mut self, start: usize, minx: f64, miny: f64, inv: f64) {
        let mut a = start;
        loop {
            let mut b = self.next(self.next(a));
            while b != self.prev(a) {
                if self.n[a].i != self.n[b].i && self.is_valid_diagonal(a, b) {
                    let c = self.split_polygon(a, b);
                    let a2 = self.filter(Some(a), Some(self.next(a)));
                    let c2 = self.filter(Some(c), Some(self.next(c)));
                    self.earcut_linked(a2, minx, miny, inv, 0);
                    self.earcut_linked(c2, minx, miny, inv, 0);
                    return;
                }
                b = self.next(b);
            }
            a = self.next(a);
            if a == start { break; }
        }
    }
    fn eliminate_holes(&mut self, d: &[f64], holes: &[usize], outer: usize) -> usize {
        let mut queue = vec![];
        for (k, &h) in holes.iter().enumerate() {
            let end = holes.get(k + 1).map_or(d.len(), |n| n * 2);
            let l = self.linked(d, h * 2, end, false).expect("un trou sans point");
            if l == self.next(l) { self.n[l].steiner = true; }
            queue.push(self.leftmost(l));
        }
        queue.sort_by(|&a, &b| self.n[a].x.partial_cmp(&self.n[b].x).unwrap());
        queue.into_iter().fold(outer, |o, h| self.eliminate_hole(h, o))
    }
    fn eliminate_hole(&mut self, hole: usize, outer: usize) -> usize {
        let Some(bridge) = self.find_bridge(hole, outer) else { return outer };
        let br = self.split_polygon(bridge, hole);
        self.filter(Some(br), Some(self.next(br)));
        self.filter(Some(bridge), Some(self.next(bridge))).unwrap()
    }
    // David Eberly's: the outer point the hole's leftmost one sees, to cut a bridge to it
    fn find_bridge(&self, hole: usize, outer: usize) -> Option<usize> {
        let (mut p, mut qx, mut m) = (outer, f64::NEG_INFINITY, None);
        let (hx, hy) = (self.n[hole].x, self.n[hole].y);
        loop {
            let (a, b) = (&self.n[p], &self.n[self.next(p)]);
            if hy <= a.y && hy >= b.y && b.y != a.y {
                let x = a.x + (hy - a.y) * (b.x - a.x) / (b.y - a.y);
                if x <= hx && x > qx {
                    qx = x;
                    m = Some(if a.x < b.x { p } else { self.next(p) });
                    if x == hx { return m; }
                }
            }
            p = self.next(p);
            if p == outer { break; }
        }
        let mut m = m?;
        let (stop, mx, my) = (m, self.n[m].x, self.n[m].y);
        let mut tan_min = f64::INFINITY;
        p = m;
        loop {
            let (px, py) = (self.n[p].x, self.n[p].y);
            if hx >= px && px >= mx && hx != px && in_triangle(if hy < my { hx } else { qx }, hy, mx, my, if hy < my { qx } else { hx }, hy, px, py) {
                let tan = (hy - py).abs() / (hx - px);
                if self.locally_inside(p, hole) && (tan < tan_min || (tan == tan_min && (px > self.n[m].x || (px == self.n[m].x && self.sector_contains_sector(m, p))))) { m = p; tan_min = tan; }
            }
            p = self.next(p);
            if p == stop { break; }
        }
        Some(m)
    }
    fn sector_contains_sector(&self, m: usize, p: usize) -> bool { self.area(self.prev(m), m, self.prev(p)) < 0.0 && self.area(self.next(p), m, self.next(m)) < 0.0 }
    fn index_curve(&mut self, start: usize, minx: f64, miny: f64, inv: f64) {
        let mut p = start;
        loop {
            if self.n[p].z == 0 { self.n[p].z = z_order(self.n[p].x, self.n[p].y, minx, miny, inv); }
            (self.n[p].pz, self.n[p].nz) = (Some(self.prev(p)), Some(self.next(p)));
            p = self.next(p);
            if p == start { break; }
        }
        let pz = self.n[p].pz.unwrap();
        self.n[pz].nz = None;
        self.n[p].pz = None;
        self.sort_linked(p);
    }
    // Simon Tatham's linked-list merge sort, on z
    fn sort_linked(&mut self, list: usize) {
        let (mut list, mut in_size) = (Some(list), 1);
        loop {
            let (mut p, mut tail, mut merges): (Option<usize>, Option<usize>, u32) = (list, None, 0);
            list = None;
            while let Some(pp) = p {
                merges += 1;
                let (mut q, mut psize) = (Some(pp), 0);
                for _ in 0..in_size { psize += 1; q = self.n[q.unwrap()].nz; if q.is_none() { break; } }
                let mut qsize = in_size;
                while psize > 0 || (qsize > 0 && q.is_some()) {
                    let e;
                    if psize != 0 && (qsize == 0 || q.is_none() || self.n[p.unwrap()].z <= self.n[q.unwrap()].z) { e = p.unwrap(); p = self.n[e].nz; psize -= 1; }
                    else { e = q.unwrap(); q = self.n[e].nz; qsize -= 1; }
                    if let Some(t) = tail { self.n[t].nz = Some(e); } else { list = Some(e); }
                    self.n[e].pz = tail;
                    tail = Some(e);
                }
                p = q;
            }
            self.n[tail.unwrap()].nz = None;
            in_size *= 2;
            if merges <= 1 { break; }
        }
    }
    fn leftmost(&self, start: usize) -> usize {
        let (mut p, mut l) = (start, start);
        loop {
            if self.n[p].x < self.n[l].x || (self.n[p].x == self.n[l].x && self.n[p].y < self.n[l].y) { l = p; }
            p = self.next(p);
            if p == start { break; }
        }
        l
    }
    fn is_valid_diagonal(&self, a: usize, b: usize) -> bool {
        self.n[self.next(a)].i != self.n[b].i && self.n[self.prev(a)].i != self.n[b].i && !self.intersects_polygon(a, b)
            && ((self.locally_inside(a, b) && self.locally_inside(b, a) && self.middle_inside(a, b) && (self.area(self.prev(a), a, self.prev(b)) != 0.0 || self.area(a, self.prev(b), b) != 0.0))
                || (self.equals(a, b) && self.area(self.prev(a), a, self.next(a)) > 0.0 && self.area(self.prev(b), b, self.next(b)) > 0.0))
    }
    fn intersects(&self, p1: usize, q1: usize, p2: usize, q2: usize) -> bool {
        let (o1, o2, o3, o4) = (sgn(self.area(p1, q1, p2)), sgn(self.area(p1, q1, q2)), sgn(self.area(p2, q2, p1)), sgn(self.area(p2, q2, q1)));
        (o1 != o2 && o3 != o4) || (o1 == 0 && self.on_segment(p1, p2, q1)) || (o2 == 0 && self.on_segment(p1, q2, q1)) || (o3 == 0 && self.on_segment(p2, p1, q2)) || (o4 == 0 && self.on_segment(p2, q1, q2))
    }
    fn on_segment(&self, p: usize, q: usize, r: usize) -> bool {
        let (p, q, r) = (&self.n[p], &self.n[q], &self.n[r]);
        q.x <= p.x.max(r.x) && q.x >= p.x.min(r.x) && q.y <= p.y.max(r.y) && q.y >= p.y.min(r.y)
    }
    fn intersects_polygon(&self, a: usize, b: usize) -> bool {
        let (ai, bi, mut p) = (self.n[a].i, self.n[b].i, a);
        loop {
            let pn = self.next(p);
            if self.n[p].i != ai && self.n[pn].i != ai && self.n[p].i != bi && self.n[pn].i != bi && self.intersects(p, pn, a, b) { return true; }
            p = pn;
            if p == a { return false; }
        }
    }
    fn locally_inside(&self, a: usize, b: usize) -> bool {
        if self.area(self.prev(a), a, self.next(a)) < 0.0 { self.area(a, b, self.next(a)) >= 0.0 && self.area(a, self.prev(a), b) >= 0.0 }
        else { self.area(a, b, self.prev(a)) < 0.0 || self.area(a, self.next(a), b) < 0.0 }
    }
    fn middle_inside(&self, a: usize, b: usize) -> bool {
        let (px, py) = ((self.n[a].x + self.n[b].x) / 2.0, (self.n[a].y + self.n[b].y) / 2.0);
        let (mut p, mut inside) = (a, false);
        loop {
            let (q, n) = (&self.n[p], &self.n[self.next(p)]);
            if (q.y > py) != (n.y > py) && n.y != q.y && px < (n.x - q.x) * (py - q.y) / (n.y - q.y) + q.x { inside = !inside; }
            p = self.next(p);
            if p == a { return inside; }
        }
    }
    // links a to b by a cut, the polygon split in two; returns b's copy
    fn split_polygon(&mut self, a: usize, b: usize) -> usize {
        let (a2, b2) = (self.node(self.n[a].i, self.n[a].x, self.n[a].y), self.node(self.n[b].i, self.n[b].x, self.n[b].y));
        let (an, bp) = (self.next(a), self.prev(b));
        self.n[a].next = b; self.n[b].prev = a;
        self.n[a2].next = an; self.n[an].prev = a2;
        self.n[b2].next = a2; self.n[a2].prev = b2;
        self.n[bp].next = b2; self.n[b2].prev = bp;
        b2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;
    const TAU: f64 = PI * 2.0;
    fn solid(g: Forme) -> Forme { let mut g = g.to_non_indexed(); (g.nor, g.uv, g.col) = (vec![], vec![], vec![]); g.compute_vertex_normals(); g } // kit.js's
    fn smooth(g: Forme, tol: f64) -> Forme { let mut m = g.merge_vertices(tol); m.compute_vertex_normals(); m }
    fn painted(keep: bool) -> Forme {
        let mut g = Forme::cuboid(1.0, 0.6, 0.8, 2, 1, 1).to_non_indexed();
        if !keep { (g.nor, g.uv) = (vec![], vec![]); }
        g.col = (0..g.pos.len()).map(|k| [((k % 5) as f64 * 0.2) as f32, ((k / 3 % 4) as f64 * 0.25) as f32, 0.5]).collect();
        g
    }
    fn thatch_y(u: f64) -> f64 { 3.5 + 3.4 * (1.0 - (u.abs() / 3.4).powf(1.3)) }
    fn thatch() -> Forme {
        let us: Vec<f64> = (0..17).map(|k| -3.4 + k as f64 * 0.425).collect();
        let mut s = Trace::default();
        s.move_to(-3.4, thatch_y(-3.4));
        for &u in &us[1..] { s.line_to(u, thatch_y(u)); }
        s.quadratic_curve_to(3.7, 3.1, 3.3, thatch_y(3.3) - 0.6);
        for &u in us[1..16].iter().rev().chain([-3.3].iter()) { s.line_to(u, thatch_y(u) - 0.6); }
        s.quadratic_curve_to(-3.7, 3.1, -3.4, thatch_y(-3.4));
        Forme::extrude(&s, 6.4, 1, 4, Some((0.35, 0.12, 2))).translate(0.0, 0.0, -3.2)
    }
    fn round_rect(w: f64, d: f64, r: f64) -> Trace {
        let (x, y, mut s) = (w / 2.0, d / 2.0, Trace::default());
        s.move_to(-x + r, -y).line_to(x - r, -y).quadratic_curve_to(x, -y, x, -y + r).line_to(x, y - r).quadratic_curve_to(x, y, x - r, y)
            .line_to(-x + r, y).quadratic_curve_to(-x, y, -x, y - r).line_to(-x, -y + r).quadratic_curve_to(-x, -y, -x + r, -y);
        s
    }
    fn gable(w: f64, len: f64) -> Forme {
        let mut p = vec![[-w / 2.0, 4.2], [w / 2.0, 4.2]];
        p.extend((0..9).map(|k| w / 2.0 - (k as f64 * w) / 8.0).map(|u| [u, thatch_y(u) - 0.65]));
        Forme::extrude(&Trace::from_points(&p), len, 1, 12, None).translate(0.0, 0.0, -len / 2.0).rotate_y(PI / 2.0)
    }
    fn holed(outer: &[P2], hole: &[P2]) -> Trace { let mut s = Trace::from_points(outer); s.holes.push(Trace::from_points(hole)); s }
    fn framed(hole: &[P2]) -> Trace { holed(&[[-400.0, -400.0], [400.0, -400.0], [400.0, 400.0], [-400.0, 400.0]], hole) }
    fn limb(a: V3, d: V3, l: f64, r0: f64, r1: f64) -> Forme {
        Forme::cylinder(r1, r0, l, 7, 1, false, 0.0, TAU).translate(0.0, l / 2.0, 0.0).apply_quaternion(quat_from_unit_vectors([0.0, 1.0, 0.0], normalize(d))).translate(a[0], a[1], a[2])
    }
    fn rope(v0: V3, v1: V3, v2: V3, tub: usize, r: f64, rad: usize) -> Forme { Forme::tube(&Bezier3 { v0, v1, v2 }, tub, r, rad) }
    fn c(rt: f64, rb: f64, h: f64, s: usize) -> Forme { Forme::cylinder(rt, rb, h, s, 1, false, 0.0, TAU) }
    fn cyl(rt: f64, rb: f64, h: f64, s: usize, hs: usize, open: bool) -> Forme { Forme::cylinder(rt, rb, h, s, hs, open, 0.0, TAU) }
    fn basis() -> Mat4 { mat4([0.8, 0.0, -0.6, 3.0, 0.0, 1.0, 0.0, 0.0, 0.6, 0.0, 0.8, -2.0, 0.0, 0.0, 0.0, 1.0]) } // makeBasis((0.8,0,0.6), UP, (-0.6,0,0.8)).setPosition(3,0,-2)
    fn rbox(w: f64, h: f64, d: f64, s: usize, r: f64) -> Forme { Forme::rounded_box(w, h, d, s, r) }
    fn creased(g: Forme, a: f64) -> Forme { g.creased(a) }

    // the exporter's cases, by name
    fn case(name: &str) -> Forme {
        let sea = [[165.0, 165.0], [395.0, 165.0], [395.0, 395.0], [-395.0, 395.0], [-395.0, 165.0], [-165.0, 165.0]];
        let sq = |h: f64| [[-h, -h], [h, -h], [h, h], [-h, h]];
        match name {
            "box" => Forme::cuboid(1.0, 1.0, 1.0, 1, 1, 1), "box_post" => Forme::cuboid(0.8, 2.35, 0.8, 1, 1, 1), "box_strap" => Forme::cuboid(0.15, 0.15, 6.4, 1, 1, 16),
            "box_roof" => Forme::cuboid(2.3, 2.6, 2.6, 2, 1, 2), "box_flag" => Forme::cuboid(0.11, 0.014, 0.014, 1, 1, 1),
            "box_xform" => Forme::cuboid(1.0, 2.0, 3.0, 1, 1, 1).rotate_x(0.3).rotate_y(-1.1).rotate_z(2.0).scale(1.5, 0.5, 2.0).translate(1.0, 2.0, 3.0),
            "box_mirror" => Forme::cuboid(1.8, 1.1, 0.08, 1, 1, 1).scale(-1.0, 1.0, 1.0), "box_carve" => Forme::cuboid(0.05, 0.4, 0.4, 1, 1, 1).apply_matrix4(&basis()),
            "plane_sign" => Forme::plane(1.2, 0.68, 1, 1), "plane_mat" => Forme::plane(1.5, 1.05, 1, 1), "plane_grid" => Forme::plane(2.0, 3.0, 4, 3).rotate_x(-PI / 2.0), "plane_tiny" => Forme::plane(0.075, 0.016, 1, 1),
            "sphere_lamp" => Forme::sphere(0.2, 8, 6, 0.0, TAU, 0.0, PI), "sphere_dome" => Forme::sphere(0.36, 8, 4, 0.0, 2.0 * PI, 0.0, PI / 2.0), "sphere_shell" => Forme::sphere(1.0, 14, 7, 0.0, 2.0 * PI, 0.0, PI / 2.0),
            "sphere_sky" => Forme::sphere(380.0, 32, 16, 0.0, TAU, 0.0, PI), "sphere_ball" => Forme::sphere(1.0, 14, 7, 0.0, TAU, 0.0, PI), "sphere_orb" => Forme::sphere(0.4, 40, 24, 0.0, TAU, 0.0, PI),
            "sphere_small" => Forme::sphere(0.013, 8, 6, 0.0, TAU, 0.0, PI), "sphere_band" => Forme::sphere(1.0, 12, 6, 0.5, 4.0, 0.4, 1.9),
            "ico_0" => Forme::icosahedron(0.6, 0), "ico_1" => Forme::icosahedron(0.45, 1), "ico_2" => Forme::icosahedron(1.0, 2), "ico_small" => Forme::icosahedron(0.07, 0),
            "dodeca" => Forme::dodecahedron(0.7, 0), "dodeca_small" => Forme::dodecahedron(0.2, 0), "tetra" => Forme::tetrahedron(0.08, 0), "octa" => Forme::octahedron(0.5, 0), "octa_1" => Forme::octahedron(0.5, 1),
            "torus_ring" => Forme::torus(0.5, 0.08, 6, 16, TAU), "torus_arch" => Forme::torus(0.72, 0.13, 4, 10, PI), "torus_fine" => Forme::torus(0.29, 0.075, 12, 40, TAU),
            "torus_hoop" => Forme::torus(4.0, 0.048, 10, 64, TAU), "torus_band" => Forme::torus(1.24, 0.12, 4, 12, TAU),
            "cyl" => c(0.3, 0.4, 1.2, 8), "cyl_shaft" => c(0.08, 0.1, 1.1, 6), "cyl_rows" => cyl(0.12, 0.135, 2.7, 7, 6, false), "cyl_open" => cyl(0.3, 0.16, 80.0, 20, 1, true),
            "cyl_rim" => c(1.03, 1.08, 0.9, 18), "cyl_disc" => c(0.32, 0.32, 0.06, 20), "cyl_thread" => c(0.003, 0.003, 0.11, 4), "cyl_part" => Forme::cylinder(0.5, 0.7, 1.0, 9, 2, false, 0.3, 4.2),
            "cone" => Forme::cone(0.38, 0.24, 7, 1, false, 0.0, TAU), "cone_spike" => Forme::cone(0.45, 2.4, 6, 1, false, 0.0, TAU), "cone_thin" => Forme::cone(0.12, 0.7, 5, 1, false, 0.0, TAU),
            "cone_flip" => Forme::cone(0.24, 1.3, 5, 1, false, 0.0, TAU).rotate_x(PI),
            "circle_half" => Forme::circle(1.0, 12, 0.0, PI), "circle_small" => Forme::circle(0.07, 7, 0.0, TAU), "circle_bed" => Forme::circle(1.0, 40, 0.0, TAU), "circle_flat" => Forme::circle(1.1, 16, 0.0, TAU).rotate_x(-PI / 2.0),
            "ring_arc" => Forme::ring(1.4, 1.6, 64, 1, 0.0, PI), "ring" => Forme::ring(0.6, 0.9, 16, 1, 0.0, TAU), "ring_hex" => Forme::ring(0.45, 0.7, 6, 1, 0.0, TAU),
            "ring_oct" => Forme::ring(3.4, 4.0, 8, 1, 0.0, TAU).rotate_y(PI / 8.0), "ring_neg" => Forme::ring(3.4, 4.15, 32, 1, PI / 2.0, (-7.0 / 40.0) * PI * 2.0), "ring_phi" => Forme::ring(0.2, 1.0, 10, 3, 0.0, TAU),
            "lathe_pleats" => Forme::lathe(&[[0.0, 0.2], [1.3 * 0.95, -0.05], [1.3, 0.05], [1.3 * 0.6, 2.1 * 0.45], [1.3 * 0.2, 2.1 * 0.85], [0.0, 2.1]], 27, 0.0, TAU),
            "lathe_part" => Forme::lathe(&[[0.1, 0.0], [0.5, 0.3], [0.2, 1.0]], 7, 0.4, 3.0),
            "capsule" => Forme::capsule(0.06, 0.09, 4, 10), "capsule_arm" => Forme::capsule(0.022, 0.07, 3, 8), "capsule_tiny" => Forme::capsule(0.004, 0.03, 2, 4),
            "tube_rope" => rope([0.0, 1.2, 0.0], [1.5, 0.6, 0.4], [3.0, 1.1, 0.8], 8, 0.04, 4), "tube_long" => rope([-2.0, 3.0, 1.0], [0.0, -1.2, 1.5], [2.5, 3.1, 2.0], 24, 0.1, 6),
            "shape_leaf" => Forme::shape(&Trace::from_points(&[[0.0, 0.02], [0.07, 0.08], [0.11, 0.03], [0.09, -0.04], [0.05, -0.08], [0.0, -0.03]]), 12),
            "shape_lens" => Forme::shape(&Trace::from_points(&[[-1.0, 0.0], [-0.4, 0.5], [0.4, 0.5], [1.0, 0.0], [0.4, -0.5], [-0.4, -0.5]]), 12),
            "shape_frame" => Forme::shape(&framed(&[[-60.0, -50.0], [-60.0, 50.0], [60.0, 50.0], [60.0, -50.0]]), 12).rotate_x(PI / 2.0),
            "shape_frame2" => Forme::shape(&framed(&[[[-55.0, 55.0], [55.0, 55.0]].as_slice(), &sea].concat()), 12).rotate_x(PI / 2.0),
            "shape_comb" => Forme::shape(&Trace::from_points(&(0..61).map(|k| [k as f64 * 0.25, 2.0 + (k % 3) as f64 * 0.3]).chain((0..61).map(|k| [(60 - k) as f64 * 0.25, ((60 - k) % 4) as f64 * 0.2])).collect::<Vec<_>>()), 12),
            "shape_disc" => Forme::shape(&holed(&(0..96).map(|k| { let a = (k as f64 / 96.0) * 2.0 * PI; [3.0 * a.cos(), 3.0 * a.sin()] }).collect::<Vec<_>>(), &sq(0.5)), 12),
            "shape_round" => Forme::shape(&round_rect(5.8, 4.8, 0.7), 5),
            "extrude_chamfer" | "extrude_chamfer2" => { // kit.js's chamfer(b)
                let b = if name == "extrude_chamfer" { 0.12 } else { 0.2 };
                Forme::extrude(&Trace::from_points(&sq(0.5 - b)), 1.0 - 2.0 * b, 1, 12, Some((b, b, 1))).translate(0.0, 0.0, b - 0.5)
            }
            "extrude_cottage" => Forme::extrude(&round_rect(5.8, 4.8, 0.7), 4.3, 3, 3, None).rotate_x(-PI / 2.0),
            "extrude_thatch" => thatch(), "extrude_gable" => gable(5.8, 4.4),
            "extrude_hole" => Forme::extrude(&holed(&sq(1.0), &[[-0.4, -0.3], [0.5, -0.3], [0.5, 0.4], [-0.4, 0.4]]), 0.5, 1, 12, Some((0.1, 0.05, 2))),
            "extrude_carve" => Forme::extrude(&Trace::from_points(&[[0.0, 0.0], [1.2, 0.0], [1.4, 0.8], [0.6, 1.3], [-0.2, 0.7]]), 0.3, 1, 12, None).apply_matrix4(&basis()),
            "rbox_stone" => rbox(1.0, 1.0, 1.0, 1, 0.25), "rbox_B" => rbox(0.4, 1.3, 0.7, 2, 0.4 * 0.25), "rbox_slab" => rbox(2.7, 0.1, 2.1, 2, 0.04),
            "rbox_bench" => rbox(3.0, 0.06, 1.9, 2, 0.025), "rbox_flat" => rbox(1.0, 1.0, 1.0, 0, 0.1),
            "limb" => limb([0.1, 0.9, -0.2], [0.3, -0.8, 0.5], 0.85, 0.08, 0.032), "limb_down" => limb([0.0, 1.0, 0.0], [0.0, -1.0, 0.0], 0.5, 0.05, 0.02),
            "nonindexed" => Forme::torus(0.5, 0.09, 4, 10, TAU).to_non_indexed(),
            "normals_box" => { let mut g = Forme::cuboid(1.0, 2.0, 0.5, 2, 2, 1); g.compute_vertex_normals(); g }
            "normals_sphere" => { let mut g = Forme::sphere(1.0, 14, 7, 0.0, TAU, 0.0, PI).translate(0.3, 0.0, 0.0); g.compute_vertex_normals(); g }
            "solid_cone" => solid(Forme::cone(0.45, 2.4, 6, 1, false, 0.0, TAU)),
            "merge_solid" => Forme::merge_geometries(&[solid(Forme::cuboid(1.0, 1.0, 1.0, 1, 1, 1)), solid(Forme::sphere(0.5, 8, 6, 0.0, TAU, 0.0, PI).translate(0.0, 1.0, 0.0)), solid(Forme::cone(0.3, 0.8, 5, 1, false, 0.0, TAU).rotate_z(0.4))], false),
            "merge_groups" => Forme::merge_geometries(&[Forme::cuboid(1.0, 1.0, 1.0, 1, 1, 1), Forme::sphere(0.5, 8, 6, 0.0, TAU, 0.0, PI), Forme::torus(0.5, 0.08, 6, 16, TAU)], true),
            "mergev_smooth" => smooth(solid(Forme::icosahedron(1.0, 1)), 1e-3), "mergev_indexed" => Forme::sphere(1.0, 14, 7, 0.0, TAU, 0.0, PI).merge_vertices(1e-3),
            "mergev_sleek" => { let mut g = Forme::merge_geometries(&[solid(c(0.2, 0.3, 1.0, 8)), solid(Forme::sphere(0.3, 8, 6, 0.0, TAU, 0.0, PI).translate(0.0, 0.5, 0.0))], false); g.nor = vec![]; smooth(g, 1e-4) }
            "mergev_color" => smooth(painted(false), 1e-3), "mergev_groups" => rbox(1.0, 1.0, 1.0, 1, 0.25).merge_vertices(1e-4),
            "creased_rbox" => creased(rbox(1.0, 1.0, 1.0, 1, 0.25), 1.22), "creased_ico" => creased(Forme::icosahedron(1.0, 1), 2.2), "creased_cyl" => creased(c(0.3, 0.4, 1.0, 8), 1.22),
            "creased_thatch" => creased(thatch(), 1.22), "weld_creased" => creased(c(0.3, 0.4, 1.0, 8), 1.22).weld(), "weld_rbox" => creased(rbox(1.0, 1.0, 1.0, 1, 0.25), 2.2).weld(),
            "weld_color" => painted(true).weld(),
            _ => panic!("cas inconnu : {name}"),
        }
    }

    #[test]
    fn comme_three() {
        let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/formes.json")).unwrap()).unwrap();
        let bytes = |v: &serde_json::Value| v.as_str().map(|s| base64::engine::general_purpose::STANDARD.decode(s).unwrap());
        let floats = |v: &serde_json::Value| bytes(v).map(|b| b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect::<Vec<f32>>()).unwrap_or_default();
        let (mut worst, mut exact, mut fails) = (std::collections::BTreeMap::<String, (f64, String)>::new(), 0, vec![]);
        let cases = j["cases"].as_array().unwrap();
        for cj in cases {
            let name = cj["name"].as_str().unwrap();
            let f = case(name);
            let ours: [Vec<f32>; 4] = [f.pos.iter().flatten().copied().collect(), f.nor.iter().flatten().copied().collect(), f.uv.iter().flatten().copied().collect(), f.col.iter().flatten().copied().collect()];
            let (mut d, mut same) = (0f64, true);
            for (k, key) in ["pos", "nor", "uv", "col"].iter().enumerate() {
                let theirs = floats(&cj[key]);
                if theirs.len() != ours[k].len() { fails.push(format!("{name}.{key}: {} contre {} flottants", ours[k].len(), theirs.len())); same = false; continue; }
                for (a, b) in ours[k].iter().zip(&theirs) {
                    if a.to_bits() != b.to_bits() { same = false; }
                    let e = (*a as f64 - *b as f64).abs() / (b.abs() as f64).max(1.0); // relative past 1: the sky's 380 m has a 3e-5 ulp
                    if !(e <= d) { d = e; } // a NaN on one side is the worst
                }
            }
            let idx: Option<Vec<u32>> = bytes(&cj["idx"]).map(|b| b.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect());
            if idx != f.idx { fails.push(format!("{name}: index différent ({:?} contre {:?} valeurs)", f.idx.as_ref().map(|i| i.len()), idx.as_ref().map(|i| i.len()))); same = false; }
            let groups: Vec<(usize, usize, usize)> = cj["groups"].as_array().unwrap().iter().map(|g| (g[0].as_u64().unwrap() as usize, g[1].as_u64().unwrap() as usize, g[2].as_u64().unwrap() as usize)).collect();
            if groups != f.groups { fails.push(format!("{name}: groupes {:?} contre {:?}", f.groups, groups)); same = false; }
            if !(d <= 1e-5) { fails.push(format!("{name}: écart {d:e}")); }
            if same { exact += 1; }
            let kind = name.split('_').next().unwrap().to_string();
            let w = worst.entry(kind).or_insert((0.0, String::new()));
            if d > w.0 || w.1.is_empty() { *w = (d.max(w.0), name.to_string()); }
        }
        for (k, (d, n)) in &worst { eprintln!("{k:>9} : pire écart {d:.1e} ({n})"); }
        eprintln!("{} cas, {exact} identiques au bit près", cases.len());
        assert!(fails.is_empty(), "{}", fails.join("\n"));
    }
}
