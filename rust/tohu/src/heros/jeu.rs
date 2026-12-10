// Lot 3, the heroes in the game (assets/heros/jeu.json, from outils/exporter-heros.mjs PATTES=1): the walker embodied, its paws in the eye, its body handed to the walk;
// the bots (bots/) in their bodies, posed and placed from their walk each frame, with their shadows.
// TOHU_ESPECE=1–8 picks the species (especes.js's order, the JS debug's keys; 0: no body, the eye at 1.6 m), Tab the next one.
use crate::marche::sol::Fond;
use bevy::{asset::RenderAssetUsages, light::{NotShadowCaster, NotShadowReceiver}, prelude::*, render::{render_resource::{Extent3d, TextureDimension, TextureFormat}, storage::ShaderBuffer}};
use serde::Deserialize;
use std::collections::HashMap;
use super::{ames::Ame, blessures::{rangs, MAXHIT}, materiau::{Disposition, Heros, SHADERS}, morts::EDUR, Corps, Essence, pattes::{Cuisson, Pattes}, pose::Espece, Especes, Fabrique, Fige, Lay, Outils, Vue1};
use crate::{bots::Bot, marche::{Incarne, Moi}, pouvoirs::Leurre, tirs::coups::{Vie, MORT}};

// the species, each one's paws as embodied, its living pass's uniforms for them (the base their buffers start from), and for its body seen from outside
#[derive(Deserialize)]
struct Jeu { especes: Vec<Espece>, pattes: Vec<Pattes>, bases: Vec<HashMap<String, Vec<f32>>>, corps: Vec<HashMap<String, Vec<f32>>> }
#[derive(Resource)]
pub(super) struct Atelier { pattes: Vec<Pattes>, bases: Vec<HashMap<String, Vec<f32>>>, pub(super) corps: Vec<HashMap<String, Vec<f32>>>, k: usize }

pub fn actif() -> bool { crate::marche::actif() && std::path::Path::new(&format!("{}/heros/jeu.json", crate::ASSETS)).exists() }

pub fn brancher(app: &mut App) {
    app.add_systems(Startup, (ouvrir, super::poupee::poser)).add_systems(PostStartup, (|mut c: Commands| c.run_system_cached(changer), chauffer)).add_systems(Update, (tab.run_if(crate::salle::en_jeu), habiller, refroidir, suivre.after(crate::bots::avancer).after(crate::pouvoirs::mirages), bruler.after(suivre), moignons.after(suivre), super::poupee::tenir.after(suivre)));
}

fn ouvrir(mut commands: Commands, assets: Res<AssetServer>, mut a: Fabrique) {
    let path = format!("{}/heros/jeu.json", crate::ASSETS);
    let jeu: Jeu = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path} : {e}"))).unwrap_or_else(|e| panic!("{path} : {e}"));
    let lay: Disposition = serde_json::from_str(&std::fs::read_to_string(format!("{}/heros/disposition.json", crate::ASSETS)).unwrap()).unwrap();
    let _ = SHADERS.set((0..16).map(|v| assets.load(format!("heros/heros-dead{}-sp{}.wesl", v / 8, v % 8))).collect());
    let tex = |a: &mut Fabrique, w: u32, h: u32, d: u32, dim, fmt, px: &[u8]| a.images.add(Image::new_fill(Extent3d { width: w, height: h, depth_or_array_layers: d }, dim, px, fmt, RenderAssetUsages::RENDER_WORLD));
    let sm = tex(&mut a, 1, 1, 1, TextureDimension::D2, TextureFormat::Rgba32Float, &[0; 16]);
    let sdf = tex(&mut a, 1, 1, 1, TextureDimension::D3, TextureFormat::R16Float, &[0; 2]);
    let ht = Image::new_fill(Extent3d { width: MAXHIT as u32 * 3, height: 8, depth_or_array_layers: 1 }, TextureDimension::D2, &[0; 16], TextureFormat::Rgba32Float, RenderAssetUsages::default()); // no wound yet; kept on the CPU too: dessiner writes each body's row into it (RENDER_WORLD alone drops it after the first upload: no wound ever shown)
    let ht = a.images.add(ht);
    commands.insert_resource(Outils { cube: a.meshes.add(Cuboid::new(2.0, 2.0, 2.0)), sm, ht, sdf });
    commands.insert_resource(Lay(lay));
    commands.insert_resource(Fige(None));
    commands.insert_resource(Atelier { pattes: jeu.pattes, bases: jeu.bases, corps: jeu.corps, k: if crate::salle::direct() { crate::reglages::lire("TOHU_ESPECE").unwrap_or(1).min(8) } else { 0 } }); // the room: no body till « Jouer »
    commands.insert_resource(Especes(jeu.especes));
}

