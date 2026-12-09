// The map's five danger zones (vignette.js RISQUE): the host calls one every 150 s (the first at 120 s), never the same twice running, told 10 s ahead.
// A territory's own know its dangers and are spared. Rockfall at the mountain's cliffs, the cold's avalanche, the desert's lava flood, the countryside's river flood
// dragging to the falls, the town's bridge falling into the canal. The world strikes: nobody's point.
// The warning is a card (hud::carte, « ! » for « ⚠ »: the fonts have none).
// shortcut: no camera shake nor stun stars on the walker; the bots don't flee a warning, as in the JS.
// shortcut: the river's pools are a plain colour (the JS's own fallback), not the world's torrent water (a ShaderMaterial); the lava's share the world's lava as the JS shares D.glow.
// shortcut: the fallen bridge's shadow stays where it stood if the world's shadows are cached.
use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}, prelude::*};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use super::GeoF;
use crate::{
    bots::Bot,
    marche::{sol::{Fond, Sol}, Moi},
    monde::{construire::{mat_nu, Lieu, PontFaible}, fichier::Mat, hash, MondeMat},
    regles::ZONES,
    tirs::{coups::{self, Coup, Vie, TORSE}, etincelles::Etincelles, voile::Voile, vol::Arme, Armes},
};

pub(crate) const FIRST: f32 = 120.0;
pub(crate) const EVERY: f32 = 150.0;
pub(crate) const WARN: f32 = 10.0;
pub(crate) const ROCKS: f32 = 14.0; // s of rocks falling, three a second
const SLIDE: f32 = 10.0;
pub(crate) const HOLD: f32 = 30.0;
pub(crate) const GONE: f32 = 60.0;
pub(crate) const DAMAGE: f32 = 30.0;
// the god's mood behind each danger: (danger, his act, what the card says he does)
const HUMEUR: [(&str, &str, &str); 5] = [("Éboulement", "roule", "se roule par terre"), ("Avalanche", "gratte", "se gratte le bonnet"), ("Crue de lave", "rote", "rote"), ("Crue du fleuve", "eternue", "éternue"), ("Pont qui s'effondre", "tape", "tape du poing")];
const HINT: [&str; 5] = ["des rochers tombent au pied des falaises : regarde les ombres au sol", "la neige dévale du massif vers le sud", "la lave déborde sur les berges", "le fleuve déborde et entraîne vers la cascade", "le pont du canal tombe à l'eau"];
const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)]; // kit.js DIRS: north, east, south, west

#[derive(Deserialize)]
pub struct ZoneF { pub name: String, pub x: f32, pub z: f32, pub r: f32, pub zone: Option<String> }
#[derive(Deserialize, Clone, Copy)]
pub struct PoolF { x: f32, z: f32, k: f32, y: f32, r: f32, a: f32, jx: f32, jz: f32 }
#[derive(Deserialize)]
pub struct Pools { list: Vec<PoolF>, mat: Mat }
#[derive(Deserialize)]
pub struct PontF { x: f32, z: f32, cells: Vec<[f32; 2]> }
#[derive(Deserialize)]
pub struct ZonesF { zones: Vec<ZoneF>, lave: Pools, fleuve: Pools, drain: Vec<[f32; 4]>, pieds: Vec<[f32; 3]>, blocs: Vec<GeoF>, pierre: Mat, neige: Mat, ombre: Mat, pont: Option<PontF> }

// what the zones draw: a pool a flooded cell, the rocks and their shadows, the avalanche's puffs (made once, hidden at rest)
#[derive(Component, Clone, Copy)]
pub enum Piece { Lave(usize), Fleuve(usize), Roc(usize), Ombre(usize), Bouffee(usize) }
impl Piece { fn is_lave(self) -> bool { matches!(self, Piece::Lave(_)) } }

struct Roc { at: f32, x: f32, z: f32, y: f32, down: bool }
struct Risque { i: usize, t: f32, hit: HashSet<usize>, rocs: Vec<Roc>, puffs: Vec<(f32, f32, f32)>, fell: bool } // puffs: x, lag, size

