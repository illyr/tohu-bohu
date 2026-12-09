// Lot 3e2, the hearts and the boons (jeu/vignette.js hearts, boons, prendBonus, sow, traps; jeu/bonus.js the tokens), from assets/bonus.json (outils/exporter-bonus.mjs).
// A heart (3 a territory, 2 in the centre): walked on with less than full life, +40 and the burns and the ice gone (a lost limb stays lost), back 25 s later.
// A boon (2 a territory, 2 in the centre): walked through, it lasts 2 min, its colour glowing at the carrier's feet; back 60 s later, maybe another. One at a time.
// Crocs ×1.35 the damage dealt, Carapace ×0.65 taken (tirs/ voler), Plume ×1.25 the speed and the jump (bots/, marche/), Rafale ×1.8 the throws (tirs/), Points ×2 (regles/),
// Camouflage seen by the bots only within 8 m (bots/), Greffe at once: the limbs back, +20 life; Piège a jaw trap at the feet every 15 s (3 at most), armed after 1 s:
// a foe stepping in is bitten (25, pierce) and stuck 2 s, scored to the sower. Dead, the boon is gone.
// A camouflaged bot drawn whole, as the JS's: its ghost() makes only the old meshes see-through, hidden since heros.js draws the heroes (09/12).
// shortcut: no HUD line for the walker's boon (lot 4); no sounds (3f).
use bevy::{asset::RenderAssetUsages, light::NotShadowCaster, mesh::PrimitiveTopology, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use serde::Deserialize;
use std::collections::HashMap;
use crate::{bots::Bot, marche::Moi, tirs::{coups::{self, Coup, Gabarit, Vie, TORSE}, Armes, Gabs}};

pub(crate) const HEAL: f32 = 40.0;
pub(crate) const AGAIN_HEART: f32 = 25.0;
pub(crate) const LAST: f32 = 120.0;
pub(crate) const AGAIN: f32 = 60.0;
const REACH: f32 = 1.2;
pub const CAMO: f32 = 8.0;
const TRAP_EVERY: f32 = 15.0;
const TRAP_MOST: usize = 3;
const TRAP_BITE: f32 = 25.0;
const TRAP_STUN: f32 = 2.0;
const TRAP_R: f32 = 0.8;
const HEART_RING: u32 = 0xff5a6e;
const HEART_HALO: u32 = 0xff4060;

// jeu/bonus.js BOONS, in its order
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sorte { Crocs, Carapace, Plume, Rafale, Greffe, Camo, Double, Piege }
const SORTES: [Sorte; 8] = [Sorte::Crocs, Sorte::Carapace, Sorte::Plume, Sorte::Rafale, Sorte::Greffe, Sorte::Camo, Sorte::Double, Sorte::Piege];
const NOMS: [&str; 8] = ["crocs", "carapace", "plume", "rafale", "greffe", "camo", "double", "piege"];
impl Sorte {
    fn de(s: &str) -> Sorte { SORTES[NOMS.iter().position(|n| *n == s).unwrap_or_else(|| panic!("bonus.json : sorte {s} inconnue"))] }
    fn i(self) -> usize { self as usize }
    pub fn fois(self) -> f32 { match self { Sorte::Crocs => 1.35, Sorte::Carapace => 0.65, Sorte::Plume => 1.25, Sorte::Rafale => 1.8, Sorte::Double => 2.0, _ => 1.0 } }
}

// a body's boon (vignette.js b.boon): which, how long it still lasts, the next trap
#[derive(Component, Default, Clone, Copy, Debug)]
pub struct Don { pub sorte: Option<Sorte>, pub t: f32, sow: f32 }
impl Don {
    pub fn a(&self, s: Sorte) -> bool { self.sorte == Some(s) && self.t > 0.0 }
}
// its factor when d carries s, else 1 (the dead carry none: their Don is cleared)
pub fn fois(d: Option<&Don>, s: Sorte) -> f32 { if d.is_some_and(|d| d.a(s)) { s.fois() } else { 1.0 } }

#[derive(Deserialize)]
struct Fichier { kinds: Vec<String>, css: Vec<String>, hearts: Vec<[f32; 3]>, boons: Vec<DonF>, tokens: HashMap<String, Vec<PieceF>> }
#[derive(Deserialize)]
struct DonF { x: f32, y: f32, z: f32, kind: String }
#[derive(Deserialize)]
struct PieceF { pos: Vec<f32>, nor: Vec<f32>, color: [f32; 3], emissive: [f32; 3], rough: f32, metal: f32, opacity: f32 }

// a heart's or a boon's spot: gone > 0 while away (down to −1 once back, swelling in the first half second)
pub struct Spot { pub p: Vec3, pub sorte: Option<Sorte>, pub gone: f32, u: f32, vu: Option<Sorte>, n: i32 } // n: taken so many times (its next kind)
struct Piege { p: Vec3, par: usize, t: f32, rot: f32, e: Option<Entity> }

#[derive(Resource)]
pub struct Bonus { pub coeurs: Vec<Spot>, pub dons: Vec<Spot>, pieges: Vec<Piege>, partis: Vec<Entity>, h: u32, pub pris: Vec<(bool, usize, usize)> } // pris: taken here (a heart?, its spot, by), for the network

// a living body for the tick: species, feet, wounds, boon
pub struct Corps<'a> { pub sp: usize, pub p: Vec3, pub v: &'a mut Vie, pub d: &'a mut Don }

impl Bonus {
    // a new game: every heart and boon back at once, the traps gone
    pub fn nouvelle(&mut self) { for s in self.coeurs.iter_mut().chain(&mut self.dons) { s.gone = s.gone.min(0.001); } for o in self.pieges.drain(..) { self.partis.extend(o.e); } }
    fn new(hearts: &[[f32; 3]], boons: Vec<(Vec3, Sorte)>) -> Bonus {
        Bonus {
            coeurs: hearts.iter().enumerate().map(|(k, h)| Spot { p: Vec3::from(*h), sorte: None, gone: -1.0, u: k as f32 * 1.7, vu: None, n: 0 }).collect(),
            dons: boons.into_iter().enumerate().map(|(k, (p, s))| Spot { p, sorte: Some(s), gone: -1.0, u: k as f32 * 1.3, vu: Some(s), n: 0 }).collect(),
            pieges: vec![], partis: vec![], h: 0x2545f491, pris: vec![],
        }
    }
    fn f(&mut self) -> f32 { self.h ^= self.h << 13; self.h ^= self.h >> 17; self.h ^= self.h << 5; self.h as f32 / 4294967296.0 }
    // taken elsewhere online (reseau/): the spot away; a boon on that body here too (its shots, its traps), its limbs back on a Greffe
    pub fn prise(&mut self, coeur: bool, i: usize, c: Option<Corps>, armes: &Armes, gabs: &[Gabarit]) {
        let Some(s) = (if coeur { self.coeurs.get_mut(i) } else { self.dons.get_mut(i) }) else { return };
        if s.gone > 0.0 { return; }
        (s.gone, s.n) = (if coeur { AGAIN_HEART } else { AGAIN }, s.n + 1);
        crate::sons::joue(if coeur { "coeur" } else { "bonus" }, Some(s.p));
        if let (Some(mut c), Some(sorte)) = (c, s.sorte) { donner(&mut c, sorte, armes, gabs); }
    }
    // the tick: the spots back, walked on; the boons wearing off, the traps sown and stepped in. full: each species' full life; floor: where a trap lies
    pub fn tick(&mut self, dt: f32, ps: &mut [Corps], armes: &Armes, gabs: &[Gabarit], floor: impl Fn(f32, f32) -> f32) {
        let near = |s: &Spot, c: &Corps| (c.p.x - s.p.x).hypot(c.p.z - s.p.z) < REACH && (c.p.y - s.p.y).abs() < 1.5;
        for c in ps.iter_mut() { if c.v.dead.is_some() { *c.d = Don::default(); } else { c.d.t -= dt; } }
        for i in 0..self.coeurs.len() {
            let s = &mut self.coeurs[i];
            s.u += dt;
            s.gone = (s.gone - dt).max(-1.0);
            if s.gone > 0.0 { continue; }
            let Some(c) = ps.iter_mut().find(|c| c.v.dead.is_none() && !c.v.pantin && c.v.life < armes.especes[c.sp].build.life && near(s, c)) else { continue }; // a puppet's owner takes it
            let full = armes.especes[c.sp].build.life;
            c.v.life = (c.v.life + HEAL).min(full); // vignette.js soigne
            for k in 0..7 {
                if !c.v.touchable(k) { continue; }
                let b = &mut c.v.bouts[k];
                if let Some(hp) = b.hp.as_mut() { *hp = (*hp + HEAL * b.full / full).min(b.full); }
                (b.burn, b.frozen) = (0.0, 0.0);
            }
            (s.gone, s.n) = (AGAIN_HEART, s.n + 1);
            self.pris.push((true, i, c.sp));
            crate::sons::joue("coeur", Some(c.p));
            info!("bonus: cœur pris par l'espèce {}, vie {}", c.sp, c.v.life);
        }
        for i in 0..self.dons.len() {
            let was = self.dons[i].gone;
            let s = &mut self.dons[i];
            s.u += dt;
            s.gone = (s.gone - dt).max(-1.0);
            if s.gone > 0.0 { continue; }
            if was > 0.0 { s.sorte = Some(SORTES[tirage(i, s.n)]); crate::sons::joue("bonus.revient", Some(s.p)); } // back, maybe another
            let Some(c) = ps.iter_mut().find(|c| c.v.dead.is_none() && !c.v.pantin && near(s, c)) else { continue };
            let sorte = s.sorte.unwrap();
            (s.gone, s.n) = (AGAIN, s.n + 1);
            self.pris.push((false, i, c.sp));
            crate::sons::joue("bonus", Some(s.p));
            donner(c, sorte, armes, gabs);
        }
        for c in ps.iter_mut() { // vignette.js sow: a jaw trap at the carrier's feet, the oldest of its three gone
            if !c.d.a(Sorte::Piege) { continue; }
            c.d.sow -= dt;
            if c.d.sow > 0.0 { continue; }
            c.d.sow = TRAP_EVERY;
            let mine: Vec<usize> = (0..self.pieges.len()).filter(|&k| self.pieges[k].par == c.sp).collect();
            if mine.len() >= TRAP_MOST { let o = self.pieges.remove(mine[0]); self.partis.extend(o.e); }
            let rot = self.f() * 6.0;
            self.pieges.push(Piege { p: Vec3::new(c.p.x, floor(c.p.x, c.p.z), c.p.z), par: c.sp, t: 0.0, rot, e: None });
        }
        let mut k = 0;
        while k < self.pieges.len() { // armed after a second; a foe stepping in: bitten, stuck 2 s, scored to the sower
            let t = &mut self.pieges[k];
            t.t += dt;
            let (p, par) = (t.p, t.par);
            let v = (t.t >= 1.0).then(|| ps.iter_mut().find(|c| c.v.dead.is_none() && crate::regles::ZONES[c.sp] != crate::regles::ZONES[par] && (c.p.x - p.x).hypot(c.p.z - p.z) < TRAP_R && (c.p.y - p.y).abs() < 1.0)).flatten();
            let Some(c) = v else { k += 1; continue };
            let s = vol_pierce();
            coups::blesser(c.v, &armes.especes[c.sp], TORSE, &Coup { s: &s, power: armes.especes[par].build.power, v: Vec3::ZERO, by: Some(par) , zone: false });
            (c.v.pause, c.v.stun) = (c.v.pause.max(TRAP_STUN), c.v.stun.max(TRAP_STUN));
            crate::sons::joue("piege", Some(p));
            info!("bonus: l'espèce {} prise au piège de l'espèce {par}, vie {}", c.sp, c.v.life);
            let o = self.pieges.remove(k);
            self.partis.extend(o.e);
        }
    }
}
fn vol_pierce() -> crate::tirs::vol::Arme { crate::tirs::vol::Arme { kind: "pierce".into(), damage: TRAP_BITE, ..default() } } // vignette.js blow(b, "pierce", 25)

// drawn: a spot's token (over its ring, its halo facing the eye), a trap, the glow at a carrier's feet
#[derive(Component)]
struct Jeton { coeur: bool, i: usize }
#[derive(Component)]
struct Halo { coeur: bool, i: usize }
#[derive(Component)]
struct Rond { coeur: bool, i: usize }
#[derive(Component)]
struct Aura(usize);
#[derive(Resource)]
struct Modeles { pieces: Vec<Vec<(Handle<Mesh>, Handle<StandardMaterial>)>>, css: Vec<u32> } // the heart, then the eight boons

pub struct BonusPlugin;
impl Plugin for BonusPlugin {
    fn build(&self, app: &mut App) {
        if !crate::heros::jeu_actif() { return; }
        app.add_systems(Startup, poser.after(crate::marche::partir)).add_systems(Update, (armer, prendre.after(crate::tirs::Tirs), montrer.after(prendre)));
    }
}

fn hex(s: &str) -> u32 { u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap() }
fn teinte(c: u32, a: f32) -> Color { Srgba::rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8).with_alpha(a).into() }

