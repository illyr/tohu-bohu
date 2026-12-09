// Tohu-Bohu, the god of the centre (jeu/monstres.js dieu, vignette.js): a fat lilac hippo lying where the fountain was, wearing the four regions,
// from assets/dieu.bin (outils/exporter-monstres.mjs). He breathes and dozes; his acts are played from anywhere by dieu::joue (the dangers' moods,
// salle/film.rs's intro and feast), each with its sound; dieu::teinte turns his fur toward a colour (the winners' at the feast), by his vertex colours.
// The captures: TOHU_DIEU=<act> plays it over and over, the eye 14 m before his face (TOHU_DIEU=1: idle; TOHU_DIEU=0: no god, to weigh him).
mod actes;

use bevy::{asset::RenderAssetUsages, camera::visibility::RenderLayers, light::{NotShadowCaster, NotShadowReceiver}, prelude::*};
use serde::Deserialize;
use std::collections::{HashMap, VecDeque};
use crate::monde::{construire::{mat_nu, Lieu}, fichier::{self, Geo, Mat}, ombre::MOBILE, MondeMat};
use actes::J;

// what the domains ask this frame: acts to play one after the other (replacing the queue), the fur's colour and weight
enum Ordre { Joue(Vec<String>), Teinte(Color, f32) }
static ORDRES: std::sync::Mutex<Vec<Ordre>> = std::sync::Mutex::new(Vec::new());
fn ordre(o: Ordre) { if let Ok(mut f) = ORDRES.lock() && f.len() < 64 { f.push(o); } }
pub fn joue(actes: &[&str]) { ordre(Ordre::Joue(actes.iter().map(|a| a.to_string()).collect())); }
pub fn teinte(c: Color, k: f32) { ordre(Ordre::Teinte(c, k)); }

// each act's sound (vignette.js BRUIT_DIEU)
const BRUIT: [(&str, &str); 7] = [("baille", "dieu.baille"), ("rit", "dieu.rit"), ("rote", "dieu.rote"), ("eternue", "dieu.eternue"), ("applaudit", "dieu.claque"), ("tape", "dieu.tape"), ("roule", "dieu.roule")];
const PEAU: &str = "A993C0"; // his fur, whose vertices the tint moves

#[derive(Deserialize)]
struct Tete { geometries: Vec<Geo>, materials: Vec<Mat>, dieu: DieuF }
#[derive(Deserialize)]
struct DieuF { nodes: Vec<NoeudF>, joints: HashMap<String, Vec<usize>>, epaule: [[f32; 3]; 2] }
#[derive(Deserialize)]
struct NoeudF { parent: i32, pos: [f32; 3], rot: [f32; 4], scale: [f32; 3], visible: bool, mesh: Option<MeshF> }
#[derive(Deserialize)]
struct MeshF { geo: usize, mat: usize, cast: bool }

#[derive(Resource)]
pub struct Dieu { u: f32, acte: Option<String>, s: f32, file: VecDeque<String>, ents: Vec<Entity>, rest: Vec<Transform>, j: J,
    peau: Vec<(Handle<Mesh>, Vec<[f32; 4]>, Vec<f32>)>, tint: (Color, f32) } // peau: each fur mesh, its own colours, each vertex's nearness to the fur

pub struct DieuPlugin;
impl Plugin for DieuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, poser.after(crate::monde::charger)).add_systems(Update, (tick, essai)); // with the world, as in the JS (the audit's views see him too)
    }
}

