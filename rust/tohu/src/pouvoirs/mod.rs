// Lot 3g1, the E spells (jeu/vignette.js « the funny powers »: DO, BOT_DO, ensorcele, montre, the spells' tick, the ibex's rush): the walker's key E and the bots' own,
// each species its spell on its foe for a few seconds: the walrus makes all round dance (6 m), the penguin ices the one in the crosshair (16 m), the monitor feeds it a chilli (14 m),
// the fennec splits in three (its mirage: two fakes for 6 s, a shot near one and it puffs out), the ibex charges (the first met rolled up, bouncing 3 times),
// the owl hypnotises (10 m, 70°), the frog swells (14 m), the rabbit swaps places (20 m).
// The ways out: a jump lets a second of air out, Space cracks half a second of ice, the water puts the chilli out. A bot casts at its foe when it pays (its range, in sight),
// then waits ACTS × its level's act; under a spell it is moved by it, not by its mind (bots/ skips it, tirs/ holds its throws).
// shortcut: no spell card for the one hit (lot 4), no shield (M) to stop it; the fakes not on the map (lot 4).
use bevy::prelude::*;
use crate::{bots::{Bot, Niveau}, marche::{sol::{Fond, Sol}, Moi}, tirs::{coups::{self, Coup, Vie}, etincelles::Etincelles, vol::Arme, Armes}};
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum K { Danse, Gonfle, Glacon, Piment, Boule, Hypnose, Broche } // Broche: the monitor's R (armes2/)
impl K {
    fn duree(self) -> f32 { match self { K::Gonfle => 6.0, K::Glacon | K::Hypnose => 4.0, K::Broche => 2.7, _ => 3.0 } } // vignette.js SORTS
    pub fn cale(self) -> bool { matches!(self, K::Danse | K::Glacon | K::Boule | K::Broche) } // held: no step, no throw, no action (CALE)
    fn nom(self) -> &'static str { match self { K::Danse => "danse", K::Gonfle => "gonfle", K::Glacon => "glacon", K::Piment => "piment", K::Boule => "boule", K::Hypnose => "hypnose", K::Broche => "broche" } }
}
pub const ACTS: [f32; 8] = [10.0, 10.0, 12.0, 10.0, 8.0, 10.0, 10.0, 10.0]; // seconds to wait again, by species (heros/jeu.json's order)
const GONFLE: Vec3 = Vec3::new(2.1, 1.5, 2.1); // round as a balloon: wider than tall
const NOTES: [u32; 4] = [0xff6fd0, 0xffe14a, 0x5ce05c, 0x3e8bff];

struct Hop { a: Vec3, b: Vec3, t: f32 }
pub struct Sort { pub k: K, pub t: f32, n: u8, a: f32, j: f32, hop: Option<Hop> } // n: the ball's bounces left, a: its heading (the dance's turn, the chilli's run), j: the swollen's hop clock
struct Rush { v: Vec2, t: f32 }

// on each body, the walker's too: the spell it is under, its charge, its E's wait, its ice
#[derive(Component, Default)]
pub struct Pouvoir { pub sort: Option<Sort>, rush: Option<Rush>, pub acted: f32, vu: Option<K>, glace: Option<Entity> }
impl Pouvoir {
    pub fn k(&self) -> Option<K> { self.sort.as_ref().map(|s| s.k) }
    pub fn tient(&self) -> bool { self.rush.is_some() || self.k().is_some_and(|k| k != K::Gonfle && k != K::Hypnose) } // the spell or the charge moves it, not its mind
    pub fn pret(&self) -> bool { self.acted <= 0.0 && self.sort.is_none() }
    pub fn calmer(&mut self, acted: f32) { (self.sort, self.rush, self.acted) = (None, None, acted); } // no spell on, no charge, its next in `acted` s (equilibre/'s duels)
}
// a spell laid by another domain (armes2/'s spit), facing a
pub const KS: [K; 7] = [K::Danse, K::Gonfle, K::Glacon, K::Piment, K::Boule, K::Hypnose, K::Broche]; // by their number (reseau/)
// vignette.js ensorcele: the spell k cast by the species by lands on b (j: the swollen's first hop, at random); on another machine's body, told to its owner
pub fn subir(b: &Bot, v: &mut Vie, p: &mut Pouvoir, k: K, by: usize, yaw: f32, j: f32) {
    if v.dead.is_some() || v.abri || crate::regles::ZONES[b.sp] == crate::regles::ZONES[by] { return; }
    crate::sons::joue(format!("sort.{}", k.nom()), (!b.hors).then(|| Vec3::new(b.x, b.y + 1.0, b.z)));
    let a = if b.hors { yaw + PI } else { b.face.unwrap_or(b.h) };
    p.sort = Some(Sort { k, t: k.duree(), n: 3, a, j, hop: None });
    (v.by, v.by_t) = (Some(by), 0.0); // pushed to its death while under it: the caster's
    if b.hors && k != K::Broche { crate::hud::subi(k.nom(), by, None); }
    if v.pantin { v.loin.push(coups::Loin::Sort { k: k as u8, by: by as u8 }); }
}
pub fn ensorceler(p: &mut Pouvoir, k: K, a: f32) { p.sort = Some(Sort { k, t: k.duree(), n: 3, a, j: 0.0, hop: None }); }

