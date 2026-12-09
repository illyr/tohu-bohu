// The sound engine (jeu/sons.js start, couche, update): kira, its five buses (voix, effets, monde, ambiance, interface) under the sounds' track,
// which squeezes peaks through a fast compressor then a soft clip, as the JS's out → comp → doux; the steps go through a 2400 Hz low-pass under effets.
// The music (musique.rs) has its own track beside it, as the JS gives it its own context; muted, the main track is silent and all still plays.
// The short sounds are decoded on a thread at start (the JS loads them all at once too); the loops (wind, water, the god's snore) stream from their files.
use super::Table;
use bevy::prelude::*;
use kira::{
    effect::{compressor::CompressorBuilder, filter::FilterBuilder, Effect},
    info::Info,
    sound::{
        static_sound::{StaticSoundData, StaticSoundHandle},
        streaming::{StreamingSoundData, StreamingSoundHandle},
        FromFileError, PlaybackState,
    },
    track::{MainTrackBuilder, TrackBuilder, TrackHandle},
    AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Frame, Tween,
};
use std::{collections::HashMap, sync::mpsc, time::Duration};

// shortcut: the JS game's own files, read where they are (README: shared files stay in jeu/); beside the binary when we ship
pub const DOSSIER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/sons/bruits");
pub const BUS: [(&str, f32); 5] = [("voix", 1.0), ("effets", 0.9), ("monde", 0.8), ("ambiance", 0.6), ("interface", 0.8)]; // sons.js gains
pub const VOLUME: f32 = 0.8;
pub const VOIX: usize = 40;

pub fn db(a: f32) -> Decibels { if a <= 0.001 { Decibels::SILENCE } else { Decibels(20.0 * a.log10()) } }
pub fn tween(s: f32) -> Tween { Tween { duration: Duration::from_secs_f32(s), ..default() } }

// sons.js's WaveShaper curve: straight to 0.7, then bent by tanh up to 1 (kira's SoftClip, x / (1 + |x|), bends it all)
pub fn doux(x: f32) -> f32 { let a = x.abs(); if a < 0.7 { x } else { x.signum() * (0.7 + 0.3 * ((a - 0.7) / 0.3).tanh()) } }
struct Doux;
impl Effect for Doux {
    fn process(&mut self, input: &mut [Frame], _dt: f64, _info: &Info) { for f in input { f.left = doux(f.left); f.right = doux(f.right); } }
}

pub struct Moteur {
    pub am: AudioManager<DefaultBackend>,
    sons: TrackHandle,
    pub musique: super::musique::Musique,
    bus: HashMap<&'static str, TrackHandle>,
    pas: TrackHandle,
    pub bufs: HashMap<String, StaticSoundData>,
    recu: mpsc::Receiver<(String, StaticSoundData)>,
    voix: Vec<(StaticSoundHandle, Option<f64>)>, // what plays, and when to cut it (o.duree)
    pub boucles: HashMap<String, StreamingSoundHandle<FromFileError>>,
}

impl Moteur {
    // muet: everything plays, into silence (captures and tests: never on the Mac's speakers)
    pub fn new(t: &Table, muet: bool) -> Result<Moteur, String> {
        let main = MainTrackBuilder::new().volume(if muet { Decibels::SILENCE } else { Decibels::IDENTITY });
        let mut am = AudioManager::<DefaultBackend>::new(AudioManagerSettings { main_track_builder: main, ..default() }).map_err(|e| e.to_string())?;
        let mut sons = am.add_sub_track(TrackBuilder::new().volume(db(VOLUME))
            // shortcut: kira's compressor has no knee (the JS's is 6 dB), the soft clip catches what passes
            .with_effect(CompressorBuilder::new().threshold(-8.0).ratio(8.0).attack_duration(Duration::from_millis(1)).release_duration(Duration::from_millis(150)))
            .with_built_effect(Box::new(Doux))).map_err(|e| e.to_string())?;
        let mut bus = HashMap::new();
        for (k, g) in BUS { bus.insert(k, sons.add_sub_track(TrackBuilder::new().volume(db(g))).map_err(|e| e.to_string())?); }
        let pas = bus.get_mut("effets").unwrap().add_sub_track(TrackBuilder::new().with_effect(FilterBuilder::new().cutoff(2400.0).resonance(0.0))).map_err(|e| e.to_string())?;
        let (tx, recu) = mpsc::channel();
        let liste: Vec<String> = t.bruits.iter().flat_map(|(k, n)| (0..*n).map(move |i| format!("{k}-{i}"))).filter(|f| super::charabia::utile(f)).collect(); // the cartoon voices the species speak with only
        std::thread::spawn(move || {
            for f in liste {
                match StaticSoundData::from_file(format!("{DOSSIER}/{f}.mp3")) { Ok(d) => { if tx.send((f, d)).is_err() { return; } } Err(e) => warn!("son {f}: {e}") }
            }
        });
        let musique = super::musique::Musique::new(&mut am)?;
        Ok(Moteur { am, sons, musique, bus, pas, bufs: HashMap::new(), recu, voix: Vec::new(), boucles: HashMap::new() })
    }

