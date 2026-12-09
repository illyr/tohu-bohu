// Lot 3f2, the music (jeu/musique.js): one theme per region, recorded instruments (VSCO 2 CE, jeu/sons/musique) played note by note on a clock,
// two layers on the same grid, calm and combat; the combat one rises when a foe comes within 30 m (or the walker is hit) and falls HOLD s after.
// The themes' notes come from the JS's own step() (assets/musique.json, outils/exporter-musique.mjs: 4 rounds of 8 bars, looped);
// a region's instruments load on entering it; a new theme waits for the old one to fade out, then starts from its beginning.
// TOHU_MUSIQUE=froid: that theme everywhere (?musique= of the JS); TOHU_MUSIQUE=0: no music.
use super::moteur::{db, tween};
use crate::{bots::Bot, camera::Oeil, marche::{sol::Sol, Moi}, regles::ZONES, tirs::coups::Vie};
use bevy::prelude::*;
use kira::{
    clock::{ClockHandle, ClockId, ClockSpeed, ClockTime},
    effect::{compressor::CompressorBuilder, reverb::ReverbBuilder},
    sound::static_sound::{StaticSoundData, StaticSoundHandle},
    track::{TrackBuilder, TrackHandle},
    AudioManager, Decibels, DefaultBackend, Mix, Tween,
};
use serde::Deserialize;
use std::{collections::{HashMap, HashSet}, sync::mpsc, time::Duration};

pub const DOSSIER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/sons/musique");
const AVANCE: f64 = 0.3; // s: notes laid that far ahead, at their exact tick (the JS's tick)
const SEC: [f32; 2] = [1.4, 1.22]; // calm, combat: the dry kept whole under kira's reverb mix (1 + the JS's send)

#[derive(Deserialize)]
pub struct Voix { pub inst: Vec<String>, pub combat: bool, gain: f32, att: f32, rel: f32, pan: f32, dur: Option<f64> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme { bpm: f64, pas_total: u64, niveau: f32, pub voix: Vec<Voix>, pub notes: Vec<(u64, f64, usize, f64, f32, Option<f64>, Option<f32>, Option<f64>)> } // [step, offset s, voice, note, velocity, dur, pan, from]
#[derive(Resource, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Partition { hold: f64, fade_in: f32, fade_out: f32, pub manifeste: HashMap<String, Vec<f64>>, pub themes: HashMap<String, Theme> }
impl Partition { pub fn lire() -> Partition { serde_json::from_str(&std::fs::read_to_string(format!("{}/musique.json", crate::ASSETS)).unwrap()).unwrap() } }

// a recording: its note (midi, or the hit's number), its sound, where its wave starts (the mp3's blank cut off)
struct Ech { m: f64, d: StaticSoundData, off: f64 }

pub struct Musique {
    maitre: TrackHandle, calme: TrackHandle, combat: TrackHandle,
    horloges: HashMap<String, ClockHandle>,
    bufs: HashMap<String, Vec<Ech>>, demande: HashSet<String>, tx: mpsc::Sender<(String, Vec<Ech>)>, recu: mpsc::Receiver<(String, Vec<Ech>)>,
    pub gain: f32, // volumes.rs: musique × general
    theme: Option<String>, n: u64, vol: f32, eteint: f64, fight: bool, foe_t: f64, posees: [usize; 2], combats: usize,
    tenues: Vec<(StaticSoundHandle, f64, f64, f32)>, // held notes: their release is set once their attack is over (kira holds one tween per value): [attack's end, release tick, release s]
}

impl Musique {
    // musique.js build: master → compressor; the calm and combat buses into it, each with its room (more on calm)
    pub fn new(am: &mut AudioManager<DefaultBackend>) -> Result<Musique, String> {
        let e = |e: kira::ResourceLimitReached| e.to_string();
        let mut maitre = am.add_sub_track(TrackBuilder::new().volume(Decibels::SILENCE)
            .with_effect(CompressorBuilder::new().threshold(-12.0).ratio(4.0).attack_duration(Duration::from_millis(2)))).map_err(e)?;
        // shortcut: kira's reverb (freeverb) for the JS's 3.5 s noise convolution, wet = the JS's send over dry + send
        let bus = |m: &mut TrackHandle, wet: f32, v: Decibels| m.add_sub_track(TrackBuilder::new().volume(v).sound_capacity(512)
            .with_effect(ReverbBuilder::new().feedback(0.88).damping(0.3).mix(Mix(wet / (1.0 + wet))))).map_err(e);
        let calme = bus(&mut maitre, 0.4, db(SEC[0]))?;
        let combat = bus(&mut maitre, 0.22, Decibels::SILENCE)?;
        let (tx, recu) = mpsc::channel();
        Ok(Musique { maitre, calme, combat, horloges: HashMap::new(), bufs: HashMap::new(), demande: HashSet::new(), tx, recu, gain: 0.28 * 0.8, theme: None, n: 0, vol: 0.0, eteint: 0.0, fight: false, foe_t: -1e9, posees: [0; 2], combats: 0, tenues: vec![] })
    }

