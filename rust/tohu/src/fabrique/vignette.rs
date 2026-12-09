// vignette.js's world, l.80–292: the territories side by side, the town's ground, the plane beyond, the canals and their decks, a portcullis where each road
// leaves the centre, the jump pads, the ruins at the defiles' mouths; then, built, the grilles, the rockfalls and the tunnels.
use super::batir::{build, build_stones, rough, Atelier};
use super::marche::{marche, Corde, Sol};
use super::{campagne::campagne, desert::desert, froid::froid, montagne::montagne, ville::town};
use super::carte::{hash, shade, Carte, Case, HALF, PADS, PASSAGES, WADING};
use super::formes::{compose, Forme, Mat4, Trace};
use super::kit::{place, round, Parts, Prop, Solid};
use std::collections::HashMap;
use super::relief::DIRS;
use super::scene::{lin, paint, Materiau, Objet, Scene, DOUBLE};
use super::sol::sol;
use super::lots::batch;
use super::ao::bake_ao;
use super::ville::Deck;
use std::f64::consts::PI;
use std::rc::Rc;

pub const ZONES: [&str; 5] = ["centre", "desert", "froid", "montagne", "campagne"];
/// which territories are built, ZONES' order; the town's box (the centre is 110 m a side)
#[derive(Clone, Copy)]
pub struct Boite { pub built: [bool; 5], pub x0: f64, pub z0: f64, pub x1: f64, pub z1: f64, pub tx0: f64, pub tz0: f64, pub tx1: f64, pub tz1: f64 }
impl Boite {
    pub fn new(built: [bool; 5], x0: f64, z0: f64, x1: f64, z1: f64) -> Boite { Boite { built, x0, z0, x1, z1, tx0: x0.max(-55.0), tz0: z0.max(-55.0), tx1: x1.min(55.0), tz1: z1.min(55.0) } }
    pub fn has(&self, zone: &str) -> bool { ZONES.iter().position(|z| *z == zone).is_some_and(|k| self.built[k]) }
    fn town(&self, c: &Case) -> bool { c.x > self.tx0 && c.x < self.tx1 && c.z > self.tz0 && c.z < self.tz1 }
}
fn sign(v: f64) -> f64 { if v > 0.0 { 1.0 } else if v < 0.0 { -1.0 } else { 0.0 } } // Math.sign

/// the lands' parts, kind by kind in the lands' order (town first when built); with the town, nothing on the ground at the foot of a territory's stairs
pub fn merge(lands: Vec<Parts>, town: bool) -> Parts {
    let keep: Vec<[f64; 4]> = lands.iter().skip(town as usize).flat_map(|l| l.keep.clone()).collect();
    let mut p = Parts::default();
    for l in lands { p.props.extend(l.props); p.stones.extend(l.stones); p.blocks.extend(l.blocks); p.solids.extend(l.solids); p.keep.extend(l.keep); }
    if town { p.props.retain(|q| q.y > 0.0 || !keep.iter().any(|b| q.x > b[0] && q.x < b[2] && q.z > b[1] && q.z < b[3])); }
    p
}
/// floor: the ground's height under the feet, the town's all at 0 but its canals; zone(x, z) the territory's own when built (the danger zones' sunk cells come later)
pub fn floor(c: &Carte, lands: &dyn Fn(&str, f64, f64) -> Option<f64>, x: f64, z: f64) -> f64 {
    let cell = c.cell_at(x, z);
    cell.and_then(|k| lands(k.zone, x, z)).unwrap_or(if cell.is_some_and(|k| k.ty == "canal") { -0.8 - WADING } else { 0.0 })
}