#[derive(Resource)]
pub struct Risques { zones: Vec<ZoneF>, lave: Vec<PoolF>, fleuve: Vec<PoolF>, drain: HashMap<usize, (u32, bool)>, pieds: Vec<[f32; 3]>, pont: Option<(PontF, Vec<usize>)>, next: f32, last: Option<usize>, actifs: Vec<Risque>, eau: HashSet<usize>, de: u32, raz: bool,
    pub suit: bool, pub lances: Vec<(usize, i32)> } // online: a guest follows the host's calls (reseau/), the calls made here to send
impl Risques {
    pub fn nouvelle(&mut self) { self.raz = true; } // a fresh game: every zone at rest (vignette.js finRisques), done by risques() which holds the pieces
    fn f(&mut self) -> f32 { self.de ^= self.de << 13; self.de ^= self.de >> 17; self.de ^= self.de << 5; self.de as f32 / 4294967296.0 }
    // vignette.js lanceRisque, the god's mood with it
    pub fn lancer(&mut self, i: usize, s: i32) {
        let Some(e) = self.zones.get(i) else { return };
        if e.zone.is_none() || self.actifs.iter().any(|r| r.i == i) { return; }
        self.lances.push((i, s));
        crate::sons::joue("danger", None);
        let dit = format!(" dans {WARN} s : {}{}", HINT[i.min(4)], if e.zone.as_deref() == Some("centre") { "" } else { " (ceux de chez eux ne craignent rien)" });
        info!("⚠ {}{dit}", e.name);
        use crate::hud::{carte, Carte, Mot, Rieur, Sorte};
        let humeur = HUMEUR.iter().find(|h| h.0 == e.name); // his moods are the dangers (vignette.js HUMEUR, 09/12)
        if let Some(h) = humeur { crate::dieu::joue(&[h.1]); }
        carte(Carte { sorte: Sorte::Monde, rieur: Rieur::Signe("!"), hue: Some("#ff9a5a"), titre: humeur.map_or(e.name.clone(), |h| format!("Tohu-Bohu {} : {} !", h.2, e.name.to_lowercase())), plus: vec![], dit: vec![Mot::Lieu(e.zone.clone().unwrap_or_default()), Mot::T(dit)], em: String::new(), victime: None, pres: true });
        let rocs = if e.name == "Éboulement" && !self.pieds.is_empty() {
            (0..(ROCKS * 3.0) as i32).map(|k| { let c = self.pieds[((hash(k, s) * self.pieds.len() as f32) as usize).min(self.pieds.len() - 1)]; Roc { at: k as f32 / 3.0 + hash(k, s + 1) * 0.3, x: c[0] + (hash(k, s + 2) - 0.5) * 1.6, z: c[1] + (hash(k, s + 3) - 0.5) * 1.6, y: c[2], down: false } }).collect()
        } else { vec![] };
        let puffs = (0..22).map(|k| (e.x - e.r + ((k as f32 + hash(k, s + 1)) / 22.0) * 2.0 * e.r, hash(k, s + 2) * 2.5, 1.8 + hash(k, s) * 1.8)).collect();
        self.actifs.push(Risque { i, t: -WARN, hit: HashSet::new(), rocs, puffs, fell: false });
    }
    // vignette.js pull: the river drags whoever stands at (x, z) to the neighbour nearer the falls, at 4 m/s
    fn pull(&self, sol: &Sol, x: f32, z: f32) -> Option<Vec2> {
        let c = sol.case(x, z)?;
        let n = self.drain.get(&c)?.0;
        let to = DIRS.iter().filter_map(|&(a, b)| sol.voisin(c, a, b)).find(|m| self.drain.get(m).is_some_and(|d| d.0 < n))?;
        let (tx, tz) = sol.centre(to);
        Some((Vec2::new(tx - x, tz - z)).normalize_or(Vec2::X) * 4.0)
    }
}

// vignette.js flooding: a pool's height at t (0 … 1), up a step every `rise` s, held, then down together in 6 s
pub fn hauteur(k: f32, t: f32, rise: f32) -> f32 {
    let end = 3.0 * rise + HOLD;
    ((t - (k - 1.0) * rise) / rise).clamp(0.0, 1.0) * ((end + 6.0 - t) / 6.0).clamp(0.0, 1.0)
}
fn fini(t: f32, rise: f32) -> bool { t > 3.0 * rise + HOLD + 6.0 }

