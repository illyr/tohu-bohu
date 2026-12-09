// assets/heros/jeu.json (outils/exporter-heros.mjs before): what the Rust game's heros/ reads of each species (the rig of especes.rs, corps.rs's numbers, the old polygon
// bodies' meshes for the shadows), how each one's paws sit in the eye (vignette.js's fit), and one frame's uniforms for the passes (cadre.json)
use super::corps::{Boule, Heros, V3};
use super::super::especes::{self, euler, Corps, Pivot};
use super::super::formes::{compose, Mat4};
use super::super::kit::round;
use serde_json::{json, Map, Value};
use std::f64::consts::PI;

fn n(v: f64) -> Value { if v.fract() == 0.0 && v.abs() < 1e15 { json!(v as i64) } else { json!(v) } } // as JSON.stringify writes it: 40, not 40.0
fn ns<const N: usize>(v: [f64; N]) -> Value { Value::Array(v.iter().map(|&x| n(x)).collect()) }
fn balls(bs: &[Boule]) -> Value { Value::Array(bs.iter().map(|(c, r)| json!([ns(*c), n(*r)])).collect()) }
// three's Matrix4.multiplyMatrices and Vector3.applyMatrix4 (affine), column after column
fn mul(a: &Mat4, b: &Mat4) -> Mat4 { std::array::from_fn(|i| { let (c, r) = (i / 4, i % 4); a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3] }) }
fn app(e: &Mat4, [x, y, z]: V3) -> V3 { [e[0] * x + e[4] * y + e[8] * z + e[12], e[1] * x + e[5] * y + e[9] * z + e[13], e[2] * x + e[6] * y + e[10] * z + e[14]] }
fn matrice(p: &Pivot) -> Mat4 { compose(p.pos, euler(p.rot, false), [1.0; 3]) }
const ID: Mat4 = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

// the old three.js body's meshes by piece (torso, head, arm0, arm1, leg0, leg1), each in its piece's frame, rounded to 0.1 mm: they cast the heroes' shadows.
// shortcut: the ears and the tail at rest (the JS's caught them as its dummies stood when it loaded, swaying), fine for a shadow; never posed in the game
fn ombre(c: &Corps) -> Value {
    let mut pieces: Vec<Vec<(Mat4, &Pivot)>> = vec![vec![(ID, &c.torso)], vec![(ID, &c.head)], vec![(ID, &c.arms[0])], vec![(ID, &c.arms[1])], vec![(ID, &c.legs[0])], vec![(ID, &c.legs[1])]];
    pieces[0].extend(c.tail.iter().map(|t| (matrice(t), t)));
    pieces[1].extend(c.ears.iter().map(|e| (matrice(e), e)));
    pieces[if c.weapon_on_torso { 0 } else { 2 }].push((matrice(&c.weapon), &c.weapon));
    Value::Array(pieces.iter().map(|ps| {
        let (mut v, mut i) = (vec![], vec![]);
        for (m, p) in ps { for (g, _) in &p.mailles {
            let n0 = v.len() / 3;
            let g = g.to_non_indexed();
            for (k, q) in g.pos.iter().enumerate() { v.extend(app(m, q.map(|x| x as f64)).map(|x| n(round(x * 1e4) / 1e4))); i.push(json!(n0 + k)); }
        } }
        json!({ "v": v, "i": i })
    }).collect())
}

// especes.js's at, as JSON.stringify wrote it (the keys a species has)
fn at(e: &especes::Espece) -> Value {
    let a = &e.at;
    let mut m = Map::new();
    if a.scale != 1.0 { m.insert("scale".into(), n(a.scale)); }
    m.insert("hip".into(), n(a.hip));
    m.insert("leg".into(), ns(a.leg));
    m.insert("head".into(), ns(a.head));
    if e.ear.is_some() { m.insert("ear".into(), ns(a.ear)); }
    m.insert("arm".into(), ns(a.arm));
    if e.tail.is_some() { m.insert("tail".into(), ns(a.tail)); }
    m.insert("weapon".into(), ns(a.weapon));
    if let Some(h) = a.held { m.insert("held".into(), n(h)); }
    if let Some(l) = a.lift { m.insert("lift".into(), n(l)); }
    if a.weapon_on_torso { m.insert("weaponOn".into(), json!("torso")); }
    Value::Object(m)
}