/// the town's ground: one quad per cell, drawn by the kit's shader (the desert lays its own)
pub fn town_ground(scene: &mut Scene, c: &Carte, b: &Boite) {
    let mut g = Forme::default();
    for k in c.cells.iter().filter(|k| b.town(k) && k.ty != "canal" && k.ty != "bridge") { for [dx, dz] in [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [1.0, -1.0]] { g.pos.push([(k.x + dx) as f32, 0.0, (k.z + dz) as f32]); } }
    g.compute_vertex_normals();
    let s = sol(|x, z| c.ground_of(x, z), b.tx0 - 1.0, b.tz0 - 1.0, b.tx1 + 1.0, b.tz1 + 1.0, 4.0);
    scene.add(Objet::mesh(Rc::new(g), Rc::new(Materiau { flat: false, sol: Some(Rc::new(s)), ..paint(0xffffff) }))).recv = true;
}
/// a plain plane beyond, under the desert too, not over the town's canals
pub fn beyond(scene: &mut Scene, b: &Boite) {
    let [t, d, f, m, cp] = b.built;
    let (x0, z0, x1, z1, tx0, tz0, tx1, tz1) = (b.x0, b.z0, b.x1, b.z1, b.tx0, b.tz0, b.tx1, b.tz1);
    let sea = [[HALF, HALF], [395.0, HALF], [395.0, 395.0], [-395.0, 395.0], [-395.0, HALF], [-HALF, HALF]]; // the countryside's wedge opens onto the sea past the south rampart
    let hole: Option<Vec<[f64; 2]>> = if t && f && m && cp { Some([[x0, z0], [x1, z0], [x1, tz0], [tx1, tz0], [tx1, tz1]].into_iter().chain(sea).collect()) } // the cold's strip, the town, the mountain's and the countryside's wedges, the sea
        else if t && f && m { Some(vec![[x0, z0], [x1, z0], [x1, tz0], [tx1, tz0], [tx1, tz1], [tx0, tz1], [x0, -x0]]) }
        else if t && f { Some(vec![[x0, z0], [x0, tz0], [tx0, tz0], [tx0, tz1], [tx1, tz1], [tx1, tz0], [x1, tz0], [x1, z0]]) }
        else if t { Some(vec![[tx0, tz0], [tx0, tz1], [tx1, tz1], [tx1, tz0]]) } else if f { Some(vec![[x0, z0], [x0, z1.min(-55.0)], [x1, z1.min(-55.0)], [x1, z0]]) }
        else if m { Some(vec![[x0, x0], [x0, -x0], [-55.0, 55.0], [-55.0, -55.0]]) } else if cp { Some([[-55.0, 55.0], [55.0, 55.0]].into_iter().chain(sea).collect()) } else { None };
    let mut frame = Trace::from_points(&[[-400.0, -400.0], [400.0, -400.0], [400.0, 400.0], [-400.0, 400.0]]);
    if let Some(h) = hole { frame.holes.push(Trace::from_points(&h)); }
    let colour = if d { 0xD8B27A } else if f { 0xE2E9F2 } else if m { 0xC8B060 } else if cp { 0x8EA040 } else { 0x9A8A72 };
    let o = scene.add(Objet::mesh(Rc::new(Forme::shape(&frame, 12).rotate_x(PI / 2.0)), Rc::new(Materiau { side: DOUBLE, ..paint(colour) })));
    o.matrix[13] = -0.03;
    o.recv = true;
}
/// the canals: stone walls down to the water, the bed, the water, the wooden decks (town.js puts the coping, the ropes and the parapets); the deck that falls named "pont-faible"
pub fn canals(scene: &mut Scene, at: &Atelier, c: &Carte, b: &Boite, decks: &[Deck]) {
    let mut g = Forme::default();
    for k in c.cells.iter().filter(|k| b.town(k) && k.ty != "canal") {
        for [a, bb] in DIRS {
            if c.at(k.i as i32 + a, k.j as i32 + bb).is_none_or(|n| n.ty != "canal") || k.ty == "bridge" { continue }
            let (af, bf) = (a as f64, bb as f64);
            let (ex, ez, px, pz) = (k.x + af, k.z + bf, -bf, af);
            let (p, q) = ([ex - px, ez - pz], [ex + px, ez + pz]);
            let u = |v: [f64; 2]| ((v[0] + v[1]) / 2.0 / 2.0) as f32;
            for [x, y, z] in [[p[0], -2.6, p[1]], [q[0], -2.6, q[1]], [q[0], 0.0, q[1]], [p[0], -2.6, p[1]], [q[0], 0.0, q[1]], [p[0], 0.0, p[1]]] { g.pos.push([x as f32, y as f32, z as f32]); }
            g.uv.extend([[u(p), -1.3], [u(q), -1.3], [u(q), 0.0], [u(p), -1.3], [u(q), 0.0], [u(p), 0.0]]);
        }
    }
    g.compute_vertex_normals();
    scene.add(Objet::mesh(Rc::new(g), Rc::new(Materiau { map: Some(at.stone.clone()), side: DOUBLE, flat: false, ..paint(0xffffff) }))).recv = true;
    let (w, d, cx, cz) = (b.tx1 - b.tx0, b.tz1 - b.tz0, (b.tx0 + b.tx1) / 2.0, (b.tz0 + b.tz1) / 2.0);
    let plane = Rc::new(Forme::plane(w, d, 1, 1).rotate_x(-PI / 2.0));
    scene.add(Objet::mesh(plane.clone(), Rc::new(paint(0x2E5A5A)))).matrix = compose([cx, -2.6, cz], [0.0, 0.0, 0.0, 1.0], [1.0; 3]);
    let water = Materiau { color: lin(0x5DBFB5), rough: 0.15, transparent: true, opacity: 0.82, flat: false, ..paint(0xffffff) }; // a MeshStandardMaterial of its own, not paint's
    let o = scene.add(Objet::mesh(plane, Rc::new(water)));
    (o.matrix, o.cat, o.recv) = (compose([cx, -0.8, cz], [0.0, 0.0, 0.0, 1.0], [1.0; 3]), "eau", true);
    for k in decks {
        let mut dg = Forme::cuboid(k.x1 - k.x0, 0.45, k.z1 - k.z0, 1, 1, 1);
        for uv in dg.uv.iter_mut() { *uv = [(uv[0] as f64 * (k.x1 - k.x0) / 2.0) as f32, (uv[1] as f64 * (k.z1 - k.z0) / 2.0) as f32]; } // uv as f32 in three's attribute
        let o = scene.add(Objet::mesh(Rc::new(dg), Rc::new(Materiau { map: Some(at.plank.clone()), ..paint(0xffffff) })));
        (o.matrix, o.cast, o.recv) = (compose([(k.x0 + k.x1) / 2.0, -0.17, (k.z0 + k.z1) / 2.0], [0.0, 0.0, 0.0, 1.0], [1.0; 3]), true, true);
        let Some(stones) = &k.stones else { continue };
        // the bridge that falls (the danger zones): its deck and parapets one group in the JS, turning round its middle; here each keeps its world matrix
        let n = scene.objets.len() - 1;
        build_stones(scene, &at.geos, &Parts { stones: stones.clone(), ..Default::default() });
        for o in &mut scene.objets[n..] { o.name = "pont-faible".into(); } // the Rust game finds it by name
    }
}

