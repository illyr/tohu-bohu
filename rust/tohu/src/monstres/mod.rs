// Lot 3e3, the orb and the monsters (jeu/vignette.js orb, spawn, prend, loose, wake, strike, quest; jeu/monstres.js), from assets/monstres.bin (outils/exporter-monstres.mjs).
// The orb (the god's marble, dieu/) shows up round him 45 s in; walked on, it is carried over the head; its carrier dead, it drops where it fell (lost in lava or the void: back in 8 s).
// Brought into a ring its team holds, it wakes that region's monster (none awake yet) and comes back 120 s later: the monster turns on the zone where most stand,
// 5 s of warning, then a blow every 0.5 s for 3 s on everyone there but the carrier's team (16 × the carrier's power, its kind: freeze, blunt + a shove, melt, cut), scored to the carrier.
// Asleep, the giant (froid) sits hunched and the turtle (campagne) lies near their monument, the dragon (desert) and the eagle (montagne) circle 46 m over theirs;
// awake, the flyers circle the middle of the struck zone 30 m up, the heavy ones turn toward it. They are invincible and walked through (as the JS).
// shortcut: no effects (shards, dust, waves, the dragon's fireballs and the ground they leave burning 2 s), no announces nor HUD (lot 4), no sounds (3f);
// the orb a glowing ball in two bronze hoops under a fading pillar, without the JS's nebula shader; a burn's death by a dragon's blow is the carrier's species' death.
pub(crate) mod poses;

use bevy::{asset::RenderAssetUsages, camera::visibility::RenderLayers, light::{NotShadowCaster, NotShadowReceiver}, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use serde::Deserialize;
use crate::{bots::Bot, marche::{sol::Sol, Moi}, monde::{construire::{mat_nu, Lieu}, fichier::{self, Geo, Mat}, ombre::MOBILE, MondeMat}, regles::{Regles, RING_R, ZONES}, tirs::{coups::{self, Coup, Mal, Vie, TORSE}, Armes}};
use poses::Joints;

pub(crate) const FIRST: f32 = 45.0;
pub(crate) const AGAIN: f32 = 120.0;
const LOST: f32 = 8.0;
pub(crate) const WARN: f32 = 5.0;
pub(crate) const STRIKE: f32 = 3.0;
const EVERY: f32 = 0.5;
const DAMAGE: f32 = 16.0;
const PICK: f32 = 1.5;
const SHOVE: f32 = 6.0;
const STUN: f32 = 0.8;
fn middle(zone: &str) -> Vec2 { match zone { "froid" => Vec2::new(0.0, -119.0), "desert" => Vec2::new(120.0, 0.0), "montagne" => Vec2::new(-120.0, 0.0), "campagne" => Vec2::new(0.0, 119.0), _ => Vec2::ZERO } } // vignette.js MIDDLE
fn mort(kind: Mal) -> u8 { match kind { Mal::Freeze => 4, Mal::Blunt => 9, Mal::Melt => 11, _ => 6 } } // jeu/morts.js MONSTRE

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Orbe { Attend(f32), Libre, Portee(usize) } // waiting to come back (s), lying at `at`, carried by a species
pub struct Fureur { pub bete: usize, pub zone: String, pub par: usize, pub t: f32, next: f32 }
pub struct Bete { pub zone: String, pub kind: Mal, pub fly: bool, pub lair: Vec3, pub p: Vec3, pub yaw: f32, pub k: f32, pub u: f32, a: f32 }

#[derive(Resource)]
pub struct Monstres { pub orbe: Orbe, pub at: Vec3, pub u: f32, pub fureur: Option<Fureur>, pub betes: Vec<Bete>, h: u32, pub suit: bool } // suit: a guest online, the orb and the fury the host's (reseau/)

// a living body for the tick: species, feet, height, wounds
pub struct Corps<'a> { pub sp: usize, pub p: Vec3, pub height: f32, pub v: &'a mut Vie }

