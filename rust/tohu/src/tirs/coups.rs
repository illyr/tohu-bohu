// Lot 3d2, the blows (jeu/vignette.js touch, wound, harm, lose, die and the sore bodies' tick): a shot meets a limb by a ray against the old limbs' triangles
// (assets/coups.json, outils/exporter-coups.mjs), then hurts it by its weapon's kind: pierce leaves it limp at 0, cut severs it, melt burns it 3 s, freeze ices it 4 s
// (the next blow shatters it), blunt dents and pushes; the life gone, or the head, the body dies the death its killer's weapon gives (jeu/morts.js mortPar).
// shortcut: the ground's home/far factors and the boons count 1 (lot 3e).
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use super::{vol::Arme, ArmeEsp};
use crate::heros::{blessures::{self, Touche}, pose::{pose, At}};
use crate::marche::sol::Fond;

// the limbs, in coups.json's order (the tail hangs on the torso, its marks too)
pub const TORSE: usize = 0;
pub const TETE: usize = 1;
pub const QUEUE: usize = 6;
pub const MORT: f32 = 6.5; // dead this long (jeu/vignette.js MORT), then back

// how a limb is lost, how a body dies
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mal { Pierce, Cut, Melt, Freeze, Blunt, Shatter }
impl Mal {
    pub fn de(s: &str) -> Option<Mal> { Some(match s { "pierce" => Mal::Pierce, "cut" => Mal::Cut, "melt" => Mal::Melt, "freeze" => Mal::Freeze, "blunt" => Mal::Blunt, "shatter" => Mal::Shatter, _ => return None }) }
    // heros.js GONE: how the shader paints its stump (1 cut, 2 shattered or iced, 3 melted)
    pub fn moignon(self) -> u32 { match self { Mal::Shatter | Mal::Freeze => 2, Mal::Melt => 3, _ => 1 } }
}

// a limb as shots meet it: its triangles in its own frame (three.js FrontSide: seen from outside only), a ball round them; the tail's place on the torso
pub struct Membre { pub queue: Option<Mat4>, tris: Vec<[Vec3; 3]>, pub c: Vec3, r: f32, pub lo: Vec3, pub hi: Vec3 } // c: its box's middle (lo, hi)
pub struct Gabarit { pub height: f32, pub reach: f32, pub membres: [Option<Membre>; 7] }

pub fn lire(noms: &[String]) -> Vec<Gabarit> {
    #[derive(Deserialize)]
    struct MeshJ { p: Vec<f32>, side: u8 }
    #[derive(Deserialize)]
    struct MembreJ { queue: Option<Vec<f32>>, meshes: Vec<MeshJ> }
    #[derive(Deserialize)]
    struct EspJ { name: String, height: f32, reach: f32, membres: Vec<Option<MembreJ>> }
    #[derive(Deserialize)]
    struct J { especes: Vec<EspJ> }
    let path = format!("{}/coups.json", crate::ASSETS);
    let j: J = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path} : {e} (outils/exporter-coups.mjs)"))).unwrap();
    noms.iter().map(|n| {
        let e = j.especes.iter().find(|e| &e.name == n).unwrap_or_else(|| panic!("coups.json : pas de {n}"));
        let membres = std::array::from_fn(|k| e.membres.get(k).and_then(|m| m.as_ref()).map(|m| {
            assert!(m.meshes.iter().all(|x| x.side == 0), "coups.json : un membre vu des deux côtés"); // shortcut: FrontSide only, as all are; BackSide/DoubleSide if one comes
            let tris: Vec<[Vec3; 3]> = m.meshes.iter().flat_map(|x| x.p.chunks(9).map(|t| [Vec3::new(t[0], t[1], t[2]), Vec3::new(t[3], t[4], t[5]), Vec3::new(t[6], t[7], t[8])])).collect();
            let (lo, hi) = tris.iter().flatten().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), p| (a.min(*p), b.max(*p)));
            let c = (lo + hi) / 2.0;
            let r = tris.iter().flatten().map(|p| p.distance(c)).fold(0.0, f32::max) + 1e-3;
            Membre { queue: m.queue.as_ref().map(|q| Mat4::from_cols_slice(q)), tris, c, r, lo, hi }
        }));
        Gabarit { height: e.height, reach: e.reach, membres }
    }).collect()
}

