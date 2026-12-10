// Lot 3d1, the shots (jeu/vignette.js fire, throws, volley, vol): the walker throws its species' weapon (F held, or the left button with the mouse caught),
// as fast as the weapon comes back, at what the cross is on; the bots throw at their foe in sight within 30 m (their level, bots::Niveau: slower, off);
// each shot flies (vol.rs) and is drawn with its weapon's model (assets/tirs.json, outils/exporter-tirs.mjs).
// Lot 3d2: a shot meets the limbs of the bots not on its thrower's team (coups.rs) and wounds them; down, a bot dies its death 6.5 s, then is back whole where it was born.
// Lot 3d3: what is cut off flies (coups.rs Vol, heros/ draws it), the sparks and the blood (etincelles.rs), the ice chunks and the puddles (debris.rs).
// Lot 3d2b: the walker's body (its species' bot, bots/ moves it with the walk) is hurt by the bots' shots as theirs: red at the screen's edge (voile.rs), thrown back by a blunt one,
// slowed, crawling, hopping, dying under its death cam (marche/), back whole where its species was born.
// The walrus' scope in marche/lunette.rs; a lob's landing ring here (atterrir).
// shortcut: no sound nor throwing paw yet; no boon, no shield; a shot stopped in a body hides (its mark stays); the paws in the eye show no wound yet.
pub mod coups;
pub mod debris;
pub mod etincelles;
pub mod vol;
pub mod voile;

use bevy::{mesh::{Indices, PrimitiveTopology}, asset::RenderAssetUsages, prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};
/// the skull's click (pages/coin.rs): a suicide at the next frame, as K
pub static SUICIDE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
use serde::Deserialize;
use crate::marche::sol::Fond;
use crate::{bonus::{fois, Don, Sorte}, bots::{Bot, Hasard}, heros::pose::{pose, At}, marche::{sol::Sol, Moi}};
use coups::{Coup, Gabarit, Vie};
use vol::{Arme, Fin, Tir};

// each species' limbs as shots meet them, in heros/jeu.json's order
#[derive(Resource)]
pub struct Gabs(pub Vec<Gabarit>);

#[derive(Deserialize, Clone)]
pub struct Build { pub name: String, pub life: f32, pub power: f32, pub rate: f32 }
#[derive(Deserialize)]
struct Piece { p: Vec<f32>, c: [f32; 3], e: [f32; 3], unlit: bool }
// the shots' systems, hits and healing (regles/ counts after them)
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tirs;

// a species' weapon: its shot, build, its model in the world's metres (size), where the walker's throw leaves the eye; from heros/jeu.json its height, scale, joints
#[derive(Deserialize)]
pub struct ArmeEsp { pub name: String, pub shot: Arme, pub build: Build, #[serde(default)] pub resist: std::collections::HashMap<String, f32>, size: f32, model: Vec<Piece>, pub grip: [f32; 3], #[serde(skip)] pub taille: f32, #[serde(skip)] s: f32, #[serde(skip)] at: Option<At>, #[serde(skip)] home: String, #[serde(skip)] pub torso_w: f32 }
#[derive(Resource, Deserialize)]
pub struct Armes { pub especes: Vec<ArmeEsp>, disc: Arme }
impl Armes {
    pub fn lire() -> Armes {
        #[derive(Deserialize)]
        struct Esp { name: String, home: String, taille: f32, s: f32, torso_w: f32, at: At }
        #[derive(Deserialize)]
        struct Jeu { especes: Vec<Esp> }
        let mut a: Armes = serde_json::from_str(&std::fs::read_to_string(format!("{}/tirs.json", crate::ASSETS)).unwrap()).unwrap();
        let jeu: Jeu = serde_json::from_str(&std::fs::read_to_string(format!("{}/heros/jeu.json", crate::ASSETS)).unwrap()).unwrap();
        let mut tous = std::mem::take(&mut a.especes);
        a.especes = jeu.especes.into_iter().map(|j| { // in heros/jeu.json's order, as the bots and the walker count them
            let k = tous.iter().position(|e| e.name == j.name).unwrap_or_else(|| panic!("tirs.json : pas de {}", j.name));
            let mut e = tous.swap_remove(k);
            (e.taille, e.s, e.at, e.home, e.torso_w) = (j.taille, j.s, Some(j.at), j.home, j.torso_w);
            e
        }).collect();
        a
    }
}

// what each weapon looks like: its pieces (the disc: a thin cylinder), its scale
#[derive(Resource)]
pub(crate) struct Modeles(Vec<(Vec<(Handle<Mesh>, Handle<StandardMaterial>)>, f32)>);

// the walker's hand: the weapon back in it (ready, out of plein), boomerangs out (away)
#[derive(Resource, Default)]
pub struct Main { pub ready: f32, pub plein: f32, pub away: u32, clic: bool }

#[derive(Component)]
pub struct Vole(pub Tir);

pub struct TirsPlugin;
impl Plugin for TirsPlugin {
    fn build(&self, app: &mut App) {
        if !crate::heros::jeu_actif() { return; }
        let armes = Armes::lire();
        let gabs = Gabs(coups::lire(&armes.especes.iter().map(|a| a.name.clone()).collect::<Vec<_>>()));
        bevy::asset::embedded_asset!(app, "etincelles.wesl");
        bevy::asset::embedded_asset!(app, "voile.wesl");
        app.add_plugins((MaterialPlugin::<etincelles::Etincelle>::default(), MaterialPlugin::<voile::VoileMat>::default()));
        app.insert_resource(armes).insert_resource(gabs).init_resource::<Main>().add_systems(Startup, (modeler, etincelles::semer, debris::preparer, voile::poser))
            .add_systems(Update, (gachette.before(crate::marche::souris), armer, (tirer, atterrir, salves, voler, soigner, etincelles::animer, debris::animer, voile::animer).chain().in_set(Tirs).after(armer).after(crate::marche::marcher).after(crate::bots::avancer)));
    }
}

fn modeler(mut commands: Commands, armes: Res<Armes>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let mut m: Vec<_> = armes.especes.iter().map(|a| (a.model.iter().map(|p| {
        let pos: Vec<[f32; 3]> = p.p.chunks(3).map(|v| [v[0], v[1], v[2]]).collect();
        let n: Vec<[f32; 3]> = pos.chunks(3).flat_map(|t| { let n = (Vec3::from(t[1]) - Vec3::from(t[0])).cross(Vec3::from(t[2]) - Vec3::from(t[0])).normalize_or_zero().to_array(); [n; 3] }).collect(); // flat, as the kit's
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos.clone()).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n).with_inserted_indices(Indices::U32((0..pos.len() as u32).collect()));
        (meshes.add(mesh), mats.add(StandardMaterial { base_color: Color::linear_rgb(p.c[0], p.c[1], p.c[2]), emissive: LinearRgba::rgb(p.e[0], p.e[1], p.e[2]), unlit: p.unlit, perceptual_roughness: 0.8, ..default() }))
    }).collect(), a.size)).collect();
    let disc = (meshes.add(Cylinder::new(0.32, 0.06)), mats.add(StandardMaterial { base_color: Srgba::hex("7FFFE0").unwrap().into(), emissive: Srgba::hex("3fbfa0").unwrap().into(), ..default() }));
    m.push((vec![disc], 1.0)); // the last: the bodiless walker's disc
    commands.insert_resource(Modeles(m));
}

