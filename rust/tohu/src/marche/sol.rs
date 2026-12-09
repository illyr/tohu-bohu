// The ground the walk asks, as jeu/vignette.js does (groundAt, can, deep, soilAt, wet) on jeu/carte.js's 2 m cells.
// Data: assets/marche.json (outils/exporter-marche.mjs): each cell's floor, type and zone, the solids, the pads, a 0.25 m grid of the finer shapes.
use base64::Engine;
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

pub const STEP: f32 = 1.3; // the highest step walked up
const LIP: f32 = 1.0; // off a ledge one drops a metre past its edge
const FOOT: f32 = 0.8; // from below, one stops short of a cliff's foot
const RIM: f32 = 0.5; // at a roof's edge, still on the roof

#[derive(Deserialize)]
struct Fin { step: f32, w: usize, flags: String }
#[derive(Deserialize)]
struct PontF { cases: Vec<usize>, deck: f32, boite: [f32; 4], solides: Vec<usize> }
#[derive(Deserialize)]
struct Fichier { #[serde(default)] ponts: Vec<PontF>, #[serde(default)] bosses: Vec<Vec<f32>>, half: f32, cell: f32, n: usize, r#box: [f32; 4], types: Vec<String>, zones: Vec<String>, floor: Vec<f32>, r#type: Vec<u8>, zone: Vec<u8>, solids: Vec<[f32; 6]>, pads: Vec<[f32; 5]>, at: [f32; 4], fin: Fin, #[serde(default)] sturdy: Vec<[f32; 5]>, #[serde(default)] folk: Vec<Gens> }

// the soil under the feet (vignette.js soilAt): the pack ice slides, the powder and the dunes slow
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sorte { Rien, Glace, Poudre, Dune }
impl Sorte {
    pub fn pas(self) -> f32 { match self { Sorte::Poudre => 0.6, Sorte::Dune => 0.7, Sorte::Glace => 1.5, Sorte::Rien => 1.0 } } // PACE
    pub fn enfonce(self) -> f32 { match self { Sorte::Poudre => 0.3, Sorte::Dune => 0.15, _ => 0.0 } } // SINK
}

pub struct Solide { pub x0: f32, pub z0: f32, pub x1: f32, pub z1: f32, pub y: f32, pub y0: f32 }
// a rope bridge over the torrent (vignette.js ropes): its cells, its deck's height, its box ±1 m, its solids; coupe: s since a disc cut it, 0 standing
pub struct Pont { pub cases: Vec<usize>, pub deck: f32, pub boite: [f32; 4], solides: Vec<usize>, pub coupe: f32 }
pub struct Tremplin { pub x: f32, pub z: f32, pub y: f32, pub tx: f32, pub tz: f32 }
// a bot where the JS page has it (its species' name, its place, its heading)
#[derive(Deserialize, Clone)]
pub struct Gens { pub name: String, pub x: f32, pub z: f32, pub h: f32 }

// vignette.js fate: what the deep ground does to a body thrown in (morts.js DECOR: the lava chars it, the icy water freezes it, the void takes it out of sight)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fond { Lave, Eau, Vide }
impl Fond {
    pub fn mort(self) -> u8 { match self { Fond::Lave => 7, Fond::Eau => 4, Fond::Vide => 0 } }
    pub fn nom(self) -> &'static str { match self { Fond::Lave => "dans la lave", Fond::Eau => "dans l'eau glacée", Fond::Vide => "dans le vide" } } // vignette.js PUSHED
}

#[derive(Resource)]
pub struct Sol {
    half: f32, cell: f32, n: usize, pub boite: [f32; 4],
    floor: Vec<f32>, ty: Vec<u8>, zone: Vec<u8>, zones: Vec<String>,
    bosses: HashMap<usize, Vec<f32>>, // the cells whose floor is not flat: 17 × 17 heights, read between them
    marchable: Vec<bool>, bati: Vec<bool>, gue: Vec<bool>, // by type: carte.js walkable(), a house or a mesa, the shallow water waded (WADE)
    escalier: u8, passage: u8, vide: u8, lave: u8, chutes: u8, pont: u8, centre: u8, montagne: u8,
    solides: Vec<Solide>, grille: HashMap<(i32, i32), Vec<u32>>, // the solids binned by 4 m squares, as vignette.js's GRID
    pub tremplins: Vec<Tremplin>,
    pub depart: [f32; 4], // the page's data-at: x, z, yaw°, pitch°
    pas_fin: f32, w_fin: usize, fin: Vec<u8>, // bit 0: deep; bits 1–2: the soil
    durs: HashMap<(i32, i32), Vec<[f32; 5]>>, // the trunks and rocks (x, y, z, r, h) by 4 m square, each in its 3 × 3 squares round it, as vignette.js's sturdy
    pub gens: Vec<Gens>,
    pub ponts: Vec<Pont>,
    pub crue: HashSet<usize>, pub coule: HashSet<usize>, // the danger zones' state (dangers/, vignette.js RISK): the cells under the lava's flood, the fallen bridge's
    pub arenes: Vec<(f32, f32, f32)>, // the balance duels' flat discs off the map (x, z, r: equilibre/), walked anywhere inside (vignette.js enArene)
}

const CARRE: f32 = 4.0;
fn carre(x: f32, z: f32) -> (i32, i32) { ((x / CARRE).floor() as i32, (z / CARRE).floor() as i32) }

impl Sol {
    pub fn lire(chemin: &str) -> Sol {
        let f: Fichier = serde_json::from_str(&std::fs::read_to_string(chemin).unwrap_or_else(|e| panic!("{chemin}: {e} (outils/exporter-marche.mjs l'écrit)"))).unwrap();
        let has = |set: &[&str]| f.types.iter().map(|t| set.contains(&t.as_str())).collect::<Vec<_>>();
        let (water, wade, solid) = (has(&["canal", "shallow", "pond", "torrent", "falls", "lava", "ice", "icelake", "void", "sea"]), has(&["shallow", "pond", "canal", "torrent"]), has(&["rampart", "ridge", "rock", "mesa", "house"]));
        let ty = |n: &str| f.types.iter().position(|t| t == n).map_or(u8::MAX, |k| k as u8);
        let zo = |n: &str| f.zones.iter().position(|t| t == n).map_or(u8::MAX, |k| k as u8);
        let solides: Vec<Solide> = f.solids.iter().map(|s| Solide { x0: s[0], z0: s[1], x1: s[2], z1: s[3], y: s[4], y0: s[5] }).collect();
        let mut grille: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (k, b) in solides.iter().enumerate() {
            let mut x = (b.x0 / CARRE).floor() * CARRE;
            while x < b.x1 { let mut z = (b.z0 / CARRE).floor() * CARRE; while z < b.z1 { grille.entry(carre(x, z)).or_default().push(k as u32); z += CARRE; } x += CARRE; }
        }
        let mut durs: HashMap<(i32, i32), Vec<[f32; 5]>> = HashMap::new();
        for s in &f.sturdy { for a in -1..=1 { for b in -1..=1 { durs.entry(carre(s[0] + a as f32 * CARRE, s[2] + b as f32 * CARRE)).or_default().push(*s); } } }
        Sol {
            durs, gens: f.folk,
            half: f.half, cell: f.cell, n: f.n, boite: f.r#box,
            marchable: (0..f.types.len()).map(|k| (!water[k] || wade[k]) && !solid[k]).collect(),
            bati: f.types.iter().map(|t| t == "house" || t == "mesa").collect(), gue: wade,
            escalier: ty("stairs"), passage: ty("passage"), vide: ty("void"), lave: ty("lava"), chutes: ty("falls"), pont: ty("bridge"), centre: zo("centre"), montagne: zo("montagne"),
            bosses: f.bosses.iter().map(|b| (b[0] as usize, b[1..].to_vec())).collect(),
            floor: f.floor, ty: f.r#type, zone: f.zone, zones: f.zones.clone(), solides, grille,
            tremplins: f.pads.iter().map(|p| Tremplin { x: p[0], z: p[1], y: p[2], tx: p[3], tz: p[4] }).collect(),
            ponts: f.ponts.into_iter().map(|p| Pont { cases: p.cases, deck: p.deck, boite: p.boite, solides: p.solides, coupe: 0.0 }).collect(),
            crue: HashSet::new(), coule: HashSet::new(), arenes: vec![],
            depart: f.at, pas_fin: f.fin.step, w_fin: f.fin.w, fin: base64::engine::general_purpose::STANDARD.decode(&f.fin.flags).unwrap(),
        }
    }

