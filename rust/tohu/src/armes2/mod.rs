// Lot 3g2, the second weapons (jeu/vignette.js ARME2, lance2, tire2, arme2 and the tick of armes2): key R, then 20 s to wait; a bot fires at the foe it fights, in sight within reach,
// then waits 20 s × its level's act. Their things are jeu/kit.js's (pouvoir.*, runner("enrage")), exported into assets/armes2.bin (outils/exporter-armes2.mjs).
// 3g2a: the rabbit's voodoo doll (by its caster's shoulder, a pin every half second in each piece still on: 6 pierce by the victim's build, the head ×2; hidden behind a wall,
// the pin goes in the cloth only) and the monitor's spit (the victim held 2.7 s turning on the embers, pouvoirs::K::Broche; six burns, each piece from a side further round).
// 3g2b: the clinging ones (ACCROCHE: the frog's rabid squirrel, the walrus's wind-up dentures, the fennec's cuddly cactus, the owl's quill), thrown in an arc, a blow every half second from piece to piece;
// 3g2c: the files (FILE: the penguin's six babies waddling to a frozen hug, the ibex's horn and its 18 cheese wheels crushing). TOHU_R=1: the walker fires at once; TOHU_R=2: the bots too.
// shortcut: no card for the one hit, no R line on the screen, no « Personne en vue » announce (lot 4), no shield to stop it (M); not sent over the network (no network yet);
// a power's death is its killer's species' (the JS: the kind's, PAR_TYPE); the walker's arm pins aim at its body's arm, not at the paw drawn in the eye;
// on the walker, a clinging one shows at the generic spot in the eye, never by the paw drawn there, and the quill is never held as a pen on its forearm (JS posture's paw, stylo).
use bevy::{light::NotShadowCaster, prelude::*};
use serde::Deserialize;
use std::{collections::HashMap, f32::consts::PI};
use crate::{bots::{Bot, Niveau}, heros::blessures, marche::{sol::Sol, Moi}, monde::{construire::{mat_nu, Lieu}, fichier::{self, Geo, Mat}, MondeMat}, pouvoirs::{Pouvoir, K},
    regles::ESPECES, sons::{self, O}, tirs::{coups::{self, Coup, Gabarit, Vie}, etincelles::{self, Etincelles}, membres, vol::Arme, Armes, Gabs}};