// a species' body for the walk: its eye and height (especes.js build), vignette.js's LEAP, the owl's glide
pub fn incarne(sp: usize, name: &str, oeil: f32, taille: f32) -> Incarne {
    Incarne { sp, oeil, taille, saut: match name { "Grenouille" => 1.35, "Lapin" => 1.2, _ => 1.0 }, plane: name == "Chouette", pace: 1.0, crouch: 1.0, hop: 0.0, roll: 0.0, cloche: false, elan: 1.0 }
}

// the walker as species k (1–8, 0: none), from elsewhere (salle/)
pub fn incarner(commands: &mut Commands, k: usize) { commands.queue(move |w: &mut World| { if let Some(mut a) = w.get_resource_mut::<Atelier>() { a.k = k; w.run_system_cached(changer).ok(); } }); }

fn tab(keys: Res<ButtonInput<KeyCode>>, mut at: ResMut<Atelier>, mut commands: Commands, s: Option<Res<bevy_replicon_iroh::IrohServer>>, c: Option<Res<bevy_replicon_iroh::IrohClient>>) {
    if s.is_some() || c.is_some() { return; } // online each body is one player's or the host's: no trying another
    if keys.just_pressed(KeyCode::Tab) { at.k = (at.k + 1) % 9; commands.run_system_cached(changer); }
}

// the walker as species k (0: none): its old paws gone with their bakes, the new ones laid, the walk told of its body
fn changer(mut commands: Commands, at: Res<Atelier>, esp: Res<Especes>, o: Res<Outils>, lay: Res<Lay>, mut a: Fabrique, mut me: ResMut<Moi>, old: Query<(Entity, &Cuisson), With<Vue1>>, windows: Query<&Window>, cam: Query<(Entity, &Projection), With<crate::camera::Oeil>>) {
    for (e, c) in &old { for x in [e, c.cam, c.ecran] { commands.entity(x).despawn(); } }
    let was = me.oeil();
    me.corps = at.k.checked_sub(1).map(|s| { let e = &esp.0[s]; incarne(s, &e.name, e.oeil, e.taille) });
    if !me.fly { me.eye += me.oeil() - was; }
    let (Some(s), Ok((eye, proj))) = (at.k.checked_sub(1), cam.single()) else { return };
    let size = windows.single().map_or(UVec2::ONE, |w| w.physical_size());
    super::pattes::incarner(&mut commands, &mut a, &o, &lay.0, &at.pattes[s], &at.bases[s], eye, proj, size);
}

// the walker's paws: an arm lost shows its stump in the eye (vignette.js sl.lost), the weapon in the right paw, the left one once the right is gone or hanging
// (vignette.js embody's holds), none with no arm left; baked again when it changes
// shortcut: a hanging arm does not dangle in the eye, and a melting or crushed arm's paw does not shrink
fn moignons(bots: Query<(&Bot, &crate::tirs::coups::Vie)>, mut vues: Query<(&mut super::Vue1, &mut Cuisson)>, mut images: ResMut<Assets<Image>>, mut affiches: ResMut<Assets<super::pattes::Affiche>>) {
    let Some((_, vie)) = bots.iter().find(|(b, _)| b.hors) else { return };
    let lost = vie.lost();
    for (mut v, mut c) in &mut vues {
        let j = v.j;
        let i = v.p.slots[j].i; // its arm: piece 2 + i
        let holds = vie.bras(2 + i) && (i == 0 || !vie.bras(2));
        if v.p.slots[j].holds != holds {
            v.p.slots[j].holds = holds;
            c.pics = super::pattes::poses(&mut images, &mut affiches, &v.p.slots[v.j], c.size);
            c.recuire();
        }
        let m = lost & (7 << (3 * (1 + i)));
        if v.moignon != m { v.moignon = m; c.recuire(); }
    }
}

