// The HUD's pictures, written into assets/hud/ (outils/exporter-hud.mjs drew them with Chrome from the JS before): the SVG icons (vignette.js: the heart, the crown,
// the kills' signs HOW, the E buttons' DO_ICON, the R buttons' ICO2, the flag and the orb), the intro's wishes (192 px) and the maps' marks, drawn with resvg;
// the map's ground (carte.js mapPicture, a pixel a quarter metre, rounded); the faces, laughs and leers copied from art/ (<species>-<kind>.png → <kind>-<species>.png).
use super::carte::{colour_of, Carte};

const INK: &str = "#241a2c";
const FLAME: &str = "M0-11C4-5 9-2 7 4C6 9 2 11 0 11C-2 11-6 9-7 4C-8-1-3-3-2-7C-1-4 0-3 1-2C2-5 1-8 0-11Z";

/// vignette.js ico: each part [path, colour, stroke width or none for a fill], first all outlined in ink, then all painted
fn ico(parts: &[(&str, &str, Option<f64>)]) -> String {
    let mut s = String::from(r#"<svg viewBox="-12 -12 24 24" stroke-linecap="round" stroke-linejoin="round">"#);
    for &(d, _, w) in parts { s += &format!(r#"<path d="{d}" fill="{}" stroke="{INK}" stroke-width="{}"/>"#, if w.is_some() { "none" } else { INK }, w.map_or(1.2, |w| w + 1.2)); }
    for &(d, f, w) in parts { s += &format!(r#"<path d="{d}" fill="{}" stroke="{}" stroke-width="{}"/>"#, if w.is_some() { "none" } else { f }, if w.is_some() { f } else { "none" }, w.unwrap_or(0.0)); }
    s + "</svg>"
}
fn fix(v: f64, d: usize) -> String { format!("{v:.d$}") } // JS toFixed (shortcut: ties round to even here, up in JS; none met in these icons, check the SVG if one is added)
fn burst(n: usize, r1: f64, r2: f64) -> String {
    let p: Vec<String> = (0..n * 2).map(|i| { let a = (i as f64 * std::f64::consts::PI) / n as f64 - std::f64::consts::PI / 2.0; let r = if i % 2 == 1 { r2 } else { r1 }; format!("{} {}", fix(a.cos() * r, 1), fix(a.sin() * r, 1)) }).collect();
    format!("M{}Z", p.join("L"))
}
const N: Option<f64> = None;
fn w(v: f64) -> Option<f64> { Some(v) }

/// (name, SVG, side in px): every drawn icon of assets/hud/
fn svgs() -> Vec<(String, String, u32)> {
    let mut v: Vec<(String, String)> = vec![
        ("coeur".into(), r##"<svg class="coeur" viewBox="-12 -12 24 24"><path d="M0 10C-6 6-11 2-11-4C-11-8-8-10-5.5-10C-3-10-1-8.5 0-6.5C1-8.5 3-10 5.5-10C8-10 11-8 11-4C11 2 6 6 0 10Z" fill="#E8263C" stroke="#8a1424" stroke-width="0.8" stroke-linejoin="round"/><path d="M-7-6C-6-8-3.5-8-2.5-6" fill="none" stroke="#ffffffaa" stroke-width="2" stroke-linecap="round"/></svg>"##.into()),
        ("couronne".into(), r##"<svg class="couronne" viewBox="-12 -12 24 24"><path d="M-10 7L-11-6L-5-1L0-9L5-1L11-6L10 7Z" fill="#FFD84A" stroke="#8a5a10" stroke-width="0.8" stroke-linejoin="round"/><path d="M-9 4H9" stroke="#E0962A" stroke-width="2"/><circle cy="-9" r="1.8" fill="#ff5a7a" stroke="#8a5a10" stroke-width="0.6"/></svg>"##.into()),
        ("how-drapeau".into(), ico(&[("M-7 10V-10", "#fff", w(2.6)), ("M-6-10H8L4-5L8 0H-6Z", "#FFD84A", N)])),
        ("how-orbe".into(), ico(&[("M0-9L7 0L0 9L-7 0Z", "#C49AFF", N), ("M0-5L3 0L0 5L-3 0Z", "#fff", N)])),
    ];
    // a kill's sign, by what did it (HOW)
    let blunt = burst(8, 11.0, 5.0);
    let how: [(&str, String); 11] = [
        ("cut", ico(&[("M-10 9C-6-3 1-9 10-10C5-5 0 1-2 10Z", "#E6EEF8", N)])),
        ("pierce", ico(&[("M-8 8L5-5", "#F4E9C8", w(3.0)), ("M10-10L1-8L8-1Z", "#F4E9C8", N)])),
        ("melt", ico(&[(FLAME, "#FF8A2A", N), ("M0 2C2 4 3 6 1 8C-1 9-3 7-2 5Z", "#FFE07A", N)])),
        ("freeze", ico(&[("M0-10V10M-8.7-5L8.7 5M-8.7 5L8.7-5", "#A8E6FF", w(3.2))])),
        ("shatter", ico(&[("M-10-3L-3-10L-1-1Z", "#CFF4FF", N), ("M2-9L10-5L3 0Z", "#CFF4FF", N), ("M-7 3L5 3L-1 10Z", "#CFF4FF", N)])),
        ("blunt", ico(&[(&blunt, "#FFD84A", N)])),
        ("lava", ico(&[(FLAME, "#FF5A1F", N), ("M-11 8H11", "#FF5A1F", w(3.0))])),
        ("fall", ico(&[("M-3-10H3V0H8L0 10L-8 0H-3Z", "#C9B8FF", N)])),
        ("water", ico(&[("M0-10C4-4 8 0 8 4A8 8 0 0 1-8 4C-8 0-4-4 0-10Z", "#7FC8F0", N)])),
        ("icicle", ico(&[("M-8-10H8L3-1L0 11L-3-1Z", "#CFF4FF", N)])),
        ("self", ico(&[("M0-10A8.5 8.5 0 0 1 8.5-1.5V3.5H4.5V9H-4.5V3.5H-8.5V-1.5A8.5 8.5 0 0 1 0-10Z", "#ECE4F4", N), ("M-3.2-2.5h0.1M3.2-2.5h0.1", INK, w(3.4))])), // a suicide: a skull
    ];
    v.extend(how.into_iter().map(|(k, s)| (format!("how-{k}"), s)));
    // each species' action on its button (DO_ICON)
    let e: [(&str, String); 8] = [
        ("morse", ico(&[("M-4-5A7 7 0 0 1-4 5M1-8A11 11 0 0 1 1 8M6-10A14 14 0 0 1 6 10", "#fff", w(2.6)), ("M-9 0H-8", "#fff", w(4.0))])),
        ("manchot", ico(&[("M-10-5H-1M-10 0H3M-10 5H-1", "#fff", w(2.6)), ("M2-8L10 0L2 8Z", "#fff", N)])),
        ("fennec", ico(&[("M-10 4C-10 0-5-1 0-1C5-1 10 0 10 4C10 8 5 9 0 9C-5 9-10 8-10 4Z", "#3a2410", N), ("M-4-3L-7-9M3-3L6-10M0-4V-10", "#fff", w(2.4))])),
        ("varan", ico(&[(FLAME, "#FF8A2A", N), ("M0 2C2 4 3 6 1 8C-1 9-3 7-2 5Z", "#FFE07A", N)])),
        ("bouquetin", ico(&[("M-2 8C-11 6-11-6-4-10M2 8C11 6 11-6 4-10", "#fff", w(3.0))])),
        ("chouette", ico(&[("M-10-5H3A3.5 3.5 0 1 0-0.5-8.5M-10 0H6A3.5 3.5 0 1 1 2.5 3.5M-10 5H-1", "#fff", w(2.6))])),
        ("grenouille", ico(&[("M-10 0H3A4.5 4.5 0 1 1 3 9", "#FF7AA8", w(3.4))])),
        ("lapin", ico(&[("M-11 9C-9-1 9-1 11 9Z", "#9a6a3a", N), ("M0-11V-2M-4-6L0-2L4-6", "#fff", w(2.6))])),
    ];
    v.extend(e.into_iter().map(|(k, s)| (format!("e-{k}"), s)));
    // the R weapons' icons (ICO2), by the weapon's number
    let r = [
        ico(&[("M-5-6A5 5 0 1 0 5-6A5 5 0 1 0-5-6M-4 0H4L6 10H-6Z", "#E0C090", N), ("M-3.5-8L-1.5-6M-1.5-8L-3.5-6M1.5-8L3.5-6M3.5-8L1.5-6", "#3a2418", w(0.6)), ("M3 3L10-6", "#fff", w(1.4))]),
        ico(&[("M-9 9C-11 2-5-3 0 1C1-5 7-8 9-3C11 3 5 6 2 4C3 8-2 10-9 9Z", "#C8642A", N)]),
        ico(&[("M-9 0C-9-7 9-7 9 0Z", "#D8687A", N), ("M-9 3C-9 9 9 9 9 3Z", "#D8687A", N), ("M-4.5 0L-4 8M4.5 0L4 8", "#F2E8D0", w(1.6))]),
        ico(&[("M0 10C-7 10-7 1-4-2C-6-9 6-9 4-2C7 1 7 10 0 10Z", "#A0A6AE", N), ("M-4-2C-6-9 6-9 4-2C2-3-2-3-4-2Z", "#2A2A34", N), ("M-1.8-5.5L-1.8-5.4M1.8-5.5L1.8-5.4", "#fff", w(1.2))]),
        ico(&[("M-3 10V-6C-3-10 3-10 3-6V10Z", "#6E9E44", N), ("M-3 2H-7V-5M3 0H7V-7", "#6E9E44", w(2.4)), ("M-1.4-5V-4.6M1.4-5V-4.6", "#1E1A24", w(0.9))]),
        ico(&[("M0-11V11", "#B8BCC4", w(1.2)), ("M-3.5-6C-1-8 1-8 3.5-6V3C1 5-1 5-3.5 3Z", "#C8783A", N), ("M-8 11C-7 6-3 9-1 5C1 9 5 6 8 11Z", "#FF6A1A", N)]),
        ico(&[("M-10 5L9-1V6L-10 10Z", "#E0A838", N), ("M-10 5L-2-8L9-1Z", "#F0C24A", N), ("M-2-1L-2-.9M2.5 2L2.5 2.1", "#C89A30", w(2.0))]),
        ico(&[("M9-10C2-10-6-2-7 8C-2 4 6-2 9-10Z", "#C8A070", N), ("M9-10L-8 10", "#F4F0E4", w(0.9)), ("M-8 10L-10 12", "#B0182A", w(1.6))]),
    ];
    v.extend(r.into_iter().enumerate().map(|(i, s)| (format!("r-{i}"), s)));
    // the maps' marks (vignette.js world(), sites(), gem(), maps()), white where the HUD tints them: the walker's arrow, a monument (octagon and little flag),
    // the orb, a boon (diamond), the pointer toward one off the close map
    let d = format!(r#"stroke="{INK}" stroke-linejoin="round""#);
    let oct = (0..8).map(|i| { let a = ((i as f64 + 0.5) * std::f64::consts::PI) / 4.0; format!("{},{}", fix(a.cos() * 40.0, 2), fix(a.sin() * 40.0, 2)) }).collect::<Vec<_>>().join(" ");
    v.extend([
        ("fleche", format!(r##"<svg viewBox="-26 -28 52 52"><path d="M0-22L15 15L0 7L-15 15Z" {d} stroke-width="7"/><path d="M0-22L15 15L0 7L-15 15Z" stroke="#fff" stroke-width="3.5" stroke-linejoin="round" fill="#FFE040"/></svg>"##)),
        ("site", format!(r##"<svg viewBox="-48 -48 96 96"><polygon points="{oct}" fill="#fff" {d} stroke-width="6"/><rect x="-6" y="-22" width="12" height="44" fill="{INK}"/><path d="M0-22L22-12L0-2Z" fill="{INK}"/></svg>"##)),
        ("octo", format!(r##"<svg viewBox="-48 -48 96 96"><polygon points="{oct}" fill="#fff" {d} stroke-width="4"/></svg>"##)),
        ("orbe", format!(r##"<svg viewBox="-12 -12 24 24"><path d="M0-10L7.5 0L0 10L-7.5 0Z" fill="#d8b4ff" {d} stroke-width="1.5"/></svg>"##)),
        ("losange", format!(r##"<svg viewBox="-12 -14 24 28"><path d="M0-12L10 0L0 12L-10 0Z" fill="#fff" {d} stroke-width="1.5"/></svg>"##)),
        ("pointe", r##"<svg viewBox="0 -10 14 20"><path d="M14 0L0 -8L0 8Z" fill="#fff"/></svg>"##.into()),
    ].map(|(k, s)| (format!("carte-{k}"), s)));
    let mut v: Vec<(String, String, u32)> = v.into_iter().map(|(k, s)| (k, s, 96)).collect();
    v.extend(voeux().into_iter().map(|(k, s)| (format!("voeu-{k}"), s, 192)));
    v
}

/// a closed wobbly curve through n points, smoothed by midpoints (the intro's wishes, hand-drawn: nothing ruled)
fn blob(cx: f64, cy: f64, r: f64, seed: f64, amp: f64, n: usize) -> String {
    let p: Vec<[f64; 2]> = (0..n).map(|i| { let a = (i as f64 / n as f64) * std::f64::consts::PI * 2.0 + seed; let k = 1.0 + amp * (seed * 7.3 + i as f64 * 2.17).sin() + amp * 0.6 * (seed * 3.1 + i as f64 * 3.7).cos(); [cx + a.cos() * r * k, cy + a.sin() * r * k] }).collect();
    let m = |a: [f64; 2], b: [f64; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let f = |q: [f64; 2]| format!("{} {}", fix(q[0], 1), fix(q[1], 1));
    let mut s = format!("M{}", f(m(p[n - 1], p[0])));
    for i in 0..n { s += &format!("Q{} {}", f(p[i]), f(m(p[i], p[(i + 1) % n]))); }
    s + "Z"
}
/// the intro's wishes (lot 4e): the world as each team wants it, 192 px
fn voeux() -> [(&'static str, String); 4] {
    const INK4: &str = r##"stroke="#2a1a30" stroke-width="4" stroke-linejoin="round" stroke-linecap="round""##;
    let globe = |fill: &str, terre: &str| format!(r#"<path d="{}" fill="{fill}" {INK4}/><path d="{}" fill="{terre}"/><path d="{}" fill="{terre}"/><path d="{}" fill="{terre}"/>"#,
        blob(0.0, 4.0, 38.0, 0.4, 0.06, 11), blob(-12.0, -4.0, 12.0, 1.3, 0.25, 7), blob(14.0, 16.0, 10.0, 2.2, 0.3, 7), blob(-6.0, 24.0, 6.0, 3.1, 0.3, 6));
    let flies: String = [(-30, -36, -20), (24, -40, 15), (42, 2, 40), (-44, 12, -8), (8, -50, 5), (-10, 44, 30)].map(|(x, y, r)| format!(r##"<g transform="translate({x} {y}) rotate({r})"><ellipse cx="-5" cy="-6" rx="6" ry="3.6" transform="rotate(-30 -5 -6)" fill="#ffffffd0" stroke="#2a1a30" stroke-width="2"/><ellipse cx="5" cy="-6" rx="6" ry="3.6" transform="rotate(30 5 -6)" fill="#ffffffd0" stroke="#2a1a30" stroke-width="2"/><ellipse cx="0" cy="0" rx="5" ry="6.5" fill="#241a2c"/><circle cx="-2" cy="-4" r="1.6" fill="#ff5050"/><circle cx="2" cy="-4" r="1.6" fill="#ff5050"/></g>"##)).concat();
    [
        ("froid", format!(r##"<svg viewBox="-60 -60 120 120">{}<path d="M-36-6Q-30-30 0-34Q30-33 37-8L31-6L28 9L24-4L15-3L11 15L7-2L-3-2L-7 11L-11-3L-20-4L-24 7L-27-5Z" fill="#f4fbff" {INK4}/><g fill="none" stroke-linecap="round"><path d="M38-44L50-30M52-46L37-29M36-37L54-38" stroke="#2a1a30" stroke-width="8"/><path d="M38-44L50-30M52-46L37-29M36-37L54-38" stroke="#fff" stroke-width="3.5"/></g></svg>"##, globe("#9fd6ff", "#d8f1ff"))),
        ("desert", format!(r##"<svg viewBox="-60 -60 120 120">{}<g fill="none" stroke="#5a2a14" stroke-width="5" stroke-linecap="round"><path d="M-24 8L8-22"/><path d="M-16 24L22-14"/><path d="M0 34L30 4"/></g><path d="M-14-30Q-24-44-10-56Q-12-44-2-42Q0-52 8-58Q6-44 16-36Q22-42 20-50Q32-38 18-28Z" fill="#ff6a2a" {INK4}/><path d="M-6-32Q-10-40-2-46Q2-38 8-40Q10-34 6-30Z" fill="#ffd84a"/><path d="M34-24Q44-30 38-38Q46-44 40-52" fill="none" stroke="#ffffffb0" stroke-width="4" stroke-linecap="round"/></svg>"##, globe("#ffb25c", "#e07a3a"))),
        ("montagne", format!(r##"<svg viewBox="-60 -60 120 120">{}<path d="M-40-4Q-38-36-2-38Q34-38 40-6Q38 2 33 0Q31 14 25 13Q21 3 16 4Q14 22 6 21Q3 6-3 6Q-6 13-12 12Q-15 2-20 3Q-23 18-30 16Q-32 2-36 2Z" fill="#ffd84a" {INK4}/><g fill="#e0a820"><ellipse cx="-14" cy="-20" rx="6" ry="4.5" transform="rotate(-14 -14 -20)"/><ellipse cx="10" cy="-26" rx="4" ry="3"/><ellipse cx="20" cy="-10" rx="5.5" ry="4" transform="rotate(20 20 -10)"/><ellipse cx="-24" cy="-6" rx="3.5" ry="2.8"/></g><path d="M-30-30Q-14-46 8-44" fill="none" stroke="#fff6c0" stroke-width="3.5" stroke-linecap="round"/></svg>"##, globe("#7fc4ff", "#6cbf5a"))),
        ("campagne", format!(r##"<svg viewBox="-60 -60 120 120">{}{flies}<path d="M-30-24Q-20-10-34-2Q-42 4-36 10" fill="none" stroke="#2a1a3080" stroke-width="2" stroke-dasharray="2 4" stroke-linecap="round"/><path d="M24-30Q36-24 30-12Q26-4 38 0" fill="none" stroke="#2a1a3080" stroke-width="2" stroke-dasharray="2 4" stroke-linecap="round"/></svg>"##, globe("#8fd46a", "#5fa846"))),
    ]
}

/// an SVG drawn side px square, as the exporter's canvas did (the svg given that width and height)
fn dessin(svg: &str, side: u32) -> resvg::tiny_skia::Pixmap {
    let s = svg.replacen("<svg ", &format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{side}" height="{side}" "#), 1);
    let tree = resvg::usvg::Tree::from_str(&s, &resvg::usvg::Options::default()).unwrap_or_else(|e| panic!("svg : {e}\n{s}"));
    let mut pm = resvg::tiny_skia::Pixmap::new(side, side).unwrap();
    resvg::render(&tree, resvg::tiny_skia::Transform::default(), &mut pm.as_mut());
    pm
}

/// carte.js mapPicture(x0, z0, x1, ROUND): the map's ground, a pixel a cell then rounded (each pixel weighs the cells within 1.8 cells of it, a cone; the heaviest
/// colour wins and near the tie with the next one the two blend), RGBA, (side·ROUND)² pixels. The JS's arithmetic kept: Float32Array weights, Uint8ClampedArray sums.
fn sol(carte: &Carte, x0: f64, z0: f64, x1: f64, round: usize) -> (usize, Vec<u8>) {
    let side = ((x1 - x0) / 2.0).round() as usize;
    let lay: Vec<i32> = (0..side * side).map(|o| { let (i, j) = (o % side, o / side); carte.cell_at(x0 + (i as f64 + 0.5) * 2.0, z0 + (j as f64 + 0.5) * 2.0).map_or(-1, |c| colour_of(c) as i32) }).collect();
    const E: i32 = 2;
    let r = 1.8;
    let p = side as i32 + 2 * E;
    let ids: Vec<i32> = (0..p * p).map(|o| { let (i, j) = (o % p, o / p); lay[((j - E).clamp(0, side as i32 - 1) as usize) * side + (i - E).clamp(0, side as i32 - 1) as usize] }).collect();
    let id = |i: i32, j: i32| ids[((j + E) * p + i + E) as usize];
    let flat: Vec<bool> = (0..side * side).map(|o| { let (i, j) = ((o % side) as i32, (o / side) as i32); let c = id(i, j); (-E..=E).all(|b| (-E..=E).all(|a| id(i + a, j + b) == c)) }).collect();
    let n = side * round;
    let mut px = vec![0u8; n * n * 4];
    let clamped = |v: f64| v.clamp(0.0, 255.0).round_ties_even() as u8; // Uint8ClampedArray's store
    let put = |px: &mut [u8], o: usize, c: i32, w: f64| { if c < 0 { return; } for (k, v) in [(c >> 16) & 255, (c >> 8) & 255, c & 255, 255].into_iter().enumerate() { px[o + k] = clamped(px[o + k] as f64 + v as f64 * w); } };
    let (mut cs, mut vs) = ([0i32; 25], [0f32; 25]);
    for y in 0..n { for x in 0..n {
        let (fx, fy) = ((x as f64 + 0.5) / round as f64 - 0.5, (y as f64 + 0.5) / round as f64 - 0.5);
        let (i0, j0) = (fx.round().clamp(0.0, side as f64 - 1.0) as i32, fy.round().clamp(0.0, side as f64 - 1.0) as i32); // Math.round: halves up, fx ≥ -0.5
        let o = (y * n + x) * 4;
        if flat[j0 as usize * side + i0 as usize] { put(&mut px, o, id(i0, j0), 1.0); continue; }
        let (mut m, mut sum) = (0usize, 0f64);
        for j in j0 - E..=j0 + E { for i in i0 - E..=i0 + E {
            let d2 = (i as f64 - fx).powi(2) + (j as f64 - fy).powi(2); if d2 >= r * r { continue; }
            let w = 1.0 - d2.sqrt() / r; let c = id(i, j); sum += w;
            let mut k = 0; while k < m && cs[k] != c { k += 1; }
            if k == m { cs[m] = c; vs[m] = w as f32; m += 1; } else { vs[k] = (vs[k] as f64 + w) as f32; }
        } }
        let (mut a, mut b) = (0usize, -1i32);
        for k in 1..m { if vs[k] > vs[a] { b = a as i32; a = k; } else if b < 0 || vs[k] > vs[b as usize] { b = k as i32; } }
        let t = if b < 0 { 1.0 } else { (0.5 + (0.5 * (vs[a] as f64 - vs[b as usize] as f64)) / (0.12 * sum)).min(1.0) };
        put(&mut px, o, cs[a], t); if b >= 0 { put(&mut px, o, cs[b as usize], 1.0 - t); }
    } }
    (n, px)
}

fn png(path: &str, side: usize, rgba: &[u8]) {
    let f = std::io::BufWriter::new(std::fs::File::create(path).unwrap_or_else(|e| panic!("{path} : {e}")));
    let mut e = png::Encoder::new(f, side as u32, side as u32);
    e.set_color(png::ColorType::Rgba); e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(rgba).unwrap();
}

/// every picture of assets/hud/ into <dir>/hud/
pub fn ecrire_icones(dir: &str) {
    let out = format!("{dir}/hud");
    std::fs::create_dir_all(&out).unwrap();
    for (k, s, side) in svgs() { let p = format!("{out}/{k}.png"); dessin(&s, side).save_png(&p).unwrap_or_else(|e| panic!("{p} : {e}")); }
    let (n, px) = sol(&Carte::new(), -165.0, -165.0, 165.0, 8); // as the game's: the box -165…165
    png(&format!("{out}/carte-sol.png"), n, &px);
    let art = concat!(env!("CARGO_MANIFEST_DIR"), "/art");
    for f in std::fs::read_dir(art).unwrap_or_else(|e| panic!("{art} : {e}")) {
        let f = f.unwrap().path();
        let Some((espece, sorte)) = f.file_stem().and_then(|s| s.to_str()).and_then(|s| s.rsplit_once('-')) else { continue };
        std::fs::copy(&f, format!("{out}/{sorte}-{espece}.png")).unwrap_or_else(|e| panic!("{f:?} : {e}"));
    }
}

#[cfg(test)]
mod tests {
    /// RGBA, premultiplied (what shows: a see-through pixel's colour does not count)
    fn lire(path: &std::path::Path) -> (u32, u32, Vec<u8>) {
        let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap_or_else(|e| panic!("{path:?} : {e}"))));
        d.set_transformations(png::Transformations::EXPAND);
        let mut r = d.read_info().unwrap();
        let mut b = vec![0; r.output_buffer_size().unwrap()];
        let i = r.next_frame(&mut b).unwrap();
        assert_eq!((i.color_type, i.bit_depth), (png::ColorType::Rgba, png::BitDepth::Eight), "{path:?}");
        b.truncate(i.buffer_size());
        for p in b.chunks_mut(4) { for k in 0..3 { p[k] = ((p[k] as u32 * p[3] as u32 + 127) / 255) as u8; } }
        (i.width, i.height, b)
    }

    /// every PNG the JS's exporter wrote (temoins/hud-js/) against ours: same size; the faces byte for byte, the ground exact, the icons within the antialiasing
    /// (Chrome's and resvg's edges differ): per image, the largest channel gap, the mean one, the share of pixels off by more than 8/255
    #[test]
    fn icones_comme_le_js() {
        let dir = std::env::temp_dir().join(format!("tohu-icones-{}", std::process::id()));
        super::ecrire_icones(dir.to_str().unwrap());
        let temoins = concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/hud-js");
        let mut noms: Vec<_> = std::fs::read_dir(temoins).unwrap().map(|f| f.unwrap().path()).collect();
        noms.sort();
        assert_eq!(noms.len(), 66);
        let mut pire = Vec::new();
        for js in noms {
            let nom = js.file_name().unwrap().to_str().unwrap().to_string();
            let rs = dir.join("hud").join(&nom);
            if nom.starts_with("tete-") || nom.starts_with("rire-") || nom.starts_with("pied-") { assert_eq!(std::fs::read(&js).unwrap(), std::fs::read(&rs).unwrap(), "{nom}"); continue; }
            let ((wa, ha, a), (wb, hb, b)) = (lire(&js), lire(&rs));
            assert_eq!((wa, ha), (wb, hb), "{nom}");
            let gaps: Vec<u8> = a.chunks(4).zip(b.chunks(4)).map(|(p, q)| (0..4).map(|k| p[k].abs_diff(q[k])).max().unwrap()).collect();
            let max = *gaps.iter().max().unwrap();
            let mean = a.iter().zip(&b).map(|(p, q)| p.abs_diff(*q) as f64).sum::<f64>() / a.len() as f64;
            let off = gaps.iter().filter(|&&g| g > 8).count() as f64 / gaps.len() as f64;
            println!("{nom:20} max {max:3}  moyenne {mean:6.3}  > 8/255 : {:5.2} %", off * 100.0);
            // the icons: Chrome's Skia covers an edge analytically, tiny-skia by supersampling, so edge pixels differ (up to 166/255 on a dot under a pixel)
            // while the inked area agrees within 0.5 %: bound the mean and the share, not the max
            let (max_ok, mean_ok, off_ok) = if nom == "carte-sol.png" { (0, 0.0, 0.0) } else { (255, 2.5, 0.12) };
            if max > max_ok || mean > mean_ok || off > off_ok { pire.push(format!("{nom} max {max} moyenne {mean:.3} > 8 : {:.2} %", off * 100.0)); }
        }
        assert!(pire.is_empty(), "{pire:?}");
    }
}
