// jeu/kit.js's second weapons' things in Rust (pouvoir.*: the ⭐ R powers, user 05/12) and Croacroa's rabid squirrel (runner("enrage")): each part a few signed
// distances melted and baked by lisse.rs (lisse.js), hung on rig() pivots; written as assets/armes2.bin (outils/exporter-armes2.mjs's format, monstres.bin's)
// for armes2/ to load: each thing's tree of nodes and its named parts. The doll and its pins (vignette.js POUPEE, PIN) are a few capsules armes2/ builds itself.
use super::formes::{quat_from_unit_vectors, Forme, Quat, V3};
use super::kit::cut;
use super::lisse::{ball, bake, chain, cone, ell, hypot, slab, x2, Layer, Sdf};
use super::maison::CREAM;
use crate::monde::fichier::{self, Fichier, Geo, Mat};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::rc::Rc;

// ---- a part's layers, as the JS writes them: { d, c, k }, { …, fine: 1 }, { …, paint: true, fade }
fn lay(d: Sdf, c: u32) -> Layer { Layer::new(d, c) }
fn fine(d: Sdf, c: u32) -> Layer { Layer::new(d, c).fine(1.0) }
fn paint(d: Sdf, c: u32) -> Layer { Layer { paint: true, ..Layer::new(d, c) } }
fn fade(l: Layer, fade: f64) -> Layer { Layer { fade, ..l } }
type Part = Rc<Forme>;
fn part(layers: Vec<Layer>, h: f64, most: f64) -> Part { Rc::new(bake(&layers, h, most)) }

// ---- the six powers' parts (kit.js PV), baked once; each faces +z
const BLACK: u32 = 0x1E1A24;
const IVORY: u32 = 0xF2E8D0;
const GUM: u32 = 0xD8687A;
fn tooth(x: f64, y: f64, z: f64, r: f64) -> Layer { lay(ell([x, y, z], [r, r * 1.2, r * 0.8]), 0xF8F4EA).k(0.004).fine(1.0) }

