// kit.js's tools that lay things as lists (what kit.build then draws in instances): a place's matrix, the kerbs, the edgings, the props scattered by kind of ground,
// the fences' posts. A region gathers them in its Parts, as the JS's `parts`.
use super::carte::{hash, shade};

pub const STONE: u32 = 0x8E9AAE;
pub const PINK: u32 = 0xE8A0A0;
pub fn round(v: f64) -> f64 { let f = v.floor(); if v - f >= 0.5 { f + 1.0 } else { f } } // JS's Math.round: halves up

/// three's Matrix4, column-major, in f64 as its elements are
pub use super::formes::Mat4;
// at (x, y, z), scaled, turned ry about y: Matrix4.compose with Quaternion.setFromAxisAngle(y), done as three does it
pub fn place(x: f64, y: f64, z: f64, sx: f64, sy: f64, sz: f64, ry: f64) -> Mat4 {
    let (qy, qw) = ((ry / 2.0).sin(), (ry / 2.0).cos());
    let (yy, wy) = (qy * (qy + qy), qw * (qy + qy));
    [(1.0 - yy) * sx, 0.0, -wy * sx, 0.0, 0.0, sy, 0.0, 0.0, wy * sz, 0.0, (1.0 - yy) * sz, 0.0, x, y, z, 1.0]
}

/// a prop: its kind, where, its size, its turn (the JS's [name, x, y, z, s, ry])
#[derive(Clone, Debug, PartialEq)]
pub struct Prop { pub name: &'static str, pub x: f64, pub y: f64, pub z: f64, pub s: f64, pub ry: f64 }
/// what can be stood on (y0: its underside when it is not the ground)
#[derive(Clone, Debug, PartialEq)]
pub struct Solid { pub x0: f64, pub z0: f64, pub x1: f64, pub z1: f64, pub y: f64, pub y0: Option<f64> }
/// a region's lists: props, stones and blocks (matrix, colour), solids, keep (the ground the stairs need clear)
#[derive(Default)]
pub struct Parts { pub props: Vec<Prop>, pub stones: Vec<(Mat4, u32)>, pub blocks: Vec<(Mat4, u32)>, pub solids: Vec<Solid>, pub keep: Vec<[f64; 4]> }

// kerbs: marching squares over the edge of `inside`, blurred first so the line curves; one short stone per segment (the JS keeps the field in a Float32Array)
pub fn kerbs(stones: &mut Vec<(Mat4, u32)>, inside: impl Fn(f64, f64) -> bool, x0: f64, z0: f64, x1: f64, z1: f64, colour: u32, step: f64) {
    let (nx, nz) = (((x1 - x0) / step).ceil() as usize + 1, ((z1 - z0) / step).ceil() as usize + 1);
    let mut f: Vec<f32> = (0..nx * nz).map(|n| if inside(x0 + (n % nx) as f64 * step, z0 + (n / nx) as f64 * step) { 1.0 } else { 0.0 }).collect();
    for _ in 0..2 {
        f = (0..nx * nz).map(|n| {
            let (i, j) = ((n % nx) as i64, (n / nx) as i64);
            let (mut s, mut c) = (0.0f64, 0.0);
            for dj in -1..=1 { for di in -1..=1 { let (a, b) = (i + di, j + dj); if a >= 0 && b >= 0 && (a as usize) < nx && (b as usize) < nz { s += f[b as usize * nx + a as usize] as f64; c += 1.0; } } }
            (s / c) as f32
        }).collect();
    }
    let v = |i: usize, j: usize| f[j * nx + i] as f64;
    let cross = |a: f64, b: f64| (0.5 - a) / (b - a);
    for j in 0..nz - 1 { for i in 0..nx - 1 {
        let (a, b, c, d) = (v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1));
        let (fi, fj) = (i as f64, j as f64);
        let mut pts = vec![];
        if (a < 0.5) != (b < 0.5) { pts.push([fi + cross(a, b), fj]); }
        if (b < 0.5) != (c < 0.5) { pts.push([fi + 1.0, fj + cross(b, c)]); }
        if (c < 0.5) != (d < 0.5) { pts.push([fi + 1.0 - cross(c, d), fj + 1.0]); }
        if (d < 0.5) != (a < 0.5) { pts.push([fi, fj + 1.0 - cross(d, a)]); }
        for k in (0..pts.len().saturating_sub(1)).step_by(2) {
            let [p, q] = [pts[k], pts[k + 1]].map(|[u, w]| [x0 + u * step, z0 + w * step]);
            let len = (q[0] - p[0]).hypot(q[1] - p[1]);
            stones.push((place((p[0] + q[0]) / 2.0, 0.04, (p[1] + q[1]) / 2.0, len + 0.08, 0.17, 0.24, (-(q[1] - p[1])).atan2(q[0] - p[0])), colour));
        }
    } }
}