// a bot's body (a fennec's fake's too): its species' living shader, its buffer from that species' pass seen from outside, its shadow's pieces
fn habiller(mut commands: Commands, at: Res<Atelier>, esp: Res<Especes>, o: Res<Outils>, lay: Res<Lay>, mut a: Fabrique, mut std_mats: ResMut<Assets<StandardMaterial>>, bots: Query<(Entity, &Bot), Without<Corps>>, faux: Query<(Entity, &Leurre), Without<Corps>>) {
    let gris = std_mats.add(StandardMaterial::default());
    for (e, (sp, t0)) in bots.iter().map(|(e, b)| (e, (b.sp, b.u))).chain(faux.iter().map(|(e, l)| (e, (l.sp, 0.0)))) {
        let mut base = vec![0u8; lay.0.size];
        for (k, x) in &at.corps[sp] { lay.0.put(&mut base, k, 0, x); }
        let u = a.buffers.add(ShaderBuffer::new(base.clone(), RenderAssetUsages::default()));
        let mats = [0, 8].map(|d| a.mats.add(Heros { u: u.clone(), sm: o.sm.clone(), ht: o.ht.clone(), sdf: o.sdf.clone(), v: (d + sp) as u8 })); // its living shader, its dying one
        commands.entity(e).insert((
            Mesh3d(o.cube.clone()),
            MeshMaterial3d(mats[0].clone()),
            Transform::default(), // round its ball, each frame
            NotShadowCaster, NotShadowReceiver,
            Corps { u, base, sp, t: t0, gait: 0.0, g: Mat4::IDENTITY, legs: [true; 2], mort: None, pieces: [Mat4::IDENTITY; 6], cache: true, plaie: super::Plaie { mats: Some(mats.clone()), ..default() } },
        ));
        let formes = super::ombres::formes(&mut a.meshes, &esp.0[sp].ombre);
        super::ombres::semer(&mut commands, e, &formes, &gris);
    }
}

// each species' shaders, living and dying, built at once (macOS builds a pipeline the frame it is first drawn: 0.1 s frozen when a species first shows, 0.4 s at its first death):
// each drawn once as a speck before the eye from the start (behind the room, not at « Jouer »: 2 s), gone once no pipeline is waiting
#[derive(Component)]
struct Chauffe(u32);
fn chauffer(mut commands: Commands, at: Res<Atelier>, o: Res<Outils>, lay: Res<Lay>, mut a: Fabrique, oeil: Query<Entity, With<crate::camera::Oeil>>) {
    let Ok(eye) = oeil.single() else { return };
    for v in 0..16u8 {
        let mut base = vec![0u8; lay.0.size];
        for (k, x) in &at.corps[v as usize % 8] { lay.0.put(&mut base, k, 0, x); }
        let u = a.buffers.add(ShaderBuffer::new(base, RenderAssetUsages::default()));
        let m = a.mats.add(Heros { u, sm: o.sm.clone(), ht: o.ht.clone(), sdf: o.sdf.clone(), v });
        commands.spawn((Mesh3d(o.cube.clone()), MeshMaterial3d(m), Transform::from_xyz(0.0, 0.0, -1.0).with_scale(Vec3::splat(1e-3)), NotShadowCaster, NotShadowReceiver, Chauffe(0), ChildOf(eye)));
    }
    // and the paws' bake: its own camera (a picture's format: other pipelines, and their blit), each species' living paws before it
    let img = a.images.add(Image::new_target_texture(16, 16, TextureFormat::Rgba8UnormSrgb, None));
    let cam = commands.spawn((Camera3d::default(), Camera { order: -9, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() }, bevy::camera::RenderTarget::Image(img.into()), bevy::core_pipeline::tonemapping::Tonemapping::AgX,
        Msaa::Off, bevy::camera::visibility::RenderLayers::layer(super::pattes::PATTE + 2), Chauffe(0), ChildOf(eye))).id();
    for v in 0..8u8 {
        let mut base = vec![0u8; lay.0.size];
        for (k, x) in &at.corps[v as usize] { lay.0.put(&mut base, k, 0, x); }
        let u = a.buffers.add(ShaderBuffer::new(base, RenderAssetUsages::default()));
        let m = a.mats.add(Heros { u, sm: o.sm.clone(), ht: o.ht.clone(), sdf: o.sdf.clone(), v });
        commands.spawn((Mesh3d(o.cube.clone()), MeshMaterial3d(m), Transform::from_xyz(0.0, 0.0, -1.0).with_scale(Vec3::splat(1e-3)), NotShadowCaster, NotShadowReceiver, bevy::camera::visibility::RenderLayers::layer(super::pattes::PATTE + 2), ChildOf(cam)));
    }
    let quad = a.affiches.add(super::pattes::Affiche { dx: Vec4::ZERO, img: a.images.add(Image::new_fill(Extent3d::default(), TextureDimension::D2, &[0; 4], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)) }); // the paws' picture over the view: 0.15 s at the count's « 1 »
    commands.spawn((Mesh3d(a.meshes.add(Rectangle::new(1.0, 1.0))), MeshMaterial3d(quad), Transform::default(), bevy::camera::visibility::NoFrustumCulling, NotShadowCaster, NotShadowReceiver, Chauffe(0)));
}
fn refroidir(mut commands: Commands, attente: Res<super::pattes::Attente>, mut q: Query<(Entity, &mut Chauffe)>) {
    for (e, mut c) in &mut q { c.0 += 1; if c.0 > 5 && !attente.0.load(std::sync::atomic::Ordering::Relaxed) { commands.entity(e).despawn(); } }
}