// three.js Ray.intersectTriangle, back faces culled: the distance along d (in d's lengths), if it meets the triangle ahead
fn tri(o: Vec3, d: Vec3, [a, b, c]: &[Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (*b - *a, *c - *a);
    let n = e1.cross(e2);
    let ddn = d.dot(n);
    if ddn >= 0.0 { return None; }
    let q = o - *a;
    let b1 = -d.dot(q.cross(e2));
    let b2 = -d.dot(e1.cross(q));
    if b1 < 0.0 || b2 < 0.0 || b1 + b2 > -ddn { return None; }
    let qdn = q.dot(n);
    if qdn < 0.0 { return None; }
    Some(qdn / -ddn)
}

// vignette.js touch: a ray down the shot's way through (p), from r before to r after it; the nearest limb it meets and where.
// w: each limb's matrix in the world (None: lost, or none)
pub fn toucher(g: &Gabarit, w: &[Option<Mat4>; 7], p: Vec3, v: Vec3) -> Option<(usize, Vec3)> {
    let r = 0.3 + g.height * 0.3;
    let aim = v.normalize();
    let o = p - aim * r;
    rayon(g, w, o, aim, 2.0 * r).map(|(k, t)| (k, o + aim * t))
}

// the nearest limb a ray from o along aim (unit) meets within far, and how far (also the cross's aim, vignette.js target)
pub fn rayon(g: &Gabarit, w: &[Option<Mat4>; 7], o: Vec3, aim: Vec3, far: f32) -> Option<(usize, f32)> {
    let mut best: Option<(usize, f32)> = None;
    for (k, (m, w)) in g.membres.iter().zip(w).enumerate() {
        let (Some(m), Some(w)) = (m, w) else { continue };
        let inv = w.inverse();
        let (lo, ld) = (inv.transform_point3(o), inv.transform_vector3(aim)); // unnormalised: its lengths are the world's metres
        let q = m.c - lo;
        let tc = q.dot(ld) / ld.length_squared();
        if (q - ld * tc).length_squared() > m.r * m.r { continue; } // misses its ball
        for t in &m.tris {
            if let Some(s) = tri(lo, ld, t) { if s <= best.map_or(far, |b| b.1) { best = Some((k, s)); } }
        }
    }
    best
}

// a limb's state (vignette.js part.userData): its share of life (none till first struck), hanging limp, lost and how; iced, burning, dented; a big build's first harpoon in it;
// sy: squashed (a blunt blow on a limp one, a burn)
#[derive(Clone, Debug)]
pub struct Bout { pub hp: Option<f32>, pub full: f32, pub limp: bool, pub gone: Option<Mal>, pub frozen: f32, pub burn: f32, pub dps: f32, pub dent: f32, pub harpon: bool, pub sy: f32, zone: bool }
impl Default for Bout { fn default() -> Bout { Bout { hp: None, full: 0.0, limp: false, gone: None, frozen: 0.0, burn: 0.0, dps: 0.0, dent: 0.0, harpon: false, sy: 1.0, zone: false } } }

// a piece cut off, flung (vignette.js fling, its tick): from where it was, the shot's way a little and a hop, tumbling; it bounces on the ground and lies there, 8 s
#[derive(Clone, Debug)]
pub struct Vol { pub pc: usize, at: Vec3, rot: Vec3, size: Vec3, v: Vec3, spin: f32, t: f32 }
impl Vol {
    pub fn new(pc: usize, w: Mat4, shot: Vec3, rnd: &mut impl FnMut() -> f32) -> Vol {
        let (size, q, at) = w.to_scale_rotation_translation();
        let rot = Vec3::from(q.to_euler(EulerRot::XYZ));
        let v = Vec3::new(shot.x * 0.15 + (rnd() - 0.5) * 2.0, 3.0, shot.z * 0.15 + (rnd() - 0.5) * 2.0);
        Vol { pc, at, rot, size, v, spin: (rnd() - 0.5) * 12.0, t: 0.0 }
    }
    // vignette.js shards: an ice chunk, flung every way from at
    pub fn jete(at: Vec3, rnd: &mut impl FnMut() -> f32) -> Vol {
        let v = Vec3::new((rnd() - 0.5) * 5.0, 2.0 + rnd() * 3.0, (rnd() - 0.5) * 5.0);
        Vol { pc: 0, at, rot: Vec3::ZERO, size: Vec3::ONE, v, spin: (rnd() - 0.5) * 12.0, t: 0.0 }
    }
    // false: its while is over
    pub fn tick(&mut self, dt: f32, floor: impl Fn(f32, f32) -> f32) -> bool {
        self.t += dt;
        self.v.y -= 12.0 * dt;
        self.at += self.v * dt;
        let y = floor(self.at.x, self.at.z) + 0.05;
        if self.at.y < y { self.at.y = y; self.v.y *= -0.3; self.v.x *= 0.5; self.v.z *= 0.5; self.spin *= 0.5; }
        self.rot.x += self.spin * dt;
        self.rot.z += self.spin * 0.6 * dt;
        self.t <= 8.0
    }
    pub fn monde(&self) -> Mat4 { Mat4::from_scale_rotation_translation(self.size, Quat::from_euler(EulerRot::XYZ, self.rot.x, self.rot.y, self.rot.z), self.at) }
}

// a body's death: since when, how, which (jeu/morts.js)
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // how: its sound and its card, lot 3d3
pub struct Chute { pub t: f32, pub how: Mal, pub mort: u8, pub fond: Option<Fond> } // fond: thrown into the lava, the icy water or the void

// what befell a body, for the rules (regles/): a limb lost (all: its last arm or leg), its death
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fait { Membre { k: usize, how: Mal, all: bool }, Mort(Mal), Plonge(Fond) }

// a body's wounds: its life, its limbs (has: those it is built with), dead, pushed, how fast it still goes (legs lost, iced), its hips sunk (no feet); by: who struck last (its species, None: the bodiless walker), by_t seconds ago
// hits: its wounds as the smooth body carves them (heros.js hit), n: changed n times (their texture row re-sent); vols: its pieces cut off; goo: what its burning limbs melt to; faits: what befell it, till regles/ reads them
#[derive(Component, Clone, Debug)]
pub struct Vie { pub life: f32, pub bouts: [Bout; 7], pub has: [bool; 7], pub dead: Option<Chute>, pub push: Option<Vec2>, pub pause: f32, pub leg_pace: f32, pub pace: f32, pub hip: f32, pub by: Option<usize>, pub by_t: f32, pub hits: Vec<Touche>, pub n: u32, pub vols: Vec<Vol>, pub goo: Option<u32>, pub faits: Vec<Fait>, pub abri: bool, pub stun: f32, pub pantin: bool, pub loin: Vec<Loin> } // abri: the walker under its M shield (bouclier/), nothing harms it; stun: a shove's stun, the stars (etourdi/); pantin: another machine's body (reseau/), its wounds shown, its harm its owner's; loin: what befell it here only, for its owner (reseau/)
impl Vie {
    // vignette.js renew: whole again
    pub fn new(g: &Gabarit, life: f32) -> Vie { Vie { life, bouts: Default::default(), has: std::array::from_fn(|k| g.membres[k].is_some()), dead: None, push: None, pause: 0.0, leg_pace: 1.0, pace: 1.0, hip: 1.0, by: None, by_t: 99.0, hits: vec![], n: 0, vols: vec![], goo: None, faits: vec![], abri: false, stun: 0.0, pantin: false, loin: vec![] } }
    // heros.js lostA: the pieces 1–5 gone, 3 bits each, how (the tail is the torso's to the shader)
    pub fn lost(&self) -> u32 { (1..6).filter(|&k| !self.touchable(k)).fold(0, |a, k| a | self.bouts[k].gone.map_or(1, Mal::moignon) << (3 * (k - 1))) }
    // heros.js hit: the marks the thrower's weapon leaves (its own, else its kind's) on the piece it struck (the tail: the torso), pc's matrix in the world
    pub fn marquer(&mut self, k: usize, piece: Mat4, by: Option<usize>, kind: &str, point: Vec3, dir: Vec3, t: f32, torso_w: f32, spin: f32) {
        use blessures::*;
        let own: [(&str, &[u8]); 8] = [("freeze", &[FROST, SPEAR]), ("pierce", &[HOLE]), ("cut", &[SLIT]), ("melt", &[BURN]), ("blunt", &[DENT]), ("cut", &[SLIT, SLIT]), ("melt", &[PIT]), ("pierce", &[QUILL])];
        let ks: &[u8] = match (by.map(|sp| own[sp]), kind) { (Some((o, ks)), _) if o == kind => ks, (_, "pierce") => &[HOLE], (_, "cut") => &[SLIT], (_, "melt") => &[BURN], (_, "freeze") => &[FROST], (_, "blunt") => &[DENT], _ => return };
        self.marquer_ks(k, piece, ks, point, dir, t, torso_w, spin);
    }
    // the same with the marks given (a power's own: armes2/)
    #[allow(clippy::too_many_arguments)]
    pub fn marquer_ks(&mut self, k: usize, piece: Mat4, ks: &[u8], point: Vec3, dir: Vec3, t: f32, torso_w: f32, spin: f32) {
        blessures::toucher(&mut self.hits, piece, if k == QUEUE { TORSE } else { k }, ks, point, dir, t, torso_w, spin);
        self.n += 1;
    }
    // limbsOf: what can still be hit
    pub fn touchable(&self, k: usize) -> bool { self.has[k] && self.bouts[k].gone.is_none() }
    pub fn feet(&self) -> usize { (4..6).filter(|&k| self.has[k] && self.bouts[k].gone.is_none() && !self.bouts[k].limp).count() } // vignette.js lose: a limp leg is a stub in b.legs too, no foot
    // the head still on and upright (vignette.js b.head, a stub once lost or limp)
    fn head_on(&self) -> bool { self.touchable(TETE) && !self.bouts[TETE].limp }
}

// what this machine alone did to another one's body (an R weapon, a spell, a swap; the shots fly everywhere and need none), sent to its owner (reseau/)
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Loin { Coup { k: u8, s: Arme, power: f32, v: [f32; 3], by: Option<u8>, zone: bool }, Sort { k: u8, by: u8 }, Poser([f32; 3]) }
// blesser, its owner told when the body is another machine's
pub fn frapper(v: &mut Vie, e: &ArmeEsp, k: usize, c: &Coup) -> bool {
    if v.pantin && !v.abri { v.loin.push(Loin::Coup { k: k as u8, s: c.s.clone(), power: c.power, v: c.v.to_array(), by: c.by.map(|b| b as u8), zone: c.zone }); }
    blesser(v, e, k, c)
}

// a blow: the shot's weapon and power, its way, who threw it (species; None: the bodiless walker), a lobbed one's zone (vignette.js splash)
pub struct Coup<'a> { pub s: &'a Arme, pub power: f32, pub v: Vec3, pub by: Option<usize>, pub zone: bool }

