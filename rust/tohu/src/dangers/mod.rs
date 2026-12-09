// The territories' dangers (vignette.js, « the territories' dangers »): the mountain's gusts, the cold's icicles, the countryside's waves (kit.surf),
// from assets/dangers.json (outils/exporter-dangers.mjs). A territory's own are spared its icicles. They act on the walker only, as in the JS.
// The map's five danger zones (vignette.js RISQUE): zones.rs.
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    mesh::{MeshVertexAttribute, VertexAttributeValues},
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError, VertexFormat},
    shader::ShaderRef,
};
use serde::Deserialize;
use crate::{bots::Bot, marche::{sol::Sol, Moi}, monde::{construire::Lieu, hash}, regles::ZONES, tirs::{coups::{Chute, Fait, Mal, Vie}, voile::Voile}};

const GUST: f32 = 9.0; // every 9 s: a second of streaks rising, then 1.8 s of blast eastward, off the world's edge
const BLAST: f32 = 4.5; // m/s on the walker

// the gusts' clock; push: the blast now (m/s eastward), only while the walker is in the mountain (as the JS: shots bend only then too)
#[derive(Resource, Default)]
pub struct Rafale { t: f32, on: f32, pub push: f32 }
impl Rafale {
    pub fn tick(&mut self, dt: f32, windy: bool) {
        self.t = (self.t + dt) % GUST;
        let want = if self.t < 1.0 { 0.3 * self.t } else if self.t < 2.8 { 1.0 } else { 0.0 }; // the warning, then the blast
        self.on += (want - self.on) * (dt * 4.0).min(1.0);
        self.push = if windy && self.t >= 1.0 && self.t < 2.8 { BLAST } else { 0.0 };
    }
}

// vignette.js wind: 260 white dashes, each a ribbon crossed flat and upright, wrapped in a 60 × 14 × 60 m box round the eye, blown east at 26 m/s
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Traits {
    #[uniform(0)]
    pub amount: Vec4, // x: how strong (0 out of the mountain)
}
impl Material for Traits {
    fn vertex_shader() -> ShaderRef { "embedded://tohu/dangers/rafale.wesl".into() }
    fn fragment_shader() -> ShaderRef { "embedded://tohu/dangers/rafale.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Blend }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        Ok(())
    }
}

// the waves (kit.surf): the crests' vertices as the JS lays them, the shader rolls them in and curls them; fog as the water's (sRGB values, linear at the end)
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Vague {
    #[uniform(0)]
    pub fog: Vec4,
    #[uniform(0)]
    pub fog_range: Vec4,
}
const SPOT: MeshVertexAttribute = MeshVertexAttribute::new("Spot", 744_310_001, VertexFormat::Float32x4);
const WAVE: MeshVertexAttribute = MeshVertexAttribute::new("Wave", 744_310_002, VertexFormat::Float32x2);
const LOCAL: MeshVertexAttribute = MeshVertexAttribute::new("Local", 744_310_003, VertexFormat::Float32x3); // the burst: its seed and corner
const FACE: MeshVertexAttribute = MeshVertexAttribute::new("Face", 744_310_004, VertexFormat::Float32x2);
const TINT: MeshVertexAttribute = MeshVertexAttribute::new("Tint", 744_310_005, VertexFormat::Float32x3);
const NRM: MeshVertexAttribute = MeshVertexAttribute::new("Nrm", 744_310_006, VertexFormat::Float32x4);
impl Material for Vague {
    fn vertex_shader() -> ShaderRef { "embedded://tohu/dangers/vague.wesl".into() }
    fn fragment_shader() -> ShaderRef { "embedded://tohu/dangers/vague.wesl".into() }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, l: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        d.vertex.buffers = vec![l.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0), SPOT.at_shader_location(1), WAVE.at_shader_location(2), LOCAL.at_shader_location(3), FACE.at_shader_location(4), TINT.at_shader_location(5), NRM.at_shader_location(6)])?];
        Ok(())
    }
}
// the burst's spray: each point a quad turned to the screen (local: its seed, its corner), sized as three's points
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Embrun {
    #[uniform(0)]
    pub fog: Vec4,
    #[uniform(0)]
    pub fog_range: Vec4,
}
impl Material for Embrun {
    fn vertex_shader() -> ShaderRef { "embedded://tohu/dangers/embrun.wesl".into() }
    fn fragment_shader() -> ShaderRef { "embedded://tohu/dangers/embrun.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Blend }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, l: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        d.vertex.buffers = vec![l.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0), SPOT.at_shader_location(1), WAVE.at_shader_location(2), LOCAL.at_shader_location(3)])?];
        Ok(())
    }
}