// a smooth mesh from the exported flat one (kit.soften): its corners welded, normals averaged
fn lisse(g: &GeoF) -> Mesh {
    let p = g.attr("position").v;
    let (mut at, mut pos, mut idx): (HashMap<[i32; 3], u32>, Vec<[f32; 3]>, Vec<u32>) = (HashMap::new(), vec![], vec![]);
    for c in p.chunks(3) {
        let key = [(c[0] * 1e4) as i32, (c[1] * 1e4) as i32, (c[2] * 1e4) as i32];
        let n = *at.entry(key).or_insert_with(|| { pos.push([c[0], c[1], c[2]]); pos.len() as u32 - 1 });
        idx.push(n);
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_indices(Indices::U32(idx));
    m.compute_smooth_normals();
    m
}

pub fn poser(commands: &mut Commands, f: ZonesF, sol: &Sol, lieu: &Lieu, meshes: &mut Assets<Mesh>, mondes: &mut Assets<MondeMat>) {
    let srgb = |h: &str| { let c = LinearRgba::from(Srgba::hex(h).unwrap()); [c.red, c.green, c.blue] };
    let (mut lave, mut fleuve) = (f.lave.mat, f.fleuve.mat);
    (lave.color, lave.emissive) = (srgb("ff7a2a"), srgb("ff7a2a").map(|c| c * 0.85)); // without the world's lava (below): glowing orange
    (fleuve.kind, fleuve.color, fleuve.rough) = ("MeshStandardMaterial".into(), srgb("4f9fb0"), 0.3);
    let pool = meshes.add(Sphere::new(1.0).mesh().uv(14, 7));
    for (list, m, p) in [(&f.lave.list, &lave, Piece::Lave as fn(usize) -> Piece), (&f.fleuve.list, &fleuve, Piece::Fleuve)] {
        // the desert's own lava (desert.js glow: white, its flowing texture, glowing), shared as the JS shares D.glow: the export lost its canvas texture
        let world = if p(0).is_lave() { mondes.iter().find(|(_, w)| w.base.emissive.red > 0.8 && w.base.base_color_texture.is_some()).map(|(id, _)| id) } else { None };
        let mat = world.and_then(|id| mondes.get_strong_handle(id)).unwrap_or_else(|| mondes.add(mat_nu(m, lieu)));
        for k in 0..list.len() { commands.spawn((p(k), Mesh3d(pool.clone()), MeshMaterial3d(mat.clone()), Transform::default(), Visibility::Hidden)); }
    }
    let blocs: Vec<Handle<Mesh>> = f.blocs.iter().map(|g| meshes.add(lisse(g))).collect();
    let (pierre, neige, ombre) = (mondes.add(mat_nu(&f.pierre, lieu)), mondes.add(mat_nu(&f.neige, lieu)), mondes.add(mat_nu(&f.ombre, lieu)));
    let disque = meshes.add(Circle::new(1.1).mesh().resolution(16).build().rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)));
    for k in 0..(ROCKS * 3.0) as usize {
        if !blocs.is_empty() { commands.spawn((Piece::Roc(k), Mesh3d(blocs[k % blocs.len()].clone()), MeshMaterial3d(pierre.clone()), Transform::default(), Visibility::Hidden)); }
        commands.spawn((Piece::Ombre(k), Mesh3d(disque.clone()), MeshMaterial3d(ombre.clone()), Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster));
    }
    let bouffee = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    for k in 0..22 { commands.spawn((Piece::Bouffee(k), Mesh3d(bouffee.clone()), MeshMaterial3d(neige.clone()), Transform::default(), Visibility::Hidden)); }
    let drain = f.drain.iter().filter_map(|&[x, z, n, t]| sol.case(x, z).map(|c| (c, (n as u32, t > 0.5)))).collect();
    let pont = f.pont.map(|p| { let cells = p.cells.iter().filter_map(|c| sol.case(c[0], c[1])).collect(); (p, cells) });
    commands.insert_resource(Risques { zones: f.zones, lave: f.lave.list, fleuve: f.fleuve.list, drain, pieds: f.pieds, pont, next: FIRST, last: None, actifs: vec![], eau: HashSet::new(), de: 0x2545_f491, raz: false, suit: false, lances: vec![] });
}

// a body the zones deal to: its species, where it stands, the walker or not
struct Corps { sp: usize, p: Vec3, hors: bool }

