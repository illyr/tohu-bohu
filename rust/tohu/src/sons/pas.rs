// vignette.js foule: a footfall at each swing of the legs (each π/9 of the body's clock, walking), the ground under it (Sol::sous_pied),
// heavier and lower for a big body; the walker's at the ear, the bots' placed, fading sooner (r 2 m).
// shortcut: no hop's « bong… bing » on one leg (pas.cloche) and no landing beat, till the one-leg hops are ported
use crate::{bots::Bot, marche::{sol::Sol, Moi}, tirs::coups::Vie};
use bevy::prelude::*;

pub fn pas(sol: Option<Res<Sol>>, me: Option<Res<Moi>>, bots: Query<(&Bot, Option<&Vie>)>, mut vu: Local<[i32; 9]>) {
    let (Some(sol), Some(me)) = (sol, me) else { return };
    let mut foule = |i: usize, u: f32, gait: f32, at: Vec3, h: f32, moi: bool| {
        let k = (u * 9.0 / std::f32::consts::PI).floor() as i32;
        if k == vu[i] || gait < 0.3 { vu[i] = k; return; }
        vu[i] = k;
        let o = super::O { vol: (0.5 + h * 0.35).min(1.4), hauteur: (1.35 - h * 0.25).max(0.7), ecart: Some(0.0), r: Some(2.0), ..default() };
        super::avec(format!("pas.{}", sol.sous_pied(at.x, at.z, at.y)), (!moi).then_some(at + Vec3::Y * 0.1), o);
    };
    if let Some(c) = me.corps && me.mort.is_none() && me.y - sol.ground_at(me.x, me.z, me.y) < 0.1 {
        foule(8, me.allure.u, me.allure.gait, Vec3::new(me.x, me.y, me.z), c.taille, true);
    }
    for (b, v) in &bots { if !b.hors && v.is_none_or(|v| v.dead.is_none()) { foule(b.sp, b.u, b.gait, Vec3::new(b.x, b.gy, b.z), b.height, false); } }
}