pub mod zones;
pub mod ponts;

#[derive(Deserialize)]
struct Attr { size: usize, v: Vec<f32> }
#[derive(Deserialize)]
pub struct GeoF { #[serde(flatten)] a: std::collections::HashMap<String, serde_json::Value> }
impl GeoF {
    fn attr(&self, k: &str) -> Attr { serde_json::from_value(self.a[k].clone()).unwrap_or_else(|e| panic!("dangers.json: {k}: {e}")) }
    fn index(&self) -> Option<Vec<u32>> { self.a.get("index").and_then(|v| serde_json::from_value(v.clone()).ok()) }
}
#[derive(Deserialize)]
struct GlaconF { home: [f32; 3], x: f32, z: f32, y0: f32 }
#[derive(Deserialize)]
struct IceF { geo: GeoF, color: [f32; 3], emissive: [f32; 3] }
#[derive(Deserialize)]
struct VaguesF { spots: Vec<[f32; 5]>, crests: GeoF, burst: GeoF }
#[derive(Deserialize)]
struct Fichier { icicles: Vec<GlaconF>, ice: Option<IceF>, waves: Option<VaguesF>, risques: Option<zones::ZonesF> }

// an icicle over the cold's ground (vignette.js icicles): walked under, it shakes 0.5 s, falls, shatters, hurting who stays under; grows back 12 s later in 2 s
#[derive(Clone, Copy, PartialEq, Debug)]
enum Etat { Pend, Tremble, Tombe, Parti, Pousse }
#[derive(Component)]
struct Glacon { n: usize, home: Vec3, x: f32, z: f32, y0: f32, etat: Etat, t: f32, v: f32 }
impl Glacon {
    // one frame; under: the walker below it; returns true when it shatters on the walker
    fn tick(&mut self, dt: f32, me: Vec3, tr: &mut Transform) -> bool {
        let below = |r: f32| (me.x - self.x).hypot(me.z - self.z) < r && (me.y - self.y0).abs() < 1.0;
        self.t += dt;
        let mut hit = false;
        match self.etat {
            Etat::Pend if below(1.6) => (self.etat, self.t) = (Etat::Tremble, 0.0),
            Etat::Tremble => { tr.translation.x = self.home.x + (self.t * 70.0).sin() * 0.05; if self.t > 0.5 { (self.etat, self.t, self.v) = (Etat::Tombe, 0.0, 0.0); } }
            Etat::Tombe => {
                self.v += 25.0 * dt;
                tr.translation.y -= self.v * dt;
                if tr.translation.y - 2.4 <= self.y0 { hit = below(1.3); (self.etat, self.t) = (Etat::Parti, 0.0); }
            }
            Etat::Parti if self.t > 12.0 => { (self.etat, self.t) = (Etat::Pousse, 0.0); tr.translation = self.home; }
            _ => {}
        }
        if self.etat == Etat::Pousse { tr.scale = Vec3::splat((self.t / 2.0).min(1.0)); if self.t > 2.0 { self.etat = Etat::Pend; } }
        hit
    }
}
// the waves' spots (kit.surf), for their push
#[derive(Resource, Default)]
pub struct Vagues(Vec<[f32; 5]>);
impl Vagues {
    // the push in m/s of a wave's burst falling on (px, pz) at time t, the shader's beat: inland, while its spray comes down on the cliff's top
    pub fn pousse(&self, t: f32, px: f32, pz: f32) -> Option<Vec2> {
        for (f, &[x, z, a, b, _]) in self.0.iter().enumerate() {
            let w = hash(f as i32, 160);
            let v = t / (45.0 + w * 20.0) + w * 7.0;
            let c = v - v.floor();
            let (out, along) = ((px - x) * a + (pz - z) * b, (pz - z) * a - (px - x) * b);
            if c > 0.69 && c < 0.77 && out > -9.0 && out < 2.0 && along.abs() < (30.0 + w * 20.0) * 0.85 {
                let k = 7.0 * (std::f32::consts::PI * (c - 0.69) / 0.08).sin();
                return Some(Vec2::new(-a * k, -b * k));
            }
        }
        None
    }
}

pub struct DangersPlugin;
impl Plugin for DangersPlugin {
    fn build(&self, app: &mut App) {
        if !crate::heros::jeu_actif() { return; }
        bevy::asset::embedded_asset!(app, "rafale.wesl");
        bevy::asset::embedded_asset!(app, "vague.wesl");
        bevy::asset::embedded_asset!(app, "embrun.wesl");
        app.add_plugins((MaterialPlugin::<Traits>::default(), MaterialPlugin::<Vague>::default(), MaterialPlugin::<Embrun>::default())).init_resource::<Rafale>()
            .add_systems(Startup, poser.after(crate::monde::charger).after(crate::marche::partir))
            .add_systems(Update, (souffler.after(crate::marche::marcher), glacons.after(crate::marche::marcher), zones::risques.after(crate::marche::marcher), ponts::ponts.after(crate::marche::marcher)));
    }
}

fn floats(m: &mut Mesh, att: MeshVertexAttribute, a: Attr) {
    let v = &a.v;
    m.insert_attribute(att, match a.size {
        1 => VertexAttributeValues::Float32(v.clone()),
        2 => VertexAttributeValues::Float32x2(v.chunks(2).map(|c| [c[0], c[1]]).collect()),
        3 => VertexAttributeValues::Float32x3(v.chunks(3).map(|c| [c[0], c[1], c[2]]).collect()),
        _ => VertexAttributeValues::Float32x4(v.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()),
    });
}

#[allow(clippy::too_many_arguments)]
fn poser(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<Traits>>, mut vagues: ResMut<Assets<Vague>>, mut embruns: ResMut<Assets<Embrun>>, mut std_mats: ResMut<Assets<StandardMaterial>>, mut mondes: ResMut<Assets<crate::monde::MondeMat>>, lieu: Res<Lieu>, sol: Res<Sol>) {
    let chemin = format!("{}/dangers.json", crate::ASSETS);
    let f: Fichier = serde_json::from_str(&std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{chemin}: {e} (outils/exporter-dangers.mjs l'écrit)"))).unwrap();
    info!("dangers: {} glaçons, {} vagues", f.icicles.len(), f.waves.as_ref().map_or(0, |w| w.spots.len()));
    if let Some(ice) = f.ice {
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
        floats(&mut m, Mesh::ATTRIBUTE_POSITION, ice.geo.attr("position"));
        floats(&mut m, Mesh::ATTRIBUTE_NORMAL, ice.geo.attr("normal"));
        if let Some(i) = ice.geo.index() { m.insert_indices(Indices::U32(i)); }
        let (mh, glass) = (meshes.add(m), std_mats.add(StandardMaterial { base_color: Color::linear_rgb(ice.color[0], ice.color[1], ice.color[2]), emissive: LinearRgba::rgb(ice.emissive[0], ice.emissive[1], ice.emissive[2]), perceptual_roughness: 1.0, ..default() }));
        for (n, g) in f.icicles.iter().enumerate() { let home = Vec3::from(g.home); commands.spawn((Mesh3d(mh.clone()), MeshMaterial3d(glass.clone()), Transform::from_translation(home), Glacon { n, home, x: g.x, z: g.z, y0: g.y0, etat: Etat::Pend, t: 0.0, v: 0.0 })); }
    }
    if let Some(w) = f.waves {
        let (fog, fog_range) = lieu.fog();
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
        floats(&mut m, Mesh::ATTRIBUTE_POSITION, w.crests.attr("position"));
        for (k, a) in [("spot", SPOT), ("wave", WAVE), ("local", LOCAL), ("face", FACE), ("tint", TINT), ("nrm", NRM)] { floats(&mut m, a, w.crests.attr(k)); }
        m.insert_indices(Indices::U32(w.crests.index().expect("les crêtes ont leurs indices")));
        commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(vagues.add(Vague { fog, fog_range })), Transform::default(), NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
        let (pos, spot, wave, seed) = (w.burst.attr("position").v, w.burst.attr("spot").v, w.burst.attr("wave").v, w.burst.attr("seed").v);
        let n = seed.len();
        let four = |v: &[f32], s: usize| -> Vec<f32> { (0..n).flat_map(|i| std::iter::repeat_n(&v[i * s..i * s + s], 4).flatten().copied()).collect() };
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
        floats(&mut m, Mesh::ATTRIBUTE_POSITION, Attr { size: 3, v: four(&pos, 3) });
        floats(&mut m, SPOT, Attr { size: 4, v: four(&spot, 4) });
        floats(&mut m, WAVE, Attr { size: 2, v: four(&wave, 2) });
        floats(&mut m, LOCAL, Attr { size: 3, v: (0..n).flat_map(|i| { let s = seed[i]; [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].into_iter().map(move |[a, b]| [s, a, b]) }).flatten().collect() });
        m.insert_indices(Indices::U32((0..n as u32).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|i| 4 * k + i)).collect()));
        commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(embruns.add(Embrun { fog, fog_range })), Transform::default(), NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
        commands.insert_resource(Vagues(w.spots));
    }
    if let Some(z) = f.risques { zones::poser(&mut commands, z, &sol, &lieu, &mut meshes, &mut mondes); }
    poser_traits(&mut commands, &mut meshes, &mut mats);
}

fn poser_traits(commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: &mut Assets<Traits>) {
    let (mut off, mut base, mut uv) = (vec![], vec![], vec![]);
    for k in 0..260 {
        let b = [hash(k, 120) * 60.0, hash(k, 121) * 14.0, hash(k, 122) * 60.0];
        let (l, w) = (2.0 + hash(k, 123) * 3.0, 0.07);
        for [x, y, z, u] in [[0.0, -w, 0.0, 0.0], [l, -w, 0.0, 1.0], [l, w, 0.0, 1.0], [0.0, w, 0.0, 0.0], [0.0, 0.0, -w, 0.0], [l, 0.0, -w, 1.0], [l, 0.0, w, 1.0], [0.0, 0.0, w, 0.0]] { off.push([x, y, z]); base.push(b); uv.push([u, 0.0]); }
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, off);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, base); // each dash's origin, in the normal's slot
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32((0..520u32).flat_map(|q| [0, 1, 2, 0, 2, 3].map(|i| 4 * q + i)).collect()));
    commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(mats.add(Traits { amount: Vec4::ZERO })), Transform::default(), NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
}

