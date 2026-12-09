// The walk, as jeu/vignette.js's frame() moves the walker: W A S D, the mouse looks (a click takes it, Échap lets it go), Espace jumps,
// the pads throw; the ground and the walls from sol.rs. Embodied (heros/jeu.rs sets `corps`): the species' eye, height and leap, the owl's glide; else the eye at 1.6 m.
// Off in the replays and the captures (TOHU_HEROS, TOHU_CAPTURE): their camera stays where they put it; TOHU_JEU=1 captures the game itself.
pub mod sol;
pub mod lunette;

use crate::camera::{Oeil, Vues};
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};
use sol::{Fond, Sol, Sorte, STEP};

const SPEED: f32 = 7.0;
const GRAVITY: f32 = 22.0;
const EYE: f32 = 1.6; // no body: the eye at 1.6 m
const TALL: f32 = 1.8;

// the walker's body, what the walk asks of it (especes.js build: eye, height; vignette.js LEAP, the owl's glide)
// and what its wounds leave it (tirs/ sets them each frame): pace (legs lost, iced, hopping; 0 dead), crouch (no legs 0.4, dead 0.2), a hop's dip, the view's lean, one leg's clock
// shortcut: no shield yet
#[derive(Clone, Copy)]
pub struct Incarne { pub sp: usize, pub oeil: f32, pub taille: f32, pub saut: f32, pub plane: bool, pub pace: f32, pub crouch: f32, pub hop: f32, pub roll: f32, pub cloche: bool, pub elan: f32 } // elan: ×1.25 with the Plume boon (bonus/)
// vignette.js's death cam: its clock, the death's surprise beat (lag), the way it faced as it fell, how far round it the eye starts (its face first)
#[derive(Clone, Copy)]
pub struct Mortcam { pub t: f32, pub lag: f32, pub yaw0: f32, face: f32 }

pub fn actif() -> bool { std::env::var("TOHU_HEROS").is_err() && (std::env::var("TOHU_CAPTURE").is_err() || std::env::var("TOHU_JEU").is_ok()) }

// a pad's throw: from where it took off to its landing, an arc h above the straight line
struct Vol { x: f32, z: f32, y: f32, to: Vec3, t: f32, h: f32, dur: f32, fatal: Option<Fond> } // fatal: thrown into the deep ground, dead on arrival