/// a portcullis where a road leaves the centre, at the foot of its territory's stairs
pub struct Gate { pub x: f64, pub z: f64, pub out: [f64; 2], pub stone: u32, pub zone: &'static str }
pub const W: f64 = 3.0; // the stairs run 6 m wide from the cliff's foot
fn across(g: &Gate, a: f64, b: f64) -> [f64; 2] { [g.x + a * g.out[0] - b * g.out[1], g.z + a * g.out[1] + b * g.out[0]] } // a along the road, out of the centre; b across it
fn block(g: &Gate, a: f64, y: f64, b: f64, sa: f64, sy: f64, sb: f64) -> Mat4 { let [x, z] = across(g, a, b); if g.out[0] != 0.0 { place(x, y, z, sa, sy, sb, 0.0) } else { place(x, y, z, sb, sy, sa, 0.0) } }
const VIOLET: u32 = 0x6E5A8A;
/// each pillar a plinth, a shaft girt by two bands, a stepped capital under a violet cap; the lintel a cornice, a pediment and two merlons over it; the trim, violet and gold, in kit's gatework
pub fn gates(parts: &mut Parts, b: &Boite) -> Vec<Gate> {
    let [t, d, f, m, c] = b.built;
    let gates: Vec<Gate> = [(t && d).then_some(Gate { x: b.tx1, z: 0.0, out: [1.0, 0.0], stone: 0xE0B888, zone: "desert" }), (t && f).then_some(Gate { x: 0.0, z: b.tz0, out: [0.0, -1.0], stone: 0xA8A4B4, zone: "froid" }),
        (t && m).then_some(Gate { x: b.tx0, z: 0.0, out: [-1.0, 0.0], stone: 0xB8A888, zone: "montagne" }), (t && c).then_some(Gate { x: 0.0, z: b.tz1, out: [0.0, 1.0], stone: 0xC4C0A2, zone: "campagne" })].into_iter().flatten().collect();
    for (gi, g) in gates.iter().enumerate() {
        let gi = gi as i32;
        let (dark, light) = (shade(g.stone, -0.15), shade(g.stone, 0.07));
        for s in [-1i32, 1] { // no two pillars alike (user 02/12: « des différences de partout comme la herse »): plinth, bands, capital and merlon each their own size and height; the faces the trim sits on stay put
            let (bs, sf) = (s as f64 * (W + 0.45), s as f64);
            let j = |m: i32| hash(gi * 41 + s * 7 + 20, m + 400) - 0.5;
            let v = |x: f64, m: i32, a: f64| x * (1.0 + j(m) * a);
            parts.blocks.extend([(block(g, j(1) * 0.12, v(0.3, 2, 0.5), bs + j(3) * 0.12, v(2.0, 4, 0.16), v(0.6, 5, 0.5), v(1.25, 6, 0.16)), shade(dark, j(20) * 0.1)), (block(g, 0.0, 3.6, bs, 1.5, 6.0, v(0.85, 7, 0.2)), g.stone),
                (block(g, j(8) * 0.04, 1.6 + j(9) * 0.6, bs, v(1.62, 10, 0.06), v(0.24, 11, 0.6), v(0.97, 12, 0.12)), dark), (block(g, j(13) * 0.04, 5.3 + j(14) * 0.5, bs, v(1.62, 15, 0.06), v(0.24, 16, 0.6), v(0.97, 17, 0.12)), dark),
                (block(g, 0.0, 6.75, bs + j(18) * 0.06, v(1.75, 19, 0.08), 0.3, v(1.0, 21, 0.14)), light), (block(g, 0.0, 7.05, bs + j(22) * 0.08, v(1.95, 23, 0.08), 0.3, v(1.15, 24, 0.14)), g.stone), (block(g, 0.0, 7.3, bs + j(25) * 0.08, v(2.05, 26, 0.06), 0.2, v(1.25, 27, 0.12)), VIOLET),
                (block(g, j(28) * 0.1, 7.6 + j(29) * 0.1, sf * 2.3 + j(30) * 0.4, v(1.0, 31, 0.25), v(0.4, 32, 0.5), v(0.6, 33, 0.4)), shade(g.stone, j(34) * 0.1))]);
            let ([ax, az], [bx, bz]) = (across(g, -0.8, sf * W), across(g, 0.8, sf * (W + 0.9)));
            parts.solids.push(Solid { x0: ax.min(bx), z0: az.min(bz), x1: ax.max(bx), z1: az.max(bz), y: 7.4, y0: None });
        }
        let lj = |m: i32| hash(gi * 43 + 9, m + 450) - 0.5;
        let cuts = [-W, -W + 2.0 * W * (0.25 + 0.2 * (lj(1) + 0.5)), W - 2.0 * W * (0.2 + 0.25 * (lj(2) + 0.5)), W]; // the lintel in three stones of their own lengths, each a little proud or sunk
        for q in 0..3 { parts.blocks.push((block(g, lj(3 + q as i32) * 0.06, 6.8 + lj(6 + q as i32) * 0.06, (cuts[q] + cuts[q + 1]) / 2.0, 1.4 + lj(9 + q as i32) * 0.08, 0.8, cuts[q + 1] - cuts[q] - 0.03), shade(g.stone, lj(12 + q as i32) * 0.12))); }
        let pc = lj(15) * 0.5; // the pediment off the middle
        parts.blocks.extend([(block(g, 0.0, 6.35, 0.0, 1.5, 0.1, 2.0 * W), VIOLET), (block(g, 0.0, 7.3, 0.0, 1.6, 0.2, 2.0 * W + 0.2), light), (block(g, 0.0, 7.75, pc, 1.2, 0.7 + lj(16) * 0.2, 2.6 + lj(17) * 0.4), g.stone), (block(g, 0.0, 8.17 + lj(16) * 0.1, pc, 1.35, 0.14, 2.9 + lj(17) * 0.4), VIOLET)]);
        parts.props.push(Prop { name: "gatework", x: g.x, y: 0.0, z: g.z, s: 1.0, ry: (-g.out[1]).atan2(g.out[0]) });
    }
    gates
}
/// the jump pads of the territories built, the game's only spots drawn; nothing of the decor on them nor at their edge
pub fn pads(parts: &mut Parts, c: &Carte, b: &Boite, floor: &dyn Fn(f64, f64) -> f64) -> Vec<[f64; 5]> {
    let pads: Vec<[f64; 5]> = PADS.iter().filter(|[x, z, ..]| *x > b.x0 && *x < b.x1 && *z > b.z0 && *z < b.z1 && c.cell_at(*x, *z).is_some_and(|k| b.has(k.zone))).map(|&[x, z, tx, tz]| [x, z, floor(x, z), tx, tz]).collect();
    parts.props.retain(|p| pads.iter().all(|&[x, z, _, tx, tz]| (p.x - x).hypot(p.z - z) > 2.2 && (p.x - tx).hypot(p.z - tz) > 1.8));
    parts.props.extend(pads.iter().map(|&[x, z, y, tx, tz]| Prop { name: "pad", x, y, z, s: 1.0, ry: (x - tx).atan2(z - tz) })); // its chevron pointing where it throws
    let lands: Vec<Prop> = pads.iter().map(|&[x, z, _, tx, tz]| Prop { name: "landing", x: tx, y: parts.solids.iter().filter(|s| tx > s.x0 && tx < s.x1 && tz > s.z0 && tz < s.z1).fold(floor(tx, tz), |m, s| m.max(s.y)), z: tz, s: 1.0, ry: (x - tx).atan2(z - tz) }).collect();
    parts.props.extend(lands); // and where it lands, a rune on the ground
    pads
}
/// where two worlds meet, ruins at each mouth of a defile: stubs of pillars and a fallen lintel, half in the one world's stone, half in the other's; cover on the way in
pub fn ruins(parts: &mut Parts, c: &Carte, b: &Boite, floor: &dyn Fn(f64, f64) -> f64) {
    let stone = |z: &str| match z { "froid" => 0xA8A4B4, "desert" => 0xE0B888, "montagne" => 0xB8A888, _ => 0xC4C0A2 };
    let mut ruins: Vec<[f64; 4]> = vec![];
    for sx in [-1.0, 1.0] { for sz in [-1.0, 1.0] {
        let mut row: Vec<&Case> = c.cells.iter().filter(|k| k.ty == "passage" && sign(k.x) == sx && sign(k.z) == sz).collect();
        row.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());
        if row.is_empty() || !row.iter().all(|k| k.zone != "centre" && b.has(k.zone)) { continue }
        let mut worlds: Vec<&str> = vec![];
        for k in &row { if !worlds.contains(&k.zone) { worlds.push(k.zone); } }
        for (m, o) in [(row[0], -1.0), (*row.last().unwrap(), 1.0)] {
            let y = floor(m.x, m.z);
            let ok = |x: f64, z: f64| c.cell_at(x, z).is_some_and(|k| Carte::walkable(k) && !["passage", "path", "stairs"].contains(&k.ty)) && (floor(x, z) - y).abs() < 0.1;
            let (mi, mj) = (m.i as i32, m.j as i32);
            for k in 0..6 {
                let (x, z) = (m.x + o * (3.0 + hash(mi + k, 160) * 6.0), m.z + (if k % 2 != 0 { 1.0 } else { -1.0 }) * (2.6 + hash(mj, k + 160) * 3.0));
                let (h, [w, d]) = if k == 5 { (0.6, [0.8, 3.0]) } else { (0.8 + hash(k, mi + 161) * 2.4, [0.9, 0.9]) }; // the last one a fallen lintel
                if !ok(x, z) || !ok(x - w / 2.0, z - d / 2.0) || !ok(x + w / 2.0, z + d / 2.0) { continue }
                parts.blocks.push((place(x, y + h / 2.0, z, w, h, d, 0.0), stone(worlds[(k as usize + (o > 0.0) as usize) % worlds.len()])));
                parts.solids.push(Solid { x0: x - w / 2.0, z0: z - d / 2.0, x1: x + w / 2.0, z1: z + d / 2.0, y: y + h, y0: None });
                ruins.push([x - w / 2.0 - 1.0, z - d / 2.0 - 1.0, x + w / 2.0 + 1.0, z + d / 2.0 + 1.0]);
            }
        }
    } }
    parts.props.retain(|p| ruins.iter().all(|r| p.x < r[0] || p.x > r[2] || p.z < r[1] || p.z > r[3]));
}