// the gusts' tick: the blast pushes the walker east where it may stand (not flying, not thrown), the streaks show it in the mountain; a wave's burst pushes it inland
fn souffler(time: Res<Time>, sol: Res<Sol>, vagues: Option<Res<Vagues>>, mut me: ResMut<Moi>, mut r: ResMut<Rafale>, traits: Query<&MeshMaterial3d<Traits>>, mut mats: ResMut<Assets<Traits>>) {
    let dt = time.delta_secs().min(0.1);
    let windy = sol.zone(me.x, me.z) == Some("montagne");
    r.tick(dt, windy);
    if r.push > 0.0 { me.souffler(&sol, r.push * dt, 0.0); }
    // TOHU_VAGUE=i: 14 m inland of wave i's cliff at 1 s, looking out to sea; says when it breaks (the captures)
    if let Some(v) = vagues.as_ref() && let Some(i) = crate::reglages::lire::<usize>("TOHU_VAGUE") && let Some(&[x, z, a, b, top]) = v.0.get(i) && time.elapsed_secs() >= 1.0 && time.elapsed_secs() - time.delta_secs() < 1.0 {
        crate::regles::regarder(&mut me, &sol, Vec3::new(x + a * 14.0, top, z + b * 14.0), 14.0);
        let (w, p) = (hash(i as i32, 160), 45.0 + hash(i as i32, 160) * 20.0);
        info!("vague {i}: brise à t = {:.1} s (période {p:.1} s)", ((0.70 - w * 7.0).rem_euclid(1.0)) * p);
    }
    if let Some(p) = vagues.and_then(|v| v.pousse(time.elapsed_secs_wrapped(), me.x, me.z)) { me.souffler(&sol, p.x * dt, p.y * dt); }
    for h in &traits { if let Some(mut m) = mats.get_mut(&h.0) { m.amount.x = if windy { r.on } else { 0.0 }; } }
}