// irregular stones along a segment: a quay's coping, a parapet, a house's plinth
pub struct Edging { pub y: f64, pub h: f64, pub w: f64, pub out: [f64; 2], pub colour: u32, pub seed: i32 }
impl Default for Edging { fn default() -> Self { Edging { y: 0.0, h: 0.4, w: 0.4, out: [0.0, 0.0], colour: STONE, seed: 0 } } }
pub fn edging(stones: &mut Vec<(Mat4, u32)>, [ax, az]: [f64; 2], [bx, bz]: [f64; 2], e: Edging) {
    let (len, ry, seed) = ((bx - ax).hypot(bz - az), (-(bz - az)).atan2(bx - ax), e.seed);
    let (mut t, mut k) = (0.0, 0);
    while t < len - 0.05 {
        let l = (len - t).min(0.5 + hash(seed, k) * 0.6);
        let (f, hh) = ((t + l / 2.0) / len, e.h * (0.85 + hash(k, seed) * 0.3));
        stones.push((place(ax + (bx - ax) * f + e.out[0], e.y + hh / 2.0, az + (bz - az) * f + e.out[1], l - 0.04, hh, e.w * (0.9 + hash(k + 9, seed) * 0.2), ry + (hash(seed + 3, k) - 0.5) * 0.06), shade(e.colour, (hash(k, seed + 5) - 0.5) * 0.16)));
        t += l; k += 1;
    }
}

// a rope fence's posts along segments: about every 2.4 m, unevenly spaced, each its own height; a post two segments share is set once.
// shortcut: the ropes (a tube sagging between posts) come with the meshes (W3c), from the same spacing: fence_spans
pub fn fence_posts(props: &mut Vec<Prop>, segments: &[[[f64; 2]; 2]], y: f64) {
    let mut posts: Vec<String> = vec![];
    for &[a, b] in segments {
        let (n, f, at) = fence_spans(a, b);
        for k in 0..=n {
            let [x, z] = at(f(k));
            let key = format!("{x:.2},{z:.2}");
            if !posts.contains(&key) { posts.push(key); props.push(Prop { name: "post", x, y, z, s: post_tall([x, z]), ry: hash(posts.len() as i32, 4) * 6.283 }); }
        }
    }
}
pub fn post_tall([x, z]: [f64; 2]) -> f64 { 0.85 + hash(round(x * 10.0) as i32, round(z * 10.0) as i32 + 7) * 0.3 } // the rope tied at its top
// a segment's posts: how many spans, where post k stands (0–1 along it), the point at t
pub fn fence_spans([ax, az]: [f64; 2], [bx, bz]: [f64; 2]) -> (i32, impl Fn(i32) -> f64, impl Fn(f64) -> [f64; 2]) {
    let n = round((bx - ax).hypot(bz - az) / 2.4).max(1.0) as i32;
    let f = move |k: i32| if k % n != 0 { k as f64 / n as f64 + (hash(round(ax * 10.0) as i32 + k, round(bz * 10.0) as i32 + 11) - 0.5) * 0.45 / n as f64 } else { k as f64 / n as f64 };
    (n, f, move |t: f64| [ax + (bx - ax) * t, az + (bz - az) * t])
}

/// a kind of ground's props: (name, density, clearance in metres), in order
pub type Rules<'a> = &'a [(&'a str, &'a [(&'static str, f64, f64)])];
// props spread by a density per kind of ground; one with a clearance only where the ground is the same that far around
pub fn scatter(props: &mut Vec<Prop>, kind: impl Fn(f64, f64) -> &'static str, rules: Rules, x0: f64, z0: f64, x1: f64, z1: f64, step: f64) {
    let mut z = z0;
    while z < z1 {
        let mut x = x0;
        while x < x1 {
            let (i, j) = (round(x / step) as i32, round(z / step) as i32);
            let (px, pz) = (x + hash(i, j) * step, z + hash(j, i) * step);
            let k = kind(px, pz);
            if let Some((_, r)) = rules.iter().find(|(n, _)| *n == k) {
                let (h, mut acc) = (hash(i + 7, j * 3), 0.0);
                for &(name, p, clear) in r.iter() {
                    acc += p;
                    if h >= acc { continue }
                    if clear > 0.0 && [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].iter().any(|[a, b]| kind(px + a * clear, pz + b * clear) != k) { break }
                    props.push(Prop { name, x: px, y: 0.0, z: pz, s: 0.7 + hash(i, j + 5) * 0.6, ry: hash(i + 3, j) * 6.283 });
                    break;
                }
            }
            x += step;
        }
        z += step;
    }
}

/// a signed distance's ends cut flat at ±x (kit.js cut: a log's, a cheese wheel's), its box kept
pub fn cut(f: super::lisse::Sdf, x: f64) -> super::lisse::Sdf { let (b, g) = (f.b, f.f); super::lisse::Sdf { f: Box::new(move |px, py, pz| g(px, py, pz).max(px.abs() - x)), b } }
