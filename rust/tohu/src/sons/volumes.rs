// The player's sound volumes (jeu/volumes.js): each slider starts at 100 %, the default mix is already in BASE (the trade's marks, measured 04/12), the player
// only lowers or raises it; squared, so half the slider sounds about half as loud (−12 dB). Kept in ~/.config/tohu-bohu/volumes.json (the JS's localStorage
// « tohu-volumes »), drawn in pages/son.rs (N).
use super::moteur::Moteur;
use bevy::prelude::*;

// [key, name, what it sets, the event played to try it]
pub const SECTIONS: [(&str, &str, &str, Option<&str>); 7] = [
    ("general", "Général", "tout le son du jeu", None),
    ("musique", "Musique", "les thèmes des régions", None),
    ("voix", "Voix", "les cris et les « aïe » des héros", Some("cri.Lapin")),
    ("effets", "Effets", "tirs, impacts, morts, actions E, pas", Some("tir.Morse")),
    ("monde", "Bêtes du monde", "oiseaux, écureuils, chats, abeilles…", Some("pigeon")),
    ("ambiance", "Ambiances", "le vent, l'eau, le dieu qui ronfle", None),
    ("interface", "Interface et annonces", "3 2 1, captures, victoire, boutons", Some("go")),
];
pub const BASE: [f32; 7] = [0.8, 0.28, 1.0, 0.9, 1.0, 0.6, 0.8];

/// each section's slider, 0–100 %
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Volumes(pub [u8; 7]);
impl Default for Volumes { fn default() -> Self { Volumes([100; 7]) } }

// shortcut: $HOME/.config on every system; the platform's own folder (dirs crate) when we ship on Windows
pub fn fichier(nom: &str) -> Option<std::path::PathBuf> { std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config/tohu-bohu").join(nom)) }

impl Volumes {
    pub fn lire() -> Volumes {
        let m: serde_json::Map<String, serde_json::Value> = fichier("volumes.json").and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        Volumes(SECTIONS.map(|(k, ..)| m.get(k).and_then(|v| v.as_f64()).map_or(100, |v| v.clamp(0.0, 100.0) as u8)))
    }
    pub fn ecrire(&self) {
        let Some(f) = fichier("volumes.json") else { return };
        let m: serde_json::Map<String, serde_json::Value> = SECTIONS.iter().zip(self.0).map(|((k, ..), v)| (k.to_string(), v.into())).collect();
        if let Err(e) = f.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&f, serde_json::Value::Object(m).to_string())) { warn!("volumes : {e}"); }
    }
    pub fn gains(&self) -> [f32; 7] { std::array::from_fn(|i| BASE[i] * (self.0[i] as f32 / 100.0).powi(2)) }
}

// at the start and at each change: the sounds' track, its five buses, the music (its own track: the general applied here)
pub(super) fn appliquer(v: Res<Volumes>, m: Option<NonSendMut<Moteur>>) {
    if !v.is_changed() { return; }
    let Some(mut m) = m else { return };
    let g = v.gains();
    m.volumes(g[0], [g[2], g[3], g[4], g[5], g[6]]);
    m.musique.gain = g[1] * g[0];
}

#[test]
fn au_carre() {
    let mut v = Volumes::default();
    assert_eq!(v.gains(), BASE);
    v.0[1] = 50;
    assert!((v.gains()[1] - 0.07).abs() < 1e-6);
}