// the left button pressed with the mouse already caught (the click that catches it throws nothing), F held; TOHU_TIRE=1: held for good (the captures), =2: and the eye on the nearest foe, dead or alive (to watch the wounds and the deaths)
fn gachette(w: Query<&CursorOptions, With<PrimaryWindow>>, clic: Res<ButtonInput<MouseButton>>, mut main: ResMut<Main>, mut me: ResMut<Moi>, bots: Query<(&Bot, &Vie)>) {
    match crate::reglages::lire::<u8>("TOHU_TIRE") {
        Some(1) => { main.clic = true; return; }
        Some(2) => {
            main.clic = true;
            if me.mort.is_some() { return; } // its death cam's
            let eye = Vec3::new(me.x, me.eye, me.z);
            let moi = me.corps.map(|c| crate::regles::ZONES[c.sp]);
            if let Some(d) = bots.iter().filter(|(b, _)| !b.hors && Some(crate::regles::ZONES[b.sp]) != moi).map(|(b, _)| Vec3::new(b.x, b.y + b.height * 0.5, b.z) - eye).min_by(|p, q| p.length_squared().total_cmp(&q.length_squared())) {
                (me.yaw, me.pitch) = ((-d.x).atan2(-d.z), d.y.atan2(d.x.hypot(d.z)));
            }
            return;
        }
        _ => {}
    }
    let pris = w.single().is_ok_and(|c| c.grab_mode == CursorGrabMode::Locked);
    if clic.just_pressed(MouseButton::Left) && pris { main.clic = true; }
    if clic.just_released(MouseButton::Left) || !pris { main.clic = false; }
}

// its fakes' too, from where they stand (vignette.js feinte)
pub(crate) fn lance(commands: &mut Commands, md: &Modeles, sp: Option<usize>, from: Option<Entity>, p: Vec3, vs: Vec<Vec3>, faux: impl Iterator<Item = Vec3>) {
    let (pieces, size) = &md.0[sp.unwrap_or(md.0.len() - 1)];
    for (off, v) in std::iter::once(Vec3::NAN).chain(faux).flat_map(|o| vs.iter().map(move |v| (o, *v))) {
        let leurre = !off.is_nan();
        let p = if leurre { p + off } else { p };
        commands.spawn((Vole(Tir { leurre, ..Tir::new(sp, from, p, v) }), Transform::from_translation(p).with_scale(Vec3::splat(*size)), Visibility::Visible))
            .with_children(|c| for (m, mat) in pieces { c.spawn((Mesh3d(m.clone()), MeshMaterial3d(mat.clone()))); });
    }
}

// vignette.js fire: the walker throws when its weapon is back in hand, at most 3 boomerangs out
fn tirer(mut commands: Commands, time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, sol: Res<Sol>, me: Res<Moi>, armes: Res<Armes>, gabs: Res<Gabs>, md: Res<Modeles>, mut main: ResMut<Main>, bots: Query<(&Bot, &Vie)>, dons: Query<(&Bot, &Don)>, faux: Query<&crate::pouvoirs::Leurre>) {
    main.ready = (main.ready - time.delta_secs().min(0.1)).max(0.0);
    if me.mort.is_some() || !(main.clic || keys.pressed(KeyCode::KeyF)) || main.ready > 0.0 || main.away >= 3 || me.abri || me.sort.is_some_and(|k| k.cale()) { return; } // held by a spell: no throw
    let sp = me.corps.map(|c| c.sp);
    let (s, rate) = sp.map_or((&armes.disc, 1.0), |k| (&armes.especes[k].shot, armes.especes[k].build.rate));
    if bots.iter().any(|(b, v)| b.hors && !v.arme(s.mouth)) { return; } // no arm left: no weapon (as the bots)
    main.ready = s.every / rate / fois(dons.iter().find(|(b, _)| b.hors).map(|o| o.1), Sorte::Rafale);
    main.plein = main.ready;
    let (p, vs) = jet(&sol, &me, &armes, &gabs, &bots, s);
    if s.back { main.away += vs.len() as u32; }
    crate::sons::joue(sp.map_or("tir".into(), |k| format!("tir.{}", crate::regles::ESPECES[k])), None);
    lance(&mut commands, &md, sp, None, p, vs, faux.iter().filter(|l| l.moi).map(|l| l.off));
}