#[derive(Resource, Default)]
pub struct Moi { pub x: f32, pub z: f32, pub y: f32, pub yaw: f32, pub pitch: f32, pub eye: f32, pub fly: bool, vx: f32, vz: f32, vy: f32, vol: Option<Vol>, sur: Option<usize>, pub corps: Option<Incarne>, pub allure: Allure, pub mort: Option<Mortcam>, pub plonge: Option<Fond>, pub sort: Option<crate::pouvoirs::K>, pub rush: Option<Vec2>, pub abri: bool, pub stun: f32, pub derriere: bool, pub cam: Vec3 } // derriere: seen from behind (V), cam: where the eye's camera stands (oeil()); plonge: landed in the deep ground, tirs/ kills its body; abri: under its M shield, rooted (bouclier/); stun: stunned, rooted (etourdi/); sort, rush: the spell it is under, its charge (pouvoirs/ sets them)
// what moves the paws in the eye (vignette.js paws()): the body's clock, its gait, the paws lagging the look
#[derive(Default, Clone, Copy)]
pub struct Allure { pub u: f32, pub gait: f32, pub sway: [f32; 2], look: Option<[f32; 2]> }
impl Moi {
    pub fn oeil(&self) -> f32 { self.corps.map_or(EYE, |c| c.oeil) }
    /// the aim's ray: from the camera along the gaze, and how far along it the walker stands (vignette.js target t0: nothing nearer counts)
    pub fn rayon(&self) -> (Vec3, Vec3, f32) {
        let (eye, dir) = (Vec3::new(self.x, self.eye, self.z), Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0) * Vec3::NEG_Z);
        let o = if self.derriere && self.mort.is_none() { self.cam } else { eye };
        (o, dir, (eye - o).dot(dir).max(0.0))
    }
    // vignette.js knock: a blunt blow throws it back l·0.3 m (vx, vz at l m/s), as far as it can land, in 0.4 s
    // thrown over the edge before any wall: into it (vignette.js tumble), a metre past the brink and down
    pub fn pousser(&mut self, sol: &Sol, vx: f32, vz: f32) {
        let l = vx.hypot(vz).max(1e-6);
        let tall = self.corps.map_or(TALL, |c| c.taille);
        let mut k = 0.5;
        while k <= l * 0.3 {
            let (x, z) = (self.x + vx / l * k, self.z + vz / l * k);
            if let Some(f) = sol.fond(x, z) { return self.culbute(sol, x, z, vx / l, vz / l, f, 0.6, 0.45); }
            if !sol.can(x, z, self.y, (self.x, self.z), tall, true) { break; }
            k += 0.5;
        }
        let mut k = l * 0.3;
        while k > 0.5 {
            let (x, z) = (self.x + vx / l * k, self.z + vz / l * k);
            if sol.can(x, z, self.y, (self.x, self.z), self.corps.map_or(TALL, |c| c.taille), true) && !sol.deep(x, z) {
                self.vol = Some(Vol { x: self.x, z: self.z, y: self.y, to: Vec3::new(x, sol.ground_at(x, z, self.y), z), t: 0.0, h: 0.6, dur: 0.4, fatal: None });
                return;
            }
            k -= 0.5;
        }
    }
    // vignette.js tumble: thrown into the deep ground at (x, z), dead on arrival
    #[allow(clippy::too_many_arguments)]
    fn culbute(&mut self, sol: &Sol, x: f32, z: f32, ux: f32, uz: f32, f: Fond, h: f32, dur: f32) {
        self.vol = Some(Vol { x: self.x, z: self.z, y: self.y, to: Vec3::new(x + ux, sol.floor(x, z) - 1.0, z + uz), t: 0.0, h, dur, fatal: Some(f) });
    }
    // vignette.js the river's flood: dragged at (vx, vz) m/s, into the falls if it goes that far
    pub fn entrainer(&mut self, sol: &Sol, vx: f32, vz: f32, dt: f32) {
        if self.vol.is_some() || self.fly || self.mort.is_some() { return; }
        let (x, z) = (self.x + vx * dt, self.z + vz * dt);
        if let Some(f) = sol.fond(x, z) { self.culbute(sol, x, z, vx / 4.0, vz / 4.0, f, 0.4, 0.5); } else { self.souffler(sol, vx * dt, vz * dt); }
    }
    // vignette.js hurt: thrown up to 4 m back from where the danger struck (sx, sz), as far as it may stand
    // vignette.js cutBridge: who stood on the cut bridge (its cells, within 0.5 m of its deck) flies onto the nearest bank in 0.6 s; true: it did
    pub fn rive(&mut self, sol: &Sol, cases: &[usize], deck: f32) -> bool {
        if !sol.case(self.x, self.z).is_some_and(|c| cases.contains(&c)) || (self.y - deck).abs() > 0.5 { return false; }
        let tall = self.corps.map_or(TALL, |c| c.taille);
        for d in 2..14 { for a in 0..16 {
            let (x, z) = (self.x + (a as f32 * 0.39).cos() * d as f32, self.z + (a as f32 * 0.39).sin() * d as f32);
            if !sol.case(x, z).is_some_and(|c| cases.contains(&c)) && sol.can(x, z, self.y, (self.x, self.z), tall, true) {
                self.vol = Some(Vol { x: self.x, z: self.z, y: self.y, to: Vec3::new(x, sol.ground_at(x, z, self.y), z), t: 0.0, h: 1.5, dur: 0.6, fatal: None });
                return true;
            }
        } }
        true // no bank: it falls with the planks (shortcut: the JS lets it stand on air till it moves, as here)
    }
    pub fn jeter(&mut self, sol: &Sol, s: Vec2) {
        let d = (self.x - s.x).hypot(self.z - s.y);
        let (ux, uz) = if d > 0.1 { ((self.x - s.x) / d, (self.z - s.y) / d) } else { (self.yaw.sin(), self.yaw.cos()) };
        let tall = self.corps.map_or(TALL, |c| c.taille);
        let mut k = 4.0;
        while k > 0.5 {
            let (x, z) = (self.x + ux * k, self.z + uz * k);
            if sol.can(x, z, self.y, (self.x, self.z), tall, true) { self.vol = Some(Vol { x: self.x, z: self.z, y: self.y, to: Vec3::new(x, sol.ground_at(x, z, self.y), z), t: 0.0, h: 1.0, dur: 0.45, fatal: None }); return; }
            k -= 0.5;
        }
    }
    // vignette.js's death cam begins: the killer within 25 m framed beyond the body (a little left), else a three-quarter view; looking down on it
    pub fn mourir(&mut self, killer: Option<Vec2>, lag: f32) {
        let yaw0 = self.yaw;
        self.yaw = match killer.filter(|k| k.distance(Vec2::new(self.x, self.z)) < 25.0) { Some(k) => (self.x - k.x).atan2(self.z - k.y) - 0.3, None => yaw0 + 2.3 };
        self.pitch = -0.3;
        let f = yaw0 + std::f32::consts::PI - self.yaw;
        self.mort = Some(Mortcam { t: 0.0, lag, yaw0, face: f.sin().atan2(f.cos()) });
        (self.vx, self.vz, self.vol) = (0.0, 0.0, None);
    }
    // blown (dx, dz) where it may stand: not flying, not thrown, not dead (vignette.js gust, surf)
    pub fn souffler(&mut self, sol: &Sol, dx: f32, dz: f32) {
        if self.vol.is_some() || self.fly || self.mort.is_some() || !sol.can(self.x + dx, self.z + dz, self.y, (self.x, self.z), self.corps.map_or(TALL, |c| c.taille), true) { return; }
        (self.x, self.z) = (self.x + dx, self.z + dz);
        self.y = sol.ground_at(self.x, self.z, self.y);
    }
    // put down at (x, z) by a spell (vignette.js poser); bounced to (x, y, z) rolled up in a ball
    pub fn poser(&mut self, sol: &Sol, x: f32, z: f32, from: f32) { (self.x, self.z, self.vx, self.vz, self.vy, self.vol) = (x, z, 0.0, 0.0, 0.0, None); self.y = sol.ground_at(x, z, from); }
    pub fn bondir(&mut self, to: Vec3) { self.vol = Some(Vol { x: self.x, z: self.z, y: self.y, to, t: 0.0, h: 2.0, dur: 0.8, fatal: None }); }
    pub fn en_vol(&self) -> bool { self.vol.is_some() }
    pub fn en_l_air(&self) -> bool { self.vy != 0.0 } // vignette.js: me.vy !== 0 (a jump shakes the clinging ones off)
    pub fn monte(&self) -> bool { self.vy > 0.0 } // just jumped
    // back whole on its feet at (x, z)
    pub fn renaitre(&mut self, sol: &Sol, x: f32, z: f32) { let (yaw, pitch) = (self.yaw, self.pitch); self.vue(sol, x, z, yaw, pitch.clamp(-0.6, 0.6), None); }
    // vignette.js view(): standing there, or a fixed camera at `height`
    pub fn vue(&mut self, sol: &Sol, x: f32, z: f32, yaw: f32, pitch: f32, height: Option<f32>) {
        let y = sol.ground_at(x, z, f32::INFINITY);
        *self = Moi { x, z, y, yaw, pitch, fly: height.is_some(), eye: height.unwrap_or(y + self.oeil()), corps: self.corps, allure: self.allure, ..default() };
    }
}

