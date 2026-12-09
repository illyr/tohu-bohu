// The game's music (jeu/musique.js: MANIFESTE, the 5 themes, HOLD, FADE_IN, FADE_OUT) in Rust, recorded as assets/musique.json, which sons/musique.rs plays on kira's
// clock (outils/exporter-musique.mjs recorded it from the JS before). Each theme's step() is run as the JS ran it: seed 1 at the theme's start, the same rnd, called in
// the same order, f64 as JS numbers; TOURS rounds of 8 bars recorded note by note, [step, offset s, voice, note, velocity, dur|null, pan|null, from|null], Rust loops it.
// Un thème : bpm (à la noire), pas (doubles croches par mesure : 16 en 4/4, 12 en 3/4 ou 6/8), 8 mesures (chords, bass, melody en [croche, note, durée en croches]),
// voix { clé, inst (un ou plusieurs instruments du manifeste : la note la plus proche parmi eux), combat (sur la couche combat), gain, att, rel, pan, dur },
// et step(thème, v, mesure, pas, tour, rnd) qui pose les notes : v.n(voix, t, note ou frappe, vélocité) ou v.o(…, dur, pan, from), v.beat = une noire en secondes.
use super::ecrits::{ecrire, js};
use super::kit::round;
use serde_json::{json, Map, Value};

const TOURS: usize = 4; // the JS's rnd never loops; 4 rounds (the flute's and oboe's turns twice each) then the record starts again
pub const HOLD: f64 = 6.0; // le combat reste HOLD s après le dernier ennemi proche, monte en FADE_IN s, retombe en FADE_OUT s
pub const FADE_IN: f64 = 0.8;
pub const FADE_OUT: f64 = 3.0;

