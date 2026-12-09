// Lot 3e1, the rules (jeu/vignette.js gain, severed, slain, ramasse, RINGS, take, rebirth, turf): the points, the four monuments' rune rings, where the dead come back.
// Points (PTS0 × BAREME for 8 players = 2): a limb 2 (its last arm or leg 4 more), a kill 6 riding on the victim's essence (no killer: 2, « du pur vol »), each feat 2 paid at once
// (first blood, double, streak, vengeance, dethroned, on one leg); an essence walked on by an enemy pays it, a teammate only denies it. First team to 100 wins (« aux points »,
// within its time limit), or the leading one when the time is up (« au temps »; a tie: sudden death, the next point wins); the room (salle/) starts the next.
// Fewer players, more points a blow (vignette.js BAREME). Each player's kills, deaths, limbs, feats, best run and where its points came from, the teams' curve: the recap's.
// A ring: alone in it (or with teammates) 10 s, a team takes the region (+2, then +2 a minute held), fights there as at home; a foe in it with it holds the taking, left empty it fades.
// The dead come back near their monument while their team holds it, else in exile 45–70 m off (assets/regles.json, outils/exporter-regles.mjs).
// shortcut: no HUD before lot 4, the news goes to the log (`regles:`).
pub mod titres;

use bevy::{light::NotShadowCaster, prelude::*};
use serde::Deserialize;
use std::collections::HashMap;
use crate::hud::{Carte, Rieur, Sorte};
use crate::{bots::Bot, marche::{sol::{Fond, Sol}, Moi}, sons, tirs::coups::{Fait, Mal, Vie, TETE}};

pub const GOAL: i32 = 100;
pub const CAP: f32 = 10.0;
pub const HOLD: f32 = 60.0;
pub(crate) const RING_R: f32 = 4.0;
const RECENT: f32 = 6.0; // a blow counts for 6 s (vignette.js doer)
const NEUTRAL: u32 = 0xe8e0f0;
pub const HUE: [u32; 8] = [0x3E8BFF, 0xB07CFF, 0xFFB13C, 0xFF4A3C, 0xA0703C, 0xFF6FD0, 0x5CE05C, 0xF5F5F5]; // especes.js card.hue, Morse … Lapin
pub const ESPECES: [&str; 8] = ["Morse", "Manchot", "Fennec", "Varan", "Bouquetin", "Chouette", "Grenouille", "Lapin"]; // the species, in the order of everything (heros/jeu.json)
pub const ZONES: [&str; 8] = ["froid", "froid", "desert", "desert", "montagne", "montagne", "campagne", "campagne"]; // each species' home zone (vignette.js HOMES), its team

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pour { Kill, Push, Limb, Total, Take, Hold, Feat, Stray }
impl Pour { pub fn pts(self) -> i32 { match self { Pour::Kill => 6, Pour::Push => 10, Pour::Limb => 2, Pour::Total => 4, _ => 2 } } }

#[derive(Deserialize)]
struct Fichier { rings: Vec<RingF>, nests: HashMap<String, Nids> }
#[derive(Deserialize)]
struct RingF { name: String, zone: String, x: f32, y: f32, z: f32 }
#[derive(Deserialize, Default)]
struct Nids { safe: Vec<[f32; 2]>, exile: Vec<[f32; 2]> }

// a monument's rune ring: its holder and the one taking it (species: their team is their home), the taking 0–1, the minute held
pub struct Anneau { pub name: String, pub zone: String, pub x: f32, pub y: f32, pub z: f32, pub owner: Option<usize>, pub by: Option<usize>, pub prog: f32, pub held: f32, pub contest: bool, u: f32, k: i32 }

#[derive(Default, Clone, Copy)]
struct Serie { last: f32, streak: u32, foe: Option<usize> }
impl Serie { fn new() -> Serie { Serie { last: -99.0, ..default() } } }

// a player's game, for the recap and the titles (vignette.js statOf): heads cut, deaths with no killer (wild), pushes, monuments taken, minutes held, essences picked up;
// fate: its deaths in the lava, the void, the icy water or under an icicle; kind: its kills by melting or lava, freezing or shattering, piercing, blunt blows
#[derive(Default, Clone, Copy, Debug)]
pub struct Stat { pub kills: i32, pub deaths: i32, pub limbs: i32, pub feats: i32, pub best: u32, pub heads: i32, pub wild: i32, pub push: i32, pub take: i32, pub hold: i32, pub essences: i32, pub fate: [i32; 3], pub kind: [i32; 4] }
pub const ORIGINES: [&str; 6] = ["Monuments", "Kills", "Poussées", "Essences", "Membres", "Exploits"]; // where the points came from (accueil.js ORIG)
pub const EQUIPES: [&str; 4] = ["froid", "desert", "montagne", "campagne"];
/// the points at 1 (vignette.js PTS0), before the barème; the game counts them at 2 (8 players) and scales the sum, the rules book tells these
pub const PTS0: Pts0 = Pts0 { kill: 3, push: 5, limb: 1, total: 2, take: 1, hold: 1, feat: 1, stray: 1 };
pub struct Pts0 { pub kill: u8, pub push: u8, pub limb: u8, pub total: u8, pub take: u8, pub hold: u8, pub feat: u8, pub stray: u8 }
/// at home (or in a region its team took), in the opposite region: the blows dealt and taken (vignette.js DEALT, TAKEN), by turf()'s 0 / 1 / 2
pub const DEALT: [f32; 3] = [1.0, 1.25, 0.85];
pub const TAKEN: [f32; 3] = [1.0, 0.8, 1.15];
pub(crate) const BAREME: [f32; 9] = [3.0, 3.0, 3.0, 2.5, 2.0, 2.0, 2.0, 2.0, 2.0]; // players in the game → the points' factor (vignette.js BAREME); the points here are at 2