impl Monstres {
    pub fn nouvelle(&mut self) { (self.orbe, self.fureur) = (Orbe::Attend(FIRST), None); } // a new game: the orb back at the start, no monster awake
    fn new(betes: Vec<Bete>) -> Monstres { Monstres { orbe: Orbe::Attend(FIRST), at: Vec3::ZERO, u: 0.0, fureur: None, betes, h: 0x6d2b79f5, suit: false } }
    fn f(&mut self) -> f32 { self.h ^= self.h << 13; self.h ^= self.h >> 17; self.h ^= self.h << 5; self.h as f32 / 4294967296.0 }
    // vignette.js place: round the god, off his bed, on open paving
    fn place(&mut self, sol: &Sol) -> Vec3 {
        for r in [10.0, 10.6, 11.2] {
            let mut ks: Vec<usize> = (0..8).collect();
            for i in (1..8).rev() { let j = (self.f() * (i + 1) as f32) as usize; ks.swap(i, j.min(i)); }
            for k in ks {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let (x, z) = (a.sin() * r, a.cos() * r);
                if sol.can(x, z, sol.floor(x, z), (x, z), 1.5, false) { return Vec3::new(x, sol.floor(x, z), z); }
            }
        }
        Vec3::new(0.0, sol.floor(0.0, 12.0), 12.0)
    }
    // a guest: the host's orb (where it lies, unless carried) and fury, its monster's cry when it wakes
    pub fn suivre(&mut self, orbe: Orbe, at: Vec3, fureur: Option<(usize, String, usize, f32)>) {
        if std::mem::discriminant(&self.orbe) != std::mem::discriminant(&orbe) && !matches!(orbe, Orbe::Attend(_)) {
            info!("monstres: orbe de l'hôte {orbe:?}");
            crate::sons::joue(if orbe == Orbe::Libre { "orbe" } else { "orbe.prise" }, Some(at));
        }
        self.orbe = orbe;
        if !matches!(orbe, Orbe::Portee(_)) { self.at = at; }
        match (fureur, self.fureur.as_mut()) {
            (None, _) => self.fureur = None,
            (Some((bete, _, _, t)), Some(f)) if f.bete == bete => f.t = t.max(f.t - 0.5).min(f.t + 0.5), // kept, its clock a little nearer the host's
            (Some((bete, zone, par, t)), _) if bete < self.betes.len() => {
                crate::sons::joue(format!("monstre.{}", self.betes[bete].zone), None);
                info!("monstres: fureur de l'hôte, {} frappe {zone} par {par}", self.betes[bete].zone);
                self.fureur = Some(Fureur { bete, zone, par: par.min(7), t, next: 0.0 });
            }
            _ => {}
        }
    }
    pub fn spawn(&mut self, sol: &Sol) { self.at = self.place(sol); self.orbe = Orbe::Libre; crate::sons::joue("orbe", None); info!("monstres: l'orbe roule près du dieu ({:.1}, {:.1})", self.at.x, self.at.z); }