    // a cell's centre and its (i, j)
    // cell c's neighbour a cells east, b south (kit.js DIRS)
    pub fn voisin(&self, c: usize, a: i32, b: i32) -> Option<usize> {
        let (i, j) = ((c % self.n) as i32 + a, (c / self.n) as i32 + b);
        (i >= 0 && j >= 0 && (i as usize) < self.n && (j as usize) < self.n).then(|| j as usize * self.n + i as usize)
    }
    pub fn centre(&self, c: usize) -> (f32, f32) { ((c % self.n) as f32 * self.cell + self.cell / 2.0 - self.half, (c / self.n) as f32 * self.cell + self.cell / 2.0 - self.half) }
    // vignette.js blocked: under the ground, in a solid, in a trunk or a rock
    pub fn blocked(&self, x: f32, y: f32, z: f32) -> bool {
        y < self.floor(x, z) || self.under(x, z).any(|b| b.y > y && b.y0 < y) || self.durs.get(&carre(x, z)).is_some_and(|v| v.iter().any(|&[px, py, pz, r, h]| y > py && y < py + h && (px - x).powi(2) + (pz - z).powi(2) < r * r))
    }
    pub fn zone(&self, x: f32, z: f32) -> Option<&str> { self.case(x, z).and_then(|c| self.zones.get(self.zone[c] as usize)).map(|s| s.as_str()) } // carte.js cellAt().zone
    pub fn case(&self, x: f32, z: f32) -> Option<usize> {
        let (i, j) = (((x + self.half) / self.cell).floor(), ((z + self.half) / self.cell).floor());
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.n && (j as usize) < self.n).then(|| j as usize * self.n + i as usize)
    }
    fn fin(&self, x: f32, z: f32) -> u8 {
        let (i, j) = (((x + self.half) / self.pas_fin).floor(), ((z + self.half) / self.pas_fin).floor());
        if i < 0.0 || j < 0.0 || i as usize >= self.w_fin || j as usize >= self.w_fin { 0 } else { self.fin[j as usize * self.w_fin + i as usize] }
    }
    pub fn floor(&self, x: f32, z: f32) -> f32 { // one height per cell, but in the gorge
        let Some(c) = self.case(x, z) else { return 0.0 };
        if !self.coule.is_empty() && self.coule.contains(&c) { return -0.8 - 0.3; } // the fallen bridge: the canal's bed, waded (carte.js WADING)
        let Some(b) = self.bosses.get(&c) else { return self.floor[c] };
        let (u, v) = ((((x + self.half) / self.cell).fract() * 16.0).clamp(0.0, 16.0), (((z + self.half) / self.cell).fract() * 16.0).clamp(0.0, 16.0));
        let (i, j) = ((u as usize).min(15), (v as usize).min(15));
        let (a, e) = (u - i as f32, v - j as f32);
        let h = |i: usize, j: usize| b[j * 17 + i];
        (h(i, j) * (1.0 - a) + h(i + 1, j) * a) * (1.0 - e) + (h(i, j + 1) * (1.0 - a) + h(i + 1, j + 1) * a) * e
    }
    pub fn under(&self, x: f32, z: f32) -> impl Iterator<Item = &Solide> {
        self.grille.get(&carre(x, z)).into_iter().flatten().map(|&k| &self.solides[k as usize]).filter(move |b| x > b.x0 && x < b.x1 && z > b.z0 && z < b.z1)
    }
    fn around(&self, x: f32, z: f32, r: f32) -> [f32; 4] { [self.floor(x + r, z), self.floor(x - r, z), self.floor(x, z + r), self.floor(x, z - r)] }
    fn rims(&self, x: f32, z: f32) -> impl Iterator<Item = f32> + '_ { [(RIM, 0.0), (-RIM, 0.0), (0.0, RIM), (0.0, -RIM)].into_iter().flat_map(move |(a, b)| self.under(x + a, z + b).map(|s| s.y)) }
    // the highest thing within a step of the feet (f32::INFINITY: the highest of all); dropping, still the ledge while it is within reach
    pub fn ground_at(&self, x: f32, z: f32, from: f32) -> f32 {
        let y = self.under(x, z).fold(self.floor(x, z), |y, b| if b.y > y && b.y - from <= STEP { b.y } else { y });
        self.around(x, z, LIP).into_iter().chain(self.rims(x, z)).filter(|h| from - y > STEP && (h - from).abs() <= STEP).fold(y, f32::max)
    }
    pub fn deep(&self, x: f32, z: f32) -> bool { self.fin(x, z) & 1 == 1 || self.flooded(x, z) }
    // the standing bridge a cutting shot at p meets: in its box, from 0.3 m under its deck to 1.6 m over (its rails)
    pub fn pont_a(&self, p: Vec3) -> Option<usize> {
        self.ponts.iter().position(|r| r.coupe == 0.0 && p.x > r.boite[0] && p.x < r.boite[2] && p.z > r.boite[1] && p.z < r.boite[3] && p.y > r.deck - 0.3 && p.y < r.deck + 1.6)
    }
    // cut (vignette.js cutBridge): its solids out of reach; put back at 15 s (dangers/ponts.rs)
    pub fn couper(&mut self, i: usize, oui: bool) {
        let Some(r) = self.ponts.get_mut(i) else { return };
        r.coupe = if oui { 1e-6 } else { 0.0 };
        let y = if oui { -1e3 } else { r.deck };
        for &k in &r.solides { self.solides[k].y = y; }
    }
    fn flooded(&self, x: f32, z: f32) -> bool { !self.crue.is_empty() && self.case(x, z).is_some_and(|c| self.crue.contains(&c)) } // lava, the void (not the mountain's walkable rim), the falls, the cold's holes
    // where deep, what it does to who goes in (vignette.js fate); the cold's holes in the ice: its water
    pub fn fond(&self, x: f32, z: f32) -> Option<Fond> {
        if !self.deep(x, z) { return None; }
        let t = self.case(x, z).map(|c| self.ty[c]);
        Some(if t == Some(self.lave) || self.flooded(x, z) { Fond::Lave } else if t == Some(self.vide) || t == Some(self.chutes) { Fond::Vide } else { Fond::Eau })
    }
    pub fn sorte(&self, x: f32, z: f32) -> Sorte { [Sorte::Rien, Sorte::Glace, Sorte::Poudre, Sorte::Dune][(self.fin(x, z) >> 1 & 3) as usize] }
    // vignette.js foule: what a footfall at (x, z) treads: the water waded or the deck over it, a bridge's planks, the ice, else its region's ground
    pub fn sous_pied(&self, x: f32, z: f32, y: f32) -> &'static str {
        let Some(c) = self.case(x, z) else { return "pave" };
        if self.gue[self.ty[c] as usize] { return if self.wet(x, z, y) { "eau" } else { "bois" }; }
        if self.ty[c] == self.pont { return "bois"; }
        if self.sorte(x, z) == Sorte::Glace { return "glace"; }
        match self.zone(x, z) { Some("froid") => "neige", Some("desert") => "sable", Some("montagne") => "roche", Some("campagne") => "herbe", _ => "pave" }
    }
    pub fn wet(&self, x: f32, z: f32, y: f32) -> bool { self.case(x, z).is_some_and(|c| self.gue[self.ty[c] as usize]) && y < self.floor(x, z) + 0.5 } // the feet down in the water
    // can one step to (x, z) from the height `from`, coming from (wx, wz), `tall` metres tall; `me`: the walker (it may drop off a territory's cliff into the centre)
    pub fn can(&self, x: f32, z: f32, from: f32, (wx, wz): (f32, f32), tall: f32, me: bool) -> bool {
        if self.arenes.iter().any(|&(ax, az, r)| (x - ax).hypot(z - az) < r) { return true; }
        let [x0, z0, x1, z1] = self.boite;
        if !(x > x0 && x < x1 && z > z0 && z < z1) { return false; }
        let Some(c) = self.case(x, z) else { return false };
        if self.ponts.iter().any(|p| p.coupe > 0.0 && p.cases.contains(&c)) { return false; } // a cut bridge's cells
        let (t, zone) = (self.ty[c], self.zone[c]);
        let floor = self.floor[c];
        let sol = self.marchable[t as usize] || self.bati[t as usize] || self.sorte(x, z) == Sorte::Glace || (zone == self.montagne && t == self.vide && !self.deep(x, z)) || self.under(x, z).any(|b| b.y > floor && b.y - from <= STEP);
        let w = self.case(wx, wz);
        // the world at rest: every grille up, every rope bridge standing
        sol && !self.flooded(x, z) && self.ground_at(x, z, from) - from <= STEP && !self.around(x, z, FOOT).iter().any(|h| h - from > STEP) // no climbing a cliff, nor walking into its foot
            && !self.under(x, z).any(|b| b.y - from > STEP && b.y0 < from + tall) // nothing too high in the way, unless it passes over the head
            && (w.is_some_and(|w| self.zone[w] == zone) || t == self.escalier || w.is_some_and(|w| self.ty[w] == self.escalier) || t == self.passage
                || (me && zone == self.centre && w.is_some_and(|w| self.zone[w] != self.centre))) // one way from a territory to the next: its stairs or the defile; the walker drops into the centre
    }
}

