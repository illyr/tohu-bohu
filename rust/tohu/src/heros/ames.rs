// The essences (jeu/heros.js draw()'s souls, the POC's essence()): a will-o'-the-wisp where a body burnt away, growing as it burns (age 0 → EDUR),
// floating and bobbing, shooting up thinning out once picked up (got 0 → 0.6), and its beam to the sky; drawn by the dying shader of its species.
use bevy::prelude::*;
use serde::Deserialize;
use super::morts::{smooth01, EDUR};

// shortcut: over the feet where it lay, not over its trunk (as the JS); one a species at once (its fire slot)
#[derive(Deserialize, Clone, Debug)]
pub struct Ame { pub sp: usize, pub p: [f32; 3], pub age: f32, pub got: f32 }

// its fire as the shader takes it: middle and seed (FH), width, height, strength, beam's height (FW); its beam's top
#[derive(Clone, Copy)]
pub struct Feu { pub fh: [f32; 4], pub fw: [f32; 4], pub sc: f32 }
pub fn feu(a: &Ame, t: f32) -> Option<Feu> {
    let i = a.sp as f32;
    let (k, l, g) = (smooth01(a.age / EDUR), smooth01((a.age - EDUR) / 0.35), if a.got < 0.0 { 0.0 } else { a.got / 0.6 });
    if g >= 1.0 { return None; }
    let y = a.p[1] + 0.25 + 0.06 * (t * 2.2 + i).sin() * l + k * 0.5 + 2.5 * g * g;
    let z = if g > 0.0 { 1.0 - g } else if l < 1.0 { (k * 4.0).min(1.0) } else { 0.9 + 0.1 * (t * 5.0 + i).sin() };
    Some(Feu { fh: [a.p[0], y, a.p[2], i * 0.37], fw: [0.85 * k.sqrt() * (1.0 - 0.6 * g), k * (1.0 + g), z, 80.0 * k * k], sc: y + k * (1.0 + g) * 0.15 + 80.0 * k * k })
}
// what its box must hold, seen from eye: the flame, its beam (a thread wider far off: 4 × 0.0018 of its distance, at least 0.12 m) from it to its top
pub fn boules(f: &Feu, eye: Vec3) -> Vec<(Vec3, f32)> {
    if f.fw[2] <= 0.0 { return vec![]; }
    let (a, b) = (Vec3::new(f.fh[0], f.fh[1], f.fh[2]), Vec3::new(f.fh[0], f.sc, f.fh[2]));
    let r = 0.15 + 0.008 * eye.distance(a).max(eye.distance(b));
    vec![(a, 1.2), (a, r), (b, r)]
}
// the studio's clock: older, and once picked up, shooting up again and again
pub fn avancer(a: &mut Ame, dt: f32) {
    a.age += dt;
    if a.got >= 0.0 { a.got = (a.got + dt) % 0.6; }
}
