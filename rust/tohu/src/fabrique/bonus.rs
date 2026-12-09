// jeu/bonus.js's tokens in Rust (user 2026-11-30: « fais de jolies choses … améliore le cœur aussi »): the heart and the eight boons, each a little sculpted object,
// smooth and glossy like candy, its parts of one material merged (one mesh a material); and where they float (vignette.js hearts and boons): written as
// assets/bonus.json (outils/exporter-bonus.mjs's format) for bonus/ to load. The spots are worked out from the walk's file, as regles.rs's nests.
use super::carte::{hash, Carte, Case, WADE};
use super::ecrits::{ecrire, js};
use super::especes::euler;
use super::formes::{compose, quat_from_unit_vectors, CatmullRom3, Forme, Trace, V3};
use super::kit::round;
use super::scene::lin64;
use super::vignette::bin;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

// ---- the materials (MeshStandardMaterial); a token's parts of one material (the same Rc) are merged
struct Gloss { color: u32, rough: f64, metal: f64, ei: f64, opacity: f64, transparent: bool }
type M = Rc<Gloss>;
/// gloss(color, extra): candy-like, glowing a little of its own colour; the extras by struct update
fn gloss(color: u32) -> Gloss { Gloss { color, rough: 0.3, metal: 0.05, ei: 0.16, opacity: 1.0, transparent: false } }
fn mat(g: Gloss) -> M { Rc::new(g) }
fn white() -> M { mat(Gloss { ei: 0.6, rough: 0.2, ..gloss(0xffffff) }) }
fn ivory() -> M { mat(Gloss { rough: 0.4, ..gloss(0xfff4dc) }) }
type Parts = Vec<(Forme, M)>;

// ---- the shaping helpers
const ONE: V3 = [1.0; 3];
/// at(geo, x, y, z, rx, ry, rz, s): placed, turned (Euler XYZ), scaled
fn at(g: Forme, [x, y, z]: V3, r: V3, s: V3) -> Forme { g.apply_matrix4(&compose([x, y, z], euler(r, false), s)) }
fn moved(g: Forme, p: V3) -> Forme { at(g, p, [0.0; 3], ONE) }
/// z += f(x, y), the normals kept: a gentle bend, still smooth
fn bend(mut g: Forme, f: impl Fn(f64, f64) -> f64) -> Forme { for p in &mut g.pos { p[2] = (p[2] as f64 + f(p[0] as f64, p[1] as f64)) as f32; } g }
/// a shape extruded depth thick, centred on z = 0, its edges rounded bevel wide
fn puffy(s: &Trace, depth: f64, bevel: f64, segs: usize) -> Forme { Forme::extrude(s, depth, 1, 32, Some((bevel, bevel * 0.8, segs))).translate(0.0, 0.0, -depth / 2.0) }
/// a white glint on a glossy face
fn shine(w: &M, x: f64, y: f64, z: f64, r: f64) -> (Forme, M) { (at(Forme::sphere(r, 12, 8, 0.0, 2.0 * PI, 0.0, PI), [x, y, z], [0.0, 0.0, 0.6], [1.5, 0.8, 0.35]), w.clone()) }
fn sphere(r: f64, ws: usize, hs: usize) -> Forme { Forme::sphere(r, ws, hs, 0.0, 2.0 * PI, 0.0, PI) }
fn cylinder(rt: f64, rb: f64, h: f64, radial: usize) -> Forme { Forme::cylinder(rt, rb, h, radial, 1, false, 0.0, 2.0 * PI) }
fn cone(r: f64, h: f64, radial: usize) -> Forme { Forme::cone(r, h, radial, 1, false, 0.0, 2.0 * PI) }
fn turned(parts: Parts, p: V3, r: V3, s: V3) -> Parts { parts.into_iter().map(|(g, m)| (at(g, p, r, s), m)).collect() }

