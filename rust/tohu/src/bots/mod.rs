// Lot 3c, the bots (jeu/vignette.js folk, think, go, roam): one per species, where the JS world spawns them (assets/marche.json, outils/exporter-marche.mjs),
// each walking the whole world by the walker's rule toward the nearest foe (the embodied walker, a bot of another home): it closes in past 14 m, backs off under 7 m,
// circles in between facing its foe, changing side every 1.5–3.5 s; up the jumpers as the walker. heros/jeu.rs dresses them in their bodies.
// No foe in sight, it goes to take the nearest ring not its team's (regles/); an enemy's essence within 25 m comes first (vignette.js quest, soul).
// The orb (monstres/): a free one within 100 m, then carried to a ring of its team (any, if it holds none), goes first even in a fight, throwing on the way.
// Their E spells (pouvoirs/): a bot under one is moved by it, not by its mind; the walrus steps in to dance. A puppet (reseau/: another machine's) has no mind here.
pub mod route;

use bevy::prelude::*;
use serde::Deserialize;
use crate::marche::{sol::Sol, Moi};
use route::Chemins;
use crate::tirs::coups::Vie;
use crate::bonus::{fois, Bonus, Don, Sorte, Spot, CAMO};

const FAR: f32 = 14.0;
const NEAR: f32 = 7.0;
const LOW: f32 = 0.35; // vignette.js BOT.low: below it, a heart

// the bots' levels (niveaux.js, user 02/12: « les bots sont trop durs »), Difficile the bots as they were: sight, how far it picks a fight (m); slow, its reload × the player's;
// off, its throw's spread (rad); react, the beat before throwing at a foe just seen (s)
// act, its E spell's wait × the species' (pouvoirs/)
// shortcut: chosen by TOHU_NIVEAU=facile|normal|difficile (Normal by default), no start box nor room before lot 4
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Niveau { pub sight: f32, pub slow: f32, pub off: f32, pub act: f32, pub react: f32 }
pub const NIVEAUX: [(&str, Niveau); 3] = [
    ("facile", Niveau { sight: 20.0, slow: 3.5, off: 0.5, act: 3.0, react: 1.2 }),
    ("normal", Niveau { sight: 28.0, slow: 2.4, off: 0.3, act: 1.8, react: 0.7 }),
    ("difficile", Niveau { sight: 35.0, slow: 1.6, off: 0.15, act: 1.0, react: 0.0 }),
];
impl Niveau {
    pub fn de(k: &str) -> Niveau { NIVEAUX.iter().find(|(n, _)| *n == k).map_or(NIVEAUX[1].1, |(_, v)| *v) }
}
const PACE: [f32; 4] = [2.0, 5.0, 2.0, 6.0]; // walk, run, the pause's shortest and longest

#[derive(Clone, Copy, PartialEq)]
enum Etat { Pause, Walk, Flee, Chase }

// a jumper's throw: from where it took off to its landing
struct Saut { x: f32, z: f32, y: f32, to: Vec3, t: f32 }

#[derive(Component)]
pub struct Bot {
    pub sp: usize, pub home: String, pub height: f32, nid: (f32, f32, f32), // nid: where it was born, and its heading there
    pub x: f32, pub z: f32, pub y: f32, pub gy: f32, pub h: f32, pub face: Option<f32>, pub u: f32, pub gait: f32, pub hors: bool, // y: drawn (the jumper's arc); hors: the walker's body (the walker's species), the walk moves it
    pub echelle: Vec3, pub roule: f32, // a spell's shape (pouvoirs/): swollen, rolled up tumbling
    v: f32, etat: Etat, t: f32, turn: f32,
    path: Option<Vec<usize>>, ret: f32, was: Option<(f32, f32, f32)>, saut: Option<Saut>, on_pad: Option<usize>,
    flip: f32, side: f32, pub look: f32, pub sees: bool, pub cible: Option<Cible>, pub reload: f32, // cible: the nearest foe within sight (tirs/ throws at it)
    pub duel: Option<Entity>, // the balance bench's foe (equilibre/): its only foe, its shots strike it only (vignette.js b.duel)
}

// the species as heros/jeu.json names them: their home and height
#[derive(Deserialize)]
struct Esp { name: String, home: String, taille: f32 }
#[derive(Deserialize)]
struct Jeu { especes: Vec<Esp> }