pub struct MarchePlugin;
impl Plugin for MarchePlugin {
    fn build(&self, app: &mut App) {
        if !actif() { return; }
        app.init_resource::<lunette::Zoom>().add_systems(Startup, (partir.after(crate::camera::poser), lunette::poser))
            .add_systems(Update, (souris.run_if(crate::salle::en_jeu), lunette::viser, vues, marcher.run_if(crate::salle::en_jeu), oeil).chain());
    }
}

// where the page starts (data-at), or on the audit's view asked (TOHU_VUE), held still as the JS's fixed cameras
pub fn partir(mut commands: Commands, vues: Res<Vues>) {
    let sol = Sol::lire(&format!("{}/marche.json", crate::ASSETS));
    let mut me = Moi::default();
    match crate::reglages::lire::<usize>("TOHU_VUE") {
        Some(k) => vue(&mut me, &sol, vues.0[k].transform()),
        None => { let [x, z, yaw, pitch] = sol.depart; me.vue(&sol, x, z, yaw.to_radians(), pitch.to_radians(), None); }
    }
    // TOHU_PRES=k: 9 m from the bot k (marche.json's folk), facing it (its knees), on the first walkable spot round it (to watch them, the captures)
    if let Some(g) = crate::reglages::lire::<usize>("TOHU_PRES").and_then(|k| sol.gens.get(k)) {
        let gy = sol.floor(g.x, g.z);
        if let Some((x, z)) = (0..16).map(|a| a as f32 * std::f32::consts::TAU / 16.0).map(|a| (g.x + 9.0 * a.sin(), g.z + 9.0 * a.cos())).find(|&(x, z)| sol.can(x, z, gy, (g.x, g.z), 1.8, false)) {
            me.vue(&sol, x, z, (-(g.x - x)).atan2(-(g.z - z)), 0.0, None);
            me.vue(&sol, x, z, me.yaw, (gy + 0.3 - me.eye).atan2(9.0), None);
        }
    }
    commands.insert_resource(me);
    commands.insert_resource(sol);
}
fn vue(me: &mut Moi, sol: &Sol, t: Transform) {
    let (yaw, pitch, _) = t.rotation.to_euler(EulerRot::YXZ);
    me.vue(sol, t.translation.x, t.translation.z, yaw, pitch, Some(t.translation.y));
}

