// The walker's doll in its card (vignette.js dollOf, liveDoll, #doll): its body as it is, stumps and wounds, drawn by a camera of its own into a picture
// the HUD shows (hud/vie.rs). A copy of the walker's body (as a Mirage fake's: pouvoirs/ Leurre) where the body stands, on a layer only that camera sees,
// 3/4 from the front (vignette.js turns it 0.25), framed on its height; its pass told that camera's eye (Regard), not the view's. Drawn only when it changes
// (another species, a limb lost, a new hit, back from the dead), as the JS's doll: a body traced at this size costs the laptop 4 ms a frame. Dead, the picture
// stays as it was.
// Each limb tinted as the JS's (limbTint): a blow flashes it white, ice blue, a burn its goo's colour, worn yellow then red (the shader's TP, heros-wgsl.py).
// shortcut: stumps not bigger, the pose of the moment it changed (mid-stride if walking), not a still one
use bevy::{
    asset::RenderAssetUsages,
    camera::{visibility::RenderLayers, Exposure, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::{render_resource::TextureFormat, storage::ShaderBuffer},
};
use super::{jeu::Atelier, materiau::Heros, Corps, Fabrique, Lay, Outils, Plaie};
use crate::{bots::Bot, tirs::coups::Vie};

const POUPEE: usize = 10; // its layer (the paws' 8 and 9)
pub const TAILLE: UVec2 = UVec2::new(284, 362); // 142 × 181 at 2× (vignette.js DOLL)
const LOIN: f32 = 6.0; // the camera this far (no fog to speak of)

// the picture, its camera
#[derive(Resource)]
pub struct Poupee { pub img: Handle<Image>, cam: Entity, vu: Option<(usize, u32, u32)>, encore: u8, teinte: [[f32; 4]; 6] } // vu: what it shows (species, limbs lost, hits); encore: frames left to draw
#[derive(Component)]
pub(super) struct Doll;
// the eye its pass traces from: the doll's camera's
#[derive(Component, Clone, Copy, Default)]
pub(super) struct Regard { pub eye: Vec3, pub cam: Mat3, pub fov: f32, pub near: f32 }

pub(super) fn poser(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let img = images.add(Image::new_target_texture(TAILLE.x, TAILLE.y, TextureFormat::Rgba8UnormSrgb, None));
    let cam = commands.spawn((
        Camera3d::default(),
        Camera { order: -20, is_active: false, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() },
        RenderTarget::Image(img.clone().into()),
        Tonemapping::AgX, Exposure { ev100: -(1.2f32).log2() }, Msaa::Off, // as the eye's (camera.rs)
        Projection::Perspective(PerspectiveProjection { fov: 0.3, aspect_ratio: TAILLE.x as f32 / TAILLE.y as f32, near: 0.1, ..default() }),
        RenderLayers::layer(POUPEE),
        Transform::default(),
    )).id();
    commands.insert_resource(Poupee { img, cam, vu: None, encore: 0, teinte: [[0.0; 4]; 6] });
}

// each frame: the copy made (again when the walker changes species), told the body's pose and wounds, and the camera before it
#[allow(clippy::type_complexity)]
pub(super) fn tenir(mut commands: Commands, time: Res<Time>, mut clin: Local<([f32; 6], [f32; 6], f32, f32)>, mut p: ResMut<Poupee>, attente: Res<super::pattes::Attente>, at: Res<Atelier>, o: Res<Outils>, lay: Res<Lay>, mut a: Fabrique, bots: Query<(&Bot, &Corps, Option<&Vie>), Without<Doll>>,
    mut doll: Query<(Entity, &mut Corps, &mut Regard), With<Doll>>, mut cams: Query<(&mut Camera, &mut Transform, &mut Projection)>) {
    let walker = bots.iter().find(|(b, ..)| b.hors);
    let Ok((mut cam, mut tr, mut proj)) = cams.get_mut(p.cam) else { return };
    let vif = walker.filter(|(_, _, v)| v.is_none_or(|v| v.dead.is_none()) && !crate::reglages::off("TOHU_POUPEE")); // =0: never drawn (to measure it)
    let vu = vif.map(|(_, m, _)| (m.sp, m.plaie.lost, m.plaie.n));
    if vu.is_some() && vu != p.vu { (p.vu, p.encore) = (vu, 2); }
    if let Some((_, _, Some(v))) = vif {
        let te = teintes(v, &mut clin, time.delta_secs().min(0.1));
        clin.3 += time.delta_secs();
        if te != p.teinte && clin.3 >= 0.1 { (p.teinte, p.encore, clin.3) = (te, p.encore.max(1), 0.0); } // a pulse drawn 10 times a second (the JS's each frame: a 2D fill there, the whole body traced here)
    }
    if vu.is_some() && attente.0.load(std::sync::atomic::Ordering::Relaxed) { p.encore = p.encore.max(1); } // its pipeline still compiling: drawn again
    let on = vu.is_some() && p.encore > 0;
    p.encore = p.encore.saturating_sub(1);
    if cam.is_active != on { cam.is_active = on; }
    let Some((b, m, _)) = walker else { return };
    let mine = doll.iter_mut().find(|(_, k, _)| k.sp == m.sp);
    let Some((_, mut k, mut r)) = mine else {
        p.vu = None; // drawn once it is there
        for (e, ..) in &doll { commands.entity(e).despawn(); }
        let mut base = vec![0u8; lay.0.size];
        for (key, x) in &at.corps[m.sp] { lay.0.put(&mut base, key, 0, x); }
        let u = a.buffers.add(ShaderBuffer::new(base.clone(), RenderAssetUsages::default()));
        let mat = a.mats.add(Heros { u: u.clone(), sm: o.sm.clone(), ht: o.ht.clone(), sdf: o.sdf.clone(), v: m.sp as u8 });
        commands.spawn((Mesh3d(o.cube.clone()), MeshMaterial3d(mat), Transform::default(), NotShadowCaster, NotShadowReceiver, RenderLayers::layer(POUPEE), Doll, Regard::default(),
            Corps { u, base, sp: m.sp, t: 0.0, gait: 0.0, g: Mat4::IDENTITY, legs: [true; 2], mort: None, pieces: [Mat4::IDENTITY; 6], cache: true, plaie: Plaie::default() }));
        return;
    };
    k.cache = !on;
    if !on { return; }
    (k.g, k.t, k.gait, k.legs) = (m.g, m.t, m.gait, m.legs);
    (k.plaie.vif, k.plaie.lost, k.plaie.rangs, k.plaie.teinte) = (m.plaie.vif, m.plaie.lost, m.plaie.rangs.clone(), Some(p.teinte));
    let h = b.face.unwrap_or(b.h) - 0.25;
    let mid = Vec3::new(b.x, b.y + b.height * 0.5, b.z);
    *tr = Transform::from_translation(mid + Vec3::new(h.sin(), 0.08, h.cos()) * LOIN).looking_at(mid, Vec3::Y);
    let fov = 2.0 * (b.height * 0.56 / LOIN).atan();
    if let Projection::Perspective(q) = &mut *proj && q.fov != fov { q.fov = fov; }
    *r = Regard { eye: tr.translation, cam: Mat3::from_quat(tr.rotation), fov: (fov / 2.0).tan(), near: 0.1 };
}

// vignette.js limbTint, per piece (Vie's bouts: torso, head, arms, legs): linear colour and strength, rounded as the JS's key; clin: each piece's flash left, its life last seen, the clock
fn teintes(v: &crate::tirs::coups::Vie, clin: &mut ([f32; 6], [f32; 6], f32, f32), dt: f32) -> [[f32; 4]; 6] {
    clin.2 += dt;
    let t = clin.2;
    std::array::from_fn(|k| {
        let b = &v.bouts[k];
        let hp = b.hp.unwrap_or(b.full);
        if hp < clin.1[k] - 1.0 { clin.0[k] = 0.16; } // a blow, not a burn's slow ticks
        clin.1[k] = hp;
        clin.0[k] -= dt;
        if !v.touchable(k) { return [0.0; 4]; } // gone: its stump says it
        let w = if b.full > 0.0 { hp / b.full } else { 1.0 };
        let (c, a) = if clin.0[k] > 0.0 { (0xffffff, (clin.0[k] * 6.0).min(1.0)) } else if b.frozen > 0.0 { (0xbfefff, 0.65) } else if b.burn > 0.0 { (v.goo.unwrap_or(0xff7a2a), 0.45 + 0.2 * (t * 14.0).sin()) }
            else if w <= 0.3 { (0xff3b3b, 0.55 + 0.15 * (t * 9.0).sin()) } else if w <= 0.6 { (0xffc93c, 0.42) } else { return [0.0; 4] };
        let l = LinearRgba::from(Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8));
        [l.red, l.green, l.blue, (a * 100.0).round() / 100.0]
    })
}