#[derive(Resource)]
pub struct Hasard(u32);
impl Hasard { pub fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; self.0 as f32 / 4294967296.0 } }

pub struct BotsPlugin;
impl Plugin for BotsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Niveau::de(&std::env::var("TOHU_NIVEAU").unwrap_or_default()));
        if !crate::heros::jeu_actif() || std::env::var("TOHU_SANS").is_ok_and(|s| s.contains("bots")) { return; } // TOHU_SANS=bots: none, to measure what they cost
        app.insert_resource(Hasard(0x9e3779b9)).add_systems(Startup, semer.after(crate::marche::partir)).add_systems(Update, avancer.after(crate::marche::marcher).run_if(crate::salle::en_jeu));
    }
}

// the ways, and every species straight away when the game starts without the room (salle/ direct)
fn semer(mut commands: Commands, sol: Res<Sol>) {
    commands.insert_resource(Chemins::new(&sol));
    if crate::salle::direct() { naitre(&mut commands, &sol, [true; 8]); }
}

// the bots of the species in the game (cast), each where marche.json's folk was born
pub fn naitre(commands: &mut Commands, sol: &Sol, cast: [bool; 8]) {
    let path = format!("{}/heros/jeu.json", crate::ASSETS);
    let jeu: Jeu = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap_or_else(|e| panic!("{path} : {e}"));
    for (k, g) in sol.gens.iter().enumerate() {
        let Some(sp) = jeu.especes.iter().position(|e| e.name == g.name).filter(|&sp| cast[sp]) else { continue };
        let e = &jeu.especes[sp];
        let gy = sol.floor(g.x, g.z);
        commands.spawn(Bot {
            sp, home: e.home.clone(), height: e.taille, nid: (g.x, g.z, g.h), x: g.x, z: g.z, y: gy, gy, h: g.h, face: None, u: (k % 2) as f32 * 1.3, gait: 0.0, hors: false, echelle: Vec3::ONE, roule: 0.0,
            v: 0.0, etat: Etat::Pause, t: 1.0, turn: 0.0, path: None, ret: 0.0, was: None, saut: None, on_pad: None, flip: 2.0, side: 1.0, look: 0.0, sees: false, cible: None, reload: 0.0, duel: None,
        });
    }
}

impl Bot {
    // back standing, nothing in mind (vignette.js renew): at its bed (regles/ lit), else where it was born
    pub fn renaitre(&mut self, sol: &Sol, lit: Option<(f32, f32)>) {
        (self.x, self.z, self.h) = self.nid;
        if let Some((x, z)) = lit { (self.x, self.z) = (x, z); }
        self.gy = sol.floor(self.x, self.z);
        self.y = self.gy;
        (self.face, self.cible, self.sees, self.path, self.saut, self.was, self.etat, self.t, self.gait) = (None, None, false, None, None, None, Etat::Pause, 1.0, 0.0);
    }
    // put down at (x, z) by a spell (vignette.js poser), its way to be found again
    pub fn poser(&mut self, sol: &Sol, x: f32, z: f32, from: f32) { (self.x, self.z, self.path) = (x, z, None); self.gy = sol.ground_at(x, z, from); self.y = self.gy; }
    // its body in the world as drawn and as struck, its species' size s (three.js's rotation order: x then y)
    pub fn monde(&self, s: f32) -> Mat4 { Mat4::from_scale_rotation_translation(Vec3::splat(s) * self.echelle, Quat::from_rotation_x(self.roule) * Quat::from_rotation_y(self.face.unwrap_or(self.h)), Vec3::new(self.x, self.y, self.z)) }
    // where it may step (vignette.js b.ok)
    pub fn ok(&self, sol: &Sol, x: f32, z: f32) -> bool { !sol.deep(x, z) && sol.can(x, z, self.gy, (self.x, self.z), self.height, false) }
}

// a foe as a bot sees it (qui: its body; none for a place to go)
#[derive(Clone, Copy)]
pub struct Cible { pub x: f32, pub z: f32, pub y: f32, pub height: f32, pub qui: Option<Entity> }