// Moumoute's wind-up dentures: the joke shop's chattering teeth, the walrus' two tusks hanging from the top, orange shoes, a brass key; the top on its hinge (z -0.05)
fn machoire() -> Part {
    let mut l = vec![lay(ell([0.0, 0.0, 0.065], [0.075, 0.024, 0.062]), GUM), paint(ell([0.0, -0.012, 0.09], [0.06, 0.012, 0.04]), 0xB04A5C)];
    for (k, x) in [-0.05, -0.028, -0.009, 0.011, 0.03, 0.052].into_iter().enumerate() { l.push(tooth(x, -0.027, 0.065 + 0.05 * (x * 22.0).cos(), 0.011 + if k % 3 == 1 { 0.002 } else { 0.0 })); }
    l.push(lay(x2(cone([0.034, -0.02, 0.105], [0.042, -0.15, 0.118], 0.015, 0.004)), IVORY).k(0.006)); // the tusks
    part(l, 0.0035, 3000.0)
}
fn mandibule() -> Part {
    let mut l = vec![lay(ell([0.0, 0.0, 0.065], [0.072, 0.022, 0.06]), GUM)];
    for (k, x) in [-0.045, -0.024, -0.004, 0.017, 0.04].into_iter().enumerate() { l.push(tooth(x, 0.024, 0.065 + 0.048 * (x * 22.0).cos(), 0.01 + (k % 2) as f64 * 0.002)); }
    l.push(lay(ell([-0.042, -0.035, 0.06], [0.03, 0.018, 0.045]), 0xE0902A).k(0.01)); // the shoes, not a pair
    l.push(lay(ell([0.045, -0.036, 0.058], [0.03, 0.017, 0.047]), 0xE0902A).k(0.01));
    part(l, 0.0035, 3000.0)
}
fn cle() -> Part {
    part(vec![lay(cone([0.0, 0.0, 0.0], [0.035, 0.0, 0.0], 0.006, 0.006), 0xB08A30), lay(slab(ell([0.05, 0.02, 0.0], [0.016, 0.028, 0.016]), [0.0, 0.0, 1.0], 0.0, 0.006), 0xC8A040).k(0.004),
        lay(slab(ell([0.05, -0.022, 0.0], [0.015, 0.026, 0.015]), [0.0, 0.0, 1.0], 0.0, 0.006), 0xC8A040).k(0.004)], 0.003, 800.0)
}
// Glagla's baby penguins: grey down, a black head with a white mask, frost on the cheeks, a quarter metre
fn poussin() -> Part {
    let mut l = vec![lay(ell([0.0, 0.1, 0.0], [0.072, 0.092, 0.066]), 0xA0A6AE), paint(ell([0.0, 0.075, 0.035], [0.05, 0.06, 0.04]), 0xC4C8CE), lay(ball([0.0, 0.205, 0.008], 0.056), 0x2A2A34).k(0.03),
        paint(x2(ell([0.024, 0.2, 0.046], [0.026, 0.032, 0.02])), 0xF4F4F0), paint(x2(ell([0.034, 0.188, 0.044], [0.012, 0.009, 0.01])), 0xBFE6FF),
        fine(x2(ball([0.021, 0.21, 0.058], 0.0085)), BLACK), fine(x2(ball([0.019, 0.214, 0.065], 0.0028)), 0xFFFFFF), lay(cone([0.0, 0.195, 0.058], [0.0, 0.188, 0.082], 0.009, 0.002), 0x3A3436).k(0.004).fine(1.0)];
    for [x, y, z, r] in [[0.0, 0.262, -0.004, 0.016], [0.014, 0.258, 0.008, 0.012], [-0.012, 0.256, -0.014, 0.013]] { l.push(lay(ball([x, y, z], r), 0x3A3A44).k(0.008)); } // a tuft on top
    l.push(lay(x2(ell([0.03, 0.006, 0.03], [0.022, 0.01, 0.03])), 0x6A6268).k(0.01));
    part(l, 0.004, 2500.0)
}
fn aileron() -> Part { part(vec![lay(ell([0.0, -0.045, 0.0], [0.014, 0.052, 0.03]), 0x8E949C)], 0.004, 400.0) }
// Fenfen's cuddly cactus: a fat saguaro a metre tall, blissful, a pink flower on top, its spines pale; the arms on their shoulders open wide, to close
fn cactus() -> Part {
    let mut l = vec![lay(cone([0.0, 0.05, 0.0], [0.0, 0.82, 0.0], 0.19, 0.16), 0x6E9E44), lay(ball([0.0, 0.86, 0.0], 0.15), 0x6E9E44).k(0.06),
        Layer::paint(|x, _, z| (hypot(&[x, z]) * (x.atan2(z) * 4.5).sin().abs()) / 4.5 - 0.008, 0x5A8838, 0.012), // nine ribs
        paint(x2(ell([0.06, 0.66, 0.155], [0.022, 0.012, 0.012])), BLACK), paint(ell([0.0, 0.58, 0.168], [0.05, 0.022, 0.012]), 0x5A1E28), // eyes shut in bliss, a smile
        paint(x2(ell([0.105, 0.6, 0.13], [0.03, 0.018, 0.02])), 0xE89AA0)];
    for a in [0.0f64, 1.25, 2.5, 3.75, 5.0] { l.push(lay(ell([a.cos() * 0.035, 1.0, a.sin() * 0.035], [0.035, 0.018, 0.035]), 0xE86AA0).k(0.01)); }
    l.push(lay(ball([0.0, 1.01, 0.0], 0.018), 0xF8D040).k(0.005));
    part(l, 0.006, 4000.0) // its spines apart (epine): each planted in the victim leaves the cactus (user 05/12)
}
fn epine() -> Part { part(vec![lay(cone([0.0, -0.01, 0.0], [0.0, 0.075, 0.0], 0.012, 0.002), 0xF4EEC8).k(0.002)], 0.003, 300.0) }
fn bras(s: f64) -> Part {
    let mut l: Vec<Layer> = chain(&[[0.0, 0.0, 0.0], [s * 0.16, 0.0, 0.02], [s * 0.22, 0.12, 0.1], [s * 0.2, 0.18, 0.2]], 0.075, 0.06).into_iter().map(|d| lay(d, 0x6E9E44).k(0.04)).collect();
    for k in 0..8 { let t = k as f64 / 7.0; let (x, y, z) = (s * (0.08 + t * 0.14), 0.02 + t * 0.15, t * 0.18); l.push(lay(cone([x, y + 0.06, z], [x, y + 0.11, z + 0.01], 0.008, 0.002), 0xF4EEC8).k(0.002)); }
    part(l, 0.005, 1500.0)
}
// Feufeu's spit: a turnspit's rod through the victim, a crank on top; a bed of embers under it (MeshBasic: they glow)
fn broche() -> Part {
    let mut l = vec![lay(cone([0.0, 0.0, 0.0], [0.0, 2.3, 0.0], 0.02, 0.018), 0x9A9EA6)];
    l.extend(chain(&[[0.0, 2.3, 0.0], [0.16, 2.32, 0.0], [0.17, 2.32, 0.12]], 0.016, 0.014).into_iter().map(|d| lay(d, 0x8A8E96).k(0.01)));
    l.push(lay(cone([0.17, 2.32, 0.12], [0.17, 2.42, 0.12], 0.024, 0.022), 0x6A3A20).k(0.004));
    part(l, 0.008, 1500.0)
}
fn braises() -> Part {
    let mut l = vec![];
    for k in 0..26 { let (a, r) = (k as f64 * 2.4, 0.12 + ((k as f64 * 0.61) % 0.5)); l.push(lay(ell([a.cos() * r, 0.03, a.sin() * r], [0.07 + (k % 3) as f64 * 0.015, 0.045, 0.06]), 0x2A1810).k(0.02)); }
    for k in 0..16 { let (a, r) = (k as f64 * 3.1 + 0.5, 0.1 + ((k as f64 * 0.43) % 0.48)); l.push(fade(paint(ell([a.cos() * r, 0.06, a.sin() * r], [0.05, 0.04, 0.045]), if k % 3 != 0 { 0xFF6A1A } else { 0xFFC040 }), 0.03)); }
    part(l, 0.02, 2500.0)
}
// Boumboum's cheese avalanche: an alphorn, then wheels of a hard mountain cheese, a wedge missing from some
fn meule() -> Part {
    let mut l = vec![lay(cut(cone([-0.06, 0.0, 0.0], [0.06, 0.0, 0.0], 0.15, 0.15), 0.055), 0xF0C24A), Layer::paint(|_, y, z| (hypot(&[y, z]) - 0.15).abs() - 0.012, 0xC88A2A, 0.01)];
    for [y, z, r] in [[0.04, 0.05, 0.012], [-0.07, -0.02, 0.016], [0.06, -0.08, 0.01], [-0.02, 0.1, 0.009]] { for sx in [-1.0, 1.0] {
        l.push(fade(paint(ell([sx * 0.056, y * if sx > 0.0 { 1.0 } else { -1.0 }, z], [0.012, r, r]), 0xC89A30), 0.004));
    } }
    part(l, 0.005, 2500.0)
}
// a ring across the horn at f along a stretch [P, Q], w half thick, R its radius
fn anneau([p, q]: [V3; 2], f: f64, w: f64, r: f64) -> impl Fn(f64, f64, f64) -> f64 {
    let t: V3 = std::array::from_fn(|i| q[i] - p[i]);
    let (n, m): (f64, V3) = (hypot(&t), std::array::from_fn(|i| p[i] + t[i] * f));
    move |x, y, z| { let (dx, dy, dz) = (x - m[0], y - m[1], z - m[2]); (((dx * t[0] + dy * t[1] + dz * t[2]) / n).abs() - w).max(hypot(&[dx, dy, dz]) - r) }
}
// the war horn (user 05/12: « style seigneur des anneaux », the call to battle): an ibex's own horn, curled, knotted, three brass bands; the mouthpiece at the origin, the bell ahead and up
fn cor() -> Part {
    let pts: [V3; 7] = [[0.0, 0.0, 0.0], [0.0, -0.01, 0.08], [0.0, -0.05, 0.25], [0.0, -0.06, 0.45], [0.0, -0.02, 0.62], [0.0, 0.08, 0.76], [0.0, 0.22, 0.84]];
    let b = [0.0, 0.3, 0.885];
    let seg: Vec<[V3; 2]> = (1..7).map(|k| [pts[k - 1], pts[k]]).chain([[pts[6], b]]).collect();
    let mut l: Vec<Layer> = chain(&pts, 0.02, 0.075).into_iter().map(|d| lay(d, 0xA08A66).k(0.02)).collect();
    l.push(lay(cone(pts[6], b, 0.075, 0.13), 0x8E7856).k(0.03));
    for (k, sg) in seg[1..6].iter().enumerate() { for f in [0.2, 0.7] { l.push(Layer::paint(anneau(*sg, f + (k % 2) as f64 * 0.1, 0.007, 0.2), 0x5E4C34, 0.006)); } } // the ibex's knots, not evenly spaced
    for (sg, f, w) in [(seg[0], 0.7, 0.012), (seg[3], 0.5, 0.018), (seg[6], 0.8, 0.022)] { l.push(Layer::paint(anneau(sg, f, w, 0.25), 0xD2A640, 0.005)); }
    l.push(Layer::paint(anneau(seg[6], 1.0, 0.02, 0.105), 0x24180E, 0.01)); // the bell's dark mouth
    l.push(lay(cone([0.0, 0.004, -0.035], [0.0, 0.0, 0.02], 0.026, 0.018), 0xD2A640).k(0.005));
    part(l, 0.008, 3000.0)
}
// Houhou's tattoo quill: an owl's barred feather, a steel nib for a tip, red with it; the nib at the origin
fn plume() -> Part {
    let mut l = vec![lay(cone([0.0, 0.0, 0.0], [0.0, 0.04, -0.07], 0.002, 0.008), 0xD0D6DE), lay(cone([0.0, 0.04, -0.07], [0.0, 0.2, -0.3], 0.006, 0.003), 0xF4F0E4).k(0.004),
        lay(slab(ell([0.0, 0.13, -0.19], [0.05, 0.11, 0.14]), [0.0, 0.82, 0.57], 0.13 * 0.82 - 0.19 * 0.57, 0.004), 0xC8A070).k(0.004)];
    for y in [0.08, 0.13, 0.18, 0.23] { l.push(Layer::paint(move |_, yy, _| (yy - y).abs() - 0.012, 0x6A4A30, 0.008)); }
    l.push(fade(paint(ball([0.0, 0.004, -0.004], 0.006), 0xB0182A), 0.008));
    part(l, 0.0025, 3000.0)
}

