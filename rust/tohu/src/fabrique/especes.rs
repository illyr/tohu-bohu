// The characters' species (jeu/especes.js, now edited here): LBA fantasy animals standing on two legs, facing +z, feet at 0, two to a territory.
// Each is a rig of pivots (torso, head, ears, arms, legs, tail, weapon) so a limb can be cut, holed, melted or frozen on its own.
// each species: its card, its pieces per pivot (kit geometry and a paint), and `at`: its scale, the hip's height, where the legs, head, ears (and their tilt), arms, tail and weapon (and its turn) hang;
// `shot`, how its weapon flies and wounds (tirs/vol.rs Arme): kind (pierce holes, cut severs, melt, freeze then shatter, blunt crushes and pushes), damage (times the build's power), speed m/s, fall m/s²,
// every s between throws (over the build's rate), size (in flight, over the held weapon's), count and fan (rad between them), lob (rad above the aim), spin rad/s, along (point first), stick,
// sever (a limb hit breaks off at once), area (m: a lobbed one hurts all round where it bursts), back (returns to the hand), cuts (a rope bridge), mouth (spat), keep (the weapon stays in hand),
// trail, burst, splash and goo colours; `pieces`, what flies (else the weapon itself); and `resist`, what its body's matter does to each kind of blow: damage times this.
// Every one wears the violet of the worlds somewhere: a scarf, a cap, a sash, a mantle, a neckerchief, a waistcoat.
// From here the Rust writes what the Chrome exporters made from the JS: assets/tirs.json (ecrire_tirs, outils/exporter-tirs.mjs) and assets/coups.json (ecrire_coups, exporter-coups.mjs).
// Geometry as three.js builds it (formes.rs: f32 attributes, f64 sums in three's order), so the files come out as the JS's.
use super::batir;
use super::formes::{compose, quat_from_unit_vectors, Forme, Mat4, Quat, V3};
use super::kit::round;
use super::maison::{CREAM, WOOD};
use super::textures::VIOLET;
use super::lisse::hypot;
use super::scene::{lin, lin64};
use serde_json::{json, Value};
use std::f64::consts::PI;

// ---- paints: kit.paint, a flat standard material rough 0.9, and what its `extra` changed
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peinture { pub hex: u32, pub emissive: u32, pub intensity: f64, pub rough: f64, pub metal: f64 }
pub const fn paint(hex: u32) -> Peinture { Peinture { hex, emissive: 0, intensity: 1.0, rough: 0.9, metal: 0.0 } }
impl Peinture {
    pub const fn glow(self, emissive: u32, intensity: f64) -> Self { Peinture { emissive, intensity, ..self } }
    pub const fn rough(self, rough: f64) -> Self { Peinture { rough, ..self } }
    pub const fn metal(self, metal: f64) -> Self { Peinture { metal, ..self } }
    // kit.js fuse's plain(): fused with the others into one vertex-coloured mesh; the glowing or shiny ones stay apart
    pub fn plain(&self) -> bool { self.emissive == 0 && self.rough == 0.9 && self.metal == 0.0 }
}
pub const BLACK: Peinture = paint(0x2A1E3A);
pub const WHITE: Peinture = paint(0xFFFFFF);
/// a piece: its geometry and its paint (the JS's [geometry, material])
pub type Piece = (Forme, Peinture);

// ---- the kit's shapes (kit.js B, C, ball, chain, merge; especes.js stick, bone, nail, digits)
pub fn ball(r: f64, d: usize) -> Forme { Forme::icosahedron(r, d) }
#[allow(non_snake_case)]
pub fn C(rt: f64, rb: f64, h: f64, s: usize) -> Forme { Forme::cylinder(rt, rb, h, s, 1, false, 0.0, PI * 2.0) }
/// every edge rounded, a quarter of the thinnest side (the JS's 4th argument was ignored: dropped)
#[allow(non_snake_case)]
pub fn B(w: f64, h: f64, d: f64) -> Forme { Forme::rounded_box(w, h, d, 2, w.min(h).min(d) * 0.25) }
pub fn cone(r: f64, h: f64, s: usize) -> Forme { Forme::cone(r, h, s, 1, false, 0.0, PI * 2.0) }
pub fn rough(g: Forme, amount: f64, seed: i32) -> Forme { batir::rough(&g, amount, seed) }
/// kit.js merge: positions only, one after the other, face normals
pub fn merge(gs: Vec<Forme>) -> Forme {
    let gs: Vec<Forme> = gs.iter().map(|g| { let mut n = g.to_non_indexed(); (n.nor, n.uv, n.col) = (vec![], vec![], vec![]); n.groups.clear(); n }).collect();
    let mut g = Forme::merge_geometries(&gs, false);
    g.compute_vertex_normals();
    g
}
/// [-1, 1].map(f): a left and a right
pub fn sides(f: impl Fn(f64) -> Forme) -> Vec<Forme> { vec![f(-1.0), f(1.0)] }
fn pair(f: impl Fn(f64, i32) -> Vec<Piece>) -> [Vec<Piece>; 2] { [f(-1.0, 0), f(1.0, 1)] }
const UP: V3 = [0.0, 1.0, 0.0];
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn length(a: V3) -> f64 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn unit(a: V3) -> V3 { let l = length(a); let s = 1.0 / if l == 0.0 { 1.0 } else { l }; [a[0] * s, a[1] * s, a[2] * s] } // Vector3.normalize
// a cylinder of s sides from a (r0 thick) to b (r1)
fn along(rt: f64, rb: f64, a: V3, b: V3, s: usize) -> Forme {
    let d = sub(b, a);
    let l = length(d);
    C(rt, rb, l, s).translate(0.0, l / 2.0, 0.0).apply_quaternion(quat_from_unit_vectors(UP, unit(d))).translate(a[0], a[1], a[2])
}
/// kit.js limb, chain: sticks of 7 sides end to end, thinning from r0 to r1
pub fn chain(pts: &[V3], r0: f64, r1: f64) -> Vec<Forme> {
    let n = (pts.len() - 1) as f64;
    (1..pts.len()).map(|k| { let j = (k - 1) as f64; along(r0 + ((r1 - r0) * (j + 1.0)) / n, r0 + ((r1 - r0) * j) / n, pts[k - 1], pts[k], 7) }).collect()
}
/// the arms seen close in first person: sticks of eight sides round at every joint
pub fn stick(a: V3, b: V3, r0: f64, r1: f64) -> Forme { along(r1, r0, a, b, 8) }
pub fn bone(pts: &[V3], r0: f64, r1: f64) -> Forme {
    let r = |k: usize| r0 + ((r1 - r0) * k as f64) / (pts.len() - 1) as f64;
    let balls = pts.iter().enumerate().map(|(k, q)| ball(r(k), 1).translate(q[0], q[1], q[2]));
    merge(balls.chain((1..pts.len()).map(|k| stick(pts[k - 1], pts[k], r(k - 1), r(k)))).collect())
}
pub fn nail(at: V3, dir: V3, r: f64, l: f64) -> Forme { cone(r, l, 5).translate(0.0, l / 2.0, 0.0).apply_quaternion(quat_from_unit_vectors(UP, unit(dir))).translate(at[0], at[1], at[2]) }
/// n digits from a hand at h, spread across x, reaching down and forward: the digits, their tips, the way each points
pub fn digits(h: V3, n: usize, spread: f64, [dx, dy, dz]: V3, r: f64) -> (Vec<Forme>, Vec<V3>, Vec<V3>) {
    let mut all = (vec![], vec![], vec![]);
    for k in 0..n {
        let o = k as f64 - (n as f64 - 1.0) / 2.0;
        let a = [h[0] + o * spread, h[1], h[2]];
        let t = [a[0] + o * dx, a[1] + dy, a[2] + dz];
        all.0.push(stick(a, t, r, r * 0.75)); all.1.push(t); all.2.push([o * dx, dy, dz]);
    }
    all
}
/// a point on a body's front (side 1) or back (−1) face, to stud it
pub fn ellipsoid_z([cx, cy, cz]: V3, [rx, ry, rz]: V3, x: f64, y: f64, side: f64) -> f64 { let (u, v) = ((x - cx) / rx, (y - cy) / ry); cz + side * rz * (1.0 - u * u - v * v).max(0.0).sqrt() }
pub fn glints(r: f64, x: f64, y: f64, z: f64) -> Piece { (merge(sides(|s| ball(r, 0).translate(s * x, y, z))), WHITE) }