pub struct A2 { pub w: u8, pub nom: &'static str, pub every: f32, pub r: f32, pub vise: bool } // vise: wants a foe in the crosshair, else nothing spent
// vignette.js ARME2, by species (heros/jeu.json's order)
const SUBI: [&str; 8] = ["poupee", "ecureuil", "dentier", "poussins", "cactus", "broche", "fromages", "plume"]; // by w: the walker's card (hud::subi)
pub const ARME2: [A2; 8] = [
    A2 { w: 2, nom: "Dentier à remontoir", every: 20.0, r: 22.0, vise: false },
    A2 { w: 3, nom: "Bébés manchots", every: 20.0, r: 26.0, vise: false },
    A2 { w: 4, nom: "Cactus câlin", every: 20.0, r: 22.0, vise: false },
    A2 { w: 5, nom: "Broche à barbecue", every: 20.0, r: 24.0, vise: true },
    A2 { w: 6, nom: "Avalanche de fromages", every: 20.0, r: 28.0, vise: false },
    A2 { w: 7, nom: "Art contemporain", every: 20.0, r: 26.0, vise: false },
    A2 { w: 1, nom: "Écureuil enragé", every: 20.0, r: 22.0, vise: false },
    A2 { w: 0, nom: "Poupée vaudou", every: 20.0, r: 30.0, vise: true },
];

// vignette.js EPINGLES: the doll's six pins, always in this order and place (the head, the left arm, the right, the left leg, the right, the torso).
// doll: where in the cloth; off, tilt: on the foe from its front, off its middle and off square (a 1.5 m body's metres); bas: an arm's, that far down toward the hand
#[derive(Clone, Copy)]
struct Epingle { pc: usize, doll: Vec3, off: Vec2, tilt: Vec2, bas: Option<f32> }
const EPINGLES: [Epingle; 6] = [
    Epingle { pc: 1, doll: Vec3::new(0.014, 0.285, 0.057), off: Vec2::new(0.012, -0.03), tilt: Vec2::new(0.24, -0.2), bas: None },
    Epingle { pc: 3, doll: Vec3::new(0.079, 0.162, 0.021), off: Vec2::new(0.01, 0.0), tilt: Vec2::new(-0.32, 0.16), bas: Some(0.6) },
    Epingle { pc: 2, doll: Vec3::new(-0.074, 0.141, 0.021), off: Vec2::new(-0.008, 0.0), tilt: Vec2::new(0.34, 0.1), bas: Some(0.66) },
    Epingle { pc: 5, doll: Vec3::new(0.036, 0.034, 0.025), off: Vec2::new(0.006, 0.03), tilt: Vec2::new(-0.22, -0.26), bas: None },
    Epingle { pc: 4, doll: Vec3::new(-0.029, 0.012, 0.025), off: Vec2::new(-0.004, 0.008), tilt: Vec2::new(0.26, 0.22), bas: None },
    Epingle { pc: 0, doll: Vec3::new(0.024, 0.142, 0.047), off: Vec2::new(0.045, 0.055), tilt: Vec2::new(-0.3, 0.3), bas: None },
];
const ROTIS: [usize; 6] = [0, 1, 3, 2, 5, 4]; // vignette.js rotir: the spit's burns, piece after piece

// vignette.js ACCROCHE, the clinging ones: thrown in an arc, then on the victim from piece to piece in their order, a blow every half second.
// vol: its size flying; sc: on a body; moi: in the walker's eye; recul: off the skin; dure: seconds on; coups: blows at most; secoue: a jump of the victim shakes it (−1.5 s);
// tremble: it shivers; face: it hugs its victim from the front; trace: it lingers on the spot it struck; vibre: its spot a little off the pins' each round
struct Acc { w: u8, objet: &'static str, vol: f32, sc: f32, moi: f32, recul: f32, dure: f32, coups: usize, secoue: bool, tremble: bool, face: bool, trace: bool, vibre: bool, ordre: [usize; 6],
    son: &'static str, pose: &'static str, kind: &'static str, dmg: f32, mark: u8, frappe: &'static str, bits: u32 }
const ACC: [Acc; 4] = [
    Acc { w: 1, objet: "ecureuil", vol: 1.3, sc: 1.15, moi: 0.4, recul: 0.1, dure: 5.0, coups: usize::MAX, secoue: true, tremble: true, face: false, trace: false, vibre: true, ordre: [1, 2, 0, 3, 5, 4],
        son: "arme2.ecureuil", pose: "ecureuil", kind: "cut", dmg: 3.5, mark: blessures::BITE, frappe: "arme2.morsure", bits: 0xc8505e },
    Acc { w: 2, objet: "dentier", vol: 1.5, sc: 1.6, moi: 0.6, recul: 0.06, dure: 5.0, coups: usize::MAX, secoue: true, tremble: true, face: false, trace: false, vibre: true, ordre: [0, 1, 5, 2, 4, 3],
        son: "arme2.dentier", pose: "arme2.claque", kind: "pierce", dmg: 3.5, mark: blessures::DENTIER, frappe: "arme2.claque", bits: 0xf4f0e6 },
    Acc { w: 4, objet: "cactus", vol: 0.7, sc: 1.0, moi: 0.75, recul: 0.0, dure: 3.6, coups: 6, secoue: false, tremble: false, face: true, trace: false, vibre: false, ordre: [5, 1, 2, 0, 3, 4],
        son: "arme2.cactus", pose: "arme2.serre", kind: "pierce", dmg: 5.5, mark: blessures::QUILL, frappe: "arme2.serre", bits: 0xf4eec8 },
    Acc { w: 7, objet: "plume", vol: 1.6, sc: 1.4, moi: 0.3, recul: 0.005, dure: 3.6, coups: 6, secoue: false, tremble: false, face: false, trace: true, vibre: false, ordre: [0, 5, 1, 2, 3, 4],
        son: "arme2.plume", pose: "arme2.trait", kind: "cut", dmg: 6.0, mark: blessures::TATOU, frappe: "arme2.trait", bits: 0x8a1a24 },
];
fn acc(w: u8) -> Option<usize> { ACC.iter().position(|a| a.w == w) }
// vignette.js FILE, the files: out of the caster (or a war horn's bell: cor), one after the other (ecart s, after depart), rolling or waddling on the ground at v m/s, turning tourne rad/s,
// one in foule/6 (tape) for its piece in the order, a hop onto it and a blow, then it clings on (reste s) or bounds off; the others graze the victim and roll on; vie: seconds at most
struct Fil { w: u8, objet: &'static str, sc: f32, moi: f32, recul: f32, v: f32, tourne: f32, depart: f32, ecart: f32, vie: f32, reste: Option<f32>, ordre: [usize; 6], son: &'static str, cor: bool, foule: usize,
    kind: &'static str, dmg: f32, mark: u8, frappe: &'static str, bits: u32 }
const FIL: [Fil; 2] = [
    Fil { w: 3, objet: "poussin", sc: 1.4, moi: 0.45, recul: 0.07, v: 4.6, tourne: 9.0, depart: 0.2, ecart: 0.35, vie: 9.0, reste: Some(2.2), ordre: [0, 5, 1, 2, 3, 4], son: "arme2.poussins", cor: false, foule: 6,
        kind: "freeze", dmg: 5.5, mark: blessures::FROST, frappe: "arme2.calin", bits: 0xdff8ff },
    Fil { w: 6, objet: "meule", sc: 1.2, moi: 0.5, recul: 0.13, v: 8.0, tourne: 1.8, depart: 1.2, ecart: 0.11, vie: 6.0, reste: None, ordre: [5, 0, 1, 2, 3, 4], son: "arme2.cor", cor: true, foule: 18,
        kind: "blunt", dmg: 5.5, mark: blessures::DENT, frappe: "arme2.fromage", bits: 0xf0c24a },
];
// one of a file: its rank, its piece in the order (tape: it goes for one), its stage (0 not out, 1 on the ground, 2 the hop, 3 hugging, 5 bounding off, 4 gone), its clock, where and which way,
// when it grazed the victim, its spot, the hop's progress and start, off: its fall and way; the wheel's turn; its thing
#[derive(Default)]
struct Un { k: usize, i: usize, tape: bool, et: u8, u: f32, x: f32, z: f32, yaw: f32, passe: Option<f32>, c: Option<Tenu>, j: f32, from: Vec3, vy: f32, back: Vec3, roule: f32, r: Option<(Entity, Vec<Entity>)> }
#[derive(Component)]
struct File { i: usize, by: Entity, t: Option<Entity>, u: f32, vers: Vec2, cor: Option<Entity>, file: Vec<Un> }
// vignette.js vibre: a little hash of a count, in [-0.5, 0.5) (f64 as the JS: the same jitter)
fn vibre(n: usize, k: f64) -> f32 { let x = ((n as f64) * 12.9898 + k * 78.233).sin() * 43758.5453; (x - x.floor() - 0.5) as f32 }
// vignette.js tenu: a spot kept in its piece's frame, so it follows the body (the piece, the point, the way in)
#[derive(Clone, Copy)]
struct Tenu { pc: usize, pl: Vec3, dl: Vec3 }
fn tenu(w: &[Option<Mat4>; 7], v: (usize, Vec3, Vec3)) -> Option<Tenu> { let m = w[v.0]?.inverse(); Some(Tenu { pc: v.0, pl: m.transform_point3(v.1), dl: m.transform_vector3(v.2) }) }
// vignette.js sur: the spot, now, in the world
fn sur(w: &[Option<Mat4>; 7], c: Tenu) -> Option<(usize, Vec3, Vec3)> { let m = w[c.pc]?; Some((c.pc, m.transform_point3(c.pl), m.transform_vector3(c.dl).normalize())) }

// each body's R wait
#[derive(Component)]
pub struct Recharge(pub f32);
// a power under way: whose, on whom, since when (u), how far along (n: pins in, burns done), the pieces the doll will pin; its root, the spit's rod
#[derive(Component)]
struct EnCours { w: u8, by: Entity, t: Option<Entity>, u: f32, n: usize, plan: Vec<usize>, tige: Option<Entity> }

// a clinging one (ACC i) under way: flying from de to vers (tt s), then on its victim (on: time left; bite: to its next blow; k: its order's count, n: blows; air: the victim in the air last frame;
// cible: the spot it goes for, trace: the last it struck; rel: where it is off the victim (in the walker's eye or not), smoothed), then off it bounds (off: time left; fuite: fx, fz, vy); its nodes
#[derive(Component)]
struct Accroche { i: usize, by: Entity, t: Option<Entity>, u: f32, n: usize, k: usize, de: Vec3, vers: Vec2, tt: f32, on: f32, off: f32, bite: f32, air: bool,
    cible: Option<Tenu>, trace: Option<Tenu>, rel: Option<(bool, Vec3)>, fuite: Vec3, serre: f32, nodes: Vec<Entity> }

// the file: monde.bin's geometries and materials, each thing's tree of nodes and its named parts
#[derive(Deserialize)]
struct Tete { geometries: Vec<Geo>, materials: Vec<Mat>, armes: Vec<ArmeF> }
#[derive(Deserialize)]
struct ArmeF { name: String, nodes: Vec<NoeudF>, parts: HashMap<String, Vec<usize>> }
#[derive(Deserialize)]
struct NoeudF { parent: i32, pos: [f32; 3], rot: [f32; 4], scale: [f32; 3], visible: bool, mesh: Option<MeshF> }
#[derive(Deserialize)]
struct MeshF { geo: usize, mat: usize }
type Noeud = (i32, Transform, bool, Option<(Handle<Mesh>, Handle<MondeMat>)>);
struct Modele { nodes: Vec<Noeud>, parts: HashMap<String, Vec<usize>> }
// the things, ready to place; the doll (vignette.js POUPEE: a burlap doll, a hand's height, stitched crosses for eyes) and a pin (PIN), a few capsules
#[derive(Resource)]
struct Modeles { m: HashMap<String, Modele>, poupee: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Transform)>, pin: [(Handle<Mesh>, Handle<StandardMaterial>); 2] }
impl Modeles {
    // a thing placed: its root, its nodes
    fn placer(&self, commands: &mut Commands, name: &str) -> (Entity, Vec<Entity>) {
        let m = &self.m[name];
        let mut es: Vec<Entity> = vec![];
        for (parent, tr, vis, mesh) in &m.nodes {
            let mut e = commands.spawn((*tr, if *vis { Visibility::Inherited } else { Visibility::Hidden }));
            if *parent >= 0 { e.insert(ChildOf(es[*parent as usize])); }
            if let Some((mh, mt)) = mesh { e.insert((Mesh3d(mh.clone()), MeshMaterial3d(mt.clone()), NotShadowCaster)); }
            es.push(e.id());
        }
        (es[0], es)
    }
}

pub struct Armes2Plugin;
impl Plugin for Armes2Plugin {
    fn build(&self, app: &mut App) {
        if !crate::heros::jeu_actif() { return; }
        app.add_systems(Startup, charger.after(crate::monde::charger))
            .add_systems(Update, (doter, lancer, tic, accrocher, filer).chain().after(crate::pouvoirs::mirages).before(crate::tirs::Tirs));
    }
}