// Croacroa's rabid squirrel (kit.js RUNNERS.enrage, user 05/12: « plus joli », seen up close biting): the red squirrel, plumper, bristling; frowning brows, bulging
// bloodshot eyes with pin pupils, two big buck teeth, foam at the corners, a wild bushy tail
const RED: u32 = 0xC0582A;
const NOIR: u32 = 0x2A1E3A; // the runners' black
fn enrage_corps() -> Part {
    let mut l = vec![lay(ell([0.0, 0.16, 0.0], [0.08, 0.08, 0.13]), RED), lay(ell([0.0, 0.18, 0.1], [0.06, 0.064, 0.064]), RED).k(0.04), paint(ell([0.0, 0.13, 0.085], [0.05, 0.065, 0.06]), CREAM)];
    for [x, y, z, a] in [[0.012, 0.25, -0.02, 0.24], [-0.02, 0.245, 0.04, -0.3], [0.03, 0.235, 0.09, 0.5], [-0.035, 0.22, -0.08, -0.6], [0.04, 0.215, -0.1, 0.7]] {
        l.push(lay(cone([x, y - 0.03, z], [x + a.sin() * 0.03, y + 0.022, z - 0.012], 0.016, 0.003), 0xA84820).k(0.012)); // the hackles up, uneven
    }
    part(l, 0.004, 3000.0) // finer than the woods' runners: it is seen a hand from the eye
}
fn enrage_tete() -> Part {
    part(vec![lay(ell([0.0, 0.0, 0.0], [0.068, 0.062, 0.07]), RED), lay(x2(ell([0.036, -0.022, 0.035], [0.04, 0.034, 0.04])), RED).k(0.03), lay(cone([0.0, -0.01, 0.02], [0.0, -0.018, 0.085], 0.042, 0.022), RED).k(0.02),
        paint(ell([0.0, -0.03, 0.06], [0.03, 0.022, 0.03]), CREAM), fine(ball([0.0, -0.012, 0.1], 0.012), NOIR), // the nose
        fine(x2(cone([0.036, 0.045, -0.012], [0.05, 0.11, -0.02], 0.019, 0.004)), RED), fine(x2(cone([0.048, 0.095, -0.018], [0.056, 0.125, -0.024], 0.008, 0.002)), 0x5A2A18), // tufted ears, dark tips
        fine(ell([0.033, 0.02, 0.05], [0.022, 0.024, 0.017]), 0xFFF2EC), fine(ell([-0.031, 0.017, 0.051], [0.02, 0.021, 0.016]), 0xFFF2EC), // the eyes bulging, not a pair
        paint(x2(ell([0.032, 0.019, 0.066], [0.019, 0.02, 0.004])), 0xE07070).fine(1.0), paint(ell([0.03, 0.017, 0.067], [0.0055, 0.0055, 0.004]), NOIR).fine(1.0), paint(ell([-0.028, 0.02, 0.067], [0.005, 0.005, 0.004]), NOIR).fine(1.0), // bloodshot, pin pupils
        fine(cone([0.012, 0.038, 0.066], [0.052, 0.054, 0.05], 0.007, 0.005), 0x5A2A18), fine(cone([-0.01, 0.036, 0.067], [-0.05, 0.05, 0.05], 0.0075, 0.005), 0x5A2A18), // the brows, frowning
        paint(ell([0.0, -0.036, 0.085], [0.022, 0.011, 0.012]), 0x3A1018), fine(ell([0.0065, -0.042, 0.095], [0.0058, 0.012, 0.004]), 0xFFFBEE), fine(ell([-0.006, -0.043, 0.095], [0.0056, 0.0125, 0.004]), 0xFFFBEE), // the snarl, two buck teeth
        fine(ball([0.024, -0.034, 0.078], 0.0075), 0xFFFFFF), fine(ball([-0.022, -0.038, 0.08], 0.006), 0xFFFFFF), fine(ball([0.029, -0.042, 0.072], 0.005), 0xFFFFFF)], 0.003, 5000.0) // foam
}
fn enrage_queue() -> Part {
    let mut l: Vec<Layer> = chain(&[[0.0, 0.0, 0.0], [0.0, 0.1, -0.1], [0.0, 0.22, -0.13], [0.0, 0.32, -0.07]], 0.065, 0.09).into_iter().map(|d| lay(d, RED).k(0.03)).collect();
    l.push(lay(ell([0.0, 0.35, 0.0], [0.09, 0.085, 0.095]), RED).k(0.04));
    for [x, y, z, r] in [[0.06, 0.2, -0.16, 0.035], [-0.07, 0.28, -0.1, 0.03], [0.05, 0.38, 0.04, 0.032], [-0.04, 0.12, -0.15, 0.028], [0.0, 0.42, -0.04, 0.03]] { l.push(lay(ball([x, y, z], r), 0xB24E24).k(0.03)); } // bristling, tufts all over
    part(l, 0.005, 2500.0)
}
fn enrage_patte() -> Part {
    part(vec![lay(cone([0.0, 0.01, 0.0], [0.0, -0.1, 0.005], 0.024, 0.017), RED), lay(ell([0.0, -0.108, 0.018], [0.02, 0.014, 0.03]), RED).k(0.015),
        fine(x2(cone([0.008, -0.112, 0.04], [0.01, -0.118, 0.06], 0.004, 0.0015)), CREAM), fine(cone([0.0, -0.112, 0.042], [0.0, -0.118, 0.062], 0.004, 0.0015), CREAM)], 0.0035, 900.0) // claws
}