// jeu/morts.js mortPar (heros/jeu.json's order: Morse … Lapin), PAR_TYPE
fn mort_par(sp: usize, tete: bool, torse: bool, zone: bool) -> u8 {
    [if torse { 3 } else { 4 }, 1, if tete { 10 } else { 5 }, if zone { 7 } else { 11 }, if tete && !zone { 9 } else { 12 }, if tete { 10 } else { 6 }, if tete { 13 } else { 8 }, 2][sp]
}
fn par_type(how: Mal) -> u8 { match how { Mal::Blunt => 9, Mal::Melt => 7, Mal::Pierce => 1, Mal::Freeze | Mal::Shatter => 4, Mal::Cut => 6 } }

// vignette.js lose: the limb hangs (pierced, crushed) or goes (cut off, melted, shattered); the legs left set the pace, none: on its belly
pub(crate) fn lose(v: &mut Vie, k: usize, how: Mal) {
    let b = &mut v.bouts[k];
    if matches!(how, Mal::Pierce | Mal::Blunt) { b.limp = true; if how == Mal::Blunt { b.sy *= 0.6; } } else { b.gone = Some(how); }
    let feet = v.feet();
    v.leg_pace = [0.15, 0.45, 1.0][feet];
    if feet == 0 { v.hip *= 0.3; }
    let all = (2..6).contains(&k) && (2..6).all(|j| !v.touchable(j) || v.bouts[j].limp); // nothing left but the torso and the head (vignette.js severed: no feet, no arm)
    v.faits.push(Fait::Membre { k, how, all });
}

