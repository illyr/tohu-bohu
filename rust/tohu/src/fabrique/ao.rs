// kit.bakeAO on the CPU: ambient occlusion, baked once instead of a screen pass each frame: the scene's heights seen from above, then for each texel how much the heights
// around rise over it. Its texture (rg half floats: 1 − occlusion, the height) and uniforms go to monde.bin, which monde/ reads as the JS's export wrote it.
use super::formes::Mat4;
use super::scene::{lin, Scene};
use crate::monde::fichier;

// a point through a world matrix (three's elements, column after column)
fn at(m: &Mat4, p: [f64; 3]) -> [f64; 3] { std::array::from_fn(|r| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]) }

// f32 → IEEE half, rounded toward zero as the GPU wrote the JS's HalfFloat targets (measured on monde.bin: to nearest, 4× the texels off)
pub fn half(v: f32) -> u16 {
    let b = v.to_bits();
    let (s, e, m) = (((b >> 16) & 0x8000) as u16, ((b >> 23) & 0xff) as i32 - 112, b & 0x7f_ffff); // e: the half's exponent
    if e >= 143 { return s | 0x7c00 | if m != 0 { 0x200 } else { 0 } } // inf, NaN
    if e >= 31 { return s | 0x7bff } // past the largest: toward zero, the largest finite
    if e > 0 { s | ((e as u32) << 10 | m >> 13) as u16 } else if e < -10 { s } else { s | ((m | 0x80_0000) >> (14 - e)) as u16 } // subnormal: the implicit 1 shifted in
}
pub fn unhalf(h: u16) -> f64 {
    let (s, e, m) = (if h & 0x8000 != 0 { -1.0 } else { 1.0 }, ((h >> 10) & 31) as i32, (h & 1023) as f64);
    s * match e { 0 => m * 2f64.powi(-24), 31 => if m == 0.0 { f64::INFINITY } else { f64::NAN }, _ => (1.0 + m / 1024.0) * 2f64.powi(e - 15) }
}

// the GPU's 8 bits of subpixel: a corner snapped to 1/256 of a pixel (measured on monde.bin: unsnapped, 10× the texels off)
fn snap(v: f64) -> f64 { (v * 256.0).round() / 256.0 }
// one triangle, double-sided, in the target's pixels (x right, y up from the south edge) with its world height: each pixel centre it covers keeps its highest
// (the depth test from above). near 1, far 400 from y 200: what stands outside y −200…199 is clipped.
fn tri(hs: &mut [f64], w: usize, h: usize, a: [f64; 3], b: [f64; 3], c: [f64; 3]) {
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if area == 0.0 || !area.is_finite() { return }
    let (b, c, area) = if area < 0.0 { (c, b, -area) } else { (b, c, area) }; // counter-clockwise
    let (lo, hi) = (|k: usize| a[k].min(b[k]).min(c[k]), |k: usize| a[k].max(b[k]).max(c[k]));
    let (i0, i1) = ((lo(0) - 0.5).ceil().max(0.0), (hi(0) - 0.5).floor().min(w as f64 - 1.0));
    let (j0, j1) = ((lo(1) - 0.5).ceil().max(0.0), (hi(1) - 0.5).floor().min(h as f64 - 1.0));
    if i0 > i1 || j0 > j1 { return }
    let edge = |u: [f64; 3], v: [f64; 3], x: f64, y: f64| (v[0] - u[0]) * (y - u[1]) - (v[1] - u[1]) * (x - u[0]);
    let tl = |u: [f64; 3], v: [f64; 3]| v[1] < u[1] || (v[1] == u[1] && v[0] > u[0]); // a left edge runs down, a bottom one rightwards (top-left in the GPU's y-down window)
    let (t0, t1, t2) = (tl(b, c), tl(c, a), tl(a, b));
    for j in j0 as usize..=j1 as usize {
        let y = j as f64 + 0.5;
        for i in i0 as usize..=i1 as usize {
            let x = i as f64 + 0.5;
            let (e0, e1, e2) = (edge(b, c, x, y), edge(c, a, x, y), edge(a, b, x, y));
            if e0 < 0.0 || e1 < 0.0 || e2 < 0.0 || (e0 == 0.0 && !t0) || (e1 == 0.0 && !t1) || (e2 == 0.0 && !t2) { continue }
            let v = (e0 * a[2] + e1 * b[2] + e2 * c[2]) / area;
            let k = j * w + i;
            if v <= 199.0 && v >= -200.0 && v > hs[k] { hs[k] = v; }
        }
    }
}