// vignette.js frappe: the world's blunt blow on the torso (nobody's), then a shove of v m/s and a stun; the walker is thrown back as by any blunt blow
#[allow(clippy::too_many_arguments)]
fn frappe(v: &mut Vie, c: &Corps, armes: &Armes, me: &mut Moi, sol: &Sol, voile: &mut Voile, dmg: f32, d: Vec2, shove: f32, stun: f32) {
    if v.abri { return; }
    let esp = &armes.especes[c.sp];
    let s = Arme { kind: "blunt".into(), damage: dmg, goo: Some(0xff6a1f), ..default() };
    coups::blesser(v, esp, TORSE, &Coup { s: &s, power: 1.0, v: Vec3::new(d.x, 0.0, d.y), by: None , zone: false });
    if v.dead.is_some() { return; }
    let u = d.normalize_or(Vec2::X);
    if c.hors {
        v.push = None;
        voile.rouge = 1.0;
        let k = if shove > 0.0 { shove } else { 6.0 * esp.resist.get("blunt").copied().unwrap_or(1.0) * (dmg / 30.0).min(1.0) };
        me.pousser(sol, u.x * k, u.y * k);
        if shove > 0.0 { v.stun = v.stun.max(stun); }
    } else if shove > 0.0 {
        (v.push, v.pause, v.stun) = (Some(u * shove), v.pause.max(stun), v.stun.max(stun));
    }
}

fn poser_bassin(list: &[PoolF], k: usize, t: f32, rise: f32, set: &mut HashSet<usize>, sol: &Sol, tr: &mut Transform, vis: &mut Visibility) {
    let Some(p) = list.get(k) else { return };
    let h = hauteur(p.k, t, rise);
    *vis = if h > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    if h > 0.6 && let Some(c) = sol.case(p.x, p.z) { set.insert(c); }
    *tr = Transform::from_xyz(p.x + p.jx, p.y - 0.3 + h * 0.42, p.z + p.jz).with_rotation(Quat::from_rotation_y(p.a)).with_scale(Vec3::new(p.r, 0.35, p.r));
}

