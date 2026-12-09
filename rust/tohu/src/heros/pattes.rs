// The paws in the eye: vignette.js's pose() of the walker's two arms (in the eye's frame, `held`), and heros.js's fpv pass: each arm drawn k× farther along the
// same rays (k× as big: the same picture), in the walker's species pass alone (fly 64), its depth the nearest. The fitting (k, home, grip…) is the JS's, exported.
// Baked as vignette.js's cuit (06/12, raymarched each frame they cost the laptop 6–10 ms): each paw drawn into its own picture of the screen's size by its own camera,
// active only at a bake, then shown over the view (Affiche), shifted by what only moves it (its breath). Lit as facing north: the light no longer turns with the look.
// shortcut: one picture a paw (no throw nor deed yet, lot 3d: the JS bakes NT + ND steps), no wound, stump nor weapon flying
use bevy::{
    camera::{visibility::RenderLayers, Exposure, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    render::{render_resource::{AsBindGroup, TextureFormat}, render_resource::PipelineCache, Render, RenderApp, RenderSystems},
    shader::ShaderRef,
};
use serde::Deserialize;
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
use super::pose::{rows, Espece};

// the embodied hero the paws are cut from (jeu.json's "pattes".corps): its walk phase and its place in the world
#[derive(Deserialize, Clone)]
pub struct Mannequin { pub u: f32, pub pos: [f32; 3], pub rot: [f32; 3], pub scale: [f32; 3] }
impl Mannequin {
    // its place in the world (three's b.g: Euler XYZ)
    pub fn g(&self) -> Mat4 { Mat4::from_scale_rotation_translation(Vec3::from(self.scale), Quat::from_rotation_x(self.rot[0]) * Quat::from_rotation_y(self.rot[1]) * Quat::from_rotation_z(self.rot[2]), Vec3::from(self.pos)) }
}

// how vignette.js fitted the walker's paws (embody) and its body; the slots and paws as the JS posed them, for the test
#[derive(Deserialize, Clone)]
pub struct Pattes {
    pub sp: usize,
    pub k: f32,
    pub wk: f32,
    pub home: [f32; 3],
    #[serde(rename = "homeH")]
    pub home_h: [f32; 3],
    pub grip: Option<[f32; 2]>,
    pub left: [f32; 3],
    pub paw: [f32; 8],
    pub corps: Mannequin,
    #[serde(default)]
    pub slots: Vec<Slot>,
}
#[derive(Deserialize, Clone)]
pub struct Slot { pub i: usize, pub holds: bool, #[allow(dead_code)] pub pos: [f32; 3], #[allow(dead_code)] pub rot: [f32; 3] } // pos, rot: as the JS posed it, for the test
// what moves a paw (vignette.js paws(): the look's sway, the gait's bob and step, the throw, the left paw's deed…)
#[derive(Default, Clone, Copy)]
pub struct Geste { pub gait: f32, pub sway: [f32; 2], pub thrust: f32, pub rise: f32, pub deed: f32, pub flinch: f32 }

// one paw's place in the eye's frame and its turn (Euler XYZ), vignette.js pose()
pub fn poser(p: &Pattes, sl: &Slot, t: f32, u: f32, g: &Geste) -> (Vec3, Vec3) {
    let (i, side) = (sl.i, if sl.i == 1 { -1.0 } else { 1.0 });
    let [hx, hy, hz] = if p.grip.is_some() { p.home_h } else { p.home };
    let th = if sl.holds { g.thrust } else { -0.4 * g.thrust };
    let dd = if i == 1 { if g.deed < 0.45 { (std::f32::consts::PI * g.deed / 0.45).sin() } else { 0.0 } } else { 0.0 };
    let [lx, ly, lz] = if i == 1 { if p.grip.is_some() { [0.03, 0.0, 0.0] } else { p.left } } else { [0.0; 3] };
    let (step, bob, breath) = ((u * 9.0).sin() * g.gait, (u * 9.0 + i as f32 * std::f32::consts::PI).cos().abs() * 0.02 * g.gait, (t * 2.0 + i as f32).sin() * 0.006);
    let x = side * hx + g.sway[0] + lx;
    let y = hy + ly + bob + breath + g.sway[1] + 0.08 * th - if sl.holds { 0.3 * g.rise } else { 0.0 } - 0.06 * g.flinch + 0.07 * dd;
    let z = hz + lz - 0.25 * th - 0.22 * dd + 0.05 * g.flinch;
    let rz = if i == 1 { -p.paw[1] } else { p.paw[1] };
    let r = Vec3::new(p.grip.map_or(p.paw[0], |q| q[0]) + 0.14 * step * side - 0.5 * th + 0.25 * g.flinch - 0.4 * dd, p.grip.map_or(0.0, |q| q[1]), if p.grip.is_some() { -rz } else { rz } + side * 0.25 * dd);
    (Vec3::new(x, y, z), r) // shortcut: an arm shrunk (melting, crushed) would come back into the view (back), none yet
}

// the walker species' uniforms for its paws: F rows of pieces 2 (the arm holding) and 3, the balls round what of them is in sight (HB, two a paw), fly.
// cam: the eye in the world; ty: tan(fov / 2); aspect, near: the eye's; paws: the slots drawn, each with its pose (poser())
pub struct Fpv { pub f: Vec<(usize, [f32; 12])>, pub hb: [f32; 16], pub fly: i32 }
pub fn fpv(p: &Pattes, e: &Espece, cam: Mat4, ty: f32, aspect: f32, near: f32, paws: &[(&Slot, (Vec3, Vec3))]) -> Fpv {
    let gm = p.corps.g();
    let gi = gm.inverse();
    let eye = cam.w_axis.truncate();
    let c = p.corps.scale[0] / p.k;
    let out = Mat4::from_translation(eye) * Mat4::from_scale(Vec3::splat(c)) * Mat4::from_translation(-eye);
    let view = cam.inverse();
    let tx = ty * aspect;
    let (nx, ny) = (1.0 / tx.hypot(1.0), 1.0 / ty.hypot(1.0)); // the frame's side planes
    let (mut f, mut hb, mut fly, mut slot) = (vec![], [0.0; 16], 0, 0);
    for &(sl, (pos, r)) in paws {
        let pc = if sl.holds { 2 } else { 3 }; // shortcut: whole arms only (vignette.js passes a lost one as a stump, both lost as two)
        let mirror = (sl.i == 0) != (pc == 2);
        let paw = Mat4::from_quat(Quat::from_rotation_x(r.x) * Quat::from_rotation_y(r.y) * Quat::from_rotation_z(r.z));
        let w = out * cam * Mat4::from_translation(pos) * Mat4::from_rotation_y(std::f32::consts::PI) * Mat4::from_scale(Vec3::splat(p.k)) * paw;
        let mut m = (gi * w).inverse();
        if mirror { m = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) * m; }
        f.push((pc, rows(m)));
        fly |= 1 << pc;
        let k = w.x_axis.truncate().length().max(w.y_axis.truncate().length()).max(w.z_axis.truncate().length());
        let mut seen: Vec<(Vec3, f32, f32)> = vec![];
        for (c0, r0) in &e.pb[pc - 2] {
            let mut v = Vec3::from(*c0);
            if mirror { v.x = -v.x; }
            let v = w.transform_point3(v);
            let (r, u0) = (r0 * k, view.transform_point3(v));
            if u0.z - r > -near || (u0.x.abs() + u0.z * tx) * nx > r || (u0.y.abs() + u0.z * ty) * ny > r { continue; } // behind the eye, or outside the frame
            seen.push((v, r, u0.z));
        }
        seen.sort_by(|a, b| b.2.total_cmp(&a.2)); // nearest the eye first
        let half = seen.len().div_ceil(2);
        for (bs, s) in [(&seen[..half], slot), (&seen[half..], slot + 1)] {
            if bs.is_empty() { continue; }
            let lo = bs.iter().fold(Vec3::INFINITY, |a, q| a.min(q.0 - q.1));
            let hi = bs.iter().fold(Vec3::NEG_INFINITY, |a, q| a.max(q.0 + q.1));
            let mid = (lo + hi) / 2.0;
            let rad = bs.iter().map(|q| q.0.distance(mid) + q.1).fold(0.0, f32::max) + 0.02;
            hb[s * 4..s * 4 + 4].copy_from_slice(&[mid.x, mid.y, mid.z, rad]);
        }
        slot += 2;
    }
    Fpv { f, hb, fly: fly | 64 }
}

pub const PATTE: usize = 8; // the paws' layers, 8 and 9: each seen by its bake alone

// a paw's bake: its camera (the eye's child, the eye's lens), its picture, the quad showing it; the paw's place in the eye at its last bake, the screen's size then
#[derive(Component)]
pub struct Cuisson { pub cam: Entity, pub ecran: Entity, pub img: Handle<Image>, pub quad: Handle<Affiche>, pub pos: Option<Vec3>, pub size: UVec2, pub encore: u8 }

// the picture over the view, already toned (the bake's camera tones as the eye's): sampled as is, at the nearest depth, shifted by dx (clip space)
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Affiche {
    #[uniform(0)]
    pub dx: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub img: Handle<Image>,
}
impl Material for Affiche {
    fn vertex_shader() -> ShaderRef { "embedded://tohu/heros/patte.wesl".into() }
    fn fragment_shader() -> ShaderRef { "embedded://tohu/heros/patte.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Premultiplied }
}

// some pipeline still compiling (the render world's, a frame or two late): a bake then may come out empty, so it goes on
#[derive(Resource, Clone, Default)]
pub struct Attente(pub Arc<AtomicBool>);
pub fn brancher(app: &mut App) {
    bevy::asset::embedded_asset!(app, "patte.wesl");
    let a = Attente::default();
    app.add_plugins(MaterialPlugin::<Affiche>::default()).insert_resource(a.clone());
    let Some(r) = app.get_sub_app_mut(RenderApp) else { return }; // none without a GPU (equilibre/)
    r.insert_resource(a).add_systems(Render, attente.after(RenderSystems::Queue));
}
fn attente(a: Res<Attente>, cache: Res<PipelineCache>) { a.0.store(cache.waiting_pipelines().next().is_some(), Ordering::Relaxed); }

// the walker's paws in the eye: each its species' living shader on its own box (base: that pass's uniforms), seen by its own bake
pub fn incarner(commands: &mut Commands, a: &mut super::Fabrique, o: &super::Outils, lay: &super::materiau::Disposition, pt: &Pattes, u: &std::collections::HashMap<String, Vec<f32>>, eye: Entity, proj: &Projection, size: UVec2) {
    for j in 0..pt.slots.len() {
        let mut base = vec![0u8; lay.size];
        for (k, x) in u { lay.put(&mut base, k, 0, x); }
        let b = a.buffers.add(bevy::render::storage::ShaderBuffer::new(base.clone(), bevy::asset::RenderAssetUsages::default()));
        let c = semer(commands, &mut a.images, &mut a.affiches, &mut a.meshes, eye, proj, j, size);
        commands.spawn((
            Mesh3d(o.cube.clone()),
            MeshMaterial3d(a.mats.add(super::materiau::Heros { u: b.clone(), sm: o.sm.clone(), ht: o.ht.clone(), sdf: o.sdf.clone(), v: pt.sp as u8 })),
            Transform::default(),
            bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver,
            RenderLayers::layer(PATTE + j),
            super::Vue1 { p: pt.clone(), j, sun: Vec3::from_slice(&u["SUN"]), u: b, base, moignon: 0 },
            c,
        ));
    }
}

// a paw's bake made: its camera, its picture (the screen's size), the quad that shows it
pub fn semer(commands: &mut Commands, images: &mut Assets<Image>, affiches: &mut Assets<Affiche>, meshes: &mut Assets<Mesh>, eye: Entity, proj: &Projection, j: usize, size: UVec2) -> Cuisson {
    let img = images.add(Image::new_target_texture(size.x.max(1), size.y.max(1), TextureFormat::Rgba8UnormSrgb, None));
    let cam = commands.spawn((
        Camera3d::default(),
        Camera { order: -1 - j as isize, is_active: false, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() },
        RenderTarget::Image(img.clone().into()),
        Tonemapping::AgX, // as the eye's (camera.rs): toned in the picture, shown as is
        Exposure { ev100: -(1.2f32).log2() },
        Msaa::Off,
        proj.clone(),
        RenderLayers::layer(PATTE + j),
        ChildOf(eye),
    )).id();
    let quad = affiches.add(Affiche { dx: Vec4::ZERO, img: img.clone() });
    let ecran = commands.spawn((Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))), MeshMaterial3d(quad.clone()), Transform::default(), bevy::camera::visibility::NoFrustumCulling, bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver)).id();
    Cuisson { cam, ecran, img, quad, pos: None, size, encore: 0 }
}