// each frame: where it walks, which way it faces (its foe, else its way), its pose's clock and gait
// and its wounds (tirs/coups.rs): its pieces as they leave them, those lost, its hits, its death begun (its clock then the drawing's) or over;
// the walker's body (hors): unseen from its eye, seen from behind (V), seen dead by its death cam, which waits for its surprise beat
fn suivre(esp: Res<Especes>, sol: Res<crate::marche::sol::Sol>, mut me: ResMut<Moi>, mut rnd: Option<ResMut<crate::bots::Hasard>>, mut bots: Query<(&Bot, Option<&Vie>, &mut Corps, &mut MeshMaterial3d<Heros>)>, mut faux: Query<(&Leurre, &mut Corps), Without<Bot>>) {
    for (b, vie, mut k, mut mat) in &mut bots {
        let e = &esp.0[b.sp];
        let sink = vie.and_then(|v| v.dead).and_then(|d| d.fond.map(|f| if f == Fond::Vide { 4.9 * d.t * d.t } else { (b.height + 0.3).min(d.t * 0.9) })).unwrap_or(0.0); // vignette.js mourn: down the void, or sinking in the lava or the water
        k.g = b.monde(e.s);
        k.g.w_axis.y -= sink;
        k.t = b.u;
        k.gait = b.gait;
        k.cache = b.hors && !me.derriere && vie.is_none_or(|v| v.dead.is_none());
        let Some(v) = vie else { continue };
        k.plaie.vif = Some(crate::tirs::coups::poser(&e.at, b.u, b.gait, v));
        k.plaie.lost = v.lost();
        k.plaie.vols = v.vols.iter().take(3).map(|o| (o.pc, o.monde())).collect(); // three at most, the rest unseen (heros.js)
        if k.plaie.n != v.n { k.plaie.n = v.n; k.plaie.rangs = Some(rangs(&v.hits)); k.plaie.neuf = true; }
        match (&v.dead, k.mort.is_some()) {
            (Some(c), false) => {
                let g = k.g;
                k.mort = Some(super::morts::naitre(c.mort, e, g, |x, z| sol.floor(x, z), &mut || rnd.as_mut().map_or(0.5, |r| r.f())));
            }
            (None, true) => k.mort = None,
            _ => {}
        }
        if b.hors && let (Some(d), Some(m)) = (me.mort.as_mut(), &k.mort) && d.lag != m.lag { d.lag = m.lag; }
        if let Some(m) = &k.plaie.mats && mat.0 != m[k.mort.is_some() as usize] { mat.0 = m[k.mort.is_some() as usize].clone(); } // dying: its species' dying shader
    }
    for (l, mut k) in &mut faux { // a fake: its maker as it is (its pose, its wounds, its swelling, its jump), where the fake stands; seen by its maker too
        let Ok((_, _, m, _)) = bots.get(l.by) else { continue };
        (k.g, k.t, k.gait, k.legs, k.cache) = (m.g, m.t, m.gait, m.legs, false);
        k.g.w_axis += l.off.extend(0.0);
        (k.plaie.vif, k.plaie.lost, k.plaie.rangs) = (m.plaie.vif, m.plaie.lost, m.plaie.rangs.clone());
    }
}