// the zones' tick: the host's call, then each zone under way, dealt to every body (the walker and the bots: one machine plays them all)
#[allow(clippy::too_many_arguments)]
pub fn risques(time: Res<Time>, mut sol: ResMut<Sol>, mut me: ResMut<Moi>, risques: Option<ResMut<Risques>>, mut voile: ResMut<Voile>, armes: Res<Armes>, mut sparks: Option<ResMut<Etincelles>>,
    mut bots: Query<(&Bot, &mut Vie)>, mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>, mut pont: Query<(&PontFaible, &mut Transform), Without<Piece>>) {
    let Some(mut r) = risques else { return };
    let dt = time.delta_secs().min(0.1);
    let (now, was) = (time.elapsed_secs(), time.elapsed_secs() - time.delta_secs());
    if r.raz {
        (r.raz, r.next, r.last) = (false, FIRST, None);
        r.actifs.clear(); r.eau.clear(); sol.crue.clear(); sol.coule.clear();
        for (_, _, mut v) in &mut pieces { *v = Visibility::Hidden; }
        for (o, mut tr) in &mut pont { *tr = Transform::from_matrix(o.0); }
    }
    let essai = crate::reglages::lire::<usize>("TOHU_RISQUE"); // TOHU_RISQUE=i: zone i called at 1 s, the walker looking at it (the captures); no other call
    if let Some(i) = essai && now >= 1.0 && was < 1.0 && let Some(e) = r.zones.get(i) {
        let at = Vec3::new(e.x, sol.floor(e.x, e.z), e.z);
        crate::regles::regarder(&mut me, &sol, at, crate::reglages::lire::<f32>("TOHU_RISQUE_D").unwrap_or(e.r * 0.9)); // TOHU_RISQUE_D: from nearer
        r.lancer(i, 1);
    }
    r.next -= dt;
    if essai.is_none() && !r.suit && r.next <= 0.0 { // the host's call
        r.next = EVERY;
        let can: Vec<usize> = (0..r.zones.len()).filter(|&i| Some(i) != r.last && r.zones[i].zone.is_some() && !r.actifs.iter().any(|a| a.i == i)).collect();
        if !can.is_empty() { let i = can[((r.f() * can.len() as f32) as usize).min(can.len() - 1)]; let s = (r.f() * 1e6) as i32; r.last = Some(i); r.lancer(i, s); }
    }
    if r.actifs.is_empty() { return; }
    let corps: Vec<Corps> = bots.iter().filter(|(_, v)| v.dead.is_none()).map(|(b, _)| Corps { sp: b.sp, p: if b.hors { Vec3::new(me.x, me.y, me.z) } else { Vec3::new(b.x, b.y, b.z) }, hors: b.hors }).collect();
    let mut jaillir = |at: Vec3, hex: u32, n: usize, spread: f32| if let Some(s) = sparks.as_mut() { s.jaillir(at, hex, n, spread); };
    let mut actifs = std::mem::take(&mut r.actifs);
    for k in &mut actifs {
        k.t += dt;
        let t = k.t;
        let (name, ex, ez, er, zone) = { let e = &r.zones[k.i]; (e.name.clone(), e.x, e.z, e.r, e.zone.clone().unwrap_or_default()) };
        if t - dt < 0.0 && t >= 0.0 { crate::sons::avec(["eboulement", "avalanche", "lave", "crue", "pont"].get(k.i).copied().unwrap_or("eboulement"), Some(Vec3::new(ex, sol.floor(ex, ez), ez)), crate::sons::O { r: Some(25.0), ..default() }); }
        let spared = |sp: usize| ZONES[sp] == zone;
        let mut done = false;
        match name.as_str() {
            "Crue de lave" => {
                let mut set = HashSet::new();
                for (p, mut tr, mut vis) in &mut pieces { if let Piece::Lave(j) = *p { poser_bassin(&r.lave, j, t, 1.5, &mut set, &sol, &mut tr, &mut vis); } }
                sol.crue = set;
                done = fini(t, 1.5);
                for c in corps.iter().filter(|c| !spared(c.sp)) {
                    if sol.case(c.p.x, c.p.z).is_some_and(|q| sol.crue.contains(&q)) && (c.p.y - sol.floor(c.p.x, c.p.z)).abs() < 1.5 && let Some(mut v) = vie(&mut bots, c.sp) { v.by = None; coups::plonger(&mut v, Fond::Lave); } // caught standing in it
                }
                if !r.lave.is_empty() && !sol.crue.is_empty() && r.f() < dt * 25.0 { let j = ((r.f() * r.lave.len() as f32) as usize).min(r.lave.len() - 1); let p = r.lave[j]; if sol.case(p.x, p.z).is_some_and(|q| sol.crue.contains(&q)) { let (a, b) = (r.f(), r.f()); jaillir(Vec3::new(p.x + (a - 0.5) * 1.6, p.y + 0.15, p.z + (b - 0.5) * 1.6), 0xff7a1a, 1, 1.0); } }
                if done { sol.crue.clear(); }
            }
            "Crue du fleuve" => {
                let mut set = HashSet::new();
                for (p, mut tr, mut vis) in &mut pieces { if let Piece::Fleuve(j) = *p { poser_bassin(&r.fleuve, j, t, 1.2, &mut set, &sol, &mut tr, &mut vis); } }
                r.eau = set;
                done = fini(t, 1.2);
                if !r.eau.is_empty() {
                    for c in corps.iter().filter(|c| !spared(c.sp)) {
                        let Some(q) = sol.case(c.p.x, c.p.z) else { continue };
                        if !(r.eau.contains(&q) || r.drain.get(&q).is_some_and(|d| d.1)) || (c.p.y - sol.floor(c.p.x, c.p.z)).abs() > 1.5 { continue; }
                        let Some(pull) = r.pull(&sol, c.p.x, c.p.z) else { continue };
                        let Some(mut v) = vie(&mut bots, c.sp) else { continue };
                        (v.by, v.by_t) = (None, 0.0); // into the falls: nobody's point
                        if c.hors { me.entrainer(&sol, pull.x, pull.y, dt); } else { v.push = Some(pull); } // a bot dragged as a shove drags it, into the falls if it goes that far
                    }
                }
                if done { r.eau.clear(); }
            }
            "Éboulement" => {
                for j in 0..k.rocs.len() {
                    let u = t - k.rocs[j].at;
                    let (x, z, y) = (k.rocs[j].x, k.rocs[j].z, k.rocs[j].y);
                    if u >= 0.0 && !k.rocs[j].down { // the blow
                        k.rocs[j].down = true;
                        jaillir(Vec3::new(x, sol.floor(x, z) + 0.2, z), 0x8a6a40, 14, 4.0);
                        for c in corps.iter().filter(|c| !spared(c.sp) && (c.p.x - x).hypot(c.p.z - z) < 1.9 && (c.p.y - y).abs() < 2.5) {
                            if let Some(mut v) = vie(&mut bots, c.sp) { frappe(&mut v, c, &armes, &mut me, &sol, &mut voile, DAMAGE, Vec2::new(c.p.x - x, c.p.z - z), 6.0, 0.6); }
                        }
                    }
                }
                done = t > ROCKS + 18.0;
                for (p, mut tr, mut vis) in &mut pieces {
                    match *p {
                        Piece::Roc(j) if j < k.rocs.len() => {
                            let o = &k.rocs[j];
                            let u = t - o.at;
                            *vis = if u > -0.9 && !done { Visibility::Inherited } else { Visibility::Hidden };
                            tr.translation = Vec3::new(o.x, if o.down && u > 15.0 { o.y + 0.8 - (u - 15.0) * 1.2 } else { o.y + 0.8 + 14.0 * (-u / 0.9).clamp(0.0, 1.0).powi(2) }, o.z); // sinking back into the scree
                            if !o.down { tr.rotate_x(dt * 4.0); }
                        }
                        Piece::Ombre(j) if j < k.rocs.len() => {
                            let o = &k.rocs[j];
                            let u = t - o.at;
                            *vis = if u > -1.5 && !o.down && !done { Visibility::Inherited } else { Visibility::Hidden };
                            *tr = Transform::from_xyz(o.x, o.y + 0.06, o.z).with_scale(Vec3::splat((1.0 + u / 1.5).clamp(0.2, 1.0)));
                        }
                        _ => {}
                    }
                }
            }
            "Avalanche" => {
                let (z0, z1) = (ez - er, ez + er);
                let zf = z0 + (t / SLIDE).max(0.0) * (z1 - z0);
                if t >= 0.0 {
                    for (p, mut tr, mut vis) in &mut pieces {
                        let Piece::Bouffee(j) = *p else { continue };
                        let Some(&(x, lag, s)) = k.puffs.get(j) else { continue };
                        let z = zf - lag;
                        tr.translation = Vec3::new(x, sol.floor(x, z) + s * 0.55 + (t * 5.0 + lag * 3.0).sin() * 0.3, z);
                        tr.scale = Vec3::splat(s);
                        tr.rotate_x(dt * 3.0);
                        *vis = if t < SLIDE { Visibility::Inherited } else { Visibility::Hidden };
                    }
                    if t < SLIDE {
                        if r.f() < dt * 40.0 { let (x, lag, s) = k.puffs[((r.f() * 22.0) as usize).min(21)]; jaillir(Vec3::new(x, sol.floor(x, zf - lag) + s * 0.55 + 1.0, zf - lag), 0xffffff, 2, 3.0); }
                        for c in corps.iter().filter(|c| !spared(c.sp) && (c.p.x - ex).abs() < er && c.p.z > zf - 3.5 && c.p.z < zf + 1.2) {
                            if !k.hit.insert(c.sp) { continue; } // once each
                            if let Some(mut v) = vie(&mut bots, c.sp) { frappe(&mut v, c, &armes, &mut me, &sol, &mut voile, DAMAGE, Vec2::new(0.0, 1.0), 9.0, 1.5); } // swept along, stunned
                        }
                    }
                }
                done = t > SLIDE;
            }
            "Pont qui s'effondre" => {
                let Some((w, cells)) = r.pont.as_ref() else { k.t = f32::INFINITY; continue };
                let (wx, wz) = (w.x, w.z);
                let (mut off, mut rz) = (Vec3::ZERO, 0.0);
                if t > -5.0 && t < 0.0 { off = Vec3::new((t * 60.0).sin() * 0.04, (t * 47.0).sin() * 0.03, 0.0); } // it creaks
                if t >= 0.0 && !k.fell { // down
                    k.fell = true;
                    sol.coule.extend(cells.iter().copied());
                    for c in corps.iter() {
                        if sol.case(c.p.x, c.p.z).is_some_and(|q| cells.contains(&q)) && let Some(mut v) = vie(&mut bots, c.sp) { frappe(&mut v, c, &armes, &mut me, &sol, &mut voile, DAMAGE * 0.7, Vec2::new(c.p.x - wx, c.p.z - wz), 0.0, 0.0); }
                    }
                    for _ in 0..6 { let (a, b) = (r.f(), r.f()); jaillir(Vec3::new(wx + (a - 0.5) * 4.0, -0.6, wz + (b - 0.5) * 4.0), 0xd8f4ff, 6, 3.0); }
                }
                if k.fell && t < GONE { off.y = -(4.9 * t * t).min(2.4); rz = (t * 0.3).min(0.25); }
                if t > GONE && t < GONE + 2.0 { let a = 1.0 - (t - GONE) / 2.0; (off.y, rz) = (-2.4 * a, 0.25 * a); } // built again, out of the water
                if t >= GONE + 2.0 { sol.coule.clear(); done = true; }
                if t > -5.0 {
                    let g = Mat4::from_translation(Vec3::new(wx, 0.0, wz) + off) * Mat4::from_rotation_z(rz) * Mat4::from_translation(Vec3::new(-wx, 0.0, -wz));
                    for (o, mut tr) in &mut pont { *tr = Transform::from_matrix(if done { o.0 } else { g * o.0 }); }
                }
            }
            _ => done = true,
        }
        if done { k.t = f32::INFINITY; } // over: dropped below
    }
    if essai.is_some() && now >= 15.0 && was < 15.0 { // TOHU_RISQUE: where the zone's pieces stand, seen from where
        let v: Vec<Vec3> = pieces.iter().filter(|(_, _, v)| **v != Visibility::Hidden).map(|(_, t, _)| t.translation).collect();
        let m = v.iter().copied().sum::<Vec3>() / v.len().max(1) as f32;
        info!("risque: {} pièces visibles autour de {m:.1}, marcheur ({:.1}, {:.1}, {:.1}) sol crue {} coule {}", v.len(), me.x, me.y, me.z, sol.crue.len(), sol.coule.len());
    }
    actifs.retain(|k| k.t.is_finite());
    r.actifs = actifs;
}
fn vie<'a>(bots: &'a mut Query<(&Bot, &mut Vie)>, sp: usize) -> Option<Mut<'a, Vie>> { bots.iter_mut().find(|(b, _)| b.sp == sp).map(|(_, v)| v) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crues() {
        // a pool of step k rises in `rise` s after the step before, holds 30 s, sinks in 6 s with all the others
        assert_eq!(hauteur(1.0, 0.0, 1.5), 0.0);
        assert!((hauteur(1.0, 0.75, 1.5) - 0.5).abs() < 1e-5);
        assert_eq!(hauteur(3.0, 4.4, 1.5), 1.0 * ((4.4 - 3.0) / 1.5f32).clamp(0.0, 1.0));
        assert_eq!(hauteur(2.0, 4.5 + 30.0, 1.5), 1.0);
        assert!((hauteur(2.0, 4.5 + 33.0, 1.5) - 0.5).abs() < 1e-5);
        assert!(!fini(40.4, 1.5) && fini(40.6, 1.5));
        // the river's pull: toward the falls, a cell at a time, 4 m/s
        let sol = Sol::lire(&format!("{}/marche.json", crate::ASSETS));
        let f: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{}/dangers.json", crate::ASSETS)).unwrap()).unwrap();
        let drain: HashMap<usize, (u32, bool)> = f["risques"]["drain"].as_array().unwrap().iter().filter_map(|d| { let d: [f32; 4] = serde_json::from_value(d.clone()).unwrap(); sol.case(d[0], d[1]).map(|c| (c, (d[2] as u32, d[3] > 0.5))) }).collect();
        let r = Risques { zones: vec![], lave: vec![], fleuve: vec![], drain, pieds: vec![], pont: None, next: 0.0, last: None, actifs: vec![], eau: HashSet::new(), de: 1, raz: false, suit: false, lances: vec![] };
        let (&c, _) = r.drain.iter().filter(|(_, d)| d.0 == 3).min_by_key(|(c, _)| **c).unwrap();
        let (x, z) = sol.centre(c);
        let v = r.pull(&sol, x, z).unwrap();
        let (tx, tz) = (x + v.x / 4.0 * 2.0, z + v.y / 4.0 * 2.0); // the cell it heads to, 2 m on
        assert!((v.length() - 4.0).abs() < 1e-4 && r.drain[&sol.case(tx, tz).unwrap()].0 < 3, "{v}");
    }
}
