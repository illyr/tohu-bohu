// vignette.js sparks: the dust, sparks and drops, one cloud of 600 round points recycled in turn, each thrown off its spot, falling, gone in 0.3–0.7 s;
// none within 1 m of the eye (one's own wounds: no splinters in the lens). Drawn as the snow's quads (etincelles.wesl), rewritten only while some fly.
// shortcut: no fog on them (three's points take it), unseen past ~40 m anyway.
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};
use crate::marche::Moi;

const N: usize = 600;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Etincelle {}
impl Material for Etincelle {
    fn vertex_shader() -> ShaderRef { "embedded://tohu/tirs/etincelles.wesl".into() }
    fn fragment_shader() -> ShaderRef { "embedded://tohu/tirs/etincelles.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Blend }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        Ok(())
    }
}

// each spark: where, its drift, its time left, its colour (linear, as three's setHex); its own dice, so the bots' stay as the tests know them
#[derive(Resource)]
pub struct Etincelles { p: Vec<Vec3>, v: Vec<Vec3>, left: Vec<f32>, c: Vec<[f32; 4]>, next: usize, de: u32, eye: Vec3, mesh: Handle<Mesh>, vif: bool }
impl Etincelles {
    pub fn f(&mut self) -> f32 { self.de ^= self.de << 13; self.de ^= self.de >> 17; self.de ^= self.de << 5; self.de as f32 / 4294967296.0 }
    pub fn loin(&self, at: Vec3) -> bool { at.distance_squared(self.eye) >= 1.0 }
    // vignette.js spark: n of them off at, colour hex, thrown spread m/s
    pub fn jaillir(&mut self, at: Vec3, hex: u32, n: usize, spread: f32) {
        if !self.loin(at) { return; }
        let c = LinearRgba::from(Srgba::rgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)).to_f32_array();
        for _ in 0..n {
            let k = self.next;
            self.next = (k + 1) % N;
            let v = Vec3::new((self.f() - 0.5) * spread, self.f() * spread * 0.8, (self.f() - 0.5) * spread);
            (self.p[k], self.v[k], self.c[k], self.left[k]) = (at, v, c, 0.3 + self.f() * 0.4);
        }
        self.vif = true;
    }
}

const LOIN: [f32; 3] = [0.0, -1e4, 0.0]; // a spark not lit: far under the world

pub fn semer(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<Etincelle>>) {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()); // kept on this side: rewritten each frame they fly
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![LOIN; 4 * N]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, (0..N).flat_map(|_| [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]).collect::<Vec<[f32; 2]>>());
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; 4 * N]);
    m.insert_indices(Indices::U32((0..N as u32).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|i| 4 * k + i)).collect()));
    let mesh = meshes.add(m);
    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mats.add(Etincelle {})), Transform::default(), NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
    commands.insert_resource(Etincelles { p: vec![Vec3::from(LOIN); N], v: vec![Vec3::ZERO; N], left: vec![0.0; N], c: vec![[1.0; 4]; N], next: 0, de: 0x9e3779b9, eye: Vec3::ZERO, mesh, vif: false });
}

// vignette.js's sparks tick: gravity 5, gone when their time is out
pub fn animer(time: Res<Time>, me: Res<Moi>, mut e: ResMut<Etincelles>, mut meshes: ResMut<Assets<Mesh>>) {
    let e = &mut *e;
    e.eye = Vec3::new(me.x, me.eye, me.z);
    if !e.vif { return; }
    let dt = time.delta_secs().min(0.1);
    let mut any = false;
    for k in 0..N {
        if e.left[k] <= 0.0 { continue; }
        e.left[k] -= dt;
        if e.left[k] <= 0.0 { e.p[k] = Vec3::from(LOIN); continue; }
        e.v[k].y -= 5.0 * dt;
        e.p[k] += e.v[k] * dt;
        any = true;
    }
    if let Some(mut m) = meshes.get_mut(&e.mesh) {
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, e.p.iter().flat_map(|p| [p.to_array(); 4]).collect::<Vec<_>>());
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, e.c.iter().flat_map(|c| [*c; 4]).collect::<Vec<_>>());
    }
    e.vif = any; // the last ones laid away, then nothing more to send
}

// vignette.js BLEED: the drops a blow lets out, by its kind (blood: 0x8a1424, gicle's spread 2.4)
pub fn saigne(kind: &str) -> Option<usize> { match kind { "pierce" => Some(6), "cut" => Some(8), "blunt" => Some(5), _ => None } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jaillir_recycle() {
        let mut e = Etincelles { p: vec![Vec3::from(LOIN); N], v: vec![Vec3::ZERO; N], left: vec![0.0; N], c: vec![[1.0; 4]; N], next: 0, de: 0x9e3779b9, eye: Vec3::ZERO, mesh: Handle::default(), vif: false };
        e.jaillir(Vec3::new(0.0, 0.5, 0.0), 0xffffff, 5, 3.0);
        assert_eq!(e.next, 0, "dans l'œil : rien");
        e.jaillir(Vec3::new(5.0, 1.0, 0.0), 0x8a1424, N + 10, 3.0);
        assert_eq!(e.next, 10, "le tour du pool");
        assert!(e.left.iter().all(|&l| (0.3..=0.7).contains(&l)) && e.v.iter().all(|v| v.y >= 0.0 && v.x.abs() <= 1.5 && v.y <= 2.4));
        assert!((e.c[0][0] - 0.2541).abs() < 1e-3, "0x8a en linéaire : {}", e.c[0][0]);
    }
}