    // a theme's instruments, decoded on a thread (once each, the first theme that wants it)
    fn charger(&mut self, p: &Partition, th: &Theme) {
        for i in th.voix.iter().flat_map(|v| &v.inst) {
            if !self.demande.insert(i.clone()) { continue; }
            let (i, ms, tx) = (i.clone(), p.manifeste[i].clone(), self.tx.clone());
            std::thread::spawn(move || {
                let mut l = vec![];
                for m in ms {
                    let f = format!("{DOSSIER}/{i}-{}.mp3", m.to_string().replace('.', "_"));
                    match StaticSoundData::from_file(&f) {
                        Ok(d) => {
                            let max = d.frames.iter().fold(0f32, |a, x| a.max(x.left.abs()));
                            let k = d.frames.iter().position(|x| x.left.abs() > max * 0.02).unwrap_or(0); // the mp3's blank at the head: from the first real wave
                            l.push(Ech { m, off: k as f64 / d.sample_rate as f64, d });
                        }
                        Err(e) => warn!("musique {f}: {e}"),
                    }
                }
                let _ = tx.send((i, l));
            });
        }
    }
    // TOHU_SONS=1: the theme, its layer, the instruments loaded, the held notes waiting for their release
    pub fn etat(&self) -> String { format!("{:?}{} ({} instruments, {} tenues, notes calme/combat {:?}, {} combats)", self.theme, if self.fight { " combat" } else { "" }, self.bufs.len(), self.tenues.len(), self.posees, self.combats) }
    fn pret(&self, th: &Theme) -> bool { th.voix.iter().flat_map(|v| &v.inst).all(|i| self.bufs.contains_key(i)) }