// ---- the rigs (kit.js rig(): a group, each part on its own pivot, one mesh a part, casting shadows)
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Matiere { Smooth, Braise } // lisse.SMOOTH; the embers' MeshBasicMaterial({ vertexColors: true })
struct Noeud { pos: V3, q: Quat, kids: Vec<usize>, mesh: Option<(Part, Matiere)> }
const G: usize = 0; // the rig's group
struct Rig { n: Vec<Noeud> }
impl Rig {
    fn new() -> Rig { Rig { n: vec![Noeud { pos: [0.0; 3], q: [0.0, 0.0, 0.0, 1.0], kids: vec![], mesh: None }] } }
    fn node(&mut self, parent: usize, pos: V3, mesh: Option<(Part, Matiere)>) -> usize { self.n.push(Noeud { pos, q: [0.0, 0.0, 0.0, 1.0], kids: vec![], mesh }); let k = self.n.len() - 1; self.n[parent].kids.push(k); k }
    /// a pivot at (x, y, z) in parent, the part's mesh on it
    fn add(&mut self, p: &Part, x: f64, y: f64, z: f64, parent: usize) -> usize { let pv = self.node(parent, [x, y, z], None); self.node(pv, [0.0; 3], Some((p.clone(), Matiere::Smooth))); pv }
}
/// a thing: its name, its rig, its named parts (the rigged object's keys; an array's in order)
struct Chose { name: &'static str, rig: Rig, parts: Vec<(&'static str, Vec<usize>)> }