// vignette.js throws: the walker's throw of s from its hand (or mouth, or eye) at what the cross is on
fn jet(sol: &Sol, me: &Moi, armes: &Armes, gabs: &Gabs, bots: &Query<(&Bot, &Vie)>, s: &Arme) -> (Vec3, Vec<Vec3>) {
    let sp = me.corps.map(|c| c.sp);
    let eye = Vec3::new(me.x, me.eye, me.z);
    let q = Quat::from_euler(EulerRot::YXZ, me.yaw, me.pitch, 0.0);
    let (o, dir, t0) = me.rayon(); // seen from behind: the camera's ray, from the walker on
    let mut c = vol::viser(sol, o, dir, t0);
    let team = sp.map(|k| armes.especes[k].home.as_str());
    for (b, v) in bots { // vignette.js target: the nearest foe's limb on the cross's ray, before the wall
        let mid = Vec3::new(b.x, b.y + b.height / 2.0, b.z) - o;
        if b.hors || v.dead.is_some() || team == Some(armes.especes[b.sp].home.as_str()) || (mid - dir * mid.dot(dir)).length_squared() > (b.height + 0.5).powi(2) { continue; }
        if let Some((_, t)) = coups::rayon(&gabs.0[b.sp], &membres(armes, gabs, b, v), o + dir * t0, dir, c.t - t0) { c.t = t0 + t; c.point = o + dir * c.t; }
    }
    let hand = sp.filter(|_| !s.mouth).map(|k| eye + q * Vec3::from(armes.especes[k].grip));
    vol::lancer(s, eye, me.yaw, o, dir, hand, sp.map(|k| armes.especes[k].taille), &c)
}

#[derive(Component)]
struct Point;
// vignette.js landing: a lobbed shot flown ahead as it would be thrown, 120 steps a second, to where it stops (a wall, the ground, a body); a ring in its burst's colour there.
// shortcut: the gusts left out (as the JS); a body met is any living one standing within 0.5 m of the step, not its limbs
fn atterrir(mut commands: Commands, sol: Res<Sol>, me: Res<Moi>, armes: Res<Armes>, gabs: Res<Gabs>, phase: Option<Res<State<crate::salle::Phase>>>, bots: Query<(&Bot, &Vie)>,
    mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut point: Query<(&mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>), With<Point>>) {
    let Ok((mut tr, mut vis, mat)) = point.single_mut() else {
        commands.spawn((Point, Mesh3d(meshes.add(Annulus::new(0.6, 0.9).mesh().resolution(16))), Transform::default(), Visibility::Hidden,
            MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::srgba(1.0, 1.0, 1.0, 0.85), unlit: true, alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, ..default() }))));
        return;
    };
    let s = me.corps.map(|c| &armes.especes[c.sp].shot).filter(|s| s.lob.is_some() && me.mort.is_none() && !me.fly && crate::salle::en_jeu(phase));
    vis.set_if_neq(if s.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(s) = s else { return };
    let (mut p, vs) = jet(&sol, &me, &armes, &gabs, &bots, s);
    let mut v = vs[0];
    let corps: Vec<(Vec3, f32)> = bots.iter().filter(|(b, v)| !b.hors && v.dead.is_none()).map(|(b, _)| (Vec3::new(b.x, b.y, b.z), b.height)).collect();
    let mut t = 0.0;
    while t < s.life.unwrap_or(4.0) && !sol.blocked(p.x, p.y, p.z) && !corps.iter().any(|(c, h)| p.y > c.y && p.y < c.y + h && (p.x - c.x).hypot(p.z - c.z) < 0.5) {
        v.y -= s.fall / 240.0; p += v / 120.0; v.y -= s.fall / 240.0; t += 1.0 / 120.0;
    }
    tr.translation = Vec3::new(p.x, p.y.max(sol.floor(p.x, p.z)) + 0.05, p.z);
    tr.rotation = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let c = Color::Srgba(Srgba::hex(format!("{:06x}", s.burst.unwrap_or(0xffffff))).unwrap()).with_alpha(0.85);
    if let Some(m) = mats.get(&mat.0) && m.base_color != c { mats.get_mut(&mat.0).unwrap().base_color = c; }
}