// vignette.js die: the death its killer's weapon gives by the piece it took; a beheading takes the head, a blunt one flings it
fn die(v: &mut Vie, how: Mal, dir: Vec3, zone: bool, tete: bool, torse: bool) {
    if v.dead.is_some() { return; }
    let mort = v.by.map_or(par_type(how), |sp| mort_par(sp, tete, torse, zone));
    v.dead = Some(Chute { t: 0.0, how, mort, fond: None });
    v.faits.push(Fait::Mort(how));
    if how == Mal::Cut && mort == 10 && v.head_on() { lose(v, TETE, Mal::Cut); }
    if how == Mal::Blunt { let l = dir.x.hypot(dir.z); let l = if l > 0.0 { l } else { 1.0 }; v.push = Some(Vec2::new(dir.x, dir.z) * 9.0 / l); }
}

// vignette.js harm: the life and the limb's share go down; a limb at 0 is lost, the body at 0 (or headless) dies
fn harm(v: &mut Vie, k: usize, dmg: f32, how: Mal, dir: Vec3, zone: bool) {
    let head = k == TETE && v.head_on();
    v.life -= dmg;
    let b = &mut v.bouts[k];
    if !b.limp {
        let hp = b.hp.get_or_insert(0.0);
        *hp -= dmg;
        if *hp <= 0.0 && k != TORSE { lose(v, k, how); }
    }
    let b = &v.bouts[k];
    if v.life <= 0.0 || (head && (b.gone.is_some() || b.limp)) { die(v, how, dir, zone, head, k == TORSE); }
}