fn charger(mut commands: Commands, lieu: Res<Lieu>, mut meshes: ResMut<Assets<Mesh>>, mut mondes: ResMut<Assets<MondeMat>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let f: fichier::Fichier<Tete> = fichier::lire(&format!("{}/armes2.bin", crate::ASSETS));
    let t = &f.monde;
    let mat_of: Vec<Handle<MondeMat>> = t.materials.iter().map(|m| mondes.add(mat_nu(m, &lieu))).collect();
    let m = t.armes.iter().map(|a| (a.name.clone(), Modele {
        nodes: a.nodes.iter().map(|n| (n.parent, Transform { translation: Vec3::from(n.pos), rotation: Quat::from_array(n.rot), scale: Vec3::from(n.scale) }, n.visible,
            n.mesh.as_ref().map(|x| { let mt = &t.materials[x.mat]; (meshes.add(fichier::mesh(&f, &t.geometries[x.geo], None, mt.vcol, mt.flat)), mat_of[x.mat].clone()) }))).collect(),
        parts: a.parts.clone(),
    })).collect();
    let hex = |c: &str| Color::from(Srgba::hex(c).unwrap());
    let (toile, fil) = (mats.add(StandardMaterial { base_color: hex("c8a070"), perceptual_roughness: 1.0, ..default() }), mats.add(StandardMaterial { base_color: hex("3a2418"), perceptual_roughness: 1.0, ..default() }));
    let mut poupee = vec![];
    let mut put = |mesh: Mesh, mat: &Handle<StandardMaterial>, p: [f32; 3], rx: f32, rz: f32, s: Vec3| poupee.push((meshes.add(mesh), mat.clone(), Transform::from_translation(Vec3::from(p)).with_rotation(Quat::from_euler(EulerRot::XYZ, rx, 0.0, rz)).with_scale(s)));
    put(Capsule3d::new(0.06, 0.09).into(), &toile, [0.0, 0.12, 0.0], 0.0, 0.0, Vec3::new(1.0, 1.0, 0.8));
    put(Sphere::new(0.07).mesh().uv(14, 10), &toile, [0.006, 0.26, 0.0], 0.1, -0.12, Vec3::new(1.0, 0.9, 0.85));
    for (x, a) in [(-0.075, 1.1), (0.078, -1.3)] { put(Capsule3d::new(0.022, 0.07).into(), &toile, [x, 0.15, 0.0], 0.0, a, Vec3::ONE); }
    for (x, a) in [(-0.03, 0.15), (0.034, -0.1)] { put(Capsule3d::new(0.026, 0.07).into(), &toile, [x, 0.02, 0.0], 0.0, a, Vec3::ONE); }
    for x in [-0.026, 0.03] { for s in [-1.0, 1.0] { put(Capsule3d::new(0.004, 0.03).into(), &fil, [x, 0.27, 0.058], 0.0, s * 0.8, Vec3::ONE); } }
    put(Sphere::new(0.01).mesh().uv(6, 4), &fil, [0.01, 0.13, 0.05], 0.0, 0.0, Vec3::ONE); // a button
    let acier = mats.add(StandardMaterial { base_color: hex("d8dce4"), metallic: 0.8, perceptual_roughness: 0.3, ..default() });
    let rouge = mats.add(StandardMaterial { base_color: hex("d8203a"), perceptual_roughness: 0.4, ..default() });
    let pin = [(meshes.add(Mesh::from(Cylinder::new(0.003, 0.11)).translated_by(Vec3::Y * 0.055)), acier), (meshes.add(Sphere::new(0.013).mesh().uv(8, 6).translated_by(Vec3::Y * 0.11)), rouge)];
    info!("armes2: {} objets lus", t.armes.len());
    commands.insert_resource(Modeles { m, poupee, pin });
}

// every body its R wait: a bot's first a while off (vignette.js: every × rnd), the walker's ready (TOHU_R=2: the bots' too, the captures of the walker hit)
fn doter(mut commands: Commands, mut sparks: ResMut<Etincelles>, bots: Query<(Entity, &Bot), Without<Recharge>>) {
    let vite = crate::reglages::lire::<u8>("TOHU_R") == Some(2);
    for (e, b) in &bots { commands.entity(e).insert(Recharge(if b.hors || vite { 0.0 } else { ARME2[b.sp].every * sparks.f() })); }
}

// vignette.js arme2 (the walker's R: its body free, its wait over; aimed with nobody in the crosshair spends nothing) and the bots' (BOT tick: in sight, within reach), then lance2
#[allow(clippy::too_many_arguments)]
fn lancer(mut commands: Commands, time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, sol: Res<Sol>, nv: Res<Niveau>, md: Res<Modeles>, me: Res<Moi>, mut sparks: ResMut<Etincelles>, mut bots: Query<(Entity, &Bot, &mut Vie, &mut Pouvoir, &mut Recharge)>) {
    let dt = time.delta_secs().min(0.1);
    let mut tirs: Vec<(Entity, usize, Option<Entity>)> = vec![]; // (by, its species, its foe)
    let vifs: Vec<(Entity, usize, String, Vec3, f32)> = bots.iter().filter(|(_, b, v, ..)| v.dead.is_none() && !b.hors).map(|(e, b, ..)| (e, b.sp, b.home.clone(), Vec3::new(b.x, b.y, b.z), b.height)).collect();
    for (e, b, v, p, mut r) in &mut bots {
        if b.hors { r.0 = (r.0 - dt).max(0.0); }
        let a = &ARME2[b.sp];
        if v.dead.is_some() { continue; }
        if b.hors { // TOHU_R=1: fired as soon as it can (the captures)
            if !(keys.just_pressed(KeyCode::KeyR) || crate::reglages::lire::<u8>("TOHU_R") == Some(1)) || r.0 > 0.0 || me.corps.is_none() || me.mort.is_some() || me.abri || me.fly || me.en_vol() || me.rush.is_some() || p.k().is_some_and(K::cale) { continue; }
            let (h, eye) = (me.yaw + PI, Vec3::new(me.x, me.eye, me.z));
            let t = vifs.iter().filter(|o| o.1 != b.sp && o.2 != b.home && crate::bots::vue(&sol, eye, o.3 + Vec3::Y * o.4 * 0.55))
                .filter_map(|o| { let d = Vec2::new(o.3.x - me.x, o.3.z - me.z); let l = d.length(); (l < a.r && l > 1e-3).then(|| (o.0, (d.x * h.sin() + d.y * h.cos()) / l)) })
                .filter(|o| o.1 > 0.2f32.cos()).max_by(|p, q| p.1.total_cmp(&q.1)).map(|o| o.0);
            if t.is_none() && a.vise { if keys.just_pressed(KeyCode::KeyR) { crate::hud::annonce("Personne en vue", format!("{} veut un ennemi dans le viseur", if a.w == 0 { "la poupée" } else { "la broche" }), ""); } continue; }
            r.0 = a.every;
            tirs.push((e, b.sp, t));
            continue;
        }
        if v.pause > 0.0 || p.tient() { continue; }
        let Some(c) = b.cible else { continue };
        r.0 -= dt; // vignette.js think: its wait runs only while it fights
        if r.0 > 0.0 || !b.sees { continue; }
        let Some(q) = c.qui else { continue }; // a fennec's fake: not a body
        if (c.x - b.x).hypot(c.z - b.z) >= a.r { continue; }
        r.0 = a.every * nv.act * (1.0 + sparks.f() * 0.5);
        tirs.push((e, b.sp, Some(q)));
    }
    for (by, sp, t) in tirs { // vignette.js lance2
        let Ok((_, b, ..)) = bots.get(by) else { continue };
        if t.and_then(|t| bots.get(t).ok()).is_some_and(|o| o.2.abri) { continue; } // its foe just shielded (its aim from before the M)
        let at = (!b.hors).then(|| Vec3::new(b.x, b.y + b.height * 0.7, b.z));
        let de = if b.hors { Vec3::new(me.x, me.y, me.z) } else { Vec3::new(b.x, b.y, b.z) } + Vec3::Y * b.height * 0.8;
        let vers = t.and_then(|t| bots.get(t).ok()).map_or_else(|| { let h = me.yaw + PI; Vec2::new(me.x + h.sin() * 14.0, me.z + h.cos() * 14.0) }, |o| if o.1.hors { Vec2::new(me.x, me.z) } else { Vec2::new(o.1.x, o.1.z) });
        info!("armes2: {} lance {} sur {:?}", ESPECES[sp], ARME2[sp].nom, t.and_then(|t| bots.get(t).ok()).map(|o| ESPECES[o.1.sp]));
        // the walker struck: its card now (the doll, the file, the spit), or when it lands (the ones thrown in an arc)
        if matches!(ARME2[sp].w, 0 | 3 | 5 | 6) && t.and_then(|t| bots.get(t).ok()).is_some_and(|o| o.1.hors) { crate::hud::subi(SUBI[ARME2[sp].w as usize], sp, Some(ARME2[sp].nom)); }
        match ARME2[sp].w {
            0 => { // the doll, a pin less for a limb gone
                let plan = t.and_then(|t| bots.get(t).ok()).map_or(vec![], |(_, _, v, ..)| (0..6).filter(|&k| v.touchable(EPINGLES[k].pc)).collect());
                let root = commands.spawn((Transform::default(), Visibility::Hidden)).id(); // shown once placed
                for (mh, mt, tr) in &md.poupee { commands.spawn((Mesh3d(mh.clone()), MeshMaterial3d(mt.clone()), *tr, NotShadowCaster, ChildOf(root))); }
                commands.entity(root).insert(EnCours { w: 0, by, t, u: 0.0, n: 0, plan, tige: None });
                sons::joue("arme2.poupee", at);
            }
            5 => { // the spit: the victim held, turning on the embers
                let (root, nodes) = md.placer(&mut commands, "broche");
                commands.entity(root).insert((Visibility::Hidden, EnCours { w: 5, by, t, u: 0.0, n: 0, plan: vec![], tige: md.m["broche"].parts["tige"].first().map(|&i| nodes[i]) }));
                let tp = t.and_then(|t| bots.get(t).ok()).map(|o| (Vec3::new(o.1.x, o.1.y + 1.0, o.1.z), o.1.hors));
                sons::joue("arme2.broche", tp.map_or(at, |(p, hors)| (!hors).then_some(p)));
                if let Some(t) = t && let Ok((_, o, mut v, mut p, _)) = bots.get_mut(t) && v.dead.is_none() && !v.abri {
                    let a = if o.hors { me.yaw + PI } else { o.face.unwrap_or(o.h) };
                    crate::pouvoirs::ensorceler(&mut p, K::Broche, a);
                    if v.pantin { v.loin.push(coups::Loin::Sort { k: K::Broche as u8, by: sp as u8 }); }
                }
            }
            w if FIL.iter().any(|f| f.w == w) => { // the file, out of the caster (or the horn) toward its victim
                let i = FIL.iter().position(|f| f.w == w).unwrap();
                let s = &FIL[i];
                let root = commands.spawn((Transform::default(), Visibility::Inherited)).id();
                let cor = s.cor.then(|| { let (c, _) = md.placer(&mut commands, "cor"); commands.entity(c).insert((ChildOf(root), Visibility::Hidden)); c });
                let p = s.foule / 6;
                commands.entity(root).insert(File { i, by, t, u: 0.0, vers, cor, file: (0..s.foule).map(|k| Un { k, i: k / p, tape: k % p == 0, ..default() }).collect() });
                sons::joue(s.son, at);
            }
            w => if let Some(i) = acc(w) { // thrown in an arc at its victim (or at the ground ahead)
                let s = &ACC[i];
                let (root, nodes) = md.placer(&mut commands, s.objet);
                commands.entity(root).insert((Accroche { i, by, t, u: 0.0, n: 0, k: 0, de, vers, tt: (de.xz().distance(vers) / 16.0).clamp(0.35, 1.1), on: 0.0, off: 0.0, bite: 0.0, air: false,
                    cible: None, trace: None, rel: None, fuite: Vec3::new(1.0, 0.0, 0.0), serre: 0.0, nodes }, Transform::from_translation(de).with_scale(Vec3::splat(s.vol))));
                sons::joue(s.son, at);
            }
        }
    }
}