fn poser(mut commands: Commands, sol: Res<crate::marche::sol::Sol>, mut me: ResMut<Moi>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>) {
    let path = format!("{}/bonus.json", crate::ASSETS);
    let f: Fichier = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e} (outils/exporter-bonus.mjs l'écrit)"))).unwrap();
    assert_eq!(f.kinds, NOMS, "bonus.json : les sortes ont changé");
    let pieces: Vec<Vec<(Handle<Mesh>, Handle<StandardMaterial>)>> = std::iter::once("heart").chain(NOMS).map(|k| f.tokens[k].iter().map(|p| {
        let m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p.pos.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, p.nor.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect::<Vec<_>>());
        let [r, g, b] = p.color;
        let e = p.emissive;
        let mat = StandardMaterial { // the world has no ambient light (GlobalAmbientLight::NONE): a third of its colour glows, for the JS hemisphere's
            base_color: LinearRgba::new(r, g, b, p.opacity).into(), emissive: LinearRgba::rgb(e[0] + r * 0.3, e[1] + g * 0.3, e[2] + b * 0.3),
            perceptual_roughness: p.rough, metallic: p.metal, alpha_mode: if p.opacity < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque }, ..default()
        };
        (meshes.add(m), mats.add(mat))
    }).collect()).collect();
    let css: Vec<u32> = f.css.iter().map(|c| hex(c)).collect();
    let b = Bonus::new(&f.hearts, f.boons.iter().map(|o| (Vec3::new(o.x, o.y, o.z), Sorte::de(&o.kind))).collect());
    // the halo (bonus.js glowTex): white fading out from the middle, added to what is behind
    let px: Vec<u8> = (0..64 * 64).flat_map(|k| {
        let d = (((k % 64) as f32 - 31.5).hypot((k / 64) as f32 - 31.5) / 32.0).min(1.0);
        let a = if d < 0.4 { 0.9 - d / 0.4 * 0.55 } else { 0.35 * (1.0 - (d - 0.4) / 0.6) };
        [255, 255, 255, (a * 255.0) as u8]
    }).collect();
    let halo_tex = images.add(Image::new(Extent3d { width: 64, height: 64, depth_or_array_layers: 1 }, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD));
    let quad = meshes.add(Rectangle::new(1.3, 1.3));
    let ring = meshes.add(crate::regles::anneau(0.45, 0.7, 0.0, std::f32::consts::TAU, 6));
    for (coeur, l) in [(true, &b.coeurs), (false, &b.dons)] {
        for (i, s) in l.iter().enumerate() {
            let c = s.sorte.map_or(HEART_RING, |k| css[k.i()]);
            let h = s.sorte.map_or(HEART_HALO, |k| css[k.i()]);
            commands.spawn((Jeton { coeur, i }, Transform::from_translation(s.p + Vec3::Y * 1.1), Visibility::default())).with_children(|p| {
                for (m, mat) in &pieces[piece(s.sorte)] { p.spawn((Mesh3d(m.clone()), MeshMaterial3d(mat.clone()))); }
            });
            commands.spawn((Rond { coeur, i }, Mesh3d(ring.clone()), MeshMaterial3d(mats.add(StandardMaterial { base_color: teinte(c, 0.6), unlit: true, alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, ..default() })), Transform::from_translation(s.p + Vec3::Y * 0.03), NotShadowCaster));
            commands.spawn((Halo { coeur, i }, Mesh3d(quad.clone()), MeshMaterial3d(mats.add(StandardMaterial { base_color: teinte(h, 0.7), base_color_texture: Some(halo_tex.clone()), unlit: true, alpha_mode: AlphaMode::Add, ..default() })), Transform::from_translation(s.p + Vec3::Y * 1.1), NotShadowCaster));
        }
    }
    let aura = meshes.add(crate::regles::anneau(0.55, 0.8, 0.0, std::f32::consts::TAU, 16));
    for sp in 0..8 { commands.spawn((Aura(sp), Mesh3d(aura.clone()), MeshMaterial3d(mats.add(StandardMaterial { unlit: true, alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, ..default() })), Transform::default(), Visibility::Hidden, NotShadowCaster)); }
    // TOHU_BONUS=i: 3.5 m from spot i (the hearts, then the boons), looking at it (the captures)
    if let Some(s) = crate::reglages::lire::<usize>("TOHU_BONUS").and_then(|i| b.coeurs.iter().chain(&b.dons).nth(i)) { crate::regles::regarder(&mut me, &sol, s.p + Vec3::Y * 0.8, 3.5); }
    commands.insert_resource(Modeles { pieces, css });
    commands.insert_resource(b);
}

