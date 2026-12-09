// Lot 3f1, the sounds (jeu/sons.js; the music, 3f2: musique.rs): each game event (EV) lays one or more layers, a variant at random, the pitch a little changed each time,
// placed in the world when it has a place (the ear on the eye), on its bus; the regions' ambiences cross-fade, the god snoring in the town is a loop placed at (0, 2, 0).
// The table comes from sons.js (assets/sons.json, outils/exporter-sons.mjs). The domains only queue: sons::joue("tir.Morse", Some(at)); jouer() plays them each frame.
// Silent (all played into silence) under TOHU_CAPTURE or TOHU_MUET=1 (TOHU_MUET=0: heard even then); TOHU_SON=0: no engine; TOHU_SONS=1 logs what played every 10 s.
pub mod charabia;
pub mod moteur;
pub mod musique;
pub mod volumes;
mod pas;

use crate::{camera::Oeil, marche::sol::Sol, ASSETS};
use bevy::prelude::*;
use moteur::Moteur;
use serde::Deserialize;
use std::{collections::{HashMap, HashSet}, f32::consts::FRAC_1_SQRT_2};

#[derive(Deserialize)]
pub struct Ronfle { x: f32, y: f32, z: f32, vol: f32, #[serde(rename = "ref")] r: f32, pente: f32, loin: f32 }
#[derive(Resource, Deserialize)]
pub struct Table {
    pub bruits: HashMap<String, usize>,
    niv: HashMap<String, f32>,
    ev: HashMap<String, Vec<(String, f32, f32, f32)>>, // [file key, volume, pitch, ± random pitch]
    bus: HashMap<String, String>,
    amb: HashMap<String, Vec<(String, f32)>>,
    dieu: Ronfle,
}

// sons.joue's o: vol, hauteur (pitch), ecart (the same event not again before, 0.04 s), r (full volume within, 4 m), duree (cut after), force (that variant)
#[derive(Clone, Copy)]
pub struct O { pub vol: f32, pub hauteur: f32, pub ecart: Option<f32>, pub r: Option<f32>, pub duree: Option<f32>, pub force: Option<usize> }
impl Default for O { fn default() -> Self { O { vol: 1.0, hauteur: 1.0, ecart: None, r: None, duree: None, force: None } } }

// what the domains want heard this frame, from anywhere as sons.js's sons.joue: at None = at the ear (the walker's own, the announces)
static FILE: std::sync::Mutex<Vec<(String, Option<Vec3>, O)>> = std::sync::Mutex::new(Vec::new());
pub fn joue(ev: impl Into<String>, at: Option<Vec3>) { avec(ev, at, O::default()); }
pub fn avec(ev: impl Into<String>, at: Option<Vec3>, o: O) { if let Ok(mut f) = FILE.lock() { if f.len() < 4096 { f.push((ev.into(), at, o)); } } } // bounded: the tests call the domains with nobody playing
// a line of tohubien (charabia.rs): species sp speaks d seconds, fort: swearing
static PAROLES: std::sync::Mutex<Vec<(usize, f32, bool)>> = std::sync::Mutex::new(Vec::new());
pub fn parler(sp: usize, d: f32, fort: bool) { if let Ok(mut f) = PAROLES.lock() && f.len() < 64 { f.push((sp, d, fort)); } }
// what played, by event (TOHU_SONS=1 logs it)
#[derive(Resource, Default)]
pub struct Sons { pub joues: HashMap<String, usize> }

pub const LOIN: f32 = 70.0; // beyond, nothing

// Web Audio's PannerNode as sons.js sets it, worked out at the sound's start (shortcut: it stays where it started, the JS's follows nothing either):
// inverse distance (rolloff 1.2, clamped to [r, 70]), equal-power panning by azimuth = kira's panning sin(azimuth); × 1/√2, the panner's centre
pub fn placer(oeil: &GlobalTransform, at: Vec3, r: f32) -> Option<(f32, f32)> {
    let rel = at - oeil.translation();
    let d = rel.length();
    if d > LOIN { return None; }
    Some((r / (r + 1.2 * (d.max(r) - r)) * FRAC_1_SQRT_2, pan(oeil, rel)))
}
fn pan(oeil: &GlobalTransform, rel: Vec3) -> f32 {
    let up = *oeil.up();
    let p = rel - rel.dot(up) * up;
    if p.length_squared() < 1e-8 { 0.0 } else { p.normalize().dot(*oeil.right()) }
}

pub struct SonsPlugin;
impl Plugin for SonsPlugin {
    fn build(&self, app: &mut App) {
        let t: Table = serde_json::from_str(&std::fs::read_to_string(format!("{ASSETS}/sons.json")).unwrap()).unwrap();
        let muet = std::env::var("TOHU_MUET").map_or(std::env::var("TOHU_CAPTURE").is_ok(), |v| v != "0");
        if !crate::reglages::off("TOHU_SON") { match Moteur::new(&t, muet) { Ok(m) => { app.insert_non_send(m); } Err(e) => warn!("pas de son : {e}") } } // =0: no engine at all (to measure it); no output device: the game runs silent
        app.insert_resource(t).insert_resource(musique::Partition::lire()).init_resource::<Sons>().insert_resource(volumes::Volumes::lire()).add_systems(Update, pas::pas.after(crate::bots::avancer)).add_systems(PostUpdate, (volumes::appliquer, jouer, musique::musique));
    }
}

#[derive(Default)]
pub struct Etat { dernier: HashMap<String, f64>, rnd: u32, zone: Option<String>, ronfle: Option<f64>, inconnus: HashSet<String>, log: f64, couches: usize }
impl Etat { fn f(&mut self) -> f32 { if self.rnd == 0 { self.rnd = 0x2545f491; } self.rnd ^= self.rnd << 13; self.rnd ^= self.rnd >> 17; self.rnd ^= self.rnd << 5; self.rnd as f32 / 4294967296.0 } }

pub fn jouer(mut m: Option<NonSendMut<Moteur>>, t: Res<Table>, mut sons: ResMut<Sons>, oeil: Query<&GlobalTransform, With<Oeil>>, sol: Option<Res<Sol>>, time: Res<Time<Real>>, mut e: Local<Etat>) {
    let now = time.elapsed_secs_f64();
    let file = FILE.lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default();
    let paroles = PAROLES.lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default();
    for &(sp, ..) in &paroles { *sons.joues.entry(format!("parler.{}", crate::regles::ESPECES[sp])).or_default() += 1; }
    let Ok(oe) = oeil.single() else { return };
    let Some(m) = m.as_deref_mut() else { for (ev, ..) in file { *sons.joues.entry(ev).or_default() += 1; } return };
    m.tic(now);
    for (sp, d, fort) in paroles { m.parler(sp, d, fort, &mut || e.f()); }
    for (ev, at, o) in file {
        let Some(l) = t.ev.get(&ev) else { if e.inconnus.insert(ev.clone()) { warn!("son inconnu : {ev}"); } continue };
        *sons.joues.entry(ev.clone()).or_default() += 1;
        let (g, p) = match at { Some(a) => match placer(oe, a, o.r.unwrap_or(4.0)) { Some(x) => x, None => continue }, None => (1.0, 0.0) };
        let cle = if at.is_some() { ev.clone() } else { format!("{ev}!") }; // the same, too tight, once (a quill spray, 8 bots)
        if now - e.dernier.get(&cle).copied().unwrap_or(-1.0) < o.ecart.unwrap_or(0.04) as f64 { continue; }
        e.dernier.insert(cle, now);
        let bus = if ev.starts_with("pas.") { "pas" } else { t.bus.get(&ev).map_or("effets", |b| b.as_str()) }; // the steps softened (user 04/12)
        for (k, v, h, a) in l {
            let Some(&n) = t.bruits.get(k) else { continue };
            let i = o.force.unwrap_or(((e.f() * n as f32) as usize).min(n - 1));
            let rate = h * o.hauteur * (1.0 + (e.f() * 2.0 - 1.0) * a);
            let vol = v * o.vol * 10f32.powf(t.niv.get(k).copied().unwrap_or(0.0) / 20.0) * g;
            m.couche(&format!("{k}-{i}"), bus, vol, rate, p, o.duree, now);
            e.couches += 1;
        }
    }
    // the region's ambience, cross-faded in 2.5 s (sons.js update)
    let c = oe.translation();
    let z = sol.as_ref().and_then(|s| s.zone(c.x, c.z)).map(str::to_string);
    if z != e.zone {
        let veut: HashMap<&str, f32> = z.as_ref().and_then(|z| t.amb.get(z)).map(|l| l.iter().map(|(k, v)| (k.as_str(), *v)).collect()).unwrap_or_default();
        for k in veut.keys() { m.boucle(k); }
        let tous: Vec<String> = m.boucles.keys().filter(|k| *k != "ronfle").cloned().collect();
        for k in tous { m.regler(&k, veut.get(k.as_str()).copied().unwrap_or(0.0), 0.0, 2.5); }
        e.zone = z;
    }
    // the god's snore: started within 55 m, faded in 1.5 s, then exponential distance (rolloff 1.5 from 6 m), placed
    let f = &t.dieu;
    let fp = Vec3::new(f.x, f.y, f.z);
    if e.ronfle.is_none() && Vec2::new(c.x - f.x, c.z - f.z).length() < f.loin + 10.0 { m.boucle("ronfle"); e.ronfle = Some(now); }
    if let Some(f0) = e.ronfle {
        let rel = fp - c;
        let g = (rel.length().max(f.r) / f.r).powf(-f.pente) * FRAC_1_SQRT_2;
        m.regler("ronfle", f.vol * g * ((now - f0) / 1.5).min(1.0) as f32, pan(oe, rel), 0.05);
    }
    if std::env::var("TOHU_SONS").is_ok_and(|v| v == "1") && now - e.log > 10.0 {
        e.log = now;
        let mut l: Vec<_> = sons.joues.iter().collect();
        l.sort_by(|a, b| b.1.cmp(a.1));
        info!("sons : {} événements, {} couches, {} voix, {} boucles, {}/{} chargés, zone {:?}, musique {} ; {:?}", sons.joues.values().sum::<usize>(), e.couches, m.voix(), m.boucles.len(), m.bufs.len(), t.bruits.iter().flat_map(|(k, n)| (0..*n).map(move |i| format!("{k}-{i}"))).filter(|f| charabia::utile(f)).count(), e.zone, m.musique.etat(), l);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // the JS's numbers: full at 4 m, inverse 1.2 beyond; right of the eye pans right, behind folds onto the same side
    #[test]
    fn placer_comme_web_audio() {
        let oe = GlobalTransform::from(Transform::IDENTITY); // looks down −z, right is +x
        let (g, p) = placer(&oe, Vec3::new(0.0, 0.0, -2.0), 4.0).unwrap();
        assert!((g - FRAC_1_SQRT_2).abs() < 1e-6 && p.abs() < 1e-6);
        let (g, p) = placer(&oe, Vec3::new(14.0, 0.0, 0.0), 4.0).unwrap();
        assert!((g - 4.0 / 16.0 * FRAC_1_SQRT_2).abs() < 1e-6 && (p - 1.0).abs() < 1e-6, "{g} {p}");
        let (_, p) = placer(&oe, Vec3::new(-3.0, 0.0, 3.0), 4.0).unwrap();
        assert!((p + FRAC_1_SQRT_2).abs() < 1e-5, "{p}");
        assert!(placer(&oe, Vec3::new(0.0, 0.0, 71.0), 4.0).is_none());
        assert!((moteur::doux(0.5) - 0.5).abs() < 1e-6 && moteur::doux(3.0) < 1.0 && moteur::doux(-3.0) > -1.0);
    }

    // every event has a bus and every layer a file (sons.js manque / sansBus), the files are there
    #[test]
    fn table_complete() {
        let t: Table = serde_json::from_str(&std::fs::read_to_string(format!("{ASSETS}/sons.json")).unwrap()).unwrap();
        for (ev, l) in &t.ev {
            assert!(t.bus.contains_key(ev), "{ev} sans bus");
            for (k, ..) in l { assert!(t.bruits.contains_key(k), "{ev}: {k} sans fichier"); }
        }
        for (k, n) in &t.bruits { for i in 0..*n { assert!(std::path::Path::new(&format!("{}/{k}-{i}.mp3", moteur::DOSSIER)).exists(), "{k}-{i}"); } }
    }
}