fn dentier() -> Chose {
    let mut r = Rig::new();
    let bas = r.add(&mandibule(), 0.0, 0.0, -0.05, G);
    let haut = r.add(&machoire(), 0.0, 0.03, -0.05, G);
    let cle = r.add(&cle(), 0.07, 0.012, 0.02, G);
    Chose { name: "dentier", rig: r, parts: vec![("haut", vec![haut]), ("bas", vec![bas]), ("cle", vec![cle])] }
}
fn poussins() -> Chose {
    let (mut r, aile) = (Rig::new(), aileron());
    let ailes = [-1.0, 1.0].map(|s| r.add(&aile, s * 0.07, 0.15, 0.0, G)).to_vec();
    let corps = r.add(&poussin(), 0.0, 0.0, 0.0, G);
    Chose { name: "poussin", rig: r, parts: vec![("ailes", ailes), ("corps", vec![corps])] }
}
fn cactus_calin() -> Chose {
    let (mut r, e) = (Rig::new(), epine());
    let corps = r.add(&cactus(), 0.0, 0.0, 0.0, G);
    let mut epines: Vec<usize> = (0..24).map(|k| {
        let (a, y) = (k as f64 * 2.39, 0.14 + ((k as f64 * 0.37) % 0.66));
        let rr = 0.185 - y * 0.035;
        let p = r.add(&e, a.sin() * rr, y, a.cos() * rr, corps);
        let v = [a.sin(), 0.2, a.cos()];
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        r.n[p].q = quat_from_unit_vectors([0.0, 1.0, 0.0], v.map(|c| c * (1.0 / l)));
        p
    }).collect();
    epines.sort_by(|p, q| r.n[*q].pos[2].total_cmp(&r.n[*p].pos[2])); // the front ones first: those pressed into the victim (stable, as the JS's sort)
    let bras = [-1.0, 1.0].map(|s| r.add(&bras(s), s * 0.15, 0.48, 0.0, G)).to_vec();
    Chose { name: "cactus", rig: r, parts: vec![("corps", vec![corps]), ("epines", epines), ("bras", bras)] }
}
fn broche_braises() -> Chose {
    let mut r = Rig::new();
    let braises = r.add(&braises(), 0.0, 0.0, 0.0, G);
    let m = r.n[braises].kids[0];
    r.n[m].mesh.as_mut().unwrap().1 = Matiere::Braise;
    let tige = r.add(&broche(), 0.0, 0.0, 0.0, G);
    Chose { name: "broche", rig: r, parts: vec![("tige", vec![tige]), ("braises", vec![braises])] }
}
fn seul(name: &'static str, key: &'static str, p: Part) -> Chose { let mut r = Rig::new(); let n = r.add(&p, 0.0, 0.0, 0.0, G); Chose { name, rig: r, parts: vec![(key, vec![n])] } }
// four feet on a torso pivoting on the hind hips (kit.js quad): the forelegs, head and tail on it, the hind legs on the hips; the squirrel's pose
fn ecureuil() -> Chose {
    let (hip, half, wide, head, tail) = (0.12, 0.1, 0.065, [0.11, 0.3], [0.07, -0.07]);
    let (mut r, patte) = (Rig::new(), enrage_patte());
    let torso = r.node(G, [0.0, hip, -half], None);
    r.add(&enrage_corps(), 0.0, -hip, half, torso);
    let mut legs: Vec<usize> = [-1.0, 1.0].map(|s| r.add(&patte, s * wide, 0.0, 2.0 * half, torso)).to_vec(); // fore, fore, hind, hind
    legs.extend([-1.0, 1.0].map(|s| r.add(&patte, s * wide, hip, -half, G)));
    let h = r.add(&enrage_tete(), 0.0, head[0], head[1], torso);
    let t = r.add(&enrage_queue(), 0.0, tail[0], tail[1], torso);
    Chose { name: "ecureuil", rig: r, parts: vec![("torso", vec![torso]), ("head", vec![h]), ("tail", vec![t]), ("legs", legs)] }
}
/// the things, in the export's order: kit.pouvoir's keys, then the squirrel
fn choses() -> Vec<Chose> {
    vec![dentier(), poussins(), cactus_calin(), broche_braises(), seul("meule", "roue", meule()), seul("cor", "cor", cor()), seul("plume", "plume", plume()), ecureuil()]
}