#[derive(Resource)]
pub struct Regles {
    pub anneaux: Vec<Anneau>, nids: HashMap<String, Nids>,
    pub points: [i32; 8], pub fin: Option<f32>, pub t: f32, blood: bool, runs: [Serie; 8], head_off: [bool; 8],
    pub valeur: [i32; 8], // what the next essence of each species is worth
    pub double: [bool; 8], // carrying the Points ×2 boon (bonus/)
    pub titres: [&'static str; 8], // each one's live title (titres.rs), redone every 10 s
    pub joue: [bool; 8], pub stats: [Stat; 8], pub par: [[i32; 6]; 8], pub courbe: Vec<(f32, [i32; 4])>, // who plays; the recap's (par: ORIGINES; courbe: minute, EQUIPES' points)
    bareme: f32, pub duree: f32, pub temps: bool, pub subite: bool, pub gagne: Option<&'static str>, pub final_: Option<usize>, // duree: s; temps: « au temps »; the winning team, the last blow's
    pub suit: bool, // a guest online: the end is the host's (suivre)
}

impl Regles {
    fn new(f: Fichier) -> Regles {
        Regles {
            anneaux: f.rings.into_iter().map(|r| Anneau { name: r.name, zone: r.zone, x: r.x, y: r.y, z: r.z, owner: None, by: None, prog: 0.0, held: 0.0, contest: false, u: 0.0, k: -1 }).collect(),
            nids: f.nests, points: [0; 8], fin: None, t: 0.0, blood: false, runs: [Serie::new(); 8], head_off: [false; 8], valeur: [Pour::Stray.pts(); 8], double: [false; 8],
            titres: [""; 8], joue: [true; 8], stats: [Stat::default(); 8], par: [[0; 6]; 8], courbe: vec![], bareme: 2.0, duree: 20.0 * 60.0, temps: false, subite: false, gagne: None, final_: None, suit: false,
        }
    }
    // a new game (vignette.js lancer): who plays, how long (s), « au temps » or « aux points »; the monuments free again
    pub fn nouvelle(&mut self, joue: [bool; 8], duree: f32, temps: bool) {
        let n = joue.iter().filter(|&&j| j).count();
        (self.points, self.fin, self.t, self.blood, self.runs, self.head_off, self.valeur) = ([0; 8], None, 0.0, false, [Serie::new(); 8], [false; 8], [Pour::Stray.pts(); 8]);
        self.titres = titres::titrer(&[Stat::default(); 8], joue, &[""; 8]);
        (self.joue, self.stats, self.par, self.courbe, self.bareme, self.duree, self.temps, self.subite, self.gagne, self.final_) = (joue, [Stat::default(); 8], [[0; 6]; 8], vec![(0.0, [0; 4])], BAREME[n.min(8)], duree, temps, false, None, None); // the curve from 0
        for m in &mut self.anneaux { (m.owner, m.by, m.prog, m.held, m.contest) = (None, None, 0.0, 0.0, false); }
        info!("regles: nouvelle partie, {n} joueurs, {} {} min", if temps { "au temps" } else { "aux points" }, duree / 60.0);
    }
    fn finir(&mut self, zone: &'static str, par: usize) {
        if self.suit { return; }
        (self.fin, self.gagne, self.final_) = (Some(self.t), Some(zone), Some(par));
        self.sonde();
        info!("regles: l'équipe {zone} gagne la partie ({} points)", self.team(zone));
    }
    // online, a guest's rules follow the host's (reseau/): its score, clock, monuments (owner, taker, taking, minute held) and its end (team, last blow's)
    pub fn suivre(&mut self, points: [i32; 8], t: f32, subite: bool, anneaux: &[(Option<usize>, Option<usize>, f32, f32)], fin: Option<(usize, usize)>) {
        (self.points, self.t, self.subite) = (points, t, subite);
        for (m, &(owner, by, prog, held)) in self.anneaux.iter_mut().zip(anneaux) { (m.owner, m.by, m.prog, m.held) = (owner, by, prog, held); }
        if let Some((z, par)) = fin.filter(|_| self.fin.is_none()) { self.suit = false; self.finir(EQUIPES[z.min(3)], par.min(7)); self.suit = true; }
    }
    // the teams' points now, on the curve (vignette.js courbe: every 10 s, and the end)
    fn sonde(&mut self) { let p = EQUIPES.map(|z| self.team(z)); self.courbe.push((self.t / 60.0, p)); }
    pub fn lire() -> Regles {
        let path = format!("{}/regles.json", crate::ASSETS);
        Regles::new(serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e} (outils/exporter-regles.mjs l'écrit)"))).unwrap())
    }
    pub fn team(&self, zone: &str) -> i32 { (0..8).filter(|&k| ZONES[k] == zone).map(|k| self.points[k]).sum() }
    // vignette.js gain: points to a species; its team at GOAL wins
    pub fn gain(&mut self, sp: usize, n: i32, why: &str) {
        if self.fin.is_some() || n == 0 { return; }
        let n = ((n as f32 * self.bareme / 2.0).round() as i32).max(1); // shortcut: scaled on the sum (feats ×2 at 2.5 make 5, the JS 6), the cards still say the points at 2
        let n = if self.double[sp] { 2 * n } else { n };
        self.points[sp] += n;
        let o = match why { "monument" | "monument tenu" => 0, "essence" => 3, "membre" | "démembrement total" => 4, "exploits" => 5, _ => 2 };
        let st = &mut self.stats[sp]; // counted for the titles
        match why { "monument" => st.take += 1, "monument tenu" => st.hold += 1, "essence" => st.essences += 1, _ if o == 2 => st.push += 1, _ => {} }
        self.par[sp][o] += n;
        let t = self.team(ZONES[sp]);
        info!("regles: +{n} {why} → espèce {sp}, équipe {} {t}", ZONES[sp]);
        if self.subite || (!self.temps && t >= GOAL) { self.finir(ZONES[sp], sp); }
    }
    // vignette.js holds: its region's monument free or held by its own
    pub fn holds(&self, sp: usize) -> bool { self.anneaux.iter().find(|m| m.zone == ZONES[sp]).is_none_or(|m| m.owner.is_none_or(|o| ZONES[o] == ZONES[sp])) }
    // vignette.js rebirth: a bed near its monument, or in exile; r in [0, 1)
    pub fn lit(&self, sp: usize, r: f32) -> Option<(f32, f32, bool)> {
        let exile = !self.holds(sp);
        let n = self.nids.get(ZONES[sp])?;
        let l = if exile { &n.exile } else { &n.safe };
        l.get((r * l.len() as f32) as usize).map(|p| (p[0], p[1], exile))
    }
    // vignette.js turf: 1 at home (or in a region its team took), 2 in the opposite region, else 0
    pub fn turf(&self, sol: &Sol, sp: usize, p: Vec2) -> u8 {
        const AWAY: [(&str, &str); 4] = [("froid", "desert"), ("desert", "froid"), ("montagne", "campagne"), ("campagne", "montagne")];
        let Some(zone) = sol.zone(p.x, p.y) else { return 0 };
        if zone == ZONES[sp] || self.anneaux.iter().any(|m| m.zone == zone && m.owner.is_some_and(|o| ZONES[o] == ZONES[sp])) { 1 } else if AWAY.contains(&(ZONES[sp], zone)) { 2 } else { 0 }
    }
    // vignette.js turf, DEALT × TAKEN: at home (or in a region its team took) one hits ×1.25 and takes ×0.8, in the opposite region ×0.85 and ×1.15
    pub fn degats(&self, sol: &Sol, by: Option<(usize, Vec2)>, to: (usize, Vec2)) -> f32 {
        let turf = |sp, p| self.turf(sol, sp, p);
        let dealt = by.map_or(1.0, |(sp, p)| DEALT[turf(sp, p) as usize]);
        dealt * TAKEN[turf(to.0, to.1) as usize]
    }
    // what befell species sp, struck last by `by` (within 6 s, not itself); feet: each species' feet now (« À cloche-pied ! »)
    pub fn fait(&mut self, sp: usize, f: Fait, by: Option<usize>, feet: [usize; 8]) -> Vec<&'static str> { // its feats
        let k = by.filter(|&k| k != sp);
        match f {
            Fait::Membre { k: what, all, .. } => { // vignette.js severed
                let Some(k) = k else { return vec![] };
                if self.fin.is_some() { return vec![]; }
                self.stats[k].limbs += 1;
                self.gain(k, Pour::Limb.pts(), "membre");
                if all { self.gain(k, Pour::Total.pts(), "démembrement total"); }
                if what == TETE { self.head_off[sp] = true; }
            }
            Fait::Mort(_) | Fait::Plonge(_) => { // vignette.js slain; thrown into the lava, the icy water or the void: worth more, paid at once, no essence
                let pousse = if let Fait::Plonge(f) = f { Some(f) } else { None };
                let scored = k.is_some() && self.fin.is_none();
                let mut feats = vec![];
                if let Some(k) = k.filter(|_| scored) {
                    let lead = { let mut p: Vec<(usize, i32)> = self.points.iter().copied().enumerate().collect(); p.sort_by_key(|x| -x.1); p[0].0 == sp && p[0].1 > p[1].1 };
                    let r = &mut self.runs[k];
                    if !self.blood { self.blood = true; feats.push("Premier sang !"); }
                    if self.t - r.last < 5.0 { feats.push("Doublé !"); }
                    r.last = self.t;
                    r.streak += 1;
                    if r.streak >= 3 && r.streak % 2 == 1 { feats.push("En série !"); }
                    if r.foe == Some(sp) { r.foe = None; feats.push("Vengeance !"); }
                    if lead { feats.push("Détrôné !"); }
                    if feet[k] < 2 { feats.push("À cloche-pied !"); }
                    let st = &mut self.stats[k];
                    (st.kills, st.feats, st.best) = (st.kills + 1, st.feats + feats.len() as i32, st.best.max(r.streak));
                    if self.head_off[sp] { st.heads += 1; }
                    if let Some(i) = match f { Fait::Mort(Mal::Melt) | Fait::Plonge(Fond::Lave) => Some(0), Fait::Mort(Mal::Freeze | Mal::Shatter) => Some(1), Fait::Mort(Mal::Pierce) => Some(2), Fait::Mort(Mal::Blunt) => Some(3), _ => None } { st.kind[i] += 1; }
                    self.gain(k, Pour::Feat.pts() * feats.len() as i32, "exploits");
                    if let Some(f) = pousse { self.gain(k, Pour::Push.pts(), f.nom()); }
                }
                self.valeur[sp] = if pousse.is_some() { 0 } else if scored { Pour::Kill.pts() } else { Pour::Stray.pts() }; // its points ride on its essence
                if self.fin.is_none() {
                    let st = &mut self.stats[sp];
                    st.deaths += 1;
                    if !scored { st.wild += 1; }
                    if let Some(i) = match f { Fait::Plonge(Fond::Lave) => Some(0), Fait::Plonge(Fond::Vide) => Some(1), Fait::Plonge(Fond::Eau) => Some(2), Fait::Mort(Mal::Pierce) if by.is_none() => Some(2), _ => None } { st.fate[i] += 1; } // the bodiless point: the icicle
                }
                let v = &mut self.runs[sp];
                v.streak = 0;
                if scored { v.foe = k; }
                info!("regles: espèce {sp} tuée par {k:?}{}{feats:?}, {} à ramasser", if self.head_off[sp] { " (décapitée) " } else { " " }, self.valeur[sp]);
                self.head_off[sp] = false;
                return feats;
            }
        }
        vec![]
    }
    // vignette.js ramasse: an essence of `de` walked on by `par`; an enemy scores it
    pub fn ramasse(&mut self, de: usize, par: usize) {
        if ZONES[par] != ZONES[de] { let n = self.valeur[de]; self.gain(par, n, "essence"); } else { info!("regles: essence de {de} sauvée par {par}"); }
    }
    // the rings' tick (vignette.js ticks): ps, the living players (species, where their feet are)
    pub fn anneaux(&mut self, dt: f32, ps: &[(usize, Vec3)]) {
        if self.fin.is_some() { return; }
        let t0 = self.t;
        self.t += dt;
        if (self.t / 10.0).floor() > (t0 / 10.0).floor() { self.sonde(); }
        if !self.subite && self.t >= self.duree { // the time is up: the leading team wins, a tie goes to the next point (vignette.js chrono)
            let mut p: Vec<(&'static str, i32)> = EQUIPES.iter().filter(|&&z| (0..8).any(|k| self.joue[k] && ZONES[k] == z)).map(|&z| (z, self.team(z))).collect();
            p.sort_by_key(|x| -x.1);
            if p.len() > 1 && p[0].1 == p[1].1 { self.subite = true; crate::hud::annonce("Mort subite !", "Égalité à la fin du temps : le prochain point gagne", "#FFD84A"); }
            else if let Some(&(z, _)) = p.first() && let Some(k) = (0..8).filter(|&k| ZONES[k] == z && self.joue[k]).max_by_key(|&k| self.points[k]) { self.finir(z, k); }
        }
        for i in 0..self.anneaux.len() {
            let m = &self.anneaux[i];
            let inside: Vec<usize> = ps.iter().filter(|(_, p)| (p.x - m.x).hypot(p.z - m.z) < RING_R && (p.y - m.y).abs() < 3.0).map(|p| p.0).collect();
            let mut sides: Vec<&str> = inside.iter().map(|&k| ZONES[k]).collect();
            sides.sort();
            sides.dedup();
            let contest = sides.len() > 1;
            let c = (sides.len() == 1 && m.owner.is_none_or(|o| ZONES[o] != sides[0])).then(|| inside[0]);
            let mut took = None;
            let m = &mut self.anneaux[i];
            m.contest = contest;
            if let Some(c) = c && m.by.is_none_or(|b| ZONES[b] == ZONES[c]) {
                m.by.get_or_insert(c);
                m.prog += dt / CAP;
                if m.prog >= 1.0 { took = Some(c); }
            } else if !contest {
                m.prog = (m.prog - (if c.is_some() { 2.0 } else { 0.5 }) * dt / CAP).max(0.0); // another's half-taking undone first, twice as fast; left alone, it fades
                if m.prog == 0.0 { m.by = None; }
            }
            if let Some(c) = took { // vignette.js take
                let was = m.owner;
                (m.owner, m.by, m.prog, m.held) = (Some(c), None, 0.0, 0.0);
                info!("regles: espèce {c} prend {} ({}), repris à {was:?}", m.name, m.zone);
                self.gain(c, Pour::Take.pts(), "monument");
                continue;
            }
            if let Some(o) = m.owner { m.held += dt; if m.held >= HOLD { m.held = 0.0; self.gain(o, Pour::Hold.pts(), "monument tenu"); } }
        }
    }
}

// a ring drawn: the rune octagon, the inner one turning, the taking's arc, the pole and its flag (vignette.js RINGS)
#[derive(Component)]
struct Rune { i: usize, part: u8 } // 0 rune, 1 inner, 2 arc, 3 flag
#[derive(Resource)]
struct Arcs(Vec<Handle<Mesh>>); // the taking, clockwise from the north, by fortieths

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Compte; // the rules' count of what befell the bodies (reseau/ hands them theirs before)
pub struct ReglesPlugin;
impl Plugin for ReglesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Ramassee>();
        if !crate::heros::jeu_actif() { return; }
        app.insert_resource(Regles::lire()).add_systems(Startup, poser.after(crate::marche::partir)).add_systems(Update, compter.in_set(Compte).after(crate::tirs::Tirs).run_if(crate::salle::en_jeu));
    }
}