// ---- the tokens (bonus.js MAKE), each a list of parts
// a puffy glossy heart, a gloss on its left lobe
fn heart() -> Parts {
    let mut s = Trace::default();
    s.move_to(0.0, -0.34).bezier_curve_to(-0.12, -0.24, -0.38, -0.06, -0.36, 0.12).bezier_curve_to(-0.34, 0.3, -0.12, 0.36, 0.0, 0.2)
        .bezier_curve_to(0.12, 0.36, 0.34, 0.3, 0.36, 0.12).bezier_curve_to(0.38, -0.06, 0.12, -0.24, 0.0, -0.34);
    let (red, w) = (mat(Gloss { rough: 0.22, ei: 0.25, ..gloss(0xff2f50) }), white());
    vec![(puffy(&s, 0.08, 0.1, 8), red), shine(&w, -0.19, 0.17, 0.17, 0.06), shine(&w, -0.08, 0.25, 0.15, 0.025)]
}
// an open jaw, two big fangs at the front, a tongue
fn crocs() -> Parts {
    let (gum, ivory, mut parts) = (mat(gloss(0xe2506a)), ivory(), vec![]);
    for up in [1.0, -1.0] {
        let jaw = |g: Forme| at(g, [0.0, up * 0.1, -0.1], [-up * 0.55, 0.0, 0.0], ONE);
        parts.push((jaw(Forme::torus(0.24, 0.08, 12, 28, PI).rotate_x(PI / 2.0)), gum.clone()));
        let mut a: f64 = 0.3;
        while a < PI - 0.25 {
            let big = (a - PI / 2.0).abs() > 0.45 && (a - PI / 2.0).abs() < 0.75;
            let h = if big { 0.26 } else { 0.12 };
            parts.push((jaw(at(cone(if big { 0.05 } else { 0.035 }, h, 8), [a.cos() * 0.24, -up * (0.05 + h / 2.0), a.sin() * 0.24], [if up > 0.0 { PI } else { 0.0 }, 0.0, 0.0], ONE)), ivory.clone()));
            a += 0.28;
        }
    }
    parts.push((at(sphere(0.16, 16, 10), [0.0, -0.12, 0.0], [0.55, 0.0, 0.0], [1.0, 0.3, 0.9]), mat(gloss(0xff8a9a))));
    turned(parts, [0.0; 3], [0.5, 0.0, 0.0], ONE) // tipped toward the eye: into the open mouth
}
// a turtle's shell: a dome, hexagonal plates, a golden rim
fn carapace() -> Parts {
    let (shell, plate, a, b) = (mat(gloss(0x3a8fd8)), mat(Gloss { ei: 0.25, ..gloss(0x8fd0ff) }), 0.3, 0.2);
    let mut parts = vec![(Forme::sphere(a, 32, 14, 0.0, PI * 2.0, 0.0, PI / 2.0).scale(1.0, b / a, 1.0), shell)];
    let put = |th: f64, ph: f64| {
        let p = [a * th.sin() * ph.cos(), b * th.cos(), a * th.sin() * ph.sin()];
        let n = [p[0] / (a * a), p[1] / (b * b), p[2] / (a * a)];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        (cylinder(0.085, 0.09, 0.03, 6).apply_quaternion(quat_from_unit_vectors([0.0, 1.0, 0.0], n.map(|c| c * (1.0 / l)))).translate(p[0], p[1], p[2]), plate.clone())
    };
    parts.push(put(0.0, 0.0));
    for k in 0..6 { parts.push(put(0.95, (k as f64 * PI) / 3.0)); }
    parts.push((Forme::torus(a, 0.035, 10, 40, 2.0 * PI).rotate_x(PI / 2.0), mat(Gloss { metal: 0.4, ..gloss(0xffd27a) })));
    parts.push((cylinder(a, a * 0.9, 0.05, 32).translate(0.0, -0.03, 0.0), mat(gloss(0xf0e0a0))));
    turned(parts, [0.0, -0.05, 0.0], [0.45, 0.0, 0.0], ONE)
}
// a curved feather, green at the quill turning pale at the tip
fn plume() -> Parts {
    let mut s = Trace::default();
    s.move_to(0.0, -0.3).quadratic_curve_to(0.19, -0.05, 0.11, 0.25).quadratic_curve_to(0.05, 0.4, 0.0, 0.42).quadratic_curve_to(-0.07, 0.38, -0.12, 0.22).quadratic_curve_to(-0.18, -0.06, 0.0, -0.3);
    let curve = |x: f64, y: f64| 0.35 * (y * y) - 0.15 * x * x;
    let vane = bend(puffy(&s, 0.012, 0.012, 3), curve);
    let mut tip = Trace::default();
    tip.move_to(0.0, 0.16).quadratic_curve_to(0.1, 0.27, 0.05, 0.37).quadratic_curve_to(0.0, 0.43, -0.05, 0.37).quadratic_curve_to(-0.1, 0.27, 0.0, 0.16);
    let pale = bend(puffy(&tip, 0.012, 0.012, 3).translate(0.0, 0.0, 0.012), curve);
    let quill = Forme::tube(&CatmullRom3([-0.48, -0.3, 0.0, 0.42].map(|y| [0.0, y, curve(0.0, y) + 0.016]).to_vec()), 20, 0.013, 6);
    turned(vec![(vane, mat(gloss(0x4cc85a))), (pale, mat(gloss(0xd8ffb8))), (quill, ivory())], [0.0, 0.04, 0.0], [0.0, 0.0, -0.4], [1.4, 1.1, 1.4])
}
// a volley of three frisbee discs, a white stripe on each
fn rafale() -> Parts {
    let profile = [[0.0, 0.06], [0.12, 0.065], [0.19, 0.045], [0.21, 0.0], [0.19, -0.035], [0.05, -0.02], [0.0, -0.02]];
    let (w, mut parts) = (white(), vec![]);
    for k in 0..3 {
        let k = k as f64;
        let (x, y, s) = (-0.24 + k * 0.24, -0.14 + k * 0.14, 0.85 + k * 0.2);
        let put = |g: Forme| at(g, [x, y, -k * 0.08], [1.0, 0.0, -0.3], [s, s, s]);
        parts.push((put(Forme::lathe(&profile, 32, 0.0, 2.0 * PI)), mat(gloss(0xffd23a))));
        parts.push((put(Forme::torus(0.15, 0.012, 6, 32, 2.0 * PI).rotate_x(PI / 2.0).translate(0.0, 0.06, 0.0)), w.clone()));
    }
    parts
}
// a bone, a pink bandage round its middle with a red cross
fn greffe() -> Parts {
    let bone = mat(Gloss { rough: 0.45, ..gloss(0xf6ecd6) });
    let mut parts = vec![(cylinder(0.045, 0.045, 0.42, 14), bone.clone())];
    for y in [-0.22, 0.22] { for x in [-0.048, 0.048] { parts.push((sphere(0.075, 16, 10).translate(x, y, 0.0), bone.clone())); } }
    parts.push((cylinder(0.062, 0.062, 0.13, 16), mat(gloss(0xff8fc8))));
    parts.push((Forme::cuboid(0.055, 0.018, 0.014, 1, 1, 1).translate(0.0, 0.0, 0.062), mat(gloss(0xe8263c))));
    parts.push((Forme::cuboid(0.018, 0.055, 0.014, 1, 1, 1).translate(0.0, 0.0, 0.062), mat(gloss(0xe8263c))));
    turned(parts, [0.0; 3], [0.0, 0.0, 0.8], ONE)
}
// a domino mask wrapped round, its ribbons trailing, a ghost of itself shimmering behind
fn camo() -> Parts {
    let mut s = Trace::default();
    s.move_to(-0.36, 0.06).bezier_curve_to(-0.3, 0.2, -0.1, 0.18, 0.0, 0.1).bezier_curve_to(0.1, 0.18, 0.3, 0.2, 0.36, 0.06).bezier_curve_to(0.38, -0.1, 0.22, -0.18, 0.1, -0.1)
        .bezier_curve_to(0.05, -0.06, -0.05, -0.06, -0.1, -0.1).bezier_curve_to(-0.22, -0.18, -0.38, -0.1, -0.36, 0.06);
    for x in [-0.17, 0.17] { let mut h = Trace::default(); h.absellipse(x, 0.03, 0.085, 0.055, 0.0, PI * 2.0, true); s.holes.push(h); } // the eye holes
    let wrap = |x: f64| -0.9 * x * x;
    let mask = || bend(puffy(&s, 0.03, 0.022, 4), |x, _| wrap(x));
    let violet = mat(gloss(0x9a5cff));
    let ribbon = |side: f64| Forme::tube(&CatmullRom3([[0.35, 0.06, wrap(0.35)], [0.42, 0.02, -0.2], [0.4, -0.12, -0.32], [0.46, -0.24, -0.38]].map(|[x, y, z]| [side * x, y, z]).to_vec()), 16, 0.018, 6);
    vec![(mask(), violet.clone()), (ribbon(1.0), violet.clone()), (ribbon(-1.0), violet),
        (at(mask(), [0.06, 0.05, -0.08], [0.0; 3], [1.08, 1.08, 1.0]), mat(Gloss { transparent: true, opacity: 0.35, ..gloss(0xd6b8ff) }))] // depthWrite false: the game's own business
}
// two golden stars, the big one in front
fn double() -> Parts {
    let mut star = Trace::default();
    for k in 0..=10 {
        let (r, a) = (if k % 2 == 1 { 0.11 } else { 0.27 }, PI / 2.0 + (k as f64 * PI) / 5.0);
        if k > 0 { star.line_to(a.cos() * r, a.sin() * r); } else { star.move_to(a.cos() * r, a.sin() * r); }
    }
    let gold = mat(Gloss { metal: 0.45, rough: 0.28, ei: 0.22, ..gloss(0xffb21e) });
    vec![(moved(puffy(&star, 0.05, 0.04, 3), [0.06, -0.04, 0.05]), gold.clone()), (at(puffy(&star, 0.05, 0.04, 3), [-0.14, 0.14, -0.06], [0.0, 0.0, 0.3], [0.62; 3]), gold), shine(&white(), -0.02, 0.06, 0.12, 0.035)]
}
// a jaw trap, half shut: a steel base, two toothed jaws, a red plate, the springs
fn piege() -> Parts {
    let steel = mat(Gloss { metal: 0.6, rough: 0.35, ei: 0.05, ..gloss(0x9aa6b8) });
    let dark = mat(Gloss { metal: 0.5, rough: 0.45, ei: 0.03, ..gloss(0x5a6476) });
    let mut parts = vec![(cylinder(0.21, 0.23, 0.04, 28).translate(0.0, -0.2, 0.0), dark.clone()), (cylinder(0.08, 0.08, 0.03, 18).translate(0.0, -0.17, 0.0), mat(gloss(0xe8263c)))];
    for side in [1.0, -1.0] {
        let put = |g: Forme| at(g, [0.0, -0.2, 0.0], [-side * 0.75, 0.0, 0.0], ONE);
        parts.push((put(Forme::torus(0.2, 0.022, 8, 28, PI)), steel.clone()));
        let mut a: f64 = 0.3;
        while a < PI - 0.2 { parts.push((put(at(cone(0.022, 0.07, 6), [a.cos() * 0.2, a.sin() * 0.2, side * 0.03], [side * PI / 2.0, 0.0, 0.0], ONE)), steel.clone())); a += 0.32; }
    }
    for x in [-0.24, 0.24] { parts.push((Forme::torus(0.045, 0.014, 6, 16, 2.0 * PI).rotate_y(PI / 2.0).translate(x, -0.18, 0.0), dark.clone())); }
    turned(parts, [0.0, 0.12, 0.0], [0.45, 0.0, 0.0], [1.35; 3]) // bigger, tipped toward the eye
}

