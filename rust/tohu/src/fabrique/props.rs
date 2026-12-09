// kit.js's prop families (PROPS): each prop a few parts of one colour, merged from three's geometries (part, sleek) or melted from signed distances
// (soft, lisse.rs), drawn later by instancing; and the fallen leaves (litter). Checked against temoins/props.json (outils/exporter-props.mjs).
use super::batir::{instances, rough, solid};
use super::carte::{hash, shade};
use super::formes::{quat_from_unit_vectors, Forme, Mat4, Trace, P2, V3};
use super::kit::place;
use super::lisse::{self, Layer, Sdf};
use super::scene::{lin, paint, Materiau, Scene, Texture, DOUBLE};
use super::textures;
use std::collections::HashMap;
use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::rc::Rc;
use std::sync::OnceLock;

const TAU: f64 = PI * 2.0;
const PINK: u32 = 0xE8A0A0;
const TEAL: u32 = 0x2F8F8A;
const VIOLET: u32 = 0x6E5A8A;
const OLIVE: u32 = 0x6E7A30;
const WOOD: u32 = 0x7A4A2A;
const CREAM: u32 = 0xF2E8D8;

/// a part's material overrides, as the JS's `extra` (paint(0xffffff) changed by them): vertex colours, smooth shading (flatShading: false), a canvas map
/// ("sign" or "mat"), emissive (colour, intensity), roughness, alphaTest, the thin fog (thinFog: seen from far), noAO, the wind (1: sway)
#[derive(Clone, Debug, PartialEq)]
pub struct Extra { pub vcol: bool, pub smooth: bool, pub map: Option<&'static str>, pub emissive: Option<(u32, f64)>, pub rough: Option<f64>, pub alpha_test: f64, pub thin_fog: bool, pub no_ao: bool, pub vent: u8 }
const E: Extra = Extra { vcol: false, smooth: false, map: None, emissive: None, rough: None, alpha_test: 0.0, thin_fog: false, no_ao: false, vent: 0 };
/// a prop's part: its colour, its extra, its geometry
pub struct Part { pub colour: u32, pub extra: Extra, pub geo: Forme }

/// the part's material, as kit.build makes it: paint(white) with the extra applied (the colour goes on each instance, a little off)
/// shortcut: thin_fog is not carried (scene::Materiau has no field for it, nor monde.bin); add one when monde/ draws the far landmarks' fog
pub fn materiau(p: &Part) -> Materiau {
    let e = &p.extra;
    let (eh, ei) = e.emissive.unwrap_or((0, 1.0));
    let map = e.map.map(|m| Texture::new(Rc::new(if m == "sign" { textures::sign() } else { textures::mat() })));
    Materiau { vcol: e.vcol, flat: !e.smooth, map, emissive: lin(eh).map(|c| c * ei as f32), rough: e.rough.map_or(0.9, |r| r as f32), alpha_test: e.alpha_test as f32, no_ao: e.no_ao, vent: e.vent, own_fog: e.thin_fog, ..paint(0xffffff) }
}

// ---- the pieces
fn hk(k: usize, n: i32) -> f64 { hash(k as i32, n) }
fn c(rt: f64, rb: f64, h: f64, s: usize) -> Forme { Forme::cylinder(rt, rb, h, s, 1, false, 0.0, TAU) }
fn b(w: f64, h: f64, d: f64) -> Forme { Forme::rounded_box(w, h, d, 2, w.min(h).min(d) * 0.25) } // every edge rounded, a quarter of the thinnest side
fn ball(r: f64, d: usize) -> Forme { Forme::icosahedron(r, d) }
fn torus(r: f64, t: f64, rad: usize, tub: usize) -> Forme { Forme::torus(r, t, rad, tub, TAU) }
fn lathe(pts: &[P2], s: usize) -> Forme { Forme::lathe(pts, s, 0.0, TAU) }
// a stick from a to b, r0 thick at a
fn limb(a: V3, e: V3, r0: f64, r1: f64) -> Forme {
    let d = [e[0] - a[0], e[1] - a[1], e[2] - a[2]];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let s = 1.0 / if l == 0.0 { 1.0 } else { l };
    c(r1, r0, l, 7).translate(0.0, l / 2.0, 0.0).apply_quaternion(quat_from_unit_vectors([0.0, 1.0, 0.0], [d[0] * s, d[1] * s, d[2] * s])).translate(a[0], a[1], a[2])
}
fn chain(pts: &[V3], r0: f64, r1: f64) -> Vec<Forme> {
    let n = (pts.len() - 1) as f64;
    (1..pts.len()).map(|q| { let k = (q - 1) as f64; limb(pts[q - 1], pts[q], r0 + ((r1 - r0) * k) / n, r0 + ((r1 - r0) * (k + 1.0)) / n) }).collect()
}
fn merged(pieces: &[Forme]) -> Forme { Forme::merge_geometries(&pieces.iter().map(solid).collect::<Vec<_>>(), false) }
fn smooth(g: &Forme) -> Forme { let mut g = solid(g).merge_vertices(1e-3); g.compute_vertex_normals(); g } // one normal a corner: shaded round
fn part(colour: u32, pieces: Vec<Forme>, extra: Extra) -> Part { // a textured part is one piece and keeps its uv
    let geo = if extra.map.is_some() { pieces.into_iter().next().unwrap() } else { merged(&pieces) };
    Part { colour, extra, geo }
}
fn sleek(colour: u32, pieces: Vec<Forme>, extra: Extra) -> Part {
    let mut g = merged(&pieces);
    g.nor.clear();
    let mut g = g.merge_vertices(1e-4);
    g.compute_vertex_normals();
    Part { colour, extra: Extra { smooth: true, ..extra }, geo: g }
}
fn soft(layers: Vec<Layer>, h: f64, most: f64, extra: Extra) -> Part { Part { colour: 0xFFFFFF, extra: Extra { vcol: true, smooth: true, ..extra }, geo: lisse::bake(&layers, h, most) } }
// a pleated tier: a cone drooping at its rim, its radius waving round it in nine folds
fn pleats(r: f64, h: f64, seed: f64) -> Forme {
    let mut g = lathe(&[[0.0, 0.2], [r * 0.95, -0.05], [r, 0.05], [r * 0.6, h * 0.45], [r * 0.2, h * 0.85], [0.0, h]], 27);
    for p in &mut g.pos {
        let (x, z) = (p[0] as f64, p[2] as f64);
        let f = 1.0 + 0.13 * (z.atan2(x) * 9.0 + seed).cos() * (lisse::hypot(&[x, z]) / r).min(1.0);
        (p[0], p[2]) = ((x * f) as f32, (z * f) as f32);
    }
    g
}

// ---- the layers (lisse)
// balls melted together: [x, y, z, r, sy = 1, sz = 1]
fn blobs(list: &[&[f64]], col: u32, k: f64) -> Vec<Layer> {
    list.iter().map(|p| { let g = |i: usize| p.get(i).copied().unwrap_or(1.0); Layer::new(lisse::ell([p[0], p[1], p[2]], [p[3], p[3] * g(4), p[3] * g(5)]), col).k(k) }).collect()
}
// a crown: a core, lobes round its skin from bottom to top, one shade darker by turns
fn lobes(c: V3, r: V3, n: usize, lr: f64, col: u32, seed: i32, k: f64) -> Vec<Layer> {
    let mut v = vec![Layer::new(lisse::ell(c, r), col)];
    v.extend((0..n).map(|i| {
        let a = i as f64 * 2.4 + hk(i, seed) * 0.8;
        let t = 0.15 + 0.7 * ((i as f64 + 0.5) / n as f64);
        let y = c[1] + r[1] * (1.6 * t - 0.75);
        let q = (y - c[1]) / r[1];
        let w = (1.0 - q * q).max(0.0).sqrt();
        let s = lr * (0.8 + 0.4 * hk(i, seed + 1));
        Layer::new(lisse::ball([c[0] + a.cos() * r[0] * w * 0.85, y, c[2] + a.sin() * r[2] * w * 0.85], s), shade(col, if i % 2 == 1 { -0.1 } else { 0.06 })).k(k)
    }));
    v
}
fn sun(y: f64, c: u32, fade: f64) -> Layer { Layer::paint(move |_, yy, _| y - yy, c, fade) } // a crown's top paler, from y up over fade metres
fn flowers(at: Vec<V3>, c: u32, r: f64) -> Vec<Layer> { at.into_iter().map(|p| Layer::new(lisse::ball(p, r), c).k(r * 0.3)).collect() }
fn cut(f: Sdf, x: f64) -> Sdf { let (g, b) = (f.f, f.b); Sdf { f: Box::new(move |px, py, pz| g(px, py, pz).max(px.abs() - x)), b } } // a log's ends cut flat at ±x
// a palm's trunk: n ringed segments, each fat at its foot, bending by bend a segment, drifting by drift·k² in x
fn ringed(n: usize, c: u32, rb: f64, rt: f64, bend: f64, drift: f64) -> Vec<Layer> {
    (0..n).map(|k| {
        let kf = k as f64;
        let u = [(bend * kf).sin() * 0.36, (bend * kf).cos() * 0.36];
        let m = [drift * kf * kf, 0.36 + kf * 0.66];
        Layer::new(lisse::cone([m[0] - u[0], m[1] - u[1], 0.0], [m[0] + u[0], m[1] + u[1], 0.0], rb - kf * 0.008, rt - kf * 0.008), c).k(0.02)
    }).collect()
}
// the bulb tree's branches: an elbow, a tip
fn bloom() -> Vec<[V3; 2]> {
    (0..7).map(|k| {
        let a = k as f64 * 0.9 + hk(k, 110) * 0.5;
        let r = 0.7 + hk(k, 111) * 0.6;
        [[a.cos() * r * 0.55, 2.9 + hk(k, 112) * 0.5, a.sin() * r * 0.55], [a.cos() * r, 3.4 + hk(k, 113) * 0.7, a.sin() * r]]
    }).collect()
}

// ---- the cottage's shapes
fn round_rect(w: f64, d: f64, r: f64) -> Trace {
    let (x, y, mut s) = (w / 2.0, d / 2.0, Trace::default());
    s.move_to(-x + r, -y).line_to(x - r, -y).quadratic_curve_to(x, -y, x, -y + r).line_to(x, y - r).quadratic_curve_to(x, y, x - r, y)
        .line_to(-x + r, y).quadratic_curve_to(-x, y, -x, y - r).line_to(-x, -y + r).quadratic_curve_to(-x, -y, -x + r, -y);
    s
}
fn swell(t: f64) -> f64 { 1.0 - 0.05 * t + 0.03 * (PI * t).sin() }
fn bulge(mut g: Forme, h: f64) -> Forme {
    for p in &mut g.pos { let s = swell(p[1] as f64 / h); (p[0], p[2]) = ((p[0] as f64 * s) as f32, (p[2] as f64 * s) as f32); }
    g.compute_vertex_normals();
    g
}
fn thatch_y(u: f64) -> f64 { 3.5 + 3.4 * (1.0 - (u.abs() / 3.4).powf(1.3)) }
fn thatch() -> Trace {
    let us: Vec<f64> = (0..17).map(|k| -3.4 + k as f64 * 0.425).collect();
    let mut s = Trace::default();
    s.move_to(-3.4, thatch_y(-3.4));
    for &u in &us[1..] { s.line_to(u, thatch_y(u)); }
    s.quadratic_curve_to(3.7, 3.1, 3.3, thatch_y(3.3) - 0.6);
    for &u in us[1..16].iter().rev().chain([-3.3].iter()) { s.line_to(u, thatch_y(u) - 0.6); }
    s.quadratic_curve_to(-3.7, 3.1, -3.4, thatch_y(-3.4));
    s
}
fn gable(w: f64, len: f64) -> Forme {
    let mut p = vec![[-w / 2.0, 4.2], [w / 2.0, 4.2]];
    p.extend((0..9).map(|k| w / 2.0 - (k as f64 * w) / 8.0).map(|u| [u, thatch_y(u) - 0.65]));
    Forme::extrude(&Trace::from_points(&p), len, 1, 12, None).translate(0.0, 0.0, -len / 2.0).rotate_y(PI / 2.0)
}
// the obelisk's carvings on its four faces: six rows of a disc, a diamond, a bar, an eye, gold and teal by turns; a frieze of dots at the foot and under the collar
fn glyphs(odd: usize) -> Vec<Forme> {
    (0..4usize).flat_map(|f| {
        let face = |y: f64| (0.4 - (0.14 * (y - 0.4)) / 3.0) * FRAC_1_SQRT_2 + 0.012;
        let on = move |g: Forme, x: f64, y: f64| g.translate(x, y, face(y)).rotate_y((f as f64 * PI) / 2.0);
        let rows = [0.85, 1.12, 1.39, 1.66, 1.93, 2.2].into_iter().enumerate().map(|(k, y)| (y, k + f)).filter(|&(_, n)| n % 2 == odd).map(move |(y, n)| on(match n % 4 {
            0 => c(0.06, 0.06, 0.03, 8).rotate_x(PI / 2.0), 1 => b(0.12, 0.12, 0.03).rotate_z(PI / 4.0), 2 => b(0.2, 0.045, 0.03), _ => b(0.17, 0.075, 0.03),
        }, 0.0, y));
        let dots = [(0.7, 1), (3.08, 0)].into_iter().filter(|&(_, k)| k == odd).flat_map(move |(y, _)| [-0.1, 0.0, 0.1].map(|x| on(c(0.028, 0.028, 0.03, 6).rotate_x(PI / 2.0), x, y)));
        rows.chain(dots).collect::<Vec<_>>()
    }).collect()
}
fn ext(emissive: u32, i: f64) -> Extra { Extra { emissive: Some((emissive, i)), ..E } }
// the palm's fronds, in two pieces each: dead or alive
fn fronds(n: usize, g: usize, a: [f64; 9], b: [f64; 9], turn: (f64, i32, f64), at: (f64, f64)) -> Vec<Forme> {
    (0..n).map(|k| k * 2 + g).map(|k| {
        let piece = |p: [f64; 9]| c(p[0], p[1], p[2], 4).rotate_z(-PI / 2.0).scale(1.0, 0.2, 1.0).rotate_z(p[3]).translate(p[4], p[5], p[6]);
        merged(&[piece(a), piece(b)]).rotate_y(k as f64 * turn.0 + hk(k, turn.1) * turn.2).translate(at.0, at.1, 0.0)
    }).collect()
}

/// the prop families by name, built once (PROPS, PROPS.landmark, PROPS.giant, the swaying crowns)
pub fn props() -> &'static HashMap<&'static str, Vec<Part>> {
    static P: OnceLock<HashMap<&'static str, Vec<Part>>> = OnceLock::new();
    P.get_or_init(build)
}

fn build() -> HashMap<&'static str, Vec<Part>> {
    let mut p: HashMap<&'static str, Vec<Part>> = HashMap::new();
    let sm = Extra { smooth: true, ..E };
    p.insert("lamp", vec![
        part(VIOLET, vec![c(0.05, 0.08, 3.4, 6).translate(0.0, 1.9, 0.0), c(0.16, 0.22, 0.35, 6).translate(0.0, 0.17, 0.0), c(0.12, 0.05, 0.16, 6).translate(0.0, 3.66, 0.0)], E),
        part(CREAM, vec![Forme::sphere(0.2, 8, 6, 0.0, TAU, 0.0, PI).scale(1.0, 1.45, 1.0).translate(0.0, 4.0, 0.0)], ext(0xFFE6B0, 0.45)),
    ]);
    p.insert("bench", vec![part(VIOLET, vec![b(1.8, 0.1, 0.46).translate(0.0, 0.46, 0.0), b(1.8, 0.36, 0.08).rotate_x(-0.2).translate(0.0, 0.8, 0.24), b(0.12, 0.46, 0.42).translate(-0.7, 0.23, 0.0), b(0.12, 0.46, 0.42).translate(0.7, 0.23, 0.0)], E)]);
    p.insert("barrel", vec![
        part(WOOD, vec![c(0.3, 0.26, 0.75, 10).translate(0.0, 0.375, 0.0)], E),
        part(0x3E2A1E, vec![c(0.31, 0.3, 0.06, 10).translate(0.0, 0.18, 0.0), c(0.31, 0.31, 0.06, 10).translate(0.0, 0.6, 0.0)], E),
        soft([blobs(&[&[0.0, 0.98, 0.0, 0.42, 0.85], &[0.18, 1.12, 0.12, 0.22], &[-0.2, 1.08, -0.1, 0.22]], 0x5E7A2E, 0.1),
            flowers([0.0f64, 1.3, 2.5, 3.8, 5.0].iter().enumerate().map(|(k, &a)| [a.cos() * 0.4, 1.02 + (k % 2) as f64 * 0.16, a.sin() * 0.4]).collect(), PINK, 0.07)].into_iter().flatten().collect(), 0.05, 500.0, E),
    ]);
    p.insert("rock", vec![part(0x8A8274, vec![rough(&Forme::dodecahedron(0.5, 0), 0.3, 5).scale(1.0, 0.6, 0.8).translate(0.0, 0.12, 0.0)], E)]);
    p.insert("pebble", vec![part(0x4A3A2E, vec![rough(&Forme::tetrahedron(0.08, 0), 0.05, 6).translate(0.0, 0.02, 0.0)], E)]);
    p.insert("bush", vec![soft([lobes([0.0, 0.25, 0.0], [0.45, 0.35, 0.45], 6, 0.24, OLIVE, 7, 0.08), vec![sun(0.4, shade(OLIVE, 0.25), 0.5)]].into_iter().flatten().collect(), 0.05, 450.0, E)]);
    p.insert("shrub", vec![soft([lobes([0.0, 1.05, 0.0], [0.62, 0.95, 0.62], 9, 0.36, 0x55662A, 8, 0.12), vec![sun(1.5, 0x7A8A3A, 0.9)]].into_iter().flatten().collect(), 0.07, 700.0, E)]);
    p.insert("tuft", vec![sleek(0x7A8A36, [0.0, 2.1, 4.2].map(|a| c(0.0, 0.035, 0.38, 3).translate(0.0, 0.19, 0.0).rotate_z(0.3).rotate_y(a)).to_vec(), E)]);
    p.insert("tree", vec![soft([
        [([0.0, 0.0, 0.0], [0.0, 0.5, 0.0], 0.2, 0.12), ([0.0, 0.5, 0.0], [0.0, 1.6, 0.03], 0.12, 0.1), ([0.0, 1.6, 0.03], [0.0, 2.6, 0.0], 0.1, 0.17)].map(|(a, e, r0, r1)| Layer::new(lisse::cone(a, e, r0, r1), 0x5A3E2A).k(0.06).fine(0.05)).into(),
        lobes([0.0, 3.95, 0.0], [0.75, 1.35, 0.75], 11, 0.42, 0x6E7A2E, 9, 0.12), vec![sun(4.6, 0x8A9640, 1.2)],
    ].into_iter().flatten().collect(), 0.1, 900.0, E)]);
    p.insert("pine", vec![
        sleek(0x5A3E2A, vec![c(0.1, 0.15, 1.4, 9).translate(0.0, 0.7, 0.0)], E),
        Part { colour: 0x4A6E3E, extra: sm.clone(), geo: smooth(&Forme::merge_geometries(&(0..4).map(|k| pleats(1.3 - k as f64 * 0.26, 1.15, k as f64 * 0.7).translate(0.0, 1.1 + k as f64 * 0.78, 0.0)).collect::<Vec<_>>(), false)) },
    ]);
    p.insert("agave", vec![sleek(0x4E8A72, (0..9).map(|k| c(0.0, 0.09, 1.4 + hk(k, 2) * 0.9, 4).scale(1.0, 1.0, 0.4).translate(0.0, 0.8, 0.0).rotate_x(0.2 + hk(k, 3) * 0.5).rotate_y(k as f64 * 2.4)).collect(), E)]);
    p.insert("sign", vec![
        part(0x4A2E1E, [-0.62, 0.62].iter().flat_map(|&x| [b(0.12, 1.7, 0.12).translate(x, 0.85, 0.0), c(0.0, 0.09, 0.22, 4).translate(x, 1.81, 0.0)]).chain([b(1.36, 0.82, 0.07).translate(0.0, 1.25, 0.0)]).collect(), E),
        part(0xFFFFFF, vec![Forme::plane(1.2, 0.68, 1, 1).rotate_y(PI).translate(0.0, 1.25, -0.04)], Extra { map: Some("sign"), smooth: true, ..E }),
    ]);
    p.insert("post", vec![part(0x6A4A30, vec![rough(&b(0.13, 1.1, 0.13), 0.03, 12).translate(0.0, 0.55, 0.0), c(0.03, 0.08, 0.12, 5).translate(0.0, 1.14, 0.0)], E)]);
    p.insert("gatework", vec![
        part(VIOLET, [-3.45, 3.45].iter().flat_map(|&z| [b(0.08, 2.4, 0.5).translate(-0.77, 3.4, z), b(0.08, 2.4, 0.5).translate(0.77, 3.4, z), c(0.22, 0.5, 0.3, 4).rotate_y(PI / 4.0).translate(0.0, 7.55, z), c(0.0, 0.24, 0.6, 4).rotate_y(PI / 4.0).translate(0.0, 8.0, z)])
            .chain([-0.64, 0.64].map(|x| torus(0.5, 0.08, 6, 16).rotate_y(PI / 2.0).translate(x, 7.75, 0.0))).collect(), E),
        part(0xE0B050, [-3.45, 3.45].iter().flat_map(|&z| [-0.82, 0.82].into_iter().flat_map(move |x| [b(0.05, 0.36, 0.36).rotate_x(PI / 4.0).translate(x, 3.4, z), c(0.08, 0.08, 0.05, 8).rotate_z(PI / 2.0).translate(x, 2.55, z), c(0.08, 0.08, 0.05, 8).rotate_z(PI / 2.0).translate(x, 4.25, z)]))
            .chain([-3.45, 3.45].map(|z| ball(0.18, 1).translate(0.0, 8.4, z)))
            .chain([-0.62, 0.62].map(|x| c(0.4, 0.4, 0.06, 16).rotate_z(PI / 2.0).translate(x, 7.75, 0.0)))
            .chain([-0.72, 0.72].iter().flat_map(|&x| [-2.4, -1.6, -0.8, 0.0, 0.8, 1.6, 2.4].into_iter().enumerate().map(move |(k, z)| {
                let q = 0.11 + hk(k, if x > 0.0 { 301 } else { 302 }) * 0.07;
                b(0.04, q, q).rotate_x(PI / 4.0 + (hk(k, 303) - 0.5) * 0.5).translate(x, 6.8 + (hk(k, 304) - 0.5) * 0.06, z + (hk(k, 305) - 0.5) * 0.25)
            }))).collect(), E),
    ]);
    p.insert("step", vec![part(0xD8D2C4, vec![rough(&c(1.0, 1.0, 0.14, 14), 0.03, 11).scale(1.5, 1.0, 1.15).translate(0.0, 0.07, 0.0)], E)]);
    p.insert("log", vec![soft([
        vec![Layer::new(cut(lisse::cone([-1.2, 0.22, 0.0], [1.2, 0.22, 0.0], 0.24, 0.28), 1.2), 0x6A4A30), Layer::paint(|x, _, _| 1.18 - x, 0xB08A5A, 0.03)],
        blobs(&[&[-0.6, 0.42, 0.0, 0.42, 0.3, 0.6], &[0.15, 0.45, 0.03, 0.4, 0.3, 0.6], &[0.7, 0.42, -0.02, 0.3, 0.3, 0.6]], 0x5E7A2E, 0.1),
    ].into_iter().flatten().collect(), 0.04, 900.0, E)]);
    p.insert("table", vec![part(0x4A2E1E, vec![c(0.07, 0.1, 0.72, 6).translate(0.0, 0.36, 0.0), c(0.32, 0.36, 0.06, 8).translate(0.0, 0.03, 0.0)], E), part(0xE8DCC0, vec![c(0.6, 0.56, 0.08, 10).translate(0.0, 0.76, 0.0)], E)]);
    p.insert("stool", vec![part(WOOD, [c(0.2, 0.18, 0.08, 8).translate(0.0, 0.46, 0.0)].into_iter().chain([0.0, 2.1, 4.2].map(|a: f64| c(0.03, 0.04, 0.44, 4).translate(a.cos() * 0.12, 0.22, a.sin() * 0.12))).collect(), E)]);
    p.insert("pot", vec![
        part(0xC8643C, vec![lathe(&[[0.0, 0.0], [0.16, 0.0], [0.26, 0.22], [0.2, 0.44], [0.25, 0.5], [0.2, 0.5]], 9)], E),
        soft([blobs(&[&[0.0, 0.62, 0.0, 0.26, 0.8], &[0.12, 0.72, 0.08, 0.15], &[-0.1, 0.74, -0.06, 0.14]], 0x5E7A2E, 0.08), flowers([0.0, 2.0, 4.0].map(|a: f64| [a.cos() * 0.25, 0.7, a.sin() * 0.25]).to_vec(), PINK, 0.055)].into_iter().flatten().collect(), 0.035, 400.0, E),
    ]);
    p.insert("mast", vec![part(CREAM, vec![c(0.05, 0.08, 4.2, 6).translate(0.0, 2.1, 0.0)], E), part(VIOLET, vec![b(0.7, 0.4, 0.03).translate(0.37, 3.85, 0.0)], E)]);
    p.insert("fronds", vec![
        sleek(0x7A9A3A, [0, 2, 4].map(|k| c(0.0, 0.11, 1.6 + hk(k, 31) * 0.8, 4).scale(1.0, 1.0, 0.3).translate(0.0, 0.9, 0.0).rotate_x(0.15 + hk(k, 32) * 0.35).rotate_y(k as f64 * 1.05)).to_vec(), E),
        sleek(0x4E9A8A, [1, 3, 5].map(|k| c(0.0, 0.11, 1.3 + hk(k, 31) * 0.8, 4).scale(1.0, 1.0, 0.3).translate(0.0, 0.75, 0.0).rotate_x(0.2 + hk(k, 32) * 0.35).rotate_y(k as f64 * 1.05)).to_vec(), E),
        sleek(OLIVE, vec![ball(0.32, 1).scale(1.0, 0.6, 1.0)], E),
    ]);
    p.insert("fungus", vec![soft([Layer::new(lisse::cone([0.0, 0.0, 0.0], [0.0, 1.1, 0.0], 0.09, 0.06), 0xC8D8E0)].into_iter().chain((0..3).map(|k| {
        let kf = k as f64;
        Layer::new(lisse::cup([if k % 2 == 1 { 0.12 } else { -0.08 }, 0.29 + kf * 0.32, 0.0], 0.12, 0.38 - kf * 0.07, 0.34 - kf * 0.07, 0.04), 0x7EC8E0).k(0.02)
    })).collect(), 0.025, 900.0, E)]);
    p.insert("broom", vec![part(0xB08A5A, vec![c(0.025, 0.025, 1.4, 5).translate(0.0, 0.95, 0.0).rotate_x(-0.25)], E), part(0xD8B860, vec![c(0.04, 0.16, 0.4, 6).translate(0.0, 0.2, 0.0).rotate_x(-0.25)], E)]);
    p.insert("cart", vec![
        part(WOOD, vec![b(1.6, 0.1, 1.0).rotate_z(0.25).translate(0.0, 0.45, 0.0), b(1.6, 0.3, 0.08).rotate_z(0.25).translate(0.0, 0.6, 0.5), b(0.08, 0.1, 1.6).rotate_y(0.3).translate(1.3, 0.15, 0.2)], E),
        part(0x5A3E2A, vec![c(0.42, 0.42, 0.08, 9).rotate_x(PI / 2.0).translate(-0.3, 0.42, 0.56), c(0.42, 0.42, 0.08, 9).translate(0.9, 0.04, -0.9)], E),
    ]);
    p.insert("sill", vec![part(WOOD, vec![b(1.0, 0.08, 0.2)], E)]);
    p.insert("arch", vec![
        part(CREAM, vec![Forme::torus(0.72, 0.13, 4, 10, PI).scale(1.0, 1.0, 0.6)], E),
        part(PINK, vec![b(0.22, 0.22, 0.1).rotate_z(0.6).translate(-0.5, 0.5, -0.09)], E),
        part(TEAL, vec![b(0.26, 0.14, 0.1).translate(0.0, 0.72, -0.09)], E),
        part(VIOLET, vec![b(0.2, 0.2, 0.1).rotate_z(0.3).translate(0.5, 0.5, -0.09)], E),
    ]);
    p.insert("brow", vec![part(CREAM, vec![Forme::torus(0.5, 0.09, 4, 10, PI).scale(1.0, 1.0, 0.6)], E)]);
    p.insert("ring", vec![part(CREAM, vec![torus(0.5, 0.09, 4, 14).scale(1.0, 1.0, 0.6)], E)]);
    p.insert("planter", vec![
        part(WOOD, vec![b(1.0, 0.2, 0.26).translate(0.0, 0.1, 0.0)], E),
        soft([blobs(&[-0.3, 0.0, 0.3].map(|x| [x, 0.25, 0.0, 0.2, 0.67, 0.75]).iter().map(|v| v.as_slice()).collect::<Vec<_>>(), 0x5E7A2E, 0.06),
            flowers([-0.36, -0.12, 0.14, 0.38].iter().enumerate().map(|(k, &x)| [x, 0.3 + (k % 2) as f64 * 0.05, -0.15]).collect(), PINK, 0.05)].into_iter().flatten().collect(), 0.035, 450.0, E),
    ]);
    p.insert("ivy", vec![sleek(0x3E5A2A, vec![ball(0.17, 0).scale(1.0, 0.85, 0.35)], E)]);
    p.insert("ivy2", vec![sleek(0x5A7A30, vec![ball(0.15, 0).scale(1.0, 0.85, 0.35)], E)]);
    p.insert("mat", vec![part(0xFFFFFF, vec![Forme::plane(1.5, 1.05, 1, 1).rotate_x(-PI / 2.0)], Extra { map: Some("mat"), alpha_test: 0.5, smooth: true, ..E })]);
    // the desert's
    let mut palm = vec![soft(ringed(7, 0xA07850, 0.17, 0.12, 0.07, 0.035).into_iter().chain([0.0, 2.1, 4.2].map(|a: f64| Layer::new(lisse::ball([1.3 + a.cos() * 0.2, 4.45, a.sin() * 0.2], 0.13), 0x5A3E2A).k(0.03))).collect(), 0.05, 900.0, E)];
    palm.extend([0, 1].map(|g| sleek(if g == 1 { 0x4E8A3A } else { 0x7AA03A }, fronds(4, g, [0.15, 0.24, 1.3, 0.35, 0.6, 0.2, 0.0, 0.0, 0.0], [0.0, 0.15, 1.3, -0.6, 1.75, 0.02, 0.0, 0.0, 0.0], (0.785, 50, 0.4), (1.3, 4.6)), E)));
    p.insert("palm", palm);
    p.insert("sandbag", vec![part(0xB0A060, [[-0.75, 0.0], [0.0, 0.0], [0.75, 0.0], [-0.38, 1.0], [0.38, 1.0], [0.0, 2.0]].iter().enumerate().map(|(k, &[x, r])| rough(&b(0.72, 0.3, 0.46), 0.05, 30 + k as i32).translate(x, 0.15 + r * 0.27, 0.0)).collect(), E)]);
    p.insert("obelisk", vec![
        part(0x584266, vec![b(1.3, 0.22, 1.3).translate(0.0, 0.11, 0.0), b(1.0, 0.2, 1.0).translate(0.0, 0.3, 0.0)], E),
        part(0x6A5078, vec![c(0.26, 0.4, 3.0, 4).rotate_y(PI / 4.0).translate(0.0, 1.9, 0.0)], E),
        part(0xE0B050, [c(0.0, 0.3, 0.55, 4).rotate_y(PI / 4.0).translate(0.0, 3.67, 0.0)].into_iter()
            .chain([0.55, 2.3, 3.32].map(|y: f64| { let r = 0.4 - (0.14 * (y - 0.4)) / 3.0 + 0.03; c(r, r, 0.08, 4).rotate_y(PI / 4.0).translate(0.0, y, 0.0) })).chain(glyphs(0)).collect(), E),
        part(0x3A8A88, glyphs(1), E),
    ]);
    p.insert("boulder", vec![part(0x9A9488, vec![rough(&ball(0.6, 1), 0.12, 33).scale(1.0, 0.8, 0.92).translate(0.0, 0.4, 0.0)], E)]);
    // the dead and the ruined
    p.insert("deadtree", vec![
        soft([Layer::new(lisse::cup([0.0, -0.05, 0.0], 0.75, 0.62, 0.34, 0.1), 0x7A5A4E)].into_iter()
            .chain(lisse::chain(&[[0.0, 0.0, 0.0], [0.1, 1.6, 0.05], [0.05, 3.2, -0.1], [0.3, 4.8, 0.0], [0.4, 6.4, 0.1]], 0.4, 0.1).into_iter().map(|d| Layer::new(d, 0x7A5A4E).k(0.15)))
            .chain([0.0, 2.1, 4.2].map(|a: f64| Layer::new(lisse::cone([0.4, 6.3, 0.1], [0.4 + a.cos() * 0.14, 6.9 + hash(a as i32, 1) * 0.4, 0.1 + a.sin() * 0.14], 0.07, 0.012), 0x7A5A4E).k(0.03).fine(0.025))).collect(), 0.06, 900.0, E),
        sleek(0x6E5468, (0..6).flat_map(|k| {
            let kf = k as f64;
            let (y, a, l, rise) = (2.3 + kf * 0.7, kf * 2.4, 2.3 - kf * 0.25, 0.25 + hk(k, 67) * 0.7);
            let bb = [y * 0.05, y, 0.0];
            let e = [bb[0] + a.cos() * l, y + l * rise, a.sin() * l];
            let m: V3 = std::array::from_fn(|i| bb[i] + (e[i] - bb[i]) * 0.55);
            [limb(bb, e, 0.12 - kf * 0.012, 0.015), limb(m, [m[0] + (a + 0.9).cos() * 0.7, m[1] + 0.45, m[2] + (a + 0.9).sin() * 0.7], 0.045, 0.01)]
        }).collect(), E),
    ]);
    let mut deadpalm = vec![soft(ringed(6, 0x8C7660, 0.17, 0.12, 0.07, 0.035), 0.04, 800.0, E)];
    deadpalm.extend([0, 1].map(|g| sleek(if g == 1 { 0x7A5A36 } else { 0xA88450 }, fronds(3, g, [0.13, 0.2, 1.3, -0.7, 0.5, -0.42, 0.0, 0.0, 0.0], [0.0, 0.13, 1.3, -1.3, 1.17, -1.46, 0.0, 0.0, 0.0], (1.05, 51, 0.5), (0.9, 4.05)), E)));
    p.insert("deadpalm", deadpalm);
    p.insert("stump", vec![soft(ringed(3, 0x8C7660, 0.18, 0.15, 0.06, 0.03).into_iter().chain([0.0, 2.1, 4.2].map(|a: f64| Layer::new(lisse::cone([0.12 + a.cos() * 0.07, 2.0, a.sin() * 0.07], [0.12 + a.cos() * 0.05, 2.5 - hash(a as i32, 2) * 0.2, a.sin() * 0.05], 0.06, 0.012), 0x8C7660).k(0.04))).collect(), 0.03, 700.0, E)]);
    p.insert("branch", vec![sleek(0x5E4448, vec![limb([-1.2, 0.08, 0.0], [1.1, 0.12, 0.2], 0.09, 0.03), limb([0.1, 0.1, 0.08], [0.9, 0.15, 0.8], 0.04, 0.01), limb([-0.5, 0.09, 0.0], [-0.2, 0.5, -0.4], 0.04, 0.01)], E)]);
    p.insert("twig", vec![sleek(0x6A4A3A, (0..7).flat_map(|k| {
        let (a, t, l) = (k as f64 * 0.9 + hk(k, 52), 0.25 + hk(k, 53) * 0.3, 0.5 + hk(k, 54) * 0.3);
        let bb = [a.cos() * t * l, l, a.sin() * t * l];
        chain(&[[0.0, 0.0, 0.0], bb, [bb[0] * 1.8 + (a + 1.0).cos() * 0.15, l * 1.9, bb[2] * 1.8 + (a + 1.0).sin() * 0.15]], 0.035, 0.008)
    }).collect(), E)]);
    p.insert("slab", vec![part(0xB88A80, vec![rough(&b(1.9, 0.32, 1.3), 0.08, 34).rotate_z(0.08).translate(0.0, 0.12, 0.0), rough(&b(1.2, 0.28, 0.9), 0.07, 35).rotate_y(0.5).rotate_x(-0.12).translate(0.6, 0.36, 0.3), rough(&b(0.9, 0.24, 0.7), 0.06, 36).rotate_y(-0.4).translate(-0.9, 0.08, 0.6)], E)]); // the first slab (the town's) is overwritten in the JS's object too
    p.insert("rubble", vec![part(0xE6D4B4, (0..6).map(|k| rough(&b(0.35 + hk(k, 55) * 0.4, 0.2 + hk(k, 56) * 0.2, 0.3 + hk(k, 57) * 0.3), 0.05, 37 + k as i32).rotate_y(k as f64 * 1.3).rotate_z((hk(k, 58) - 0.5) * 0.6).translate((hk(k, 59) - 0.5) * 1.1, 0.1 + if k > 3 { 0.2 } else { 0.0 }, (hk(k, 60) - 0.5) * 1.1)).collect(), E)]);
    p.insert("whites", vec![part(0xECE8DE, (0..6).map(|k| rough(&Forme::dodecahedron(0.07 + hk(k, 61) * 0.08, 0), 0.03, 40 + k as i32).scale(1.0, 0.7, 1.0).translate((hk(k, 62) - 0.5) * 0.8, 0.04, (hk(k, 63) - 0.5) * 0.8)).collect(), E)]);
    p.insert("hexes", vec![part(0x5C5856, (0..4).map(|k| c(0.11 + hk(k, 64) * 0.06, 0.13 + hk(k, 64) * 0.06, 0.1, 6).translate((hk(k, 65) - 0.5) * 0.9, 0.04, (hk(k, 66) - 0.5) * 0.9)).collect(), E)]);
    p.insert("mushroom", vec![soft(lisse::chain(&[[0.0, 0.0, 0.0], [0.3, 0.8, 0.1], [-0.05, 1.6, 0.25], [0.25, 2.4, -0.05], [0.05, 3.1, 0.0]], 0.26, 0.16).into_iter().map(|d| Layer::new(d, 0x7A5440).k(0.12))
        .chain([Layer::new(lisse::ell([0.05, 3.15, 0.0], [1.32, 0.38, 1.32]), 0xC88CC0).k(0.12), Layer::new(lisse::ell([0.05, 3.5, 0.0], [1.5, 0.6, 1.5]), 0x8A5CA8).k(0.1)]).collect(), 0.08, 1100.0, E)]);
    p.insert("mine", vec![part(0x4A4C50, [ball(0.38, 1).translate(0.0, 0.22, 0.0)].into_iter().chain([[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0], [0.7, 0.7, 0.0], [-0.7, 0.7, 0.0], [0.0, 0.7, 0.7], [0.0, 0.7, -0.7]]
        .map(|[x, y, z]| limb([x * 0.3, 0.22 + y * 0.3, z * 0.3], [x * 0.55, 0.22 + y * 0.55, z * 0.55], 0.05, 0.02))).collect(), E)]);
    p.insert("cactus", vec![soft([Layer::new(lisse::cone([0.0, -0.1, 0.0], [0.0, 2.55, 0.0], 0.26, 0.22), 0x6E8E3E)].into_iter()
        .chain([[1.0, 1.1, 0.9], [-1.0, 1.5, 0.7]].into_iter().flat_map(|[s, y, h]| lisse::chain(&[[0.0, y - 0.1, 0.0], [s * 0.62, y, 0.0], [s * 0.62, y + h, 0.0]], 0.14, 0.13).into_iter().map(|d| Layer::new(d, 0x6E8E3E).k(0.1)))).collect(), 0.045, 800.0, E)]);
    p.insert("dome", vec![ // the clay cistern: the first dome (the town's) is overwritten in the JS's object too
        part(0xD8A878, vec![lathe(&[[0.0, 0.0], [1.2, 0.0], [1.25, 0.15], [1.2, 0.55], [0.95, 0.95], [0.55, 1.2], [0.0, 1.3]], 10)], E),
        part(0xF2ECE0, vec![torus(1.24, 0.12, 4, 12).rotate_x(PI / 2.0).translate(0.0, 0.12, 0.0), c(0.12, 0.16, 0.25, 6).translate(0.0, 1.38, 0.0)], E),
    ]);
    // the cold
    p.insert("fir", vec![soft([Layer::new(lisse::cone([0.0, 0.0, 0.0], [0.0, 0.6, 0.0], 0.16, 0.12), 0x5A4034)].into_iter()
        .chain((0..3).map(|k| Layer::new(lisse::cup([0.0, 0.41 + k as f64 * 0.7, 0.0], 0.24, 1.15 - k as f64 * 0.3, 0.32, 0.06), 0x3E5E52)))
        .chain((0..3).map(|k| Layer::new(lisse::cup([0.0, 0.58 + k as f64 * 0.7, 0.0], 0.95, 1.05 - k as f64 * 0.3, 0.15, 0.12), 0xEEF3F9).k(0.06)))
        .chain([Layer::new(lisse::ball([0.0, 2.6, 0.0], 0.22), 0xEEF3F9).k(0.1)]).collect(), 0.06, 1100.0, E)]);
    p.insert("stripetree", vec![soft([Layer::new(lisse::cone([0.0, 0.0, 0.0], [0.14, 3.36, 0.0], 0.21, 0.13), 0xD08AAA)].into_iter()
        .chain([1.0, 3.0, 5.0, 7.0].map(|k: f64| Layer::paint(move |_, y, _| (y - 0.21 - k * 0.42).abs() - 0.21, 0x5C4C8C, 0.04)))
        .chain([[0.0, 0.0], [0.5, 0.3], [-0.4, 0.5], [0.1, -0.5]].into_iter().enumerate().map(|(k, [x, z])| Layer::new(lisse::cone([0.16 + x * 0.3, 3.3, z * 0.3], [0.16 + x * 0.9, 4.1 + hk(k, 72) * 0.3, z * 0.9], 0.2, 0.26), 0xF0F3FA).k(0.1))).collect(), 0.05, 900.0, E)]);
    p.insert("bareshrub", vec![sleek(0xD8D4E6, (0..4).flat_map(|k| {
        let a = k as f64 * 1.57 + hk(k, 73);
        let bb = [a.cos() * 0.25, 0.55, a.sin() * 0.25];
        [limb([0.0, 0.0, 0.0], bb, 0.05, 0.03), limb(bb, [bb[0] * 2.2 + (a + 0.8).cos() * 0.2, 1.0, bb[2] * 2.2 + (a + 0.8).sin() * 0.2], 0.03, 0.01), limb(bb, [bb[0] * 1.6 + (a - 0.8).cos() * 0.25, 1.1, bb[2] * 1.6 + (a - 0.8).sin() * 0.25], 0.03, 0.01)]
    }).collect(), E)]);
    p.insert("budtree", vec![
        soft(lisse::chain(&[[0.0, 0.0, 0.0], [0.12, 0.8, 0.0], [-0.05, 1.5, 0.08], [0.06, 2.1, 0.0]], 0.12, 0.06).into_iter().map(|d| Layer::new(d, 0x9A7A4E).k(0.05))
            .chain((0..5).map(|k| Layer::new(lisse::ell([0.06 + (k as f64 * 1.26).cos() * 0.74, 2.6 + hk(k, 74) * 0.4, (k as f64 * 1.26).sin() * 0.74], [0.11, 0.165, 0.11]), 0x4E4658))).collect(), 0.04, 700.0, E),
        sleek(0x9A7A4E, (0..5).map(|k| limb([0.06, 2.0, 0.0], [0.06 + (k as f64 * 1.26).cos() * 0.7, 2.5 + hk(k, 74) * 0.4, (k as f64 * 1.26).sin() * 0.7], 0.05, 0.015)).collect(), E),
    ]);
    p.insert("pillar", vec![part(0x4C4A58, vec![rough(&c(0.42, 0.5, 2.2, 5), 0.12, 75).translate(0.0, 1.1, 0.0)], E), part(0xF2F5FA, vec![rough(&c(0.5, 0.46, 0.3, 5), 0.06, 76).translate(0.0, 2.32, 0.0)], E)]);
    p.insert("brownrock", vec![part(0x7A5A50, vec![rough(&Forme::dodecahedron(0.7, 0), 0.25, 77).scale(1.0, 0.8, 0.9).translate(0.0, 0.4, 0.0)], E), part(0xEEF2F8, vec![rough(&c(0.4, 0.5, 0.14, 6), 0.05, 78).translate(0.0, 0.95, 0.0)], E)]);
    p.insert("stripeboulder", vec![part(0x6A5486, vec![rough(&ball(0.7, 1), 0.1, 79).scale(1.0, 0.85, 1.0).translate(0.0, 0.5, 0.0)], E), part(0xC8A07A, [-0.2, 0.15].map(|y| torus(0.68, 0.05, 3, 14).rotate_x(PI / 2.0).translate(0.0, 0.5 + y, 0.0)).to_vec(), E)]);
    p.insert("snowman", vec![
        soft(vec![Layer::new(lisse::ball([0.0, 0.45, 0.0], 0.5), 0xF2F5FA), Layer::new(lisse::ball([0.0, 1.15, 0.0], 0.36), 0xF2F5FA).k(0.05), Layer::new(lisse::ball([0.0, 1.68, 0.0], 0.26), 0xF2F5FA).k(0.04)], 0.025, 3000.0, E),
        sleek(0xE07A2A, vec![c(0.0, 0.06, 0.4, 16).rotate_x(-PI / 2.0).translate(0.0, 1.68, -0.42)], E),
        sleek(0x2A2630, [[-0.09, 1.76, -0.23], [0.09, 1.76, -0.23], [0.0, 1.25, -0.35], [0.0, 1.08, -0.36], [0.0, 0.6, -0.48]].map(|[x, y, z]| ball(0.04, 2).translate(x, y, z)).to_vec(), E),
        sleek(0x6A4A3A, vec![limb([0.3, 1.2, 0.0], [0.85, 1.55, -0.05], 0.035, 0.015), limb([-0.3, 1.2, 0.0], [-0.8, 1.45, 0.1], 0.035, 0.015), limb([-0.6, 1.4, 0.05], [-0.72, 1.62, 0.05], 0.02, 0.01)], E),
        sleek(VIOLET, vec![torus(0.29, 0.075, 12, 40).rotate_x(PI / 2.0).translate(0.0, 1.45, 0.0), b(0.12, 0.4, 0.04).rotate_z(0.1).rotate_x(0.21).translate(0.18, 1.235, -0.34)], E),
    ]);
    let mut gantry: Vec<Forme> = [-4.0, 4.0].iter().flat_map(|&x| [[-0.3, -0.3], [0.3, -0.3], [0.3, 0.3], [-0.3, 0.3]].map(|[a, bz]| b(0.1, 4.3, 0.1).translate(x + a, 2.15, bz))).collect();
    gantry.extend([-4.0, 4.0].iter().flat_map(|&x| (0..6).flat_map(move |k| [-0.3, 0.3].map(|z| limb([x - 0.3, k as f64 * 0.7, z], [x + 0.3, k as f64 * 0.7 + 0.7, z], 0.03, 0.03)))));
    gantry.extend([3.6, 4.2].iter().flat_map(|&y| [-0.3, 0.3].map(|z| b(8.6, 0.1, 0.1).translate(0.0, y, z))));
    gantry.extend((0..12).flat_map(|k| [-0.3, 0.3].map(|z| limb([-3.7 + k as f64 * 0.62, 3.6, z], [-3.7 + (k + 1) as f64 * 0.62, 4.2, z], 0.03, 0.03))));
    p.insert("gantry", vec![part(0x353A78, gantry, E)]);
    p.insert("drum", vec![part(0x3A5AA8, vec![c(0.3, 0.3, 0.9, 10).translate(0.0, 0.45, 0.0)], E), part(0xE8ECF2, vec![c(0.31, 0.31, 0.12, 10).translate(0.0, 0.62, 0.0), c(0.28, 0.28, 0.03, 10).translate(0.0, 0.91, 0.0)], E)]);
    p.insert("crate", vec![part(0x4A4E6E, vec![b(0.9, 0.8, 0.9).translate(0.0, 0.4, 0.0)], E), part(0xC8CCD8, vec![b(0.94, 0.1, 0.94).translate(0.0, 0.72, 0.0), b(0.94, 0.1, 0.94).translate(0.0, 0.1, 0.0)], E)]);
    p.insert("domehut", vec![
        part(0xDCE0E8, vec![lathe(&[[0.0, 0.0], [1.3, 0.0], [1.3, 1.4], [1.15, 1.9], [0.75, 2.3], [0.0, 2.45]], 12)], E),
        part(0x9CA2B4, [0.5, 1.4].map(|y| torus(1.31, 0.05, 3, 16).rotate_x(PI / 2.0).translate(0.0, y, 0.0)).into_iter().chain((0..6).map(|k| b(0.1, 1.4, 0.06).translate(0.0, 0.7, -1.32).rotate_y(k as f64 * 1.047 + 0.5)))
            .chain([c(0.03, 0.04, 1.6, 4).translate(0.3, 3.0, 0.0), ball(0.08, 0).translate(0.3, 3.8, 0.0)]).collect(), E),
        part(0x2E3040, vec![b(0.8, 1.5, 0.1).translate(0.0, 0.75, -1.3)], E),
    ]);
    p.insert("hatch", vec![part(0x5A6070, vec![torus(0.75, 0.12, 5, 14).translate(0.0, 0.95, 0.0)], E), part(0x3A3E4C, vec![c(0.72, 0.72, 0.1, 14).rotate_x(PI / 2.0).translate(0.0, 0.95, -0.02)], E), part(0xC8A040, vec![torus(0.22, 0.04, 4, 8).translate(0.0, 0.95, -0.12)], E)]);
    p.insert("icicle", vec![part(0xCFE6F2, [[0.0, 0.55], [0.2, 0.35], [-0.18, 0.28]].iter().enumerate().map(|(k, &[x, h])| c(0.07, 0.0, h, 5).translate(x, -h / 2.0, (hk(k, 86) - 0.5) * 0.1)).collect(), Extra { rough: Some(0.3), ..E })]);
    p.insert("shard", vec![part(0xE4EEF8, [[0.0, 0.0, 2.4, 0.0], [0.5, 0.3, 1.6, 0.3], [-0.4, 0.2, 1.3, -0.35], [0.15, -0.45, 1.1, 0.2]].iter().enumerate().map(|(k, &[x, z, h, t])| rough(&c(0.05, 0.35, h, 4), 0.08, 83 + k as i32).rotate_z(t).rotate_x(z * 0.4).translate(x, h / 2.0 - 0.1, z)).collect(), E)]);
    p.insert("iceslab", vec![part(0xD8EEF6, vec![rough(&b(1.2, 0.2, 0.8), 0.08, 87).rotate_z(0.12).translate(0.0, 0.08, 0.0), rough(&b(0.7, 0.16, 0.5), 0.06, 88).rotate_y(0.7).rotate_x(-0.2).translate(0.5, 0.18, 0.3)], Extra { rough: Some(0.35), ..E })]);
    p.insert("dry", vec![sleek(0xC8A858, [0.0, 1.3, 2.5, 3.8, 5.0].map(|a| c(0.0, 0.03, 0.5, 3).translate(0.0, 0.25, 0.0).rotate_z(0.35).rotate_y(a)).to_vec(), E)]);
    p.insert("pad", vec![
        part(0xA89880, vec![rough(&c(1.6, 1.75, 0.12, 8), 0.03, 141).translate(0.0, 0.06, 0.0)], E),
        part(0xD8CCB4, [rough(&c(1.35, 1.45, 0.12, 8), 0.02, 142).translate(0.0, 0.16, 0.0)].into_iter().chain((0..4).map(|k| rough(&b(0.3, 0.3, 0.3), 0.04, 143 + k).translate(1.45, 0.2, 0.0).rotate_y(PI / 8.0 + (k as f64 * PI) / 2.0))).collect(), E),
        part(PINK, vec![c(1.05, 1.05, 0.06, 8).translate(0.0, 0.23, 0.0)], ext(PINK, 0.5)),
        part(CREAM, [0.15, -0.35].iter().flat_map(|&z| [b(0.7, 0.05, 0.2).rotate_y(0.7).translate(-0.24, 0.27, z), b(0.7, 0.05, 0.2).rotate_y(-0.7).translate(0.24, 0.27, z)]).collect(), E),
    ]);
    p.insert("landing", vec![
        part(0xD8CCB4, vec![rough(&c(1.0, 1.05, 0.06, 8), 0.02, 147).translate(0.0, 0.03, 0.0)], E),
        part(PINK, vec![c(0.6, 0.6, 0.02, 8).translate(0.0, 0.07, 0.0)], ext(PINK, 0.4)),
        part(CREAM, vec![b(0.5, 0.03, 0.14).rotate_y(0.7).translate(-0.17, 0.09, -0.1), b(0.5, 0.03, 0.14).rotate_y(-0.7).translate(0.17, 0.09, -0.1)], E),
    ]);
    p.insert("well", vec![
        part(0xC8B496, vec![b(2.6, 0.16, 2.6).translate(0.0, 0.08, 0.0)], E),
        part(0xE8DCC4, vec![b(2.2, 0.22, 2.2).translate(0.0, 0.11, 0.0)], E),
        part(0xD8CCB4, vec![rough(&lathe(&[[0.82, 0.2], [0.8, 0.6], [0.78, 0.95], [0.6, 0.95], [0.6, 0.3]], 10), 0.03, 51)], E),
        part(0x1E2A2E, vec![c(0.6, 0.6, 0.02, 10).translate(0.0, 0.55, 0.0)], E),
        part(WOOD, vec![b(0.14, 2.0, 0.14).translate(-0.95, 1.2, 0.0), b(0.14, 2.0, 0.14).translate(0.95, 1.2, 0.0), c(0.06, 0.06, 2.1, 6).rotate_z(PI / 2.0).translate(0.0, 2.05, 0.0)], E),
        part(0xC8B080, vec![c(0.015, 0.015, 0.8, 4).translate(0.0, 1.6, 0.0)], E),
        part(TEAL, vec![c(0.16, 0.13, 0.28, 8).translate(0.0, 1.06, 0.0)], E),
    ]);
    // the mountain
    let (bl, noao) = (bloom(), Extra { no_ao: true, ..E });
    p.insert("bulbtree", vec![
        soft([Layer::new(lisse::ell([0.0, 0.72, 0.0], [0.8, 0.78, 0.8]), 0x7E8E3A), Layer::new(lisse::cone([0.0, 1.3, 0.0], [0.0, 2.95, 0.0], 0.42, 0.12), 0x7E8E3A).k(0.4)].into_iter()
            .chain(bl.iter().flat_map(|[_, t]| blobs(&[&[t[0], t[1], t[2], 0.26], &[t[0] + 0.15, t[1] - 0.08, t[2] + 0.1, 0.17]], 0xF4CAD6, 0.08))).collect(), 0.06, 1600.0, noao.clone()),
        sleek(0x3A3034, bl.iter().flat_map(|&[m, t]| [limb([0.0, 2.75, 0.0], m, 0.07, 0.04), limb(m, t, 0.04, 0.015)]).collect(), noao),
    ]);
    p.insert("crystal", vec![
        part(0xF2D24A, [[0.0, 0.0, 0.9, -0.5], [0.22, 0.12, 0.6, -0.9], [-0.2, 0.08, 0.55, -0.2], [0.05, -0.18, 0.5, -1.1]].map(|[x, y, h, t]| c(0.0, 0.13, h, 5).rotate_x(-PI / 2.0 + t * 0.4).translate(x, y, -h * 0.4)).to_vec(), ext(0xE8B020, 0.7)),
        part(0x3A3020, [[0.02, 0.05, -0.35], [0.2, 0.15, -0.25], [-0.15, 0.1, -0.22]].map(|[x, y, z]| ball(0.03, 0).translate(x, y, z)).to_vec(), E),
    ]);
    p.insert("leafcrystal", vec![part(0x8EA83E, [[0.0, 1.3, 0.0], [0.35, 0.9, 0.6], [-0.3, 0.8, -0.5]].iter().enumerate().map(|(k, &[x, h, t])| Forme::octahedron(0.5, 0).scale(0.5, h, 0.18).rotate_z(x * 0.6).rotate_y(t + k as f64).translate(x, h * 0.45, 0.0)).collect(), ext(0x4A6A10, 0.3))]);
    p.insert("foam", vec![part(0xF4FAFA, (0..4).map(|k| rough(&ball(0.22 + hk(k, 130) * 0.14, 1), 0.06, 131 + k as i32).translate((hk(k, 132) - 0.5) * 0.6, hk(k, 133) * 0.25, (hk(k, 134) - 0.5) * 0.4)).collect(), E)]);
    let moss: Vec<[f64; 5]> = (0..3).map(|k| [(hk(k, 118) - 0.5) * 0.4, 0.05, (hk(k, 119) - 0.5) * 0.4, 0.18 + hk(k, 116) * 0.1, 0.5]).collect();
    p.insert("moss", vec![soft(blobs(&moss.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), 0x6E7A30, 0.06), 0.045, 130.0, E)]);
    p.insert("rune", vec![
        part(0xC8C0A8, vec![c(1.6, 1.65, 0.12, 18).translate(0.0, 0.06, 0.0)], E),
        part(0x8E8A80, (0..9).map(|k| rough(&b(1.05, 0.22, 0.5), 0.05, 120 + k as i32).translate(0.0, 0.1, -2.05).rotate_y(k as f64 * 0.698 + hk(k, 129) * 0.12)).collect(), E),
        part(0x5A5650, vec![b(1.8, 0.02, 0.1).translate(0.0, 0.13, 0.0), b(0.1, 0.02, 1.2).translate(0.0, 0.13, 0.25), b(0.8, 0.02, 0.09).rotate_y(0.8).translate(-0.4, 0.13, -0.5), b(0.7, 0.02, 0.05).rotate_y(-0.5).translate(0.9, 0.13, 0.7)], E),
    ]);
    // the countryside
    p.insert("clod", [0, 1].map(|top| part(if top == 1 { 0xA08058 } else { 0x6A4A32 }, [[0.0, 0.0, 0.34, 0.75, 0.0], [0.42, 0.12, 0.24, 0.5, 0.15], [-0.18, 0.38, 0.2, 0.36, -0.12]].iter().enumerate().map(|(k, &[x, z, r, h, t])| {
        let pts: Vec<P2> = if top == 1 { vec![[r * 0.94, h - 0.1], [r * 0.78, h], [0.0, h]] } else { vec![[0.0, -0.2], [r * 1.12, -0.2], [r * 1.04, 0.1], [r * 0.94, h - 0.1]] };
        rough(&lathe(&pts, 7), 0.03, 140 + k as i32).rotate_z(t).rotate_y(k as f64 * 1.3).translate(x, 0.0, z)
    }).collect(), E)).into());
    p.insert("flowers", vec![
        sleek(0x4E7A2A, [0.0, 1.6, 3.2, 4.6].map(|a| c(0.01, 0.015, 0.4, 3).translate(0.0, 0.2, 0.0).rotate_z(0.25).rotate_y(a)).to_vec(), E),
        sleek(0xF2E070, [0.0, 3.2].map(|a: f64| ball(0.06, 1).translate(a.sin() * 0.1, 0.4, a.cos() * 0.1)).to_vec(), E),
        sleek(0xE88AA8, [1.6, 4.6].map(|a: f64| ball(0.06, 1).translate(a.sin() * 0.1, 0.38, a.cos() * 0.1)).to_vec(), E),
    ]);
    p.insert("birch", vec![soft([Layer::new(lisse::cone([0.0, 0.0, 0.0], [0.0, 3.6, 0.0], 0.14, 0.08), 0xEEEAE0).fine(0.05)].into_iter()
        .chain([0.6, 1.3, 2.1, 2.7].iter().enumerate().map(|(k, &y)| { let a = k as f64 * 1.9; Layer { fine: 0.05, ..Layer::paint(move |x, yy, z| (lisse::ell([a.cos() * 0.12, y, -a.sin() * 0.12], [0.11, 0.03, 0.11]).f)(x, yy, z), 0x2E2A28, 0.02) } }))
        .chain(lobes([0.0, 3.85, 0.0], [0.8, 1.2, 0.8], 10, 0.45, 0x9AB848, 142, 0.12)).chain([sun(4.6, 0xB4CC64, 1.2)]).collect(), 0.1, 900.0, E)]);
    p.insert("pinkrock", vec![part(0xD89A9A, vec![rough(&ball(0.7, 1), 0.2, 144).scale(1.2, 0.8, 1.0).translate(0.0, 0.4, 0.0)], E)]);
    p.insert("menhir", vec![part(0x9A96A0, vec![rough(&b(0.9, 3.2, 0.6), 0.12, 145).translate(0.0, 1.5, 0.0)], E), part(0xB8C060, vec![rough(&ball(0.18, 0), 0.05, 146).scale(1.0, 1.0, 0.3).translate(0.2, 1.1, 0.3), rough(&ball(0.13, 0), 0.04, 147).scale(1.0, 1.0, 0.3).translate(-0.25, 2.2, 0.3)], E)]);
    p.insert("menhirdown", vec![part(0x9A96A0, vec![rough(&b(0.9, 3.2, 0.6), 0.12, 145).rotate_x(PI / 2.0).translate(0.0, 0.3, 0.0)], E)]);
    let quoins = [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]].iter().enumerate().flat_map(|(q, &[sx, sz])| (0..5).map(move |k| {
        let s = swell((k as f64 + 0.5) / 5.0);
        let (w, d) = if k % 2 == 1 { (0.62, 0.86) } else { (0.86, 0.62) };
        rough(&b(w, 0.8, d), 0.08, 201 + q as i32 * 5 + k).rotate_y(sx * sz * 0.8).translate(sx * 2.68 * s, 0.43 + k as f64 * 0.86, sz * 2.18 * s)
    }));
    let blob5 = |v: &[[f64; 4]]| v.iter().map(|&[x, y, z, r]| [x, y, z, r, 0.8]).collect::<Vec<_>>();
    let (ivy1, ivy2) = (blob5(&[[2.5, 4.9, 2.2, 0.9], [2.95, 4.2, 1.4, 0.8], [2.85, 3.3, 2.3, 0.6], [3.0, 2.5, 1.6, 0.55], [2.0, 5.5, 1.6, 0.75], [2.9, 1.6, 2.2, 0.45]]), blob5(&[[2.7, 4.6, 2.7, 0.55], [3.1, 3.6, 0.9, 0.5], [1.6, 5.0, 2.6, 0.5]]));
    let sl = |v: &[[f64; 5]]| v.iter().map(|x| x.to_vec()).collect::<Vec<_>>();
    let (ivy1, ivy2) = (sl(&ivy1), sl(&ivy2));
    p.insert("cottage", vec![
        part(0xC2C4BC, vec![bulge(rough(&Forme::extrude(&round_rect(5.8, 4.8, 0.7), 4.3, 3, 3, None).rotate_x(-PI / 2.0), 0.1, 200), 4.3), gable(4.7, 5.4)], E),
        part(0xE6E2D6, quoins.chain([
            rough(&Forme::torus(1.0, 0.22, 5, 12, PI), 0.05, 221).scale(1.0, 1.0, 0.7).translate(1.3, 1.35, 2.5), rough(&b(2.6, 0.25, 0.45), 0.05, 222).translate(1.3, 1.22, 2.5),
            rough(&Forme::torus(0.78, 0.17, 4, 10, PI), 0.04, 223).scale(1.0, 1.0, 0.8).translate(-1.4, 1.6, 2.5)])
            .chain([-0.78, 0.78].map(|x| b(0.32, 1.6, 0.32).translate(-1.4 + x, 0.8, 2.5)))
            .chain([b(0.36, 0.45, 0.34).translate(-1.4, 2.42, 2.52), rough(&c(0.95, 1.0, 0.14, 12), 0.03, 224).scale(1.1, 1.0, 0.75).translate(-1.4, 0.07, 3.15)]).collect(), E),
        part(0x9C7A3C, vec![rough(&Forme::extrude(&thatch(), 6.4, 1, 4, Some((0.35, 0.12, 2))).translate(0.0, 0.0, -3.2).rotate_y(PI / 2.0), 0.08, 225)], E),
        part(0xD8BE78, [-1, 1].iter().flat_map(|&sz| (0..9).flat_map(move |k| {
            let x = -3.0 + k as f64 * 0.75 + (hk(k, sz + 230) - 0.5) * 0.3;
            let dx = (hk(k, sz + 231) - 0.5) * 0.5;
            chain(&[0.5, 1.5, 2.5, 3.35].iter().enumerate().map(|(j, &u)| [x + (dx * j as f64) / 3.0, thatch_y(u) + 0.2, sz as f64 * u]).collect::<Vec<_>>(), 0.05, 0.035)
        })).collect(), E),
        part(0x7A5034, (0..9).map(|k| rough(&ball(0.58, 1), 0.12, 232 + k as i32).scale(1.0, 0.75, 1.35).rotate_x((hk(k, 233) - 0.5) * 0.3).translate(-3.4 + k as f64 * 0.85, thatch_y(0.0) + 0.2, 0.0)).collect(), E),
        part(0x9A9488, vec![rough(&b(0.75, 2.4, 0.75), 0.06, 240).translate(1.6, 6.4, -1.3), rough(&b(0.95, 0.2, 0.95), 0.04, 241).translate(1.6, 7.65, -1.3)], E),
        part(0x5A3A26, vec![b(1.1, 1.6, 0.14).translate(-1.4, 0.8, 2.45), c(0.55, 0.55, 0.14, 10).rotate_x(PI / 2.0).translate(-1.4, 1.6, 2.45)], E),
        part(0xF4E6B4, vec![Forme::circle(1.0, 12, 0.0, PI).translate(1.3, 1.35, 2.46)], ext(0x8A6A2A, 0.35)),
        part(0x4A2E1E, [b(0.09, 1.0, 0.08).translate(1.3, 1.85, 2.52)].into_iter().chain([-0.8, 0.8].map(|t| b(0.08, 1.0, 0.08).translate(0.0, 0.5, 0.0).rotate_z(t).translate(1.3, 1.35, 2.52)))
            .chain([0.5, 1.3].map(|y| b(1.0, 0.07, 0.04).translate(-1.4, y, 2.53))).collect(), E),
        soft([blobs(&ivy1.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), 0x3E5E2A, 0.25), blobs(&ivy2.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), 0x6A8A34, 0.2)].into_iter().flatten().collect(), 0.1, 1500.0, E),
    ]);
    let cab: Vec<[f64; 5]> = (0..16).map(|k| [-1.95 + (k % 4) as f64 * 1.3, 0.22, -2.2 + (k / 4) as f64 * 1.1, 0.32, 0.7]).collect();
    let pum = [-1.6, -0.2, 1.4].map(|x| [x, 0.24, 2.3, 0.3, 0.75]);
    p.insert("patch", vec![
        part(0x5A3E2A, vec![b(5.5, 0.12, 6.0).translate(0.0, 0.04, 0.0)], E),
        soft([blobs(&cab.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), 0x6E9A3A, 0.0), blobs(&pum.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), 0xE0862E, 0.0)].into_iter().flatten().collect(), 0.1, 3500.0, E),
    ]);
    p.insert("seastack", vec![part(0x5E5274, vec![rough(&c(1.3, 2.0, 6.0, 6), 0.3, 150).translate(0.0, 3.0, 0.0)], E), part(0x76604C, vec![rough(&c(1.2, 1.35, 3.0, 6), 0.25, 151).translate(0.0, 7.5, 0.0)], E), part(0x7A9A3A, vec![rough(&c(1.1, 1.3, 0.5, 6), 0.1, 152).translate(0.0, 9.2, 0.0)], E)]);
    // the coast's pink granite
    let blocks = |v: &[[f64; 7]], amt: f64, seed: i32| -> Vec<Forme> { v.iter().enumerate().map(|(k, &[w, h, d, x, y, z, r])| rough(&b(w, h, d), amt, seed + k as i32).rotate_y(r).translate(x, y, z)).collect() };
    p.insert("granite", vec![
        part(0xD29A7E, blocks(&[[3.4, 1.8, 2.8, 0.0, 0.9, 0.0, 0.0], [2.6, 1.6, 2.2, 0.3, 2.6, 0.1, 0.35], [1.8, 1.3, 1.6, -0.2, 4.05, 0.2, -0.4]], 0.14, 300), E),
        part(0xBE8670, vec![rough(&b(1.9, 1.2, 1.7), 0.12, 304).rotate_y(0.8).translate(1.7, 0.6, 1.0), rough(&b(1.4, 1.0, 1.3), 0.1, 305).rotate_y(0.2).translate(-1.8, 0.5, -0.7)], E),
        part(0xB4AC9E, vec![rough(&b(1.6, 0.5, 1.4), 0.08, 306).rotate_y(-0.4).translate(-0.2, 4.9, 0.2), rough(&b(1.2, 0.4, 1.0), 0.06, 307).rotate_y(0.6).translate(0.5, 3.45, -0.6)], E),
    ]);
    let heap = |v: &[[f64; 6]], amt: f64, seed: i32, turn: f64| -> Vec<Forme> { v.iter().enumerate().map(|(k, &[w, h, d, x, y, z])| rough(&b(w, h, d), amt, seed + k as i32).rotate_y(k as f64 * turn).translate(x, y, z)).collect() };
    p.insert("boulders", vec![
        part(0xC88E76, heap(&[[1.3, 1.0, 1.1, 0.0, 0.7, 0.0], [0.9, 0.8, 0.9, 0.9, 0.5, 0.6], [0.8, 0.6, 0.7, -0.8, 0.4, 0.5]], 0.12, 310, 1.1), E),
        part(0x5A4640, heap(&[[1.6, 0.6, 1.4, 0.1, 0.1, 0.0], [1.0, 0.5, 0.9, -0.6, 0.05, -0.7], [0.8, 0.5, 0.8, 1.0, 0.05, -0.4]], 0.1, 314, 0.7), E),
    ]);
    p.insert("granitestack", vec![
        part(0x5A4640, vec![rough(&b(4.0, 1.6, 3.4), 0.2, 320).translate(0.0, 0.3, 0.0)], E),
        part(0xD29A7E, blocks(&[[3.2, 2.2, 2.8, 0.0, 2.2, 0.0, 0.2], [2.6, 2.0, 2.4, 0.2, 4.3, -0.1, -0.15], [1.6, 1.4, 1.5, 0.9, 7.2, 0.3, 0.6]], 0.16, 321), E),
        part(0xBE8670, vec![rough(&b(2.2, 1.6, 2.0), 0.14, 325).rotate_y(0.4).translate(-0.3, 5.9, 0.1)], E),
        part(0xB4AC9E, vec![rough(&b(1.5, 0.4, 1.3), 0.06, 326).rotate_y(0.6).translate(0.9, 8.05, 0.3)], E),
    ]);
    let ivyb = |v: &[[f64; 4]]| v.iter().map(|&[x, y, z, r]| vec![x, y, z, r * 1.2, 0.67, 0.83]).collect::<Vec<_>>();
    let (i1, i2) = (ivyb(&[[0.3, 2.2, 0.0, 0.75], [0.8, 1.5, 0.6, 0.6], [-0.3, 1.2, 0.8, 0.55], [0.9, 0.5, 0.2, 0.5]]), ivyb(&[[-0.4, 2.1, -0.3, 0.5], [0.4, 0.9, 0.9, 0.45]]));
    p.insert("ivyrock", vec![
        part(0xC8C2B4, vec![rough(&b(2.4, 2.2, 1.8), 0.14, 330).translate(0.0, 1.1, 0.0), rough(&b(1.6, 1.2, 1.4), 0.1, 331).rotate_y(0.5).translate(-1.4, 0.6, 0.3)], E),
        soft([blobs(&i1.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), 0x3E6A2A, 0.25), blobs(&i2.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), 0x6E9A34, 0.2)].into_iter().flatten().collect(), 0.08, 1200.0, E),
    ]);
    p.insert("rush", vec![
        sleek(0x8A9A5A, (0..11).map(|k| c(0.004, 0.018, 1.1 + hk(k, 340) * 0.5, 3).translate(0.0, 0.6, 0.0).rotate_z(0.1 + hk(k, 341) * 0.4).rotate_y(k as f64 * 2.4)).collect(), E),
        sleek(0x6A3E26, (0..5).map(|k| { let (h, t) = (1.1 + hk(k, 340) * 0.5, 0.1 + hk(k, 341) * 0.4); ball(0.05, 0).scale(1.0, 2.0, 1.0).translate(0.0, h, 0.0).rotate_z(t).rotate_y(k as f64 * 2.4) }).collect(), E),
    ]);
    p.insert("bracken", vec![
        sleek(0xB0602E, (0..6).map(|k| c(0.0, 0.13, 0.9, 3).scale(1.0, 1.0, 0.25).translate(0.0, 0.45, 0.0).rotate_z(0.7 + hk(k, 345) * 0.3).rotate_y(k as f64 * 1.05)).collect(), E),
        sleek(0x8A4A26, (0..4).map(|k| c(0.0, 0.1, 0.6, 3).scale(1.0, 1.0, 0.25).translate(0.0, 0.3, 0.0).rotate_z(0.4).rotate_y(k as f64 * 1.6 + 0.5)).collect(), E),
    ]);
    // the cold's giant snowman seen from the town: the fog takes it as if nearer
    let landmark = p["snowman"].iter().map(|q| Part { colour: q.colour, extra: Extra { thin_fog: true, no_ao: true, ..q.extra.clone() }, geo: q.geo.clone() }).collect();
    p.insert("landmark", landmark);
    p.insert("giant", vec![soft(giant(), 0.38, 12000.0, Extra { thin_fog: true, ..E })]);
    // the wind in the crowns
    for k in ["tree", "pine", "shrub", "birch", "bulbtree", "palm"] { for q in p.get_mut(k).unwrap() { q.extra.vent = 1; } }
    p
}