// an essence walked on (heros/jeu.rs bruler): whose, by whom
#[derive(Message)]
pub struct Ramassee { pub de: usize, pub par: usize }

pub(crate) fn anneau(r0: f32, r1: f32, a0: f32, len: f32, n: usize) -> Mesh { // three's RingGeometry, laid flat: theta from the x axis toward −z
    let mut pos = vec![];
    let mut idx = vec![];
    for k in 0..=n {
        let a = a0 + len * k as f32 / n as f32;
        for r in [r0, r1] { pos.push([r * a.cos(), 0.0, -r * a.sin()]); }
        if k > 0 { let b = (2 * k) as u32; idx.extend([b - 2, b - 1, b, b - 1, b + 1, b]); }
    }
    let nrm = vec![[0.0, 1.0, 0.0]; pos.len()];
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm).with_inserted_indices(bevy::mesh::Indices::U32(idx))
}

fn poser(mut commands: Commands, r: Res<Regles>, sol: Res<Sol>, mut me: ResMut<Moi>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    let glow = |mats: &mut Assets<StandardMaterial>| mats.add(StandardMaterial { base_color: Srgba::hex("e8e0f0cc").unwrap().into(), unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, double_sided: true, ..default() });
    let rune = meshes.add(anneau(RING_R - 0.6, RING_R, PI / 8.0, TAU, 8));
    let inner = meshes.add(anneau(1.9, 2.2, 0.0, TAU, 8));
    let arcs: Vec<Handle<Mesh>> = (0..=40).map(|k| meshes.add(anneau(RING_R - 0.6, RING_R + 0.15, FRAC_PI_2, -(k as f32) / 40.0 * TAU, 32))).collect();
    let pole = meshes.add(Cuboid::new(0.16, 5.0, 0.16));
    let flag = meshes.add(Cuboid::new(1.8, 1.1, 0.08));
    let wood = mats.add(StandardMaterial { base_color: Srgba::hex("5a4a3a").unwrap().into(), unlit: true, ..default() }); // unlit: the world lights itself (GlobalAmbientLight::NONE), a lit one's shaded side is black
    for (i, m) in r.anneaux.iter().enumerate() {
        let at = Vec3::new(m.x, m.y, m.z);
        commands.spawn((Rune { i, part: 0 }, Mesh3d(rune.clone()), MeshMaterial3d(glow(&mut mats)), Transform::from_translation(at + Vec3::Y * 0.05), NotShadowCaster));
        commands.spawn((Rune { i, part: 1 }, Mesh3d(inner.clone()), MeshMaterial3d(glow(&mut mats)), Transform::from_translation(at + Vec3::Y * 0.05), NotShadowCaster));
        commands.spawn((Rune { i, part: 2 }, Mesh3d(arcs[0].clone()), MeshMaterial3d(glow(&mut mats)), Transform::from_translation(at + Vec3::Y * 0.07), NotShadowCaster, Visibility::Hidden));
        let fl = mats.add(StandardMaterial { base_color: Srgba::hex("e8e0f0").unwrap().into(), unlit: true, ..default() });
        commands.spawn((Mesh3d(pole.clone()), MeshMaterial3d(wood.clone()), Transform::from_translation(at + Vec3::new(RING_R + 0.4, 2.5, 0.0)))).with_children(|p| {
            p.spawn((Rune { i, part: 3 }, Transform::from_xyz(0.0, 1.9, 0.0), Visibility::default())).with_children(|f| { f.spawn((Mesh3d(flag.clone()), MeshMaterial3d(fl), Transform::from_xyz(0.9, 0.0, 0.0))); });
        });
    }
    commands.insert_resource(Arcs(arcs));
    // TOHU_ANNEAU=i: 11 m from ring i, looking at it (the captures)
    if let Some(m) = crate::reglages::lire::<usize>("TOHU_ANNEAU").and_then(|i| r.anneaux.get(i)) { regarder(&mut me, &sol, Vec3::new(m.x, m.y, m.z), 11.0); }
}