// vignette.js think's last line and volley: a bot throws at its foe's chest from its weapon, raised for the fall, a little off
fn salves(mut commands: Commands, time: Res<Time>, armes: Res<Armes>, nv: Res<crate::bots::Niveau>, md: Res<Modeles>, rnd: Option<ResMut<Hasard>>, mut bots: Query<(Entity, &mut Bot, &Vie, Option<&Don>, Option<&crate::pouvoirs::Pouvoir>)>, faux: Query<&crate::pouvoirs::Leurre>) {
    let Some(mut rnd) = rnd else { return }; // TOHU_SANS=bots
    let dt = time.delta_secs().min(0.1);
    for (e, mut b, v, don, po) in &mut bots {
        if b.hors || v.dead.is_some() { continue; }
        let k = po.and_then(|p| p.k());
        if v.stun > 0.0 || k.is_some_and(|k| k != crate::pouvoirs::K::Gonfle && k != crate::pouvoirs::K::Hypnose) { b.reload = b.reload.max(0.3); } // vignette.js: stunned or spelled, it throws nothing
        if v.stun > 0.0 || v.push.is_some() || po.is_some_and(|p| p.tient()) { continue; } // vignette.js think's early returns: its reload waits too
        b.reload -= dt;
        let Some(t) = b.cible else { continue };
        if !b.sees || b.reload > 0.0 || (t.x - b.x).hypot(t.z - b.z) >= 30.0 || !v.arme(armes.especes[b.sp].shot.mouth) { continue; } // no arm left: nothing thrown
        let a = &armes.especes[b.sp];
        let s = &a.shot;
        b.reload = nv.slow * s.every / a.build.rate / fois(don, Sorte::Rafale);
        let at = a.at.as_ref().unwrap();
        let w = (!s.mouth && v.bras(2)).then(|| { // vignette.js volley: from its weapon while its arm holds it, else from its chest // its weapon in its arm (the frog's on its torso), the body as heros/jeu.rs poses it
            let g = b.monde(a.s);
            let pc = if at.weapon_on.as_deref() == Some("torso") { 0 } else { 2 };
            g * pose(at, b.u, b.gait, [true; 2])[pc] * Vec4::new(-at.weapon[0], at.weapon[1], at.weapon[2], 1.0)
        });
        let p = w.map_or(Vec3::new(b.x, b.y + b.height * 0.7, b.z), |w| w.truncate());
        let (ty, d) = (t.y + t.height * 0.55, (t.x - p.x).hypot(t.z - p.z));
        let yaw = (t.x - p.x).atan2(t.z - p.z) + (rnd.f() - 0.5) * nv.off * if po.and_then(|p| p.k()) == Some(crate::pouvoirs::K::Hypnose) { 8.0 } else { 1.0 }; // hypnotised: all wrong
        let pitch = (ty - p.y).atan2(d) + s.fall * d / (2.0 * s.speed * s.speed);
        let (c, n) = (pitch.cos(), s.count.unwrap_or(1));
        let vs = (0..n).map(|k| { let a = yaw + (k as f32 - (n - 1) as f32 / 2.0) * s.fan; Vec3::new(a.sin() * c * s.speed, pitch.sin() * s.speed, a.cos() * c * s.speed) }).collect();
        crate::sons::joue(format!("tir.{}", crate::regles::ESPECES[b.sp]), Some(p));
        lance(&mut commands, &md, Some(b.sp), Some(e), p, vs, faux.iter().filter(|l| l.by == e).map(|l| l.off));
    }
}