// vignette.js wound: a shot on limb k of a body of species e; true when it leaves its mark on the smooth body (heros.js hit)
pub fn blesser(v: &mut Vie, e: &ArmeEsp, k: usize, c: &Coup) -> bool {
    if v.abri { return false; } // vignette.js wound: (b === body && shield.on)
    let s = c.s;
    if v.pantin { (v.by, v.by_t) = (c.by, 0.0); return Mal::de(&s.kind).is_some(); } // vignette.js wound on b.net: the wound seen, its owner's machine decides the harm
    let Some(kind) = Mal::de(&s.kind) else { return false };
    let head = k == TETE && v.head_on();
    let matter = e.resist.get(&s.kind).copied().unwrap_or(1.0);
    let dmg = s.damage * c.power * matter * if head { 2.0 } else { 1.0 } * if kind == Mal::Cut && k == TORSE { 0.5 } else { 1.0 };
    (v.by, v.by_t) = (c.by, 0.0);
    let b = &mut v.bouts[k];
    if b.hp.is_none() { b.full = e.build.life * if k == TORSE { 1.0 } else if head { 0.7 } else { 0.35 }; b.hp = Some(b.full); }
    let tranche = s.sever && k != TORSE && (e.build.name != "Grand" || head || { b.harpon = !b.harpon; !b.harpon }); // a big build's arm or leg takes two harpoons, its head one
    if b.frozen > 0.0 || tranche { b.frozen = 0.0; let hp = b.hp.unwrap(); harm(v, k, dmg.max(hp), Mal::Shatter, c.v, c.zone); return false; } // the ice breaks at the next blow
    match kind {
        Mal::Melt => { b.dps = ((if b.burn > 0.0 { b.burn * b.dps } else { 0.0 }) + dmg) / 3.0; b.burn = 3.0; b.zone = c.zone; v.goo = s.goo.or(s.splash); return true; } // the harm comes as it burns, its limbs melting to its goo
        Mal::Freeze => b.frozen = 4.0 * matter,
        Mal::Blunt => { // pushed as hard as the stone weighs
            let l = c.v.x.hypot(c.v.z);
            let f = 6.0 * matter * (s.damage / 30.0).min(1.0) / if l > 0.0 { l } else { 1.0 };
            b.dent = 1.0;
            v.push = Some(Vec2::new(c.v.x, c.v.z) * f);
            v.pause = 0.6;
        }
        _ => {}
    }
    harm(v, k, dmg, kind, c.v, c.zone);
    true
}