// the walker d m from `at`, the first way round it can stand, looking at it (the captures: TOHU_ANNEAU, TOHU_BONUS)
pub(crate) fn regarder(me: &mut Moi, sol: &Sol, at: Vec3, d: f32) {
    use std::f32::consts::TAU;
    let Some((x, z)) = (0..16).map(|a| a as f32 * TAU / 16.0).map(|a| (at.x + d * a.sin(), at.z + d * a.cos())).find(|&(x, z)| sol.can(x, z, at.y, (at.x, at.z), 1.8, false)) else { return };
    me.vue(sol, x, z, (-(at.x - x)).atan2(-(at.z - z)), 0.0, None);
    let (yaw, eye) = (me.yaw, me.eye);
    me.vue(sol, x, z, yaw, (at.y - eye).atan2(d), None);
}

// the feats' cards' words (vignette.js TORN, CUT, LIMB, KILLED)
fn torn(m: Mal) -> &'static str { match m { Mal::Cut => "Démembré !", Mal::Pierce => "Criblé !", Mal::Blunt => "Broyé !", Mal::Melt => "Fondu !", Mal::Shatter | Mal::Freeze => "Brisé !" } }
fn coupe(m: Mal) -> &'static str { match m { Mal::Cut => "tranché", Mal::Pierce => "criblé", Mal::Blunt => "broyé", Mal::Melt => "fait fondre", Mal::Shatter | Mal::Freeze => "brisé" } }
fn membre(k: usize) -> &'static str { match k { 1 => "la tête", 2 | 3 => "le bras", 4 | 5 => "la jambe", _ => "la queue" } }
fn tue(how: &str) -> &'static str {
    match how { "cut" => "tranché %", "pierce" => "transpercé %", "melt" => "fait fondre %", "freeze" => "gelé %", "shatter" => "brisé %", "blunt" => "assommé %",
        "lava" => "poussé % dans la lave", "water" => "poussé % dans l'eau glacée", "fall" => "poussé % dans le vide", _ => "eu %" }
}
fn teinte(c: u32, a: f32) -> Color { Srgba::rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8).with_alpha(a).into() }