// each frame: a bake when there is none or the screen changed size (its camera on for a few frames, longer while pipelines compile), else its picture shifted by where the paw went
pub fn cuire(attente: Res<Attente>, fige: Res<super::Fige>, time: Res<Time>, windows: Query<&Window>, eye: Query<&Projection, With<crate::camera::Oeil>>, mut cams: Query<(&mut Camera, &mut Projection), Without<crate::camera::Oeil>>, mut images: ResMut<Assets<Image>>, mut affiches: ResMut<Assets<Affiche>>, mut paws: Query<(&super::Vue1, &mut Cuisson)>, me: Option<Res<crate::marche::Moi>>, zoom: Option<Res<crate::marche::lunette::Zoom>>, mut vis: Query<&mut Visibility>) {
    let (Ok(w), Ok(Projection::Perspective(p))) = (windows.single(), eye.single()) else { return };
    let (size, now) = (w.physical_size(), fige.0.unwrap_or(time.elapsed_secs()));
    let waiting = attente.0.load(Ordering::Relaxed);
    let (ty, tx) = ((p.fov / 2.0).tan(), (p.fov / 2.0).tan() * p.aspect_ratio);
    for (v, mut c) in &mut paws {
        if let Ok(mut s) = vis.get_mut(c.ecran) { s.set_if_neq(if me.as_ref().is_some_and(|m| m.mort.is_some() || m.derriere) || zoom.as_ref().is_some_and(|z| z.0 >= 0.5) { Visibility::Hidden } else { Visibility::Inherited }); } // dead: no paws, its body seen from outside; none through the walrus' scope
        // baked standing (the step's turn left out, as the JS's bake); the walker's gait and sway only shift the picture
        let sl = &v.p.slots[v.j];
        let (b0, _) = poser(&v.p, sl, now, v.p.corps.u, &Geste::default());
        let pos = me.as_ref().map_or(b0, |m| poser(&v.p, sl, now, m.allure.u, &Geste { gait: m.allure.gait, sway: m.allure.sway, ..default() }).0);
        if c.size != size {
            c.size = size;
            if let Some(mut i) = images.get_mut(&c.img) { i.resize(bevy::render::render_resource::Extent3d { width: size.x.max(1), height: size.y.max(1), depth_or_array_layers: 1 }); }
            c.pos = None;
        }
        if c.pos.is_none() { c.encore = 3; } // pipelined, the render world runs a frame behind: on for a few frames
        let on = c.encore > 0 || waiting;
        c.encore = c.encore.saturating_sub(1);
        if on { c.pos = Some(b0); } // the bake drawn this frame, before the eye's view
        if let Ok((mut cam, mut proj)) = cams.get_mut(c.cam) {
            if cam.is_active != on { cam.is_active = on; }
            if let Projection::Perspective(q) = &*proj && (q.fov != p.fov || q.aspect_ratio != p.aspect_ratio) { *proj = Projection::Perspective(p.clone()); }
        }
        let b = c.pos.unwrap();
        let dx = Vec4::new((pos.x / -pos.z - b.x / -b.z) / tx, (pos.y / -pos.z - b.y / -b.z) / ty, 0.0, 0.0);
        if affiches.get(&c.quad).is_some_and(|a| a.dx != dx) && let Some(mut a) = affiches.get_mut(&c.quad) { a.dx = dx; }
    }
}