pub struct Voix { pub cle: &'static str, pub inst: &'static [&'static str], pub combat: bool, pub gain: f64, pub att: f64, pub rel: f64, pub pan: f64, pub dur: Option<f64> }
const V: Voix = Voix { cle: "", inst: &[], combat: false, gain: 1.0, att: 0.004, rel: 0.3, pan: 0.0, dur: None }; // the JS's defaults (d.gain ?? 1 …)
pub struct Theme {
    pub zone: &'static str, pub bpm: f64, pub pas: usize,
    pub niveau_db: f64, // chaque thème ramené au même niveau (médiane des tranches de 3 s sur 150 s rendues, 04/12 : de −24,3 à −28,1 dB avant), dB pour −26,4 dB
    pub chords: &'static [&'static [f64]], pub bass: &'static [f64], pub melody: &'static [&'static [(usize, f64, f64)]], pub gamme: &'static [f64], pub voix: &'static [Voix],
    pub step: fn(&Theme, &mut Notes, usize, usize, usize, &mut Rnd),
}

/// musique.js's rnd: seed 1 at each theme's start
pub struct Rnd(f64);
impl Rnd { pub fn f(&mut self) -> f64 { self.0 = (self.0 * 16807.0) % 2147483647.0; self.0 / 2147483647.0 } }

fn r4(x: f64) -> f64 { round(x * 1e4) / 1e4 }
fn b(x: bool) -> f64 { if x { 1.0 } else { 0.0 } } // JS's true as a number

/// the record of a theme: its voices called as the JS's v.<voix>(t, m, vel, o); t is 0, so t + … is the offset from the step
pub struct Notes { voix: &'static [Voix], k: usize, pub beat: f64, notes: Vec<Value> }
impl Notes {
    fn n(&mut self, voix: &str, t: f64, m: f64, vel: f64) { self.o(voix, t, m, vel, None, None, None) }
    #[allow(clippy::too_many_arguments)]
    fn o(&mut self, voix: &str, t: f64, m: f64, vel: f64, dur: Option<f64>, pan: Option<f64>, from: Option<f64>) {
        let i = self.voix.iter().position(|v| v.cle == voix).unwrap_or_else(|| panic!("pas de voix {voix}"));
        let o = |x: Option<f64>| x.map(|x| js(r4(x)));
        self.notes.push(json!([self.k, js(r4(t)), i, js(m), js(r4(vel)), o(dur), o(pan), o(from)]));
    }
}

pub const MANIFESTE: &[(&str, &[f64])] = &[ // les notes enregistrées (midi ; les percussions : leurs frappes 0, 1, …) ; une note manquante = la plus proche, accordée
    ("basson", &[34.0, 38.0, 41.0, 45.0, 48.0, 51.0, 55.0, 60.0, 64.0]), ("cbpizz", &[28.0, 31.0, 34.0, 38.0, 42.0, 45.0, 49.0, 52.0]), ("cbspic", &[34.0, 36.0, 38.0, 40.0, 42.0, 44.0, 45.0, 49.0, 52.0]), ("cbsus", &[34.0, 36.0, 38.0, 40.0, 42.0, 44.0, 45.0]), ("cc", &[0.0, 1.0, 2.0, 3.0]),
    ("clar", &[50.0, 53.0, 58.0, 62.0, 65.0, 70.0, 74.0, 77.0, 82.0, 86.0, 90.0]), ("clarstac", &[50.0, 53.0, 58.0, 62.0, 65.0, 70.0, 74.0, 77.0, 82.0, 86.0, 89.0]), ("claves", &[0.0]), ("cloches", &[0.0, 1.0, 2.0, 3.0]), ("cor", &[46.0, 50.0, 53.0, 57.0, 60.0, 74.0, 77.0]),
    ("corstac", &[39.0, 43.0, 46.0, 50.0, 53.0, 57.0, 60.0, 74.0]), ("crotale", &[0.0]), ("cymbale", &[0.0, 1.0]), ("doum", &[0.0, 1.0]), ("enclume", &[0.0, 1.0]),
    ("flute", &[69.0, 72.0, 76.0, 81.0, 84.0]), ("gc", &[0.0, 1.0]), ("glissando", &[43.0, 49.0, 55.0]), ("glock", &[79.0, 84.0, 91.0, 96.0, 103.0, 108.0]), ("gong", &[0.0, 1.0]),
    ("grandtambour", &[0.0, 1.0]), ("grelots", &[0.0, 1.0]), ("guiro", &[0.0, 1.0]), ("harpe", &[62.0, 65.0, 69.0, 72.0, 76.0, 79.0, 83.0, 86.0, 89.0, 93.0, 95.0, 98.0, 101.0]), ("hautbois", &[58.0, 62.0, 65.0, 70.0, 74.0, 77.0, 82.0, 86.0, 89.0]),
    ("hbstac", &[58.0, 62.0, 65.0, 70.0, 74.0, 77.0, 82.0, 86.0, 89.0]), ("logdrum", &[0.0, 1.0]), ("marimba", &[41.0, 48.0, 55.0, 59.0, 65.0, 72.0, 79.0, 83.0, 89.0, 96.0]), ("piano", &[21.0, 25.0, 29.0, 33.0, 37.0, 41.0, 45.0, 49.0, 53.0, 57.0, 61.0, 65.0, 69.0, 73.0, 77.0, 81.0, 85.0, 89.0, 93.0, 97.0, 101.0, 105.0, 109.0]), ("piccolo", &[82.0, 91.0, 94.0, 103.0, 106.0]),
    ("tamb", &[0.0, 1.0, 2.0]), ("tambour", &[0.0, 1.0]), ("tar", &[0.0, 1.0]), ("tek", &[0.0, 1.0, 2.0]), ("tenor", &[0.0, 1.0, 2.0]),
    ("timbale", &[29.84, 37.33]), ("trbstac", &[34.0, 41.0, 46.0, 53.0, 58.0, 62.0, 65.0]), ("trbsus", &[34.0, 37.0, 41.0, 46.0, 50.0, 53.0, 60.0, 63.0]), ("triangle", &[0.0, 1.0]), ("trpsourd", &[58.0, 62.0, 67.0, 70.0, 74.0, 77.0, 81.0]),
    ("trpstac", &[53.0, 57.0, 60.0, 63.0, 67.0, 70.0, 74.0, 77.0, 81.0, 84.0]), ("tuba", &[29.0, 34.0, 39.0, 46.0, 50.0, 53.0]), ("tubastac", &[34.0, 39.0, 46.0, 50.0, 53.0]), ("vcpizz", &[36.0, 40.0, 43.0, 47.0, 50.0, 53.0, 57.0, 60.0, 64.0, 67.0]), ("vcspic", &[53.0, 57.0, 60.0, 64.0, 67.0, 71.0, 74.0, 77.0]),
    ("vcsus", &[36.0, 40.0, 43.0, 47.0, 50.0, 53.0, 57.0, 60.0]), ("vctrem", &[36.0, 40.0, 43.0, 47.0, 50.0, 53.0, 57.0, 60.0, 64.0, 67.0]), ("vla", &[48.0, 50.0, 52.0, 55.0, 59.0, 62.0, 65.0, 69.0, 72.0, 76.0]), ("vlapizz", &[55.0, 59.0, 62.0, 65.0, 69.0, 72.0, 76.0, 79.0]), ("vlaspic", &[69.0, 72.0, 76.0, 79.0, 83.0, 86.0]),
    ("vlnpizz", &[55.0, 59.0, 62.0, 66.0, 69.0, 72.0, 76.0, 79.0, 83.0, 86.0]), ("vlnspic", &[55.0, 59.0, 62.0, 66.0, 69.0, 72.0, 76.0, 79.0, 83.0, 86.0]), ("vlnsus", &[62.0, 66.0, 69.0, 72.0, 76.0, 79.0, 83.0, 86.0]), ("xylo", &[67.0, 72.0, 79.0, 84.0, 91.0, 96.0, 103.0, 108.0]),
];

// ---- la Grelotte (le froid) : ré mineur, 80 ; harpe et glockenspiel, nappe de cordes, flûte au-dessus ; au combat, cordes et contrebasse spiccato en 3+3+2, grosse caisse, timbales et cors
pub const GRELOTTE: Theme = Theme {
    zone: "froid", bpm: 80.0, pas: 16, niveau_db: -0.3,
    chords: &[&[50.0, 57.0, 60.0, 64.0, 65.0], &[46.0, 53.0, 57.0, 62.0, 65.0], &[41.0, 48.0, 57.0, 60.0, 64.0], &[48.0, 55.0, 62.0, 64.0, 67.0], &[50.0, 57.0, 62.0, 65.0, 69.0], &[43.0, 50.0, 58.0, 62.0, 65.0], &[46.0, 53.0, 58.0, 62.0, 69.0], &[45.0, 52.0, 57.0, 61.0, 64.0, 67.0]], // Dm9, Sib7M, Fa7M, Do sus2, Rém, Solm7, Sib7M, La (sa sensible do#, qui relance la boucle)
    bass: &[38.0, 34.0, 41.0, 36.0, 38.0, 43.0, 34.0, 33.0],
    melody: &[&[(0, 69.0, 3.0), (3, 74.0, 1.0), (4, 76.0, 2.0), (6, 77.0, 2.0)], &[(0, 76.0, 3.0), (3, 74.0, 1.0), (4, 69.0, 4.0)], &[(0, 72.0, 2.0), (2, 69.0, 1.0), (3, 72.0, 1.0), (4, 76.0, 4.0)], &[(0, 74.0, 6.0), (6, 72.0, 2.0)], &[(0, 69.0, 2.0), (2, 74.0, 1.0), (3, 77.0, 1.0), (4, 81.0, 4.0)], &[(0, 79.0, 2.0), (2, 77.0, 2.0), (4, 74.0, 2.0), (6, 70.0, 2.0)], &[(0, 69.0, 3.0), (3, 77.0, 1.0), (4, 76.0, 2.0), (6, 74.0, 2.0)], &[(0, 73.0, 6.0)]],
    gamme: &[],
    voix: &[
        Voix { cle: "pad", inst: &["vcsus", "vla", "vlnsus"], gain: 2.0, att: 0.7, rel: 1.6, ..V }, // Nappe de cordes
        Voix { cle: "bass", inst: &["cbsus"], gain: 1.5, att: 0.2, rel: 1.0, ..V }, // Contrebasse tenue
        Voix { cle: "bell", inst: &["harpe"], gain: 4.0, ..V }, // Harpe
        Voix { cle: "glock", inst: &["glock"], gain: 4.0, ..V }, // Glockenspiel
        Voix { cle: "flute", inst: &["flute"], gain: 2.5, att: 0.05, rel: 0.35, pan: 0.1, ..V }, // Flûte
        Voix { cle: "horn", inst: &["cor"], combat: true, gain: 1.5, att: 0.06, rel: 0.4, pan: -0.15, ..V }, // Cor (mélodie)
        Voix { cle: "strings", inst: &["vcspic", "vlaspic"], combat: true, gain: 2.0, pan: 0.25, ..V }, // Cordes spiccato
        Voix { cle: "contrebasse", inst: &["cbspic"], combat: true, gain: 1.6, pan: -0.05, ..V }, // Contrebasse spiccato
        Voix { cle: "taiko", inst: &["gc"], combat: true, ..V }, // Grosse caisse
        Voix { cle: "timpani", inst: &["timbale"], combat: true, pan: -0.2, ..V }, // Timbales
        Voix { cle: "shaker", inst: &["grelots"], combat: true, gain: 3.0, att: 0.002, rel: 0.07, pan: 0.35, dur: Some(0.05), ..V }, // Grelots
        Voix { cle: "brass", inst: &["cor"], combat: true, gain: 1.5, att: 0.35, rel: 0.7, ..V }, // Cors (accords)
    ],
    step: grelotte,
};

// ---- le Sablazar (le désert) : ré hijaz (ré mib fa# sol la sib do), 92 ; la caravane : un luth (cordes pincées) sur un bourdon de violoncelles, le tar en maqsum, un hautbois de charmeur au 2e tour ;
// au combat, la darbouka serrée, tambourin, contrebasse pincée sur la seconde mineure, violons qui courent la gamme, trombones
pub const SABLAZAR: Theme = Theme {
    zone: "desert", bpm: 92.0, pas: 16, niveau_db: 1.7,
    chords: &[&[50.0, 54.0, 57.0], &[51.0, 55.0, 58.0], &[50.0, 54.0, 57.0], &[43.0, 50.0, 55.0, 58.0], &[48.0, 51.0, 55.0], &[51.0, 55.0, 58.0], &[50.0, 54.0, 57.0], &[50.0, 54.0, 57.0, 60.0]], // Ré, Mib, Ré, Solm, Dom, Mib, Ré, Ré7
    bass: &[38.0, 39.0, 38.0, 43.0, 36.0, 39.0, 38.0, 38.0],
    melody: &[&[(0, 69.0, 2.0), (2, 70.0, 1.0), (3, 69.0, 1.0), (4, 66.0, 2.0), (6, 67.0, 1.0), (7, 66.0, 1.0)], &[(0, 63.0, 3.0), (3, 66.0, 1.0), (4, 67.0, 2.0), (6, 70.0, 2.0)], &[(0, 69.0, 4.0), (4, 72.0, 2.0), (6, 70.0, 2.0)], &[(0, 67.0, 3.0), (3, 70.0, 1.0), (4, 74.0, 4.0)], &[(0, 72.0, 2.0), (2, 75.0, 2.0), (4, 74.0, 1.0), (5, 72.0, 1.0), (6, 70.0, 2.0)], &[(0, 70.0, 2.0), (2, 67.0, 2.0), (4, 66.0, 2.0), (6, 63.0, 2.0)], &[(0, 62.0, 1.0), (1, 63.0, 1.0), (2, 66.0, 1.0), (3, 67.0, 1.0), (4, 69.0, 4.0)], &[(0, 70.0, 1.0), (1, 69.0, 1.0), (2, 66.0, 1.0), (3, 63.0, 1.0), (4, 62.0, 4.0)]],
    gamme: &[62.0, 63.0, 66.0, 67.0, 69.0, 70.0, 72.0, 74.0, 75.0, 78.0, 79.0, 81.0, 82.0, 84.0, 86.0, 87.0],
    voix: &[
        Voix { cle: "bourdon", inst: &["vcsus"], gain: 2.0, att: 1.2, rel: 2.0, ..V }, // Bourdon de violoncelles
        Voix { cle: "oud", inst: &["vcpizz", "vlapizz"], gain: 1.0, pan: -0.2, ..V }, // Luth (cordes pincées)
        Voix { cle: "hautbois", inst: &["hautbois"], gain: 1.0, att: 0.05, rel: 0.3, pan: 0.15, ..V }, // Hautbois
        Voix { cle: "tar", inst: &["tar"], gain: 1.0, pan: -0.3, ..V }, // Tar
        Voix { cle: "crotale", inst: &["crotale"], gain: 1.0, pan: 0.4, ..V }, // Crotales
        Voix { cle: "doum", inst: &["doum"], combat: true, gain: 0.45, pan: -0.1, ..V }, // Darbouka (doum)
        Voix { cle: "tek", inst: &["tek"], combat: true, pan: 0.2, ..V }, // Darbouka (tek)
        Voix { cle: "tamb", inst: &["tamb"], combat: true, pan: 0.4, ..V }, // Tambourin
        Voix { cle: "contrebasse", inst: &["cbpizz"], combat: true, gain: 0.45, ..V }, // Contrebasse pincée
        Voix { cle: "violons", inst: &["vlnspic"], combat: true, pan: 0.25, ..V }, // Violons spiccato
        Voix { cle: "trombones", inst: &["trbstac"], combat: true, pan: -0.15, ..V }, // Trombones
        Voix { cle: "hbstac", inst: &["hbstac"], combat: true, pan: 0.15, ..V }, // Hautbois piqué
    ],
    step: sablazar,
};

// ---- le Rocabrupt (la montagne) : mi mineur en 6/8, la noire pointée à 60 ; un appel de cor que la montagne renvoie en écho, un choral de tuba et trombones, des cloches népalaises, un tambour de bois comme un cœur ;
// au combat, le galop des tambours, grand tambour et enclume, tuba et contrebasse qui martèlent, violoncelles en trémolo, cors piqués, gong
pub const ROCABRUPT: Theme = Theme {
    zone: "montagne", bpm: 90.0, pas: 12, niveau_db: -2.1,
    chords: &[&[40.0, 47.0, 52.0, 55.0, 59.0], &[36.0, 43.0, 52.0, 55.0, 60.0], &[38.0, 45.0, 50.0, 54.0, 57.0], &[40.0, 47.0, 52.0, 55.0, 59.0], &[33.0, 45.0, 52.0, 57.0, 60.0], &[36.0, 43.0, 52.0, 55.0, 60.0], &[38.0, 45.0, 50.0, 54.0, 57.0], &[35.0, 47.0, 51.0, 54.0, 59.0]], // Mim, Do, Ré, Mim, Lam, Do, Ré, Si
    bass: &[40.0, 36.0, 38.0, 40.0, 33.0, 36.0, 38.0, 35.0],
    melody: &[&[(0, 59.0, 3.0), (3, 64.0, 2.0), (5, 62.0, 1.0)], &[(0, 60.0, 2.0), (2, 59.0, 1.0), (3, 55.0, 3.0)], &[(0, 57.0, 3.0), (3, 62.0, 3.0)], &[(0, 59.0, 6.0)], &[(0, 64.0, 3.0), (3, 67.0, 2.0), (5, 66.0, 1.0)], &[(0, 64.0, 2.0), (2, 62.0, 1.0), (3, 60.0, 3.0)], &[(0, 62.0, 3.0), (3, 66.0, 2.0), (5, 69.0, 1.0)], &[(0, 66.0, 3.0), (3, 63.0, 3.0)]],
    gamme: &[],
    voix: &[
        Voix { cle: "cor", inst: &["cor"], gain: 1.6, att: 0.08, rel: 0.6, ..V }, // Cor et son écho
        Voix { cle: "choral", inst: &["tuba", "trbsus"], gain: 1.3, att: 0.9, rel: 1.5, ..V }, // Choral (tuba, trombones)
        Voix { cle: "cloches", inst: &["cloches"], gain: 0.9, ..V }, // Cloches népalaises
        Voix { cle: "gong", inst: &["gong"], gain: 0.8, ..V }, // Gong
        Voix { cle: "bois", inst: &["logdrum"], gain: 0.8, pan: -0.2, ..V }, // Tambour de bois
        Voix { cle: "tambours", inst: &["tenor"], combat: true, pan: 0.15, ..V }, // Tambours
        Voix { cle: "grandtambour", inst: &["grandtambour"], combat: true, ..V }, // Grand tambour
        Voix { cle: "enclume", inst: &["enclume"], combat: true, gain: 0.6, pan: 0.35, ..V }, // Enclume
        Voix { cle: "tuba", inst: &["tubastac"], combat: true, gain: 1.3, ..V }, // Tuba piqué
        Voix { cle: "contrebasse", inst: &["cbspic"], combat: true, gain: 1.4, ..V }, // Contrebasse spiccato
        Voix { cle: "trem", inst: &["vctrem"], combat: true, gain: 1.2, att: 0.5, rel: 0.6, pan: -0.25, ..V }, // Violoncelles trémolo
        Voix { cle: "cors", inst: &["corstac"], combat: true, pan: 0.2, ..V }, // Cors piqués
        Voix { cle: "gongc", inst: &["gong"], combat: true, ..V }, // Gong (combat)
    ],
    step: rocabrupt,
};

// ---- la Verdouille (la campagne) : sol majeur, 112 ; la promenade : basson qui fait oum-pa, violons pincés, clarinette et marimba à tour de rôle, un piccolo qui fait l'oiseau ;
// au combat, la course-poursuite : xylophone qui dévale, caisse claire, grosse caisse, basson piqué qui saute d'octave, clarinette piquée sur l'air
pub const VERDOUILLE: Theme = Theme {
    zone: "campagne", bpm: 112.0, pas: 16, niveau_db: 1.2,
    chords: &[&[43.0, 55.0, 59.0, 62.0], &[48.0, 55.0, 60.0, 64.0], &[43.0, 55.0, 59.0, 62.0], &[50.0, 54.0, 57.0, 62.0], &[52.0, 55.0, 59.0, 64.0], &[48.0, 55.0, 60.0, 64.0], &[50.0, 54.0, 57.0, 60.0], &[43.0, 55.0, 59.0, 62.0]], // Sol, Do, Sol, Ré, Mim, Do, Ré7, Sol
    bass: &[43.0, 48.0, 43.0, 50.0, 40.0, 48.0, 50.0, 43.0],
    melody: &[&[(0, 67.0, 2.0), (2, 71.0, 2.0), (4, 74.0, 3.0), (7, 72.0, 1.0)], &[(0, 71.0, 2.0), (2, 72.0, 1.0), (3, 71.0, 1.0), (4, 69.0, 4.0)], &[(0, 67.0, 2.0), (2, 71.0, 2.0), (4, 74.0, 2.0), (6, 79.0, 2.0)], &[(0, 78.0, 3.0), (3, 76.0, 1.0), (4, 74.0, 4.0)], &[(0, 76.0, 2.0), (2, 74.0, 1.0), (3, 72.0, 1.0), (4, 71.0, 2.0), (6, 67.0, 2.0)], &[(0, 72.0, 2.0), (2, 76.0, 2.0), (4, 74.0, 2.0), (6, 72.0, 2.0)], &[(0, 71.0, 1.0), (1, 72.0, 1.0), (2, 74.0, 2.0), (4, 69.0, 2.0), (6, 66.0, 2.0)], &[(0, 67.0, 4.0), (4, 62.0, 1.0), (5, 64.0, 1.0), (6, 66.0, 2.0)]],
    gamme: &[],
    voix: &[
        Voix { cle: "basson", inst: &["basson"], gain: 1.0, pan: -0.15, ..V }, // Basson
        Voix { cle: "pizz", inst: &["vlnpizz"], gain: 1.0, pan: 0.25, ..V }, // Violons pincés
        Voix { cle: "clar", inst: &["clar"], gain: 1.0, att: 0.04, rel: 0.25, pan: 0.1, ..V }, // Clarinette
        Voix { cle: "marimba", inst: &["marimba"], gain: 1.0, pan: -0.1, ..V }, // Marimba
        Voix { cle: "piccolo", inst: &["piccolo"], gain: 0.7, pan: 0.5, ..V }, // Piccolo (l'oiseau)
        Voix { cle: "claves", inst: &["claves"], gain: 0.8, pan: -0.4, ..V }, // Claves
        Voix { cle: "guiro", inst: &["guiro"], gain: 0.8, pan: 0.4, ..V }, // Guiro
        Voix { cle: "xylo", inst: &["xylo"], combat: true, pan: 0.2, ..V }, // Xylophone
        Voix { cle: "cc", inst: &["cc"], combat: true, pan: 0.1, ..V }, // Caisse claire
        Voix { cle: "gc", inst: &["gc"], combat: true, ..V }, // Grosse caisse
        Voix { cle: "bassonc", inst: &["basson"], combat: true, gain: 1.2, pan: -0.15, ..V }, // Basson piqué
        Voix { cle: "clarstac", inst: &["clarstac"], combat: true, pan: 0.1, ..V }, // Clarinette piquée
        Voix { cle: "contrebasse", inst: &["cbpizz"], combat: true, gain: 1.1, ..V }, // Contrebasse pincée
    ],
    step: verdouille,
};

// ---- Tohubourg (le centre) : valse de fête foraine en fa majeur, 168 à la noire ; tuba qui fait oum, piano qui fait pa-pa, trompette bouchée et clarinette à tour de rôle, le glockenspiel du manège, un triangle ;
// au combat, la fanfare : trompettes, tambour, cymbale, grosse caisse, trombones, et le glissando qui retombe à la fin du tour
pub const TOHUBOURG: Theme = Theme {
    zone: "centre", bpm: 168.0, pas: 12, niveau_db: 0.8,
    chords: &[&[41.0, 53.0, 57.0, 60.0], &[38.0, 53.0, 57.0, 62.0], &[43.0, 55.0, 58.0, 62.0], &[36.0, 52.0, 55.0, 58.0], &[41.0, 53.0, 57.0, 60.0], &[41.0, 51.0, 57.0, 60.0], &[46.0, 53.0, 58.0, 62.0], &[36.0, 52.0, 55.0, 58.0]], // Fa, Rém, Solm, Do7, Fa, Fa7, Sib, Do7
    bass: &[41.0, 38.0, 43.0, 36.0, 41.0, 41.0, 46.0, 36.0],
    melody: &[&[(0, 72.0, 3.0), (3, 69.0, 1.0), (4, 72.0, 1.0), (5, 77.0, 1.0)], &[(0, 76.0, 4.0), (4, 74.0, 2.0)], &[(0, 70.0, 3.0), (3, 67.0, 1.0), (4, 70.0, 1.0), (5, 74.0, 1.0)], &[(0, 72.0, 6.0)], &[(0, 69.0, 2.0), (2, 72.0, 2.0), (4, 77.0, 2.0)], &[(0, 75.0, 3.0), (3, 74.0, 1.0), (4, 72.0, 2.0)], &[(0, 74.0, 2.0), (2, 70.0, 2.0), (4, 67.0, 2.0)], &[(0, 64.0, 2.0), (2, 67.0, 2.0), (4, 70.0, 2.0)]],
    gamme: &[],
    voix: &[
        Voix { cle: "tuba", inst: &["tubastac"], gain: 1.2, ..V }, // Tuba
        Voix { cle: "piano", inst: &["piano"], gain: 1.0, pan: 0.2, ..V }, // Piano
        Voix { cle: "trompette", inst: &["trpsourd"], gain: 1.0, att: 0.04, rel: 0.25, pan: -0.1, ..V }, // Trompette bouchée
        Voix { cle: "clarinette", inst: &["clar"], gain: 1.0, att: 0.04, rel: 0.25, pan: 0.1, ..V }, // Clarinette
        Voix { cle: "glock", inst: &["glock"], gain: 1.0, pan: 0.3, ..V }, // Glockenspiel
        Voix { cle: "triangle", inst: &["triangle"], gain: 0.7, pan: 0.45, ..V }, // Triangle
        Voix { cle: "trompettes", inst: &["trpstac"], combat: true, pan: -0.2, ..V }, // Trompettes
        Voix { cle: "tambour", inst: &["tambour"], combat: true, pan: 0.15, ..V }, // Tambour
        Voix { cle: "cymbale", inst: &["cymbale"], combat: true, gain: 0.7, pan: 0.3, ..V }, // Cymbale
        Voix { cle: "gc", inst: &["gc"], combat: true, ..V }, // Grosse caisse
        Voix { cle: "trombones", inst: &["trbstac"], combat: true, pan: -0.25, ..V }, // Trombones
        Voix { cle: "glissando", inst: &["glissando"], combat: true, ..V }, // Trombone qui glisse
        Voix { cle: "contrebasse", inst: &["cbpizz"], combat: true, gain: 1.0, ..V }, // Contrebasse pincée
    ],
    step: tohubourg,
};

pub const THEMES: [&Theme; 5] = [&GRELOTTE, &SABLAZAR, &ROCABRUPT, &VERDOUILLE, &TOHUBOURG];

fn grelotte(th: &Theme, v: &mut Notes, bar: usize, s: usize, lp: usize, rnd: &mut Rnd) {
    let (ch, root, e, b4, sing) = (th.chords[bar], th.bass[bar], s / 2, v.beat, lp % 2 == 0); // la flûte chante un tour sur deux, l'autre laisse la place à la harpe
    if s == 0 { for &m in ch { v.o("pad", rnd.f() * 0.04, m, 0.05, Some(4.0 * b4), Some((m - 58.0) / 40.0), None); } v.o("bass", 0.0, root, 0.16, Some(4.0 * b4), None, None); }
    if s % 2 == 0 {
        let (top, k) = (&ch[ch.len() - 4..], [0, 2, 1, 3, 2, 3, 1, 2][e]);
        if (if sing { [0, 3, 6].contains(&e) } else { rnd.f() > 0.2 }) && !(bar == 7 && e > 4) { v.o("bell", rnd.f() * 0.01, top[k] + 12.0, if sing { 0.05 } else { 0.07 }, None, Some(if e % 2 == 1 { 0.35 } else { -0.35 }), None); }
        for &(at, m, d) in th.melody[bar] { if at == e { if sing { v.o("flute", 0.0, m, 0.11, Some((d * b4) / 2.0), None, None); } v.o("horn", 0.0, m - 12.0, 0.13, Some((d * b4) / 2.0), None, None); } }
    }
    if s == 8 && rnd.f() < 0.3 { v.o("glock", rnd.f() * 0.3, [86.0, 89.0, 91.0, 93.0, 96.0][(rnd.f() * 5.0).floor() as usize], 0.025, None, Some(rnd.f() * 1.4 - 0.7), None); } // un cristal qui tinte, au hasard
    // combat
    let accent = [0, 6, 12].contains(&s);
    v.n("strings", rnd.f() * 0.008, root + 24.0 + [0.0, 0.0, 12.0, 0.0, 7.0, 0.0, 12.0, 0.0, 0.0, 0.0, 12.0, 0.0, 10.0, 0.0, 7.0, 0.0][s], (if accent { 0.16 } else { 0.08 }) * (0.85 + rnd.f() * 0.3));
    if s % 2 == 0 { v.n("contrebasse", rnd.f() * 0.006, root + (if s == 10 { 7.0 } else if s == 14 { 12.0 } else { 0.0 }), (if accent { 0.5 } else { 0.28 }) * (0.9 + rnd.f() * 0.2)); } // la basse du combat (user 04/12 : « un peu de basse en combat »)
    if accent { v.n("taiko", 0.0, b(s == 0), if s == 0 { 0.4 } else { 0.26 }); }
    if s == 0 && bar % 2 == 0 { v.n("timpani", 0.0, root, 0.32); }
    if bar == 7 && s >= 8 { v.n("timpani", 0.0, root + 7.0, 0.05 + (s - 8) as f64 * 0.02); } // le roulement qui relance
    v.o("shaker", 0.0, if rnd.f() < 0.5 { 0.0 } else { 1.0 }, [0.35, 0.1, 0.5, 0.12][s % 4] * 0.12, None, None, Some(rnd.f() * 0.6)); // un éclat pris au hasard dans la secousse
    if s == 0 { for &m in ch.iter().filter(|&&m| (50.0..=66.0).contains(&m)).take(3) { v.o("brass", 0.0, m, if bar % 4 == 0 { 0.12 } else { 0.08 }, Some(4.0 * b4 - 0.5), None, None); } }
}

fn sablazar(th: &Theme, v: &mut Notes, bar: usize, s: usize, lp: usize, rnd: &mut Rnd) {
    let (ch, root, e, b4, sing) = (th.chords[bar], th.bass[bar], s / 2, v.beat, lp % 2 == 1); // le premier tour, le luth seul ; le hautbois entre au second
    if s == 0 { v.o("bourdon", 0.0, 38.0, 0.1, Some(4.0 * b4), None, None); v.o("bourdon", 0.0, 45.0, 0.06, Some(4.0 * b4), None, None); if bar % 2 == 0 { v.n("crotale", 0.0, 0.0, 0.18); } }
    if s % 2 == 0 {
        if [0, 4].contains(&e) { v.n("tar", 0.0, 0.0, if e != 0 { 0.25 } else { 0.35 }); } // maqsum : doum tek . tek doum . tek .
        if [1, 3, 6].contains(&e) { v.n("tar", 0.0, 1.0, 0.13); }
        if !(sing && e % 2 == 1) { v.n("oud", rnd.f() * 0.012, ch[[0, 1, 2, 1, 2, 1, 0, 1][e] % ch.len()] + if bar == 3 { 0.0 } else { 12.0 }, if e % 4 == 0 { 0.3 } else { 0.2 }); }
        for &(at, m, d) in th.melody[bar] { if at == e { if sing { v.o("hautbois", 0.0, m, 0.3, Some((d * b4) / 2.0), None, None) } else { v.o("oud", 0.0, m, 0.4, None, Some(0.1), None) } } }
    }
    // combat
    if s == 0 || s == 8 { v.n("doum", 0.0, b(s == 0), if s != 0 { 0.45 } else { 0.6 }); }
    if [2, 6, 12].contains(&s) { v.n("tek", 0.0, 0.0, 0.45); } else if s % 2 == 1 && rnd.f() < 0.5 { v.n("tek", 0.0, 1.0 + (rnd.f() * 2.0).floor(), 0.12 + rnd.f() * 0.1); }
    if s % 4 == 2 { v.n("tamb", 0.0, (rnd.f() * 3.0).floor(), 0.25); }
    let bl = match s { 0 | 3 | 8 => Some(0.0), 6 => Some(1.0), 11 => Some(7.0), 14 => Some(4.0), _ => None }; // la seconde mineure (mib sur ré) qui fait le désert
    if let Some(bl) = bl { v.n("contrebasse", 0.0, root + bl, if s % 8 == 0 { 0.55 } else { 0.4 }); }
    if bar % 2 == 1 { v.n("violons", rnd.f() * 0.006, th.gamme[if bar == 7 { 15 - s } else { s }], 0.16 + if s % 4 == 0 { 0.08 } else { 0.0 }); } // la gamme qui court, en montant puis en descendant
    else if s % 2 == 0 { v.n("violons", 0.0, ch[e % ch.len()] + 12.0, if s % 8 == 0 { 0.22 } else { 0.13 }); }
    if s == 0 || s == 6 { for &m in &ch[..3] { v.n("trombones", 0.0, m, if s != 0 { 0.18 } else { 0.26 }); } }
    if bar == 7 && s >= 8 { v.n("hbstac", 0.0, if s % 2 == 1 { 75.0 } else { 74.0 }, 0.2); } // le trille qui relance
}

fn rocabrupt(th: &Theme, v: &mut Notes, bar: usize, s: usize, lp: usize, rnd: &mut Rnd) {
    let (ch, root, e, b4, sing) = (th.chords[bar], th.bass[bar], s / 2, v.beat, lp % 2 == 0);
    let dot = 1.5 * b4; // la noire pointée
    if s == 0 { for &m in &ch[..4] { v.o("choral", rnd.f() * 0.05, m, 0.05, Some(2.0 * dot), Some((m - 48.0) / 40.0), None); } if bar == 0 { v.n("gong", 0.0, 0.0, 0.12); } }
    if s == 0 || s == 6 { v.n("bois", 0.0, b(s != 0), if s != 0 { 0.1 } else { 0.16 }); }
    if s % 2 == 0 && sing { for &(at, m, d) in th.melody[bar] { if at == e { let dur = (d * b4) / 2.0; v.o("cor", 0.0, m, 0.3, Some(dur), Some(-0.25), None); v.o("cor", 0.45, m, 0.09, Some(dur), Some(0.5), None); } } } // l'écho de la vallée
    if s == 6 && rnd.f() < (if sing { 0.3 } else { 0.6 }) { v.o("cloches", rnd.f() * 0.4, (rnd.f() * 4.0).floor(), 0.15, None, Some(rnd.f() * 1.2 - 0.6), None); }
    // combat
    let (galop, bas) = (s == 0 || s == 6, 12.0 * b(root < 36.0));
    if [0, 4, 6, 10].contains(&s) { v.n("tambours", 0.0, b(galop), if galop { 0.45 } else { 0.25 }); } // le galop : X . x X . x
    if bar == 7 && s >= 6 && s % 2 == 1 { v.n("tambours", 0.0, 2.0, 0.2); }
    if s == 0 || (s == 6 && bar % 2 == 1) { v.n("grandtambour", 0.0, b(s != 0), if s != 0 { 0.4 } else { 0.6 }); }
    if s == 8 && bar % 2 == 0 { v.n("enclume", 0.0, (rnd.f() * 2.0).floor(), 0.25); }
    if [0, 4, 6, 10].contains(&s) { v.n("tuba", 0.0, root + (if s == 10 { 7.0 } else { 0.0 }) + bas, if s % 6 == 0 { 0.45 } else { 0.3 }); }
    if s % 2 == 0 { v.n("contrebasse", rnd.f() * 0.006, root + bas + (if s == 8 { 7.0 } else { 0.0 }), if s % 6 == 0 { 0.5 } else { 0.3 }); }
    if s == 0 { for &m in &ch[1..4] { v.o("trem", 0.0, m, 0.12, Some(2.0 * dot - 0.3), None, None); } }
    if [0, 4, 6].contains(&s) && bar % 2 == 0 { for &m in &ch[2..4] { v.n("cors", 0.0, m, if s != 0 { 0.2 } else { 0.3 }); } }
    if s == 0 && bar == 0 { v.n("gongc", 0.0, 1.0, 0.3); }
}

fn verdouille(th: &Theme, v: &mut Notes, bar: usize, s: usize, lp: usize, rnd: &mut Rnd) {
    let (ch, root, e, b4, sing) = (th.chords[bar], th.bass[bar], s / 2, v.beat, lp % 2 == 0);
    if s == 0 || s == 8 { v.n("basson", 0.0, if s != 0 { root + 7.0 - 12.0 * b(root + 7.0 > 55.0) } else { root }, if s != 0 { 0.3 } else { 0.4 }); } // oum … pa
    if s == 4 || s == 12 { for &m in &ch[1..] { v.n("pizz", rnd.f() * 0.01, m + 12.0, 0.12); } }
    if s % 2 == 0 { for &(at, m, d) in th.melody[bar] { if at == e { if sing { v.o("clar", 0.0, m, 0.3, Some((d * b4) / 2.0), None, None) } else { v.n("marimba", 0.0, m + 12.0, 0.35) } } } }
    if (s == 6 || s == 14) && rnd.f() < 0.7 { v.n("claves", 0.0, 0.0, 0.12); }
    if s == 12 && bar % 4 == 3 { v.n("guiro", 0.0, (rnd.f() * 2.0).floor(), 0.2); }
    if s == 10 && rnd.f() < 0.22 { for k in 0..4 { v.n("piccolo", k as f64 * 0.07, if k % 2 == 1 { 94.0 } else { 91.0 }, 0.08 - k as f64 * 0.012); } } // un merle dans la haie
    // combat
    let arp: Vec<f64> = ch[1..].iter().copied().chain(ch[1..].iter().map(|m| m + 12.0)).collect();
    v.n("xylo", 0.0, arp[(if bar % 2 == 1 { 7 - (s % 8) } else { s % 8 }) % arp.len()] + 12.0, if s % 4 == 0 { 0.3 } else { 0.18 }); // il monte, il dévale
    if s == 4 || s == 12 { v.n("cc", 0.0, 0.0, 0.4); } else if s % 2 == 0 { v.n("cc", 0.0, 2.0, 0.1); } else if bar == 7 && s > 8 { v.n("cc", 0.0, 1.0, 0.15 + (s - 8) as f64 * 0.03); }
    if s == 0 || s == 8 { v.n("gc", 0.0, b(s == 0), 0.4); }
    if s % 2 == 0 { v.n("bassonc", 0.0, root + (if e % 2 == 1 { 12.0 } else { 0.0 }) - 12.0 * b(root > 46.0), if e % 2 == 1 { 0.2 } else { 0.3 }); } // il saute d'octave à chaque croche
    if s % 2 == 0 { for &(at, m, _) in th.melody[bar] { if at == e { v.n("clarstac", 0.0, m, 0.25); } } }
    if s == 0 || s == 8 { v.n("contrebasse", 0.0, root - 12.0 * b(root > 45.0), 0.4); }
}

fn tohubourg(th: &Theme, v: &mut Notes, bar: usize, s: usize, lp: usize, rnd: &mut Rnd) {
    let (ch, root, e, b4, sing) = (th.chords[bar], th.bass[bar], s / 2, v.beat, lp % 2 == 0);
    if s == 0 { v.n("tuba", 0.0, if bar % 2 == 1 && root > 40.0 { root - 5.0 } else { root }, 0.4); } // oum …
    if s == 4 || s == 8 { for &m in &ch[1..] { v.n("piano", rnd.f() * 0.012, m + 12.0, if s == 4 { 0.14 } else { 0.1 }); } } // … pa-pa
    if s % 2 == 0 { for &(at, m, d) in th.melody[bar] { if at == e { if sing { v.o("trompette", 0.0, m, 0.3, Some((d * b4) / 2.0), None, None); } else { v.o("clarinette", 0.0, m, 0.3, Some((d * b4) / 2.0), None, None); v.n("glock", 0.0, m + 12.0, 0.06); } } } }
    if s == 0 { v.n("triangle", 0.0, b(bar == 0), if bar == 0 { 0.15 } else { 0.06 }); }
    // combat
    if [0, 4, 6, 8].contains(&s) { v.n("trompettes", 0.0, ch[ch.len() - 1] + 12.0 - (if s == 6 { 3.0 } else { 0.0 }), if s == 0 { 0.35 } else { 0.22 }); } // ta, ta-ta, ta
    if s == 0 { v.n("tambour", 0.0, 1.0, 0.45); } else if s % 2 == 0 || bar == 7 { v.n("tambour", 0.0, 0.0, if bar == 7 { 0.1 + s as f64 * 0.02 } else { 0.15 }); }
    if s == 0 && bar % 4 == 0 { v.n("cymbale", 0.0, b(bar != 0), 0.3); }
    if s == 0 { v.n("gc", 0.0, 1.0, 0.4); }
    if s == 4 || s == 8 { for &m in &ch[1..] { v.n("trombones", 0.0, m - 12.0 + 12.0 * b(m < 52.0), 0.16); } }
    if bar == 7 && s == 6 { v.n("glissando", 0.0, 55.0, 0.4); } // wah-wah : la retombée comique avant de relancer
    if s == 0 || s == 10 { v.n("contrebasse", 0.0, if s != 0 { root + 7.0 - 12.0 * b(root + 7.0 > 45.0) } else { root - 12.0 * b(root > 45.0) }, if s != 0 { 0.3 } else { 0.45 }); }
}

pub fn musique() -> Value {
    let mut themes = Map::new();
    for th in THEMES {
        let (pas, l) = (th.pas, th.chords.len());
        let mut v = Notes { voix: th.voix, k: 0, beat: 60.0 / th.bpm, notes: vec![] };
        let mut rnd = Rnd(1.0);
        for k in 0..TOURS * pas * l { v.k = k; (th.step)(th, &mut v, (k / pas) % l, k % pas, k / pas / l, &mut rnd); }
        let voix: Vec<Value> = th.voix.iter().map(|d| json!({ "inst": d.inst, "combat": d.combat, "gain": js(d.gain), "att": js(d.att), "rel": js(d.rel), "pan": js(d.pan), "dur": d.dur.map(js) })).collect();
        themes.insert(th.zone.into(), json!({ "bpm": js(th.bpm), "pas": pas, "pasTotal": TOURS * pas * l, "niveau": js(r4(10f64.powf(th.niveau_db / 20.0))), "voix": voix, "notes": v.notes }));
    }
    let mut insts: Vec<&str> = THEMES.iter().flat_map(|t| t.voix.iter().flat_map(|v| v.inst.iter().copied())).collect();
    insts.sort();
    insts.dedup();
    let manifeste: Map<String, Value> = insts.iter().map(|i| (i.to_string(), json!(MANIFESTE.iter().find(|m| m.0 == *i).unwrap_or_else(|| panic!("{i} hors du manifeste")).1.iter().map(|&x| js(x)).collect::<Vec<_>>()))).collect();
    json!({ "hold": js(HOLD), "fadeIn": js(FADE_IN), "fadeOut": js(FADE_OUT), "manifeste": manifeste, "themes": themes })
}

/// writes <dir>/musique.json
pub fn ecrire_musique(dir: &str) { ecrire(&format!("{dir}/musique.json"), &musique(), false); }

#[cfg(test)]
mod tests {
    #[test]
    fn musique_comme_le_js() {
        let d = super::super::ecrits::ecarts(&super::musique(), &super::super::ecrits::temoin("musique-js.json"));
        assert!(d.is_empty(), "{} écarts : {:?}", d.len(), &d[..d.len().min(20)]);
    }
}