// 1–8: the audit's views, a fixed camera till a key moves it
fn vues(input: Res<ButtonInput<KeyCode>>, vues: Res<Vues>, sol: Res<Sol>, mut me: ResMut<Moi>) {
    for (i, v) in vues.0.iter().enumerate() {
        if input.just_pressed(crate::camera::TOUCHES[i]) { vue(&mut me, &sol, v.transform()); }
    }
}

// a click takes the mouse, Échap gives it back; while held it turns the eye (0.0025 a pixel, the pitch within ±1.4; less through the scope)
pub fn souris(mut w: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>, clic: Res<ButtonInput<MouseButton>>, touches: Res<ButtonInput<KeyCode>>, motion: Res<AccumulatedMouseMotion>, mut me: ResMut<Moi>, pages: Option<Res<crate::pages::Pages>>, (zoom, fov): (Res<lunette::Zoom>, Res<crate::monde::Fov>)) {
    let Ok((win, mut c)) = w.single_mut() else { return };
    if crate::pages::ouverte(&pages) { return; } // a page read (pages/): its clicks are its own
    if clic.just_pressed(MouseButton::Left) && win.focused { c.grab_mode = CursorGrabMode::Locked; c.visible = false; }
    if touches.just_pressed(KeyCode::Escape) || !win.focused { c.grab_mode = CursorGrabMode::None; c.visible = true; }
    if c.grab_mode != CursorGrabMode::Locked { return; }
    let k = 0.0025 * (1.0 + (20f32.to_radians() / fov.0 - 1.0) * zoom.0); // slower through the walrus' scope, as its view narrows
    me.yaw -= motion.delta.x * k * if me.sort == Some(crate::pouvoirs::K::Hypnose) { -1.0 } else { 1.0 }; // hypnotised: left is right
    me.pitch = (me.pitch - motion.delta.y * k).clamp(-1.4, 1.4);
}