/// the grille of each gate, up, and the wall it makes while down: forged by hand, not ruled (user 02/12: « trop régulier / symétrique »): eleven round bars of their own
/// thickness, spaced unevenly, each bent and of its own length; straps at their own heights that sag and tilt; lozenges in some gaps only; bosses, lozenges and spikes each their own size
pub fn grilles(scene: &mut Scene, parts: &mut Parts, gates: &[Gate]) -> Vec<Solid> {
    let mut walls = vec![];
    for (gi, g) in gates.iter().enumerate() {
        let gi = gi as f64;
        let r = |k: f64, a: f64| (hash((gi * 37.0 + k) as i32, 211) - 0.5) * a; // hash truncates, as Math.imul does
        let zk = |k: usize| -W + 0.15 + (k as f64 * (2.0 * W - 0.3)) / 10.0 + if k % 10 != 0 { r(k as f64, 0.5) } else { 0.0 };
        let foot = |k: f64| r(k + 50.0, 0.5);
        let (bow, tilt, sag) = (|k: f64| r(k + 80.0, 0.26), |y: f64| r(y * 10.0 + 90.0, 0.36), |y: f64| 0.04 + r(y * 10.0 + 95.0, 0.18).abs()); // a bar's bend across the road, a strap's slope and droop
        let hs: Vec<f64> = [0.5, 1.4, 2.3, 3.1].iter().enumerate().map(|(i, y)| y + r(i as f64 + 120.0, 0.3)).collect();
        let strap_y = |y: f64, z: f64| y + tilt(y) * (z / W) - sag(y) * (1.0 - (z / W).powi(2));
        let (mut bars, mut tips) = (vec![], vec![]);
        for k in 0..11 {
            let kf = k as f64;
            let (z, f, b, tw) = (zk(k), foot(kf), bow(kf), r(kf + 60.0, 0.05));
            let th = 0.045 + r(kf + 65.0, 0.06).abs();
            let mut shaft = Forme::cylinder(th, th + 0.015, 3.3 - f, 7, 6, false, 0.0, 2.0 * PI).translate(0.0, 1.65 + f / 2.0, 0.0);
            for p in shaft.pos.iter_mut() { let t = (p[1] as f64 - f) / (3.3 - f); p[2] = (p[2] as f64 + b * (PI * t).sin() + tw * t) as f32; } // bent a little, leaning a little
            bars.push(shaft.translate(0.0, 0.0, z));
            let (sp, sw) = (0.15 + r(kf + 70.0, 0.4).abs(), 0.08 + r(kf + 71.0, 0.03).abs());
            tips.push(Forme::cone(sw, sp, 5, 1, false, 0.0, 2.0 * PI).rotate_x(PI).rotate_y(r(kf + 72.0, 1.0)).translate(0.0, f - sp / 2.0, z));
            tips.push(Forme::cylinder(0.095, 0.1, 0.08, 8, 1, false, 0.0, 2.0 * PI).translate(0.0, f + 0.08, z));
            for &y in &hs { if y > f + 0.15 { let t = (y - f) / (3.3 - f); let bz = z + b * (PI * t).sin() + tw * t; tips.push(Forme::icosahedron(0.075 + r(kf * 7.0 + y * 10.0, 0.05).abs(), 0).scale(1.3, 1.0, 1.0).translate(0.0, strap_y(y, bz), bz)); } }
            if k < 10 && hash((gi * 37.0) as i32 + k as i32, 212) > 0.35 { let (m, q) = ((z + zk(k + 1)) / 2.0, 0.24 + r(kf + 75.0, 0.12).abs()); bars.push(Forme::cuboid(0.05, q, q, 1, 1, 1).rotate_x(PI / 4.0 + r(kf + 76.0, 0.5)).translate(0.0, 2.7 + r(kf + 77.0, 0.4), m)); }
        }
        for &y in &hs { // a strap: a slightly twisted flat bar, along a sagging, tilted line
            let mut strap = Forme::cuboid(0.15, 0.15, 2.0 * W, 1, 1, 16);
            for p in strap.pos.iter_mut() { let z = p[2] as f64; p[1] = (p[1] as f64 + strap_y(y, z)) as f32; p[0] = (p[0] as f64 + r(y * 10.0 + 97.0, 0.04) * (z / W)) as f32; }
            bars.push(strap);
        }
        let tips: Vec<Forme> = tips.iter().map(|t| if t.idx.is_some() { t.to_non_indexed() } else { t.clone() }).collect();
        let [x, z] = across(g, -0.15, 0.0);
        let a = if g.out[0] != 0.0 { 0.0 } else { PI / 2.0 }; // its bars across the road
        let matrix = compose([x, 3.3, z], [0.0, (a / 2.0).sin(), 0.0, (a / 2.0).cos()], [1.0; 3]); // up, just before the first step
        for (geo, m) in [(Forme::merge_geometries(&bars, false), paint(0x3B3540)), (Forme::merge_geometries(&tips, false), Materiau { metal: 0.3, rough: 0.5, ..paint(0xE0B050) })] {
            let o = scene.add(Objet::mesh(Rc::new(geo), Rc::new(m)));
            (o.matrix, o.cast) = (matrix, true);
        }
        let ([ax, az], [bx, bz]) = (across(g, -0.5, -W), across(g, 0.2, W));
        let wall = Solid { x0: ax.min(bx), z0: az.min(bz), x1: ax.max(bx), z1: az.max(bz), y: 6.4, y0: Some(3.3) }; // y0 follows the grille's foot: no way under it below the head
        parts.solids.push(wall.clone());
        walls.push(wall);
    }
    walls
}
/// a rockfall in the defile between two built territories, on their border: the way closed with its territory. Its wall only: y −1000 until it falls
pub fn heaps(scene: &mut Scene, parts: &mut Parts, c: &Carte, b: &Boite, floor: &dyn Fn(f64, f64) -> f64) {
    for sx in [-1.0, 1.0] { for sz in [-1.0, 1.0] {
        let row: Vec<&Case> = c.cells.iter().filter(|k| k.ty == "passage" && sign(k.x) == sx && sign(k.z) == sz).collect();
        if row.is_empty() || !row.iter().all(|k| b.has(k.zone)) { continue }
        let (x, z) = (sx * row[0].z.abs(), row[0].z);
        let base = floor(row[0].x, z);
        let mut stones: [Vec<Forme>; 2] = [vec![], vec![]];
        for k in 0..18 { let r = 0.45 + hash(k, 71) * 0.65; stones[k as usize % 2].push(rough(&Forme::icosahedron(r, 0), 0.25, k).translate((hash(k, 72) - 0.5) * 3.0, r * 0.5 + (k / 6) as f64 * 0.85, (hash(k, 73) - 0.5) * 1.6)); }
        for (k, g) in stones.iter().enumerate() { // the two worlds' rock, brown-violet and sandstone
            let o = scene.add(Objet::mesh(Rc::new(Forme::merge_geometries(g, false)), Rc::new(paint(if k > 0 { 0xC89870 } else { 0x6E5A58 }))));
            (o.cast, o.recv, o.matrix[12], o.matrix[13], o.matrix[14], o.hidden) = (true, true, x, base, z, true); // hidden, as the JS's (visible = false; monde.bin from the JS left them out)
        }
        // shortcut: the heap never falls (the JS's only ?debug's G showed it, the grilles' toggle not carried), unhide it the day the Rust game drops a heap
        parts.solids.push(Solid { x0: x - 1.8, z0: z - 1.0, x1: x + 1.8, z1: z + 1.0, y: -1e3, y0: None });
    } }
}
/// the two defiles the map calls tunnels: roofed over in rock 3.4 m up, from one mouth to the other, glowing crystals along their walls
pub fn tunnels(scene: &mut Scene, parts: &mut Parts, c: &Carte, b: &Boite, floor: &dyn Fn(f64, f64) -> f64) {
    for &(_, px, pz) in PASSAGES.iter().filter(|p| p.0 == "Tunnel") {
        let row: Vec<&Case> = c.cells.iter().filter(|k| k.ty == "passage" && sign(k.x) == sign(px) && sign(k.z) == sign(pz)).collect();
        if row.is_empty() || !row.iter().all(|k| b.has(k.zone)) { continue }
        let (mut roof, mut glow) = (vec![], vec![]);
        for k in row {
            let (y, (i, j)) = (floor(k.x, k.z) + 3.4, (k.i as i32, k.j as i32));
            roof.push(rough(&Forme::cuboid(2.3, 2.6, 2.6, 2, 1, 2), 0.18, i * 7 + j).translate(k.x, y + 1.3, k.z));
            parts.solids.push(Solid { x0: k.x - 1.0, z0: k.z - 1.3, x1: k.x + 1.0, z1: k.z + 1.3, y: y + 2.6, y0: Some(y) });
            if hash(i, j + 150) < 0.4 { for side in [-1i32, 1] { glow.push(Forme::cone(0.12, 0.7, 5, 1, false, 0.0, 2.0 * PI).rotate_x(side as f64 * 1.9).translate(k.x + (hash(j, side) - 0.5), y - 1.2 - hash(i, side) * 0.8, k.z + side as f64 * 0.92)); } }
        }
        let mut meshes = vec![(Forme::merge_geometries(&roof, false), paint(0x6E5A58))];
        if !glow.is_empty() { meshes.push((Forme::merge_geometries(&glow, false), Materiau { emissive: lin(0x3fb0a0), ..paint(0x7FE0D0) })); }
        for (geo, m) in meshes { let o = scene.add(Objet::mesh(Rc::new(geo), Rc::new(m))); (o.cast, o.recv) = (true, true); }
    }
}