    // musique.js sample: the nearest recording among the voice's instruments, tuned by its rate, under its envelope, at tick tk
    fn note(&mut self, v: &Voix, clock: ClockId, pas_s: f64, tk: f64, m: f64, vel: f32, dur: Option<f64>, pan: f32, from: f64) {
        let Some(b) = v.inst.iter().flat_map(|i| self.bufs.get(i).into_iter().flatten()).min_by(|a, b| (a.m - m).abs().total_cmp(&(b.m - m).abs())) else { return };
        let rate = 2f64.powf((m - b.m) / 12.0);
        let at = b.off + from;
        let len = b.d.duration().as_secs_f64();
        if at >= len { return; }
        let att = v.att as f64;
        let fin = dur.map(|d| att.max(d) + v.rel as f64); // held: attack, hold, release, then cut (the JS's stop)
        let end = fin.map_or(len, |f| (at + (f + 0.05) * rate).min(len));
        let quand = ClockTime::from_ticks_f64(clock, tk);
        let d = b.d.slice(at..end).start_time(quand).playback_rate(rate).panning(pan.clamp(-1.0, 1.0)).volume(Decibels::SILENCE);
        let tr = if v.combat { &mut self.combat } else { &mut self.calme };
        let Ok(mut h) = tr.play(d) else { return };
        self.posees[v.combat as usize] += 1;
        h.set_volume(db(vel), Tween { start_time: quand.into(), duration: Duration::from_secs_f64(att), ..default() });
        if let Some(d) = dur { self.tenues.push((h, tk + att / pas_s, tk + att.max(d) / pas_s, v.rel)); }
    }
}

// each frame: the region's theme (where the eye is), the combat layer, the notes of the next 0.3 s
pub fn musique(mut m: Option<NonSendMut<super::moteur::Moteur>>, p: Res<Partition>, sol: Option<Res<Sol>>, oeil: Query<&GlobalTransform, With<Oeil>>, me: Option<Res<Moi>>, bots: Query<(&Bot, Option<&Vie>)>, time: Res<Time<Real>>) {
    let Some(m) = m.as_deref_mut() else { return };
    let super::moteur::Moteur { am, musique: mu, .. } = m;
    let now = time.elapsed_secs_f64();
    while let Ok((i, l)) = mu.recu.try_recv() { mu.bufs.insert(i, l); }
    let force = std::env::var("TOHU_MUSIQUE").ok();
    let zone = match force.as_deref() {
        Some("0") => None,
        Some(z) => Some(z.to_string()),
        None => oeil.single().ok().and_then(|o| sol.as_ref()?.zone(o.translation().x, o.translation().z).map(str::to_string)),
    };
    // a foe: a live one of another team within 30 m (the bodiless walker has no team), or the walker just hit (vignette.js red, 0.67 s)
    if let Some(me) = &me {
        let team = me.corps.map(|c| ZONES[c.sp]);
        let foe = bots.iter().any(|(b, v)| {
            let vif = v.is_none_or(|v| v.dead.is_none());
            if b.hors { return me.corps.is_some() && v.is_some_and(|v| v.by_t < 0.67) && vif; }
            vif && team != Some(ZONES[b.sp]) && (b.x - me.x).hypot(b.z - me.z) < 30.0
        });
        if foe { mu.foe_t = now; }
    }
    let want = zone.filter(|z| p.themes.contains_key(z));
    if let Some(w) = &want { mu.charger(&p, &p.themes[w]); }
    if want != mu.theme && (mu.theme.is_none() || now >= mu.eteint) && want.as_ref().is_none_or(|w| mu.pret(&p.themes[w])) { // the old one fades first, then the new one starts from its beginning
        if let Some(h) = mu.theme.as_ref().and_then(|t| mu.horloges.get_mut(t)) { h.stop(); }
        mu.theme = want.clone();
        mu.tenues.clear();
        if let Some(w) = &want {
            let h = match mu.horloges.entry(w.clone()) {
                std::collections::hash_map::Entry::Occupied(o) => o.into_mut(),
                std::collections::hash_map::Entry::Vacant(v) => match am.add_clock(ClockSpeed::TicksPerMinute(p.themes[w].bpm * 4.0)) { Ok(h) => v.insert(h), Err(e) => { warn!("musique : {e}"); return; } },
            };
            h.start();
            mu.n = 0;
        }
    }
    let vol = match &mu.theme { Some(t) if Some(t) == want.as_ref() => mu.gain * p.themes[t].niveau, _ => 0.0 };
    if vol != mu.vol {
        mu.vol = vol;
        mu.maitre.set_volume(db(vol), tween(3.0)); // the JS's time constant 1 s, ≈ there in 3
        if vol == 0.0 { mu.eteint = now + 3.0; }
    }
    let fight = now - mu.foe_t < p.hold;
    if fight != mu.fight {
        mu.fight = fight;
        mu.combats += fight as usize;
        mu.combat.set_volume(db(if fight { SEC[1] } else { 0.0 }), tween(if fight { p.fade_in } else { p.fade_out }));
        mu.calme.set_volume(db(if fight { 0.55 } else { 1.0 } * SEC[0]), tween(3.0));
    }
    let Some(t) = mu.theme.clone() else { return };
    let th = &p.themes[&t];
    let (id, c) = { let h = &mu.horloges[&t]; (h.id(), h.time()) };
    let cur = c.ticks as f64 + c.fraction;
    let pas_s = 60.0 / th.bpm / 4.0;
    // the held notes whose attack is over: their release now, at its exact tick
    mu.tenues.retain_mut(|(hd, a, r, rel)| {
        if cur < *a { return true; }
        hd.set_volume(Decibels::SILENCE, Tween { start_time: ClockTime::from_ticks_f64(id, *r).into(), duration: Duration::from_secs_f32(*rel), ..default() });
        false
    });
    if (mu.n as f64) < cur { mu.n = cur.ceil() as u64; } // back from a pause: on, without catching up
    while (mu.n as f64) < cur + AVANCE / pas_s {
        let k = mu.n % th.pas_total;
        let i0 = th.notes.partition_point(|x| x.0 < k);
        for &(_, dt, vi, note, vel, dur, pan, from) in th.notes[i0..].iter().take_while(|x| x.0 == k) {
            let v = &th.voix[vi];
            mu.note(v, id, pas_s, mu.n as f64 + dt / pas_s, note, vel * v.gain, dur.or(v.dur), pan.unwrap_or(v.pan), from.unwrap_or(0.0));
        }
        mu.n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // every voice's instrument has its recordings, every note a voice, the steps in order (the lookup's binary search)
    #[test]
    fn partition_complete() {
        let p = Partition::lire();
        assert_eq!(p.themes.len(), 5);
        for (z, th) in &p.themes {
            assert!(th.notes.windows(2).all(|w| w[0].0 <= w[1].0) && th.notes.iter().all(|n| n.0 < th.pas_total && n.2 < th.voix.len()), "{z}");
            for i in th.voix.iter().flat_map(|v| &v.inst) {
                for m in &p.manifeste[i] { assert!(std::path::Path::new(&format!("{DOSSIER}/{i}-{}.mp3", m.to_string().replace('.', "_"))).exists(), "{i} {m}"); }
            }
        }
    }
}