// ---- the file: each geometry once and each material once, in first-seen order over the nodes in three's traverse order
#[derive(Default)]
struct Sortie { geos: Vec<Geo>, mats: Vec<Mat>, blob: Vec<u8>, geo_of: HashMap<*const Forme, usize>, mat_of: HashMap<Matiere, usize> }
impl Sortie {
    fn put(&mut self, b: Vec<u8>, n: usize) -> fichier::Span { let o = self.blob.len(); self.blob.extend(b); self.blob.resize(self.blob.len().div_ceil(4) * 4, 0); Some((o, n)) }
    fn floats(&mut self, v: &[[f32; 3]]) -> fichier::Span { if v.is_empty() { return None; } self.put(v.iter().flatten().flat_map(|x| x.to_le_bytes()).collect(), v.len() * 3) }
    fn geo(&mut self, g: &Part) -> usize {
        if let Some(&k) = self.geo_of.get(&Rc::as_ptr(g)) { return k; }
        let geo = Geo { pos: self.floats(&g.pos), nor: self.floats(&g.nor), col: self.floats(&g.col), col_size: if g.col.is_empty() { 0 } else { 3 }, uv: None,
            idx: g.idx.as_ref().and_then(|i| self.put(i.iter().flat_map(|x| x.to_le_bytes()).collect(), i.len())), groups: vec![] };
        self.geos.push(geo);
        self.geo_of.insert(Rc::as_ptr(g), self.geos.len() - 1);
        self.geos.len() - 1
    }
    fn mat(&mut self, m: Matiere) -> usize {
        *self.mat_of.entry(m).or_insert_with(|| {
            let (kind, rough) = match m { Matiere::Smooth => ("MeshStandardMaterial", 0.85), Matiere::Braise => ("MeshBasicMaterial", 1.0) };
            self.mats.push(Mat { kind: kind.into(), name: String::new(), color: [1.0; 3], rough, metal: 0.0, emissive: [0.0; 3], opacity: 1.0, transparent: false, side: 0, flat: false, vcol: true,
                depth_write: true, alpha_test: 0.0, map: None, fog: true, no_ao: true, vent: 0, sol: None, uniforms: None });
            self.mats.len() - 1
        })
    }
    fn chose(&mut self, c: &Chose) -> Value {
        let (mut nodes, mut at, mut stack) = (vec![], HashMap::new(), vec![(G, -1i64)]);
        while let Some((n, parent)) = stack.pop() {
            at.insert(n, nodes.len());
            let x = &c.rig.n[n];
            let mesh = x.mesh.as_ref().map(|(g, m)| json!({ "geo": self.geo(g), "mat": self.mat(*m), "cast": true }));
            nodes.push(json!({ "parent": parent, "pos": x.pos, "rot": x.q, "scale": [1.0, 1.0, 1.0], "visible": true, "mesh": mesh }));
            let me = nodes.len() as i64 - 1;
            for &k in x.kids.iter().rev() { stack.push((k, me)); }
        }
        let parts: Map<String, Value> = c.parts.iter().map(|(k, v)| (k.to_string(), json!(v.iter().map(|n| at[n]).collect::<Vec<_>>()))).collect();
        json!({ "name": c.name, "nodes": nodes, "parts": parts })
    }
}

