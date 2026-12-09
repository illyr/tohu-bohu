// kit.groundMaterial's CPU half: the kinds of ground sampled 4 a metre, their edges rounded, and a few rosettes on wide paving. Its colours are drawn by
// monde/'s ground shader from that picture (rgb = the kind's colour, a = its index in SOILS), as the JS's are by its GLSL.
use super::carte::hash;

/// the kinds, in kit.js's order (GROUND, SOILS): a kind's index is its alpha in the picture
pub const GROUND: [(&str, u32); 21] = [("pave", 0xCDBEA2), ("market", 0xDCCBAC), ("skirt", 0xD2C2A6), ("earth", 0x7E5634), ("house", 0xB8B2A8), ("water", 0x2E6A6A), ("bridge", 0x8A5A34), ("out", 0x9A8A72), ("sand", 0xEAC888), ("dirt", 0xA06A54), ("track", 0xE6B470), ("snow", 0xE6EDF6), ("floe", 0xDDEFF6), ("mud", 0x6E5048), ("trail", 0xC98AA2), ("grass", 0xCDB84E), ("path", 0xB89A6A), ("meadow", 0x8A9A3C), ("flagstones", 0xC4C0A2), ("powder", 0xF2F6FB), ("dune", 0xEED2A2)];

/// a ground's kinds picture, as monde.bin's `sols` holds it
pub struct Sol { pub data: Vec<u8>, pub w: usize, pub h: usize, pub x0: f64, pub z0: f64, pub ppm: f64, pub rosettes: Vec<[f64; 2]> }

pub fn sol(kind: impl Fn(f64, f64) -> &'static str, x0: f64, z0: f64, x1: f64, z1: f64, ppm: f64) -> Sol {
    let (w, h) = (((x1 - x0) * ppm).round() as usize, ((z1 - z0) * ppm).round() as usize);
    let mut names: Vec<&str> = vec![];
    let mut at = vec![0usize; w * h];
    for j in 0..h { for i in 0..w {
        let k = kind(x0 + (i as f64 + 0.5) / ppm, z0 + (j as f64 + 0.5) / ppm);
        at[j * w + i] = names.iter().position(|n| *n == k).unwrap_or_else(|| { names.push(k); names.len() - 1 });
    } }
    // the kinds' edges rounded (user 02/12, all smooth): each texel takes the kind most found within 1.25 m (summed-area tables), a tie keeps its own
    let (r, w1) = ((1.25 * ppm).round() as usize, w + 1);
    let sat: Vec<Vec<i32>> = (0..names.len()).map(|n| {
        let mut t = vec![0i32; w1 * (h + 1)];
        for j in 0..h { let mut row = 0; for i in 0..w { row += (at[j * w + i] == n) as i32; t[(j + 1) * w1 + i + 1] = t[j * w1 + i + 1] + row; } }
        t
    }).collect();
    let mut data = vec![0u8; w * h * 4];
    for j in 0..h { for i in 0..w {
        let (a, b, c, d) = (i.saturating_sub(r), (i + r + 1).min(w), j.saturating_sub(r), (j + r + 1).min(h));
        let (own, mut best, mut most) = (at[j * w + i], at[j * w + i], -1);
        for (n, t) in sat.iter().enumerate() { let v = t[d * w1 + b] - t[c * w1 + b] - t[d * w1 + a] + t[c * w1 + a]; if v > most || (v == most && n == own) { (most, best) = (v, n); } }
        let s = GROUND.iter().position(|(k, _)| *k == names[best]).unwrap_or_else(|| panic!("sol inconnu : {}", names[best]));
        let c = GROUND[s].1;
        data[(j * w + i) * 4..][..4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, s as u8]);
    } }
    let mut rosettes: Vec<[f64; 2]> = vec![];
    for n in 0..400 { // a few rosettes, on paving wide enough around them
        if rosettes.len() >= 3 { break }
        let (x, z) = (x0 + 2.0 + hash(n, 31) * (x1 - x0 - 4.0), z0 + 2.0 + hash(n, 32) * (z1 - z0 - 4.0));
        let k = kind(x, z);
        if (k != "pave" && k != "market") || rosettes.iter().any(|r| (x - r[0]).hypot(z - r[1]) < 8.0) { continue }
        if (0..12).any(|a| kind(x + (a as f64 * 0.52).cos() * 1.6, z + (a as f64 * 0.52).sin() * 1.6) != k) { continue }
        rosettes.push([x, z]);
    }
    Sol { data, w, h, x0, z0, ppm, rosettes }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ville_comme_le_js() {
        // the town's ground (vignette.js: carte's groundOf on the town's box ± 1 m) against the one monde.bin holds
        use crate::monde::fichier::{lire, Monde};
        let c = super::super::carte::Carte::new();
        let s = super::sol(|x, z| c.ground_of(x, z), -56.0, -56.0, 56.0, 56.0, 4.0);
        let f = lire::<Monde>(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/monde-js.bin"));
        let js = f.monde.sols.iter().find(|j| (j.x0, j.z0, j.w as usize, j.h as usize) == (-56.0, -56.0, s.w, s.h)).expect("le sol de la ville dans monde.bin");
        let d = f.u8s(js.data);
        let faux = d.chunks(4).zip(s.data.chunks(4)).filter(|(a, b)| a != b).count();
        assert_eq!(faux, 0, "{faux} texels sur {} diffèrent", s.w * s.h);
        let r: Vec<[f32; 2]> = s.rosettes.iter().map(|r| [r[0] as f32, r[1] as f32]).collect();
        assert_eq!(r, js.rosettes);
    }
}