// the countryside's landmark: a trunk of strands twisting round each other, buttress roots, knots, crooked limbs under a crown 30 m across, 44 m high
fn giant() -> Vec<Layer> {
    const BARK: u32 = 0x6A4A34;
    let limbs: Vec<[V3; 4]> = [[-7.0f64, 30.0, 2.0], [6.0, 32.0, -3.0], [1.0, 36.0, 6.0], [-2.0, 34.0, -6.0], [4.0, 28.0, 5.0], [-5.0, 33.0, -2.0]].iter().enumerate().map(|(k, &b)| {
        let e = [b[0] * 0.55, 20.0 + (b[1] - 20.0) * 0.35 - 1.0, b[2] * 0.55];
        let a = b[2].atan2(b[0]) + if k % 2 == 1 { 0.9 } else { -0.9 };
        [[0.0, 18.0 + k as f64 * 0.7, 0.0], e, b, [e[0] + a.cos() * 4.0, e[1] + 4.5, e[2] + a.sin() * 4.0]]
    }).collect();
    let mut v = vec![Layer::new(lisse::cup([0.0, -0.5, 0.0], 23.5, 2.4, 0.5, 0.3), BARK)];
    v.extend([0.0, 1.6, 3.2, 4.7].iter().enumerate().flat_map(|(q, &a0)| lisse::chain(&(0..7).map(|k| { let t = k as f64 / 6.0; let a = a0 + t * 2.2; [a.cos() * (2.2 - t), t * 21.0 - 0.5, a.sin() * (2.2 - t)] }).collect::<Vec<_>>(), 1.3 - q as f64 * 0.08, 0.7)).map(|d| Layer::new(d, BARK).k(0.5)));
    v.extend((0..7).flat_map(|k| {
        let (a, r, y) = (k as f64 * 0.9 + hk(k, 200) * 0.5, 6.5 + hk(k, 201) * 2.5, 4.5 + hk(k, 202) * 2.5);
        let e = [a.cos() * 3.8, 1.4, a.sin() * 3.8];
        let mut c = lisse::chain(&[[a.cos() * 1.7, y, a.sin() * 1.7], e, [(a + 0.15).cos() * r, -0.3, (a + 0.15).sin() * r]], 1.5, 0.35);
        c.push(lisse::cone(e, [(a - 0.5).cos() * r * 0.8, -0.2, (a - 0.5).sin() * r * 0.8], 0.6, 0.2));
        c
    }).map(|d| Layer::new(d, BARK).k(0.6)));
    v.extend([[0.4f64, 7.0, 0.9], [2.5, 11.0, 0.8], [4.4, 15.0, 0.7], [1.5, 18.0, 0.65]].map(|[a, y, r]| Layer::new(lisse::ell([a.cos() * 1.9, y, a.sin() * 1.9], [r, r * 1.3, r]), BARK).k(0.4)));
    v.extend(limbs.iter().flat_map(|&[s, e, b, twig]| { let mut c = lisse::chain(&[s, e, b], 1.4, 0.35); c.push(lisse::cone(e, twig, 0.55, 0.15)); c }).map(|d| Layer::new(d, BARK).k(0.5)));
    v.push(Layer::paint(|x, y, z| (lisse::ell([0.0, 2.6, -2.3], [0.75, 1.45, 0.6]).f)(x, y, z), 0x2E2018, 0.25)); // a hollow at the foot
    let crown = [[-8.0, 31.0, 1.0, 8.0], [7.0, 32.0, -3.0, 8.0], [0.0, 37.0, 5.0, 8.0], [-2.0, 35.0, -7.0, 7.0], [5.0, 29.0, 6.0, 6.5], [0.0, 38.0, 0.0, 7.0]].map(|[x, y, z, r]| [x, y, z, r, 0.75]);
    v.extend(blobs(&crown.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), 0x4E7A2E, 2.5).into_iter().enumerate().map(|(k, l)| Layer { c: shade(l.c, if k % 2 == 1 { -0.12 } else { 0.05 }), ..l.fine(0.45) }));
    let top = [[-5.0, 37.0, -2.0, 5.0], [5.0, 38.0, 2.0, 5.0], [1.0, 41.0, -1.0, 4.5]].map(|[x, y, z, r]| [x, y, z, r, 0.8]);
    v.extend(blobs(&top.iter().map(|v| v.as_slice()).collect::<Vec<_>>(), 0x7AA040, 2.0).into_iter().map(|l| l.fine(0.45)));
    v.push(Layer { fine: 0.45, ..sun(39.0, 0x8AB048, 6.0) });
    v
}

