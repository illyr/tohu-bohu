// The M shield, as jeu/vignette.js's (GUARD, shield, fold, bubble): M opens it 20 s at most, the walker untouchable but rooted
// (no step, no jump, no throw, no E, no R: Moi.abri), every harm passes it by (Vie.abri), the bots look past it; M again or its end
// folds it, then 60 s before it opens again. A pale bubble round the body (its back faces culled: unseen from inside, as the JS).
// TOHU_M=1: opened at the start (the captures, the tests).
// One bubble a species: online another player's body under its shield shows one too (its flag, reseau/).
use bevy::prelude::*;
use crate::{bots::Bot, marche::Moi, tirs::coups::Vie};

pub const MOST: f32 = 20.0;
pub const REST: f32 = 60.0;

#[derive(Resource, Default)]
pub struct Bouclier { pub on: bool, pub t: f32, pub rest: f32 }

#[derive(Component)]
struct Bulle(usize); // the species it wraps

pub struct BouclierPlugin;
impl Plugin for BouclierPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bouclier>();
        if !crate::heros::jeu_actif() { return; } // the world alone (captures without TOHU_JEU): no walker
        app.add_systems(Startup, bulle).add_systems(Update, garder);
    }
}

fn bulle(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let m = StandardMaterial { base_color: Color::srgba_u8(0x7f, 0xd0, 0xff, 56), unlit: true, alpha_mode: AlphaMode::Blend, ..default() }; // 0.22 opaque, no depth written (Bevy's blend pass)
    let (mesh, mat) = (meshes.add(Sphere::new(1.0).mesh().uv(32, 20)), mats.add(m));
    for k in 0..8 { commands.spawn((Bulle(k), Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Visibility::Hidden, Transform::default())); }
}

impl Bouclier {
    fn plier(&mut self) { if self.on { crate::sons::joue("bouclier.fin", None); (self.on, self.rest) = (false, REST); } }
}

fn garder(keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut s: ResMut<Bouclier>, mut me: ResMut<Moi>, mut bots: Query<(&Bot, &mut Vie)>, mut bulle: Query<(&Bulle, &mut Transform, &mut Visibility)>, mut d: Local<bool>) {
    let dt = time.delta_secs();
    let corps = bots.iter_mut().find(|(b, _)| b.hors);
    let vif = corps.as_ref().is_some_and(|(_, v)| v.dead.is_none());
    let auto = !*d && crate::reglages::lire::<u8>("TOHU_M") == Some(1) && vif;
    if auto { *d = true; }
    if keys.just_pressed(KeyCode::KeyM) || auto {
        if s.on { s.plier(); }
        else if me.corps.is_none() || !vif || me.en_vol() {}
        else if s.rest > 0.0 { crate::hud::annonce("La carte se recharge", format!("encore {} s", s.rest.ceil()), ""); }
        else { (s.on, s.t) = (true, MOST); crate::sons::joue("bouclier", None); info!("bouclier: ouvert, vie {:.0}", corps.as_ref().map_or(0.0, |(_, v)| v.life)); }
    }
    if s.on { s.t -= dt; if s.t <= 0.0 || !vif { s.plier(); info!("bouclier: replié, vie {:.0}", corps.as_ref().map_or(0.0, |(_, v)| v.life)); } }
    s.rest = (s.rest - dt).max(0.0);
    me.abri = s.on;
    if let Some((_, mut v)) = corps && v.abri != s.on { v.abri = s.on; }
    let mut ou = [None; 8];
    for (b, v) in &bots { if v.abri && v.dead.is_none() { ou[b.sp] = Some((if b.hors { Vec3::new(me.x, me.y, me.z) } else { Vec3::new(b.x, b.y, b.z) }, b.height)); } }
    for (k, mut tr, mut vis) in &mut bulle {
        let o = ou.get(k.0).copied().flatten();
        if o.is_some() != (*vis != Visibility::Hidden) { *vis = if o.is_some() { Visibility::Inherited } else { Visibility::Hidden }; }
        if let Some((p, h)) = o { *tr = Transform::from_xyz(p.x, p.y + h * 0.5, p.z).with_scale(Vec3::splat(h * 0.75 + 0.3 + 0.03 * (time.elapsed_secs() * 6.0).sin())); }
    }
}
