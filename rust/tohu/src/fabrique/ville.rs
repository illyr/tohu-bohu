// town.js: the centre's town as the kit builds it, inside a box; kit.js's dais (the god's bed) and stall. Meshes of their own go into the scene (houses,
// roof bridges, ropes, stalls, the god's bed); the rest into parts, for build or the plan.
use super::batir::{fence, Atelier};
use super::carte::{hash, shade, Carte, Case, AWNINGS, EVENTS, STALLS};
use super::formes::{compose, Forme, Mat4};
use super::kit::{edging, kerbs, place, round, scatter, Edging, Parts, Prop, Rules, Solid, PINK};
use super::maison::{house, span, OLIVE, WOOD};
use super::maisons::{layout, room, Piece, Pont};
use super::scene::{paint, Materiau, Objet, Scene, Texture};
use super::textures;
use std::f64::consts::PI;
use std::rc::Rc;

pub const SALT: i32 = 50; // the houses' draw, picked so the vignette's corner shows every variant
pub const DIEU_TAILLE: f64 = 1.35; // the god's scale in the town
const DIRS: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]];

/// a road bridge's deck over a canal: its bounds, its cells; the one that falls carries its parapets apart
pub struct Deck { pub x0: f64, pub z0: f64, pub x1: f64, pub z1: f64, pub cells: Vec<(usize, usize)>, pub stones: Option<Vec<(Mat4, u32)>> }
pub struct Ville { pub parts: Parts, pub rects: Vec<Piece>, pub bridges: Vec<Pont>, pub decks: Vec<Deck> }

// the market's groves: earth, planted thicker
pub fn wood(c: &Carte) -> impl Fn(f64, f64) -> &'static str + '_ { move |x, z| { let k = c.ground_of(x, z); if k == "earth" && c.cell_at(x, z).is_some_and(|c| c.ty == "market") { "grove" } else { k } } }