// ---- the file
const KINDS: [&str; 8] = ["crocs", "carapace", "plume", "rafale", "greffe", "camo", "double", "piege"];
const CSS: [&str; 8] = ["#ff5a4a", "#4ab0ff", "#7ee07a", "#ffd84a", "#ff8fc8", "#b07cff", "#ff9a2a", "#a8b4c4"]; // bonus.js BOONS' colours
fn make(kind: &str) -> Parts {
    match kind { "heart" => heart(), "crocs" => crocs(), "carapace" => carapace(), "plume" => plume(), "rafale" => rafale(), "greffe" => greffe(), "camo" => camo(), "double" => double(), _ => piege() }
}
/// a token as the exporter wrote it: one mesh a material (first-seen order), its parts every corner its own vertex, to 1e-4
fn modele(parts: Parts) -> Value {
    let mut by: Vec<(M, Vec<Forme>)> = vec![];
    for (g, m) in parts { match by.iter_mut().find(|b| Rc::ptr_eq(&b.0, &m)) { Some(b) => b.1.push(g), None => by.push((m, vec![g])) } }
    let r = |v: f64| js(round(v * 1e4) / 1e4);
    let flat = |gs: &[Forme], f: fn(&Forme) -> &Vec<[f32; 3]>| -> Vec<Value> { gs.iter().flat_map(|g| { let n = g.to_non_indexed(); f(&n).iter().flatten().map(|&x| r(x as f64)).collect::<Vec<_>>() }).collect() };
    by.iter().map(|(m, gs)| {
        let c = lin64(m.color);
        json!({ "pos": flat(gs, |g| &g.pos), "nor": flat(gs, |g| &g.nor), "color": c.map(r), "emissive": c.map(|x| r(x * m.ei)), "rough": m.rough, "metal": m.metal, "opacity": if m.transparent { m.opacity } else { 1.0 } })
    }).collect()
}