// vignette.js plunge: thrown in, gone at once; whoever threw last scores it (regles/), no essence
pub fn plonger(v: &mut Vie, fond: Fond) {
    if v.dead.is_some() || v.pantin { return; }
    (v.life, v.push) = (0.0, None);
    v.dead = Some(Chute { t: 0.0, how: Mal::Pierce, mort: fond.mort(), fond: Some(fond) }); // how: none of the five (no rime)
    v.faits.push(Fait::Plonge(fond));
}

// vignette.js's tick of the sore bodies: pushed (where ok lets it, into the deep ground: a plunge), burning down, thawing, the dents going; the dead one's clock
pub fn soigner(v: &mut Vie, dt: f32, at: &mut Vec2, ok: impl Fn(Vec2) -> bool, fond: impl Fn(Vec2) -> Option<Fond>) {
    if let Some(p) = v.push {
        let q = *at + p * dt;
        if ok(q) { *at = q; } else if v.dead.is_none() && let Some(f) = fond(q) { *at = q; plonger(v, f); }
        let p = p * (1.0 - (dt * 4.0).min(1.0)); // shortcut: a push dies as fast under a Glaçon (vignette.js: 0.6, the ice block glides on), pass the spell here if that glide matters
        v.push = (v.push.is_some() && p.length() >= 0.1).then_some(p);
    }
    v.pause = (v.pause - dt).max(0.0);
    v.stun = (v.stun - dt).max(0.0);
    v.by_t += dt;
    if let Some(d) = v.dead.as_mut() { d.t += dt; return; }
    let mut cold = false;
    for k in 0..7 {
        if !v.touchable(k) { continue; }
        if v.bouts[k].burn > 0.0 {
            let b = &mut v.bouts[k];
            b.burn -= dt;
            if k != TORSE { b.sy = (b.hp.unwrap_or(b.full) / b.full).max(0.3); } // sagging as it goes
            let (dps, zone) = (b.dps, b.zone);
            harm(v, k, dps * dt, Mal::Melt, Vec3::ZERO, zone);
            if v.dead.is_some() { break; }
        }
        let b = &mut v.bouts[k];
        if b.frozen > 0.0 { cold = true; b.frozen -= dt; }
        if b.dent > 0.0 { b.dent = (b.dent - dt * 3.0).max(0.0); }
    }
    v.pace = v.leg_pace * if cold { 0.4 } else { 1.0 };
}