// three's matrices, column after column: a · b
fn mul(a: &Mat4, b: &Mat4) -> Mat4 { let mut m = [0.0; 16]; for c in 0..4 { for r in 0..4 { m[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum(); } } m }
const ID_Q: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

// a market stall: a wooden table on four posts under a striped awning, fruit on the table
pub fn stall(scene: &mut Scene, x: f64, z: f64, ry: f64, colour: u32) {
    let g = compose([x, 0.0, z], [0.0, (ry / 2.0).sin(), 0.0, (ry / 2.0).cos()], [1.0; 3]);
    let bx = |w: f64, h: f64, d: f64| Forme::rounded_box(w, h, d, 2, w.min(h).min(d) * 0.25); // kit's B
    let mut add = |geo: Forme, mat: Materiau, p: [f64; 3], q: [f64; 4]| { let o = scene.add(Objet::mesh(Rc::new(geo), Rc::new(mat))); o.matrix = mul(&g, &compose(p, q, [1.0; 3])); (o.cast, o.recv) = (true, true); };
    add(bx(2.6, 0.12, 1.2), paint(WOOD), [0.0, 0.9, 0.0], ID_Q);
    add(bx(2.4, 0.8, 1.0), paint(shade(WOOD, -0.2)), [0.0, 0.42, 0.0], ID_Q);
    for [px, pz] in [[-1.25, -0.6], [1.25, -0.6], [-1.25, 0.6], [1.25, 0.6]] { add(bx(0.12, 2.5, 0.12), paint(WOOD), [px, 1.25 + if pz > 0.0 { -0.15 } else { 0.0 }, pz], ID_Q); }
    add(Forme::rounded_box(3.0, 0.06, 1.9, 2, 0.025), Materiau { map: Some(Texture::new(Rc::new(textures::stripes(colour)))), flat: false, ..paint(0xffffff) }, [0.0, 2.45, 0.1], [(0.08f64).sin(), 0.0, 0.0, (0.08f64).cos()]);
    for f in 0..7 { add(Forme::icosahedron(0.16, 1), paint([0xE0B050, 0xC8643C, OLIVE, PINK][f % 4]), [-1.0 + f as f64 * 0.33, 1.08, (hash(f as i32, 3) - 0.5) * 0.5], ID_Q); }
}

// the god's bed: an uneven step of pale stones round a low mossy cushion, tufts and flowers through it; the god's bulk in solids, so one climbs onto his back
pub fn dais(scene: &mut Scene, parts: &mut Parts) {
    let (t, n) = (DIEU_TAILLE, 44);
    let edge = |a: f64| t * (6.3 + 0.22 * (3.0 * a + 1.1).sin() + 0.12 * (5.0 * a + 0.4).sin()); // nothing round by the rule: the rim wanders
    for k in 0..n {
        let a = ((k as f64 + hash(k, 50) * 0.3) / n as f64) * PI * 2.0;
        let (r, h) = (edge(a), 0.16 + hash(k, 51) * 0.08);
        parts.stones.push((place(a.cos() * r, h / 2.0, a.sin() * r, (2.0 * PI * r) / n as f64 + 0.08, h, 0.8 + hash(k, 52) * 0.25, -a - PI / 2.0 + (hash(52, k) - 0.5) * 0.12), shade(0xCFC8BA, (hash(k, 53) - 0.5) * 0.26)));
    }
    let mut bed = Forme::circle(1.0, 40, 0.0, PI * 2.0).rotate_x(-PI / 2.0);
    for p in bed.pos.iter_mut() {
        let (x, z) = (p[0] as f64, p[2] as f64);
        let (r, a) = (x.hypot(z), z.atan2(x));
        let rr = edge(a) - 0.4;
        *p = [(x * rr) as f32, (0.1 + 0.16 * (1.0 - r * r) + 0.03 * (7.0 * a).sin()) as f32, (z * rr) as f32];
    }
    bed.compute_vertex_normals();
    scene.add(Objet::mesh(Rc::new(bed), Rc::new(Materiau { flat: false, ..paint(0x7E9A52) }))).recv = true;
    for k in 0..26 { let (a, r) = (hash(k, 54) * PI * 2.0, t * (3.2 + hash(k, 55) * 2.4)); parts.props.push(Prop { name: if hash(k, 56) < 0.6 { "tuft" } else { "flowers" }, x: a.cos() * r, y: 0.18, z: a.sin() * r, s: 0.7 + 0.5 * hash(k, 57), ry: hash(k, 58) * 6.28 }); }
    for k in 0..32 { let a = (k as f64 / 32.0) * PI * 2.0; let r = edge(a); parts.solids.push(Solid { x0: a.cos() * r - 0.5, z0: a.sin() * r - 0.5, x1: a.cos() * r + 0.5, z1: a.sin() * r + 0.5, y: 0.2, y0: None }); } // shortcut: the step as squares, enough to walk on
    parts.solids.push(Solid { x0: -2.3 * t, z0: -2.6 * t, x1: 2.3 * t, z1: 3.8 * t, y: 3.4 * t, y0: None }); // the god's body and head at rest (facing −z)
    parts.solids.push(Solid { x0: -1.7 * t, z0: -5.3 * t, x1: 1.7 * t, z1: -2.6 * t, y: 3.6 * t, y0: None });
}

pub fn town(scene: &mut Scene, at: &mut Atelier, c: &Carte, x0: f64, z0: f64, x1: f64, z1: f64) -> Ville {
    let inside = |c: &Case| c.x > x0 && c.x < x1 && c.z > z0 && c.z < z1;
    let within = |x: f64, z: f64| x > x0 && x < x1 && z > z0 && z < z1;
    let mut parts = Parts::default();
    kerbs(&mut parts.stones, |x, z| c.ground_of(x, z) != "earth", x0, z0, x1, z1, PINK, 0.25);
    let rules: Rules = &[
        ("grove", &[("tuft", 0.15, 0.0), ("shrub", 0.05, 0.7), ("bush", 0.06, 0.5), ("tree", 0.06, 0.9), ("pine", 0.04, 0.9), ("agave", 0.02, 0.8)]), // shrubs as high as a man, to hide behind
        ("earth", &[("tuft", 0.2, 0.0), ("pebble", 0.06, 0.0), ("rock", 0.012, 0.8), ("bush", 0.02, 0.6), ("agave", 0.006, 1.0), ("tree", 0.035, 1.1), ("pine", 0.012, 1.1), ("log", 0.004, 1.5)]),
        ("pave", &[("pebble", 0.008, 0.0), ("slab", 0.02, 0.0)]),
        ("skirt", &[("pebble", 0.01, 0.0)]),
    ];
    scatter(&mut parts.props, wood(c), rules, x0, z0, x1, z1, 0.5);
    // the canals: coping along the quays, a rope fence inside it, the road bridges' parapets; the bridges' decks, one a crossing, and lamps at their ends
    let key = |x: f64, z: f64| (round(x / 30.0) as i64, round(z / 30.0) as i64);
    let (_, ex, ez, _) = *EVENTS.iter().find(|e| e.0 == "Pont qui s'effondre").unwrap();
    let weak = c.cells.iter().filter(|c| inside(c) && c.ty == "bridge").min_by(|p, q| (p.x - ex).hypot(p.z - ez).partial_cmp(&(q.x - ex).hypot(q.z - ez)).unwrap()).map_or(key(1e4, 1e4), |c| key(c.x, c.z)); // the bridge that falls, its parapets apart
    let (mut ropes, mut fall): (Vec<[[f64; 2]; 2]>, Vec<(Mat4, u32)>) = (vec![], vec![]);
    for cc in &c.cells {
        if !inside(cc) || cc.ty == "canal" { continue }
        for (k, [a, b]) in DIRS.into_iter().enumerate() {
            if c.at(cc.i as i32 + a, cc.j as i32 + b).is_none_or(|n| n.ty != "canal") { continue }
            let (af, bf) = (a as f64, b as f64);
            let (ex, ez, px, pz) = (cc.x + af, cc.z + bf, -bf, af);
            let (p, q) = ([ex - px, ez - pz], [ex + px, ez + pz]);
            if cc.ty == "bridge" { edging(if key(cc.x, cc.z) == weak { &mut fall } else { &mut parts.stones }, p, q, Edging { y: 0.06, h: 0.55, w: 0.34, out: [-af * 0.2, -bf * 0.2], seed: cc.i as i32 * 31 + k as i32, ..Default::default() }); continue }
            edging(&mut parts.stones, p, q, Edging { y: -0.08, h: 0.28, w: 0.55, out: [af * 0.12, bf * 0.12], seed: cc.i as i32 * 17 + cc.j as i32 + k as i32, ..Default::default() });
            ropes.push([p, q].map(|[x, z]| [x - af * 0.4, z - bf * 0.4]));
        }
    }
    fence(scene, &mut parts.props, &ropes, 0.0);
    let mut decks: Vec<((i64, i64), Deck)> = vec![];
    for cc in c.cells.iter().filter(|c| inside(c) && c.ty == "bridge") {
        let k = key(cc.x, cc.z);
        let i = decks.iter().position(|(q, _)| *q == k).unwrap_or_else(|| { decks.push((k, Deck { x0: 99.0, z0: 99.0, x1: -99.0, z1: -99.0, cells: vec![], stones: None })); decks.len() - 1 });
        let d = &mut decks[i].1;
        (d.x0, d.z0, d.x1, d.z1) = (d.x0.min(cc.x - 1.0), d.z0.min(cc.z - 1.0), d.x1.max(cc.x + 1.0), d.z1.max(cc.z + 1.0));
        d.cells.push((cc.i, cc.j));
        if k == weak { d.stones = Some(fall.clone()); }
    }
    for (_, d) in &decks {
        let (x0, z0, x1, z1) = (d.x0, d.z0, d.x1, d.z1);
        let ends = if z1 - z0 > x1 - x0 { [[x0 + 0.3, z0 - 0.5], [x1 - 0.3, z0 - 0.5], [x0 + 0.3, z1 + 0.5], [x1 - 0.3, z1 + 0.5]] } else { [[x0 - 0.5, z0 + 0.3], [x0 - 0.5, z1 - 0.3], [x1 + 0.5, z0 + 0.3], [x1 + 0.5, z1 - 0.3]] };
        for [x, z] in ends { parts.props.push(Prop { name: "lamp", x, y: 0.0, z, s: 1.0, ry: 0.0 }); }
    }
    // the houses, their stairs and roof bridges
    let (rects, bridges) = layout(c, inside, SALT);
    let rm = room(c);
    for b in &bridges { span(scene, at, b.p, b.q, b.ra, b.rb, &mut parts, rects[b.a].o.seed); }
    for x in &rects { house(scene, at, &x.r, &x.o, Some(&rm), &mut parts); }
    // the market: the god's bed, the stalls facing out, the same edge on its four sides (benches facing in by the axis street, lamps at the corners)
    if within(0.0, 0.0) { dais(scene, &mut parts); }
    for (k, &(x, z)) in STALLS.iter().enumerate() { if within(x, z) { stall(scene, x, z, if x.abs() > z.abs() { x.signum() * PI / 2.0 } else if z > 0.0 { 0.0 } else { PI }, AWNINGS[k % AWNINGS.len()]); } }
    let mut put = |name: &'static str, x: f64, z: f64, s: f64, ry: f64| parts.props.push(Prop { name, x, y: 0.0, z, s, ry });
    for q in 0..4 {
        let turn = |[x, z]: [f64; 2]| [[x, z], [-z, x], [-x, -z], [z, -x]][q];
        for x in [-8.5, 8.5] { let [px, pz] = turn([x, 13.4]); put("bench", px, pz, 1.0, (q as f64 * PI) / 2.0); }
        let [lx, lz] = turn([13.6, 13.6]); put("lamp", lx, lz, 1.0, 0.0);
    }
    // the south street's furniture, placed by hand for the vignette
    for [x, z] in [[-13.0, 34.0], [13.0, 34.0], [-13.0, 40.6], [13.0, 40.6]] { put("lamp", x, z, 1.0, 0.0); }
    put("cart", 3.6, 27.0, 1.0, 0.7); put("sign", 3.4, 22.2, 1.0, -0.2); put("barrel", -16.6, 16.6, 0.9, 1.0); put("barrel", 16.6, 16.6, 0.9, 2.0);
    let keep = parts.keep.clone();
    parts.props.retain(|p| within(p.x, p.z) && (p.y > 0.0 || (c.cell_at(p.x, p.z).is_none_or(|c| c.ty != "house") && !keep.iter().any(|b| p.x > b[0] && p.x < b[2] && p.z > b[1] && p.z < b[3])))); // nothing on the ground in the stairs' way, nor in a house
    Ville { parts, rects, bridges, decks: decks.into_iter().map(|(_, d)| d).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fabrique::maison::tests::compare;
    use serde_json::{json, Value};

    #[test]
    fn ville_comme_le_js() {
        // town.js over the centre's 110 m, against temoins/kit.json's "town": the lists, every mesh, the decks
        let j: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/kit.json")).unwrap()).unwrap();
        let (c, mut s, mut at) = (Carte::new(), Scene::default(), Atelier::new());
        let v = town(&mut s, &mut at, &c, -55.0, -55.0, 55.0, 55.0);
        compare(&j["town"], &s, &v.parts);
        let decks: Vec<Value> = v.decks.iter().map(|d| json!([d.x0, d.z0, d.x1, d.z1, d.cells, d.stones.as_ref().map(|l| l.iter().map(|(m, c)| json!([m.to_vec(), c])).collect::<Vec<_>>())])).collect();
        assert!(crate::fabrique::batir::tests::proche(&json!(decks), &j["town"]["decks"]), "ponts : {}", json!(decks));
    }

    #[test]
    fn ville_construite_comme_le_js() {
        // kit.build of the town's parts: every instanced mesh (stones, blocks, each prop's parts), against temoins/kit.json's "townBuild"
        use crate::fabrique::batir::{build, tests::{census, proche}};
        let j: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/kit.json")).unwrap()).unwrap();
        let (c, mut s, mut at) = (Carte::new(), Scene::default(), Atelier::new());
        let v = town(&mut s, &mut at, &c, -55.0, -55.0, 55.0, 55.0);
        let mut b = Scene::default();
        build(&mut b, &mut at, &v.parts);
        let want = j["townBuild"].as_array().unwrap();
        for (n, (o, w)) in b.objets.iter().zip(want).enumerate() {
            let c = census(o);
            assert!(proche(&c, &w["c"]), "{n}: {c}\n≠ {}", w["c"]);
            let col = o.inst_col.as_ref().map(|v| v.concat().iter().enumerate().fold(0.0, |s, (i, v)| s + *v as f64 * ((i % 7) + 1) as f64));
            assert!(proche(&json!(col), &w["col"]), "{n} couleurs {col:?} ≠ {}", w["col"]);
            let m = &o.mats[0];
            let r3 = |v: f32| (v as f64 * 1000.0).round() / 1000.0;
            assert!(proche(&json!({ "type": m.kind, "color": m.color.map(r3), "flat": m.flat, "vcol": m.vcol, "rough": r3(m.rough), "side": m.side }), &w["mat"]), "{n} matériau {} {:?} {} {} {} {} ≠ {}", m.kind, m.color, m.flat, m.vcol, m.rough, m.side, w["mat"]);
            assert_eq!(o.cat, w["cat"].as_str().unwrap(), "{n}");
        }
        assert_eq!(b.objets.len(), want.len());
    }
}