/// armes2.bin's head and blob
pub fn armes2() -> Fichier<Value> {
    let mut o = Sortie::default();
    let armes: Vec<Value> = choses().iter().map(|c| o.chose(c)).collect();
    Fichier { monde: json!({ "geometries": o.geos, "materials": o.mats, "armes": armes }), blob: o.blob }
}
/// writes <dir>/armes2.bin
pub fn ecrire_armes2(dir: &str) {
    let t = std::time::Instant::now();
    fichier::ecrire(&format!("{dir}/armes2.bin"), &armes2());
    println!("armes2 bâties et écrites dans {dir} en {:?}", t.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: &Value) -> Vec<f64> { x.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect() }
    #[test]
    fn armes2_comme_le_js() {
        let t = std::time::Instant::now();
        let got = armes2();
        eprintln!("armes2 bâties en {:?}", t.elapsed());
        let p = std::env::temp_dir().join(format!("tohu-armes2-rust.bin-{}", std::process::id()));
        fichier::ecrire(p.to_str().unwrap(), &got);
        let g: Fichier<Value> = fichier::lire(p.to_str().unwrap()); // through the file and back, as the game reads it
        let _ = std::fs::remove_file(&p);
        let w: Fichier<Value> = fichier::lire(&format!("{}/temoins/armes2-js.bin", env!("CARGO_MANIFEST_DIR")));
        let mats = |f: &Fichier<Value>| serde_json::to_value(serde_json::from_value::<Vec<Mat>>(f.monde["materials"].clone()).unwrap()).unwrap(); // both through f32
        assert_eq!(mats(&w), mats(&g), "matériaux");
        let (wg, gg): (Vec<Geo>, Vec<Geo>) = (serde_json::from_value(w.monde["geometries"].clone()).unwrap(), serde_json::from_value(g.monde["geometries"].clone()).unwrap());
        assert_eq!(wg.len(), gg.len(), "géométries");
        let (mut pos, mut nor, mut col, mut faux) = (0f64, 0f64, 0f64, vec![]);
        let gap = |a: Vec<f32>, b: Vec<f32>| a.iter().zip(&b).map(|(p, q)| (p - q).abs() as f64).fold(0.0, f64::max);
        for (k, (a, b)) in wg.iter().zip(&gg).enumerate() {
            let (n, m) = ((w.f32s(a.pos).len(), w.u32s(a.idx)), (g.f32s(b.pos).len(), g.u32s(b.idx)));
            if n != m { faux.push(format!("géométrie {k}: {} sommets {} indices ≠ JS {} {}", m.0 / 3, m.1.len(), n.0 / 3, n.1.len())); continue; }
            let d = gap(w.f32s(a.pos), g.f32s(b.pos));
            (pos, nor, col) = (pos.max(d), nor.max(gap(w.f32s(a.nor), g.f32s(b.nor))), col.max(gap(w.f32s(a.col), g.f32s(b.col))));
            if d > 1e-4 { faux.push(format!("géométrie {k}: positions à {d}")); }
        }
        for (a, b) in w.monde["armes"].as_array().unwrap().iter().zip(g.monde["armes"].as_array().unwrap()) {
            let who = a["name"].as_str().unwrap();
            assert_eq!((&a["name"], &a["parts"]), (&b["name"], &b["parts"]), "{who}: parties");
            let (an, bn) = (a["nodes"].as_array().unwrap(), b["nodes"].as_array().unwrap());
            assert_eq!(an.len(), bn.len(), "{who}: nœuds");
            for (i, (x, y)) in an.iter().zip(bn).enumerate() {
                assert_eq!((&x["parent"], &x["visible"], &x["mesh"]), (&y["parent"], &y["visible"], &y["mesh"]), "{who} {i}");
                for k in ["pos", "rot", "scale"] { assert!(v(&x[k]).iter().zip(v(&y[k])).all(|(p, q)| (p - q).abs() < 1e-9), "{who} {i}: {k} {} ≠ {}", y[k], x[k]); }
            }
        }
        assert_eq!(w.monde["armes"].as_array().unwrap().len(), g.monde["armes"].as_array().unwrap().len(), "choses");
        eprintln!("armes2: {} géométries, écart max positions {pos:e}, normales {nor:e}, couleurs {col:e}", gg.len());
        for f in &faux { eprintln!("  {f}"); }
        assert!(faux.is_empty(), "{} géométries différentes", faux.len());
    }
}