// the ice block (a chunk knocked about by hand, not a ball) and the spreading ring
#[derive(Resource)]
pub struct Outils { glace: Handle<Mesh>, givre: Handle<StandardMaterial>, anneau: Handle<Mesh> }
#[derive(Component)]
struct Vague { r: f32, t: f32, c: u32 }
// one of the fennec's fakes (vignette.js leurres): its maker's body drawn where it stands (heros/jeu.rs), each step its maker takes it takes, its maker's throws thrown from it, harmless (tirs/);
// off: where it stands from its maker's feet; o: its maker's place last seen; moi: the walker's
#[derive(Component)]
pub struct Leurre { pub by: Entity, pub sp: usize, pub moi: bool, pub h: f32, pub p: Vec3, pub off: Vec3, o: Vec2, t: f32 }

pub struct PouvoirsPlugin;
impl Plugin for PouvoirsPlugin {
    fn build(&self, app: &mut App) {
        if !crate::heros::jeu_actif() { return; }
        app.add_systems(Startup, outils).add_systems(Update, (doter, envouter, mirages, vagues).chain().after(crate::bots::avancer).before(crate::tirs::Tirs));
    }
}

fn outils(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let mut m = Sphere::new(1.0).mesh().ico(1).unwrap();
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
        for v in p.iter_mut() { let k = 0.85 + 0.3 * (v[0] * 7.1 + v[1] * 3.7 + v[2] * 5.3).sin().abs(); *v = v.map(|c| c * k); } // the same corner shared by its faces moves as one
    }
    m.duplicate_vertices();
    m.compute_flat_normals();
    let givre = mats.add(StandardMaterial { base_color: Srgba::hex("c4ecff").unwrap().with_alpha(0.62).into(), emissive: Srgba::hex("1e4a66").unwrap().into(), perceptual_roughness: 0.12, alpha_mode: AlphaMode::Blend, ..default() });
    let anneau = meshes.add(Annulus::new(0.8, 1.0).mesh().resolution(32).build().rotated_by(Quat::from_rotation_x(-PI / 2.0)));
    commands.insert_resource(Outils { glace: meshes.add(m), givre, anneau });
}

// every body its powers, a bot's first E a while off (vignette.js: 0–8 s), the walker's ready
fn doter(mut commands: Commands, mut sparks: ResMut<Etincelles>, bots: Query<(Entity, &Bot), Without<Pouvoir>>) {
    for (e, b) in &bots { let acted = if b.hors { 0.0 } else { sparks.f() * 8.0 }; commands.entity(e).insert(Pouvoir { acted, ..default() }); }
}

// a body as the spells see it
struct Corps { e: Entity, sp: usize, home: String, p: Vec3, h: f32, vif: bool, hors: bool }
enum Fait { Sort(Entity, K, usize), Troque(Entity, Entity), Coup(Entity, usize, Vec2), Mirage(Entity, Vec2) }