// where on piece k a spot from the body's front lies: a ray from 2 m before mid along dir into that piece alone (vignette.js skin), its first point, else mid
fn peau(g: &Gabarit, w: &[Option<Mat4>; 7], k: usize, mid: Vec3, dir: Vec3) -> Vec3 {
    let seul: [Option<Mat4>; 7] = std::array::from_fn(|j| if j == k { w[k] } else { None });
    let o = mid - dir * 2.0;
    coups::rayon(g, &seul, o, dir, 4.0).map_or(mid, |(_, t)| o + dir * t)
}
// vignette.js vise: pin E's spot on a body facing f (its piece, the point, the way in); an arm's down toward the hand, in the arm's own frame
fn vise(g: &Gabarit, w: &[Option<Mat4>; 7], f: f32, height: f32, e: &Epingle) -> Option<(usize, Vec3, Vec3)> {
    let (m, mb) = (w[e.pc]?, g.membres[e.pc].as_ref()?);
    let (fx, fz, k3) = (f.sin(), f.cos(), height / 1.5);
    let side = Vec3::new(fz, 0.0, -fx);
    if let Some(bas) = e.bas {
        let l = Vec3::new(mb.c.x + e.off.x * k3, mb.hi.y - (mb.hi.y - mb.lo.y) * bas, mb.c.z);
        let dir = m.transform_vector3(Vec3::new(-e.tilt.x, -e.tilt.y, -1.0)).normalize();
        return Some((e.pc, peau(g, w, e.pc, m.transform_point3(l), dir), dir));
    }
    let dir = (Vec3::new(-fx, 0.0, -fz) - side * e.tilt.x - Vec3::Y * e.tilt.y).normalize();
    Some((e.pc, peau(g, w, e.pc, m.transform_point3(mb.c) + side * e.off.x * k3 + Vec3::Y * e.off.y * k3, dir), dir))
}
fn vie_r(life: f32) -> f32 { (life / 100.0).min(1.0) } // vignette.js vieR: a power never misses, a small body takes a middle one's share

// a power's blow (vignette.js coup2, epingle): kind, damage, its goo, the mark it leaves, its sound and bits (coup2: the head's ×2 undone), the cry's pitch
struct Coup2 { kind: &'static str, dmg: f32, goo: Option<u32>, mark: u8, bits: Option<(u32, &'static str)>, hauteur: f32 }
// on t's spot (its piece, the point, the way in): its sound, bits flying, a short cry, the wound with the power's own mark
#[allow(clippy::too_many_arguments)]
fn frapper(bots: &mut Query<(&Bot, &mut Vie)>, armes: &Armes, gabs: &Gabs, sparks: &mut Etincelles, now: f32, t: Entity, by: usize, spot: (usize, Vec3, Vec3), c: Coup2) -> bool {
    let (pc, p, d) = spot;
    let Ok((b, mut v)) = bots.get_mut(t) else { return false };
    if v.dead.is_some() || !v.touchable(pc) { return false; }
    let at = (!b.hors).then_some(p);
    if let Some((col, son)) = c.bits { sons::joue(son, at); sparks.jaillir(p, col, 7, 1.3); if etincelles::saigne(c.kind).is_some() { sparks.jaillir(p, 0x8a1424, 5, 1.4); } }
    if v.abri { return false; } // vignette.js abrite: the bits fly, nothing more
    sons::avec(format!("cri.{}", ESPECES[b.sp]), at, O { vol: 0.9, hauteur: c.hauteur, ecart: Some(0.25), duree: Some(0.4), ..default() });
    let victim = &armes.especes[b.sp];
    let w = membres(armes, gabs, b, &v);
    let s = Arme { kind: c.kind.into(), damage: if c.bits.is_some() && pc == coups::TETE { c.dmg / 2.0 } else { c.dmg } * vie_r(victim.build.life), goo: c.goo, ..default() };
    let ok = coups::frapper(&mut v, victim, pc, &Coup { s: &s, power: 1.0, v: d, by: Some(by), zone: false });
    if ok && let Some(piece) = w[pc] { v.marquer_ks(pc, piece, &[c.mark], p, d, now, victim.torso_w, sparks.f()); }
    if b.hors { v.push = None; }
    true
}

