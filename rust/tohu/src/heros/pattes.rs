// The paws in the eye: vignette.js's pose() of the walker's two arms (in the eye's frame, `held`), and heros.js's fpv pass: each arm drawn k× farther along the
// same rays (k× as big: the same picture), in the walker's species pass alone (fly 64), its depth the nearest. The fitting (k, home, grip…) is the JS's, exported.
// Baked as vignette.js's cuit (06/12, raymarched each frame they cost the laptop 6–10 ms): each paw drawn by its own camera, a pose a picture at half the screen's size
// (the throw in NT steps, with the weapon in the fist or after it left, the left paw's deed in ND), then shown over the view (Affiche), shifted by what only moves it
// (sway, bob, breath, the rise after a throw, the flinch). Lit as facing north: the light no longer turns with the look.
// shortcut: the empty paw baked standing only (the JS bakes it bent back by the throw too: here only shifted), no wound baked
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
pub fn fpv(p: &Pattes, e: &Espece, cam: Mat4, ty: f32, aspect: f32, near: f32, paws: &[(&Slot, usize, (Vec3, Vec3))]) -> Fpv {
    let gm = p.corps.g();
    let gi = gm.inverse();
    let eye = cam.w_axis.truncate();
    let c = p.corps.scale[0] / p.k;
    let out = Mat4::from_translation(eye) * Mat4::from_scale(Vec3::splat(c)) * Mat4::from_translation(-eye);
    let view = cam.inverse();
    let tx = ty * aspect;
    let (nx, ny) = (1.0 / tx.hypot(1.0), 1.0 / ty.hypot(1.0)); // the frame's side planes
    let (mut f, mut hb, mut fly, mut slot) = (vec![], [0.0; 16], 0, 0);
    for &(sl, pc, (pos, r)) in paws { // pc: 2 the arm with the weapon in its fist, 3 an empty paw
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

// the baked poses (vignette.js cuitKey): T the throw with the weapon, O after it left, D the left paw's deed; each step l of NT or ND
pub const NT: u8 = 10;
pub const ND: u8 = 6;
pub const T: u8 = 0;
pub const O: u8 = 1;
pub const D: u8 = 2;
// what a baked pose is drawn as: the throw's or the deed's step (deed: the time whose swing is l / ND, poser's sine undone)
pub fn cuit((kind, l): (u8, u8)) -> Geste {
    if kind == D { Geste { deed: 0.45 * (l as f32 / ND as f32).asin() / std::f32::consts::PI, ..default() } } else { Geste { thrust: l as f32 / (NT - 1) as f32, deed: 9.0, ..default() } }
}
// the piece a pose draws: the arm with the weapon in its fist, or an empty paw
pub fn piece(sl: &Slot, (kind, _): (u8, u8)) -> usize { if sl.holds && kind == T { 2 } else { 3 } }

// one baked pose: its key, its picture, the quad's material showing it, the paw's place in the eye at its bake
pub struct Pic { pub key: (u8, u8), pub img: Handle<Image>, pub quad: Handle<Affiche>, pub pos: Vec3 }
// a paw's bake: its camera (the eye's child, the eye's lens), its poses' pictures, those still to bake (each on for 2 frames: the render world a frame behind), the quad, the screen's size
#[derive(Component)]
pub struct Cuisson { pub cam: Entity, pub ecran: Entity, pub pics: Vec<Pic>, pub todo: Vec<usize>, pub tours: u8, pub size: UVec2, pub attendu: bool }
impl Cuisson {
    pub fn recuire(&mut self) { (self.todo, self.tours) = ((0..self.pics.len()).chain([0]).collect(), 0); } // the standing pose again at the end: the first frames into a new or resized picture come out empty
    // the pose baked this frame
    pub fn en_cours(&self) -> Option<(u8, u8)> { self.todo.first().map(|&i| self.pics[i].key) }
}
pub fn demi(size: UVec2) -> UVec2 { (size / 2).max(UVec2::ONE) }

// the walker's hand as its paws show it (vignette.js frame: the throw, the weapon out, the rise back; the deed, the flinch); thrust..flinch as Geste's
#[derive(Resource)]
pub struct Bras { pub thrust: f32, pub out: bool, pub rise: f32, pub deed: f32, pub flinch: f32, swing: f32, since: f32, ready: f32, acted: f32, life: f32 }
impl Default for Bras { fn default() -> Self { Bras { thrust: 0.0, out: false, rise: 0.0, deed: 9.0, flinch: 0.0, swing: 9.0, since: 9.0, ready: 0.0, acted: 0.0, life: 0.0 } } }
// shortcut: the deed follows a spell spent (the JS's: every E pressed, even at nobody)
pub fn bras(time: Res<Time>, main: Option<Res<crate::tirs::Main>>, armes: Option<Res<crate::tirs::Armes>>, me: Option<Res<crate::marche::Moi>>, moi: Query<(&crate::bots::Bot, &crate::tirs::coups::Vie, &crate::pouvoirs::Pouvoir)>, mut b: ResMut<Bras>) {
    let (Some(main), Some(armes), Some(sp)) = (main, armes, me.and_then(|m| m.corps.map(|c| c.sp))) else { return };
    let dt = time.delta_secs().min(0.1);
    if main.ready > b.ready + 1e-4 { b.swing = 0.0; } // thrown this frame (tirs.rs tirer)
    b.ready = main.ready;
    b.swing += dt;
    let s = &armes.especes[sp].shot;
    b.out = !s.keep && (if s.back { main.away >= 3 } else { main.ready > 0.15 }) && b.swing > 0.12;
    let t = (b.swing / 0.25).min(1.0);
    b.thrust = if t < 1.0 { (std::f32::consts::PI * t).sin() } else { 0.0 };
    b.since = if b.out { 0.0 } else { b.since + dt };
    b.rise = 1.0 - (b.since / 0.2).min(1.0);
    b.deed += dt;
    b.flinch = (b.flinch - dt * 4.0).max(0.0);
    if let Some((_, v, p)) = moi.iter().find(|(o, ..)| o.hors) {
        if p.acted > b.acted + 1e-4 { b.deed = 0.0; }
        if v.life < b.life { b.flinch = 1.0; }
        (b.acted, b.life) = (p.acted, v.life);
    }
}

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
    app.add_plugins(MaterialPlugin::<Affiche>::default()).insert_resource(a.clone()).init_resource::<Bras>();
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
        let c = semer(commands, &mut a.images, &mut a.affiches, &mut a.meshes, eye, proj, j, &pt.slots[j], size);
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

// a paw's poses' pictures: the one with the weapon throws (with it, then without), the left one empty has its deed; the screen's half size
pub fn poses(images: &mut Assets<Image>, affiches: &mut Assets<Affiche>, sl: &Slot, size: UVec2) -> Vec<Pic> {
    let keys: Vec<(u8, u8)> = if sl.holds { (0..NT).map(|l| (T, l)).chain((0..NT).map(|l| (O, l))).collect() } else { std::iter::once((T, 0)).chain((1..=ND).filter(|_| sl.i == 1).map(|l| (D, l))).collect() };
    let h = demi(size);
    keys.into_iter().map(|key| {
        let img = images.add(Image::new_target_texture(h.x, h.y, TextureFormat::Rgba8UnormSrgb, None));
        Pic { key, quad: affiches.add(Affiche { dx: Vec4::ZERO, img: img.clone() }), img, pos: Vec3::ZERO }
    }).collect()
}

// a paw's bake made: its camera, its poses' pictures (half the screen's size), the quad that shows them
pub fn semer(commands: &mut Commands, images: &mut Assets<Image>, affiches: &mut Assets<Affiche>, meshes: &mut Assets<Mesh>, eye: Entity, proj: &Projection, j: usize, sl: &Slot, size: UVec2) -> Cuisson {
    let pics = poses(images, affiches, sl, size);
    let cam = commands.spawn((
        Camera3d::default(),
        Camera { order: -1 - j as isize, is_active: false, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() },
        RenderTarget::Image(pics[0].img.clone().into()),
        Tonemapping::AgX, // as the eye's (camera.rs): toned in the picture, shown as is
        Exposure { ev100: -(1.2f32).log2() },
        Msaa::Off,
        proj.clone(),
        RenderLayers::layer(PATTE + j),
        ChildOf(eye),
    )).id();
    let ecran = commands.spawn((Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))), MeshMaterial3d(pics[0].quad.clone()), Transform::default(), bevy::camera::visibility::NoFrustumCulling, bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver)).id();
    let mut c = Cuisson { cam, ecran, pics, todo: vec![], tours: 0, size, attendu: false };
    c.recuire();
    c
}