#[allow(clippy::too_many_arguments)]
pub fn envouter(mut commands: Commands, time: Res<Time>, (keys, clic, w): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>, Query<&bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>), sol: Res<Sol>, nv: Res<Niveau>, armes: Res<Armes>, o: Res<Outils>, mut me: ResMut<Moi>, mut sparks: ResMut<Etincelles>, mut bots: Query<(Entity, &mut Bot, &mut Vie, &mut Pouvoir)>) {
    let dt = time.delta_secs().min(0.1);
    let clock = time.elapsed_secs();
    let corps: Vec<Corps> = bots.iter().map(|(e, b, v, _)| Corps { e, sp: b.sp, home: b.home.clone(), p: Vec3::new(b.x, b.y, b.z), h: b.height, vif: v.dead.is_none() && !v.abri, hors: b.hors }).collect(); // a shielded walker: no spell, no hat
    let foes = |sp: usize, home: &str, at: Vec2, r: f32, cone: f32, h: f32| -> Vec<&Corps> { // vignette.js foes / foesNear: alive, not a teammate, within r and the cone round h
        corps.iter().filter(|c| c.vif && c.sp != sp && c.home != home && { let d = Vec2::new(c.p.x - at.x, c.p.z - at.y); let l = d.length(); l < r && (l < 0.5 || (d.x * h.sin() + d.y * h.cos()) / l >= cone.cos()) }).collect()
    };
    let mut faits = vec![];
    let ring = |commands: &mut Commands, p: Vec3, c: u32, r: f32| { commands.spawn((Mesh3d(o.anneau.clone()), MeshMaterial3d::<StandardMaterial>(Handle::default()), Transform::from_translation(p + Vec3::Y * 0.15).with_scale(Vec3::splat(0.5)), Vague { r, t: 0.0, c })); };
    let givre = |sparks: &mut Etincelles, a: Vec3, b: Vec3| for k in 0..14 { sparks.jaillir(a + Vec3::Y + (b - a) * (k as f32 / 13.0), 0xdff4ff, 1, 0.3); }; // a frost line to the one iced
    let nuee = |sparks: &mut Etincelles, p: Vec3, h: f32| for k in 0..40 { let (d, a) = (1.0 + sparks.f() * 9.0, h + (sparks.f() - 0.5) * 1.2); let y = p.y + sparks.f(); sparks.jaillir(Vec3::new(p.x + a.sin() * d, y, p.z + a.cos() * d), if k % 2 == 1 { 0xb07cff } else { 0xffffff }, 1, 3.0); }; // the owl's sparkling cone

    // the walker's E or right button, not the walrus' (its scope, marche/lunette.rs) (vignette.js act, DO): its body free, its wait over; an aimed one with nobody in the crosshair spends nothing (TOHU_E=1: cast as soon as it can, the captures)
    if let Some(c) = me.corps && (keys.just_pressed(KeyCode::KeyE) || crate::reglages::lire::<u8>("TOHU_E") == Some(1) || (c.sp != 0 && clic.just_pressed(MouseButton::Right) && w.single().is_ok_and(|o| o.grab_mode == bevy::window::CursorGrabMode::Locked))) && me.mort.is_none() && !me.abri && !me.fly && !me.en_vol() && let Some(moi) = corps.iter().find(|c| c.hors)
        && bots.get(moi.e).is_ok_and(|(.., p)| p.acted <= 0.0 && p.rush.is_none() && !p.k().is_some_and(K::cale)) {
        let (h, at, eye) = (me.yaw + PI, Vec2::new(me.x, me.z), Vec3::new(me.x, me.eye, me.z)); // ahead: −z turned by the yaw
        let aimed = |r: f32| foes(c.sp, &moi.home, at, r, PI, h).into_iter().filter(|b| crate::bots::vue(&sol, eye, b.p + Vec3::Y * b.h * 0.55))
            .map(|b| (b, { let d = Vec2::new(b.p.x - at.x, b.p.z - at.y); (d.x * h.sin() + d.y * h.cos()) / d.length().max(1e-6) })).filter(|(_, c)| *c > 0.2f32.cos()).max_by(|p, q| p.1.total_cmp(&q.1)).map(|t| t.0.e);
        let fait = match c.sp {
            0 => { ring(&mut commands, moi.p, 0xbfe8ff, 6.0); for b in foes(c.sp, &moi.home, at, 6.0, PI, h) { faits.push(Fait::Sort(b.e, K::Danse, c.sp)); } true }
            1 => aimed(16.0).map(|b| { givre(&mut sparks, eye - Vec3::Y, corps.iter().find(|c| c.e == b).unwrap().p); faits.push(Fait::Sort(b, K::Glacon, c.sp)); }).is_some(),
            3 => aimed(14.0).map(|b| { let q = corps.iter().find(|c| c.e == b).unwrap(); sparks.jaillir(q.p + Vec3::Y * q.h, 0xff4a10, 16, 1.2); faits.push(Fait::Sort(b, K::Piment, c.sp)); }).is_some(),
            4 => { if let Ok((.., mut p)) = bots.get_mut(moi.e) { p.rush = Some(Rush { v: Vec2::new(h.sin(), h.cos()) * 13.0, t: 0.7 }); } true } // head down 13 m/s
            5 => { nuee(&mut sparks, Vec3::new(me.x, me.eye - 0.5, me.z), h); for b in foes(c.sp, &moi.home, at, 10.0, 0.6, h) { faits.push(Fait::Sort(b.e, K::Hypnose, c.sp)); } true }
            6 => aimed(14.0).map(|b| faits.push(Fait::Sort(b, K::Gonfle, c.sp))).is_some(),
            7 => aimed(20.0).map(|b| faits.push(Fait::Troque(moi.e, b))).is_some(),
            2 => { faits.push(Fait::Mirage(moi.e, Vec2::new(h.sin(), h.cos()))); true }
            _ => false,
        };
        if fait && let Ok((.., mut p)) = bots.get_mut(moi.e) { p.acted = ACTS[c.sp]; }
    }

    // the bots' (vignette.js BOT_DO): at the foe it fights, each when it pays
    for (e, b, v, mut p) in &mut bots {
        if b.hors { p.acted = (p.acted - dt).max(0.0); continue; } // the walker's wait runs on whatever befalls it
        if v.dead.is_some() || v.pause > 0.0 || p.tient() { continue; }
        let Some(t) = b.cible else { continue };
        p.acted -= dt; // vignette.js think: its wait runs only while it fights
        if p.acted > 0.0 { continue; }
        let Some(q) = t.qui else { continue };
        let (d, to, at) = ((t.x - b.x).hypot(t.z - b.z), (t.x - b.x).atan2(t.z - b.z), Vec2::new(b.x, b.z));
        let (bp, tp) = (Vec3::new(b.x, b.y, b.z), Vec3::new(t.x, t.y, t.z));
        let fait = match b.sp {
            2 if d <= 20.0 => { faits.push(Fait::Mirage(e, Vec2::new(to.sin(), to.cos()))); true }
            0 if d <= 6.0 => { ring(&mut commands, bp, 0xbfe8ff, 6.0); for o in foes(b.sp, &b.home, at, 6.0, PI, to) { faits.push(Fait::Sort(o.e, K::Danse, b.sp)); } true }
            1 if d <= 16.0 && b.sees => { givre(&mut sparks, bp, tp); faits.push(Fait::Sort(q, K::Glacon, b.sp)); true }
            3 if d <= 14.0 && b.sees => { sparks.jaillir(tp + Vec3::Y * t.height, 0xff4a10, 16, 1.2); faits.push(Fait::Sort(q, K::Piment, b.sp)); true }
            4 if d <= 11.0 && b.sees => { p.rush = Some(Rush { v: Vec2::new(to.sin(), to.cos()) * 13.0, t: 0.7 }); true }
            5 if d <= 10.0 && b.sees => { nuee(&mut sparks, bp + Vec3::Y * b.height * 0.6, to); for o in foes(b.sp, &b.home, at, 10.0, 0.6, to) { faits.push(Fait::Sort(o.e, K::Hypnose, b.sp)); } true }
            6 if d <= 14.0 && b.sees => { faits.push(Fait::Sort(q, K::Gonfle, b.sp)); true }
            7 if (5.0..=20.0).contains(&d) && b.sees => { faits.push(Fait::Troque(e, q)); true }
            _ => false,
        };
        if fait { p.acted = ACTS[b.sp] * nv.act * (1.0 + sparks.f() * 0.5); }
    }

    // the charges under way: straight on, a wall stops a bot, the first foe met within 1.4 m struck and rolled up
    me.rush = None;
    for (_, mut b, v, mut p) in &mut bots {
        if v.dead.is_some() { p.rush = None; }
        let Some(r) = &mut p.rush else { continue };
        if b.hors { me.rush = Some(r.v); } else {
            let (x, z) = (b.x + r.v.x * dt, b.z + r.v.y * dt);
            if b.ok(&sol, x, z) { b.h = r.v.x.atan2(r.v.y); b.face = Some(b.h); let from = b.gy; b.poser(&sol, x, z, from); } else { r.t = 0.0; }
            if sparks.f() < 0.6 { sparks.jaillir(Vec3::new(b.x, sol.floor(b.x, b.z) + 0.2, b.z), 0xb89a70, 2, 2.0); }
        }
        if let Some(o) = foes(b.sp, &b.home, Vec2::new(b.x, b.z), 1.4, PI, 0.0).first() {
            faits.push(Fait::Coup(o.e, b.sp, if b.hors { r.v / 13.0 } else { Vec2::ZERO })); // the walker's knocks its way; a bot's only stuns (as the JS)
            faits.push(Fait::Sort(o.e, K::Boule, b.sp));
            r.t = 0.0;
        }
        r.t -= if b.hors { dt.min(0.05) } else { dt }; // the walker's charge runs on the walk's clock (marche/)
        if r.t <= 0.0 { p.rush = None; }
    }

    // TOHU_SORT=gonfle (danse, glacon, piment, boule, hypnose): every bot under it for good, cast by a foe (to see them, the captures)
    if let Some(k) = std::env::var("TOHU_SORT").ok().and_then(|n| [K::Danse, K::Gonfle, K::Glacon, K::Piment, K::Boule, K::Hypnose].into_iter().find(|k| k.nom() == n)) {
        for (e, b, _, p) in &bots { if !b.hors && p.sort.is_none() { faits.push(Fait::Sort(e, k, (b.sp + 2) % 8)); } }
    }
    // what was cast lands (vignette.js ensorcele, troque, blow)
    for f in faits {
        match f {
            Fait::Sort(e, k, by) => {
                let Ok((_, b, mut v, mut p)) = bots.get_mut(e) else { continue };
                subir(&b, &mut v, &mut p, k, by, me.yaw, -0.3 - sparks.f() * 0.6);
            }
            Fait::Troque(a, b) => { // the rabbit's hat: a puff, and the two swap places
                let (Some(pa), Some(pb)) = (corps.iter().find(|c| c.e == a).map(|c| c.p), corps.iter().find(|c| c.e == b && c.vif).map(|c| c.p)) else { continue };
                crate::sons::joue("sort.chapeau", Some(pa + Vec3::Y));
                for (e, to) in [(a, pb), (b, pa)] {
                    let Ok((_, mut o, mut v, _)) = bots.get_mut(e) else { continue };
                    if o.hors { me.poser(&sol, to.x, to.z, to.y); } else { o.poser(&sol, to.x, to.z, to.y); }
                    if v.pantin { v.loin.push(coups::Loin::Poser(to.to_array())); } // its owner moves it
                    sparks.jaillir(to + Vec3::Y * o.height * 0.5, 0xf4f0e6, 26, 1.8);
                    if e == b { (v.by, v.by_t) = (corps.iter().find(|c| c.e == a).map(|c| c.sp), 0.0); }
                    if e == b && o.hors && let Some(sp) = corps.iter().find(|c| c.e == a).map(|c| c.sp) { crate::hud::subi("chapeau", sp, None); }
                }
            }
            Fait::Coup(e, by, u) => { // vignette.js blow(b, "blunt", 20): on the torso, pushed its way
                let Ok((_, b, mut v, _)) = bots.get_mut(e) else { continue };
                let s = Arme { kind: "blunt".into(), damage: 20.0, ..default() };
                coups::frapper(&mut v, &armes.especes[b.sp], coups::TORSE, &Coup { s: &s, power: armes.especes[by].build.power, v: Vec3::new(u.x, 0.0, u.y), by: Some(by), zone: false });
                crate::sons::joue("touche.blunt", Some(Vec3::new(b.x, b.y + 1.0, b.z)));
                if b.hors { v.push = None; }
            }
            Fait::Mirage(e, f) => { // vignette.js mirage: two spots side by side (2.6 m, else 1.4, else its own), it takes one of the three at random, the fakes the others
                let Ok((_, mut b, v, _)) = bots.get_mut(e) else { continue };
                if v.dead.is_some() { continue; }
                let p = Vec3::new(b.x, b.gy, b.z);
                crate::sons::joue("sort.mirage", (!b.hors).then(|| p + Vec3::Y));
                let mut spots = vec![p];
                for s in [-1.0, 1.0] { if let Some(r) = [2.6, 1.4].into_iter().find(|r| b.ok(&sol, p.x + f.y * s * r, p.z - f.x * s * r)) { let (x, z) = (p.x + f.y * s * r, p.z - f.x * s * r); spots.push(Vec3::new(x, sol.ground_at(x, z, p.y), z)); } else { spots.push(p); } }
                let mine = spots.remove((sparks.f() * 3.0) as usize % 3);
                sparks.jaillir(p + Vec3::Y * b.height * 0.5, 0xf4f0e6, 26, 1.8);
                if mine != p { if b.hors { me.poser(&sol, mine.x, mine.z, p.y); } else { b.poser(&sol, mine.x, mine.z, p.y); } }
                for q in spots { commands.spawn(Leurre { by: e, sp: b.sp, moi: b.hors, h: b.height, p: q, off: q - mine, o: Vec2::new(mine.x, mine.z), t: 6.0 }); }
            }
        }
    }

    // each body under its spell (vignette.js the spells' tick and montre): its look as it comes and goes, a bot moved by it, the walker's way out
    me.sort = None;
    for (_, mut b, v, mut p) in &mut bots {
        let mort = v.dead.is_some();
        if mort { p.sort = None; if !b.hors { p.acted = 2.0 + sparks.f() * 4.0; } } // back, its first E a while off (vignette.js renew)
        if let Some(s) = &mut p.sort { s.t -= dt; if s.t <= 0.0 { p.sort = None; } }
        let k = p.k();
        if k != p.vu { // its look changes: a puff
            if !mort { sparks.jaillir(Vec3::new(b.x, b.y + b.height * 0.5, b.z), 0xf4f0e6, 26, 1.8); }
            (b.echelle, b.roule) = (if k == Some(K::Gonfle) { GONFLE } else { Vec3::ONE }, 0.0);
            if let Some(g) = p.glace { commands.entity(g).insert(Visibility::Hidden); }
            p.vu = k;
        }
        if k == Some(K::Glacon) { // its block of ice round it, drawn after it (transparent)
            let g = *p.glace.get_or_insert_with(|| commands.spawn((Mesh3d(o.glace.clone()), MeshMaterial3d(o.givre.clone()))).id());
            commands.entity(g).insert((Visibility::Visible, Transform::from_xyz(b.x, b.y + b.height * 0.36, b.z).with_scale(Vec3::new(0.4, 0.42, 0.4) * b.height)));
        }
        let Some(s) = &mut p.sort else { continue };
        let (h, top) = (b.height, Vec3::new(b.x, b.y + b.height, b.z));
        if b.hors { me.sort = Some(s.k); }
        match s.k {
            K::Danse if sparks.f() < dt * 6.0 => { let (x, z, c) = (sparks.f() - 0.5, sparks.f() - 0.5, NOTES[(sparks.f() * 4.0) as usize % 4]); sparks.jaillir(top + Vec3::new(x * 0.8, 0.2, z * 0.8), c, 1, 0.7); } // confetti
            K::Piment if sparks.f() < dt * 16.0 => { let yaw = b.face.unwrap_or(b.h); for sd in [-1.0, 1.0] { sparks.jaillir(top - Vec3::Y * h * 0.1 + Vec3::new(yaw.cos(), 0.0, -yaw.sin()) * 0.2 * h * sd, 0xa8a8a8, 1, 0.5); } } // smoke from the ears
            K::Hypnose if sparks.f() < dt * 24.0 => { let (a, o) = (clock * 9.0, if sparks.f() < 0.5 { 0.0 } else { PI }); sparks.jaillir(top + Vec3::new((a + o).cos() * 0.35, 0.1, (a + o).sin() * 0.35), if o == 0.0 { 0xb07cff } else { 0xffffff }, 1, 0.05); } // a spiral over the head
            _ => {}
        }
        if s.k == K::Boule { b.roule += dt * 11.0; } // rolled up, tumbling
        if s.k == K::Piment && (sol.wet(b.x, b.z, b.gy) || sol.fond(b.x, b.z) == Some(Fond::Eau)) { s.t = 0.0; sparks.jaillir(top - Vec3::Y * h * 0.1, 0xf4f0e6, 20, 1.5); } // in the water: put out, a puff of steam
        if b.hors { // the walker: Space cracks the ice, a jump lets the air out, the ball bounces it
            let at = Vec3::new(me.x, me.y, me.z);
            if s.k == K::Broche { me.yaw += dt * 6.0; } // turned on the spit
            if s.k == K::Glacon && keys.just_pressed(KeyCode::Space) { s.t -= 0.5; crate::sons::joue("glacon.casse", None); sparks.jaillir(at + Vec3::Y * h * 0.5, 0xdff4ff, 10, 2.0); }
            if s.k == K::Gonfle && keys.just_pressed(KeyCode::Space) && me.monte() { s.t -= 1.0; crate::sons::joue("degonfle", None); sparks.jaillir(at + Vec3::Y * h, 0xffffff, 12, 1.5); }
            if s.k == K::Boule && !me.en_vol() {
                if s.n == 0 { s.t = 0.0; }
                else if let Some(to) = (0..8).map(|_| { let (a, r) = (sparks.f() * 7.0, 2.5 + sparks.f() * 2.5); Vec2::new(me.x + a.sin() * r, me.z + a.cos() * r) }).find(|q| sol.can(q.x, q.y, me.y, (me.x, me.z), h, true)) {
                    let y = sol.ground_at(to.x, to.y, me.y); me.bondir(Vec3::new(to.x, y, to.y)); s.n -= 1;
                }
            }
            continue;
        }
        if s.k == K::Glacon { s.t -= dt * 0.5; } // a bot cracks its ice as a player taps Space
        let gy = b.gy;
        match s.k {
            K::Gonfle => { // afloat, hopping its air out: a second per landing
                s.j += dt;
                let j = s.j.max(0.0) / 0.55;
                b.y = gy + 0.45 + (clock * 3.0).sin() * 0.1 + 2.8 * j * (1.0 - j);
                if j >= 1.0 { s.j = -0.4 - sparks.f(); s.t -= 1.0; sparks.jaillir(top, 0xffffff, 12, 1.5); }
            }
            K::Hypnose => if let Some(f) = b.face { b.face = Some(f + (clock * 4.0).sin() * 1.2); }, // it looks and throws all wrong
            K::Danse => { s.a += dt * 7.0; b.face = Some(s.a); b.y = gy + (s.t * 9.0).sin().abs() * 0.3; b.u += dt * 3.0; b.gait = 1.0; }
            K::Piment => {
                let (x, z) = (b.x + s.a.sin() * 8.0 * dt, b.z + s.a.cos() * 8.0 * dt);
                if b.ok(&sol, x, z) { b.poser(&sol, x, z, gy); } else { s.a += PI * (0.6 + sparks.f() * 0.8); } // a wall: off another way, still running
                (b.h, b.face, b.gait) = (s.a, Some(s.a), 1.0);
                b.u += dt * 4.0;
            }
            K::Boule => {
                if s.hop.is_none() && s.n > 0 {
                    for _ in 0..8 { let (a, r) = (sparks.f() * 7.0, 2.5 + sparks.f() * 2.5); let (x, z) = (b.x + a.sin() * r, b.z + a.cos() * r); if b.ok(&sol, x, z) { s.hop = Some(Hop { a: Vec3::new(b.x, gy, b.z), b: Vec3::new(x, sol.ground_at(x, z, gy), z), t: 0.0 }); s.n -= 1; break; } }
                }
                if let Some(hp) = &mut s.hop {
                    hp.t = (hp.t + dt / 0.8).min(1.0);
                    let q = hp.a.lerp(hp.b, hp.t);
                    (b.x, b.z, b.gy) = (q.x, q.z, q.y);
                    b.y = q.y + 8.0 * hp.t * (1.0 - hp.t);
                    if hp.t == 1.0 { s.hop = None; sparks.jaillir(Vec3::new(b.x, b.gy + 0.2, b.z), 0xb8a888, 8, 1.0); }
                } else if s.n == 0 { s.t = 0.0; }
            }
            K::Glacon => b.y = gy,
            K::Broche => { s.a += dt * 6.0; (b.face, b.y) = (Some(s.a), gy); }
        }
    }
}