/// ppm 8, tint 0x5a2e24 (the JS's defaults); scene.ao and scene.ao_data as exporter-monde.mjs read them back: rg per texel, row 0 the south edge (z1), north up
pub fn bake_ao(scene: &mut Scene, x0: f64, z0: f64, x1: f64, z1: f64, strength: f64, cold: Option<u32>) {
    let (ppm, tint) = (8.0, 0x5a2e24);
    let (w, h) = (((x1 - x0) * ppm).round() as usize, ((z1 - z0) * ppm).round() as usize);
    // the heights: from above, north up, every mesh's world y (instances included, side double, scene.overrideMaterial: its own material's shader and visibility don't count,
    // its layers do: the stones' shadow boxes, on SHADOW_ONLY, are not drawn); both LODs, as no frame has picked one yet
    // shortcut: the JS's Points (the spray, the bubbles) drew a pixel each at their vertices; monde.bin has no points, nor kit.surf's crests (dangers/): left out
    let mut hs = vec![f64::NEG_INFINITY; w * h];
    let mut p: Vec<[f64; 3]> = vec![];
    for o in scene.objets.iter().filter(|o| !o.hidden && !o.shadow_only) {
        let g = &o.geo;
        let n = g.idx.as_ref().map_or(g.pos.len(), |i| i.len());
        let ranges: Vec<(usize, usize)> = if o.mats.len() > 1 && !g.groups.is_empty() { g.groups.iter().filter(|q| q.2 < o.mats.len()).map(|q| (q.0, (q.0 + q.1).min(n))).collect() } else { vec![(0, n)] }; // a material array: its groups only
        let vertex = |k: usize| g.idx.as_ref().map_or(k, |i| i[k] as usize);
        for m in o.inst.as_deref().unwrap_or(&[super::scene::ID]) {
            p.clear();
            p.extend(g.pos.iter().map(|v| { let q = at(&o.matrix, at(m, [v[0] as f64, v[1] as f64, v[2] as f64])); [snap((q[0] - x0) * ppm), snap((z1 - q[2]) * ppm), q[1]] }));
            for &(s, e) in &ranges {
                for t in (s..e - (e - s) % 3).step_by(3) { tri(&mut hs, w, h, p[vertex(t)], p[vertex(t + 1)], p[vertex(t + 2)]); }
            }
        }
    }
    let hs: Vec<f64> = hs.iter().map(|&v| unhalf(half(if v.is_finite() { v as f32 } else { 0.0 }))).collect(); // the clear colour, black, where nothing stands; a half float target
    // 12 directions, 8 steps out to 2.6 m: the highest horizon in each, nearer counting more; nearest sampling, clamped to the edge
    let step = |c: f64, r: f64| (0.5 + c * ppm * r).floor() as i64; // texel offset of vUv + dir * px * r
    let rs: [f64; 8] = std::array::from_fn(|s| 0.15 + (s * s) as f64 * 0.05);
    let dirs: Vec<[(i64, i64); 8]> = (0..12).map(|d| { let a = d as f64 * 0.5236; std::array::from_fn(|s| (step(a.cos(), rs[s]), step(a.sin(), rs[s]))) }).collect();
    let mut out = vec![0u16; w * h * 2];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let rows = h.div_ceil(threads);
    std::thread::scope(|sc| {
        for (band, chunk) in out.chunks_mut(rows * w * 2).enumerate() {
            let (hs, dirs, rs) = (&hs, &dirs, &rs);
            sc.spawn(move || {
                for (k, px) in chunk.chunks_exact_mut(2).enumerate() {
                    let (i, j) = ((k % w) as i64, (band * rows + k / w) as i64);
                    let h0 = hs[j as usize * w + i as usize];
                    let mut occ = 0.0;
                    for d in dirs {
                        let mut top: f64 = 0.0;
                        for (s, &(di, dj)) in d.iter().enumerate() {
                            let (u, v) = ((i + di).clamp(0, w as i64 - 1) as usize, (j + dj).clamp(0, h as i64 - 1) as usize);
                            let (r, t) = (rs[s], (hs[v * w + u] - h0 - 0.1) / rs[s]); // what rises less than 10 cm, pebbles and flat stones, hides nothing
                            top = top.max(t / (1.0 + t * t).sqrt() * (1.0 - r / 3.2));
                        }
                        occ += top;
                    }
                    px[0] = half((1.0 - occ / 12.0) as f32);
                    px[1] = half(h0 as f32);
                }
            });
        }
    });
    let l = lin(cold.unwrap_or(0));
    scene.ao = Some(fichier::Ao { data: None, w: w as u32, h: h as u32, r#box: [x0 as f32, z0 as f32, (1.0 / (x1 - x0)) as f32, (1.0 / (z1 - z0)) as f32], k: strength as f32, tint: lin(tint), cold: if cold.is_some() { [l[0], l[1], l[2], 1.0] } else { [0.0; 4] } });
    scene.ao_data = out;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fabrique::carte::Carte;
    use crate::fabrique::vignette::{vignette, AO};
    use crate::monde::fichier::{lire, Monde};

    #[test]
    fn half_vers_zero() {
        for (v, want) in [(0.0f32, 0u16), (1.0, 0x3c00), (-2.0, 0xc000), (65504.0, 0x7bff), (1e6, 0x7bff), (1.0 / 16777216.0, 1), (0.1, 0x2e66), (1.0 + 1.0 / 2048.0, 0x3c00), (1.0 + 3.0 / 2048.0, 0x3c01), (-0.0999, 0xae64)] {
            assert_eq!(half(v), want, "{v}");
            assert!((unhalf(want) - v as f64).abs() <= v.abs() as f64 / 1024.0 || v > 65504.0);
        }
    }

    /// the whole world, -165…165, against temoins/monde-js.bin's AO (the JS's export, once assets/monde.bin): the uniforms exactly, the texture within the GPU's raster at triangle edges
    #[test]
    fn ao_comme_le_js() {
        let js = lire::<Monde>(&format!("{}/temoins/monde-js.bin", env!("CARGO_MANIFEST_DIR")));
        let a = js.monde.ao.as_ref().unwrap();
        let (o, n) = a.data.unwrap();
        let want: Vec<u16> = js.blob[o..o + 2 * n].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        let t0 = std::time::Instant::now();
        let v = vignette(&Carte::new(), [true; 5], -165.0, -165.0, 165.0, 165.0, AO);
        eprintln!("monde entier, AO comprise, en {} ms", t0.elapsed().as_millis());
        let b = v.scene.ao.as_ref().unwrap();
        assert_eq!((b.w, b.h, b.r#box, b.k, b.tint, b.cold), (a.w, a.h, a.r#box, a.k, a.tint, a.cold));
        let got = &v.scene.ao_data;
        assert_eq!(got.len(), want.len());
        for ch in 0..2 {
            let (mut sum, mut off, mut worst, mut at) = (0.0, 0usize, 0.0, 0usize);
            for k in (ch..got.len()).step_by(2) {
                let d = (unhalf(got[k]) - unhalf(want[k])).abs();
                sum += d;
                if d > 0.02 { off += 1; }
                if d > worst { (worst, at) = (d, k / 2); }
            }
            let (mean, share, w) = (sum / n as f64 * 2.0, off as f64 / n as f64 * 2.0, a.w as usize);
            eprintln!("canal {ch}: écart moyen {mean:.5}, {:.3} % à plus de 0.02, pire {worst:.3} en x {:.1} z {:.1}", share * 100.0, -166.0 + ((at % w) as f64 + 0.5) / 8.0, 166.0 - ((at / w) as f64 + 0.5) / 8.0);
            assert!(mean < 1e-4 && share < 5e-4, "canal {ch}"); // measured 09/12: 1e-5 and 0.008 % each, the rest single texels on silhouettes
        }
    }
}