// every shot one frame on, meeting the limbs of what it may wound (vignette.js struck: not its thrower nor the one it just went through, not a teammate, standing,
// within its height and the cylinder round its limbs; touch: the nearest limb met); a boomerang home to its thrower's hand (the walker's: under its eye), gone when its while is over
fn voler(mut commands: Commands, time: Res<Time>, sol: Res<Sol>, mut me: ResMut<Moi>, mut voile: ResMut<voile::Voile>, (regles, rafale, mut hud): (Option<Res<crate::regles::Regles>>, Option<Res<crate::dangers::Rafale>>, Option<ResMut<crate::hud::Visee>>), armes: Res<Armes>, gabs: Res<Gabs>, mut main: ResMut<Main>, mut rnd: Option<ResMut<Hasard>>, mut sparks: ResMut<etincelles::Etincelles>, debris: Res<debris::Debris>, mut mats: ResMut<Assets<StandardMaterial>>, mut bots: Query<(Entity, &Bot, &mut Vie)>, dons: Query<(&Bot, &Don)>, mut tirs: Query<(Entity, &mut Vole, &mut Transform, &mut Visibility)>) {
    let dt = time.delta_secs_f64().min(0.1);
    let vent = rafale.is_some_and(|r| r.push > 0.0);
    if tirs.is_empty() { return; }
    struct Cible<'a> { e: Entity, sp: usize, home: &'a str, at: Vec3, height: f32, reach: f32, m: [Option<Mat4>; 7], moi: bool }
    let corps: Vec<Cible> = bots.iter().filter(|(_, b, v)| v.dead.is_none() && (!b.hors || me.corps.is_some())).map(|(e, b, v)| {
        let a = &armes.especes[b.sp];
        Cible { e, sp: b.sp, home: &a.home, at: Vec3::new(b.x, b.y, b.z), height: b.height * b.echelle.y, reach: gabs.0[b.sp].reach * a.s * b.echelle.x + 0.15, m: membres(&armes, &gabs, b, v), moi: b.hors }
    }).collect();
    let mut touches = vec![]; // (the body, its limb, where, the shot's way, its weapon, …, a zone's blow: its damage)
    for (e, mut v, mut tr, mut vis) in &mut tirs {
        let d = &mut v.0;
        let s = d.sp.map_or(&armes.disc, |k| &armes.especes[k].shot);
        let thrower = match d.from { Some(b) => bots.get(b).ok().map(|(_, b, _)| (Vec3::new(b.x, b.y + b.height * 0.6, b.z), Some(b.sp))), None => Some((Vec3::new(me.x, me.eye - 0.3, me.z), me.corps.map(|c| c.sp))) };
        let home = thrower.map_or(d.p, |t| t.0);
        let team = thrower.and_then(|t| t.1).map(|sp| armes.especes[sp].home.as_str()); // the bodiless walker's disc: everyone's foe
        let mut droit = None; // the body it struck straight
        let duel = d.from.and_then(|b| bots.get(b).ok()).and_then(|(_, b, _)| b.duel); // vignette.js struck, splash: a duellist's shot strikes its foe only
        let mut touche = |d: &Tir, q: Vec3| {
            let mut w: Option<(&Cible, usize, Vec3)> = None;
            for c in &corps {
                if (c.moi && d.from.is_none()) || Some(c.e) == d.from || Some(c.e) == d.past || team == Some(c.home) || duel.is_some_and(|f| f != c.e) || q.y <= c.at.y || q.y >= c.at.y + c.height || (c.at.x - q.x).hypot(c.at.z - q.z) >= c.reach { continue; }
                if let Some((k, at)) = coups::toucher(&gabs.0[c.sp], &c.m, q, d.v) && w.is_none_or(|w| at.distance_squared(d.p) < w.2.distance_squared(d.p)) { w = Some((c, k, at)); }
            }
            w.map(|(c, k, at)| { droit = Some(c.e); if !d.leurre { touches.push((c.e, k, at, d.v, d.sp, c.m, d.from.is_none(), home, None)); } (c.e, at) }) // a fake's bursts on it, harmless
        };
        match vol::voler(d, s, dt, &sol, home, vent, &mut touche) {
            Fin::Parti => { if s.back && d.from.is_none() && !d.leurre { main.away = main.away.saturating_sub(1); } commands.entity(e).despawn(); continue; }
            Fin::Arret => { // vignette.js hit: it bursts, a lobbed one raises dust over its zone (the thunder stone crackles there)
                if !d.body { crate::sons::joue(format!("sol.{}", s.kind), Some(d.p)); if s.zap.is_some() { crate::sons::joue("zap", Some(d.p)); } } // vignette.js bruitCoup, on the ground (in a body: below)
                if !s.stick || d.body { *vis = Visibility::Hidden; } // shortcut: what sticks in a body hides, the body's mark shows it (vignette.js attaches it to the limb)
                sparks.jaillir(d.p, s.burst.unwrap_or(0xffffff), 14, 3.0);
                if let Some(a) = s.area && s.splash.is_none() { sparks.jaillir(Vec3::new(d.p.x, sol.floor(d.p.x, d.p.z) + 0.2, d.p.z), s.burst.unwrap_or(0xffffff), 40, a * 1.6); }
                if let Some(c) = s.splash && d.p.y - sol.floor(d.p.x, d.p.z) < 0.6 { debris::flaque(&mut commands, &debris, &mut mats, &sol, d.p.x, d.p.z, c, s.area.unwrap_or(0.6)); }
                if let Some(r) = s.area && !d.leurre { // vignette.js splash: everyone but the thrower and the one struck straight takes half the blow on its limb nearest the burst within r, less toward the edge, no push
                    for c in corps.iter().filter(|c| Some(c.e) != d.from && Some(c.e) != droit && !(c.moi && (d.from.is_none() || me.fly)) && team != Some(c.home) && duel.is_none_or(|f| f == c.e) && (c.at.x - d.p.x).powi(2) + (c.at.z - d.p.z).powi(2) <= (r + 1.0).powi(2)) {
                        let near = (0..7).filter_map(|k| c.m[k].map(|m| (k, m.w_axis.truncate()))).fold(None, |a: Option<(usize, Vec3, f32)>, (k, p)| { let e = p.distance(d.p); if e < a.map_or(r, |a| a.2) { Some((k, p, e)) } else { a } });
                        if let Some((k, at, e)) = near { touches.push((c.e, k, at, Vec3::ZERO, d.sp, c.m, d.from.is_none(), home, Some(s.damage * 0.5 * (1.0 - 0.6 * e / r)))); }
                    }
                }
                if let (Some(z), Some(a)) = (s.zap, s.area) { for _ in 0..6 { let (u, r) = (sparks.f() * 6.28, sparks.f() * a * 0.7); sparks.jaillir(d.p + Vec3::new(u.sin() * r, 0.2, u.cos() * r), z, 5, 3.0); } }
            }
            Fin::Vole => if d.stuck == 0.0 && d.t > 0.12 { // its trail, its crackle (not at the eye: a point at arm's length fills the screen)
                if let Some(c) = s.trail && sparks.f() < 0.6 { sparks.jaillir(d.p, c, 1, 0.4); }
                if let Some(c) = s.zap && sparks.f() < 0.7 { sparks.jaillir(d.p, c, 2, 1.4); }
            },
        }
        tr.translation = d.p;
        tr.rotation = vol::tourne(d, s);
    }
    // vignette.js hit → wound, then heros.js hit: the marks
    let now = time.elapsed_secs();
    let mut ou = [None; 8]; // each species where it stands, for its turf
    for (_, b, _) in &bots { ou[b.sp] = Some(Vec2::new(b.x, b.z)); }
    for (e, k, at, v, wsp, m, mien, de, zone) in touches {
        let Ok((_, b, mut vie)) = bots.get_mut(e) else { continue };
        let (s, power) = wsp.map_or((&armes.disc, 1.0), |k| (&armes.especes[k].shot, armes.especes[k].build.power));
        let sz = zone.map(|damage| Arme { damage, ..s.clone() });
        let s = sz.as_ref().unwrap_or(s);
        let victim = &armes.especes[b.sp];
        let mut f = || rnd.as_mut().map_or(0.5, |r| r.f());
        let was: [bool; 7] = std::array::from_fn(|pc| vie.bouts[pc].gone.is_some());
        let power = power * regles.as_ref().map_or(1.0, |r| r.degats(&sol, wsp.and_then(|k| ou[k].map(|p| (k, p))), (b.sp, Vec2::new(b.x, b.z)))); // fought at home, or away
        let don = |sp: usize| dons.iter().find(|(o, _)| o.sp == sp).map(|o| o.1);
        let power = power * fois(wsp.and_then(don), Sorte::Crocs) * fois(don(b.sp), Sorte::Carapace);
        if zone.is_none() { // vignette.js bruitCoup: the kind's thud, a bonk on the head, the crackle (a zone's: the burst's own)
            crate::sons::joue(format!("touche.{}", s.kind), Some(at));
            if k == coups::TETE { crate::sons::joue("tete", Some(at)); }
            if s.zap.is_some() { crate::sons::joue("zap", Some(at)); }
        }
        let ok = coups::blesser(&mut vie, victim, k, &Coup { s, power, v, by: wsp, zone: zone.is_some() });
        if let Some(h) = hud.as_mut() { if b.hors && !mien { h.vient = Some((Vec2::new(de.x, de.z), 1.5)); } else if mien { h.touche = h.touche.max(0.3); } } // vignette.js came, touched
        if b.hors { // the walker: red at the edge, a blunt blow throws it back (vignette.js knock), not pushed as a bot
            if s.kind != "melt" && s.kind != "freeze" { voile.rouge = 1.0; }
            vie.push = None;
            if ok && s.kind == "blunt" && vie.dead.is_none() { let k = 6.0 * victim.resist.get("blunt").copied().unwrap_or(1.0) * (s.damage / 30.0).min(1.0) / v.x.hypot(v.z).max(1e-6); me.pousser(&sol, v.x * k, v.z * k); }
        }
        if ok && let Some(piece) = m[if k == coups::QUEUE { coups::TORSE } else { k }] {
            vie.marquer(k, piece, wsp, &s.kind, at, if zone.is_some() { Vec3::NEG_Y } else { v.normalize() }, now, victim.torso_w, f());
        }
        if ok && let Some(n) = etincelles::saigne(&s.kind) { sparks.jaillir(at, 0x8a1424, n, 2.4); }
        if ok && s.kind == "freeze" { sparks.jaillir(at, 0xdff8ff, 12, 2.0); }
        if let Some(z) = s.zap && zone.is_none() { for j in 0..4 { sparks.jaillir(Vec3::new(b.x, b.y + b.height * (0.15 + 0.25 * j as f32), b.z), z, 6, 1.6); } } // the one struck crackles head to foot
        for pc in 1..7 { // vignette.js lose: what was just cut off flies in a spurt (the tail: the torso's, not a piece of its own to the shader), shattered or iced it bursts to splinters
            let (Some(how), Some(w)) = (vie.bouts[pc].gone.filter(|_| !was[pc]), m[pc]) else { continue };
            match how {
                coups::Mal::Cut => { sparks.jaillir(w.w_axis.truncate(), 0x8a1a24, 16, 2.5); if pc < coups::QUEUE { let o = coups::Vol::new(pc, w, v, &mut f); vie.vols.push(o); } }
                coups::Mal::Melt => debris::flaque(&mut commands, &debris, &mut mats, &sol, w.w_axis.x, w.w_axis.z, vie.goo.unwrap_or(0xff6a1f), 0.6),
                _ => debris::eclats(&mut commands, &debris, &mut sparks, w.w_axis.truncate(), 5),
            }
        }
    }
}