// the fakes: each step its maker takes, they take (a wall stops them); gone in a puff after 6 s, with their maker's death, or a real shot within 0.8 m of one
pub fn mirages(mut commands: Commands, time: Res<Time>, sol: Res<Sol>, mut sparks: ResMut<Etincelles>, bots: Query<(&Bot, &Vie)>, tirs: Query<&crate::tirs::Vole>, mut faux: Query<(Entity, &mut Leurre)>) {
    for (e, mut l) in &mut faux {
        l.t -= time.delta_secs().min(0.1);
        let pres = |q: Vec3| (q.x - l.p.x).hypot(q.z - l.p.z) < 0.8 && q.y > l.p.y - 0.2 && q.y < l.p.y + l.h + 0.2;
        let Some((b, _)) = bots.get(l.by).ok().filter(|(_, v)| v.dead.is_none() && l.t > 0.0 && !tirs.iter().any(|v| !v.0.leurre && pres(v.0.p))) else {
            sparks.jaillir(l.p + Vec3::Y * l.h * 0.5, 0xf4f0e6, 26, 1.8);
            commands.entity(e).despawn();
            continue;
        };
        let (x, z) = (l.p.x + b.x - l.o.x, l.p.z + b.z - l.o.y);
        if (x, z) != (l.p.x, l.p.z) && !sol.deep(x, z) && sol.can(x, z, l.p.y, (l.p.x, l.p.z), l.h, false) { l.p = Vec3::new(x, sol.ground_at(x, z, l.p.y), z); }
        l.o = Vec2::new(b.x, b.z);
        l.off = l.p - Vec3::new(b.x, b.gy, b.z);
    }
}