/// the trunks and rocks a disc or a bot's eye cannot pass: radius and height at scale 1
// shortcut: sizes guessed from the screenshots, not read off kit's meshes; measure them if a disc stops in thin air
pub const STURDY: &[(&str, f64, f64)] = &[("tree", 1.0, 6.0), ("pine", 0.9, 6.0), ("fir", 0.9, 6.0), ("birch", 0.45, 6.0), ("budtree", 1.0, 5.0), ("bulbtree", 1.0, 5.0), ("palm", 0.4, 6.0), ("deadpalm", 0.4, 5.0), ("deadtree", 0.5, 4.0), ("stripetree", 1.0, 5.0),
    ("cactus", 0.4, 2.0), ("rock", 0.9, 1.2), ("boulder", 1.2, 1.6), ("brownrock", 1.0, 1.4), ("pinkrock", 1.0, 1.4), ("stripeboulder", 1.2, 1.6), ("pillar", 0.6, 3.0), ("menhir", 0.7, 3.0), ("menhirdown", 0.8, 1.0), ("seastack", 3.0, 15.0), ("crystal", 0.5, 2.0),
    ("leafcrystal", 0.5, 2.0), ("iceslab", 1.0, 1.5), ("obelisk", 1.2, 8.0), ("giant", 2.5, 10.0), ("well", 1.0, 1.5), ("rubble", 0.8, 0.8), ("sandbag", 0.6, 0.8)];