// a pad throws the walker onto its landing, whichever way they come at it; once left, it throws again
fn fly(me: &mut Moi, sol: &Sol, dt: f32) -> bool {
    let Some(v) = &mut me.vol else {
        let p = if me.fly { None } else { sol.tremplins.iter().position(|p| (me.x - p.x).hypot(me.z - p.z) < 1.1 && (me.y - p.y).abs() < 0.3) };
        if let Some(k) = p && p != me.sur {
            let q = &sol.tremplins[k];
            let to = Vec3::new(q.tx, sol.ground_at(q.tx, q.tz, f32::INFINITY), q.tz);
            me.vol = Some(Vol { x: me.x, z: me.z, y: me.y, to, t: 0.0, h: (to.y - me.y).max(0.0) + 3.0, dur: 1.1, fatal: None });
            crate::sons::joue("tremplin", None);
        }
        me.sur = p;
        return false;
    };
    me.vy = 0.0;
    v.t = (v.t + dt / v.dur).min(1.0);
    let (t, to) = (v.t, v.to);
    me.x = v.x + (to.x - v.x) * t;
    me.z = v.z + (to.z - v.z) * t;
    me.y = v.y + (to.y - v.y) * t + v.h * 4.0 * t * (1.0 - t);
    if t == 1.0 && let Some(f) = v.fatal { (me.y, me.plonge, me.vol) = (to.y, Some(f), None); }
    else if t == 1.0 { me.y = sol.ground_at(me.x, me.z, to.y); me.vol = None; crate::sons::joue("atterrit", None); }
    true
}

pub fn marcher(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, sol: Res<Sol>, mut me: ResMut<Moi>, mut mouille: Local<bool>) {
    use crate::pouvoirs::K;
    let k = |c| keys.pressed(c) as i32 as f32;
    let dt = time.delta_secs().min(0.05);
    if keys.just_pressed(KeyCode::KeyV) { me.derriere = !me.derriere; }
    if crate::reglages::lire::<u8>("TOHU_V") == Some(1) { me.derriere = true; } // TOHU_V=1: always from behind (the captures) // two views only, the eye or over the shoulder (vignette.js behind)
    if me.corps.is_none() { me.derriere = false; }
    let tourne = crate::reglages::lire::<u8>("TOHU_TOURNE") == Some(1); // TOHU_TOURNE=1: walking round (the network tests)
    if tourne { me.yaw += dt * 0.7; }
    let f = if me.sort == Some(K::Piment) || tourne { 1.0 } else { k(KeyCode::KeyW) - k(KeyCode::KeyS) }; // a spell: the chilli runs it on, the hypnosis swaps its sides, the dance turns it on the spot
    let r = (k(KeyCode::KeyD) - k(KeyCode::KeyA)) * if me.sort == Some(K::Hypnose) { -1.0 } else { 1.0 };
    if me.sort == Some(K::Danse) { me.yaw += dt * 5.0; }
    avancer(&mut me, &sol, dt, f, r, keys.just_pressed(KeyCode::Space));
    let w = me.corps.is_some() && sol.wet(me.x, me.z, me.y);
    if w && !*mouille { crate::sons::joue("plouf", None); } // into the water (vignette.js body.mouille)
    *mouille = w;
    if me.corps.is_some() { allure(&mut me, dt); }
    if me.mort.is_some() { me.pitch = me.pitch.clamp(-1.3, -0.05); } // round its body, from above
}