fn piece(s: Option<Sorte>) -> usize { s.map_or(0, |k| k.i() + 1) }

// every body its boon (Don), once
// the kind back on spot i after its n-th taking: the same on every machine online
fn tirage(i: usize, n: i32) -> usize { let mut h = (i as u32).wrapping_mul(73_856_093) ^ (n as u32).wrapping_mul(19_349_663) | 1; for _ in 0..2 { h ^= h << 13; h ^= h >> 17; h ^= h << 5; } h as usize % SORTES.len() }
// a boon on a body: Greffe (vignette.js regrow) the body as built again, its life kept (+20), its boon kept; else the boon worn
fn donner(c: &mut Corps, sorte: Sorte, armes: &Armes, gabs: &[Gabarit]) {
    if sorte == Sorte::Greffe {
        let full = armes.especes[c.sp].build.life;
        let (life, n, pantin) = (c.v.life, c.v.n, c.v.pantin);
        *c.v = Vie::new(&gabs[c.sp], full);
        (c.v.life, c.v.n, c.v.pantin) = ((life + 20.0).min(full), n + 1, pantin); // its marks gone from the texture
    } else { *c.d = Don { sorte: Some(sorte), t: LAST, sow: 3.0 }; }
    crate::hud::don(c.sp, sorte as usize);
    info!("bonus: {} pris par l'espèce {}", NOMS[sorte.i()], c.sp);
}
fn armer(mut commands: Commands, bots: Query<Entity, (With<Bot>, Without<Don>)>) {
    for e in &bots { commands.entity(e).insert(Don::default()); }
}