/// the sturdy props binned by 4 m squares, each in its square's 3 × 3 (vignette.js's sturdy): [x, y, z, r, h]
pub fn sturdy(props: &[Prop]) -> std::collections::HashMap<(i64, i64), Vec<[f64; 5]>> {
    let mut m: std::collections::HashMap<(i64, i64), Vec<[f64; 5]>> = std::collections::HashMap::new();
    for p in props { if let Some(&(_, r, h)) = STURDY.iter().find(|s| s.0 == p.name) {
        for a in [-1.0, 0.0, 1.0] { for b in [-1.0, 0.0, 1.0] { m.entry(bin(p.x + a * 4.0, p.z + b * 4.0)).or_default().push([p.x, p.y, p.z, r * p.s, h * p.s]); } }
    } }
    m
}
pub fn bin(x: f64, z: f64) -> (i64, i64) { ((x / 4.0).floor() as i64, (z / 4.0).floor() as i64) }
/// leaves fallen round the leafy trees, the wind stirring them (kit.litter): 28 tries a tree, each kept on its terrace with room for its eddy
pub fn fallen(scene: &mut Scene, parts: &Parts, c: &Carte, b: &Boite, floor: &dyn Fn(f64, f64) -> f64) {
    let fall = |k: &str| -> Option<&'static [u32]> { match k { "tree" => Some(&[0x8A8A30, 0xC8A040, 0x6E7A2E, 0xA86A34]), "birch" => Some(&[0xC8C048, 0xE0B040, 0x9AB848]), "bulbtree" => Some(&[0xF4CAD6, 0xE8A0B8, 0xF8E0E8]), _ => None } }; // the bulb tree's its petals
    let st = sturdy(&parts.props);
    let land = |x: f64, z: f64, zone: Option<&str>, y: f64| c.cell_at(x, z).is_some_and(|k| Some(k.zone) == zone && Carte::walkable(k) && !super::carte::WADE.contains(&k.ty) && !["bridge", "stairs", "passage"].contains(&k.ty))
        && x > b.x0 + 2.0 && x < b.x1 - 2.0 && z > b.z0 + 2.0 && z < b.z1 - 2.0 && (floor(x, z) - y).abs() < 0.5 && !parts.solids.iter().any(|s| x > s.x0 && x < s.x1 && z > s.z0 && z < s.z1 && s.y > y + 0.1)
        && !st.get(&bin(x, z)).is_some_and(|l| l.iter().any(|q| (q[0] - x).powi(2) + (q[2] - z).powi(2) < (q[3] * 0.6 + 0.2).powi(2))); // on its terrace, out of the water, off the steps and anything standing, round the trunks and rocks
    let mut list = vec![];
    for (t, p) in parts.props.iter().filter(|p| fall(p.name).is_some()).enumerate() {
        let (cols, t) = (fall(p.name).unwrap(), t as i32);
        for n in 0..28 {
            let (a, d) = (hash(t, n + 300) * 6.28, 0.6 + hash(n, t + 301) * 3.4 * p.s);
            let (lx, lz, sd) = (p.x + a.cos() * d, p.z + a.sin() * d, hash(t + n, 302));
            let (r, zone) = (0.3 + sd * 0.5, c.cell_at(lx, lz).map(|k| k.zone)); // its eddy as far as 2r away
            if land(lx, lz, zone, p.y) && land(lx - 2.0 * r * (sd * 40.0).cos(), lz - 2.0 * r * (sd * 40.0).sin(), zone, p.y) { list.push((lx, floor(lx, lz), lz, cols[n as usize % cols.len()], sd)); }
        }
    }
    if !list.is_empty() { super::props::litter(scene, &list); }
}

/// the sky's dome and the clouds (vignette.js's weather): the dome a ShaderMaterial the weather tints (monde/meteo.rs), the clouds smooth round puffs, five a cloud, a low
/// heavy layer over the whole map, and the cold's long thin streaks high up; each layer in three fields side by side, the wind carries them, the sky wraps every 640 m
// shortcut: the dome's voxel-sky uniforms (voxelfx.js U) are not written, monde/ draws its own sky from zenith and horizon; the snow (THREE.Points) is monde/'s own too
pub fn sky(scene: &mut Scene) {
    let lin3 = |h: u32| serde_json::json!(lin(h));
    let dome = Materiau { kind: "ShaderMaterial", side: 1, depth_write: false, fog: false, flat: false, uniforms: Some([("zenith".to_string(), lin3(0x4F86C6)), ("horizon".to_string(), lin3(0xD4DEE6)), ("vx".to_string(), serde_json::json!(0))].into_iter().collect()), ..paint(0xffffff) }; // the centre's weather, which the JS's export saw
    scene.add(Objet::mesh(Rc::new(Forme::sphere(380.0, 32, 16, 0.0, 2.0 * PI, 0.0, PI)), Rc::new(dome))).cat = "ciel";
    let mut puffs = vec![];
    for k in 0..185 {
        let (cx, cz, cy, s) = ((hash(k, 1) - 0.5) * 640.0, (hash(k, 2) - 0.5) * 640.0, 40.0 + hash(k, 3) * 14.0, 9.0 + hash(k, 4) * 12.0);
        for p in 0..5 { puffs.push(Forme::icosahedron(s * (0.55 + hash(k, p + 10) * 0.45), 1).scale(1.0, 0.45, 1.0).translate(cx + (p - 2) as f64 * s * 0.75, cy + hash(k, p + 20) * s * 0.25, cz + (hash(k, p + 30) - 0.5) * s)); }
    }
    let lambert = |c: u32, e: u32, depth: bool| Rc::new(Materiau { kind: "MeshLambertMaterial", emissive: lin(e), flat: false, transparent: true, fog: false, depth_write: depth, rough: 1.0, ..paint(c) });
    let mut bands = vec![];
    for k in 0..45 {
        let (cx, cz, cy, l) = ((hash(k, 41) - 0.5) * 640.0, (hash(k, 42) - 0.5) * 640.0, 75.0 + hash(k, 43) * 15.0, 50.0 + hash(k, 44) * 90.0);
        bands.push(Forme::icosahedron(1.0, 1).scale(l, 0.6 + hash(k, 45) * 0.6, 2.5 + hash(k, 46) * 4.0).rotate_y((hash(k, 47) - 0.5) * 0.25).translate(cx, cy, cz));
    }
    for (shape, paint) in [(Forme::merge_geometries(&puffs, false).weld(), lambert(0xDADDE0, 0x6E747B, true)), (Forme::merge_geometries(&bands, false), lambert(0xFFF2F6, 0xD2C2D6, false))] {
        let shape = Rc::new(shape); // welded clouds: 80 faces a puff, not 180
        for dx in [-640.0, 0.0, 640.0] { let o = scene.add(Objet::mesh(shape.clone(), paint.clone())); (o.cat, o.matrix[12]) = ("ciel", dx); }
    }
}