// each home's zone and the grounds its folk walk (vignette.js HOMES, as regles.rs's)
const HOMES: [(&str, &[&str]); 4] = [("froid", &["ground", "snowhigh"]), ("desert", &["ground", "earth"]), ("montagne", &["ground", "rockm"]), ("campagne", &["ground", "path"])];
/// the hearts' and the boons' spots (vignette.js spots, on, paving, land, clear), from the walk's file (marche.rs's Value)
fn places(c: &Carte, marche: &Value) -> (Vec<Value>, Vec<Value>) {
    let nums = |v: &Value| -> Vec<f64> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect() };
    let (floor, bx) = (nums(&marche["floor"]), nums(&marche["box"]));
    let solids: Vec<Vec<f64>> = marche["solids"].as_array().unwrap().iter().map(nums).collect();
    let pads: Vec<Vec<f64>> = marche["pads"].as_array().unwrap().iter().map(nums).collect();
    let mut bins: HashMap<(i64, i64), Vec<Vec<f64>>> = HashMap::new(); // vignette.js sturdy: each trunk or rock in its 4 m square's 3 × 3
    for s in marche["sturdy"].as_array().unwrap().iter().map(nums) { for a in [-1.0, 0.0, 1.0] { for b in [-1.0, 0.0, 1.0] { bins.entry(bin(s[0] + a * 4.0, s[2] + b * 4.0)).or_default().push(s.clone()); } } }
    let fl = |k: &Case| floor[k.j * super::carte::N + k.i];
    // land(x, z, zone, y) at a cell's centre (its floor that cell's)
    let land = |k: &Case, zone: &str, y: f64| -> bool {
        let (x, z) = (k.x, k.z);
        let Some(q) = c.cell_at(x, z) else { return false };
        q.zone == zone && Carte::walkable(q) && !WADE.contains(&q.ty) && !["bridge", "stairs", "passage"].contains(&q.ty) && x > bx[0] + 2.0 && x < bx[2] - 2.0 && z > bx[1] + 2.0 && z < bx[3] - 2.0
            && (fl(q) - y).abs() < 0.5 && !solids.iter().any(|s| x > s[0] && x < s[2] && z > s[1] && z < s[3] && s[4] > y + 0.1)
            && !bins.get(&bin(x, z)).is_some_and(|l| l.iter().any(|p| (p[0] - x).powi(2) + (p[2] - z).powi(2) < (p[3] * 0.6 + 0.2).powi(2)))
    };
    let paving = |k: &Case| ["pave", "market"].contains(&k.ty) && k.x * k.x + k.z * k.z > 81.0 && land(k, "centre", 0.0); // off the god's bed too, 9 m round the middle
    let on = |k: &Case, zone: &str, types: &[&str]| types.contains(&k.ty) && land(k, zone, fl(k));
    let spots = |n: usize, gap: f64, salt: usize, keep: &dyn Fn(&Case) -> bool, zone: &str| -> Vec<&Case> {
        let mut l: Vec<&Case> = c.cells.iter().filter(|k| k.zone == zone && keep(k)).collect();
        l.sort_by(|p, q| hash(p.i as i32, (p.j + salt) as i32).total_cmp(&hash(q.i as i32, (q.j + salt) as i32))); // stable, as the JS's sort
        let mut out: Vec<&Case> = vec![];
        for k in l { if out.len() < n && !out.iter().any(|r| (r.x - k.x).hypot(r.z - k.z) < gap) && !pads.iter().any(|p| (p[0] - k.x).hypot(p[1] - k.z) < 4.0) { out.push(k); } }
        out
    };
    let hearts: Vec<&Case> = HOMES.iter().enumerate().flat_map(|(j, (zone, types))| spots(3, 30.0, 700 + j * 10, &|k| on(k, zone, types), zone)).chain(spots(2, 30.0, 750, &paving, "centre")).collect();
    let clear = |k: &Case| hearts.iter().all(|h| (h.x - k.x).hypot(h.z - k.z) > 6.0); // not on a heart
    let boons: Vec<&Case> = HOMES.iter().enumerate().flat_map(|(j, (zone, types))| spots(2, 30.0, 800 + j * 10, &|k| on(k, zone, types) && clear(k), zone))
        .chain(spots(2, 30.0, 850, &|k| paving(k) && clear(k), "centre")).collect();
    (hearts.iter().map(|k| json!([js(k.x), js(fl(k)), js(k.z)])).collect(),
     boons.iter().enumerate().map(|(n, k)| json!({ "x": js(k.x), "y": js(fl(k)), "z": js(k.z), "kind": KINDS[n % KINDS.len()] })).collect())
}

