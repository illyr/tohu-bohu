// The stun's stars, as jeu/vignette.js's: a shove's stun (Vie.stun: the monsters' blow, the trap, the danger zones) puts gold sparks round a bot's
// head; the walker stunned is rooted (Moi.stun: no step, no jump, marche/), its view sways, and five chunky cartoon stars turn round its head,
// seen from inside it (the top of the screen, the far ones small and pale), a gold edge pulsing (voile.or); « etoiles » as it starts.
// The stars: quads placed on the screen by their own shader (etoile.wesl), which leaves the tonemapping out (the eye is not HDR: Bevy maps the
// colours in each material's shader; the page's stars are not mapped), their picture drawn here from the JS's SVG (STAR).
// TOHU_ETOURDI=1: everyone stunned 3 s at 4 s (the captures).
// shortcut: no drop shadow under the stars nor the network's ETOURDI flag; upgrade with lot 4's interface
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureDimension, TextureFormat},
    shader::ShaderRef,
    window::PrimaryWindow,
};
use crate::{bots::Bot, camera::Oeil, marche::Moi, tirs::{coups::Vie, etincelles::Etincelles, voile::Voile}};

pub struct EtourdiPlugin;
impl Plugin for EtourdiPlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::embedded_asset!(app, "etoile.wesl");
        if !crate::heros::jeu_actif() { return; } // the world alone: no walker
        app.add_plugins(MaterialPlugin::<EtoileMat>::default()).add_systems(Startup, semer).add_systems(Update, tourner.after(crate::tirs::Tirs));
    }
}

