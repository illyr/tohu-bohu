// The countryside's rope bridges (vignette.js ropes, cutBridge): a cutting shot (Arme.cuts, not a fake's) through one cuts it down: its planks fall
// 2 s into the torrent then vanish, its cells and solids out of reach, whoever stood on it thrown onto a bank (the red veil); back whole at 15 s.
use crate::{marche::{sol::Sol, Moi}, tirs::voile::Voile};
use bevy::prelude::*;
use std::sync::Mutex;

static COUPES: Mutex<Vec<usize>> = Mutex::new(Vec::new());
/// a shot cut bridge i (tirs/vol.rs), applied in the frame's dangers
pub fn couper(i: usize) { if let Ok(mut c) = COUPES.lock() { c.push(i); } }

/// a bridge's part (monde/construire.rs, from monde.bin's pont): its bridge, its height whole
#[derive(Component)]
pub struct Pont(pub usize, pub f32);

#[derive(Default)]
pub(super) struct Chute(Vec<f32>, f32); // each bridge's speed down; the last frame's time (TOHU_PONT)

pub(super) fn ponts(time: Res<Time>, mut sol: ResMut<Sol>, mut me: ResMut<Moi>, mut voile: ResMut<Voile>, mut q: Query<(&Pont, &mut Transform, &mut Visibility)>, mut v: Local<Chute>) {
    let dt = time.delta_secs().min(0.1);
    v.0.resize(sol.ponts.len(), 0.0);
    if let Some(i) = crate::reglages::lire::<usize>("TOHU_PONT") && i < sol.ponts.len() { // TOHU_PONT=i: bridge i seen from TOHU_PONT_D m (9; 0: on its deck) at 1 s, cut at TOHU_PONT_T s (3; the captures')
        let (was, d, quand) = (v.1, crate::reglages::lire::<f32>("TOHU_PONT_D").unwrap_or(9.0), crate::reglages::lire::<f32>("TOHU_PONT_T").unwrap_or(3.0));
        v.1 = time.elapsed_secs();
        let c = sol.ponts[i].cases[sol.ponts[i].cases.len() / 2];
        let (x, z) = sol.centre(c);
        if was < 1.0 && v.1 >= 1.0 { if d == 0.0 { let y = sol.ponts[i].deck; me.poser(&sol, x, z, y + 0.3); } else { crate::regles::regarder(&mut me, &sol, Vec3::new(x, sol.ponts[i].deck, z), d); } }
        if was < quand && v.1 >= quand { couper(i); }
    }
    for i in COUPES.lock().map(|mut c| std::mem::take(&mut *c)).unwrap_or_default() {
        if sol.ponts.get(i).is_none_or(|r| r.coupe > 0.0) { continue; }
        sol.couper(i, true);
        v.0[i] = 0.0;
        let (cases, deck) = (sol.ponts[i].cases.clone(), sol.ponts[i].deck);
        if me.rive(&sol, &cases, deck) { voile.rouge = 1.0; }
    }
    let mut bouge = vec![None; sol.ponts.len()];
    for i in 0..sol.ponts.len() {
        if sol.ponts[i].coupe == 0.0 { continue; }
        sol.ponts[i].coupe += dt;
        let t = sol.ponts[i].coupe;
        if t > 15.0 { sol.couper(i, false); bouge[i] = Some(0.0); continue; }
        if t < 2.0 { v.0[i] += 20.0 * dt; } // down into the torrent
        bouge[i] = Some(v.0[i]);
    }
    if bouge.iter().all(Option::is_none) { return; }
    for (p, mut tr, mut vis) in &mut q {
        let Some(s) = bouge[p.0] else { continue };
        let t = sol.ponts[p.0].coupe;
        if t == 0.0 { tr.translation.y = p.1; *vis = Visibility::Inherited; continue; }
        if t < 2.0 { tr.translation.y -= s * dt; } else if *vis != Visibility::Hidden { *vis = Visibility::Hidden; }
    }
}