pub fn avancer(time: Res<Time>, sol: Res<Sol>, me: Res<Moi>, regles: Option<Res<crate::regles::Regles>>, monstres: Option<Res<crate::monstres::Monstres>>, ames: Query<&crate::heros::Essence>, bonus: Option<Res<Bonus>>, armes: Option<Res<crate::tirs::Armes>>, mut ch: ResMut<Chemins>, mut rnd: ResMut<Hasard>, nv: Res<Niveau>, mut bots: Query<(Entity, &mut Bot, Option<&Vie>, Option<&Don>, Option<&crate::pouvoirs::Pouvoir>, Has<crate::reseau::Pantin>)>, faux: Query<&crate::pouvoirs::Leurre>) {
    let dt = time.delta_secs().min(0.1);
    let hors = bots.iter().find(|t| me.corps.is_some_and(|c| c.sp == t.1.sp)).map(|t| t.0);
    let moi = me.corps.filter(|_| !me.fly && !me.abri && me.mort.is_none()).map(|c| Cible { x: me.x, z: me.z, y: me.eye - c.oeil, height: c.taille, qui: hors }); // the walker, embodied and not flying
    let camo = |d: Option<&Don>| d.is_some_and(|d| d.a(Sorte::Camo)); // seen only within 8 m
    let moi_home = bots.iter().find(|t| me.corps.is_some_and(|c| c.sp == t.1.sp)).map(|t| t.1.home.clone()); // the walker's team: never its teammates' foe
    let banc = crate::equilibre::actif();
    let moi_camo = bots.iter().any(|(_, b, _, d, ..)| me.corps.is_some_and(|c| c.sp == b.sp) && camo(d));
    let tous: Vec<_> = bots.iter().map(|(e, b, v, d, ..)| (e, b.home.clone(), Cible { x: b.x, z: b.z, y: b.y, height: b.height, qui: Some(e) }, b.hors || me.corps.is_some_and(|c| c.sp == b.sp) || v.is_some_and(|v| v.dead.is_some()), camo(d))).collect(); // the dead: nobody's foe
    for (e, mut b, v, don, po, pantin) in &mut bots {
        b.hors = me.corps.is_some_and(|c| c.sp == b.sp);
        if let Some(c) = me.corps.filter(|_| b.hors) { // the walker's body: where the walk takes it, the feet sinking with the eye; dead, it lies the way it fell
            (b.x, b.z, b.gy, b.y, b.u, b.gait) = (me.x, me.z, me.y, me.eye - c.oeil * c.crouch, me.allure.u, me.allure.gait);
            b.face = Some(me.mort.map_or(me.yaw, |d| d.yaw0) + std::f32::consts::PI);
            continue;
        }
        if pantin { continue; } // another machine moves it (reseau/)
        if banc && b.duel.is_none() && v.is_none_or(|v| v.dead.is_none()) { (b.cible, b.gait) = (None, 0.0); continue; } // vignette.js: on the balance bench, a bot out of a duel (a winner, the round's odd one) stands still, a dummy
        if v.is_some_and(|v| v.dead.is_some()) { (b.cible, b.sees, b.gait) = (None, false, 0.0); continue; } // dead: its death only (vignette.js mourn)
        if v.is_some_and(|v| v.pause > 0.0) || po.is_some_and(|p| p.tient()) { b.cible = None; continue; } // knocked: stunned a beat; under a spell or charging, it moves it
        let pace = v.map_or(1.0, |v| v.pace) * fois(don, Sorte::Plume) * if po.and_then(|p| p.k()) == Some(crate::pouvoirs::K::Gonfle) { 0.45 } else { 1.0 }; // a lost leg, a frozen body: slower; the Plume, faster; swollen, slow
        if b.saut.is_none() { // a jumper throws a bot as it throws the walker
            let p = sol.tremplins.iter().position(|p| (b.x - p.x).hypot(b.z - p.z) < 1.1 && (b.gy - p.y).abs() < 0.3);
            if let Some(k) = p && p != b.on_pad { let q = &sol.tremplins[k]; b.saut = Some(Saut { x: b.x, z: b.z, y: q.y, to: Vec3::new(q.tx, sol.ground_at(q.tx, q.tz, f32::INFINITY), q.tz), t: 0.0 }); }
            b.on_pad = p;
        }
        if let Some(s) = &mut b.saut {
            s.t = (s.t + dt / 1.1).min(1.0);
            let (t, x, z, y, to) = (s.t, s.x, s.z, s.y, s.to);
            b.x = x + (to.x - x) * t;
            b.z = z + (to.z - z) * t;
            b.y = y + (to.y - y) * t + ((to.y - y).max(0.0) + 3.0) * 4.0 * t * (1.0 - t);
            if t == 1.0 { b.gy = to.y; b.saut = None; b.path = None; }
            continue;
        }
        let d = |x: f32, z: f32| (x - b.x).hypot(z - b.z);
        let foes: Vec<Cible> = moi.filter(|m| moi_home.as_ref() != Some(&b.home) && (!moi_camo || d(m.x, m.z) < CAMO)).into_iter().chain(tous.iter().filter(|(o, home, t, hors, cm)| *o != e && *home != b.home && !hors && (!cm || d(t.x, t.z) < CAMO)).map(|t| t.2))
            .filter(|t| b.duel.is_none_or(|f| t.qui == Some(f)))
            .chain(faux.iter().filter(|l| l.by != e && crate::regles::ZONES[l.sp] != crate::regles::ZONES[b.sp] && b.duel.is_none_or(|f| l.by == f)).map(|l| Cible { x: l.p.x, z: l.p.z, y: l.p.y, height: l.h, qui: None })).collect(); // a teammate never a foe; a foe's fakes fought as it (no spell at one: qui none)
        let ame = ames.iter().filter(|s| s.jeu && s.a.got < 0.0 && crate::regles::ZONES[s.a.sp] != crate::regles::ZONES[b.sp] && d(s.a.p[0], s.a.p[2]) < 25.0).min_by(|p, q| d(p.a.p[0], p.a.p[2]).total_cmp(&d(q.a.p[0], q.a.p[2]))).map(|s| Cible { x: s.a.p[0], z: s.a.p[2], y: s.a.p[1], height: 0.0, qui: None });
        // vignette.js quest: the orb carried to a ring of its own (any if none), a free orb within 100 m, both a must; else the nearest ring not its team's
        let rang = |mien: bool| regles.as_ref().and_then(|r| r.anneaux.iter().filter(|m| m.owner.is_some_and(|o| crate::regles::ZONES[o] == crate::regles::ZONES[b.sp]) == mien).min_by(|p, q| d(p.x, p.z).total_cmp(&d(q.x, q.z))).map(|m| Cible { x: m.x, z: m.z, y: m.y, height: 0.0, qui: None }));
        let orbe = monstres.as_ref().and_then(|mo| match mo.orbe {
            crate::monstres::Orbe::Portee(sp) if sp == b.sp => rang(true).or_else(|| rang(false)).map(|c| (c, 2.5, true)),
            crate::monstres::Orbe::Libre if d(mo.at.x, mo.at.z) < 100.0 => Some((Cible { x: mo.at.x, z: mo.at.z, y: mo.at.y, height: 0.0, qui: None }, 0.3, true)),
            _ => None,
        });
        let but = orbe.or_else(|| rang(false).map(|c| (c, 2.5, false)));
        // vignette.js think: low on life, the nearest heart within 80 m first; no boon, one within 18 m, even in a fight
        let pres = |l: &[Spot], r: f32| l.iter().filter(|s| s.gone <= 0.0 && d(s.p.x, s.p.z) < r).min_by(|p, q| d(p.p.x, p.p.z).total_cmp(&d(q.p.x, q.p.z))).map(|s| Cible { x: s.p.x, z: s.p.z, y: s.p.y, height: 0.0, qui: None });
        let bas = v.zip(armes.as_ref()).is_some_and(|(v, a)| v.life < a.especes[b.sp].build.life * LOW);
        let cure = bonus.as_ref().filter(|_| bas).and_then(|o| pres(&o.coeurs, 80.0));
        let perk = bonus.as_ref().filter(|_| !don.is_some_and(|d| d.sorte.is_some_and(|k| d.a(k)))).and_then(|o| pres(&o.dons, 18.0));
        let danse = b.sp == 0 && po.is_some_and(|p| p.pret()); // the walrus's Danse reaches 6 m, under the 7 m every bot keeps: it steps in to dance (recette 05/12, B-004)
        penser(&mut b, &foes, cure.or(perk).or(ame), but, danse, dt, &sol, &mut ch, &mut rnd, &nv);
        let hop = if v.is_some_and(|v| v.feet() == 1) { 0.15 + 1.35 * crate::heros::pose::bond(b.u, b.gait).0 } else { 1.0 }; // vignette.js hopping: on one leg it only goes forward in the air, by bursts
        b.gait = roam(&mut b, dt * pace * hop, &sol, &mut rnd);
        b.u += dt * pace;
        b.y = b.gy;
    }
}