// the rules' tick: what befell the bodies, the essences walked on, the rings taken and held, and how they show
fn compter(time: Res<Time>, me: Res<Moi>, arcs: Option<Res<Arcs>>, mut r: ResMut<Regles>, mut prises: MessageReader<Ramassee>, mut visee: Option<ResMut<crate::hud::Visee>>, mut bots: Query<(&Bot, &mut Vie, Option<&crate::bonus::Don>)>,
    mut runes: Query<(&Rune, &mut Transform, &mut Visibility, Option<&mut Mesh3d>, Option<&MeshMaterial3d<StandardMaterial>>, Option<&Children>)>, flags: Query<&MeshMaterial3d<StandardMaterial>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let dt = time.delta_secs().min(0.1);
    let mut feet = [2; 8];
    for (b, v, d) in &bots { feet[b.sp] = v.feet(); r.double[b.sp] = d.is_some_and(|d| d.a(crate::bonus::Sorte::Double)); }
    let fin0 = r.fin.is_some();
    for (b, mut v, _) in &mut bots {
        let by = v.by.filter(|_| v.by_t < RECENT);
        let (moi, at) = (me.corps.map(|c| c.sp), Vec3::new(b.x, b.y, b.z));
        let oreille = (moi != Some(b.sp)).then_some(at); // the walker's own at the ear (vignette.js oreille)
        for f in std::mem::take(&mut v.faits) {
            let head = r.head_off[b.sp];
            let feats = r.fait(b.sp, f, by, feet);
            let n = feats.len();
            if n > 0 && by.is_some() && by == moi { sons::joue("exploit", None); }
            match f { // vignette.js die / lose
                Fait::Membre { k: what, how, all } => {
                    sons::joue("membre", Some(at));
                    // vignette.js severed's card: the head's goes on the kill's
                    if let Some(k) = by.filter(|&k| k != b.sp && !fin0 && what != crate::tirs::coups::TETE) {
                        let titre = if all { "Démembrement total !" } else { torn(how) };
                        crate::hud::carte(Carte { sorte: Sorte::Exploit, rieur: Rieur::Rire(k), hue: None, titre: titre.into(), plus: if all { vec![torn(how).into()] } else { vec![] },
                            dit: crate::hud::said3(k, b.sp, moi, &format!("{} {} de %", coupe(how), membre(what))), em: format!("+{}", Pour::Limb.pts() + if all { Pour::Total.pts() } else { 0 }), victime: Some(b.sp), pres: moi == Some(k) || moi == Some(b.sp) });
                    }
                }
                _ => {
                    let d = v.dead.as_ref();
                    let mort = match (f, d.map(|d| d.mort)) {
                        (Fait::Plonge(Fond::Lave), _) => "lava".into(), (Fait::Plonge(Fond::Eau), _) => "water".into(), (Fait::Plonge(Fond::Vide), _) => "fall".into(),
                        (_, Some(m @ (11 | 12))) => m.to_string(),
                        (Fait::Mort(Mal::Pierce), _) if v.by.is_none() => "icicle".into(), // only the icicle kills bodiless with a point (dangers/)
                        (Fait::Mort(m), _) => format!("{m:?}").to_lowercase().replace("pierce", "shot"), // pierce is the « criblé » sound
                        (Fait::Membre { .. }, _) => unreachable!(),
                    };
                    sons::avec(format!("cri.{}", ESPECES[b.sp]), oreille, sons::O { ecart: Some(0.0), ..default() });
                    sons::avec(format!("mort.{mort}"), oreille, sons::O { ecart: Some(0.0), ..default() });
                    if by.is_some() && by == moi && moi != Some(b.sp) { sons::joue("tue", None); if let Some(h) = visee.as_mut() { (h.touche, h.tue) = (0.6, true); } }
                    // vignette.js slain's line: what the killer won at once, what rides on the essence
                    let (k, pousse) = (by.filter(|&k| k != b.sp), matches!(f, Fait::Plonge(_)));
                    let scored = k.is_some() && !fin0;
                    let now = n as i32 * Pour::Feat.pts() + if head { Pour::Limb.pts() } else { 0 };
                    let em = match (pousse, scored) { (true, true) => format!("+{}", now + Pour::Push.pts()), (true, false) => String::new(), (false, _) => format!("{}{} à ramasser", if scored && now > 0 { format!("+{now} · ") } else { String::new() }, r.valeur[b.sp]) };
                    let how = match f { Fait::Mort(Mal::Pierce) if v.by.is_none() => "icicle".into(), Fait::Mort(m) => format!("{m:?}").to_lowercase(), _ => mort.clone() };
                    // vignette.js slain's card: the way it was done as its title, each feat a pill
                    let mut t: Vec<String> = feats.iter().map(|s| s.to_string()).collect();
                    if head { t.insert(0, "Décapité !".into()); } // shortcut: always « Décapité » (the JS says « Tête dissoute » and such by the blow): the head's blow is not kept
                    if pousse { t.insert(0, format!("Poussé {} !", match mort.as_str() { "lava" => "dans la lave", "water" => "dans l'eau glacée", _ => "dans le vide" })); }
                    if let Some(k) = k.filter(|_| scored && !t.is_empty()) {
                        crate::hud::carte(Carte { sorte: Sorte::Exploit, rieur: Rieur::Rire(k), hue: None, titre: t.remove(0), plus: t, dit: crate::hud::said3(k, b.sp, moi, tue(&how)), em: em.clone(), victime: Some(b.sp), pres: moi == Some(k) || moi == Some(b.sp) });
                    }
                    crate::hud::ligne(crate::hud::Ligne { qui: k, how, victime: Some(b.sp), mort: d.map_or(0, |d| d.mort), lieu: String::new(), em });
                }
            }
        }
    }
    for p in prises.read() { r.ramasse(p.de, p.par); }
    let ps: Vec<(usize, Vec3)> = bots.iter().filter(|(b, v, _)| v.dead.is_none() && !(b.hors && me.fly)).map(|(b, _, _)| (b.sp, Vec3::new(b.x, b.y, b.z))).collect();
    let avant: Vec<Option<usize>> = r.anneaux.iter().map(|m| m.owner).collect();
    let t0 = r.t;
    r.anneaux(dt, &ps);
    if r.fin.is_none() && (r.t / 10.0).floor() > (t0 / 10.0).floor() { // vignette.js retitrer: every 10 s; a new one of the walker's goes by in the kills' list
        let t = titres::titrer(&r.stats, r.joue, &r.titres);
        if let Some(sp) = me.corps.map(|c| c.sp) && !r.titres[sp].is_empty() && t[sp] != r.titres[sp] {
            crate::hud::ligne(crate::hud::Ligne { qui: Some(sp), how: "titre".into(), victime: None, mort: 0, lieu: format!("Te voilà {}", t[sp]), em: titres::sens(t[sp]).into() });
        }
        r.titres = t;
    }
    if !fin0 && r.fin.is_some() { let moi = me.corps.map(|c| ZONES[c.sp]); sons::joue(if moi.is_some() && moi == r.gagne { "victoire" } else { "defaite" }, None); } // vignette.js the end
    for (m, a) in r.anneaux.iter().zip(avant) { if let Some(o) = m.owner.filter(|&o| Some(o) != a) { sons::joue(if me.corps.is_some_and(|c| ZONES[c.sp] == ZONES[o]) { "capture" } else { "capture.perdue" }, None); } }
    let Some(arcs) = arcs else { return };
    for (rune, mut tr, mut vis, mesh, mat, kids) in &mut runes {
        let Some(m) = r.anneaux.get_mut(rune.i) else { continue };
        if rune.part == 0 { m.u += dt; }
        let hue = m.owner.map_or(NEUTRAL, |o| HUE[o]);
        let taker = m.by.map_or(hue, |b| HUE[b]);
        let (u, busy) = (m.u, m.by.is_some());
        let mut paint = |h: &Handle<StandardMaterial>, c: Color| { if let Some(mut x) = mats.get_mut(h) { x.base_color = c; } };
        match rune.part {
            0 => if let Some(h) = mat { paint(&h.0, teinte(hue, 0.6 + 0.25 * (u * if busy { 8.0 } else { 2.0 }).sin())); },
            1 => { if let Some(h) = mat { paint(&h.0, teinte(taker, 0.8)); } tr.rotation = Quat::from_rotation_y(u * if busy { 1.5 } else { 0.3 }); }
            2 => {
                let k = (m.prog * 40.0).round() as i32;
                if k != m.k { m.k = k; if let Some(mut h) = mesh { h.0 = arcs.0[k as usize].clone(); } *vis = if k > 0 { Visibility::Inherited } else { Visibility::Hidden }; }
                if let Some(h) = mat { paint(&h.0, teinte(taker, 0.8)); }
            }
            _ => {
                tr.rotation = Quat::from_rotation_y((u * 2.3).sin() * 0.25);
                for &c in kids.into_iter().flatten() { if let Ok(h) = flags.get(c) { paint(&h.0, teinte(hue, 1.0)); } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn regles() -> Regles {
        let n = || Nids { safe: vec![[1.0, 2.0]], exile: vec![[50.0, 60.0]] };
        Regles::new(Fichier { rings: vec![RingF { name: "La Tour".into(), zone: "desert".into(), x: 0.0, y: 0.0, z: 0.0 }], nests: [("desert".to_string(), n()), ("froid".to_string(), n())].into() })
    }
    #[test]
    fn invite_suit_l_hote() {
        let mut r = regles();
        r.suit = true;
        r.gain(2, 200, "test");
        assert!(r.fin.is_none()); // a guest never ends on its own count
        r.suivre([0, 0, 120, 0, 0, 0, 0, 0], 42.0, false, &[(Some(2), None, 1.0, 3.0)], Some((1, 2)));
        assert_eq!((r.fin.is_some(), r.gagne, r.final_, r.t, r.anneaux[0].owner, r.suit), (true, Some("desert"), Some(2), 42.0, Some(2), true));
    }
    #[test]
    fn points_et_anneaux() {
        use crate::tirs::coups::Mal;
        let mut r = regles();
        // a limb, then its last one: 2, then 2 + 4
        r.fait(6, Fait::Membre { k: 4, how: Mal::Cut, all: false }, Some(0), [2; 8]);
        r.fait(6, Fait::Membre { k: 5, how: Mal::Cut, all: true }, Some(0), [2; 8]);
        assert_eq!(r.points[0], 8);
        // its own blow, or none: nothing
        r.fait(6, Fait::Membre { k: 2, how: Mal::Cut, all: false }, Some(6), [2; 8]);
        r.fait(6, Fait::Membre { k: 2, how: Mal::Cut, all: false }, None, [2; 8]);
        assert_eq!(r.points[0], 8);
        // the frog killed by the walrus: first blood (+2), the frog led alone (Détrôné +2: it had 0, the walrus 8, no), the kill's 6 on the essence
        r.fait(6, Fait::Mort(Mal::Cut), Some(0), [2; 8]);
        assert_eq!((r.points[0], r.valeur[6]), (10, 6));
        // a teammate (the rabbit) denies it, the fennec takes the next one
        r.ramasse(6, 7);
        assert_eq!(r.points[7], 0);
        r.ramasse(6, 2);
        assert_eq!(r.points[2], 6);
        // the frog takes its revenge on the walrus, the leader, on one leg: vengeance + dethroned + cloche-pied; then the penguin within 5 s: double
        let mut feet = [2; 8];
        feet[6] = 1;
        r.fait(0, Fait::Mort(Mal::Melt), Some(6), feet);
        assert_eq!(r.points[6], 6);
        r.fait(1, Fait::Mort(Mal::Melt), Some(6), [2; 8]);
        assert_eq!(r.points[6], 8);
        // no killer: 2 to pick up
        r.fait(3, Fait::Mort(Mal::Melt), None, [2; 8]);
        assert_eq!(r.valeur[3], 2);
        // the penguin pushes the varan into the lava: 10 at once, nothing on its essence
        let p1 = r.points[1];
        r.fait(3, Fait::Plonge(crate::marche::sol::Fond::Lave), Some(1), [2; 8]);
        assert_eq!((r.points[1] - p1, r.valeur[3]), (10, 0));
        // the ring: the walrus alone 10 s takes La Tour (a fennec with it holds the taking); the desert's dead then come back in exile
        let walrus = [(0, Vec3::new(1.0, 0.5, 0.0))];
        for _ in 0..99 { r.anneaux(0.1, &walrus); }
        assert!(r.anneaux[0].owner.is_none() && r.anneaux[0].prog > 0.98);
        r.anneaux(0.1, &[(0, Vec3::ZERO), (2, Vec3::ZERO)]);
        assert!(r.anneaux[0].contest && r.anneaux[0].owner.is_none());
        r.anneaux(0.2, &walrus);
        assert_eq!(r.anneaux[0].owner, Some(0));
        assert_eq!(r.points[0], 12);
        assert!(!r.holds(2) && r.holds(0) && r.lit(2, 0.0) == Some((50.0, 60.0, true)) && r.lit(0, 0.5) == Some((1.0, 2.0, false)));
        // held a minute: 2 more; the fennec alone undoes nothing it has not begun, takes it back in 10 s
        for _ in 0..601 { r.anneaux(0.1, &[]); } // 600 × 0.1 in f32 falls just short of 60
        assert_eq!(r.points[0], 14);
        for _ in 0..101 { r.anneaux(0.1, &[(3, Vec3::ZERO)]); }
        assert_eq!(r.anneaux[0].owner, Some(3));
    }
}