    // each frame: what the thread decoded, the finished voices dropped, the cut ones cut
    // the player's volumes (volumes.rs): the sounds' track, then voix, effets, monde, ambiance, interface (BUS's order)
    pub fn volumes(&mut self, general: f32, bus: [f32; 5]) {
        self.sons.set_volume(db(general), tween(0.05));
        for ((k, _), g) in BUS.iter().zip(bus) { if let Some(t) = self.bus.get_mut(k) { t.set_volume(db(g), tween(0.05)); } }
    }

    pub fn tic(&mut self, t: f64) {
        while let Ok((k, d)) = self.recu.try_recv() { self.bufs.insert(k, d); }
        self.voix.retain_mut(|(h, fin)| {
            if fin.is_some_and(|f| t >= f) { h.stop(tween(0.05)); *fin = None; }
            h.state() != PlaybackState::Stopped
        });
    }
    pub fn voix(&self) -> usize { self.voix.len() }

    // one layer: the file, its volume (amplitude), pitch and panning (-1…1), on its bus; cut after duree seconds
    pub fn couche(&mut self, f: &str, bus: &str, vol: f32, rate: f32, pan: f32, duree: Option<f32>, t: f64) {
        let Some(d) = self.bufs.get(f) else { return };
        if self.voix.len() >= VOIX { return; }
        let d = d.volume(db(vol)).playback_rate(rate as f64).panning(pan);
        let tr = if bus == "pas" { &mut self.pas } else { self.bus.get_mut(bus).unwrap_or_else(|| unreachable!("bus {bus}")) };
        match tr.play(d) { Ok(h) => self.voix.push((h, duree.map(|s| t + s as f64 - 0.05))), Err(e) => warn!("son {f}: {e}") }
    }

    // a line of tohubien by species sp (ESPECES' index), d seconds, on the voices' bus; nothing while its voice is not loaded
    pub fn parler(&mut self, sp: usize, d: f32, fort: bool, r: &mut dyn FnMut() -> f32) {
        let (v, h) = super::charabia::VOIX[sp];
        let cri = format!("cri_{}", crate::regles::ESPECES[sp].to_lowercase());
        let Some(voix) = self.bufs.get(&format!("charabia-{v}")) else { return };
        let cris: Vec<&StaticSoundData> = (0..2).filter_map(|i| self.bufs.get(&format!("{cri}-{i}"))).collect();
        let b = super::charabia::babil(voix, &cris, h, d, fort, r);
        match self.bus.get_mut("voix").unwrap().play(b) { Ok(h) => self.voix.push((h, None)), Err(e) => warn!("charabia: {e}") }
    }

    // a loop (an ambience, the god's snore): started silent on the ambiance bus, then set by volume()
    pub fn boucle(&mut self, k: &str) {
        if self.boucles.contains_key(k) { return; }
        match StreamingSoundData::from_file(format!("{DOSSIER}/{k}.mp3")) {
            Ok(d) => match self.bus.get_mut("ambiance").unwrap().play(d.loop_region(..).volume(Decibels::SILENCE)) { Ok(h) => { self.boucles.insert(k.into(), h); } Err(e) => warn!("boucle {k}: {e}") },
            Err(e) => warn!("boucle {k}: {e}"),
        }
    }
    pub fn regler(&mut self, k: &str, vol: f32, pan: f32, s: f32) {
        if let Some(h) = self.boucles.get_mut(k) { h.set_volume(db(vol), tween(s)); h.set_panning(pan, tween(s.min(0.05))); }
    }
}