// vignette.js think, its moves only: an enemy's essence near, run to; the nearest foe in sight closed in on, circled or backed off from;
// none in sight: the ring to take (waiting in it), else the nearest foe wherever it is, walking
#[allow(clippy::too_many_arguments)]
fn penser(b: &mut Bot, foes: &[Cible], ame: Option<Cible>, but: Option<(Cible, f32, bool)>, danse: bool, dt: f32, sol: &Sol, ch: &mut Chemins, rnd: &mut Hasard, nv: &Niveau) {
    b.face = None;
    b.cible = None;
    if let Some(a) = ame { return go(b, &a, Etat::Chase, dt, sol, ch); }
    let dist = |b: &Bot, p: &Cible| (p.x - b.x).hypot(p.z - b.z);
    let t = foes.iter().min_by(|p, q| dist(b, p).total_cmp(&dist(b, q))).copied();
    if t.is_none_or(|t| dist(b, &t) >= nv.sight) {
        return match (but, t) {
            (Some((g, r, _)), _) => reach(b, &g, r, dt, sol, ch),
            (None, Some(t)) => go(b, &t, Etat::Walk, dt, sol, ch),
            (None, None) => {}
        };
    }
    let t = t.unwrap();
    let d = dist(b, &t);
    b.cible = Some(t);
    let to = (t.x - b.x).atan2(t.z - b.z);
    b.flip -= dt;
    if b.flip < 0.0 { b.flip = 1.5 + rnd.f() * 2.0; b.side = -b.side; }
    b.look -= dt;
    if b.look < 0.0 { b.look = 0.25; let s = sees(b, &t, sol); if s && !b.sees { b.reload = b.reload.max(nv.react); } b.sees = s; } // a few looks a second: the line costs; a foe just seen, a beat before the throw
    if let Some((g, r, true)) = but { reach(b, &g, r, dt, sol, ch); } // the orb to take or to bring home: it goes on, throwing at whoever it sees
    else if d > FAR || !b.sees || danse { go(b, &t, Etat::Chase, dt, sol, ch); }
    else if d < NEAR { steer(b, Etat::Flee, to + std::f32::consts::PI); }
    else { steer(b, Etat::Walk, to + b.side * std::f32::consts::FRAC_PI_2); } // round its foe
    b.face = Some(to);
}
fn reach(b: &mut Bot, g: &Cible, r: f32, dt: f32, sol: &Sol, ch: &mut Chemins) { if (g.x - b.x).hypot(g.z - b.z) < r { b.etat = Etat::Pause; b.t = 0.3; } else { go(b, g, Etat::Chase, dt, sol, ch); } } // in the ring it waits for the taking
fn steer(b: &mut Bot, etat: Etat, h: f32) { b.etat = etat; b.t = 0.4; b.h = h; b.turn = 0.0; }