    // the tick: the orb (coming back, taken, carried, dropped, brought home), the monsters (waking, flying), the fury's blows
    pub fn tick(&mut self, dt: f32, ps: &mut [Corps], regles: &Regles, sol: &Sol, armes: &Armes) {
        self.u += dt;
        match self.orbe {
            _ if self.suit => if let Orbe::Portee(sp) = self.orbe && let Some(c) = ps.iter().find(|c| c.sp == sp) { self.at = c.p + Vec3::Y * (c.height + 0.5); },
            Orbe::Attend(t) => if t - dt <= 0.0 { self.spawn(sol) } else { self.orbe = Orbe::Attend(t - dt) },
            Orbe::Libre => if let Some(c) = ps.iter().find(|c| c.v.dead.is_none() && (c.p.x - self.at.x).hypot(c.p.z - self.at.z) < PICK && (c.p.y - self.at.y).abs() < 2.0) {
                self.orbe = Orbe::Portee(c.sp);
                crate::sons::joue("orbe.prise", Some(c.p)); // shortcut: placed even when the walker takes it (vignette.js oreille: at the ear), next to it anyway
                info!("monstres: l'espèce {} prend l'orbe", c.sp);
            },
            Orbe::Portee(sp) => match ps.iter().find(|c| c.sp == sp && c.v.dead.is_none()) {
                None => { // fallen, or gone: the orb drops where it was carried
                    let (x, z) = (self.at.x, self.at.z);
                    if sol.deep(x, z) || sol.zone(x, z).is_none() { self.orbe = Orbe::Attend(LOST); } else { self.at = Vec3::new(x, sol.floor(x, z), z); self.orbe = Orbe::Libre; }
                    info!("monstres: l'orbe tombe ({:?})", self.orbe);
                }
                Some(c) => {
                    self.at = c.p + Vec3::Y * (c.height + 0.5);
                    let home = regles.anneaux.iter().position(|m| m.owner.is_some_and(|o| ZONES[o] == ZONES[sp]) && (c.p.x - m.x).hypot(c.p.z - m.z) < RING_R);
                    if let Some(i) = home && self.fureur.is_none() { self.wake(&regles.anneaux[i].zone, sp, ps, sol); }
                }
            },
        }
        let mad = self.fureur.as_ref().map(|f| (f.bete, middle(&f.zone)));
        for (i, b) in self.betes.iter_mut().enumerate() {
            let aim = mad.filter(|m| m.0 == i).map(|m| m.1);
            b.u += dt;
            b.k = (b.k + if aim.is_some() { dt / 1.5 } else { -dt / 3.0 }).clamp(0.0, 1.0);
            if b.fly { // vignette.js: round its monument high up, or round the struck zone's middle 30 m over the ground, faster
                let (c, cy, r) = aim.map_or((b.lair.xz(), b.lair.y, 30.0), |m| (m, sol.floor(m.x, m.y) + 30.0, 20.0));
                b.a += dt * if aim.is_some() { 0.6 } else { 0.15 };
                let d = Vec2::new(c.x + b.a.sin() * r - b.p.x, c.y + b.a.cos() * r - b.p.z);
                b.p.x += d.x * (dt * 1.2).min(1.0);
                b.p.z += d.y * (dt * 1.2).min(1.0);
                b.p.y += (cy + b.u.sin() * 1.5 - b.p.y) * dt.min(1.0);
                if d.length() > 0.01 { b.yaw = d.x.atan2(d.y); }
            } else if let Some(m) = aim { // the heavy ones turn toward it
                let to = (m.x - b.p.x).atan2(m.y - b.p.z);
                b.yaw += (to - b.yaw).sin().atan2((to - b.yaw).cos()) * (dt * 2.0).min(1.0);
            }
        }
        let Some(fu) = self.fureur.as_mut() else { return };
        fu.t += dt;
        if fu.t >= STRIKE { self.fureur = None; return; } // six blows, 96 damage before the home bonus
        if fu.t < 0.0 { return; }
        fu.next -= dt;
        if fu.next > 0.0 { return; }
        fu.next = EVERY;
        let (zone, par, kind) = (fu.zone.clone(), fu.par, self.betes[fu.bete].kind);
        for i in 0..ps.len() {
            let c = &ps[i];
            if c.v.dead.is_some() || ZONES[c.sp] == ZONES[par] || sol.zone(c.p.x, c.p.z) != Some(zone.as_str()) { continue; } // the carrier's team spared (no friendly fire)
            let dir = Vec3::new(self.f() - 0.5, 0.0, self.f() - 0.5);
            crate::sons::avec("monstre.coup", Some(ps[i].p), crate::sons::O { r: Some(12.0), ..default() });
            frapper(&mut ps[i], kind, par, dir, armes);
        }
    }