fn poser(mut commands: Commands, lieu: Res<Lieu>, mut meshes: ResMut<Assets<Mesh>>, mut mondes: ResMut<Assets<MondeMat>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    if crate::reglages::lire::<String>("TOHU_DIEU").as_deref() == Some("0") { return; }
    let f: fichier::Fichier<Tete> = fichier::lire(&format!("{}/dieu.bin", crate::ASSETS));
    let t = &f.monde;
    // profond (a no-op on an opaque, depth already written): his own pipeline key, out of the still world's batches; in them, moving, he cost 4 ms GPU
    // on the laptop whatever his shading (09/12: even a 320-triangle butterfly 1.6 ms; the same draw in its own batch ≈ 0)
    let mat_of: Vec<Handle<MondeMat>> = t.materials.iter().map(|m| { let mut x = mat_nu(m, &lieu); x.extension.profond = true; mondes.add(x) }).collect();
    let ombre = mats.add(StandardMaterial::default());
    let c0 = LinearRgba::from(Srgba::hex(PEAU).unwrap());
    let (mut ents, mut rest, mut peau) = (vec![], vec![], vec![]);
    for n in &t.dieu.nodes {
        let tr = Transform { translation: Vec3::from(n.pos), rotation: Quat::from_array(n.rot), scale: Vec3::from(n.scale) };
        let mut e = commands.spawn((tr, if n.visible { Visibility::Inherited } else { Visibility::Hidden }));
        if n.parent >= 0 { e.insert(ChildOf(ents[n.parent as usize])); }
        if let Some(x) = &n.mesh {
            let mt = &t.materials[x.mat];
            let mut m = fichier::mesh(&f, &t.geometries[x.geo], None, mt.vcol, mt.flat);
            let cols: Option<Vec<[f32; 4]>> = match m.attribute(Mesh::ATTRIBUTE_COLOR) { Some(bevy::mesh::VertexAttributeValues::Float32x4(c)) => Some(c.clone()), _ => None };
            let fur = cols.map(|c| { let w: Vec<f32> = c.iter().map(|v| ((0.16 - Vec3::new(v[0] - c0.red, v[1] - c0.green, v[2] - c0.blue).length()) / 0.08).clamp(0.0, 1.0)).collect(); (c, w) })
                .filter(|(_, w)| w.iter().any(|&w| w > 0.0));
            if fur.is_some() { m.asset_usage = RenderAssetUsages::default(); } // kept on this side too: the tint rewrites its colours
            let mh = meshes.add(m);
            if let Some((c, w)) = fur { peau.push((mh.clone(), c, w)); }
            e.insert((Mesh3d(mh.clone()), MeshMaterial3d(mat_of[x.mat].clone()), NotShadowCaster)); // he moves: casts on the moving things' map (as the monsters)
            if x.cast { e.with_children(|c| { c.spawn((Mesh3d(mh), MeshMaterial3d(ombre.clone()), RenderLayers::layer(MOBILE), NotShadowReceiver)); }); }
        }
        ents.push(e.id());
        rest.push(tr);
    }
    let js = &t.dieu.joints;
    let at = |k: &str, i: usize| js.get(k).and_then(|v| v.get(i).copied()).unwrap_or_else(|| panic!("dieu.bin : articulation {k}[{i}] absente"));
    let two = |k: &str| [at(k, 0), at(k, 1)];
    let j = J { roule: at("roule", 0), assis: at("assis", 0), tete: at("tete", 0), machoire: at("machoire", 0), pompon: at("pompon", 0), queue: at("queue", 0),
        oeil: two("oeil"), cuisse: two("cuisse"), papillons: [at("papillons", 0), at("papillons", 1), at("papillons", 2)], ep: two("epaule"), co: two("coude"), po: two("pouce"),
        abs: t.dieu.epaule.map(Vec3::from) };
    info!("dieu: Tohu-Bohu couché au centre, {} nœuds, {} morceaux de fourrure", ents.len(), peau.len());
    commands.insert_resource(Dieu { u: 4.0, acte: None, s: 0.0, file: VecDeque::new(), ents, rest, j, peau, tint: (Color::WHITE, 0.0) });
}