// each bot hurt: pushed, burning, thawing (coups.rs soigner); dead, its death's while (heros.js draws it), then whole again where it was born (vignette.js mourn, renew)
// reborn by its region's monument, or in exile when its team lost it (regles/ lit)
// burning, its limbs drip their goo, one melted off leaves a puddle (vignette.js tick, lose)
// the walker's body: what its wounds leave its walk and its screen, its death cam, its rebirth; a new species taken, both bodies whole again
fn soigner(mut commands: Commands, time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, sol: Res<Sol>, armes: Res<Armes>, gabs: Res<Gabs>, debris: Res<debris::Debris>, mut sparks: ResMut<etincelles::Etincelles>, mut mats: ResMut<Assets<StandardMaterial>>, regles: Option<Res<crate::regles::Regles>>, mut me: ResMut<Moi>, mut voile: ResMut<voile::Voile>, mut was: Local<Option<usize>>, mut bots: Query<(&mut Bot, &mut Vie)>) {
    let dt = time.delta_secs().min(0.1);
    let neuf = |v: &mut Vie, sp: usize| { let (n, p) = (v.n + 1, v.pantin); *v = Vie::new(&gabs.0[sp], armes.especes[sp].build.life); (v.n, v.pantin) = (n, p); }; // its marks gone from the texture
    let now = me.corps.map(|c| c.sp);
    if *was != now {
        for (mut b, mut v) in &mut bots { if Some(b.sp) == *was { b.renaitre(&sol, None); } if Some(b.sp) == *was || Some(b.sp) == now { neuf(&mut v, b.sp); } }
        (*was, me.mort) = (now, None);
    }
    // K or the skull at the bottom right (pages/coin.rs), a suicide (vignette.js suicide): one of the 13 deaths at random, nobody's kill; TOHU_K=n: death n at 3 s (the captures)
    let k = crate::reglages::lire::<u8>("TOHU_K");
    if (keys.just_pressed(KeyCode::KeyK) || SUICIDE.swap(false, std::sync::atomic::Ordering::Relaxed) || k.is_some_and(|_| { let t = time.elapsed_secs(); t >= 3.0 && t - time.delta_secs() < 3.0 })) && let Some(mut v) = bots.iter_mut().find(|(b, _)| b.hors).map(|(_, v)| v) && v.dead.is_none() {
        let mort = k.unwrap_or(1 + (sparks.f() * 12.999) as u8).clamp(1, 13);
        (v.life, v.by, v.dead) = (0.0, None, Some(coups::Chute { t: 0.0, how: coups::Mal::Pierce, mort, fond: None })); // how: "self", none of the five (no rime, no push)
    }
    if let Ok(ks) = std::env::var("TOHU_MOIGNON") && { let t = time.elapsed_secs(); t >= 3.0 && t - time.delta_secs() < 3.0 } // TOHU_MOIGNON=2–5: the walker's limb k cut at 3 s (the doll's captures); 23: both arms
        && let Some(mut v) = bots.iter_mut().find(|(b, _)| b.hors).map(|(_, v)| v) { for k in ks.chars().filter_map(|c| c.to_digit(10)).map(|k| k as usize).filter(|k| (2..6).contains(k)) { coups::lose(&mut v, k, coups::Mal::Cut); } }
    if crate::reglages::lire::<u8>("TOHU_TEINTES") == Some(1) && time.elapsed_secs() >= 3.0 && let Some(mut v) = bots.iter_mut().find(|(b, _)| b.hors).map(|(_, v)| v) { // TOHU_TEINTES=1: the doll's tints held from 3 s (torso worn, head nearly gone, an arm iced, a leg burning)
        for (k, hp, fr, bu) in [(0, 0.5, 0.0, 0.0), (1, 0.2, 0.0, 0.0), (2, 1.0, 1.0, 0.0), (5, 1.0, 0.0, 1.0)] { let b = &mut v.bouts[k]; (b.full, b.hp, b.frozen, b.burn, b.dps) = (10.0, Some(10.0 * hp), fr, bu, 0.0); }
    }
    if let Some(n) = crate::reglages::lire::<usize>("TOHU_PLONGE") && { let t = time.elapsed_secs(); t >= 3.0 && t - time.delta_secs() < 3.0 } { me.plonge = [Fond::Lave, Fond::Eau, Fond::Vide].get(n.wrapping_sub(1)).copied(); } // TOHU_PLONGE=1|2|3: the walker thrown into the lava, the water, the void at 3 s (the captures)
    let ou: Vec<(usize, Vec2)> = bots.iter().filter(|(b, _)| !b.hors).map(|(b, _)| (b.sp, Vec2::new(b.x, b.z))).collect(); // the killers, for the death cam
    for (mut b, mut v) in &mut bots {
        let mut at = Vec2::new(b.x, b.z);
        let (gy, h, was) = (b.gy, b.height, (b.x, b.z));
        let m = v.bouts.iter().any(|o| o.burn > 0.0).then(|| membres(&armes, &gabs, &b, &v));
        let perdu: [bool; 7] = std::array::from_fn(|k| v.bouts[k].gone.is_some());
        coups::soigner(&mut v, dt, &mut at, |q| !sol.deep(q.x, q.y) && sol.can(q.x, q.y, gy, was, h, false), |q| sol.fond(q.x, q.y));
        if b.hors && let Some(f) = me.plonge.take() { coups::plonger(&mut v, f); } // the walker thrown in (marche/ pousser)
        for (k, w) in m.iter().flat_map(|m| m.iter().enumerate()).filter_map(|(k, w)| w.map(|w| (k, w.w_axis))) {
            let goo = v.goo.unwrap_or(0xff6a1f);
            if !perdu[k] && v.bouts[k].gone == Some(coups::Mal::Melt) { debris::flaque(&mut commands, &debris, &mut mats, &sol, w.x, w.z, goo, 0.6); }
            else if v.bouts[k].burn > 0.0 && sparks.f() < dt * 12.0 { sparks.jaillir(w.truncate(), goo, 1, 0.3); }
        }
        if at != Vec2::new(b.x, b.z) { (b.x, b.z) = (at.x, at.y); b.gy = sol.ground_at(b.x, b.z, b.gy); b.y = b.gy; }
        v.vols.retain_mut(|o| o.tick(dt, |x, z| sol.floor(x, z)));
        if b.hors { marcheur(&mut me, &mut voile, &v, (b.u, b.gait), &ou, time.elapsed_secs()); }
        if v.dead.is_some_and(|d| d.t >= coups::MORT) {
            let lit = regles.as_ref().and_then(|r| r.lit(b.sp, sparks.f()));
            if lit.is_some_and(|l| l.2) { info!("regles: espèce {} en exil", b.sp); }
            b.renaitre(&sol, lit.map(|l| (l.0, l.1)));
            if b.hors { me.renaitre(&sol, b.x, b.z); }
            neuf(&mut v, b.sp);
        }
    }
}