// shortcut: a straight line, a lob over a wall is not seen (as the JS)
fn sees(b: &Bot, t: &Cible, sol: &Sol) -> bool { vue(sol, Vec3::new(b.x, b.y + b.height * 0.7, b.z), Vec3::new(t.x, t.y + t.height * 0.55, t.z)) }
pub fn vue(sol: &Sol, a: Vec3, b: Vec3) -> bool {
    let n = ((b.x - a.x).hypot(b.z - a.z) / 0.5).ceil() as i32;
    (1..n).all(|k| { let p = a + (b - a) * (k as f32 / n as f32); !sol.blocked(p.x, p.y, p.z) })
}

// toward p along its way, found again every 1.5 s (less often far off), or after 2 s without headway; straight at it when there is none
fn go(b: &mut Bot, p: &Cible, etat: Etat, dt: f32, sol: &Sol, ch: &mut Chemins) {
    match &mut b.was {
        Some((x, z, t)) if (b.x - *x).hypot(b.z - *z) <= 1.0 => { *t += dt; if *t > 2.0 { b.was = None; b.path = None; } }
        _ => b.was = Some((b.x, b.z, 0.0)),
    }
    if b.path.is_none() || { b.ret -= dt; b.ret < 0.0 } {
        b.path = Some(ch.route(sol, (b.x, b.z, b.gy, b.height), p.x, p.z).unwrap_or_default());
        b.ret = 1.5 + (p.x - b.x).hypot(p.z - b.z) / 40.0;
    }
    let path = b.path.as_mut().unwrap();
    while path.len() > 1 && !ch.tremplin.contains_key(&ch.n[path[0]].c) && (ch.n[path[0]].x - b.x).hypot(ch.n[path[0]].z - b.z) < 0.5 { path.remove(0); } // centre to centre, the lines the search walked
    let (wx, wz) = match path.first() {
        Some(&n) => ch.tremplin.get(&ch.n[n].c).map_or((ch.n[n].x, ch.n[n].z), |&k| (sol.tremplins[k].x, sol.tremplins[k].z)), // onto the pad itself, it throws
        None => (p.x, p.z),
    };
    steer(b, etat, (wx - b.x).atan2(wz - b.z));
}