// each frame: the poses still to bake, one at a time (again when the screen changed size), else the pose the hand is in, its picture shifted by where the paw went
pub fn cuire(attente: Res<Attente>, fige: Res<super::Fige>, time: Res<Time>, bras: Res<Bras>, windows: Query<&Window>, eye: Query<&Projection, With<crate::camera::Oeil>>, mut cams: Query<(&mut Camera, &mut Projection, &mut RenderTarget), Without<crate::camera::Oeil>>, mut images: ResMut<Assets<Image>>, mut affiches: ResMut<Assets<Affiche>>, mut paws: Query<(&super::Vue1, &mut Cuisson)>, me: Option<Res<crate::marche::Moi>>, zoom: Option<Res<crate::marche::lunette::Zoom>>, mut ecrans: Query<(&mut Visibility, &mut MeshMaterial3d<Affiche>)>) {
    let (Ok(w), Ok(Projection::Perspective(p))) = (windows.single(), eye.single()) else { return };
    let (size, now) = (w.physical_size(), fige.0.unwrap_or(time.elapsed_secs()));
    let waiting = attente.0.load(Ordering::Relaxed);
    let (ty, tx) = ((p.fov / 2.0).tan(), (p.fov / 2.0).tan() * p.aspect_ratio);
    let d = (std::f32::consts::PI * bras.deed.min(0.45) / 0.45).sin();
    for (v, mut c) in &mut paws {
        let sl = &v.p.slots[v.j];
        if c.size != size {
            c.size = size;
            let h = demi(size);
            for pic in &c.pics { if let Some(mut i) = images.get_mut(&pic.img) { i.resize(bevy::render::render_resource::Extent3d { width: h.x, height: h.y, depth_or_array_layers: 1 }); } }
            c.recuire();
        }
        if waiting { c.attendu = true; } else if c.attendu { c.attendu = false; c.recuire(); } // some pipeline was compiling: what was baked meanwhile may have come out empty
        if c.tours >= 2 && !waiting { c.todo.remove(0); c.tours = 0; } // baked: the next (its pipelines still compiling: again)
        let now_baking = c.todo.first().copied();
        if let Some(i) = now_baking {
            c.tours += 1;
            c.pics[i].pos = poser(&v.p, sl, now, v.p.corps.u, &cuit(c.pics[i].key)).0; // as dessiner draws it this frame
        }
        if let Ok((mut cam, mut proj, mut target)) = cams.get_mut(c.cam) {
            if cam.is_active != now_baking.is_some() { cam.is_active = now_baking.is_some(); }
            if let Some(i) = now_baking && !matches!(&*target, RenderTarget::Image(t) if t.handle == c.pics[i].img) { *target = RenderTarget::Image(c.pics[i].img.clone().into()); }
            if let Projection::Perspective(q) = &*proj && (q.fov != p.fov || q.aspect_ratio != p.aspect_ratio) { *proj = Projection::Perspective(p.clone()); }
        }
        // the pose the hand is in (vignette.js cuire): the throw's step, the weapon in the fist or gone; the left paw's deed; else standing (a stump always: only shifted)
        let key = if v.moignon != 0 { (T, 0) } else if sl.holds { (if bras.out { O } else { T }, (bras.thrust * (NT - 1) as f32).round() as u8) } else if sl.i == 1 && bras.deed < 0.45 && (d * ND as f32).round() >= 1.0 { (D, (d * ND as f32).round() as u8) } else { (T, 0) };
        let pick = |k| c.pics.iter().position(|q| q.key == k).filter(|i| !c.todo.contains(i));
        let Some(i) = pick(key).or_else(|| pick((T, 0))) else { continue }; // not baked yet: standing, or nothing
        let g = Geste { gait: 0.0, sway: [0.0; 2], thrust: bras.thrust, rise: bras.rise, deed: bras.deed, flinch: bras.flinch };
        let pos = me.as_ref().map_or(c.pics[i].pos, |m| poser(&v.p, sl, now, m.allure.u, &Geste { gait: m.allure.gait, sway: m.allure.sway, ..g }).0);
        let b = c.pics[i].pos;
        let dx = Vec4::new((pos.x / -pos.z - b.x / -b.z) / tx, (pos.y / -pos.z - b.y / -b.z) / ty, 0.0, 0.0);
        if affiches.get(&c.pics[i].quad).is_some_and(|a| a.dx != dx) && let Some(mut a) = affiches.get_mut(&c.pics[i].quad) { a.dx = dx; }
        if let Ok((mut s, mut m)) = ecrans.get_mut(c.ecran) {
            s.set_if_neq(if me.as_ref().is_some_and(|m| m.mort.is_some() || m.derriere) || zoom.as_ref().is_some_and(|z| z.0 >= 0.5) { Visibility::Hidden } else { Visibility::Inherited }); // dead: no paws, its body seen from outside; none through the walrus' scope
            if m.0 != c.pics[i].quad { m.0 = c.pics[i].quad.clone(); }
        }
    }
}