// what the walker's wounds leave it (vignette.js frame): its pace (legs, ice, hopping by bursts on one; none dead), its eye down (no legs: crawling; dead), a hop's dip,
// the view leaning toward the missing leg; the rime and the burn at the screen's edge; dead, a light red veil and its death cam, its killer framed
fn marcheur(me: &mut Moi, voile: &mut voile::Voile, v: &Vie, (u, gait): (f32, f32), ou: &[(usize, Vec2)], t: f32) {
    let Some(c) = me.corps.as_mut() else { return };
    let legs = v.feet();
    let (air, squat) = crate::heros::pose::bond(u, gait);
    let dead = v.dead.is_some();
    c.pace = if dead { 0.0 } else { v.pace * if legs == 1 { 0.15 + 1.35 * air } else { 1.0 } };
    c.crouch = if dead { 0.2 } else if legs > 0 || !(v.has[4] || v.has[5]) { 1.0 } else { 0.4 };
    c.hop = if legs == 1 && !dead { (0.3 * air - 0.12 * squat) * c.taille.min(1.5) } else { 0.0 };
    c.roll = if legs == 1 && !dead { if v.touchable(4) { 0.07 } else { -0.07 } } else { 0.0 };
    c.cloche = legs == 1;
    voile.givre = if v.dead.is_some_and(|d| matches!(d.how, coups::Mal::Freeze | coups::Mal::Shatter)) { 1.0 } else if v.bouts.iter().any(|o| o.frozen > 0.0) { 0.75 } else { 0.0 };
    let hot = (0..7).any(|k| v.touchable(k) && v.bouts[k].burn > 0.0);
    voile.brule = if hot { 0.55 + 0.2 * (t * 14.0).sin() } else { 0.0 };
    voile.goo = v.goo.unwrap_or(0xff6a1f);
    let Some(d) = &v.dead else { return };
    voile.rouge = voile.rouge.max(0.25);
    match me.mort.as_mut() {
        Some(m) => m.t = d.t,
        None => { let k = v.by.and_then(|s| ou.iter().find(|o| o.0 == s)).map(|o| o.1); me.mourir(k, 0.0); }
    }
}