// one star: its centre and half size on the screen (clip units), its turn (cos, sin) and opacity
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
struct EtoileMat { #[uniform(0)] at: Vec4, #[uniform(0)] c: Vec4, #[texture(1)] #[sampler(2)] image: Handle<Image> }
impl Material for EtoileMat {
    fn vertex_shader() -> ShaderRef { "embedded://tohu/etourdi/etoile.wesl".into() }
    fn fragment_shader() -> ShaderRef { "embedded://tohu/etourdi/etoile.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Blend }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        if let Some(z) = d.depth_stencil.as_mut() { z.depth_compare = Some(bevy::render::render_resource::CompareFunction::Always); z.depth_write_enabled = Some(false); }
        Ok(())
    }
}

#[derive(Component)]
struct Etoile(usize);

// STAR's paths, in its viewBox (−13…13)
const STAR: [Vec2; 10] = [Vec2::new(0.0, -11.0), Vec2::new(3.2, -3.6), Vec2::new(11.0, -3.4), Vec2::new(4.9, 1.7), Vec2::new(6.9, 9.6), Vec2::new(0.0, 5.2), Vec2::new(-6.9, 9.6), Vec2::new(-4.9, 1.7), Vec2::new(-11.0, -3.4), Vec2::new(-3.2, -3.6)];
fn dedans(p: Vec2, poly: &[Vec2]) -> bool {
    let mut c = false;
    for (i, a) in poly.iter().enumerate() { let b = poly[(i + poly.len() - 1) % poly.len()]; if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) { c = !c; } }
    c
}
fn bord(p: Vec2, poly: &[Vec2]) -> f32 {
    (0..poly.len()).map(|i| { let (a, b) = (poly[i], poly[(i + 1) % poly.len()]); let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0); p.distance(a + (b - a) * t) }).fold(f32::MAX, f32::min)
}
// the star's picture: gold, its right half deeper, a gleam, a 2.4 brown outline (round joins), as the SVG
fn image() -> Image {
    const N: usize = 128;
    let half = [STAR[0], STAR[1], STAR[2], STAR[3], STAR[4], STAR[5]];
    let mut data = vec![0u8; N * N * 4];
    for j in 0..N { for i in 0..N {
        let p = Vec2::new((i as f32 + 0.5) / N as f32 * 26.0 - 13.0, (j as f32 + 0.5) / N as f32 * 26.0 - 13.0);
        let s = if dedans(p, &STAR) { -bord(p, &STAR) } else { bord(p, &STAR) }; // signed distance to the outline
        let px = 26.0 / N as f32;
        let a = ((1.2 - s) / px + 0.5).clamp(0.0, 1.0);
        let ink = ((s + 1.2) / px + 0.5).clamp(0.0, 1.0); // the outline's share
        let fill = if p.distance(Vec2::new(-2.5, -3.0)) < 1.6 { [0xff, 0xf6, 0xc8] } else if dedans(p, &half) { [0xf2, 0xa9, 0x3b] } else { [0xff, 0xd8, 0x4a] };
        let c: [f32; 3] = std::array::from_fn(|k| fill[k] as f32 * (1.0 - ink) + [0x4a, 0x2c, 0x0c][k] as f32 * ink);
        data[(j * N + i) * 4..][..4].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8, (a * 255.0) as u8]);
    } }
    Image::new(Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

fn semer(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<EtoileMat>>, mut images: ResMut<Assets<Image>>) {
    let (quad, tex) = (meshes.add(Rectangle::new(1.0, 1.0)), images.add(image()));
    for i in 0..5 {
        let m = mats.add(EtoileMat { at: Vec4::ZERO, c: Vec4::ZERO, image: tex.clone() });
        commands.spawn((Etoile(i), Mesh3d(quad.clone()), MeshMaterial3d(m), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
    }
}

#[allow(clippy::too_many_arguments)]
fn tourner(time: Res<Time>, mut me: ResMut<Moi>, mut voile: ResMut<Voile>, mut sparks: ResMut<Etincelles>, mut bots: Query<(&Bot, &mut Vie)>, cam: Query<&Transform, With<Oeil>>, win: Query<&Window, With<PrimaryWindow>>,
    mut stars: Query<(&Etoile, &mut Transform, &mut Visibility, &MeshMaterial3d<EtoileMat>), Without<Oeil>>, mut mats: ResMut<Assets<EtoileMat>>, mut spin: Local<f32>) {
    let dt = time.delta_secs().min(0.1);
    let t = time.elapsed_secs();
    let sonne = crate::reglages::lire::<u8>("TOHU_ETOURDI") == Some(1) && t >= 4.0 && t - time.delta_secs() < 4.0;
    let mut stun = 0.0;
    for (b, mut v) in &mut bots {
        if sonne { (v.stun, v.pause) = (3.0, 3.0); }
        if v.dead.is_some() { continue; }
        if b.hors { stun = v.stun; continue; }
        if v.stun > 0.0 && sparks.f() < dt * 5.0 { sparks.jaillir(Vec3::new(b.x, b.y + b.height + 0.15, b.z), 0xffe14a, 1, 0.6); } // stars round the head
    }
    if stun > 0.5 && me.stun <= 0.0 { crate::sons::joue("etoiles", None); }
    me.stun = stun;
    let k = if me.fly { 0.0 } else { (stun * 2.0).min(1.0) }; // fading out over its last half second
    *spin += dt * 4.0;
    voile.or = k * (0.45 + 0.2 * (*spin * 3.0).sin());
    let (Ok(c), Ok(w)) = (cam.single(), win.single()) else { return };
    let sz = (0.055 * w.width()).clamp(48.0, 110.0); // clamp(48px, 5.5vw, 110px)
    for (s, mut tr, mut vis, m) in &mut stars {
        vis.set_if_neq(if k > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        if k <= 0.0 { continue; }
        let a = *spin + s.0 as f32 * std::f32::consts::TAU / 5.0;
        let front = (a.sin() + 1.0) / 2.0;
        let half = sz * (0.5 + 0.5 * front) / 2.0;
        let r = -(*spin * 60.0 + s.0 as f32 * 72.0).to_radians(); // CSS rotate: clockwise
        let at = Vec4::new(a.cos() * 0.34, 1.0 - 2.0 * (0.14 + a.sin() * 0.035), 2.0 * half / w.width(), 2.0 * half / w.height()); // left 50 % + 17vw, top 14 % + 3.5vh
        tr.translation = c.translation + c.forward() * (0.6 - 0.1 * front); // sorted: the near ones over the far, the veils (at the eye) over all
        if let Some(mut mat) = mats.get_mut(&m.0) { (mat.at, mat.c) = (at, Vec4::new(r.cos(), r.sin(), k * (0.4 + 0.6 * front), 0.0)); }
    }
}