// vignette.js's fit of the paws in the eye (embody): the hand lands at the same spot for every species, the right arm's reach measured once
const PAW: [f64; 8] = [-2.2, 0.15, 0.3, -0.26, -0.8, 0.42, 0.2, 0.12]; // the paw raised, turned in; where the hand lands in the eye's frame; the arm's length to it; the weapon's thickness at most, its thinnest side at most
const GRIP: [&str; 3] = ["Morse", "Lapin", "Fennec"]; // the fists turned half round: [-2.95, π]
fn boite(ps: &[&Pivot], m: &Mat4) -> (V3, V3) {
    ps.iter().flat_map(|p| p.mailles.iter().flat_map(|(g, _)| g.pos.iter())).map(|q| app(m, q.map(|x| x as f64)))
        .fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| (std::array::from_fn(|i| lo[i].min(p[i])), std::array::from_fn(|i| hi[i].max(p[i]))))
}
fn patte(e: &especes::Espece, c: &Corps) -> Map<String, Value> {
    let [rx, rz, gx, gy, gz, reach, most, bulk] = PAW;
    let hand = boite(&[&c.arms[0]], &ID).0[1]; // shortcut (the JS's): the arm's lowest point taken as the hand
    let t = compose([0.0; 3], euler([0.0, PI, 0.0], false), [1.0; 3]); // the character faces +z, the eye -z
    let at = |r: V3| app(&mul(&t, &compose([0.0; 3], euler(r, false), [1.0; 3])), [0.0, hand, 0.0]);
    let g = at([rx, 0.0, rz]);
    let k = reach / (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
    let gp = GRIP.contains(&e.card.name).then_some([-2.95, PI]);
    let g2 = gp.map_or(g, |[a, b]| at([a, b, -rz])); // turned half round, the lean flips back: elbows out, hands in
    let (lo, hi) = boite(&[&c.weapon], &ID);
    let mut s: Vec<f64> = (0..3).map(|i| hi[i] - lo[i]).collect();
    s.sort_by(f64::total_cmp);
    let (short, mid, long) = (s[0], s[1], s[2]);
    let wk = 1f64.min(most / k / mid).min((2.2 * most) / k / long).min(bulk / k / short);
    let mut m = Map::new();
    m.insert("k".into(), n(k));
    m.insert("wk".into(), n(wk));
    m.insert("hand".into(), n(hand));
    m.insert("home".into(), ns([gx - g[0] * k, gy - g[1] * k, gz - g[2] * k]));
    m.insert("homeH".into(), ns([gx - g2[0] * k, gy - g2[1] * k, gz - g2[2] * k]));
    m.insert("grip".into(), gp.map_or(Value::Null, ns));
    m
}

/// jeu.json's text
pub fn jeu(h: &Heros) -> String {
    let es = especes::especes();
    // shortcut: one frame of the JS game frozen (cadre.json: the paws' slots and camera, each pass's uniforms), the game overwrites what moves; to compute once heros/ sets them itself
    let cadre: Value = serde_json::from_str(include_str!("cadre.json")).unwrap();
    let especes: Vec<Value> = h.especes.iter().map(|p| {
        let e = es.iter().find(|e| e.card.name == p.sp.name).unwrap();
        let (c, k) = (Corps::new(e), &p.c);
        json!({ "name": p.sp.name, "home": e.card.home, "oeil": n(c.eye), "taille": n(c.height), "s": n(p.s), "bs": ns([k.bs.c[0], k.bs.c[1], k.bs.c[2], k.bs.r]), "pb": [balls(&k.pb[0]), balls(&k.pb[1])],
            "ar": ns(k.ar), "torso_w": n(k.torso_w), "at": at(e), "eye": ns(p.eye), "room": n(k.room), "ombre": ombre(&c),
            "morts": { "g": ns(k.g), "g2": ns(k.g2), "bl": ns([k.bl.c[0], k.bl.c[1], k.bl.c[2], k.bl.r]), "ar": ns(k.ar), "st": Value::Array(k.st.iter().map(|v| ns(*v)).collect()), "hip": n(k.hip), "hp": ns(k.hp),
                "a0": ns(k.a0), "a1": ns(k.a1), "l0": ns(k.l0), "l1": ns(k.l1), "zb": n(k.zb), "zf": n(k.zf), "o": Value::Array(k.o.iter().map(|v| ns(*v)).collect()), "hz": ns(k.hz), "al": n(k.al), "aw": n(k.aw), "lr": n(k.lr) } })
    }).collect();
    let pattes: Vec<Value> = h.especes.iter().enumerate().map(|(i, p)| {
        let e = es.iter().find(|e| e.card.name == p.sp.name).unwrap();
        let mut m = Map::new();
        m.insert("sp".into(), json!(i));
        m.extend(patte(e, &Corps::new(e)));
        m.extend(cadre["pattes"][i].as_object().unwrap().clone());
        Value::Object(m)
    }).collect();
    json!({ "especes": especes, "pattes": pattes, "bases": cadre["bases"], "corps": cadre["corps"] }).to_string()
}

// every number of a against b, the largest gap per field (its path, the indices left out); strings, booleans, lengths and keys alike (especes.rs's tests)