// vignette.js frame() and paws(): the body's clock runs with its speed, the gait up to 1 at 1.5 m/s; the paws sway against the look's turn, a little behind it
fn allure(me: &mut Moi, dt: f32) {
    let speed = if me.vol.is_some() { 0.0 } else { me.vx.hypot(me.vz) };
    let (yaw, pitch, cloche) = (me.yaw, me.pitch, me.corps.is_some_and(|c| c.cloche));
    let a = &mut me.allure;
    a.gait = (speed / 1.5).min(1.0);
    a.u += dt * if cloche { 0.45 } else { (speed / 2.5).max(1.0) }; // on one leg, the hops' own beat
    let [y0, p0] = a.look.unwrap_or([yaw, pitch]);
    a.look = Some([yaw, pitch]);
    let w = 1.0 - (-12.0 * dt).exp();
    let dt = dt.max(1e-3);
    a.sway[0] += (((yaw - y0) / dt * 0.01).clamp(-0.06, 0.06) - a.sway[0]) * w;
    a.sway[1] += ((-(pitch - p0) / dt * 0.01).clamp(-0.05, 0.05) - a.sway[1]) * w;
}

// one frame of the walker: f forward (−1 back), r right (−1 left), a jump asked
pub fn avancer(me: &mut Moi, sol: &Sol, dt: f32, f: f32, r: f32, saut: bool) {
    let soil = sol.sorte(me.x, me.z);
    let oeil = me.oeil();
    let (crouch, hop) = me.corps.map_or((1.0, 0.0), |c| (c.crouch, c.hop));
    let s = me.sort;
    if saut && me.vy == 0.0 && !me.fly && me.vol.is_none() && me.mort.is_none() && !me.abri && me.stun <= 0.0 && !s.is_some_and(|k| k.cale()) { me.vy = 6.6 * me.corps.map_or(1.0, |c| c.saut * c.elan); crate::sons::joue("saut", None); }
    if fly(me, sol, dt) { me.eye = me.y + oeil; } else { pas(me, sol, dt, f, r, soil); }
    let gonfle = if s == Some(crate::pouvoirs::K::Gonfle) { 0.5 } else { 0.0 };
    if !me.fly { let k = if me.vy != 0.0 { 1.0 } else { (dt * 12.0).min(1.0) }; me.eye += (me.y + oeil * crouch + hop - soil.enfonce() + gonfle - me.eye) * k; } // a jump is not smoothed away; no legs: crawling, one: a dip as it lands
}

// walking on the ground or falling, when no pad throws
fn pas(me: &mut Moi, sol: &Sol, dt: f32, f: f32, r: f32, soil: Sorte) {
    if f != 0.0 || r != 0.0 { me.fly = false; }
    let sort = match me.sort { _ if me.abri || me.stun > 0.0 => 0.0, Some(k) if k.cale() => 0.0, Some(crate::pouvoirs::K::Gonfle) => 0.45, Some(crate::pouvoirs::K::Piment) => 1.4, _ => 1.0 }; // held, swollen, burning
    let wish = SPEED * if sol.wet(me.x, me.z, me.y) { 0.45 } else { 1.0 } * soil.pas() * me.corps.map_or(1.0, |c| c.pace * c.elan) * sort / f.hypot(r).max(1.0);
    let (sin, cos, from, tall) = (me.yaw.sin(), me.yaw.cos(), me.y, me.corps.map_or(TALL, |c| c.taille));
    let grip = if soil == Sorte::Glace { (dt * 1.5).min(1.0) } else { 1.0 }; // on the ice the body keeps its way and turns slowly
    me.vx += ((-sin * f + cos * r) * wish - me.vx) * grip;
    me.vz += ((-cos * f - sin * r) * wish - me.vz) * grip;
    if let Some(v) = me.rush { (me.vx, me.vz) = (v.x, v.y); } // a charge: straight on, the keys do nothing
    if me.vx.hypot(me.vz) < 0.05 { me.vx = 0.0; me.vz = 0.0; }
    if !me.fly && (me.vx != 0.0 || me.vz != 0.0) {
        // one axis at a time, to slide along the walls; can() asks from where the walker stands now
        // shortcut: embodied, the JS leaps over holes and tumbles into them (lava, void: a death); here they stay walls to the feet (a shove or a gust still throws it in: culbute), till the leap is ported
        if sol.can(me.x + me.vx * dt, me.z, from, (me.x, me.z), tall, true) { me.x += me.vx * dt; } else { me.vx = 0.0; }
        if sol.can(me.x, me.z + me.vz * dt, from, (me.x, me.z), tall, true) { me.z += me.vz * dt; } else { me.vz = 0.0; }
        let g = sol.ground_at(me.x, me.z, from);
        if me.vy == 0.0 && g < me.y - STEP { me.vy = -0.01; } // off a ledge: a fall, not a snap down
        else { me.y = if me.vy != 0.0 { me.y.max(g) } else { g }; } // in a jump the ground only catches it
    }
    if me.vy != 0.0 {
        me.vy -= GRAVITY * dt * if me.vy < 0.0 && me.corps.is_some_and(|c| c.plane) { 0.3 } else { 1.0 }; // the owl's fall slowed to a glide
        me.y += me.vy * dt;
        let g = sol.ground_at(me.x, me.z, me.y);
        if me.y <= g {
            me.y = g; me.vy = 0.0; crate::sons::joue("atterrit", None);
            if me.corps.is_some() && me.mort.is_none() && me.vol.is_none() && let Some(f) = sol.fond(me.x, me.z) { let (x, z) = (me.x, me.z); me.culbute(&sol, x, z, 0.0, 0.0, f, 0.0, 0.4); } // landed in it (lava, the void, icy water)
        }
    }
}