/// vignette.js's world, in its order: the town and the four territories each in its own part of the box, their parts merged, the town's ground, the plane beyond,
/// the canals, the gates, the pads, the ruins, all built; the countryside's rope bridges each apart (pont = its index), the grilles, the heaps, the tunnels, the sky,
/// the fallen leaves. rocks: the meshes smoothWorld rounds (the JS's userData.rock)
/// how far vignette() goes, as the JS's ?lisse=0 / ?batch=0 / ?ao=0: the raw world, smooth-shaded, batched, its AO baked
pub const BRUT: u8 = 0;
pub const LISSE: u8 = 1;
pub const LOTS: u8 = 2;
pub const AO: u8 = 3;
pub struct Vignette { pub scene: Scene, pub parts: Parts, pub rocks: Vec<usize>, pub walls: Vec<Solid>, pub marche: serde_json::Value, pub dangers: serde_json::Value }
pub fn vignette(c: &Carte, built: [bool; 5], x0: f64, z0: f64, x1: f64, z1: f64, stage: u8) -> Vignette {
    let (mut s, mut at) = (Scene::default(), Atelier::new());
    let b = Boite::new(built, x0, z0, x1, z1);
    let (fz1, mx1, cz0) = (z1.min(-55.0), x1.min(-55.0), z0.max(55.0)); // the cold's part of the box: north of the centre; the mountain's, west of it; the countryside's, south
    let mut t = built[0].then(|| town(&mut s, &mut at, c, b.tx0, b.tz0, b.tx1, b.tz1));
    let mut d = built[1].then(|| desert(&mut s, &mut at, c, x0, z0, x1, z1));
    let mut f = built[2].then(|| froid(&mut s, &mut at, c, x0, z0, x1, fz1));
    let mut m = built[3].then(|| montagne(&mut s, &mut at, c, x0, z0, mx1, z1));
    let mut cp = built[4].then(|| campagne(&mut s, &mut at, c, x0, cz0, x1, z1));
    let mut rocks: Vec<usize> = [d.as_ref().map(|d| d.rocks.clone()), f.as_ref().map(|f| f.rocks.clone()), m.as_ref().map(|m| m.rock.clone()), cp.as_ref().map(|c| c.rocks.clone())].into_iter().flatten().flatten().collect();
    rocks.sort();
    let flood = cp.as_ref().and_then(|k| k.flood).map(|k| s.objets[k].mats[0].clone()); // the torrent's water, for its flood (dangers.rs), before the batch moves it
    let take = |p: &mut Parts| std::mem::take(p);
    let lands = [t.as_mut().map(|t| take(&mut t.parts)), d.as_mut().map(|d| take(&mut d.parts)), f.as_mut().map(|f| take(&mut f.parts)), m.as_mut().map(|m| take(&mut m.parts)), cp.as_mut().map(|c| take(&mut c.parts))];
    let mut parts = merge(lands.into_iter().flatten().collect(), built[0]);
    let zone = |z: &str, x: f64, y: f64| match z { "desert" => d.as_ref().map(|d| d.floor(x, y)), "froid" => f.as_ref().map(|f| f.floor(x, y)), "montagne" => m.as_ref().map(|m| m.floor(c, x, y)), "campagne" => cp.as_ref().map(|k| k.floor(x, y)), _ => None };
    let fl = |x: f64, y: f64| floor(c, &zone, x, y);
    if let Some(t) = &t { town_ground(&mut s, c, &b); beyond(&mut s, &b); canals(&mut s, &at, c, &b, &t.decks); } else { beyond(&mut s, &b); }
    let g = gates(&mut parts, &b);
    let pad = pads(&mut parts, c, &b, &fl);
    ruins(&mut parts, c, &b, &fl);
    build(&mut s, &mut at, &parts);
    for (k, br) in cp.as_ref().map_or(&[][..], |c| &c.bridges).iter().enumerate() { // each built apart: a disc through its rails cuts it down into the torrent
        let n0 = s.objets.len();
        build(&mut s, &mut at, &br.parts);
        for o in &mut s.objets[n0..] { o.pont = Some(k); }
    }
    if stage >= LISSE { smooth_world(&mut s, &rocks); }
    if stage >= LOTS { batch(&mut s, &mut rocks); }
    if stage >= AO { bake_ao(&mut s, x0 - 1.0, z0 - 1.0, x1 + 1.0, z1 + 1.0, 2.0, f.is_some().then_some(0x34406e)); } // before the grilles, heaps, tunnels, sky and leaves, as the JS
    let walls = grilles(&mut s, &mut parts, &g);
    heaps(&mut s, &mut parts, c, &b, &fl);
    tunnels(&mut s, &mut parts, c, &b, &fl);
    sky(&mut s);
    fallen(&mut s, &parts, c, &b, &fl);
    let deep = |x: f64, z: f64| c.cell_at(x, z).is_some_and(|k| (["lava", "void", "falls"].contains(&k.ty) && !(k.zone == "montagne" && k.ty == "void" && m.as_ref().is_some_and(|m| m.shore(x, z) > 0.15))) || f.as_ref().is_some_and(|f| f.open(x, z)));
    let soil = |x: f64, z: f64| { let k = c.cell_at(x, z).map(|k| k.zone); if f.as_ref().is_some_and(|f| f.floe(x, z)) { 1 } else if k == Some("froid") && f.as_ref().is_some_and(|f| f.kind(x, z) == "powder") { 2 } else if k == Some("desert") && d.as_ref().is_some_and(|d| d.kind(x, z) == "dune") { 3 } else { 0 } };
    let ropes: Vec<Corde> = cp.as_ref().map_or(vec![], |k| k.bridges.iter().map(|r| Corde { cells: r.cells.clone(), deck: r.deck, solids: r.parts.solids.clone() }).collect());
    let marche = marche(c, &b, &parts, &pad, &ropes, &Sol { floor: &fl, deep: &deep, soil: &soil });
    let floe = |x: f64, z: f64| f.as_ref().is_some_and(|f| f.floe(x, z));
    let dangers = super::dangers::dangers(&super::dangers::Terres { c, b: &b, floor: &fl, floe: &floe, glow: d.as_ref().map(|d| &*d.glow), flood: flood.as_deref(), waves: cp.as_ref().and_then(|k| k.waves.as_deref()), decks: t.as_ref().map_or(&[], |t| &t.decks) });
    Vignette { scene: s, parts, rocks, walls, marche, dangers }
}