/// leaves fallen on the ground, stirred by the gusts (the material's wind 2): list [x, y, z, colour, seed in 0..1], instanced by 64 m block with their seeds
pub fn litter(scene: &mut Scene, list: &[(f64, f64, f64, u32, f64)]) {
    let m = Rc::new(Materiau { side: DOUBLE, vent: 2, ..paint(0xffffff) });
    let leaf = Rc::new(Forme::circle(0.07, 7, 0.0, TAU).scale(1.3, 0.7, 1.0).rotate_x(-PI / 2.0).translate(0.0, 0.02, 0.0));
    let l: Vec<(Mat4, Option<u32>)> = list.iter().map(|&(x, y, z, col, sd)| (place(x, y, z, 1.0, 1.0, 1.0, sd * 31.0), Some(col))).collect();
    let n0 = scene.objets.len();
    instances(scene, &leaf, &m, &l, false, None, None, "veg");
    // the seeds cut along with the instances, block by block in the same order
    let mut by: Vec<((i64, i64), Vec<f32>)> = vec![];
    for ((mm, _), s) in l.iter().zip(list) {
        let key = ((mm[12] / super::batir::CHUNK).floor() as i64, (mm[14] / super::batir::CHUNK).floor() as i64);
        match by.iter_mut().find(|(b, _)| *b == key) { Some((_, v)) => v.push(s.4 as f32), None => by.push((key, vec![s.4 as f32])) }
    }
    for (o, (_, s)) in scene.objets[n0..].iter_mut().zip(by) { o.inst_seed = Some(s); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;
    use serde_json::Value;
    // recenser-monde.mjs's weighted sum, and the same with |x|: the scale a difference is measured against
    fn sum(a: impl IntoIterator<Item = f32>) -> (f64, f64) { a.into_iter().enumerate().fold((0.0, 0.0), |(s, m), (i, v)| (s + v as f64 * ((i % 7) + 1) as f64, m + (v as f64).abs() * ((i % 7) + 1) as f64)) }
    fn ecart((s, m): (f64, f64), js: &Value) -> f64 { if m == 0.0 && js.is_null() { 0.0 } else { (s - js.as_f64().unwrap_or(f64::NAN)).abs() / m.max(1e-12) } }
    fn pareil(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
            (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| pareil(v, w))),
            _ => a == b,
        }
    }
    fn extra_json(e: &Extra) -> Value {
        serde_json::json!({ "vcol": e.vcol, "smooth": e.smooth, "map": e.map, "emissive": e.emissive.map(|x| x.0), "emissiveIntensity": e.emissive.map(|x| x.1), "rough": e.rough,
            "alphaTest": e.alpha_test, "thinFog": e.thin_fog, "noAO": e.no_ao, "vent": e.vent })
    }

    #[test]
    fn comme_le_js() {
        let j: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/props.json")).unwrap()).unwrap();
        let floats = |v: &Value| v.as_str().map(|s| base64::engine::general_purpose::STANDARD.decode(s).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect::<Vec<f32>>()).unwrap_or_default();
        let (p, mut fails, mut worst) = (props(), vec![], (0f64, String::new()));
        let js = j["parts"].as_array().unwrap();
        assert_eq!(p.values().map(|v| v.len()).sum::<usize>(), js.len(), "nombre de parts");
        for pj in js {
            let (name, n) = (pj["name"].as_str().unwrap(), pj["n"].as_u64().unwrap() as usize);
            let Some(q) = p.get(name).and_then(|v| v.get(n)) else { fails.push(format!("{name}[{n}] manquant")); continue };
            let g = &q.geo;
            if q.colour as u64 != pj["colour"].as_u64().unwrap() { fails.push(format!("{name}[{n}]: couleur {:06X}", q.colour)); }
            if !pareil(&extra_json(&q.extra), &pj["extra"]) { fails.push(format!("{name}[{n}]: extra {} contre {}", extra_json(&q.extra), pj["extra"])); }
            let idx = g.idx.as_ref().map(|i| i.len() as u64);
            if g.pos.len() as u64 != pj["count"].as_u64().unwrap() || idx != pj["idx"].as_u64() { fails.push(format!("{name}[{n}]: {} sommets {idx:?} indices contre {} {}", g.pos.len(), pj["count"], pj["idx"])); continue; }
            if !pj["groups"].as_array().unwrap().is_empty() || !g.groups.is_empty() { fails.push(format!("{name}[{n}]: groupes")); }
            for (key, s) in [("pos", sum(g.pos.iter().flatten().copied())), ("nor", sum(g.nor.iter().flatten().copied())), ("uv", sum(g.uv.iter().flatten().copied())), ("col", sum(g.col.iter().flatten().copied()))] {
                let d = ecart(s, &pj[key]);
                if !(d <= 1e-6) { fails.push(format!("{name}[{n}].{key}: écart {d:e}")); }
                if d > worst.0 { worst = (d, format!("{name}[{n}].{key}")); }
            }
            if let Some(f) = pj.get("full") {
                for (key, ours) in [("pos", g.pos.iter().flatten().copied().collect::<Vec<_>>()), ("nor", g.nor.iter().flatten().copied().collect()), ("uv", g.uv.iter().flatten().copied().collect()), ("col", g.col.iter().flatten().copied().collect())] {
                    let theirs = floats(&f[key]);
                    let d = ours.iter().zip(&theirs).fold(if ours.len() == theirs.len() { 0f64 } else { f64::INFINITY }, |d, (a, b)| d.max((*a as f64 - *b as f64).abs()));
                    if !(d <= 1e-5) { fails.push(format!("{name}[{n}] {key} complet: écart {d:e}")); }
                }
                let idx: Option<Vec<u32>> = f["idx"].as_str().map(|s| base64::engine::general_purpose::STANDARD.decode(s).unwrap().chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect());
                if idx != g.idx { fails.push(format!("{name}[{n}]: index complet différent")); }
            }
        }
        // litter
        let lj = &j["litter"];
        let list: Vec<(f64, f64, f64, u32, f64)> = lj["list"].as_array().unwrap().iter().map(|l| { let f = |i: usize| l[i].as_f64().unwrap(); (f(0), f(1), f(2), l[3].as_u64().unwrap() as u32, f(4)) }).collect();
        let mut s = Scene::default();
        litter(&mut s, &list);
        let ms = lj["meshes"].as_array().unwrap();
        assert_eq!(s.objets.len(), ms.len(), "litter: nombre de blocs");
        let leaf = &s.objets[0].geo;
        assert_eq!((leaf.pos.len() as u64, leaf.idx.as_ref().map(|i| i.len() as u64)), (lj["leaf"]["count"].as_u64().unwrap(), lj["leaf"]["idx"].as_u64()));
        for (key, v) in [("pos", sum(leaf.pos.iter().flatten().copied())), ("nor", sum(leaf.nor.iter().flatten().copied())), ("uv", sum(leaf.uv.iter().flatten().copied()))] { assert!(ecart(v, &lj["leaf"][key]) <= 1e-6, "feuille {key}"); }
        assert_eq!((s.objets[0].mats[0].side as u64, s.objets[0].mats[0].flat), (lj["side"].as_u64().unwrap(), lj["flat"].as_bool().unwrap()));
        for (o, mj) in s.objets.iter().zip(ms) {
            let inst = o.inst.as_ref().unwrap();
            assert_eq!((inst.len() as u64, o.cast, o.recv, o.cat), (mj["count"].as_u64().unwrap(), mj["cast"].as_bool().unwrap(), mj["recv"].as_bool().unwrap(), mj["cat"].as_str().unwrap()));
            for (key, v) in [("inst", sum(inst.iter().flatten().map(|&x| x as f32))), ("col", sum(o.inst_col.as_ref().unwrap().iter().flatten().copied())), ("seed", sum(o.inst_seed.clone().unwrap()))] {
                let d = ecart(v, &mj[key]);
                if !(d <= 1e-6) { fails.push(format!("litter {key}: écart {d:e}")); }
            }
        }
        eprintln!("{} parts, pire écart {:.1e} ({})", js.len(), worst.0, worst.1);
        assert!(fails.is_empty(), "{}", fails.join("\n"));
    }
}