    // vignette.js wake: the zone with most of the living but the carrier, its own if none
    fn wake(&mut self, ring_zone: &str, par: usize, ps: &[Corps], sol: &Sol) {
        let Some(bete) = self.betes.iter().position(|b| b.zone == ring_zone) else { return };
        let mut count: Vec<(&str, usize)> = vec![];
        for c in ps.iter().filter(|c| c.sp != par && c.v.dead.is_none()) {
            let Some(z) = sol.zone(c.p.x, c.p.z) else { continue };
            match count.iter_mut().find(|(n, _)| *n == z) { Some(e) => e.1 += 1, None => count.push((z, 1)) }
        }
        let zone = count.iter().rev().max_by_key(|e| e.1).map_or(ring_zone, |e| e.0).to_string(); // ties: the first counted, as the JS's stable sort
        info!("monstres: l'espèce {par} réveille le monstre de {ring_zone}, il frappe {zone} dans {WARN} s");
        crate::sons::joue(format!("monstre.{ring_zone}"), None);
        self.fureur = Some(Fureur { bete, zone, par, t: -WARN, next: 0.0 });
        self.orbe = Orbe::Attend(AGAIN);
    }
}

// vignette.js strike + blow: the monster's kind on the torso (fire on a leg), its own death; the turtle shoves and stuns
fn frapper(c: &mut Corps, kind: Mal, par: usize, dir: Vec3, armes: &Armes) {
    let s = crate::tirs::vol::Arme { kind: format!("{kind:?}").to_lowercase(), damage: DAMAGE, goo: Some(0xff6a1f), ..default() };
    let k = if kind == Mal::Melt { (4..6).find(|&k| c.v.touchable(k)).unwrap_or(TORSE) } else { TORSE };
    let vivant = c.v.dead.is_none();
    coups::blesser(c.v, &armes.especes[c.sp], k, &Coup { s: &s, power: armes.especes[par].build.power, v: dir, by: Some(par) , zone: false });
    if vivant && let Some(d) = c.v.dead.as_mut() { d.mort = mort(kind); }
    if kind == Mal::Blunt && c.v.dead.is_none() && !c.v.abri {
        let d = dir.xz().normalize_or(Vec2::X);
        (c.v.push, c.v.pause, c.v.stun) = (Some(d * SHOVE), c.v.pause.max(STUN), c.v.stun.max(STUN));
    }
    info!("monstres: l'espèce {} frappée ({kind:?}), vie {:.0}", c.sp, c.v.life);
}

// the file: monde.bin's geometries and materials, each monster's tree of nodes
#[derive(Deserialize)]
struct Tete { geometries: Vec<Geo>, materials: Vec<Mat>, monstres: Vec<MonF> }
#[derive(Deserialize)]
struct MonF { zone: String, kind: String, fly: bool, lair: [f32; 3], nodes: Vec<NoeudF>, joints: Joints }
#[derive(Deserialize)]
struct NoeudF { parent: i32, pos: [f32; 3], rot: [f32; 4], scale: [f32; 3], visible: bool, mesh: Option<MeshF> }
#[derive(Deserialize)]
struct MeshF { geo: usize, mat: usize, cast: bool }

// drawn: each monster's nodes (their rest, the joints), the orb, its hoops and its pillar
#[derive(Resource)]
struct Arbres { ents: Vec<Vec<Entity>>, rest: Vec<Vec<(Transform, bool)>>, joints: Vec<Joints> }
#[derive(Component)]
enum Bijou { Coeur, Cerceau(usize), Pilier }

pub struct MonstresPlugin;
impl Plugin for MonstresPlugin {
    fn build(&self, app: &mut App) {
        if !crate::heros::jeu_actif() { return; }
        app.add_systems(Startup, poser.after(crate::monde::charger).after(crate::marche::partir)).add_systems(Update, (tick.after(crate::tirs::Tirs), montrer.after(tick)));
    }
}