/// kit.smoothWorld: the whole world smooth-shaded (user 02/12: « les batiments, le sol, les falaises tout »): every flat-shaded mesh gets normals rounded below a fold
/// of 1.22 rad (a rock's 2.2, its colours blended where its faces meet), welded again; one shape and one material per original, shared as the JS shares them
pub fn smooth_world(scene: &mut Scene, rocks: &[usize]) {
    let (mut gs, mut ms): (HashMap<*const Forme, Rc<Forme>>, HashMap<*const Materiau, Rc<Materiau>>) = (HashMap::new(), HashMap::new());
    for (k, o) in scene.objets.iter_mut().enumerate() {
        if !o.mats.iter().any(|m| m.flat) { continue }
        let rock = rocks.binary_search(&k).is_ok();
        o.geo = gs.entry(Rc::as_ptr(&o.geo)).or_insert_with(|| Rc::new(if rock { blend(o.geo.creased(2.2)) } else { o.geo.creased(1.22) }.weld())).clone();
        for m in &mut o.mats { if m.flat { *m = ms.entry(Rc::as_ptr(m)).or_insert_with(|| Rc::new(Materiau { flat: false, ..(**m).clone() })).clone(); } }
    }
}
/// a rock's colours averaged where its faces meet: the columns and strata fade into each other instead of tiling in flat facets
fn blend(mut g: Forme) -> Forme {
    if g.col.is_empty() { return g }
    let key = |p: [f32; 3]| p.map(|v| round(v as f64 * 100.0) as i64);
    let mut sums: HashMap<[i64; 3], [f64; 4]> = HashMap::new();
    for (p, c) in g.pos.iter().zip(&g.col) { let s = sums.entry(key(*p)).or_insert([0.0; 4]); for i in 0..3 { s[i] += c[i] as f64; } s[3] += 1.0; }
    for (p, c) in g.pos.iter().zip(g.col.iter_mut()) { let s = sums[&key(*p)]; *c = [(s[0] / s[3]) as f32, (s[1] / s[3]) as f32, (s[2] / s[3]) as f32]; }
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fabrique::batir::tests::{census, proche};
    use serde_json::{json, Value};

    // three's getHexString: linear → sRGB, ×255 rounded
    fn hex(c: [f32; 3]) -> String { c.iter().map(|&v| { let v = v as f64; let s = if v < 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }; format!("{:02x}", (s.clamp(0.0, 1.0) * 255.0).round() as u8) }).collect() }
    fn near(a: &str, b: &str) -> bool { (0..3).all(|k| (i64::from_str_radix(&a[k * 2..k * 2 + 2], 16).unwrap() - i64::from_str_radix(&b[k * 2..k * 2 + 2], 16).unwrap()).abs() <= 1) }

    /// the zones built (data-zone, the box -165…165) against temoins/monde-<zone>.json (outils/recenser-monde.mjs: the JS world before smoothWorld,
    /// batch and the AO), mesh by mesh in the scene's order; returns how many meshes the Rust made (the JS's export goes on with the game's: hearts, boons, the orb, debug marks)
    fn compare(name: &str, built: [bool; 5]) -> usize { compare_at(name, built, BRUT) }
    fn compare_at(name: &str, built: [bool; 5], stage: u8) -> usize {
        let mut want: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(format!("{}/temoins/monde-{}.json", env!("CARGO_MANIFEST_DIR"), name)).unwrap()).unwrap();
        want.retain(|w| !(w["cat"] == "eau" && w["mats"][0]["kind"] == "ShaderMaterial" && w["nor"].is_null())); // kit.surf's crests: dangers.json carries them (dangers/), monde/ skips them
        let c = Carte::new();
        let s = vignette(&c, built, -165.0, -165.0, 165.0, 165.0, stage).scene;
        for (n, (o, w)) in s.objets.iter().zip(&want).enumerate() {
            let mut k = census(o);
            if o.cat == "ciel" { // the dome follows the eye and the wind has carried the clouds: their place aside, the shapes alike
                let (kb, wb) = (k["box"].as_array().unwrap().clone(), w["box"].as_array().unwrap());
                for i in 0..3 { let (a, b) = (kb[i + 3].as_f64().unwrap() - kb[i].as_f64().unwrap(), wb[i + 3].as_f64().unwrap() - wb[i].as_f64().unwrap()); assert!((a - b).abs() < 0.01, "{n} ciel taille {a} ≠ {b}"); }
                for key in ["box", "pos"] { k.as_object_mut().unwrap().remove(key); }
                assert!(proche(w, &k), "{n} ciel: {k}\n≠ {w}");
                assert_eq!((o.mats[0].kind, o.mats[0].side, o.mats[0].transparent), (w["mats"][0]["kind"].as_str().unwrap(), w["mats"][0]["side"].as_u64().unwrap() as u8, w["mats"][0]["tr"].as_bool().unwrap()), "{n}");
                continue;
            }
            assert!(proche(w, &k), "{n} {}: {k}\n≠ {w}", o.name);
            for (m, wm) in o.mats.iter().zip(w["mats"].as_array().unwrap()) {
                let got = json!({ "kind": m.kind, "flat": m.flat, "vcol": m.vcol, "side": m.side, "tr": m.transparent, "rough": if wm["rough"].is_null() { Value::Null } else { json!(m.rough) }, "map": m.map.as_ref().map(|t| [t.dessin.w, t.dessin.h]) });
                let shader = m.kind == "ShaderMaterial"; // the water's: its colour and its map in its uniforms (eau.rs, campagne's test)
                assert!(proche(wm, &if shader { json!({ "kind": m.kind, "side": m.side }) } else { got.clone() }) && (shader || near(&hex(m.color), wm["c"].as_str().unwrap())), "{n} matériau {got} {} ≠ {wm}", hex(m.color));
            }
            assert_eq!(o.cat, w["cat"], "{n}");
        }
        let next = &want.get(s.objets.len());
        assert!(next.is_none_or(|w| w["hidden"] == true && w["mats"][0]["c"] == "7fd0ff"), "après le monde, le JS a encore {:?}", next); // the game's own begin with the debug marks
        eprintln!("{}: {} maillages, le JS {}", name, s.objets.len(), want.len());
        s.objets.len()
    }
    #[test]
    fn centre_comme_le_js() { compare("centre", [true, false, false, false, false]); } // what comes after: the debug marks, hearts, boons, the orb, which the JS's export took along with the décor (bonus/, monstres/ draw their own)
    #[test]
    fn desert_seul_comme_le_js() { compare("desert", [false, true, false, false, false]); }
    #[test]
    fn froid_seul_comme_le_js() { compare("froid", [false, false, true, false, false]); }
    #[test]
    fn montagne_seule_comme_le_js() { compare("montagne", [false, false, false, true, false]); }
    #[test]
    fn campagne_seule_comme_le_js() { compare("campagne", [false, false, false, false, true]); }
    #[test]
    fn monde_comme_le_js() { compare("tout", [true; 5]); }
    #[test]
    fn monde_lisse_comme_le_js() { compare_at("tout-lisse", [true; 5], LISSE); } // ?lisse=1&batch=0&ao=0 // the game's: the centre and the four territories, data-zone="centre,desert,froid,montagne,campagne"
    #[test]
    fn monde_lots_comme_le_js() { compare_at("tout-lots", [true; 5], LOTS); } // ?lisse=1&batch=1&ao=0
}
