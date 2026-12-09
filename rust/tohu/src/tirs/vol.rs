// vignette.js target, throws and vol: where the cross points, the throws it makes from the hand, a shot's flight frame by frame (half the fall before the move, half after,
// in steps of 15 cm at most, stopped by the world's `blocked`); a boomerang out straight 0.7 s then home on a curve.
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use crate::marche::sol::Sol;

// especes.js's shot (and vignette.js's DISC): what it does, how it flies
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Arme {
    pub kind: String, pub damage: f32, pub size: Option<f32>, pub speed: f32, pub fall: f32, pub every: f32, pub count: Option<u32>, pub fan: f32, pub lob: Option<f32>, pub area: Option<f32>,
    pub sever: bool, pub along: bool, pub stick: bool, pub through: bool, pub back: bool, pub cuts: bool, pub mouth: bool, pub keep: bool,
    pub spin: Option<[f32; 3]>, pub life: Option<f32>, pub trail: Option<u32>, pub burst: Option<u32>, pub splash: Option<u32>, pub zap: Option<u32>, pub goo: Option<u32>,
}

// a shot in flight: its weapon (species, or none: the disc), who threw it (a bot's entity, none: the walker), where, how fast, since when; stuck: when it stopped
#[derive(Clone)]
// past: the body it went through last (the penguin's shards); body: it stopped in one
pub struct Tir { pub sp: Option<usize>, pub from: Option<Entity>, pub p: Vec3, pub v: Vec3, pub t: f64, pub stuck: f64, pub home: bool, pub roll: f32, pub rot: Vec3, pub past: Option<Entity>, pub body: bool, pub leurre: bool } // leurre: a fake's, harmless
impl Tir { pub fn new(sp: Option<usize>, from: Option<Entity>, p: Vec3, v: Vec3) -> Tir { Tir { sp, from, p, v, t: 0.0, stuck: 0.0, home: false, roll: 0.0, rot: Vec3::ZERO, past: None, body: false, leurre: false } } }

// the cross's aim: from the eye along its gaze, the first solid within 80 m (mod.rs tirer then its nearest foe's limb before it), the 20 cm steps summed as the JS's doubles
pub struct Cible { pub t0: f32, pub t: f32, pub point: Vec3 }
pub fn viser(sol: &Sol, o: Vec3, dir: Vec3, t0: f32) -> Cible {
    let (mut far, mut t) = (80.0f64, t0 as f64 + 0.2);
    while t < far { let q = o + dir * t as f32; if sol.blocked(q.x, q.y, q.z) { far = t; break; } t += 0.2; }
    Cible { t0, t: far as f32, point: o + dir * far as f32 }
}

// the throws: from (x, y, z), one speed per shot of the volley; the hand (None: the mouth, or no body) and the body's height (None: no body)
pub fn lancer(s: &Arme, me: Vec3, yaw: f32, o: Vec3, dir: Vec3, hand: Option<Vec3>, taille: Option<f32>, c: &Cible) -> (Vec3, Vec<Vec3>) {
    let n = s.count.unwrap_or(1); // shortcut: both arms on (lot 3d2 takes them)
    let reach = (taille.unwrap_or(1.5) / 1.5).min(1.0);
    let side = if taille.is_some() && !s.mouth { 0.25 * reach } else { 0.0 };
    let mut p = hand.unwrap_or(Vec3::new(me.x + yaw.cos() * side, me.y - if taille.is_none() { 0.35 } else if s.mouth { 0.1 } else { 0.3 * reach }, me.z - yaw.sin() * side));
    let (sp, g) = (s.speed, s.fall);
    if let Some(lob) = s.lob { // on what the cross is on, its low arc; out of reach or on the sky, the cross's way raised
        let d = c.point - p;
        let dh = d.x.hypot(d.z).max(1e-3);
        let disc = sp.powi(4) - g * (g * dh * dh + 2.0 * d.y * sp * sp);
        let pitch = if c.t < 79.0 && disc >= 0.0 { ((sp * sp - disc.sqrt()) / (g * dh)).atan() } else { dir.y.asin() + lob };
        let (cp, yaw0) = (pitch.cos(), (-d.x).atan2(-d.z));
        return (p, (0..n).map(|k| { let yaw = yaw0 + (k as f32 - (n - 1) as f32 / 2.0) * s.fan; Vec3::new(-yaw.sin() * cp * sp, pitch.sin() * sp, -yaw.cos() * cp * sp) }).collect());
    }
    if (p - o).dot(dir) > c.t - 0.3 { p = o + dir * c.t0; } // the foe nearer than the hand: from the eye
    let aside = dir.cross(Vec3::Y).normalize();
    (p, (0..n).map(|k| { // a pair: the first on the cross, the next 12 cm beside it
        let d = c.point + aside * (k as f32 * 0.12) - p;
        let dh = d.x.hypot(d.z);
        let mut pitch = d.y.atan2(dh);
        if g != 0.0 && dh > 0.1 { for _ in 0..3 { let t = dh / (sp * pitch.cos()); let miss = sp * pitch.sin() * t - g * t * t / 2.0 - d.y; pitch -= miss.atan2(dh); } } // raised for the fall, to the point
        let (c, l) = (pitch.cos(), if dh == 0.0 { 1.0 } else { dh });
        Vec3::new(d.x / l * c * sp, pitch.sin() * sp, d.z / l * c * sp)
    }).collect())
}