// each frame: the orders, the act's clock (the next one in the queue, its sound), his pose, his fur
fn tick(time: Res<Time>, d: Option<ResMut<Dieu>>, eye: Query<&GlobalTransform, With<crate::camera::Oeil>>, mut nodes: Query<&mut Transform>, mut meshes: ResMut<Assets<Mesh>>) {
    let Some(mut d) = d else { return };
    let dt = time.delta_secs().min(0.1);
    let mut debut = None;
    for o in ORDRES.lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default() {
        match o {
            Ordre::Joue(a) => { let mut q: VecDeque<String> = a.into(); d.acte = q.pop_front(); d.s = 0.0; d.file = q; debut = d.acte.clone(); }
            Ordre::Teinte(c, k) => if (c, k) != d.tint { d.tint = (c, k); tinter(&d, &mut meshes); },
        }
    }
    d.u += dt;
    if d.acte.is_none() && let Some(a) = crate::reglages::lire::<String>("TOHU_DIEU").filter(|a| actes::duree(a).is_some()) { d.acte = Some(a); debut = d.acte.clone(); }
    if let Some(a) = d.acte.clone() {
        d.s += dt;
        if d.s > actes::duree(&a).unwrap_or(0.0) { d.acte = d.file.pop_front(); d.s = 0.0; debut = d.acte.clone(); }
    }
    if let Some(a) = debut && let Some(&(_, k)) = BRUIT.iter().find(|b| b.0 == a) { // heard positioned near him, else flat and softer
        let near = eye.single().is_ok_and(|g| g.translation().xz().length() < 40.0);
        if near { crate::sons::avec(k, Some(Vec3::new(0.0, 2.0, 0.0)), crate::sons::O { r: Some(14.0), ..default() }); } else { crate::sons::avec(k, None, crate::sons::O { vol: 0.45, ..default() }); }
        info!("dieu: {a}");
    }
    let mut n = d.rest.clone();
    actes::poser(&d.j, &mut n, d.u, d.acte.as_deref(), d.s);
    for (k, &e) in d.ents.iter().enumerate().skip(1) {
        if let Ok(mut tr) = nodes.get_mut(e) && *tr != n[k] { *tr = n[k]; }
    }
}

// TOHU_DIEU: the eye before his face, a little from his left, held there (the walker's own eye would come back)
fn essai(me: Option<ResMut<crate::marche::Moi>>, sol: Option<Res<crate::marche::sol::Sol>>) {
    let (Some(mut me), Some(sol)) = (me, sol) else { return };
    if crate::reglages::lire::<String>("TOHU_DIEU").is_none_or(|a| a == "0") { return; }
    let (from, to) = (Vec3::new(-4.0, sol.ground_at(0.0, 0.0, f32::INFINITY) + 5.5, -19.5), Vec3::new(0.0, 4.0, -6.0));
    let d = to - from;
    me.vue(&sol, from.x, from.z, (-d.x).atan2(-d.z), d.y.atan2(d.x.hypot(d.z)), Some(from.y));
}

// the fur's vertices mixed toward the colour by k × their nearness (k 0: his own colours back)
fn tinter(d: &Dieu, meshes: &mut Assets<Mesh>) {
    let t = LinearRgba::from(d.tint.0);
    for (h, c, w) in &d.peau {
        let Some(mut m) = meshes.get_mut(h) else { continue };
        let cols: Vec<[f32; 4]> = c.iter().zip(w).map(|(v, &w)| { let q = w * d.tint.1; [v[0] + (t.red - v[0]) * q, v[1] + (t.green - v[1]) * q, v[2] + (t.blue - v[2]) * q, v[3]] }).collect();
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, cols);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // the acts pose without NaN, the thumb up points up, the roll turns him over
    #[test]
    fn actes() {
        let j = J { roule: 1, assis: 2, tete: 3, machoire: 4, pompon: 5, queue: 6, oeil: [7, 8], cuisse: [9, 10], papillons: [11, 12, 13], ep: [14, 15], co: [16, 17], po: [18, 19],
            abs: [Vec3::new(-1.7, 1.35, -1.5), Vec3::new(1.7, 1.35, -1.5)] };
        for (a, dur) in actes::ACTES {
            for k in 0..20 {
                let mut n = vec![Transform::default(); 20];
                actes::poser(&j, &mut n, 3.0, Some(a), dur * k as f32 / 20.0);
                assert!(n.iter().all(|t| t.rotation.is_finite() && t.translation.is_finite() && t.scale.is_finite()), "{a} à {k}");
            }
        }
        let mut n = vec![Transform::default(); 20];
        actes::poser(&j, &mut n, 3.0, Some("pouce"), 1.4);
        let up = n[14].rotation * n[18].rotation * Vec3::new(0.4, 0.15, -0.4).normalize();
        assert!(up.y > 0.95, "le pouce vers le ciel : {up}");
        actes::poser(&j, &mut n, 3.0, Some("roule"), 1.9);
        assert!(n[1].rotation.to_euler(EulerRot::XYZ).2 > 1.5, "sur le dos");
    }
}