// vignette.js's essences: one where a body burnt away (its death still, MORT − EDUR in), one a species (a new death takes its slot), floating on once its owner is back;
// burnt, the first living hero to walk on it (within 1 m, 1.6 m up or down) picks it up: it shoots up and is gone in 0.6 s
// shortcut: its points and its sounds come with the rules (lot 3e)
fn bruler(mut commands: Commands, time: Res<Time>, at: Res<Atelier>, o: Res<Outils>, lay: Res<Lay>, me: Res<Moi>, mut a: Fabrique, mut bots: Query<(&Bot, Option<&Vie>, &mut Corps)>, mut ames: Query<(Entity, &mut Essence)>, mut prises: MessageWriter<crate::regles::Ramassee>) {
    let dt = time.delta_secs().min(0.1);
    for (b, v, mut k) in &mut bots {
        let Some(d) = v.and_then(|v| v.dead.as_ref()) else { k.plaie.ame = false; continue };
        if k.plaie.ame || d.t < MORT - EDUR || d.fond.is_some() { continue; } // thrown in: no essence (vignette.js slain)
        k.plaie.ame = true;
        for (e, s) in &ames { if s.a.sp == b.sp { commands.entity(e).despawn(); } }
        let mut base = vec![0u8; lay.0.size];
        for (key, x) in &at.corps[b.sp] { lay.0.put(&mut base, key, 0, x); }
        let u = a.buffers.add(ShaderBuffer::new(base.clone(), RenderAssetUsages::default()));
        let mat = a.mats.add(Heros { u: u.clone(), sm: o.sm.clone(), ht: o.ht.clone(), sdf: o.sdf.clone(), v: 8 + b.sp as u8 }); // its species' dying shader, no body
        commands.spawn((Mesh3d(o.cube.clone()), MeshMaterial3d(mat), Transform::default(), NotShadowCaster, NotShadowReceiver, Essence { a: Ame { sp: b.sp, p: [b.x, b.y, b.z], age: d.t - (MORT - EDUR), got: -1.0 }, u, base, jeu: true }));
        crate::sons::joue("essence.nait", Some(Vec3::new(b.x, b.y, b.z)));
    }
    let pieds: Vec<(usize, Vec3)> = bots.iter().filter(|(b, v, _)| !b.hors && v.is_none_or(|v| v.dead.is_none())).map(|(b, _, _)| (b.sp, Vec3::new(b.x, b.y, b.z))).chain(me.corps.filter(|_| me.mort.is_none()).map(|c| (c.sp, Vec3::new(me.x, me.y, me.z)))).collect();
    for (e, mut s) in &mut ames {
        if !s.jeu { continue; }
        s.a.age += dt;
        if s.a.got >= 0.0 { s.a.got += dt; if s.a.got > 0.6 { commands.entity(e).despawn(); } continue; }
        let p = Vec3::from(s.a.p);
        if s.a.age >= EDUR && let Some(&(par, _)) = pieds.iter().find(|(_, f)| (f.x - p.x).hypot(f.z - p.z) < 1.0 && (f.y - p.y).abs() < 1.6) { s.a.got = 0.0; prises.write(crate::regles::Ramassee { de: s.a.sp, par }); crate::sons::joue("essence", Some(p)); } // its points to an enemy (regles/)
    }
}