// the eye where the walker looks from; seen from behind (V): over the right shoulder as in The Witcher 3, close, the body at ~40 % of the width;
// dead (vignette.js's death cam): further back round its body, its face first till the surprise has played, then to its killer, a slow drift;
// both pulled in a step short of the first wall between
fn oeil(mut me: ResMut<Moi>, sol: Res<Sol>, time: Res<Time>, mut cam: Query<&mut Transform, With<Oeil>>) {
    let Ok(mut t) = cam.single_mut() else { return };
    let eye = Vec3::new(me.x, me.eye, me.z);
    let tall = me.corps.map_or(TALL, |c| c.taille);
    let (yaw, roll, d, side, up) = match me.mort {
        Some(d0) => {
            let s = ((d0.t - d0.lag - 0.5) / 1.1).clamp(0.0, 1.0);
            (me.yaw + d0.face * (1.0 - s * s * (3.0 - 2.0 * s)) + 0.25 * (d0.t * 0.7).sin(), 0.0, 2.2 + tall * 1.6, 0.0, 0.3)
        }
        None => {
            let roll = me.corps.map_or(0.0, |c| c.roll);
            let roll = if roll == 0.0 && me.stun > 0.0 && !me.fly { (time.elapsed_secs() * 5.0).sin() * 0.05 * (me.stun * 2.0).min(1.0) } else { roll }; // stunned: the view sways
            let d = 0.8 + tall;
            (me.yaw, roll, if me.derriere { d } else { 0.0 }, d * 0.3, 0.1 + tall * 0.15)
        }
    };
    let q = Quat::from_euler(EulerRot::YXZ, yaw, me.pitch, roll); // three.js's "YXZ" order
    if d == 0.0 { *t = Transform::from_translation(eye).with_rotation(q); me.cam = eye; return; }
    let (x, z) = (me.x + yaw.sin() * me.pitch.cos() * d + yaw.cos() * side, me.z + yaw.cos() * me.pitch.cos() * d - yaw.sin() * side);
    let to = Vec3::new(x, (me.eye + up + (-me.pitch).sin() * d).max(sol.floor(x, z) + 0.4), z);
    let n = ((to - eye).length() / 0.25).ceil().max(1.0) as usize;
    let k = (0..n).take_while(|&k| { let p = eye + (to - eye) * (k + 1) as f32 / n as f32; !sol.blocked(p.x, p.y, p.z) }).count();
    let f = if k == n { 1.0 } else { k.saturating_sub(1) as f32 / n as f32 };
    me.cam = eye + (to - eye) * f;
    *t = Transform::from_translation(me.cam).with_rotation(q);
}