// the rings spread over the ground in half a second, fading
fn vagues(mut commands: Commands, time: Res<Time>, mut mats: ResMut<Assets<StandardMaterial>>, mut l: Query<(Entity, &mut Vague, &mut Transform, &mut MeshMaterial3d<StandardMaterial>)>) {
    for (e, mut w, mut tr, mut m) in &mut l {
        if w.t == 0.0 { let c = w.c; m.0 = mats.add(StandardMaterial { base_color: Srgba::rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8).into(), unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() }); }
        w.t += time.delta_secs();
        if w.t >= 0.5 { mats.remove(&m.0); commands.entity(e).despawn(); continue; }
        tr.scale = Vec3::splat(0.5 + w.r * w.t / 0.5);
        if let Some(mut mt) = mats.get_mut(&m.0) { mt.base_color.set_alpha(1.0 - w.t / 0.5); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // vignette.js's SORTS, CALE and ACTS read back: the same spells, the same waits
    #[test]
    fn sorts_comme_le_js() {
        let js = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/js/vignette.js")).unwrap();
        let ligne = |k: &str| js.lines().find(|l| l.starts_with(k)).unwrap_or_else(|| panic!("{k} absent")).to_string();
        let (sorts, cale, acts) = (ligne("const SORTS = {"), ligne("const CALE = new Set(["), ligne("const ACTS = {"));
        for k in [K::Danse, K::Gonfle, K::Glacon, K::Piment, K::Boule, K::Hypnose] {
            assert!(sorts.contains(&format!("{}: {}", k.nom(), k.duree())), "{k:?}");
            assert_eq!(cale.contains(&format!("\"{}\"", k.nom())), k.cale(), "{k:?}");
        }
        for (sp, n) in crate::regles::ESPECES.iter().enumerate() { assert!(acts.contains(&format!("{n}: {}", ACTS[sp])), "{n}"); }
    }
}