#[cfg(test)]
mod tests {
    // TOHU_MARCHE=<folder of exporter-marche.mjs's essai.json>: groundAt and can at 30 000 points as the JS answers
    #[test]
    fn sol_comme_le_js() {
        let Ok(dir) = crate::reglages::temoin("TOHU_MARCHE") else { return };
        let sol = super::Sol::lire(&format!("{}/marche.json", crate::ASSETS));
        let pts: Vec<[f32; 8]> = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/essai.json")).unwrap()).unwrap();
        let (mut sol_faux, mut can_faux, mut haut_faux) = (vec![], vec![], 0);
        for p in &pts {
            let [x, z, from, wx, wz, g, can, g0] = *p;
            if (sol.ground_at(x, z, f32::INFINITY) - g0).abs() > 0.01 { haut_faux += 1; if haut_faux < 12 { eprintln!("  haut {x} {z} js {g0} rust {} sol {} case {:?}", sol.ground_at(x, z, f32::INFINITY), sol.floor(x, z), sol.case(x, z).map(|c| (sol.ty[c], sol.zone[c]))); } }
            if (sol.ground_at(x, z, from) - g).abs() > 0.01 { sol_faux.push(*p); }
            if sol.can(x, z, from, (wx, wz), 1.8, false) != (can == 1.0) { can_faux.push(*p); }
        }
        eprintln!("{} points : sol faux {} (sans hauteur {haut_faux}), can faux {}", pts.len(), sol_faux.len(), can_faux.len());
        for p in can_faux.iter().take(8) { eprintln!("  can {p:?}"); }
        // the fine shapes are sampled every 0.25 m: a few points on their edges may differ; the gorge's humps read between samples, within 1 cm
        assert!(sol_faux.is_empty() && haut_faux == 0 && can_faux.len() * 1000 <= pts.len(), "sol {} can {}", sol_faux.len(), can_faux.len());
    }
}