#[allow(clippy::too_many_arguments)]
fn poser(mut commands: Commands, sol: Res<Sol>, lieu: Res<Lieu>, mut me: ResMut<Moi>, mut meshes: ResMut<Assets<Mesh>>, mut mondes: ResMut<Assets<MondeMat>>, mut mats: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>) {
    let f: fichier::Fichier<Tete> = fichier::lire(&format!("{}/monstres.bin", crate::ASSETS));
    let t = &f.monde;
    let mat_of: Vec<Handle<MondeMat>> = t.materials.iter().map(|m| mondes.add(mat_nu(m, &lieu))).collect();
    let ombre = mats.add(StandardMaterial::default());
    let (mut ents, mut rest, mut joints, mut betes) = (vec![], vec![], vec![], vec![]);
    for m in &t.monstres {
        let mut es: Vec<Entity> = vec![];
        let mut rs = vec![];
        for n in &m.nodes {
            let tr = Transform { translation: Vec3::from(n.pos), rotation: Quat::from_array(n.rot), scale: Vec3::from(n.scale) };
            let vis = if n.visible { Visibility::Inherited } else { Visibility::Hidden };
            let mut e = commands.spawn((tr, vis));
            if n.parent >= 0 { e.insert(ChildOf(es[n.parent as usize])); }
            if let Some(x) = &n.mesh {
                let mt = &t.materials[x.mat];
                let mh = meshes.add(fichier::mesh(&f, &t.geometries[x.geo], None, mt.vcol, mt.flat));
                e.insert((Mesh3d(mh.clone()), MeshMaterial3d(mat_of[x.mat].clone()), NotShadowCaster)); // the static sun map is kept while nothing moves: they cast on the moving things' map
                if x.cast { e.with_children(|c| { c.spawn((Mesh3d(mh), MeshMaterial3d(ombre.clone()), RenderLayers::layer(MOBILE), NotShadowReceiver)); }); }
            }
            es.push(e.id());
            rs.push((tr, n.visible));
        }
        let kind = Mal::de(&m.kind).unwrap_or_else(|| panic!("monstres.bin : sorte {} inconnue", m.kind));
        let root = rs[0].0;
        betes.push(Bete { zone: m.zone.clone(), kind, fly: m.fly, lair: Vec3::from(m.lair), p: root.translation, yaw: root.rotation.to_euler(EulerRot::YXZ).0, k: 0.0, u: betes.len() as f32 * 2.3, a: betes.len() as f32 * 1.6 });
        ents.push(es);
        rest.push(rs);
        joints.push(m.joints.clone());
    }
    info!("monstres: {} monstres lus", betes.len());
    let mut mo = Monstres::new(betes);
    // the orb: its glowing heart, two bronze hoops, its pillar fading upward (a texture of alpha along its height)
    let coeur = mats.add(StandardMaterial { base_color: Color::linear_rgb(0.58, 0.32, 0.80), emissive: LinearRgba::rgb(1.6, 0.9, 2.2), ..default() });
    let bronze = mats.add(StandardMaterial { base_color: Srgba::hex("C29A56").unwrap().into(), metallic: 0.5, perceptual_roughness: 0.32, emissive: LinearRgba::rgb(0.05, 0.03, 0.01), ..default() });
    commands.spawn((Bijou::Coeur, Mesh3d(meshes.add(Sphere::new(0.4).mesh().uv(40, 24))), MeshMaterial3d(coeur), Transform::default(), Visibility::Hidden, NotShadowCaster));
    for (i, r) in [0.56, 0.62].into_iter().enumerate() { commands.spawn((Bijou::Cerceau(i), Mesh3d(meshes.add(Torus::new(r - 0.048, r + 0.048))), MeshMaterial3d(bronze.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster)); }
    let px: Vec<u8> = (0..64).flat_map(|k| [255, 255, 255, ((k as f32 / 63.0).powf(1.6) * 255.0) as u8]).collect(); // row 0 the top: gone; the foot strong
    let fade = images.add(Image::new(Extent3d { width: 1, height: 64, depth_or_array_layers: 1 }, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD));
    let pilier = mats.add(StandardMaterial { base_color: Color::linear_rgba(0.55, 0.36, 0.86, 0.7), base_color_texture: Some(fade), unlit: true, alpha_mode: AlphaMode::Add, double_sided: true, cull_mode: None, ..default() });
    commands.spawn((Bijou::Pilier, Mesh3d(meshes.add(Cylinder::new(0.23, 80.0).mesh().resolution(20).without_caps())), MeshMaterial3d(pilier), Transform::default(), Visibility::Hidden, NotShadowCaster, NotShadowReceiver));
    // the captures: TOHU_ORBE=1 the orb out at once and looked at; TOHU_MONSTRE=i monster i looked at from 24 m, TOHU_FUREUR=1 it wakes at once (on its own zone)
    if crate::reglages::lire::<u8>("TOHU_ORBE").is_some() { mo.spawn(&sol);
        // from its side, 6 m along its ring and 4 m up: inwards is the god, outwards the stalls and the trees
        let side = Vec3::new(mo.at.z, 0.0, -mo.at.x).normalize_or_zero() * 6.0;
        let (from, d) = (mo.at + side + Vec3::Y * 4.0, -side - Vec3::Y * 2.8);
        me.vue(&sol, from.x, from.z, (-d.x).atan2(-d.z), d.y.atan2(d.x.hypot(d.z)), Some(from.y));
    }
    if let Some(i) = crate::reglages::lire::<usize>("TOHU_MONSTRE").filter(|&i| i < mo.betes.len()) {
        let b = &mo.betes[i];
        if crate::reglages::lire::<u8>("TOHU_FUREUR").is_some() { mo.fureur = Some(Fureur { bete: i, zone: b.zone.clone(), par: ZONES.iter().position(|z| *z != b.zone).unwrap(), t: -WARN, next: 0.0 }); }
        let at = if b.fly { b.p } else { b.p + Vec3::Y * 4.0 };
        crate::regles::regarder(&mut me, &sol, at, 24.0);
    }
    commands.insert_resource(Arbres { ents, rest, joints });
    commands.insert_resource(mo);
}

// the tick on the living bodies (the walker's when it walks embodied)
fn tick(time: Res<Time>, sol: Res<Sol>, armes: Res<Armes>, regles: Res<Regles>, me: Res<Moi>, mut mo: ResMut<Monstres>, mut bots: Query<(&Bot, &mut Vie)>) {
    let dt = time.delta_secs().min(0.1);
    let fly = me.fly;
    let mut ps: Vec<Corps> = bots.iter_mut().filter(|(o, _)| !(o.hors && fly)).map(|(o, v)| Corps { sp: o.sp, p: Vec3::new(o.x, o.gy, o.z), height: o.height, v: v.into_inner() }).collect();
    mo.tick(dt, &mut ps, &regles, &sol, &armes);
}

// how they show: the monsters posed where they are, the orb turning, its pillar as wide on screen far off as at 22 m
fn montrer(me: Res<Moi>, mo: Res<Monstres>, ar: Res<Arbres>, eye: Query<&GlobalTransform, With<crate::camera::Oeil>>, mut nodes: Query<(&mut Transform, &mut Visibility), Without<Bijou>>,
    mut bijoux: Query<(&Bijou, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>)>, mut mats: ResMut<Assets<StandardMaterial>>) {
    for (i, b) in mo.betes.iter().enumerate() {
        let mut n: Vec<Transform> = ar.rest[i].iter().map(|r| r.0).collect();
        let mut vis: Vec<bool> = ar.rest[i].iter().map(|r| r.1).collect();
        let roll = poses::poser(&b.zone, b.u, b.k, &ar.joints[i], &mut n, &mut vis);
        n[0].translation = b.p;
        n[0].rotation = Quat::from_euler(EulerRot::XYZ, 0.0, b.yaw, roll);
        for (k, &e) in ar.ents[i].iter().enumerate() {
            let Ok((mut tr, mut v)) = nodes.get_mut(e) else { continue };
            if *tr != n[k] { *tr = n[k]; }
            let want = if vis[k] { Visibility::Inherited } else { Visibility::Hidden };
            if *v != want { *v = want; }
        }
    }
    let on = matches!(mo.orbe, Orbe::Libre | Orbe::Portee(_));
    let held = matches!(mo.orbe, Orbe::Portee(_));
    let mine = matches!(mo.orbe, Orbe::Portee(sp) if me.corps.is_some_and(|c| c.sp == sp)); // the walker's own pillar would stand in its eye
    let p = mo.at + Vec3::Y * if held { 0.0 } else { 1.2 + (mo.u * 2.0).sin() * 0.15 };
    let cam = eye.single().map(|g| g.translation()).unwrap_or(p);
    let d = (cam.x - p.x).hypot(cam.z - p.z);
    let u = mo.u;
    for (b, mut tr, mut v, m) in &mut bijoux {
        let show = on && !(mine && matches!(b, Bijou::Pilier));
        *v = if show { Visibility::Inherited } else { Visibility::Hidden };
        if !show { continue; }
        let s = if held { 0.8 } else { 1.0 };
        *tr = match b {
            Bijou::Coeur => Transform::from_translation(p).with_scale(Vec3::splat(s)),
            Bijou::Cerceau(i) => { // vignette.js hoopG turning on two axes, each hoop on its own
                let g = Quat::from_euler(EulerRot::XYZ, u * 0.5, u * 0.8, 0.0);
                let own = if *i == 0 { Quat::from_euler(EulerRot::XYZ, 1.2, 0.3, u * 1.3) } else { Quat::from_euler(EulerRot::XYZ, -0.4, 1.1, 0.5 - u * 0.9) };
                Transform::from_translation(p).with_rotation(g * own * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)).with_scale(Vec3::splat(s)) // Bevy's torus lies flat, three's stands
            }
            Bijou::Pilier => {
                let w = (d / 22.0).max(1.0);
                if let Some(mut x) = mats.get_mut(&m.0) { x.base_color.set_alpha(0.7 * if held { 0.6 } else { 1.0 } * ((d - 3.0) / 14.0).clamp(0.2, 1.0)); }
                Transform::from_translation(p + Vec3::Y * 42.2).with_scale(Vec3::new(w, 1.0, w))
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orbe_et_fureur() {
        let armes = Armes::lire();
        let gabs = coups::lire(&armes.especes.iter().map(|a| a.name.clone()).collect::<Vec<_>>());
        let sol = Sol::lire(&format!("{}/marche.json", crate::ASSETS));
        let mut regles = Regles::lire();
        let vie = |sp: usize| Vie::new(&gabs[sp], armes.especes[sp].build.life);
        let ring = |z: &str| regles.anneaux.iter().position(|m| m.zone == z).unwrap();
        let (froid, desert) = (ring("froid"), ring("desert"));
        let at = |i: usize, r: &Regles| Vec3::new(r.anneaux[i].x, r.anneaux[i].y, r.anneaux[i].z);
        let bete = |zone: &str, kind: Mal| Bete { zone: zone.into(), kind, fly: false, lair: Vec3::ZERO, p: Vec3::ZERO, yaw: 0.0, k: 0.0, u: 0.0, a: 0.0 };
        let mut mo = Monstres::new(vec![bete("froid", Mal::Freeze), bete("campagne", Mal::Blunt)]);
        let (mut morse, mut manchot, mut fennec, mut varan) = (vie(0), vie(1), vie(2), vie(3));
        let loin = Vec3::new(0.0, 0.0, 60.0);
        // 45 s in, the orb round the god; the walrus walks on it
        for _ in 0..451 { mo.tick(0.1, &mut [Corps { sp: 0, p: loin, height: 1.5, v: &mut morse }], &regles, &sol, &armes); }
        assert_eq!(mo.orbe, Orbe::Libre);
        assert!((9.5..11.7).contains(&mo.at.xz().length()), "près du dieu : {:?}", mo.at);
        let pied = mo.at;
        mo.tick(0.1, &mut [Corps { sp: 0, p: pied, height: 1.5, v: &mut morse }], &regles, &sol, &armes);
        assert_eq!(mo.orbe, Orbe::Portee(0));
        // into a ring its team does not hold: nothing; its team's: the giant wakes on the desert, where most stand, the orb back in 120 s
        mo.tick(0.1, &mut [Corps { sp: 0, p: at(froid, &regles), height: 1.5, v: &mut morse }], &regles, &sol, &armes);
        assert!(mo.fureur.is_none());
        regles.anneaux[froid].owner = Some(1);
        let d = at(desert, &regles);
        let mut corps = |mo: &mut Monstres, dt: f32, morse: &mut Vie, manchot: &mut Vie, fennec: &mut Vie, varan: &mut Vie, regles: &Regles| mo.tick(dt, &mut [
            Corps { sp: 0, p: at(froid, regles), height: 1.5, v: morse }, Corps { sp: 1, p: d, height: 1.0, v: manchot },
            Corps { sp: 2, p: d + Vec3::X, height: 1.0, v: fennec }, Corps { sp: 3, p: d - Vec3::X, height: 1.0, v: varan }], regles, &sol, &armes);
        corps(&mut mo, 0.1, &mut morse, &mut manchot, &mut fennec, &mut varan, &regles);
        let f = mo.fureur.as_ref().expect("réveillé");
        assert_eq!((f.bete, f.zone.as_str(), f.par, mo.orbe), (0, "desert", 0, Orbe::Attend(AGAIN)));
        // 5 s of warning untouched, then six blows: the fennec and the monitor hurt (the carrier's), the penguin a teammate spared; asleep again after 3 s
        let life = fennec.life;
        for _ in 0..49 { corps(&mut mo, 0.1, &mut morse, &mut manchot, &mut fennec, &mut varan, &regles); }
        assert_eq!(fennec.life, life, "pas avant 5 s");
        for _ in 0..32 { corps(&mut mo, 0.1, &mut morse, &mut manchot, &mut fennec, &mut varan, &regles); }
        assert!(mo.fureur.is_none() && mo.betes[0].k > 0.9);
        assert!(fennec.life < life - 40.0 && varan.life < armes.especes[3].build.life && fennec.by == Some(0), "fennec {} varan {}", fennec.life, varan.life);
        assert_eq!(manchot.life, armes.especes[1].build.life);
        // carried by one who dies: dropped where it fell
        mo.spawn(&sol);
        let pied = mo.at;
        mo.tick(0.1, &mut [Corps { sp: 2, p: pied, height: 1.0, v: &mut vie(2) }], &regles, &sol, &armes);
        assert_eq!(mo.orbe, Orbe::Portee(2));
        let mut mort = vie(2);
        mort.dead = Some(coups::Chute { t: 0.0, how: Mal::Cut, mort: 1, fond: None });
        mo.tick(0.1, &mut [Corps { sp: 2, p: pied, height: 1.0, v: &mut mort }], &regles, &sol, &armes);
        assert_eq!(mo.orbe, Orbe::Libre);
        // the turtle shoves
        let mut v = vie(2);
        frapper(&mut Corps { sp: 2, p: Vec3::ZERO, height: 1.0, v: &mut v }, Mal::Blunt, 6, Vec3::X, &armes);
        assert!(v.push.is_some_and(|p| (p.length() - SHOVE).abs() < 0.01) && v.pause >= STUN);
        // shoved over the brink: in the lava past x = 0.5, dead at once with its plunge for the rules (lot 3e4)
        let mut at = Vec2::ZERO;
        for _ in 0..30 { coups::soigner(&mut v, 1.0 / 60.0, &mut at, |q| q.x < 0.5, |q| (q.x >= 0.5).then_some(crate::marche::sol::Fond::Lave)); }
        assert!(at.x >= 0.5 && v.life == 0.0 && v.dead.is_some_and(|d| d.mort == 7 && d.fond.is_some()) && v.faits.contains(&coups::Fait::Plonge(crate::marche::sol::Fond::Lave)), "{at} {:?}", v.dead);
    }
}
