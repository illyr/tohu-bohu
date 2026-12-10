// vignette.js's veils on the walker's screen: a blow flashes red at the edge (1, fading 1.5 a second; dead, a light veil of 0.25 stays), rime while a limb is frozen
// (0.75; dead frozen or shattered: 1), a glow of the fire or the acid pulsing while one burns. One quad over the whole screen (voile.wesl), drawn only when one shows.
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

#[derive(Clone, Copy, Default, ShaderType, Debug, Reflect)]
pub struct Couches { c: [Vec4; 4], r0: Vec4 }
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct VoileMat { #[uniform(0)] u: Couches }
impl Material for VoileMat {
    fn vertex_shader() -> ShaderRef { "embedded://tohu/tirs/voile.wesl".into() }
    fn fragment_shader() -> ShaderRef { "embedded://tohu/tirs/voile.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Blend }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        if let Some(z) = d.depth_stencil.as_mut() { z.depth_compare = Some(bevy::render::render_resource::CompareFunction::Always); z.depth_write_enabled = Some(false); }
        Ok(())
    }
}

// what shows: red (vignette.js red), rime (frost), the burn (scald) and its goo's colour, the stun's gold (dazed, etourdi/)
#[derive(Resource, Default)]
pub struct Voile { pub rouge: f32, pub givre: f32, pub brule: f32, pub or: f32, pub goo: u32, pub mat: Handle<VoileMat>, pub quad: Option<Entity> }

pub fn poser(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<VoileMat>>) {
    let mat = mats.add(VoileMat { u: Couches::default() });
    let quad = commands.spawn((Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))), MeshMaterial3d(mat.clone()), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, NotShadowReceiver)).id();
    commands.insert_resource(Voile { mat, quad: Some(quad), ..default() });
}

// the red fades; the colours as the page's (sRGB, as three's own colours: linear here)
pub fn animer(time: Res<Time>, mut n: Local<u32>, mut v: ResMut<Voile>, mut mats: ResMut<Assets<VoileMat>>, mut vis: Query<&mut Visibility>, mut tr: Query<&mut Transform, Without<crate::camera::Oeil>>, cam: Query<&Transform, With<crate::camera::Oeil>>) {
    v.rouge = (v.rouge - time.delta_secs().min(0.1) * 1.5).max(0.0);
    *n += 1;
    let on = v.rouge > 0.0 || v.givre > 0.0 || v.brule > 0.0 || v.or > 0.0 || *n < 10; // shown clear the first frames: its pipeline built then, not at the first blow (macOS: frozen 0.2 s)
    if let Some(q) = v.quad && let Ok(mut s) = vis.get_mut(q) { s.set_if_neq(if on { Visibility::Visible } else { Visibility::Hidden }); }
    if !on { return; }
    if let (Some(q), Ok(c)) = (v.quad, cam.single()) && let Ok(mut t) = tr.get_mut(q) { t.translation = c.translation; } // at the eye: the last of the see-through things drawn
    let lin = |hex: u32, a: f32| { let c = LinearRgba::from(Srgba::rgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)); Vec4::new(c.red, c.green, c.blue, a) };
    let u = Couches { c: [lin(0xd21e1e, 0.75 * v.rouge), lin(0xe1f6ff, 0.95 * v.givre), lin(v.goo, 0.88 * v.brule), lin(0xffcd46, 0.6 * v.or)], r0: Vec4::new(0.45, 0.4, 0.4, 0.4) };
    if let Some(mut m) = mats.get_mut(&v.mat) { m.u = u; }
}