#[cfg(test)]
mod tests {
    use super::*;
    // the audit's views, read as yaw and pitch then turned back into the eye's rotation (three.js's "YXZ"): the same gaze
    #[test]
    fn vues_en_yaw_pitch() {
        let vues: Vec<crate::camera::Vue> = serde_json::from_str(&std::fs::read_to_string(format!("{}/vues.json", crate::ASSETS)).unwrap()).unwrap();
        for v in &vues {
            let q = v.transform().rotation;
            let (yaw, pitch, _) = q.to_euler(EulerRot::YXZ);
            assert!((Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0) * Vec3::NEG_Z).angle_between(q * Vec3::NEG_Z) < 1e-4, "{q:?}"); // the gaze only: a view's roll is dropped, as the JS's view()
        }
    }
    // TOHU_MARCHE=<folder of exporter-marche.mjs's parcours.json>: the JS walker stepped 1/60 s a frame with keys pressed; the same keys here, the same places
    #[test]
    fn marche_comme_le_js() {
        let Ok(dir) = crate::reglages::temoin("TOHU_MARCHE") else { return };
        #[derive(serde::Deserialize)]
        struct Depart { x: f32, z: f32, y: f32, yaw: f32, eye: f32, #[serde(default)] u: f32 }
        #[derive(serde::Deserialize)]
        struct Parcours { name: String, start: Depart, steps: Vec<(usize, String, Option<f32>)>, frames: Vec<[f32; 8]>, #[serde(default)] corps: usize }
        #[derive(serde::Deserialize)]
        struct Esp { name: String, oeil: f32, taille: f32 }
        #[derive(serde::Deserialize)]
        struct Jeu { especes: Vec<Esp> }
        let sol = Sol::lire(&format!("{}/marche.json", crate::ASSETS));
        let jeu: Option<Jeu> = std::fs::read_to_string(format!("{}/heros/jeu.json", crate::ASSETS)).ok().map(|t| serde_json::from_str(&t).unwrap());
        let ps: Vec<Parcours> = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/parcours.json")).unwrap()).unwrap();
        let mut faux = vec![];
        for p in &ps {
            let s = &p.start;
            let corps = p.corps.checked_sub(1).map(|k| { let e = &jeu.as_ref().expect("heros/jeu.json").especes[k]; crate::heros::incarne(k, &e.name, e.oeil, e.taille) }); // the walker embodied: its species' body as heros/jeu.rs gives it
            let mut me = Moi { x: s.x, z: s.z, y: s.y, yaw: s.yaw, eye: s.eye, corps, allure: Allure { u: s.u, ..default() }, ..default() };
            let (mut k, mut pire) = (0, 0f32);
            for (n, keys, yaw) in &p.steps {
                if let Some(y) = yaw { me.yaw = y.to_radians(); }
                let has = |c| keys.contains(c) as i32 as f32;
                for i in 0..*n {
                    avancer(&mut me, &sol, 1.0 / 60.0, has('W') - has('S'), has('D') - has('A'), i == 0 && keys.contains('+'));
                    if me.corps.is_some() { allure(&mut me, 1.0 / 60.0); }
                    let js = p.frames[k];
                    let e = [me.x - js[0], me.y - js[1], me.z - js[2], me.eye - js[3], me.allure.u - js[7]].iter().fold(0f32, |m, d| m.max(d.abs()));
                    if e > pire { pire = e; }
                    if e > 0.01 && faux.len() < 6 { faux.push(format!("{} image {k}: rust {:.3} {:.3} {:.3} {:.3}, js {:?}", p.name, me.x, me.y, me.z, me.eye, &js[..4])); }
                    k += 1;
                }
            }
            eprintln!("{} : {k} images, écart max {pire:.5} m", p.name);
        }
        assert!(faux.is_empty(), "{}", faux.join("\n"));
    }
}