#[allow(clippy::too_many_arguments)]
fn tic(mut commands: Commands, time: Res<Time>, sol: Res<Sol>, armes: Res<Armes>, gabs: Res<Gabs>, md: Res<Modeles>, me: Res<Moi>, mut sparks: ResMut<Etincelles>,
    mut l: Query<(Entity, &mut EnCours)>, mut trs: Query<(&mut Transform, &mut Visibility)>, mut bots: Query<(&Bot, &mut Vie)>) {
    let (dt, now) = (time.delta_secs().min(0.1), time.elapsed_secs());
    // a body as the powers see it: where, its height, the walker's, its species, where it faces
    let vu = |bots: &Query<(&Bot, &mut Vie)>, e: Option<Entity>| e.and_then(|e| bots.get(e).ok()).filter(|o| o.1.dead.is_none()).map(|(b, _)| (Vec3::new(b.x, b.y, b.z), b.height, b.hors, b.sp, if b.hors { me.yaw + PI } else { b.face.unwrap_or(b.h) }));
    for (e, mut a) in &mut l {
        a.u += dt;
        let (bp, tp) = (vu(&bots, Some(a.by)), vu(&bots, a.t));
        let Ok((mut tr, mut vis)) = trs.get_mut(e) else { continue };
        let fin = |commands: &mut Commands, sparks: &mut Etincelles, p: Vec3| { sparks.jaillir(p, 0xf4f0e6, 14, 1.2); commands.entity(e).despawn(); };
        match a.w {
            0 => { // the doll by its caster's shoulder (the walker's: low on the right of the view), facing it; a jolt at each pin
                let Some((p, h, hors, by, f)) = bp else { fin(&mut commands, &mut sparks, tr.translation); continue };
                let eye = if hors { Vec3::new(me.x, me.eye, me.z) } else { p + Vec3::Y * h };
                let (fx, fz) = (f.sin(), f.cos());
                let q = if hors { Vec3::new(eye.x + fx * 0.9 - fz * 0.42, eye.y - 0.3 + (a.u * 5.0).sin() * 0.02, eye.z + fz * 0.9 + fx * 0.42) }
                    else { Vec3::new(p.x + fx * 0.55 - fz * 0.35, p.y + h * 0.72 + (a.u * 5.0).sin() * 0.03, p.z + fz * 0.55 + fx * 0.35) };
                let s = if hors { 0.8 } else { 1.3 } * (1.0 + (0.25 - (a.u - 0.4 - (a.n as f32 - 1.0) * 0.5)).max(0.0) * 0.9);
                *tr = Transform::from_translation(q).looking_at(q * 2.0 - eye, Vec3::Y).with_scale(Vec3::splat(s)); // its +z to the caster (three.js lookAt)
                *vis = Visibility::Inherited;
                let loin = tp.is_none_or(|o| o.0.xz().distance(p.xz()) >= 45.0);
                if a.n < a.plan.len() && a.u > 0.4 + a.n as f32 * 0.5 && !loin && let (Some((tq, th, thors, _, tf)), Some(t)) = (tp, a.t) {
                    let k = a.plan[a.n];
                    let ep = &EPINGLES[k];
                    let d = Vec3::new(ep.tilt.x, ep.tilt.y, 1.0).normalize();
                    commands.spawn((Mesh3d(md.pin[0].0.clone()), MeshMaterial3d(md.pin[0].1.clone()), Transform::from_translation(ep.doll - d * 0.11 / 3.0).with_rotation(Quat::from_rotation_arc(Vec3::Y, d)), NotShadowCaster, ChildOf(e)))
                        .with_child((Mesh3d(md.pin[1].0.clone()), MeshMaterial3d(md.pin[1].1.clone()), NotShadowCaster));
                    sons::joue("arme2.epingle", (!thors).then_some(tq + Vec3::Y));
                    if crate::bots::vue(&sol, eye, tq + Vec3::Y * th * 0.55) && let Ok((b, v)) = bots.get(t) && let Some(spot) = vise(&gabs.0[b.sp], &membres(&armes, &gabs, b, v), tf, th, ep) { // hidden behind a wall: in the cloth only, the parry
                        frapper(&mut bots, &armes, &gabs, &mut sparks, now, t, by, spot, Coup2 { kind: "pierce", dmg: 6.0, goo: None, mark: blessures::PIN, bits: None, hauteur: 1.2 + k as f32 * 0.06 });
                    }
                    a.n += 1;
                }
                if a.u > 0.4 + a.n as f32 * 0.5 + 0.4 && (a.n >= a.plan.len() || loin) { fin(&mut commands, &mut sparks, q); }
            }
            5 => { // the spit: on the victim, the rod through it turning with it, the embers under it; a burn every 0.4 s, six
                let (Some((q, th, _, _, tf)), Some(t), Some(by)) = (tp.filter(|_| a.u <= 3.0), a.t, bp.map(|o| o.3)) else { fin(&mut commands, &mut sparks, tr.translation); continue };
                let gy = sol.ground_at(q.x, q.z, q.y + 0.5);
                (tr.translation, *vis) = (Vec3::new(q.x, gy, q.z), Visibility::Inherited);
                if let Some(rod) = a.tige && let Ok((mut r, _)) = trs.get_mut(rod) { r.scale.y = ((th + 0.7) / 2.3).max(1.0); r.rotation = Quat::from_rotation_y(tf); }
                if sparks.f() < dt * 40.0 { let (x, z, c) = (sparks.f() - 0.5, sparks.f() - 0.5, if sparks.f() < 0.5 { 0xff7a1a } else { 0xffc040 }); sparks.jaillir(Vec3::new(q.x + x * 0.8, gy + 0.1, q.z + z * 0.8), c, 1, 1.4); }
                if a.n < 6 && a.u > 0.3 + a.n as f32 * 0.4 {
                    let (pc, an) = (ROTIS[a.n], a.n as f32 * 2.2 + 0.4);
                    let dir = Vec3::new(-an.sin(), -0.2, -an.cos()).normalize();
                    let spot = bots.get(t).ok().filter(|(_, v)| v.touchable(pc)).and_then(|(b, v)| { let w = membres(&armes, &gabs, b, v); let c = gabs.0[b.sp].membres[pc].as_ref()?.c; Some((pc, peau(&gabs.0[b.sp], &w, pc, w[pc]?.transform_point3(c), dir), dir)) });
                    let hauteur = 1.1 + sparks.f() * 0.3;
                    if let Some(spot) = spot { frapper(&mut bots, &armes, &gabs, &mut sparks, now, t, by, spot, Coup2 { kind: "melt", dmg: 6.0, goo: Some(0x3a1a0c), mark: blessures::BURN, bits: Some((0xff8a2a, "arme2.grille")), hauteur }); }
                    a.n += 1;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // vignette.js's ARME2 read back: the same weapons, waits and reaches
    #[test]
    fn armes2_comme_le_js() {
        let js = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/js/vignette.js")).unwrap();
        let i = js.find("const ARME2 = {").unwrap();
        let bloc = &js[i..i + js[i..].find("};").unwrap()];
        for (n, a) in ESPECES.iter().zip(&ARME2) {
            let s = format!("{n}: {{ w: {}, nom: \"{}\", every: {}, r: {}", a.w, a.nom, a.every, a.r);
            let j = bloc.find(&s).unwrap_or_else(|| panic!("{s} absent"));
            assert_eq!(bloc[j..].split('}').next().unwrap().contains("vise:"), a.vise, "{n}");
        }
        // ACCROCHE and FILE: each one's numbers, order and blow as the JS's
        let ordre = |o: &[usize; 6]| format!("[{}]", o.map(|k| k.to_string()).join(", "));
        assert!(js.contains(&format!("const MORSURES = {};", ordre(&ACC[0].ordre))));
        for a in &ACC {
            let l = js.lines().skip_while(|l| !l.contains("const ACCROCHE = {")).find(|l| l.trim_start().starts_with(&format!("{}: {{", a.w))).unwrap();
            let suite = js.lines().skip_while(|x| *x != l).take(3).collect::<String>();
            for s in [format!("vol: {}, sc: {}, moi: {}", a.vol, a.sc, a.moi), format!("dure: {}", a.dure), format!("son: \"{}\", pose: \"{}\"", a.son, a.pose),
                format!("{{ kind: \"{}\", damage: {} }}", a.kind, a.dmg), format!("\"{}\", {:#x}", a.frappe, a.bits)] { assert!(suite.contains(&s), "{}: {s}", a.objet); }
            if a.recul > 0.0 { assert!(l.contains(&format!("recul: {}", a.recul)), "{}", a.objet); }
            if a.w != 1 { assert!(l.contains(&format!("ordre: {}", ordre(&a.ordre))), "{}", a.objet); }
            assert_eq!(l.contains("coups: 6"), a.coups == 6);
            for (k, b) in [("secoue: true", a.secoue), ("tremble: true", a.tremble), ("face: true", a.face), ("trace: true", a.trace), ("vibre: true", a.vibre)] { assert_eq!(l.contains(k), b, "{} {k}", a.objet); }
        }
        for f in &FIL {
            let l = js.lines().skip_while(|l| !l.contains("const FILE = {")).find(|l| l.trim_start().starts_with(&format!("{}: {{", f.w))).unwrap();
            let suite = js.lines().skip_while(|x| *x != l).take(3).collect::<String>();
            for s in [format!("sc: {}, moi: {}, recul: {}, v: {}, tourne: {}, depart: {}, ecart: {}, vie: {}", f.sc, f.moi, f.recul, f.v, f.tourne, f.depart, f.ecart, f.vie), format!("ordre: {}, son: \"{}\"", ordre(&f.ordre), f.son),
                format!("{{ kind: \"{}\", damage: {} }}", f.kind, f.dmg), format!("\"{}\", {:#x}", f.frappe, f.bits)] { assert!(suite.contains(&s), "{}: {s}", f.objet); }
            assert_eq!(f.reste.map(|r| format!("reste: {r}")).is_none_or(|r| l.contains(&r)), true);
            assert_eq!(l.contains("cor: true"), f.cor);
            assert_eq!(l.contains(&format!("foule: {}", f.foule)), f.foule != 6);
        }
        assert_eq!(vie_r(60.0), 0.6);
        assert_eq!(vie_r(130.0), 1.0);
    }
}

// vignette.js proie: the next piece in the order still there, its spot (vibre: a little off the pins' each round, hashed from the count; else straight out, centred: the quill's drawing)
#[allow(clippy::too_many_arguments)]
fn proie(k: &mut usize, ordre: &[usize; 6], vibre_: bool, g: &Gabarit, w: &[Option<Mat4>; 7], v: &Vie, f: f32, h: f32) -> Option<Tenu> {
    for _ in 0..6 {
        let e = EPINGLES[ordre[*k % 6]];
        *k += 1;
        let n = *k;
        let e = if vibre_ { Epingle { off: e.off + Vec2::new(vibre(n, 1.0) * 0.06, vibre(n, 2.0) * 0.08), tilt: Vec2::new(e.tilt.x * 0.6 + vibre(n, 3.0) * 0.3, e.tilt.y * 0.5), bas: e.bas.map(|b| b + vibre(n, 4.0) * 0.2), ..e } }
            else { Epingle { off: Vec2::new(0.0, e.off.y), tilt: Vec2::new(0.0, -0.08), ..e } };
        if v.touchable(e.pc) && let Some(t) = vise(g, w, f, h, &e).and_then(|x| tenu(w, x)) { return Some(t); }
    }
    None
}
// vignette.js posture: where a thing on a spot shows. On another, against the spot, recul off it; on the walker, in the eye (the head: in its face; an arm, a leg: low on its side; the torso: low in the middle), looking up at it
// shortcut: the JS puts it by the paw drawn in the eye when that paw is there (its forearms), here always the generic spot
fn posture(sc: f32, smoi: f32, recul: f32, moi: Option<(Vec3, Quat)>, spot: (usize, Vec3, Vec3)) -> (Vec3, Vec3, f32) {
    let (pc, p, d) = spot;
    let Some((cam, q)) = moi else { return (p - d * recul * sc + Vec3::Y * 0.03 * sc, p, sc) };
    let (r, u, f) = (q * Vec3::X, q * Vec3::Y, q * Vec3::NEG_Z);
    if pc == coups::TETE { return (cam + f * 0.3 - u * 0.03, cam, smoi * 1.12); }
    let (leg, cote) = match pc { 4 => (true, 0.3), 5 => (true, -0.3), 2 => (false, 0.3), 3 => (false, -0.3), _ => (false, -0.3) }; // which side: a guess at the JS legs[], arms[] order
    (cam + f * 0.5 + u * if leg { -0.26 } else { -0.12 } + r * cote, cam - u * 0.15, smoi)
}
// vignette.js ACCROCHE's anime: the squirrel's head, tail and legs (run: 1 scurrying to the next piece, 0.25 at work), the dentures' jaw and key, the cactus's arms and squeeze
fn anime(md: &Modeles, a: &mut Accroche, trs: &mut Query<(&mut Transform, &mut Visibility), Without<Accroche>>, run: f32, dt: f32) {
    let (s, u) = (&ACC[a.i], a.u);
    let parts = &md.m[s.objet].parts;
    let mut set = |name: &str, j: usize, f: &dyn Fn(&mut Transform)| if let Some(&i) = parts.get(name).and_then(|v| v.get(j)) && let Ok((mut t, _)) = trs.get_mut(a.nodes[i]) { f(&mut t) };
    match s.w {
        1 => {
            set("head", 0, &|t| t.rotation = Quat::from_rotation_x((u * 38.0).sin() * 0.3));
            set("tail", 0, &|t| t.rotation = Quat::from_euler(EulerRot::XYZ, (u * 9.0).sin() * 0.15, 0.0, (u * 47.0).sin() * 0.25));
            for k in 0..4 { set("legs", k, &|t| t.rotation = Quat::from_rotation_x((u * 26.0 + k as f32 * 1.7).sin() * 0.6 * run)); }
        }
        2 => {
            set("haut", 0, &|t| t.rotation = Quat::from_rotation_x(-0.55 * (u * if run > 0.5 { 14.0 } else { 22.0 }).sin().abs()));
            set("cle", 0, &|t| t.rotation = Quat::from_rotation_x(u * 9.0));
        }
        4 => {
            a.serre = (a.serre - dt * 3.0).max(0.0);
            let (k, sr) = (if a.on > 0.0 { 0.55 + 0.45 * a.serre } else { -0.3 }, a.serre);
            for i in 0..2 { set("bras", i, &|t| t.rotation = Quat::from_rotation_y(if i > 0 { -k } else { k })); }
            set("corps", 0, &|t| t.scale = Vec3::new(1.0 + 0.06 * sr, 1.0 - 0.05 * sr, 1.0 + 0.06 * sr));
        }
        _ => {}
    }
}

// vignette.js armes2's tick for the clinging ones: flying in an arc (homing on its victim), on it its time from spot to spot, a blow every half second; each jump of the victim shakes it; then off it bounds and vanishes in a puff
#[allow(clippy::too_many_arguments)]
fn accrocher(mut commands: Commands, time: Res<Time>, sol: Res<Sol>, armes: Res<Armes>, gabs: Res<Gabs>, md: Res<Modeles>, me: Res<Moi>, mut sparks: ResMut<Etincelles>,
    mut l: Query<(Entity, &mut Accroche, &mut Transform)>, mut trs: Query<(&mut Transform, &mut Visibility), Without<Accroche>>, mut bots: Query<(&Bot, &mut Vie)>) {
    let (dt, now) = (time.delta_secs().min(0.1), time.elapsed_secs());
    let (cam, cq) = (Vec3::new(me.x, me.eye, me.z), Quat::from_euler(EulerRot::YXZ, me.yaw, me.pitch, 0.0));
    for (e, mut a, mut tr) in &mut l {
        a.u += dt;
        let s = &ACC[a.i];
        let by = bots.get(a.by).map_or(0, |o| o.0.sp);
        // the victim alive: its feet, height, walker's, species, facing, in the air; its pieces in the world
        let tc = a.t.and_then(|t| bots.get(t).ok()).filter(|o| o.1.dead.is_none()).map(|(b, v)| {
            let p = if b.hors { Vec3::new(me.x, me.y, me.z) } else { Vec3::new(b.x, b.y, b.z) };
            (p, b.height, b.hors, b.sp, if b.hors { me.yaw + PI } else { b.face.unwrap_or(b.h) }, if b.hors { me.en_l_air() } else { b.y - b.gy > 0.35 }, membres(&armes, &gabs, b, v))
        });
        if a.on == 0.0 && a.off == 0.0 { // flying, tumbling (the cactus upright)
            let k = (a.u / a.tt).min(1.0);
            let to = tc.as_ref().map_or_else(|| Vec3::new(a.vers.x, sol.ground_at(a.vers.x, a.vers.y, a.de.y), a.vers.y), |c| c.0 + Vec3::Y * c.1 * if s.face { 0.0 } else { 0.65 });
            tr.translation = a.de.lerp(to, k) + Vec3::Y * 4.0 * (1.0 + a.tt * 1.5) * k * (1.0 - k);
            tr.rotation = if s.face { Quat::IDENTITY } else { Quat::from_rotation_x(a.u * 12.0) };
            if k < 1.0 { continue; }
            tr.rotation = Quat::IDENTITY;
            match (&tc, a.t) {
                (Some(c), Some(t)) => {
                    (a.on, a.bite, a.air) = (s.dure, 0.25, c.5);
                    if !s.face && let Ok((_, v)) = bots.get(t) { a.cible = proie(&mut a.k, &s.ordre, s.vibre, &gabs.0[c.3], &c.6, v, c.4, c.1); }
                    sons::avec(s.pose, (!c.2).then_some(c.0 + Vec3::Y), O { vol: 1.4, hauteur: 1.3, ..default() });
                    if c.2 { crate::hud::subi(SUBI[s.w as usize], by, Some(ARME2[by].nom)); }
                }
                _ => a.off = 1.2,
            }
        }
        if a.off == 0.0 {
            let (Some((q, th, moi, sp, f, air, w)), Some(t)) = (tc, a.t) else { // dead or gone: off it bounds
                let d = a.rel.map_or(Vec2::X, |r| r.1.xz().normalize_or(Vec2::X));
                (a.on, a.off, a.fuite) = (0.0, 1.2, Vec3::new(d.x, 4.0, d.y));
                continue;
            };
            let g = &gabs.0[sp];
            let o = if moi { cam } else { q };
            if !s.face && a.cible.is_none_or(|c| bots.get(t).is_ok_and(|(_, v)| !v.touchable(c.pc))) && let Ok((_, v)) = bots.get(t) { a.cible = proie(&mut a.k, &s.ordre, s.vibre, g, &w, v, f, th); }
            if !s.face && a.cible.is_none() { a.on = dt; }
            else {
                let eye = moi.then_some((cam, cq));
                let (mut to, mut look, sc) = if s.face { // before its victim, its arms round it; on the walker, low before the eye, looking up at it
                    if moi { (cam + cq * Vec3::NEG_Z * 0.5 - cq * Vec3::Y * 0.95 * s.moi, cam, s.moi) }
                    else { let hk = th / 1.5; (q + Vec3::new(f.sin(), 0.0, f.cos()) * 0.3 * hk, q, s.sc * hk) }
                } else { sur(&w, if s.trace { a.trace.or(a.cible) } else { a.cible }.unwrap()).map_or((tr.translation, q, s.sc), |sp| posture(s.sc, s.moi, s.recul, eye, sp)) };
                if s.trace && !moi && let Some((_, _, d)) = a.trace.and_then(|c| sur(&w, c)) { // drawing it, left to right
                    let (rt, ph) = (d.cross(Vec3::Y).normalize_or_zero(), 1.0 - a.bite.max(0.0) / 0.5);
                    to += rt * (ph - 0.5) * 0.1 + Vec3::Y * (ph * 30.0).sin() * 0.02;
                    look = to + d;
                }
                if a.rel.is_none_or(|r| r.0 != moi) { a.rel = Some((moi, tr.translation - o)); }
                let (go, rel) = (to - o, a.rel.unwrap().1);
                let far = rel.distance(go);
                let rel = rel.lerp(go, 1.0 - (-dt * 14.0).exp());
                a.rel = Some((moi, rel));
                tr.translation = o + rel;
                if tr.translation.distance_squared(look) > 1e-8 { tr.rotation = Transform::from_translation(tr.translation).looking_at(tr.translation * 2.0 - look, Vec3::Y).rotation; } // its +z to the spot (three.js lookAt)
                if s.tremble { tr.rotation *= Quat::from_rotation_z((a.u * 30.0).sin() * 0.15); }
                tr.scale = Vec3::splat(tr.scale.x + (sc - tr.scale.x) * (1.0 - (-dt * 10.0).exp()));
                anime(&md, &mut a, &mut trs, if far > 0.04 { 1.0 } else { 0.25 }, dt);
            }
            if s.secoue && air && !a.air { a.on -= 1.5; sparks.jaillir(tr.translation, 0xc8642a, 6, 1.0); }
            a.air = air;
            a.bite -= dt;
            if a.bite <= 0.0 {
                a.bite = 0.5;
                let c = if s.face { // the cactus squeezes the piece of its turn, from the front
                    let e = EPINGLES[s.ordre[a.k % 6]];
                    a.k += 1;
                    bots.get(t).ok().filter(|(_, v)| v.touchable(e.pc)).and_then(|_| vise(g, &w, f, th, &Epingle { tilt: Vec2::new(0.0, -0.1), ..e })).and_then(|x| tenu(&w, x))
                } else { a.cible };
                if s.face { a.serre = 1.0; }
                if let Some(spot) = c.and_then(|c| sur(&w, c)) {
                    let hauteur = 1.1 + (vibre(a.k + a.n + spot.0, 5.0) + 0.5) * 0.3;
                    let ok = frapper(&mut bots, &armes, &gabs, &mut sparks, now, t, by, spot, Coup2 { kind: s.kind, dmg: s.dmg, goo: None, mark: s.mark, bits: Some((s.bits, s.frappe)), hauteur });
                    if ok && s.face && let Ok((b, mut v)) = bots.get_mut(t) && v.dead.is_none() && let (Some(m), Some(mb)) = (w[spot.0], g.membres[spot.0].as_ref()) { // two spines more in, three off the cactus
                        for j in 0..2 {
                            let off = Vec3::new(vibre(a.n, 6.0 + j as f64) * 0.1, vibre(a.n, 8.0 + j as f64) * 0.14, vibre(a.n, 10.0 + j as f64) * 0.1);
                            let p = peau(g, &w, spot.0, m.transform_point3(mb.c) + off, spot.2);
                            v.marquer_ks(spot.0, m, &[blessures::QUILL], p, spot.2, now, armes.especes[b.sp].torso_w, sparks.f());
                        }
                        let mut n = 0;
                        for &i in md.m[s.objet].parts.get("epines").into_iter().flatten() {
                            if n < 3 && let Ok((_, mut vis)) = trs.get_mut(a.nodes[i]) && *vis != Visibility::Hidden { *vis = Visibility::Hidden; n += 1; }
                        }
                    }
                }
                a.n += 1;
                a.trace = c;
                if !s.face && let Ok((_, v)) = bots.get(t) { a.cible = proie(&mut a.k, &s.ordre, s.vibre, g, &w, v, f, th); }
            }
            a.on -= dt;
            if a.on <= 0.0 || (a.n >= s.coups && a.bite < 0.05) {
                let d = (tr.translation - q).xz().normalize_or(Vec2::X);
                (a.on, a.off, a.fuite) = (0.0, 1.2, Vec3::new(d.x, 4.0, d.y));
            }
            continue;
        }
        // off: it bounds away and vanishes in a puff
        a.fuite.y -= 18.0 * dt;
        let p = tr.translation + Vec3::new(a.fuite.x, 0.0, a.fuite.z) * 6.0 * dt;
        tr.translation = Vec3::new(p.x, sol.ground_at(p.x, p.z, p.y).max(p.y + a.fuite.y * dt), p.z);
        tr.rotation = Quat::from_rotation_y(a.fuite.x.atan2(a.fuite.z));
        if s.face { anime(&md, &mut a, &mut trs, 1.0, dt); }
        a.off -= dt;
        if a.off <= 0.0 { sparks.jaillir(tr.translation, 0xf4f0e6, 14, 1.2); commands.entity(e).despawn(); }
    }
}

// vignette.js armes2's tick for the files (FILE): the horn at the caster's mouth till the last is out of its bell, then each out in turn, on the ground toward the victim; the ones for a piece hop onto it
#[allow(clippy::too_many_arguments)]
fn filer(mut commands: Commands, time: Res<Time>, sol: Res<Sol>, armes: Res<Armes>, gabs: Res<Gabs>, md: Res<Modeles>, me: Res<Moi>, mut sparks: ResMut<Etincelles>,
    mut l: Query<(Entity, &mut File)>, mut trs: Query<(&mut Transform, &mut Visibility)>, mut bots: Query<(&Bot, &mut Vie)>) {
    let (dt, now) = (time.delta_secs().min(0.1), time.elapsed_secs());
    let (cam, cq) = (Vec3::new(me.x, me.eye, me.z), Quat::from_euler(EulerRot::YXZ, me.yaw, me.pitch, 0.0));
    for (e, mut a) in &mut l {
        a.u += dt;
        let s = &FIL[a.i];
        let corps = |bots: &Query<(&Bot, &mut Vie)>, e: Entity| bots.get(e).ok().filter(|o| o.1.dead.is_none()).map(|(b, v)| {
            (if b.hors { Vec3::new(me.x, me.y, me.z) } else { Vec3::new(b.x, b.y, b.z) }, b.height, b.hors, b.sp, if b.hors { me.yaw + PI } else { b.face.unwrap_or(b.h) }, membres(&armes, &gabs, b, v))
        });
        let (Some(bc), tc) = (corps(&bots, a.by), a.t.and_then(|t| corps(&bots, t))) else { commands.entity(e).despawn(); continue }; // the caster dead: the file gone
        let (fx, fz) = (bc.4.sin(), bc.4.cos());
        let cor = a.cor.and_then(|c| { // the war horn at the caster's mouth (in the eye: low and off to one side, the bell curling up into the corner)
            let bouche = (!bc.2).then(|| vise(&gabs.0[bc.3], &bc.5, bc.4, bc.1, &Epingle { pc: coups::TETE, doll: Vec3::ZERO, off: Vec2::new(0.0, -0.17), tilt: Vec2::ZERO, bas: None })).flatten().map(|v| v.1);
            let p = if bc.2 { cam + Vec3::new(fx * 0.05 + fz * 0.04, -0.13, fz * 0.05 - fx * 0.04) } else { bouche.unwrap_or(bc.0 + Vec3::new(fx * 0.2, bc.1 * 0.85, fz * 0.2)) };
            let ct = Transform::from_translation(p).with_rotation(Quat::from_euler(EulerRot::YXZ, fx.atan2(fz) + if bc.2 { 0.75 } else { 0.6 }, if bc.2 { 0.0 } else { -0.25 } + (a.u * 20.0).sin() * 0.01, 0.0))
                .with_scale(Vec3::splat(if bc.2 { 0.4 } else { bc.1 / 1.5 }));
            let (mut tr, mut vis) = trs.get_mut(c).ok()?;
            (*tr, *vis) = (ct, if a.u < s.depart + a.file.len() as f32 * s.ecart + 0.3 { Visibility::Inherited } else { Visibility::Hidden });
            Some(ct)
        });
        let n = a.file.len();
        let (au, vers, t) = (a.u, a.vers, a.t);
        for m in a.file.iter_mut() {
            m.u += dt;
            if m.et == 4 { continue; }
            let pop = |m: &mut Un, commands: &mut Commands, sparks: &mut Etincelles, trs: &Query<(&mut Transform, &mut Visibility)>| {
                if let Some((r, _)) = m.r.take() { if let Ok((tr, _)) = trs.get(r) { sparks.jaillir(tr.translation, 0xf4f0e6, 12, 1.1); } commands.entity(r).despawn(); }
                m.et = 4;
            };
            if m.et == 0 {
                if au < s.depart + m.k as f32 * s.ecart { continue; }
                let (r, nodes) = md.placer(&mut commands, s.objet);
                commands.entity(r).insert(ChildOf(e));
                let p = cor.map_or(bc.0 + Vec3::new(fx * 0.7, 0.0, fz * 0.7), |c| c.transform_point(Vec3::new(0.0, 0.3, 0.885)));
                m.yaw = tc.as_ref().map_or(fx.atan2(fz), |q| (q.0.x - p.x).atan2(q.0.z - p.z) + if m.tape { 0.0 } else { vibre(m.k, 7.0) * 0.7 });
                (m.et, m.u, m.x, m.z) = (1, 0.0, p.x, p.z);
                let sc = s.sc * if m.tape { 1.0 } else { 0.9 + (vibre(m.k, 9.0) + 0.5) * 0.7 };
                commands.entity(r).insert(Transform::from_xyz(p.x, sol.ground_at(p.x, p.z, p.y + 1.0), p.z).with_scale(Vec3::splat(sc)));
                m.r = Some((r, nodes));
                continue; // placed next frame
            }
            let Some((r, nodes)) = m.r.clone() else { continue };
            let Ok((g, _)) = trs.get(r) else { continue };
            let gp = g.translation;
            if m.et == 1 { // on the ground toward the victim (or the spot aimed at), turning as fast as it can; the crowd grazes it, one side or the other, then rolls on
                let (mut tx, mut tz) = tc.as_ref().map_or((vers.x, vers.y), |q| (q.0.x, q.0.z));
                if !m.tape && m.passe.is_none() {
                    let l = (tx - m.x).hypot(tz - m.z).max(1e-6);
                    let (px, pz, o) = ((tz - m.z) / l, -(tx - m.x) / l, if vibre(m.k, 7.0) < 0.0 { -1.0 } else { 1.0 } * (0.6 + (vibre(m.k, 8.0) + 0.5) * 1.8));
                    (tx, tz) = (tx + px * o, tz + pz * o);
                    if (tx - m.x).hypot(tz - m.z) < 1.0 { m.passe = Some(m.u); }
                }
                let (dx, dz) = (tx - m.x, tz - m.z);
                let d = dx.hypot(dz);
                let mut dy = if m.tape || m.passe.is_none() { dx.atan2(dz) - m.yaw } else { 0.0 };
                dy -= (dy / (2.0 * PI)).round() * 2.0 * PI;
                m.yaw += dy.clamp(-s.tourne * dt, s.tourne * dt);
                (m.x, m.z) = (m.x + m.yaw.sin() * s.v * dt, m.z + m.yaw.cos() * s.v * dt);
                if let Ok((mut g, _)) = trs.get_mut(r) {
                    g.translation = Vec3::new(m.x, sol.ground_at(m.x, m.z, gp.y + 0.5) + if s.cor { (m.u * 7.0).sin().abs() * 0.25 } else { 0.0 }, m.z);
                    g.rotation = Quat::from_rotation_y(m.yaw);
                }
                anime_file(s, m, &nodes, &md, &mut trs, true, dt);
                if m.u > if m.tape { s.vie } else { s.vie.min(m.passe.unwrap_or(99.0) + 1.5) } || (tc.is_none() && d < 0.8 && m.tape) { pop(m, &mut commands, &mut sparks, &trs); }
                else if m.tape && let (Some(q), Some(t)) = (&tc, t) && d < 0.9 + gabs.0[q.3].reach * 0.5 {
                    let e = EPINGLES[s.ordre[m.i]];
                    let mut k = m.i;
                    m.c = bots.get(t).ok().and_then(|(_, v)| vise(&gabs.0[q.3], &q.5, q.4, q.1, &Epingle { tilt: Vec2::new(vibre(m.i, 3.0) * 0.4, -0.1), ..e }).filter(|_| v.touchable(e.pc)).and_then(|x| tenu(&q.5, x))
                        .or_else(|| proie(&mut k, &s.ordre, false, &gabs.0[q.3], &q.5, v, q.4, q.1)));
                    if m.c.is_some() { (m.et, m.j, m.from) = (2, 0.0, gp); } else { pop(m, &mut commands, &mut sparks, &trs); }
                }
                continue;
            }
            let (Some(q), Some(t), Some(c)) = (&tc, t, m.c) else { pop(m, &mut commands, &mut sparks, &trs); continue };
            let Some(spot) = bots.get(t).ok().filter(|(_, v)| v.touchable(c.pc)).and_then(|_| sur(&q.5, c)) else { pop(m, &mut commands, &mut sparks, &trs); continue };
            let (to, look, sc) = posture(s.sc, s.moi, s.recul, q.2.then_some((cam, cq)), spot);
            let regarde = |g: &mut Transform| if g.translation.distance_squared(look) > 1e-8 { g.rotation = Transform::from_translation(g.translation).looking_at(g.translation * 2.0 - look, Vec3::Y).rotation; };
            if m.et == 2 { // the hop onto its piece
                m.j = (m.j + dt / 0.28).min(1.0);
                if let Ok((mut g, _)) = trs.get_mut(r) { g.translation = m.from.lerp(to, m.j) + Vec3::Y * (m.j * PI).sin() * 0.35; regarde(&mut g); g.scale = Vec3::splat(s.sc + (sc - s.sc) * m.j); }
                if m.j >= 1.0 {
                    let hauteur = 1.1 + (vibre(m.i + m.k + spot.0, 5.0) + 0.5) * 0.3;
                    frapper(&mut bots, &armes, &gabs, &mut sparks, now, t, bc.3, spot, Coup2 { kind: s.kind, dmg: s.dmg, goo: None, mark: s.mark, bits: Some((s.bits, s.frappe)), hauteur });
                    if s.kind == "freeze" && (spot.0 == coups::TETE || spot.0 == coups::TORSE) && let Ok((_, mut v)) = bots.get_mut(t) { v.bouts[spot.0].frozen = 0.0; } // not the head nor the torso: a death at the next blow was too much
                    m.u = 0.0;
                    if s.reste.is_some() { m.et = 3; } else { let b = (to - look).with_y(0.0).normalize_or(Vec3::X); (m.et, m.vy, m.back) = (5, 3.5, b); }
                }
                continue;
            }
            if m.et == 3 { // hugging, shivering
                if let Ok((mut g, _)) = trs.get_mut(r) { g.translation = to; regarde(&mut g); g.scale = Vec3::splat(sc); }
                anime_file(s, m, &nodes, &md, &mut trs, false, dt);
                if m.u > s.reste.unwrap_or(0.0) { pop(m, &mut commands, &mut sparks, &trs); }
                continue;
            }
            m.vy -= 14.0 * dt; // off it bounces
            if let Ok((mut g, _)) = trs.get_mut(r) { g.translation += m.back * 3.0 * dt + Vec3::Y * m.vy * dt; }
            anime_file(s, m, &nodes, &md, &mut trs, false, dt);
            if m.u > 0.7 { pop(m, &mut commands, &mut sparks, &trs); }
        }
        if a.file.iter().all(|m| m.et == 4) && a.u > s.depart + 6.0 * s.ecart && n > 0 { commands.entity(e).despawn(); }
    }
}
// vignette.js FILE's anime: the baby waddling (va), its wings out, or hugging, shivering, its wings round the piece; the wheel rolling
fn anime_file(s: &Fil, m: &mut Un, nodes: &[Entity], md: &Modeles, trs: &mut Query<(&mut Transform, &mut Visibility)>, va: bool, dt: f32) {
    let parts = &md.m[s.objet].parts;
    let u = m.u;
    let mut set = |name: &str, j: usize, f: &dyn Fn(&mut Transform)| if let Some(&i) = parts.get(name).and_then(|v| v.get(j)) && let Ok((mut t, _)) = trs.get_mut(nodes[i]) { f(&mut t) };
    if s.w == 6 { m.roule += dt * if va { 8.0 / 0.15 } else { 4.0 }; let r = m.roule; set("roue", 0, &|t| t.rotation = Quat::from_rotation_x(r)); return; }
    set("ailes", 0, &|t| t.rotation = Quat::from_euler(EulerRot::XYZ, if va { 0.0 } else { -1.1 }, 0.0, -(if va { 0.3 + (u * 14.0).sin() * 0.2 } else { -0.7 })));
    set("ailes", 1, &|t| t.rotation = Quat::from_euler(EulerRot::XYZ, if va { 0.0 } else { -1.1 }, 0.0, if va { 0.3 + (u * 14.0).sin() * 0.2 } else { -0.7 }));
    if let Ok((mut g, _)) = trs.get_mut(nodes[0]) { if va { g.rotation *= Quat::from_rotation_z((u * 14.0).sin() * 0.18); } else { g.rotation *= Quat::from_rotation_z((u * 40.0).sin() * 0.04); } }
}