// ---- a species
#[derive(Clone, Debug)]
pub struct Card { pub name: &'static str, pub nick: &'static str, pub hue: &'static str, pub home: &'static str, pub body: &'static str, pub weapon: &'static str, pub action: &'static str, pub pouvoir: &'static str, pub tip: Option<&'static str> }
/// where each pivot hangs: legs [x, z] (at the hip's height), head [x, y, z] on the torso, ears [x, y, z, tilt] on the head, arms and tail on the torso,
/// the weapon [x, y, z, rx, ry, rz] written for the left hand, in the right one (or on the torso); held: the walrus' harpoon turned ahead in the eye; lift: the arm raised standing
#[derive(Clone, Debug)]
pub struct At { pub scale: f64, pub hip: f64, pub leg: [f64; 2], pub head: V3, pub ear: [f64; 4], pub arm: V3, pub tail: V3, pub weapon: [f64; 6], pub held: Option<f64>, pub lift: Option<f64>, pub weapon_on_torso: bool }
impl Default for At { fn default() -> Self { At { scale: 1.0, hip: 0.0, leg: [0.0; 2], head: [0.0; 3], ear: [0.0; 4], arm: [0.0; 3], tail: [0.0; 3], weapon: [0.0; 6], held: None, lift: None, weapon_on_torso: false } } }
pub struct Espece {
    pub card: Card, pub at: At,
    pub torso: Vec<Piece>, pub head: Vec<Piece>, pub ear: Option<[Vec<Piece>; 2]>, pub arm: [Vec<Piece>; 2], pub leg: [Vec<Piece>; 2], pub tail: Option<Vec<Piece>>, pub weapon: Vec<Piece>,
    pub shot: Value, pub pieces: Option<Vec<Piece>>, pub resist: Value,
}

// the walrus, of the cold: big and slow, fat on a short pair of legs, two tusks, a violet woollen cap; a harpoon tipped with ice
fn morse() -> Espece {
    let (skin, dark, pad, ivory, cap, brim, strap, wood) = (paint(0x9A7262), paint(0x6E4E44), paint(0xC49A86), paint(0xF2EAD6), paint(VIOLET), paint(CREAM), paint(0x4A3428), paint(WOOD));
    let ice = paint(0x9ADCF0).glow(0x2a6a80, 0.5);
    Espece {
        at: At { scale: 1.3, hip: 0.4, leg: [0.18, 0.0], head: [0.0, 0.8, 0.06], arm: [0.4, 0.58, 0.02], weapon: [0.06, -0.5, 0.12, 0.45, 0.0, 0.0], held: Some(1.2), ..At::default() },
        card: Card { name: "Morse", nick: "Moumoute", hue: "#3E8BFF", home: "Froid", body: "Graisse : gros et lent, encaisse le froid et les coups",
            weapon: "Harpon (glaçant) : le tireur d'élite, lent mais un membre touché se brise net (il faut deux harpons pour un bras ou une jambe de grand gabarit, un seul pour la tête) ; clic droit pour viser",
            action: "La Danse : ceux qui sont tout près dansent 3 s, sans bouger ni tirer", pouvoir: "Dentier à remontoir : un dentier claque des dents, saute sur l'ennemi visé et le mord pièce après pièce 5 s ; il saute pour s'en débarrasser", tip: Some("le bonnet") },
        torso: vec![(rough(ball(0.42, 1), 0.03, 71).scale(1.0, 1.1, 0.85).translate(0.0, 0.4, 0.0), skin), (rough(ball(0.3, 1), 0.02, 72).scale(1.0, 1.1, 0.55).translate(0.0, 0.36, 0.22), pad),
            (C(0.43, 0.43, 0.07, 10).scale(1.0, 1.0, 0.86).rotate_z(0.6).translate(0.0, 0.45, 0.0), strap)],
        head: vec![(rough(ball(0.25, 1), 0.02, 73).scale(1.05, 0.95, 1.0).translate(0.0, 0.14, 0.0), skin), (merge(sides(|s| ball(0.11, 1).scale(1.0, 0.85, 0.9).translate(s * 0.075, 0.06, 0.2))), pad),
            (merge(vec![cone(0.03, 0.28, 5).rotate_x(PI).translate(-0.07, -0.1, 0.25), cone(0.03, 0.28, 5).rotate_x(PI).translate(0.07, -0.1, 0.25)]), ivory),
            (merge([vec![ball(0.04, 0).translate(0.0, 0.13, 0.27)], sides(|s| ball(0.032, 1).scale(0.9, 1.2, 0.6).translate(s * 0.12, 0.22, 0.2))].concat()), BLACK), glints(0.01, 0.11, 0.235, 0.22),
            (merge(vec![C(0.21, 0.25, 0.16, 8).translate(0.0, 0.36, -0.01), ball(0.07, 1).translate(0.0, 0.48, -0.01)]), cap), (C(0.255, 0.26, 0.05, 8).translate(0.0, 0.29, -0.01), brim)],
        ear: None,
        arm: pair(|s, _| { // a flipper, four nails at its edge
            let (_, tips, dirs) = digits([s * 0.06, -0.62, 0.13], 4, 0.04, [0.004, -0.06, 0.02], 0.02);
            vec![(bone(&[[0.0, 0.0, 0.0], [s * 0.06, -0.22, 0.03], [s * 0.06, -0.42, 0.1]], 0.12, 0.085), skin), (rough(ball(0.1, 2), 0.01, 76).scale(1.15, 1.5, 0.5).translate(s * 0.06, -0.56, 0.12), dark),
                (merge(tips.iter().zip(&dirs).map(|(t, d)| nail(*t, *d, 0.014, 0.04)).collect()), ivory)]
        }),
        leg: pair(|s, _| vec![(rough(ball(0.16, 1), 0.02, 74).scale(1.0, 1.2, 1.1).translate(0.0, -0.16, 0.0), skin), (B(0.24, 0.08, 0.34).translate(s * 0.03, -0.36, 0.07), dark)]),
        tail: None,
        weapon: vec![(C(0.025, 0.025, 1.7, 6).translate(0.0, 0.45, 0.0), wood), (C(0.035, 0.035, 0.08, 6).translate(0.0, 1.28, 0.0), strap),
            (merge([vec![cone(0.06, 0.24, 4).translate(0.0, 1.44, 0.0)], sides(|s| B(0.14, 0.03, 0.03).rotate_z(-s * 0.6).translate(s * 0.05, 1.36, 0.0))].concat()), ice)],
        // the harpoon itself, point first, fast and slow to come back (the sniper, zoom on the right button): a limb it hits breaks off at once; it stays where it struck
        shot: json!({ "kind": "freeze", "damage": 40, "speed": 130, "fall": 1, "every": 0.9, "sever": true, "along": true, "stick": true, "trail": 0xbfefff, "burst": 0xdff8ff }),
        pieces: None,
        resist: json!({ "freeze": 0.5, "blunt": 0.8 }), // fat: the cold and the blows
    }
}
// the penguin, of the cold: a small black and white egg on two orange feet, flippers for arms, a violet scarf; a shard of ice in the right flipper
fn manchot() -> Espece {
    let (black, white, orange, scarf) = (paint(0x1E1A2A), paint(0xF4F2EE), paint(0xE8863A), paint(VIOLET));
    let ice = paint(0xB8ECF8).glow(0x3a8aa0, 0.5).rough(0.2);
    Espece {
        at: At { scale: 0.7, hip: 0.12, leg: [0.1, 0.02], head: [0.0, 0.8, 0.0], arm: [0.27, 0.62, 0.0], weapon: [0.07, -0.4, 0.05, 0.4, 0.0, 0.0], ..At::default() },
        card: Card { name: "Manchot", nick: "Glagla", hue: "#B07CFF", home: "Froid", body: "Plumes serrées : petit et rond, glisse vite sur la glace, craint le feu",
            weapon: "Éclats de glace (perçant) : un flot rapide et précis qui traverse les corps, bonus à la tête", action: "Le Glaçon : change l'ennemi visé en bloc de glace 4 s ; poussé, il glisse loin ; pris, tape Espace pour la casser",
            pouvoir: "Bébés manchots : six bébés en file vont serrer l'ennemi visé, chacun gèle la pièce qu'il serre, et le coup suivant la brise", tip: None },
        torso: vec![(rough(ball(0.28, 1), 0.02, 81).scale(1.0, 1.55, 0.9).translate(0.0, 0.4, 0.0), black), (rough(ball(0.24, 1), 0.015, 82).scale(0.92, 1.4, 0.7).translate(0.0, 0.36, 0.09), white),
            (C(0.15, 0.19, 0.07, 8).translate(0.0, 0.78, 0.0), scarf), (B(0.14, 0.04, 0.16).rotate_x(0.5).translate(0.0, 0.08, -0.26), black)],
        head: vec![(rough(ball(0.19, 1), 0.015, 83).translate(0.0, 0.12, 0.0), black), (merge(sides(|s| ball(0.06, 1).scale(1.0, 1.0, 0.4).translate(s * 0.08, 0.15, 0.155))), white),
            (merge(sides(|s| ball(0.03, 1).translate(s * 0.08, 0.15, 0.18))), BLACK), glints(0.009, 0.072, 0.16, 0.205), (cone(0.05, 0.16, 5).rotate_x(PI / 2.0).translate(0.0, 0.08, 0.24), orange)],
        ear: None,
        arm: pair(|s, _| vec![(rough(ball(0.1, 2), 0.006, 41).scale(0.32, 2.1, 0.85).translate(0.0, -0.2, 0.0).rotate_z(s * 0.18), black), // flippers, white beneath
            (ball(0.1, 2).scale(0.2, 1.85, 0.62).translate(-s * 0.014, -0.21, -0.02).rotate_z(s * 0.18), white)]),
        leg: pair(|_, _| vec![(C(0.04, 0.05, 0.1, 6).translate(0.0, -0.04, 0.0), orange), (B(0.13, 0.04, 0.2).translate(0.0, -0.1, 0.06), orange)]),
        tail: None,
        weapon: vec![(Forme::octahedron(0.07, 0).scale(0.8, 2.2, 0.8), ice)],
        shot: json!({ "kind": "pierce", "damage": 14, "size": 1.6, "speed": 45, "fall": 0, "every": 0.17, "along": true, "stick": true, "through": true, "trail": 0xd8f6ff, "burst": 0xe8fbff }), // a stream of shards, one at a time
        pieces: None,
        resist: json!({ "melt": 1.25, "freeze": 0.6 }), // tight feathers: burn (1.5 → 1.25 on 05/12: the weakest in duels, 35 %)
    }
}
// the fennec, of the desert: quick and light; sand fur, cream chest, muzzle and paws, huge ears, a bushy tail tipped black; a violet scarf, a belt, a wooden boomerang striped violet in the right hand
fn fennec() -> Espece {
    let (fur, cream, ear, black, white, scarf, belt, gold, wood) = (paint(0xDDAA66), paint(0xF6E6C8), paint(0xE8A890), paint(0x2A1E3A), paint(0xFFFFFF), paint(VIOLET), paint(0x6A4028), paint(0xE8C050), paint(WOOD));
    Espece {
        at: At { scale: 0.86, hip: 0.56, leg: [0.1, 0.0], head: [0.0, 0.44, 0.0], ear: [0.1, 0.28, -0.02, 0.35], arm: [0.19, 0.33, 0.0], tail: [0.0, 0.08, -0.15], weapon: [0.05, -0.36, 0.08, -1.2, 0.0, 0.3], ..At::default() },
        card: Card { name: "Fennec", nick: "Fenfen", hue: "#FFB13C", home: "Désert", body: "Fourrure : petit, rapide, résiste au froid, se coupe bien", weapon: "Boomerang (tranchant) : revient à la main, coupe membres et tête",
            action: "Le Mirage : deux Fenfen identiques apparaissent et copient chacun de tes pas ; tu prends une des trois places au hasard", pouvoir: "Cactus câlin : un cactus fait un gros câlin à l'ennemi visé, six serrées, piquants plantés partout", tip: Some("les oreilles") },
        torso: vec![(rough(ball(0.2, 1), 0.02, 51).scale(1.0, 1.1, 0.85).translate(0.0, 0.21, 0.0), fur), (rough(ball(0.13, 1), 0.01, 52).scale(1.0, 1.25, 0.6).translate(0.0, 0.21, 0.1), cream),
            (C(0.205, 0.2, 0.06, 8).scale(1.0, 1.0, 0.86).translate(0.0, 0.05, 0.0), belt), (B(0.08, 0.07, 0.03).translate(0.0, 0.05, 0.17), gold),
            (merge(vec![C(0.13, 0.17, 0.08, 8).translate(0.0, 0.4, 0.0), B(0.07, 0.2, 0.03).rotate_z(0.15).translate(0.05, 0.31, -0.15), B(0.07, 0.16, 0.03).rotate_z(-0.2).translate(-0.02, 0.32, -0.15)]), scarf)],
        head: vec![(rough(ball(0.19, 1), 0.015, 53).scale(1.1, 0.95, 1.0).translate(0.0, 0.16, 0.0), fur), (merge(vec![cone(0.1, 0.24, 6).rotate_x(PI / 2.0).translate(0.0, 0.1, 0.24), ball(0.1, 1).scale(1.3, 0.8, 0.9).translate(0.0, 0.09, 0.11)]), cream),
            (merge([vec![ball(0.034, 0).translate(0.0, 0.115, 0.35)], sides(|s| ball(0.045, 1).scale(0.9, 1.3, 0.6).translate(s * 0.085, 0.2, 0.15))].concat()), black), (merge(sides(|s| ball(0.014, 0).translate(s * 0.075, 0.225, 0.175))), white)],
        ear: Some(pair(|_, _| vec![(cone(0.11, 0.38, 4).rotate_y(PI / 4.0).scale(1.0, 1.0, 0.4).translate(0.0, 0.19, 0.0), fur), (cone(0.07, 0.28, 4).rotate_y(PI / 4.0).scale(1.0, 1.0, 0.2).translate(0.0, 0.15, 0.025), ear)])),
        arm: pair(|s, _| { // a padded paw, a gold bracelet
            let h = [s * 0.05, -0.355, 0.065];
            let (toes, tips, dirs) = digits([h[0], h[1] - 0.025, h[2] + 0.03], 4, 0.022, [0.004, -0.025, 0.02], 0.017);
            vec![(merge([vec![bone(&[[0.0, 0.0, 0.0], [s * 0.04, -0.17, 0.01], [s * 0.05, -0.32, 0.05]], 0.065, 0.045)], tips.iter().zip(&dirs).map(|(t, d)| nail(*t, *d, 0.006, 0.025)).collect()].concat()), fur),
                (merge([vec![ball(0.05, 2).scale(1.0, 0.8, 1.1).translate(h[0], h[1], h[2])], toes].concat()), cream), (C(0.054, 0.054, 0.028, 10).rotate_x(-0.25).translate(s * 0.047, -0.29, 0.042), gold)]
        }),
        leg: pair(|_, _| vec![(rough(ball(0.1, 1), 0.01, 54).scale(1.0, 1.5, 1.1).translate(0.0, -0.1, 0.0), fur), (merge(chain(&[[0.0, -0.18, 0.0], [0.0, -0.49, -0.02]], 0.055, 0.04)), fur), (B(0.12, 0.07, 0.22).translate(0.0, -0.525, 0.05), cream)]),
        tail: Some(vec![(merge(vec![rough(ball(0.07, 1), 0.01, 55), rough(ball(0.12, 1), 0.02, 56).scale(0.95, 0.95, 2.0).rotate_x(-0.25).translate(0.0, 0.0, -0.27)]), fur), (rough(ball(0.08, 1), 0.01, 59).scale(1.0, 1.0, 1.3).translate(0.0, 0.08, -0.5), black)]),
        weapon: vec![(merge(sides(|s| B(0.3, 0.03, 0.07).translate(0.13, 0.0, 0.0).rotate_y(s * 0.6))), wood), (merge(sides(|s| B(0.06, 0.035, 0.072).translate(0.2, 0.0, 0.0).rotate_y(s * 0.6))), paint(VIOLET))],
        shot: json!({ "kind": "cut", "damage": 16, "size": 1.3, "speed": 22, "fall": 0, "every": 0.25, "spin": [0, 22, 0], "back": true, "cuts": true, "burst": 0xe0c090 }), // spinning flat, out on a curve and back to the hand
        pieces: None,
        resist: json!({ "freeze": 0.6, "cut": 1.4 }), // fur: warm, but cuts well
    }
}
// the monitor lizard, of the desert: hunched, scaled, a ridge of plates down its back, a long tail dragging, a forked tongue, a violet sash; a ball of fire in its claws
fn varan() -> Espece {
    let (scale, band, belly, claw, sash, tongue) = (paint(0x7E8A5A), paint(0x4E5A3A), paint(0xD0C894), paint(CREAM), paint(VIOLET), paint(0xD86078));
    let (eye, fire, flame) = (paint(0xE8C040).glow(0x403000, 1.0), paint(0xFF8A30).glow(0xff5010, 1.0), paint(0xFFD050).glow(0xffa020, 1.0));
    let lean = |g: Forme| g.rotate_x(0.35).translate(0.0, 0.28, 0.06); // the body tipped forward
    Espece {
        at: At { hip: 0.5, leg: [0.15, -0.02], head: [0.0, 0.56, 0.2], arm: [0.22, 0.42, 0.14], tail: [0.0, 0.04, -0.12], weapon: [0.03, -0.38, 0.17, 0.0, 0.0, 0.0], lift: Some(0.9), ..At::default() }, // the fire held out before it
        card: Card { name: "Varan", nick: "Feufeu", hue: "#FF4A3C", home: "Désert", body: "Écailles : encaisse les piques et les coups, lent à se retourner", weapon: "Boule de feu (brûlant) : tir en cloche, brûle dans la durée ; en plein dessus, fait exploser",
            action: "Le Piment : l'ennemi visé court tout droit 3 s sans pouvoir s'arrêter ; l'eau l'éteint", pouvoir: "Broche à barbecue : l'ennemi visé tourne près de 3 s sur une broche au-dessus des braises, brûlé face après face", tip: None },
        torso: vec![(lean(rough(ball(0.22, 1), 0.02, 92).scale(1.0, 1.55, 0.9)), scale), (lean(rough(ball(0.17, 1), 0.01, 93).scale(0.9, 1.4, 0.6).translate(0.0, -0.02, 0.08)), belly),
            (merge([-0.2, -0.07, 0.06, 0.19].iter().map(|&t| lean(B(0.05, 0.07, 0.07).translate(0.0, t, ellipsoid_z([0.0, 0.0, 0.0], [0.22, 0.34, 0.2], 0.0, t, -1.0)))).collect()), band),
            (merge(vec![C(0.2, 0.21, 0.08, 8).scale(1.0, 1.0, 0.9).translate(0.0, 0.06, 0.03), B(0.1, 0.18, 0.02).translate(0.0, -0.04, 0.22)]), sash)],
        head: vec![(merge(vec![rough(ball(0.12, 1), 0.012, 94).scale(1.0, 0.95, 1.15).translate(0.0, 0.1, 0.06), C(0.05, 0.085, 0.24, 6).rotate_x(PI / 2.0).scale(1.0, 0.75, 1.0).translate(0.0, 0.07, 0.24)]), scale), (B(0.12, 0.04, 0.22).translate(0.0, 0.025, 0.2), belly),
            (merge(sides(|s| B(0.07, 0.03, 0.07).rotate_z(-s * 0.25).translate(s * 0.07, 0.19, 0.11))), band), (merge(sides(|s| ball(0.035, 1).translate(s * 0.1, 0.145, 0.1))), eye),
            (merge([sides(|s| B(0.01, 0.045, 0.02).translate(s * 0.134, 0.145, 0.11)), sides(|s| ball(0.012, 0).translate(s * 0.025, 0.09, 0.355))].concat()), BLACK),
            (merge([vec![B(0.015, 0.008, 0.08).translate(0.0, 0.03, 0.38)], sides(|s| B(0.015, 0.008, 0.07).rotate_y(s * 0.35).translate(s * 0.015, 0.03, 0.44))].concat()), tongue)],
        ear: None,
        arm: pair(|s, _| { // a scaled arm banded dark, four long clawed fingers
            let h = [s * 0.03, -0.31, 0.13];
            let (fingers, tips, dirs) = digits(h, 4, 0.022, [0.015, -0.06, 0.035], 0.013);
            vec![(merge([vec![bone(&[[0.0, 0.0, 0.0], [s * 0.03, -0.14, 0.06], [s * 0.03, -0.28, 0.12]], 0.06, 0.045), ball(0.042, 1).scale(1.25, 0.8, 1.0).translate(h[0], h[1], h[2])], fingers].concat()), scale),
                (merge(vec![C(0.064, 0.064, 0.024, 8).rotate_x(0.4).translate(s * 0.015, -0.08, 0.03), C(0.053, 0.053, 0.022, 8).rotate_x(0.4).translate(s * 0.03, -0.22, 0.095)]), band),
                (merge(tips.iter().zip(&dirs).map(|(t, d)| nail(*t, *d, 0.009, 0.04)).collect()), claw)]
        }),
        leg: pair(|_, _| vec![(rough(ball(0.13, 1), 0.015, 91).scale(1.0, 1.3, 1.2).translate(0.0, -0.08, 0.0), scale), (merge(chain(&[[0.0, -0.18, 0.02], [0.0, -0.3, 0.1], [0.0, -0.47, 0.04]], 0.07, 0.05)), scale),
            (B(0.14, 0.06, 0.2).translate(0.0, -0.47, 0.1), scale), (merge([-1.0, 0.0, 1.0].iter().map(|k| cone(0.02, 0.08, 4).rotate_x(PI / 2.0).translate(k * 0.045, -0.48, 0.23)).collect()), claw)]),
        tail: Some(vec![(merge(chain(&[[0.0, 0.0, 0.0], [0.0, -0.2, -0.3], [0.05, -0.42, -0.6], [0.15, -0.5, -0.95], [0.3, -0.52, -1.2]], 0.14, 0.03)), scale),
            (merge([[0.0, -0.2, -0.3], [0.05, -0.42, -0.6], [0.15, -0.5, -0.95]].iter().enumerate().map(|(k, [x, y, z])| B(0.04, 0.05, 0.05).translate(*x, y + 0.1 - k as f64 * 0.02, *z)).collect()), band)]),
        weapon: vec![(ball(0.09, 1), fire), (cone(0.06, 0.16, 5).translate(0.0, 0.12, 0.0), flame)],
        shot: json!({ "kind": "melt", "damage": 10.5, "size": 2.2, "speed": 17, "fall": 11, "lob": 0.18, "every": 0.3, "area": 3.5, "cuts": true, "trail": 0xff8a30, "burst": 0xffb040, "splash": 0xff6a20, "goo": 0x3a2418 }), // lobbed, it bursts and burns the ground a moment
        pieces: None,
        resist: json!({ "pierce": 0.8, "blunt": 0.8 }), // scales (melt 0.4 → 0.8 → 1 on 05/12: the frog, all acid, lost 83–95 % of their duels)
    }
}
// the ibex, of the mountain: tall and sturdy on hooves, great ridged horns swept back, a beard, a violet sash across the chest; a cut stone in the right hand
fn bouquetin() -> Espece {
    let (fur, dark, cream, horn, hoof, cloth, leather) = (paint(0xA08262), paint(0x6E5440), paint(0xEFE2C8), paint(0xD8C8A0), paint(0x3A3030), paint(VIOLET), paint(0x6A4028));
    Espece {
        at: At { scale: 1.25, hip: 0.82, leg: [0.13, 0.0], head: [0.0, 0.6, 0.05], arm: [0.29, 0.52, 0.0], tail: [0.0, 0.1, -0.2], weapon: [0.05, -0.5, 0.08, 0.0, 0.3, 0.0], ..At::default() },
        card: Card { name: "Bouquetin", nick: "Boumboum", hue: "#A0703C", home: "Montagne", body: "Poil ras et corne : lourd, encaisse les coups, grimpe bien", weapon: "Pierre-tonnerre (contondant) : une grêle de pierres qui écrase et repousse ; ses éclats électrisent",
            action: "Le Ressort : fonce tête baissée, le premier touché part en boule et rebondit 3 fois", pouvoir: "Avalanche de fromages : un cor de guerre, puis dix-huit meules dévalent sur l'ennemi visé et l'écrasent", tip: Some("les cornes") },
        torso: vec![(rough(ball(0.26, 1), 0.025, 102).scale(1.0, 1.25, 0.85).translate(0.0, 0.3, 0.0), fur), (rough(ball(0.17, 1), 0.015, 103).scale(1.0, 1.3, 0.55).translate(0.0, 0.28, 0.13), cream),
            (C(0.27, 0.27, 0.07, 10).scale(1.0, 1.0, 0.86).rotate_z(-0.6).translate(0.0, 0.32, 0.0), cloth), (C(0.2, 0.2, 0.06, 8).scale(1.0, 1.0, 0.86).translate(0.0, 0.08, 0.0), leather)],
        head: vec![(C(0.09, 0.12, 0.16, 6).translate(0.0, 0.04, 0.0), fur), (rough(ball(0.15, 1), 0.015, 104).scale(0.9, 1.0, 1.15).translate(0.0, 0.16, 0.04), fur), (rough(ball(0.085, 1), 0.008, 107).scale(0.8, 0.75, 1.35).translate(0.0, 0.1, 0.17), cream),
            (merge([vec![ball(0.03, 0).translate(0.0, 0.12, 0.275)], sides(|s| ball(0.028, 1).scale(0.9, 1.2, 0.6).translate(s * 0.085, 0.2, 0.15))].concat()), BLACK), glints(0.009, 0.078, 0.21, 0.165),
            (merge([vec![cone(0.04, 0.14, 4).rotate_x(PI).translate(0.0, 0.0, 0.19)], sides(|s| cone(0.035, 0.12, 4).rotate_z(-s * 1.3).translate(s * 0.15, 0.22, 0.0))].concat()), dark),
            (merge([-1.0, 1.0].iter().flat_map(|s| chain(&[[s * 0.05, 0.27, 0.02], [s * 0.08, 0.42, -0.02], [s * 0.1, 0.53, -0.13], [s * 0.11, 0.55, -0.27], [s * 0.1, 0.48, -0.38]], 0.05, 0.02)).collect()), horn)],
        ear: None,
        arm: pair(|s, k| vec![(bone(&[[0.0, 0.0, 0.0], [s * 0.04, -0.2, 0.01], [s * 0.05, -0.38, 0.06]], 0.08, 0.055), fur), (rough(ball(0.068, 1), 0.016, 107 + k).scale(1.0, 0.65, 1.0).translate(s * 0.05, -0.37, 0.065), cream), // a tuft at the wrist, a cloven hoof
            (merge(sides(|d| rough(ball(0.042, 1), 0.006, 105 + k).scale(0.75, 1.15, 1.1).translate(s * 0.05 + d * 0.022, -0.43, 0.075))), hoof)]),
        leg: pair(|_, _| vec![(rough(ball(0.13, 1), 0.015, 101).scale(1.0, 1.5, 1.15).translate(0.0, -0.14, 0.0), fur), (merge(chain(&[[0.0, -0.26, 0.02], [0.0, -0.5, -0.06], [0.0, -0.74, 0.0]], 0.07, 0.05)), dark),
            (C(0.065, 0.085, 0.09, 6).translate(0.0, -0.775, 0.02), hoof)]),
        tail: Some(vec![(cone(0.06, 0.14, 5).rotate_x(-2.2), dark)]),
        weapon: vec![(rough(B(0.24, 0.2, 0.22), 0.03, 106).translate(0.0, -0.06, 0.0), paint(0x8A8270).glow(0x5a4400, 1.0))], // a dark stone lit yellow from within: the thunder, seen in the hoof
        // lobbed, tumbling, it shatters into dust and lightning-yellow sparks, no other weapon yellow (user 04/12: one must see who electrocutes) (the thunder stone: its shards electrocute)
        shot: json!({ "kind": "blunt", "damage": 6.3, "size": 1.8, "speed": 19, "fall": 12, "lob": 0.15, "every": 0.4, "area": 3, "spin": [9, 0, 2], "cuts": true, "trail": 0x9a9080, "burst": 0xb8ac94, "zap": 0xffe14a }),
        pieces: None,
        resist: json!({ "blunt": 0.6, "freeze": 0.55 }), // short hair and horn: takes the blows; the summits' cold too (05/12: the walrus' harpoon won 100 %, then 74–88 % at 0.7, of their duels)
    }
}
// the owl, of the mountain: a round head on an egg of feathers, a pale facial disc, great orange eyes, ear tufts, wings for arms, a violet mantle; a fan of steel-edged feathers in the right wing
fn chouette() -> Espece {
    let (feather, dark, face, chest, beak, mantle, feet, talon) = (paint(0x8A6A50), paint(0x5E4636), paint(0xEADFC8), paint(0xD8C6A6), paint(0xD8A848), paint(VIOLET), paint(0xD8B060), paint(0x3A3030));
    let (iris, blade) = (paint(0xF2B030).glow(0x3a2400, 1.0), paint(0xC8D0DA).metal(0.6).rough(0.3));
    let (c0, r0) = ([0.0, 0.32, 0.14], [0.23, 0.3, 0.1265]);
    Espece {
        at: At { scale: 0.92, hip: 0.22, leg: [0.1, 0.02], head: [0.0, 0.7, 0.0], arm: [0.3, 0.58, 0.0], weapon: [0.06, -0.42, 0.1, 1.3, 1.57, 0.0], ..At::default() },
        card: Card { name: "Chouette", nick: "Houhou", hue: "#FF6FD0", home: "Montagne", body: "Plumes : légère, plane et retombe lentement", weapon: "Plumes-lames (tranchant) : en éventail, coupent membres et tête",
            action: "L'Hypnose : devant elle, la gauche et la droite s'inversent 4 s", pouvoir: "Art contemporain : une plume dessine un pictogramme dans chaque pièce de l'ennemi visé, la tête d'abord", tip: Some("les aigrettes") },
        torso: vec![(rough(ball(0.3, 1), 0.025, 112).scale(1.0, 1.3, 0.9).translate(0.0, 0.36, 0.0), feather), (rough(ball(0.23, 1), 0.015, 113).scale(1.0, 1.3, 0.55).translate(c0[0], c0[1], c0[2]), chest),
            (merge([[-0.08, 0.22], [0.06, 0.3], [-0.03, 0.4], [0.1, 0.18], [0.0, 0.14], [-0.11, 0.34], [0.12, 0.4]].iter().map(|&[x, y]| ball(0.022, 0).scale(1.4, 0.7, 0.5).translate(x, y, ellipsoid_z(c0, r0, x, y, 1.0))).collect()), dark),
            (C(0.2, 0.33, 0.16, 8).scale(1.0, 1.0, 0.9).translate(0.0, 0.66, 0.0), mantle), (merge([-1.0, 0.0, 1.0].iter().map(|k| B(0.07, 0.02, 0.24).rotate_y(k * 0.3).rotate_x(-0.5).translate(k * 0.05, 0.08, -0.28)).collect()), dark)],
        head: vec![(rough(ball(0.25, 1), 0.02, 114).scale(1.1, 0.92, 0.95).translate(0.0, 0.18, 0.0), feather), (ball(0.2, 1).scale(1.15, 1.0, 0.35).translate(0.0, 0.17, 0.17), face),
            (merge(sides(|s| C(0.07, 0.07, 0.03, 10).rotate_x(PI / 2.0).translate(s * 0.085, 0.2, 0.235))), iris), (merge(sides(|s| ball(0.04, 1).scale(1.0, 1.0, 0.5).translate(s * 0.085, 0.2, 0.255))), BLACK), glints(0.012, 0.07, 0.22, 0.27),
            (cone(0.035, 0.1, 4).rotate_x(PI + 0.4).translate(0.0, 0.1, 0.25), beak), (merge(sides(|s| cone(0.05, 0.16, 4).rotate_z(-s * 0.4).translate(s * 0.17, 0.4, 0.0))), dark)],
        ear: None,
        arm: pair(|s, k| vec![ // a wing, its primaries fanned
            (merge([vec![rough(ball(0.14, 2), 0.012, 115 + k).scale(0.38, 1.9, 1.0)], (0..4).map(|j| ball(1.0, 1).scale(0.03, 0.07, 0.035).translate(s * 0.035, -0.3, -0.06 + j as f64 * 0.05)).collect()].concat()).translate(s * 0.02, -0.2, -0.02).rotate_z(s * 0.12), feather),
            (merge((0..5).map(|j| { let j = j as f64; ball(1.0, 1).scale(0.014, 0.11 - (j - 1.5).abs() * 0.012, 0.036).rotate_x(0.18 * (j - 2.0)).translate(s * 0.03, -0.42 + j * 0.018, -0.08 + j * 0.042) }).collect()).rotate_z(s * 0.12), dark)]),
        leg: pair(|_, _| vec![(rough(ball(0.08, 1), 0.01, 111).scale(1.0, 1.3, 1.0).translate(0.0, -0.08, 0.0), chest), (merge([-1.0, 0.0, 1.0].iter().map(|k| B(0.035, 0.035, 0.12).rotate_y(k * 0.4).translate(k * 0.04, -0.2, 0.06)).collect()), feet),
            (merge([-1.0, 0.0, 1.0].iter().map(|k| cone(0.015, 0.05, 4).rotate_x(PI / 2.0 + 0.6).translate(k * 0.065, -0.21, 0.13)).collect()), talon)]),
        tail: None,
        weapon: vec![(merge([-1.0, 0.0, 1.0].iter().map(|k| ball(0.05, 1).scale(0.7, 3.6, 0.12).translate(0.0, 0.22, 0.0).rotate_z(k * 0.4)).collect()), blade),
            (merge([-1.0, 0.0, 1.0].iter().map(|k| B(0.012, 0.3, 0.016).translate(0.0, 0.2, 0.006).rotate_z(k * 0.4)).collect()), dark), (C(0.03, 0.03, 0.1, 6), mantle)],
        shot: json!({ "kind": "cut", "damage": 10, "size": 1.5, "speed": 30, "fall": 1, "every": 0.25, "count": 2, "fan": 0.08, "along": true, "spin": [0, 14, 0], "stick": true, "cuts": true, "trail": 0xe8eef4, "burst": 0xc8d0da }), // two blades at a time, each rolling on itself
        pieces: Some(vec![(ball(0.05, 1).scale(0.7, 3.6, 0.12), blade), (B(0.012, 0.3, 0.016).translate(0.0, 0.0, 0.006), dark)]),
        resist: json!({}), // feathers (burnt 1.5 → 1.25 → 1 on 05/12: the frog's acid won 92–95 % of their duels)
    }
}
// the frog, of the countryside: crouched on folded legs, a wide flat head, eyes on top, a mouth from ear to ear, a violet neckerchief; a gourd of glowing acid at the hip
fn grenouille() -> Espece {
    let (skin, dark, belly, eye, mouth, kerchief, gourd, cork) = (paint(0x6EA040), paint(0x3E6A2A), paint(0xE6DE9E), paint(0xD8E060), paint(0x3A2A30), paint(VIOLET), paint(0xB08048), paint(WOOD));
    let acid = paint(0x9AF060).glow(0x40a020, 0.8);
    let (c0, r0) = ([0.0, 0.22, 0.0], [0.31, 0.27, 0.2565]);
    Espece {
        at: At { scale: 0.8, hip: 0.32, leg: [0.17, -0.04], head: [0.0, 0.44, 0.06], arm: [0.28, 0.34, 0.06], weapon: [0.3, 0.12, 0.02, 0.0, 0.0, 0.0], weapon_on_torso: true, ..At::default() },
        card: Card { name: "Grenouille", nick: "Croacroa", hue: "#5CE05C", home: "Campagne", body: "Peau nue : saute haut et loin, craint le froid", weapon: "Crachat d'acide (brûlant) : en cloche, fait fondre un membre ; à la tête, volatilise",
            action: "La Gonfle : l'ennemi visé gonfle 6 s, énorme, lent et facile à toucher ; chaque saut le dégonfle", pouvoir: "Écureuil enragé : un écureuil bondit sur l'ennemi visé et le mord de pièce en pièce 5 s ; il saute pour s'en débarrasser", tip: None },
        torso: vec![(rough(ball(0.27, 1), 0.02, 122).scale(1.15, 1.0, 0.95).translate(c0[0], c0[1], c0[2]), skin), (rough(ball(0.2, 1), 0.015, 123).scale(1.1, 1.0, 0.55).translate(0.0, 0.18, 0.12), belly),
            (merge([[-0.12, 0.3], [0.1, 0.36], [0.03, 0.2], [-0.06, 0.42], [0.18, 0.24]].iter().map(|&[x, y]| ball(0.045, 0).scale(1.0, 1.0, 0.4).translate(x, y, ellipsoid_z(c0, r0, x, y, -1.0))).collect()), dark),
            (merge(vec![C(0.17, 0.2, 0.05, 8).translate(0.0, 0.45, 0.0), cone(0.12, 0.14, 4).rotate_x(PI).rotate_y(PI / 4.0).scale(1.0, 1.0, 0.4).translate(0.0, 0.38, 0.2)]), kerchief)],
        head: vec![(rough(ball(0.23, 1), 0.02, 124).scale(1.3, 0.6, 1.0).translate(0.0, 0.06, 0.02), skin), (ball(0.2, 1).scale(1.3, 0.4, 0.95).translate(0.0, 0.0, 0.04), belly),
            (Forme::cylinder(0.3, 0.3, 0.014, 16, 1, true, -1.3, 2.6).scale(1.0, 1.0, 0.78).translate(0.0, 0.035, 0.02), mouth),
            (merge(sides(|s| ball(0.085, 1).translate(s * 0.14, 0.17, 0.06))), skin), (merge(sides(|s| ball(0.07, 1).translate(s * 0.15, 0.19, 0.1))), eye), (merge(sides(|s| B(0.07, 0.025, 0.02).translate(s * 0.155, 0.19, 0.17))), BLACK)],
        ear: None,
        arm: pair(|s, _| { // long fingers with round sticky pads, dark spots
            let h = [s * 0.04, -0.255, 0.11];
            let (fingers, tips, _) = digits(h, 4, 0.024, [0.016, -0.05, 0.028], 0.009);
            vec![(merge([vec![bone(&[[0.0, 0.0, 0.0], [s * 0.05, -0.12, 0.06], [s * 0.04, -0.24, 0.1]], 0.05, 0.035), ball(0.03, 1).scale(1.25, 0.7, 1.1).translate(h[0], h[1], h[2])], fingers].concat()), skin),
                (merge([tips.iter().map(|t| ball(0.016, 1).translate(t[0], t[1], t[2])).collect::<Vec<_>>(), [[0.02, -0.06, 0.045], [-0.015, -0.15, 0.08]].iter().map(|[x, y, z]| ball(0.016, 1).scale(1.0, 1.0, 0.4).translate(s * 0.03 + x, *y, *z)).collect()].concat()), dark)]
        }),
        leg: pair(|s, _| vec![(rough(ball(0.13, 1), 0.015, 121).scale(1.1, 0.9, 1.4).translate(s * 0.03, -0.08, 0.02), skin), (merge(chain(&[[s * 0.05, -0.12, 0.12], [s * 0.06, -0.26, -0.06]], 0.065, 0.045)), skin),
            (B(0.15, 0.04, 0.28).translate(s * 0.06, -0.3, 0.06), skin), (merge([-1.0, 0.0, 1.0].iter().map(|k| ball(0.025, 0).translate(s * 0.06 + k * 0.05, -0.3, 0.21)).collect()), dark)]),
        tail: None,
        weapon: vec![(merge(vec![ball(0.08, 1).translate(0.0, -0.04, 0.0), ball(0.05, 1).translate(0.0, 0.06, 0.0)]), gourd), (C(0.02, 0.025, 0.04, 6).translate(0.0, 0.12, 0.0), cork), (C(0.082, 0.082, 0.03, 8).translate(0.0, -0.04, 0.0), acid)],
        shot: json!({ "kind": "melt", "damage": 25, "size": 2, "speed": 15, "fall": 12, "lob": 0.2, "every": 0.25, "area": 3, "mouth": true, "keep": true, "trail": 0x9af060, "burst": 0xb8ff80, "splash": 0x7ad040 }), // spat from the mouth, the gourd stays in hand
        pieces: Some(vec![(rough(ball(0.09, 1), 0.015, 131), acid)]),
        resist: json!({ "freeze": 1.6 }), // bare skin: dreads the cold
    }
}
// the rabbit, of the countryside: cream fur, long ears, big feet, a violet waistcoat with gold buttons, a quiver of quills on its back; a fan of quills in the right hand
fn lapin() -> Espece {
    let (fur, back, pink, vest, button, quiver, quill) = (paint(0xE8E0D4), paint(0xA89888), paint(0xE8A0A8), paint(VIOLET), paint(0xE8C050), paint(0x6A4028), paint(0x3A3040));
    let (c0, r0, up) = ([0.0, 0.22, 0.0], [0.2, 0.24, 0.176], [-(0.4f64).sin(), (0.4f64).cos()]);
    Espece {
        at: At { scale: 0.92, hip: 0.46, leg: [0.11, -0.03], head: [0.0, 0.46, 0.02], ear: [0.07, 0.29, -0.02, 0.15], arm: [0.19, 0.36, 0.0], tail: [0.0, 0.06, -0.19], weapon: [0.04, -0.34, 0.08, 0.7, 0.0, -0.25], held: Some(0.9), ..At::default() },
        card: Card { name: "Lapin", nick: "Pinpin", hue: "#F5F5F5", home: "Campagne", body: "Fourrure épaisse : rapide, de grands bonds, fragile", weapon: "Piquants (perçant) : une gerbe continue qui se plante dans le premier corps, bonus à la tête",
            action: "Le Chapeau : un pouf de fumée, et il échange sa place avec l'ennemi visé ; un mur entre les deux l'arrête", pouvoir: "Poupée vaudou : six épingles plantées dans une poupée, chacune pique l'ennemi visé au même endroit (la tête compte double)", tip: Some("les oreilles") },
        torso: vec![(rough(ball(0.2, 1), 0.02, 132).scale(1.0, 1.2, 0.88).translate(c0[0], c0[1], c0[2]), vest), (rough(ball(0.13, 1), 0.01, 133).scale(0.8, 1.4, 0.6).translate(0.0, 0.24, 0.1), fur),
            (merge([0.14, 0.24, 0.34].iter().map(|&y| ball(0.018, 0).translate(0.09, y, ellipsoid_z(c0, r0, 0.09, y, 1.0))).collect()), button),
            (C(0.06, 0.05, 0.42, 6).rotate_z(0.4).translate(-0.04, 0.3, -0.2), quiver), (merge([-0.03, 0.0, 0.03].iter().map(|k| cone(0.015, 0.16, 4).rotate_z(0.4).translate(-0.04 + up[0] * 0.29 + k, 0.3 + up[1] * 0.29, -0.2 + k)).collect()), quill)],
        head: vec![(rough(ball(0.17, 1), 0.015, 135).scale(1.0, 0.95, 1.0).translate(0.0, 0.15, 0.0), fur), (merge(sides(|s| ball(0.065, 1).translate(s * 0.05, 0.08, 0.13))), WHITE), (ball(0.025, 0).translate(0.0, 0.12, 0.19), pink),
            (B(0.05, 0.05, 0.015).translate(0.0, 0.03, 0.17), WHITE), (merge(sides(|s| ball(0.04, 1).scale(0.9, 1.3, 0.6).translate(s * 0.08, 0.19, 0.13))), BLACK), glints(0.011, 0.07, 0.205, 0.155)],
        ear: Some(pair(|_, _| vec![(rough(ball(0.07, 1), 0.008, 136).scale(0.9, 3.6, 0.45).translate(0.0, 0.24, 0.0), back), (ball(0.05, 1).scale(0.8, 3.2, 0.3).translate(0.0, 0.24, 0.02), pink)])),
        arm: pair(|s, _| { // a fluffy white paw, three toes
            let h = [s * 0.04, -0.32, 0.07];
            vec![(bone(&[[0.0, 0.0, 0.0], [s * 0.03, -0.15, 0.02], [s * 0.04, -0.29, 0.06]], 0.055, 0.04), fur),
                (merge([vec![rough(ball(0.048, 2), 0.008, 137).scale(1.0, 0.85, 1.15).translate(h[0], h[1], h[2])], [-1.0, 0.0, 1.0].iter().map(|o| ball(0.019, 1).translate(h[0] + o * 0.022, h[1] - 0.03, h[2] + 0.035)).collect()].concat()), WHITE)]
        }),
        leg: pair(|_, _| vec![(rough(ball(0.12, 1), 0.015, 131).scale(1.0, 1.35, 1.25).translate(0.0, -0.12, 0.0), fur), (merge(chain(&[[0.0, -0.26, -0.02], [0.0, -0.42, -0.04]], 0.05, 0.04)), fur), (B(0.13, 0.07, 0.34).translate(0.0, -0.425, 0.08), fur)]),
        tail: Some(vec![(rough(ball(0.08, 1), 0.01, 134), WHITE)]),
        weapon: vec![(merge([-1.0, 0.0, 1.0].iter().map(|k| cone(0.018, 0.3, 4).translate(0.0, 0.15, 0.0).rotate_z(k * 0.3)).collect()), quill)],
        shot: json!({ "kind": "pierce", "damage": 5, "size": 1.8, "speed": 38, "fall": 3, "every": 0.2, "count": 2, "fan": 0.07, "along": true, "stick": true, "burst": 0xd8d0c8 }), // a spray, two at a time
        pieces: Some(vec![(cone(0.018, 0.3, 4), quill)]),
        resist: json!({ "freeze": 0.6, "pierce": 1.3, "cut": 1.3, "blunt": 1.3 }), // thick fur, but frail
    }
}
/// the 8 species, especes.js SPECIES's order (the JS's embody(k + 1), heros/jeu.json's)
pub fn especes() -> Vec<Espece> { vec![morse(), manchot(), fennec(), varan(), bouquetin(), chouette(), grenouille(), lapin()] }

/// the three builds, from the body's height: the big take more and hit harder but fire less often and make a bigger target, the small the other way round
/// (shortcut: numbers guessed, to tune once bots fight)
pub struct Build { pub name: &'static str, pub below: f64, pub life: f64, pub power: f64, pub rate: f64 }
pub const BUILDS: [Build; 3] = [Build { name: "Petit", below: 1.0, life: 60.0, power: 0.6, rate: 1.4 }, Build { name: "Moyen", below: 2.0, life: 100.0, power: 1.0, rate: 1.0 },
    Build { name: "Grand", below: f64::INFINITY, life: 180.0, power: 1.5, rate: 0.7 }];

// ---- the rig (especes.js build, kit.js rig, fuse, soften): each pivot its place and turn (Euler XYZ), its meshes
pub struct Pivot { pub pos: V3, pub rot: V3, pub mailles: Vec<Piece> }
/// a body built: every pivot as the JS's, the plain pieces of each fused into one vertex-coloured mesh (paint WHITE, colours in Forme.col) and softened
pub struct Corps { pub scale: f64, pub torso: Pivot, pub head: Pivot, pub ears: Vec<Pivot>, pub arms: [Pivot; 2], pub legs: [Pivot; 2], pub tail: Option<Pivot>, pub weapon: Pivot, pub weapon_on_torso: bool,
    pub hip: f64, pub eye: f64, pub lift: f64, pub height: f64, pub build: &'static Build, pub held: Option<f64> }
// fuse: two plain pieces or more become one mesh, their colours in the vertices, the others after it; then soften (toCreasedNormals 1.22)
pub fn fuse(pieces: &[Piece]) -> Vec<Piece> {
    let flat: Vec<&Piece> = pieces.iter().filter(|p| p.1.plain()).collect();
    let all: Vec<Piece> = if flat.len() < 2 { pieces.to_vec() } else {
        let gs: Vec<Forme> = flat.iter().map(|(g, m)| {
            let mut n = g.to_non_indexed();
            (n.uv, n.groups) = (vec![], vec![]);
            if n.nor.is_empty() { n.compute_vertex_normals(); }
            n.col = vec![lin(m.hex); n.pos.len()];
            n
        }).collect();
        std::iter::once((Forme::merge_geometries(&gs, false), WHITE)).chain(pieces.iter().filter(|p| !p.1.plain()).cloned()).collect()
    };
    all.into_iter().map(|(g, m)| (g.creased(1.22), m)).collect()
}
fn pivot(pieces: &[Piece], pos: V3) -> Pivot { Pivot { pos, rot: [0.0; 3], mailles: fuse(pieces) } }
// three's Euler (XYZ, or YXZ) → Quaternion.setFromEuler
pub(super) fn euler([x, y, z]: V3, yxz: bool) -> Quat {
    let (c1, c2, c3, s1, s2, s3) = ((x / 2.0).cos(), (y / 2.0).cos(), (z / 2.0).cos(), (x / 2.0).sin(), (y / 2.0).sin(), (z / 2.0).sin());
    let k = if yxz { -1.0 } else { 1.0 };
    [s1 * c2 * c3 + c1 * s2 * s3, c1 * s2 * c3 - s1 * c2 * s3, c1 * c2 * s3 + k * s1 * s2 * c3, c1 * c2 * c3 - k * s1 * s2 * s3]
}
// Matrix4.multiplyMatrices, its sums in three's order
fn mul(a: &Mat4, b: &Mat4) -> Mat4 { std::array::from_fn(|i| { let (c, r) = (i / 4, i % 4); a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3] }) }
// Vector3.applyMatrix4
fn app(e: &Mat4, [x, y, z]: V3) -> V3 {
    let w = 1.0 / (e[3] * x + e[7] * y + e[11] * z + e[15]);
    [(e[0] * x + e[4] * y + e[8] * z + e[12]) * w, (e[1] * x + e[5] * y + e[9] * z + e[13]) * w, (e[2] * x + e[6] * y + e[10] * z + e[14]) * w]
}
fn matrice(p: &Pivot) -> Mat4 { compose(p.pos, euler(p.rot, false), [1.0; 3]) }
fn d3(p: [f32; 3]) -> V3 { [p[0] as f64, p[1] as f64, p[2] as f64] }
// Box3 round the meshes' positions (Box3.setFromObject at rest: their geometries' boxes)
fn boite(ms: &[&Piece]) -> (V3, V3) {
    ms.iter().flat_map(|(g, _)| g.pos.iter()).fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| { let p = d3(*p); (std::array::from_fn(|i| lo[i].min(p[i])), std::array::from_fn(|i| hi[i].max(p[i]))) })
}

impl Corps {
    /// especes.js build: the rig as built (the ears tilted, the weapon in the right hand, arms[0], or on the torso), its height without what it holds, its build
    pub fn new(f: &Espece) -> Corps {
        let a = &f.at;
        let side = |k: usize| if k == 1 { 1.0 } else { -1.0 };
        let ears = f.ear.as_ref().map_or(vec![], |e| (0..2).map(|k| { let s = side(k); Pivot { rot: [0.0, 0.0, -s * a.ear[3]], ..pivot(&e[k], [s * a.ear[0], a.ear[1], a.ear[2]]) } }).collect());
        let [wx, wy, wz, rx, ry, rz] = a.weapon;
        let mut c = Corps {
            scale: a.scale, torso: pivot(&f.torso, [0.0, a.hip, 0.0]), head: pivot(&f.head, a.head), ears,
            arms: std::array::from_fn(|k| pivot(&f.arm[k], [side(k) * a.arm[0], a.arm[1], a.arm[2]])), legs: std::array::from_fn(|k| pivot(&f.leg[k], [side(k) * a.leg[0], a.hip, a.leg[1]])),
            tail: f.tail.as_ref().map(|t| pivot(t, a.tail)), weapon: Pivot { rot: [rx, -ry, -rz], ..pivot(&f.weapon, [-wx, wy, wz]) }, weapon_on_torso: a.weapon_on_torso,
            hip: a.hip, eye: (a.hip + a.head[1] + 0.17) * a.scale, lift: if a.weapon_on_torso { 0.0 } else { a.lift.unwrap_or(0.15) }, height: 0.0, build: &BUILDS[0], held: a.held,
        };
        let g = compose([0.0; 3], [0.0, 0.0, 0.0, 1.0], [a.scale; 3]);
        c.height = c.pivots(&g, false).iter().flat_map(|(m, p)| p.mailles.iter().flat_map(move |(g, _)| g.pos.iter().map(move |q| app(m, d3(*q))[1]))).fold(f64::NEG_INFINITY, f64::max); // Box3 precise
        c.build = BUILDS.iter().find(|b| c.height < b.below).unwrap();
        c
    }
    /// every pivot with its matrix from g down (three's matrixWorld with g the body's): torso, head, ears, arms, legs, tail, then the weapon if asked
    pub fn pivots(&self, g: &Mat4, weapon: bool) -> Vec<(Mat4, &Pivot)> {
        let t = mul(g, &matrice(&self.torso));
        let h = mul(&t, &matrice(&self.head));
        let mut v = vec![(t, &self.torso), (h, &self.head)];
        v.extend(self.ears.iter().map(|e| (mul(&h, &matrice(e)), e)));
        v.extend(self.arms.iter().map(|a| (mul(&t, &matrice(a)), a)));
        v.extend(self.legs.iter().map(|l| (mul(g, &matrice(l)), l)));
        v.extend(self.tail.iter().map(|q| (mul(&t, &matrice(q)), q)));
        if weapon { let on = if self.weapon_on_torso { t } else { mul(&t, &matrice(&self.arms[0])) }; v.push((mul(&on, &matrice(&self.weapon)), &self.weapon)); }
        v
    }
    /// especes.js pose at time u: gait 0 standing (breathing, looking round, ears turning, tail swaying), 1 walking
    // shortcut: two legs only; the one-legged hop (especes.js's foot.length === 1) waits for the lot that cuts legs off the Rust's own bodies
    pub fn pose(&mut self, u: f64, gait: f64) {
        let (w, breath) = ((u * 9.0).sin() * gait, (u * 2.0).sin() * (1.0 - gait));
        for (k, l) in self.legs.iter_mut().enumerate() { l.rot[0] = (if k == 1 { -w } else { w }) * 0.6; }
        for (k, a) in self.arms.iter_mut().enumerate() { a.rot[0] = (if k == 1 { w } else { -w }) * 0.5 - if k == 1 { 0.0 } else { self.lift * (1.0 - gait) }; }
        self.torso.pos[1] = self.hip + (u * 9.0).cos().abs() * 0.035 * gait + breath * 0.006;
        self.torso.rot[0] = 0.12 * gait;
        self.head.rot[0] = -0.1 * gait + breath * 0.03;
        self.head.rot[1] = (u * 0.7).sin() * 0.35 * (1.0 - gait);
        for (k, e) in self.ears.iter_mut().enumerate() { e.rot[0] = ((u * 1.3 + k as f64 * 2.0).sin() - 0.85).max(0.0) * -2.0; } // now and then one turns back, listening
        if let Some(t) = &mut self.tail { t.rot[1] = (u * if gait > 0.5 { 9.0 } else { 1.6 }).sin() * 0.3; t.rot[0] = 0.25 * gait; }
    }
    /// vignette.js reachOf: how far its limbs (and what they hold) reach from its middle, in its own frame, its scale left out
    pub fn reach(&self) -> f64 {
        let id = compose([0.0; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3]);
        let mut m = 0f64;
        for (mw, p) in self.pivots(&id, true) { for (g, _) in &p.mailles {
            let (lo, hi) = boite(&[&(g.clone(), WHITE)]);
            let c: V3 = std::array::from_fn(|i| (lo[i] + hi[i]) * 0.5);
            let r = g.pos.iter().map(|q| { let q = d3(*q); (c[0] - q[0]).powi(2) + (c[1] - q[1]).powi(2) + (c[2] - q[2]).powi(2) }).fold(0.0, f64::max).sqrt(); // computeBoundingSphere
            let w = app(&mw, c);
            m = m.max(hypot(&[w[0], w[2]]) + r);
        } }
        m
    }
}

// ---- the files the game loads
fn n(v: f64) -> Value { if v.fract() == 0.0 && v.abs() < 1e15 { json!(v as i64) } else { json!(v) } } // as JSON.stringify writes it: 40, not 40.0
fn r5(v: f64) -> Value { n(round(v * 1e5) / 1e5) }
fn points(g: &Forme) -> Value { Value::Array(g.to_non_indexed().pos.iter().flat_map(|p| p.iter().map(|&v| r5(v as f64))).collect()) }
fn rgb(c: [f64; 3]) -> Value { json!(c.map(n)) }
// vignette.js model(): the weapon (or what flies) held by its middle, or by its point when it flies point first; the thunder stone glowing from within, cracked with lightning
fn model(e: &Espece) -> Vec<Value> {
    let ms = fuse(e.pieces.as_ref().unwrap_or(&e.weapon));
    let (lo, hi) = boite(&ms.iter().collect::<Vec<_>>());
    let c: V3 = std::array::from_fn(|i| (lo[i] + hi[i]) * 0.5);
    let along = e.shot["along"] == true;
    let off = translation_of([-c[0], if along { -hi[1] } else { -c[1] }, -c[2]]);
    let zap = e.shot["zap"].as_u64().map(|z| z as u32);
    let mut out: Vec<Value> = ms.iter().map(|(g, m)| {
        let em = match zap { Some(z) => lin64(z).map(|v| v * 0.35), None => lin64(m.emissive) };
        json!({ "p": points(&g.clone().apply_matrix4(&off)), "c": rgb(lin64(m.hex)), "e": rgb(em), "unlit": false })
    }).collect();
    if let Some(z) = zap {
        let sz: V3 = std::array::from_fn(|i| (hi[i] - lo[i]) * 0.5);
        for k in 0..6usize { // a zigzag on each face, a little off true
            let (ax, sg) = (k >> 1, if k & 1 == 1 { 1.0 } else { -1.0 });
            let mut p = [0.0; 3];
            p[ax] = sg * (sz[ax] + 0.012);
            let r = match ax { 0 => [0.0, PI / 2.0, 0.0], 1 => [PI / 2.0, 0.0, 0.0], _ => [0.0; 3] };
            let zm = compose(p, qmul(euler(r, false), axis_z(k as f64 * 1.1)), [1.0; 3]); // rotateZ
            for j in 0..3 {
                let l = compose([(j as f64 - 1.0) * 0.08, (if j % 2 == 1 { 0.025 } else { -0.025 }) + ((k % 3) as f64 - 1.0) * 0.02, 0.0], euler([0.0, 0.0, if j % 2 == 1 { -0.6 } else { 0.6 }], false), [1.0; 3]);
                out.push(json!({ "p": points(&Forme::cuboid(0.11, 0.014, 0.014, 1, 1, 1).apply_matrix4(&mul(&zm, &l))), "c": rgb(lin64(z)), "e": rgb([0.0; 3]), "unlit": true }));
            }
        }
    }
    out
}
fn translation_of(p: V3) -> Mat4 { compose(p, [0.0, 0.0, 0.0, 1.0], [1.0; 3]) }
fn axis_z(a: f64) -> Quat { [0.0, 0.0, (a / 2.0).sin(), (a / 2.0).cos()] } // Quaternion.setFromAxisAngle(z)
fn qmul([ax, ay, az, aw]: Quat, [bx, by, bz, bw]: Quat) -> Quat {
    [ax * bw + aw * bx + ay * bz - az * by, ay * bw + aw * by + az * bx - ax * bz, az * bw + aw * bz + ax * by - ay * bx, aw * bw - ax * bx - ay * by - az * bz]
}
// vignette.js PAW, GRIP: how the paw in the eye reaches (raised, turned in), where the hand lands in the eye's frame, the arm's length to it; the fists turned half round
const PAW: [f64; 6] = [-2.2, 0.15, 0.3, -0.26, -0.8, 0.42];
const GRIP: [(&str, [f64; 2]); 3] = [("Morse", [-2.95, PI]), ("Lapin", [-2.95, PI]), ("Fennec", [-2.95, PI])];
// where the walker's throw leaves, in the camera's frame (exporter-tirs.mjs: looking up 20° at the sky, standing): the weapon in the eye's paw (vignette.js embody, copy, pose, hand),
// the smooth paw k× as big and k× as far, brought back by the body's scale; the frog spits 10 cm under the eye
// shortcut: the paw's breath (±6 mm a second, sin(2t)) and the look's sway are left out: the JS's file caught them at whatever time it ran
fn grip(e: &Espece, c: &Corps) -> [f64; 3] {
    if e.shot["mouth"] == true { let p = 20f64.to_radians(); return app(&compose([0.0; 3], euler([-p, 0.0, 0.0], false), [1.0; 3]), [0.0, -0.1, 0.0]); } // Rᵀ: the eye's turn undone
    let [rx, rz, gx, gy, gz, reach] = PAW;
    let hand = boite(&c.arms[0].mailles.iter().collect::<Vec<_>>()).0[1]; // shortcut (the JS's): the arm's lowest point taken as the hand
    let t = compose([0.0; 3], euler([0.0, PI, 0.0], false), [1.0; 3]); // the character faces +z, the eye −z
    let at = |r: V3| app(&mul(&t, &compose([0.0; 3], euler(r, false), [1.0; 3])), [0.0, hand, 0.0]);
    let g = at([rx, 0.0, rz]);
    let k = reach / length(g);
    let gp = GRIP.iter().find(|(n, _)| *n == e.card.name).map(|x| x.1);
    let (h, paw) = match gp { Some([a, b]) => (at([a, b, -rz]), [a, b, -rz]), None => (g, [rx, 0.0, rz]) };
    let slot = compose([gx - h[0] * k, gy - h[1] * k, gz - h[2] * k], euler([0.0, PI, 0.0], false), [k; 3]);
    let w = app(&mul(&slot, &compose([0.0; 3], euler(paw, false), [1.0; 3])), c.weapon.pos);
    w.map(|v| v * c.scale / k)
}
/// assets/tirs.json (outils/exporter-tirs.mjs): each species' shot, build, resistances, its thrown weapon's model, where its throw leaves the eye's paw; the bots' level (Normal), the test disc
pub fn tirs() -> Value {
    let especes: Vec<Value> = especes().iter().map(|e| {
        let c = Corps::new(e);
        let size = c.scale * e.shot["size"].as_f64().unwrap_or(1.0);
        json!({ "name": e.card.name, "shot": e.shot, "build": { "name": c.build.name, "life": n(c.build.life), "power": n(c.build.power), "rate": n(c.build.rate) }, "resist": e.resist,
            "size": n(size), "model": model(e), "grip": grip(e, &c).map(n) })
    }).collect();
    let l = crate::bots::Niveau::de("normal");
    let f = |v: f32| n(v.to_string().parse().unwrap()); // the f32 as written: 2.4, not 2.4000000953674316
    json!({ "especes": especes, "disc": { "kind": "cut", "damage": 20, "speed": 24, "fall": 0, "every": 0.2, "spin": [0, 25, 0], "cuts": true, "life": 3 },
        "niveau": { "sight": f(l.sight), "slow": f(l.slow), "off": f(l.off), "act": f(l.act), "react": f(l.react) } })
}
/// assets/coups.json (outils/exporter-coups.mjs): each species' limbs as shots meet them (torso head arm0 arm1 leg0 leg1 tail, each its meshes in its own frame; the tail's place
/// on the torso), its height and reach; the bots as the JS's dummies stood, posed at u = 0 or 1.3 (the second of each home)
pub fn coups() -> Value {
    let especes: Vec<Value> = especes().iter().enumerate().map(|(i, e)| {
        let mut c = Corps::new(e);
        c.pose((i % 2) as f64 * 1.3, 0.0);
        let membre = |p: &Pivot, queue: bool| json!({ "queue": if queue { Value::Array(matrice(p).iter().map(|&v| r5(v)).collect()) } else { Value::Null },
            "meshes": p.mailles.iter().map(|(g, _)| json!({ "p": points(g), "side": 0 })).collect::<Vec<_>>() });
        let mut membres = vec![membre(&c.torso, false), membre(&c.head, false), membre(&c.arms[0], false), membre(&c.arms[1], false), membre(&c.legs[0], false), membre(&c.legs[1], false)];
        membres.push(c.tail.as_ref().map_or(Value::Null, |t| membre(t, true)));
        json!({ "name": e.card.name, "height": n(c.height), "scale": n(c.scale), "reach": n(c.reach()), "membres": membres })
    }).collect();
    json!({ "especes": especes })
}
pub fn ecrire_tirs(dir: &str) { std::fs::write(format!("{dir}/tirs.json"), tirs().to_string()).unwrap_or_else(|e| panic!("{dir}/tirs.json : {e}")); }
pub fn ecrire_coups(dir: &str) { std::fs::write(format!("{dir}/coups.json"), coups().to_string()).unwrap_or_else(|e| panic!("{dir}/coups.json : {e}")); }

#[cfg(test)]
mod tests {
    use super::*;
    // every number of a against b, the largest gap per field (its path, the indices left out); strings, booleans, lengths and keys alike
    fn ecarts(a: &Value, b: &Value, path: &str, out: &mut std::collections::BTreeMap<String, f64>) {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => { let g = out.entry(path.to_string()).or_insert(0.0); *g = g.max((x.as_f64().unwrap() - y.as_f64().unwrap()).abs()); }
            (Value::Array(x), Value::Array(y)) => { assert_eq!(x.len(), y.len(), "{path} : longueurs"); for (x, y) in x.iter().zip(y) { ecarts(x, y, path, out); } }
            (Value::Object(x), Value::Object(y)) => {
                assert_eq!(x.keys().collect::<Vec<_>>(), y.keys().collect::<Vec<_>>(), "{path} : clés");
                for (k, v) in x { ecarts(v, &y[k], &format!("{path}.{k}"), out); }
            }
            _ => assert_eq!(a, b, "{path}"),
        }
    }
    // generated (written then read back, into TOHU_ESSAI or the temp folder) against the assets file; fine: the fields allowed a gap, and how much
    fn comme_le_js(nom: &str, ecrire: fn(&str), fine: &[(&str, f64)]) {
        let dir = std::env::var("TOHU_ESSAI").unwrap_or_else(|_| std::env::temp_dir().join(format!("tohu-especes-{}", std::process::id())).to_string_lossy().into());
        std::fs::create_dir_all(&dir).unwrap();
        ecrire(&dir);
        let lire = |p: String| -> Value { serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap() };
        let mut out = Default::default();
        ecarts(&lire(format!("{dir}/{nom}")), &lire(format!("{}/temoins/{}-js.json", env!("CARGO_MANIFEST_DIR"), nom.trim_end_matches(".json"))), "", &mut out);
        for (p, g) in &out { if *g > 0.0 { println!("{nom} {p} : écart max {g:e}"); } }
        for (p, g) in &out { let tol = fine.iter().find(|(f, _)| p.ends_with(f)).map_or(1e-12, |f| f.1); assert!(*g <= tol, "{nom} {p} : écart {g:e} > {tol:e}"); }
    }
    #[test]
    fn tirs_comme_le_js() { comme_le_js("tirs.json", ecrire_tirs, &[(".p", 1e-6), (".grip", 2e-2)]); }
    #[test]
    fn coups_comme_le_js() { comme_le_js("coups.json", ecrire_coups, &[(".p", 1e-6), (".height", 1e-9), (".reach", 1e-9)]); }
}