// the six pieces in the body's frame as its wounds leave them (vignette.js lose, the tick): a limp arm hangs from the torso, a limp leg lies forward (flat out with no feet left),
// crushed or burnt down, dented; the hips sunk with no feet (especes.js pose: who.hip)
// shortcut: a dented torso does not widen its head and arms (three.js's children), a dent goes in 0.3 s
pub fn poser(a: &At, u: f32, gait: f32, v: &Vie) -> [Mat4; 6] {
    let stands = |k: usize| v.has[k] && !v.bouts[k].limp && v.bouts[k].gone.is_none();
    let mut at = a.clone();
    at.hip *= v.hip;
    let mut p = pose(&at, u, gait, [stands(4), stands(5)]);
    let flat = !stands(4) && !stands(5);
    for k in 2..6 {
        if !(v.has[k] && v.bouts[k].limp) { continue; }
        let x = if k % 2 == 0 { -1.0 } else { 1.0 };
        p[k] = if k >= 4 { Mat4::from_translation(Vec3::new(x * a.leg[0], a.hip, a.leg[1])) * Mat4::from_rotation_x(if flat { -1.5 } else { -0.4 }) }
            else { p[TORSE] * Mat4::from_translation(Vec3::new(x * a.arm[0], a.arm[1], a.arm[2])) * Mat4::from_rotation_x(0.1) };
    }
    for (k, m) in p.iter_mut().enumerate() {
        let b = &v.bouts[k];
        let w = 1.0 + 0.3 * b.dent;
        if w != 1.0 || b.sy != 1.0 { *m *= Mat4::from_scale(Vec3::new(w, b.sy, w)); }
    }
    p
}
// each limb in the world (the tail on the torso), those that can still be hit; g: the body's place
pub fn monde(gb: &Gabarit, g: Mat4, p: &[Mat4; 6], v: &Vie) -> [Option<Mat4>; 7] {
    std::array::from_fn(|k| v.touchable(k).then(|| if k == QUEUE { g * p[TORSE] * gb.membres[k].as_ref().and_then(|m| m.queue).unwrap_or(Mat4::IDENTITY) } else { g * p[k] }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Rayon { p: [f32; 3], v: [f32; 3], part: i32, point: Option<[f32; 3]> }
    #[derive(Deserialize)]
    struct Debout { sp: usize, m: Vec<Option<Vec<f32>>>, rays: Vec<Rayon> }
    #[derive(Deserialize)]
    struct PartJ { hp: Option<f32>, limp: bool, gone: Option<String>, frozen: f32, burn: f32, dps: f32, harpon: bool }
    #[derive(Deserialize)]
    struct MortJ { how: String, mort: u8 }
    #[derive(Deserialize)]
    struct Pas { i: usize, life: f32, dead: Option<MortJ>, push: Option<[f32; 2]>, parts: Vec<Option<PartJ>> }
    #[derive(Deserialize)]
    struct Suite { shooter: usize, sp: usize, seq: Vec<Pas> }

    // TOHU_COUPS=<folder> (outils/exporter-coups.mjs): the rays touch() cast at each bot standing, the wounds in a row on a fresh one, against the JS's
    #[test]
    fn coups_comme_le_js() {
        let Ok(dir) = crate::reglages::temoin("TOHU_COUPS") else { eprintln!("TOHU_COUPS absent : test sauté"); return };
        let armes = super::super::Armes::lire();
        let noms: Vec<String> = armes.especes.iter().map(|a| a.name.clone()).collect();
        assert_eq!(noms, ["Morse", "Manchot", "Fennec", "Varan", "Bouquetin", "Chouette", "Grenouille", "Lapin"]); // mort_par's order
        let gabs = lire(&noms);
        // the rays: same limb, same point
        let debout: Vec<Debout> = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/touches.json")).unwrap()).unwrap();
        let (mut n, mut faux) = (0, vec![]);
        for d in &debout {
            let w: [Option<Mat4>; 7] = std::array::from_fn(|k| d.m.get(k).and_then(|m| m.as_ref()).map(|m| Mat4::from_cols_slice(m)));
            for (j, r) in d.rays.iter().enumerate() {
                n += 1;
                let got = toucher(&gabs[d.sp], &w, Vec3::from(r.p), Vec3::from(r.v));
                let ok = match (got, r.point) { (None, None) => r.part < 0, (Some((k, p)), Some(q)) => k as i32 == r.part && p.distance(Vec3::from(q)) < 2e-3, _ => false };
                if !ok { faux.push(format!("{} rayon {j} : JS {} {:?}, Rust {:?}", noms[d.sp], r.part, r.point, got)); }
            }
        }
        eprintln!("{n} rayons, {} touchent un membre, {} diffèrent", debout.iter().flat_map(|d| &d.rays).filter(|r| r.part >= 0).count(), faux.len());
        for f in faux.iter().take(12) { eprintln!("{f}"); }
        assert!(faux.len() * 500 <= n, "{} rayons sur {n} diffèrent", faux.len()); // a few on an edge, in f32
        // the wounds: the life, each limb, the death, the push after each blow
        let suites: Vec<Suite> = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/blessures.json")).unwrap()).unwrap();
        let mut faux = vec![];
        for s in &suites {
            let (a, e) = (&armes.especes[s.shooter], &armes.especes[s.sp]);
            let mut v = Vie::new(&gabs[s.sp], e.build.life);
            for (j, p) in s.seq.iter().enumerate() {
                blesser(&mut v, e, p.i, &Coup { s: &a.shot, power: a.build.power, v: Vec3::Z, by: Some(s.shooter), zone: false });
                let near = |a: f32, b: f32| (a - b).abs() < 1e-3 * (1.0 + b.abs());
                let mut bad = vec![];
                if !near(v.life, p.life) { bad.push(format!("vie {} ≠ {}", v.life, p.life)); }
                match (&v.dead, &p.dead) { (None, None) => {}, (Some(d), Some(m)) if Mal::de(&m.how) == Some(d.how) && d.mort == m.mort => {}, (d, m) => bad.push(format!("mort {d:?} ≠ {:?}", m.as_ref().map(|m| (&m.how, m.mort)))) }
                match (v.push, p.push) { (None, None) => {}, (Some(a), Some(b)) if near(a.x, b[0]) && near(a.y, b[1]) => {}, (a, b) => bad.push(format!("poussée {a:?} ≠ {b:?}")) }
                for (k, q) in p.parts.iter().enumerate() {
                    let Some(q) = q else { continue };
                    let b = &v.bouts[k];
                    let same = match (b.hp, q.hp) { (None, None) => true, (Some(x), Some(y)) => near(x, y), _ => false } && b.limp == q.limp && b.gone == q.gone.as_deref().and_then(Mal::de) && near(b.frozen, q.frozen) && near(b.burn, q.burn) && near(b.dps, q.dps) && b.harpon == q.harpon;
                    if !same { bad.push(format!("membre {k} : Rust {b:?}")); }
                }
                if !bad.is_empty() { faux.push(format!("{} sur {} coup {j} (membre {}) : {}", noms[s.shooter], noms[s.sp], p.i, bad.join(", "))); break; }
            }
        }
        for f in faux.iter().take(12) { eprintln!("{f}"); }
        eprintln!("{} suites, {} coups, {} morts", suites.len(), suites.iter().map(|s| s.seq.len()).sum::<usize>(), suites.iter().filter(|s| s.seq.last().is_some_and(|p| p.dead.is_some())).count());
        assert!(faux.is_empty(), "{} suites sur {} diffèrent", faux.len(), suites.len());
    }
}