// the tick on the living bodies (the walker's when it walks embodied), and the walker's spring (Plume)
fn prendre(time: Res<Time>, sol: Res<crate::marche::sol::Sol>, armes: Res<Armes>, gabs: Res<Gabs>, mut me: ResMut<Moi>, mut b: ResMut<Bonus>, mut bots: Query<(&Bot, &mut Vie, &mut Don)>) {
    let dt = time.delta_secs().min(0.1);
    let fly = me.fly;
    let mut l: Vec<_> = bots.iter_mut().filter(|(o, _, _)| !(o.hors && fly)).map(|(o, v, d)| (o.sp, Vec3::new(o.x, o.gy, o.z), v, d)).collect();
    let mut ps: Vec<Corps> = l.iter_mut().map(|(sp, p, v, d)| Corps { sp: *sp, p: *p, v: &mut **v, d: &mut **d }).collect();
    b.tick(dt, &mut ps, &armes, &gabs.0, |x, z| sol.floor(x, z));
    if let Some(c) = me.corps.as_mut() { c.elan = fois(ps.iter().find(|p| p.sp == c.sp).map(|p| &*p.d), Sorte::Plume); }
}

// how they show: the spots bobbing and turning (a heart beating), swelling back, a new kind's model; the halos facing the eye; the traps; the auras
fn montrer(mut commands: Commands, time: Res<Time>, me: Res<Moi>, md: Res<Modeles>, mut b: ResMut<Bonus>, bots: Query<(&Bot, &Don)>, eye: Query<&GlobalTransform, With<crate::camera::Oeil>>,
    mut jetons: Query<(Entity, &Jeton, &mut Transform, &mut Visibility), (Without<Halo>, Without<Rond>, Without<Aura>)>, mut halos: Query<(&Halo, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>), (Without<Rond>, Without<Aura>)>,
    mut ronds: Query<(&Rond, &mut Visibility, &MeshMaterial3d<StandardMaterial>), (Without<Halo>, Without<Jeton>, Without<Aura>)>, mut auras: Query<(&Aura, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>), (Without<Halo>, Without<Jeton>)>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let t = time.elapsed_secs();
    let face = eye.single().map(|g| g.compute_transform().rotation).unwrap_or_default();
    for (e, j, mut tr, mut vis) in &mut jetons {
        let s = if j.coeur { &mut b.coeurs[j.i] } else { &mut b.dons[j.i] };
        if s.gone > 0.0 { *vis = Visibility::Hidden; continue; }
        if s.vu != s.sorte && !j.coeur { // back as another: its model swapped
            s.vu = s.sorte;
            commands.entity(e).despawn_related::<Children>().with_children(|p| for (m, mat) in &md.pieces[piece(s.sorte)] { p.spawn((Mesh3d(m.clone()), MeshMaterial3d(mat.clone()))); });
        }
        *vis = Visibility::Inherited;
        let beat = if j.coeur { 1.0 + 0.08 * (s.u * 5.0).sin().max(0.0).powi(6) } else { 1.0 };
        tr.scale = Vec3::splat((-s.gone * 2.0).min(1.0) * beat);
        tr.translation = s.p + Vec3::Y * (1.1 + (s.u * 2.0).sin() * 0.12);
        tr.rotation = Quat::from_rotation_y(s.u * 1.8);
    }
    for (h, mut tr, mut vis, m) in &mut halos {
        let s = if h.coeur { &b.coeurs[h.i] } else { &b.dons[h.i] };
        *vis = if s.gone > 0.0 { Visibility::Hidden } else { Visibility::Inherited };
        (tr.translation, tr.rotation, tr.scale) = (s.p + Vec3::Y * (1.1 + (s.u * 2.0).sin() * 0.12), face, Vec3::splat((-s.gone * 2.0).min(1.0)));
        if !h.coeur && let Some(mut x) = mats.get_mut(&m.0) { x.base_color = teinte(md.css[s.sorte.unwrap().i()], 0.7); }
    }
    for (r, mut vis, m) in &mut ronds {
        let s = if r.coeur { &b.coeurs[r.i] } else { &b.dons[r.i] };
        *vis = if s.gone > 0.0 { Visibility::Hidden } else { Visibility::Inherited };
        if let Some(mut x) = mats.get_mut(&m.0) { x.base_color = teinte(s.sorte.map_or(HEART_RING, |k| md.css[k.i()]), 0.45 + (s.u * 4.0).sin() * 0.15); }
    }
    for e in std::mem::take(&mut b.partis) { commands.entity(e).despawn(); }
    for p in b.pieges.iter_mut().filter(|p| p.e.is_none()) { // flat on the ground: the token's tilt toward the eye undone
        let at = Transform::from_translation(p.p + Vec3::Y * 0.2).with_rotation(Quat::from_rotation_y(p.rot)).with_scale(Vec3::splat(1.3));
        p.e = Some(commands.spawn((at, Visibility::default())).with_children(|c| { c.spawn((Transform::from_rotation(Quat::from_rotation_x(-0.45)), Visibility::default())).with_children(|c| for (m, mat) in &md.pieces[piece(Some(Sorte::Piege))] { c.spawn((Mesh3d(m.clone()), MeshMaterial3d(mat.clone()))); }); }).id());
    }
    for (a, mut tr, mut vis, m) in &mut auras {
        let Some((o, d)) = bots.iter().find(|(o, _)| o.sp == a.0) else { continue };
        let on = d.sorte.filter(|&k| d.a(k) && !(o.hors && me.fly));
        *vis = if on.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        let Some(k) = on else { continue };
        tr.translation = Vec3::new(o.x, o.gy + 0.05, o.z);
        if let Some(mut x) = mats.get_mut(&m.0) { x.base_color = teinte(md.css[k.i()], d.t.min(1.0) * (0.5 + 0.25 * (t * 8.0).sin())); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coeurs_bonus_pieges() {
        let armes = Armes::lire();
        let gabs = coups::lire(&armes.especes.iter().map(|a| a.name.clone()).collect::<Vec<_>>());
        let full = |sp: usize| armes.especes[sp].build.life;
        let mut b = Bonus::new(&[[0.0, 0.0, 0.0]], vec![(Vec3::new(5.0, 0.0, 0.0), Sorte::Crocs), (Vec3::new(10.0, 0.0, 0.0), Sorte::Greffe)]);
        let (mut morse, mut fennec) = (Vie::new(&gabs[0], full(0)), Vie::new(&gabs[2], full(2)));
        let (mut dm, mut df) = (Don::default(), Don::default());
        let mut tick = |b: &mut Bonus, pm: Vec3, pf: Vec3, dt: f32, morse: &mut Vie, fennec: &mut Vie, dm: &mut Don, df: &mut Don| {
            b.tick(dt, &mut [Corps { sp: 0, p: pm, v: morse, d: dm }, Corps { sp: 2, p: pf, v: fennec, d: df }], &armes, &gabs, |_, _| 0.0);
        };
        let loin = Vec3::new(50.0, 0.0, 50.0);
        // full life: the heart stays; hurt, +40 and back in 25 s
        tick(&mut b, Vec3::ZERO, loin, 0.1, &mut morse, &mut fennec, &mut dm, &mut df);
        assert!(b.coeurs[0].gone < 0.0);
        morse.life -= 60.0;
        tick(&mut b, Vec3::ZERO, loin, 0.1, &mut morse, &mut fennec, &mut dm, &mut df);
        assert_eq!((morse.life, b.coeurs[0].gone), (full(0) - 20.0, AGAIN_HEART));
        // the crocs: 2 min, ×1.35
        tick(&mut b, Vec3::new(5.0, 0.0, 0.0), loin, 0.1, &mut morse, &mut fennec, &mut dm, &mut df);
        assert!(dm.a(Sorte::Crocs) && fois(Some(&dm), Sorte::Crocs) == 1.35 && fois(Some(&df), Sorte::Crocs) == 1.0);
        // the greffe: the fennec's lost leg back, +20 life
        fennec.bouts[4].gone = Some(coups::Mal::Cut);
        fennec.life = 30.0;
        tick(&mut b, loin, Vec3::new(10.0, 0.0, 0.0), 0.1, &mut morse, &mut fennec, &mut dm, &mut df);
        assert!(fennec.touchable(4) && fennec.life == 50.0 && df.sorte.is_none());
        // the trap: sown 3 s after it is taken, armed a second later, the walrus bitten and stuck; the sower scores it
        df = Don { sorte: Some(Sorte::Piege), t: LAST, sow: 3.0 };
        for _ in 0..31 { tick(&mut b, loin, Vec3::new(20.0, 0.0, 0.0), 0.1, &mut morse, &mut fennec, &mut dm, &mut df); }
        assert_eq!(b.pieges.len(), 1);
        let life = morse.life;
        tick(&mut b, Vec3::new(20.3, 0.0, 0.0), loin, 0.1, &mut morse, &mut fennec, &mut dm, &mut df);
        assert_eq!(b.pieges.len(), 1, "pas encore armé");
        for _ in 0..10 { tick(&mut b, Vec3::new(20.3, 0.0, 0.0), loin, 0.1, &mut morse, &mut fennec, &mut dm, &mut df); }
        assert!(b.pieges.is_empty() && morse.life < life && morse.pause > 1.5 && morse.by == Some(2));
        // dead: its boon gone
        morse.dead = Some(coups::Chute { t: 0.0, how: coups::Mal::Cut, mort: 1, fond: None });
        tick(&mut b, loin, loin, 0.1, &mut morse, &mut fennec, &mut dm, &mut df);
        assert!(dm.sorte.is_none());
    }
}