// vignette.js roam, for a bot (no threat, no prey of its own): its state's speed, round what is in the way; the gait
fn roam(b: &mut Bot, dt: f32, sol: &Sol, rnd: &mut Hasard) -> f32 {
    b.t -= dt;
    if b.t <= 0.0 {
        if b.etat == Etat::Walk { b.etat = Etat::Pause; b.t = PACE[2] + rnd.f() * (PACE[3] - PACE[2]); }
        else { b.etat = Etat::Walk; b.t = 2.0 + rnd.f() * 4.0; b.turn = (rnd.f() - 0.5) * 1.5; }
    }
    if b.etat == Etat::Walk { b.h += b.turn * dt; }
    let speed = match b.etat { Etat::Walk => PACE[0], Etat::Flee | Etat::Chase => PACE[1], Etat::Pause => 0.0 };
    b.v += (speed - b.v) * (dt * 8.0).min(1.0);
    let ok = |b: &Bot, x: f32, z: f32| !sol.deep(x, z) && sol.can(x, z, b.gy, (b.x, b.z), b.height, false);
    let (x, z) = (b.x + b.h.sin() * b.v * dt, b.z + b.h.cos() * b.v * dt);
    if ok(b, x, z) && ok(b, x + b.h.sin() * 0.4, z + b.h.cos() * 0.4) { b.x = x; b.z = z; }
    else if b.v > 0.05 { // a wall or an edge ahead: the nearest free way round
        let s = if rnd.f() < 0.5 { -1.0 } else { 1.0 };
        if let Some(h) = [0.6, -0.6, 1.2, -1.2, 1.8, -1.8, 2.4, -2.4, std::f32::consts::PI].into_iter().map(|o| b.h + s * o).find(|h| ok(b, b.x + h.sin() * 0.5, b.z + h.cos() * 0.5)) { b.h = h; }
    }
    b.gy = sol.ground_at(b.x, b.z, b.gy);
    b.v.min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn niveaux_comme_le_js() {
        // jeu/niveaux.js's three lines, read back: the same numbers, Normal when the name is unknown
        let js = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/js/niveaux.js")).unwrap();
        let num = |l: &str, k: &str| -> f32 { let a = l.find(&format!(" {k}: ")).unwrap() + k.len() + 3; l[a..].split([',', ' ', '}']).next().unwrap().parse().unwrap() };
        for (n, v) in NIVEAUX {
            let l = js.lines().find(|l| l.trim_start().starts_with(&format!("{n}: {{"))).unwrap_or_else(|| panic!("{n} absent de niveaux.js"));
            assert_eq!(v, Niveau { sight: num(l, "sight"), slow: num(l, "slow"), off: num(l, "off"), act: num(l, "act"), react: num(l, "react") }, "{n}");
        }
        assert_eq!(Niveau::de("?"), NIVEAUX[1].1);
        assert_eq!(Niveau::de("difficile").sight, 35.0);
    }
}