pub enum Fin { Vole, Arret, Parti }
// one frame of a shot; home: where its thrower catches it (a boomerang). Arret: it just stopped (where it is); Parti: gone (caught, or its while over)
// touche: the nearest limb met at a step's end (the body and where; it wounds it), none: the shot flies on
pub fn voler(d: &mut Tir, s: &Arme, dt64: f64, sol: &Sol, home: Vec3, vent: bool, touche: &mut dyn FnMut(&Tir, Vec3) -> Option<(Entity, Vec3)>) -> Fin { // vent: a gust blows (dangers/)
    let dt = dt64 as f32;
    d.t += dt64; // summed as the JS's doubles: 42 frames of 1/60 are past 0.7 s there, not in f32
    if d.stuck > 0.0 || d.t > s.life.unwrap_or(4.0) as f64 {
        if d.stuck == 0.0 { d.stuck = d.t; }
        return if d.t > d.stuck + if s.stick { (s.every * 8.0).min(4.0) } else { 1.0 } as f64 { Fin::Parti } else { Fin::Vole }; // a while where it stopped
    }
    if s.back {
        if d.t > 0.7 { d.home = true; }
        if d.home {
            let e = home - d.p;
            let l = e.length();
            if l < 0.8 { return Fin::Parti; }
            d.v += (e / l * s.speed - d.v) * (dt * 6.0).min(1.0);
        }
    }
    d.v.y -= s.fall * dt / 2.0;
    if vent && sol.zone(d.p.x, d.p.z) == Some("montagne") { d.v.x += 14.0 * dt; } // the mountain's gusts bend it east
    let n = (d.v.length() * dt / 0.15).ceil() as i32;
    let mut stop = false;
    for _ in 0..n {
        let q = d.p + d.v * (dt / n as f32);
        if s.cuts && !d.leurre && let Some(i) = sol.pont_a(q) { crate::dangers::ponts::couper(i); } // a rope bridge cut down (dangers/ponts.rs)
        let w = if d.home { None } else { touche(d, q) }; // a boomerang on its way home goes through what is in the way
        if w.is_some() || (!d.home && sol.blocked(q.x, q.y, q.z)) { 
            if let Some((b, at)) = w {
                if s.through { d.past = Some(b); d.p = q; continue; } // the penguin's shards fly on to the next foe
                d.p = at;
                d.body = true;
            }
            if s.back { d.home = true; } else { d.stuck = d.t; stop = true; }
            break;
        }
        d.p = q;
    }
    d.v.y -= s.fall * dt / 2.0;
    if stop { return Fin::Arret; }
    if let Some(sp) = s.spin { if s.along { d.roll += sp[1] * dt; } else { d.rot += Vec3::from(sp) * dt; } }
    Fin::Vole
}