// a bot's limbs in the world as it stands, wounds and all (heros/jeu.rs draws it so)
pub fn membres(armes: &Armes, gabs: &Gabs, b: &Bot, v: &Vie) -> [Option<Mat4>; 7] {
    let a = &armes.especes[b.sp];
    let g = b.monde(a.s);
    coups::monde(&gabs.0[b.sp], g, &coups::poser(a.at.as_ref().unwrap(), b.u, b.gait, v), v)
}

// each bot its life, as it comes into the world
fn armer(mut commands: Commands, armes: Res<Armes>, gabs: Res<Gabs>, bots: Query<(Entity, &Bot), Without<Vie>>) {
    for (e, b) in &bots { commands.entity(e).insert(Vie::new(&gabs.0[b.sp], armes.especes[b.sp].build.life)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    // what a wound leaves the walker: one leg (hops, leans, its beat), frozen (rime, slowed), burning (its goo's glow), no legs (crawling), dead (its death cam, its killer framed)
    #[test]
    fn marcheur_blesse() {
        let armes = Armes::lire();
        let gabs = coups::lire(&armes.especes.iter().map(|a| a.name.clone()).collect::<Vec<_>>());
        let sp = 7; // the rabbit
        let mut v = Vie::new(&gabs[sp], armes.especes[sp].build.life);
        let mut me = Moi::default();
        me.corps = Some(crate::heros::incarne(sp, "Lapin", 0.9, 1.0));
        let mut voile = voile::Voile::default();
        let power = 0.36 * v.life / armes.especes[2].shot.damage / armes.especes[sp].resist.get("cut").copied().unwrap_or(1.0); // a leg's worth (0.35 of its life), not its life
        coups::blesser(&mut v, &armes.especes[sp], 4, &Coup { s: &armes.especes[2].shot, power, v: Vec3::X, by: Some(2) , zone: false }); // the fennec's blade takes its left leg
        assert_eq!(v.feet(), 1);
        marcheur(&mut me, &mut voile, &v, (0.02, 1.0), &[], 0.0); // in the air: a hop's top
        let c = me.corps.unwrap();
        assert!(c.cloche && c.roll == -0.07 && c.crouch == 1.0 && c.pace > 0.45 * 0.15 && c.hop > 0.0, "une jambe : {:?}", (c.pace, c.roll, c.hop));
        v.bouts[0].frozen = 2.0;
        v.bouts[1].burn = 1.0;
        v.goo = Some(0x5fd35f);
        marcheur(&mut me, &mut voile, &v, (0.0, 0.0), &[], 0.0);
        assert!(voile.givre == 0.75 && voile.brule > 0.3 && voile.goo == 0x5fd35f);
        coups::blesser(&mut v, &armes.especes[sp], 5, &Coup { s: &armes.especes[2].shot, power, v: Vec3::X, by: Some(2) , zone: false });
        assert!(v.dead.is_none());
        marcheur(&mut me, &mut voile, &v, (0.0, 0.0), &[], 0.0);
        assert_eq!(me.corps.unwrap().crouch, 0.4, "sans jambes : à plat ventre");
        v.dead = Some(coups::Chute { t: 0.5, how: coups::Mal::Cut, mort: 10, fond: None });
        (me.x, me.z, me.yaw) = (0.0, 0.0, 0.0);
        marcheur(&mut me, &mut voile, &v, (0.0, 0.0), &[(2, Vec2::new(0.0, -10.0))], 0.0);
        let (c, m) = (me.corps.unwrap(), me.mort.expect("sa caméra de mort"));
        assert!(c.pace == 0.0 && c.crouch == 0.2 && voile.rouge >= 0.25 && m.t == 0.0);
        assert!((me.yaw + 0.3).abs() < 1e-4, "le tueur en −z, regardé (yaw 0 : vers −z) au-delà du corps, un peu à gauche : {}", me.yaw);
        marcheur(&mut me, &mut voile, &v, (0.0, 0.0), &[], 0.0);
        assert_eq!(me.mort.unwrap().t, 0.5, "son horloge suit la mort");
    }
}