/// bonus.json from the walk's file vignette() made (its `marche`)
pub fn bonus(marche: &Value) -> Value {
    let (hearts, boons) = places(&Carte::new(), marche);
    let tokens: Map<String, Value> = std::iter::once("heart").chain(KINDS).map(|k| (k.to_string(), modele(make(k)))).collect();
    json!({ "kinds": KINDS, "css": CSS, "hearts": hearts, "boons": boons, "tokens": tokens })
}
/// writes <dir>/bonus.json
pub fn ecrire_bonus(dir: &str, marche: &Value) { ecrire(&format!("{dir}/bonus.json"), &bonus(marche), false); }

#[cfg(test)]
mod tests {
    use super::super::ecrits::{ecarts, temoin};
    use serde_json::Value;

    #[test]
    fn bonus_comme_le_js() {
        let (mut got, mut want) = (super::bonus(&temoin("marche-js.json")), temoin("bonus-js.json"));
        // the models' vertices apart: to 1e-4 (each was rounded to 1e-4, a last digit may tip), the rest exactly
        let (mut pos, mut faux) = (0f64, vec![]);
        for (k, w) in want["tokens"].as_object().unwrap() {
            let (g, w) = (got["tokens"][k].as_array().unwrap(), w.as_array().unwrap());
            if g.len() != w.len() { faux.push(format!("{k}: {} maillages ≠ JS {}", g.len(), w.len())); continue; }
            for (n, (a, b)) in g.iter().zip(w).enumerate() { for key in ["pos", "nor"] {
                let (a, b) = (a[key].as_array().unwrap(), b[key].as_array().unwrap());
                if a.len() != b.len() { faux.push(format!("{k} {n} {key}: {} ≠ JS {}", a.len() / 9, b.len() / 9)); continue; }
                let d = a.iter().zip(b).map(|(p, q)| (p.as_f64().unwrap() - q.as_f64().unwrap()).abs()).fold(0.0, f64::max);
                if key == "pos" { pos = pos.max(d); }
                if d > 1.5e-4 { faux.push(format!("{k} {n} {key}: écart {d}")); }
            } }
        }
        for v in [&mut got, &mut want] { for t in v["tokens"].as_object_mut().unwrap().values_mut() { for m in t.as_array_mut().unwrap() { m["pos"] = Value::Null; m["nor"] = Value::Null; } } }
        faux.extend(ecarts(&got, &want));
        eprintln!("bonus: écart max positions {pos:e}");
        assert!(faux.is_empty(), "{} écarts : {:?}", faux.len(), &faux[..faux.len().min(20)]);
    }
}