// how it is drawn: point first along its way rolling on itself, or tumbling (three.js's Euler XYZ, summed)
pub fn tourne(d: &Tir, s: &Arme) -> Quat {
    if s.along { Quat::from_rotation_arc(Vec3::Y, d.v.normalize_or(Vec3::Y)) * Quat::from_rotation_y(d.roll) }
    else { Quat::from_rotation_x(d.rot.x) * Quat::from_rotation_y(d.rot.y) * Quat::from_rotation_z(d.rot.z) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Deserialize)]
    struct Me { x: f32, z: f32, eye: f32, yaw: f32, pitch: f32 }
    #[derive(Deserialize)]
    struct Th { x: f32, y: f32, z: f32, v: Vec<[f32; 3]> }
    #[derive(Deserialize)]
    struct Tc { t: f32, point: [f32; 3] }
    #[derive(Deserialize)]
    struct Lancer { sp: usize, me: Me, cam: [f32; 6], target: Tc, throws: Th, frames: Vec<Vec<Option<[f32; 4]>>> }

    // TOHU_TIRS=<folder of exporter-tirs.mjs's lancers.json>: each species' throws from 4 spots (the aim, where they leave, their speeds) and their flights, frame by frame
    #[test]
    fn tirs_comme_le_js() {
        let Ok(dir) = crate::reglages::temoin("TOHU_TIRS") else { return };
        let sol = Sol::lire(&format!("{}/marche.json", crate::ASSETS));
        let armes = super::super::Armes::lire();
        let ls: Vec<Lancer> = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/lancers.json")).unwrap()).unwrap();
        let (mut pire_v, mut pire_p, mut faux) = (0.0f32, 0.0f32, 0);
        for (k, l) in ls.iter().enumerate() {
            let a = &armes.especes[l.sp];
            let (me, yaw) = (Vec3::new(l.me.x, l.me.eye, l.me.z), l.me.yaw);
            let q = Quat::from_euler(EulerRot::YXZ, yaw, l.me.pitch, 0.0);
            let (o, dir) = (me, q * Vec3::NEG_Z);
            assert!((o - Vec3::new(l.cam[0], l.cam[1], l.cam[2])).length() < 1e-3 && (dir - Vec3::new(l.cam[3], l.cam[4], l.cam[5])).length() < 1e-4, "œil {k}");
            let c = viser(&sol, o, dir, 0.0);
            if (c.t - l.target.t).abs() > 0.01 { faux += 1; eprintln!("  lancer {k} ({}) : visée js {} m, rust {} m", a.name, l.target.t, c.t); continue; }
            assert!((c.point - Vec3::from(l.target.point)).length() < 1e-3);
            let js = Vec3::new(l.throws.x, l.throws.y, l.throws.z);
            let main = o + q * Vec3::from(a.grip);
            if !a.shot.mouth && (main - js).length() > 0.025 && (js - (o + dir * c.t0)).length() > 1e-3 { faux += 1; eprintln!("  lancer {k} ({}) : la prise à {} m de la main du js", a.name, (main - js).length()); }
            let (p, vs) = lancer(&a.shot, me, yaw, o, dir, (!a.shot.mouth).then_some(js), Some(a.taille), &c); // from the JS's hand: the grip sways with the paw
            let dp = (p - js).length();
            let dv = vs.iter().zip(&l.throws.v).map(|(v, w)| (*v - Vec3::from(*w)).length()).fold(0.0, f32::max);
            pire_v = pire_v.max(dv);
            if dp > 2e-3 || dv > 2e-2 || vs.len() != l.throws.v.len() { faux += 1; eprintln!("  lancer {k} ({}) : départ à {dp} m, vitesse à {dv} m/s", a.name); }
            // the flight, from the JS's own start: frame by frame where each shot is
            let mut ts: Vec<Tir> = l.throws.v.iter().map(|v| Tir::new(Some(l.sp), None, Vec3::new(l.throws.x, l.throws.y, l.throws.z), Vec3::from(*v))).collect();
            let (mut on, mut suivi) = (vec![true; ts.len()], vec![true; ts.len()]); // suivi: no mismatch yet
            for (f, fr) in l.frames.iter().enumerate() {
                for (j, d) in ts.iter_mut().enumerate() {
                    if !on[j] || !suivi[j] { continue; }
                    if let Fin::Parti = voler(d, &a.shot, 1.0 / 60.0, &sol, Vec3::new(me.x, me.y - 0.3, me.z), false, &mut |_, _| None) { on[j] = false; }
                    match fr[j] {
                        Some([x, y, z, st]) => { let e = (d.p - Vec3::new(x, y, z)).length(); pire_p = pire_p.max(e); if e > 5e-3 + 3e-5 * (d.p - js).length() || (st == 1.0) != (d.stuck > 0.0) || !on[j] { faux += 1; eprintln!("  lancer {k} ({}) tir {j} image {f} : à {e} m, arrêté js {st} rust {}", a.name, d.stuck); suivi[j] = false; } }
                        None => if on[j] { faux += 1; eprintln!("  lancer {k} ({}) tir {j} image {f} : parti en js, pas en rust", a.name); suivi[j] = false; },
                    }
                }
            }
        }
        eprintln!("{} lancers, {faux} faux, vitesse au pire à {pire_v} m/s, vol au pire à {pire_p} m", ls.len());
        assert_eq!(faux, 0);
    }
}