// the icicles' tick; one shattering on the walker hurts it (vignette.js hurt): red at the edge, 25 off (down: nobody's kill, the icicle's death), thrown 4 m back
fn glacons(time: Res<Time>, sol: Res<Sol>, mut me: ResMut<Moi>, mut voile: ResMut<Voile>, mut gs: Query<(&mut Glacon, &mut Transform, &mut Visibility)>, mut bots: Query<(&Bot, &mut Vie)>) {
    let dt = time.delta_secs().min(0.1);
    let at = Vec3::new(me.x, me.y, me.z);
    let (t, t0) = (time.elapsed_secs(), time.elapsed_secs() - time.delta_secs());
    let essai = crate::reglages::lire::<usize>("TOHU_GLACON"); // TOHU_GLACON=i: 6 m from icicle i at 1 s, it falls at 3 s (the captures)
    for (mut g, mut tr, mut vis) in &mut gs {
        if essai == Some(g.n) && t >= 1.0 && t0 < 1.0 { crate::regles::regarder(&mut me, &sol, g.home - Vec3::Y * 1.5, 6.0); info!("glaçon {}: {:?}, marcheur ({:.1}, {:.1}, {:.1})", g.n, g.home, me.x, me.y, me.z); }
        if essai == Some(g.n) && t >= 3.0 && t0 < 3.0 { (g.etat, g.t) = (Etat::Tremble, 0.0); }
        let (was, hit) = (g.etat, g.tick(dt, at, &mut tr));
        if g.etat != was { *vis = if g.etat == Etat::Parti { Visibility::Hidden } else { Visibility::Inherited }; }
        if hit {
            let mut moi = bots.iter_mut().find(|(b, _)| b.hors);
            if moi.as_ref().is_some_and(|(b, _)| ZONES[b.sp] == "froid") { continue; } // the cold's own are spared
            if me.abri { continue; }
            voile.rouge = 1.0;
            if let Some((_, v)) = moi.as_mut() { blesser(v, 25.0); }
            me.jeter(&sol, Vec2::new(g.x, g.z));
        }
    }
}
// the danger's harm: down, the icicle's death (morts.js DECOR 3), nobody's point, its essence the stray's
fn blesser(v: &mut Vie, dmg: f32) {
    if v.dead.is_some() || v.abri { return; }
    v.life = (v.life - dmg).max(0.0);
    if v.life == 0.0 { v.by = None; v.dead = Some(Chute { t: 0.0, how: Mal::Pierce, mort: 3, fond: None }); v.faits.push(Fait::Mort(Mal::Pierce)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rafale() {
        let mut r = Rafale::default();
        let mut blast = 0.0;
        for _ in 0..(GUST * 60.0) as usize { r.tick(1.0 / 60.0, true); blast += r.push / 60.0; }
        assert!((blast - BLAST * 1.8).abs() < 0.1, "{blast}"); // 1.8 s of blast a gust, 8.1 m pushed
        r.tick(1.5, false);
        assert_eq!(r.push, 0.0);
    }
    #[test]
    fn glacon() {
        let home = Vec3::new(0.0, 9.05, 0.0);
        let mut g = Glacon { n: 0, home, x: 0.0, z: 0.45, y0: 6.0, etat: Etat::Pend, t: 0.0, v: 0.0 };
        let mut tr = Transform::from_translation(home);
        let (under, away) = (Vec3::new(0.0, 6.0, 0.5), Vec3::new(5.0, 6.0, 0.5));
        let mut hits = 0;
        for k in 0..60 * 20 { if g.tick(1.0 / 60.0, if k < 36 { under } else { away }, &mut tr) { hits += 1; } }
        assert_eq!((hits, g.etat), (0, Etat::Pend), "gone from under it before it hit: it misses, then grows back");
        for _ in 0..90 { if g.tick(1.0 / 60.0, under, &mut tr) { hits += 1; } }
        assert_eq!((hits, g.etat), (1, Etat::Parti));
        // the wave's push: inland, only in its burst's beat, by the cliff
        let w = Vagues(vec![[0.0, 0.0, 0.0, 1.0, 9.0]]);
        let (p, pd) = (45.0 + hash(0, 160) * 20.0, hash(0, 160) * 7.0);
        let t = |c: f32| (c - pd + (pd / 1.0).ceil()) * p; // the time at which the beat is c
        assert!(w.pousse(t(0.73), 0.0, -2.0).is_some_and(|v| v.y < -6.0 && v.x.abs() < 1e-3), "{:?}", w.pousse(t(0.73), 0.0, -2.0));
        assert!(w.pousse(t(0.5), 0.0, -2.0).is_none() && w.pousse(t(0.73), 0.0, -20.0).is_none());
    }
}
