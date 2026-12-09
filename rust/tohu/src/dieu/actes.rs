// jeu/monstres.js dieu's pose and ACTES on the exported nodes: the idle (breathing, bored lids, bonnet, tail, butterflies), then the act over it.
// three's rotation.x += … is Euler XYZ (glam's EulerRot::XYZ); vise/haut set a joint's quaternion outright (as three's slerpQuaternions does).
use bevy::prelude::*;
use std::f32::consts::PI;

// the named joints (node indices), the shoulders' rest in the body's frame
pub struct J { pub roule: usize, pub assis: usize, pub tete: usize, pub machoire: usize, pub pompon: usize, pub queue: usize,
    pub oeil: [usize; 2], pub cuisse: [usize; 2], pub papillons: [usize; 3], pub ep: [usize; 2], pub co: [usize; 2], pub po: [usize; 2], pub abs: [Vec3; 2] }

// each act's length (s), the same names as the JS
pub const ACTES: [(&str, f32); 10] = [("baille", 2.8), ("gratte", 2.8), ("regarde", 3.2), ("applaudit", 2.6), ("rit", 3.8), ("pouce", 2.8), ("roule", 3.8), ("rote", 1.8), ("eternue", 2.2), ("tape", 2.2)];
pub fn duree(a: &str) -> Option<f32> { ACTES.iter().find(|x| x.0 == a).map(|x| x.1) }

struct P<'a> { j: &'a J, n: &'a mut [Transform], e: Vec<Vec3>, q: Vec<Option<Quat>> }
impl P<'_> {
    // the shoulder turned so the hand points at (x, y, z), by e
    fn vise(&mut self, i: usize, x: f32, y: f32, z: f32, e: f32) {
        let s = if i == 0 { -1.0 } else { 1.0 };
        let main = (Vec3::new(s * (2.15 + 0.1 * i as f32), 0.45, -4.75) - self.j.abs[i]).normalize();
        self.q[self.j.ep[i]] = Some(Quat::IDENTITY.slerp(Quat::from_rotation_arc(main, (Vec3::new(x, y, z) - self.j.abs[i]).normalize()), e));
    }
    // the thumb turned to the sky (in the shoulder's frame, as the JS)
    fn haut(&mut self, i: usize, e: f32) {
        let s = if i == 0 { -1.0 } else { 1.0 };
        let ep = self.q[self.j.ep[i]].unwrap_or(Quat::IDENTITY);
        self.q[self.j.po[i]] = Some(Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::new(-s * 0.4, 0.15, -0.4).normalize(), ep.inverse() * Vec3::Y), e));
    }
}

// n: the nodes at rest on entry, posed on return; a the act playing s seconds in
pub fn poser(j: &J, n: &mut [Transform], u: f32, a: Option<&str>, s: f32) {
    let len = n.len();
    let mut p = P { j, n, e: vec![Vec3::ZERO; len], q: vec![None; len] };
    p.e[j.assis].x = 0.015 * (u * 0.9).sin();
    p.e[j.tete].x = 0.04 * (u * 0.9 - 0.8).sin();
    p.e[j.tete].y = 0.12 * (u * 0.13).sin();
    let b = if u % 4.3 < 0.15 { 0.1 } else { 0.5 };
    let mut lid = [b, b * 0.9 + 0.08]; // bored: lids half shut
    p.e[j.pompon].z = 0.12 * (u * 1.1).sin();
    p.e[j.pompon].x = 0.08 * (u * 0.7).sin();
    p.e[j.queue].y = 0.35 * (u * 1.6).sin();
    p.e[j.queue].x = 0.1 * (u * 0.9).sin();
    for (k, &b) in j.papillons.iter().enumerate() {
        let (kf, t) = (k as f32, u * (0.7 + k as f32 * 0.13) + k as f32 * 2.1);
        p.n[b].translation += Vec3::new(t.cos() * (1.1 + 0.3 * kf), 0.5 * (t * 1.7 + kf).sin(), t.sin() * (1.0 + 0.2 * kf));
        p.e[b].y = -t;
        p.n[b].scale.x = 0.25 + 0.75 * (u * (13.0 + 2.0 * kf) + kf).sin().abs();
    }
    if let Some((a, d)) = a.and_then(|a| duree(a).map(|d| (a, d))) && s < d {
        let w = (s / 0.35).min((d - s) / 0.45).clamp(0.0, 1.0);
        if let Some(l) = acte(&mut p, a, s, w * w * (3.0 - 2.0 * w)) { lid = l; }
    }
    for (i, &o) in j.oeil.iter().enumerate() { p.n[o].scale.y = lid[i]; }
    for i in 0..len {
        if let Some(q) = p.q[i] { p.n[i].rotation = q; } else if p.e[i] != Vec3::ZERO { p.n[i].rotation = Quat::from_euler(EulerRot::XYZ, p.e[i].x, p.e[i].y, p.e[i].z); }
    }
}

// what each act does over the idle, e its weight (in 0.35 s, out 0.45 s); the eyelids if it moves them
fn acte(p: &mut P, a: &str, s: f32, e: f32) -> Option<[f32; 2]> {
    let j = p.j;
    match a {
        "baille" => { // the yawn: head up, mouth wide
            p.e[j.tete].x += 0.45 * e; p.e[j.machoire].x -= 0.85 * e; p.e[j.assis].x += 0.1 * e;
            for &x in &j.ep { p.e[x].x -= 0.12 * e; }
            Some([0.08, 0.1])
        }
        "gratte" => { // scratches his bonnet
            p.e[j.assis].x += 0.3 * e; p.vise(1, 0.4, 5.6, -5.2, e); p.e[j.co[1]].x += 0.3 * (s * 19.0).sin() * e; p.e[j.tete].z -= 0.18 * e; p.e[j.pompon].z += 0.3 * (s * 19.0).sin() * e;
            Some([0.25, 0.6])
        }
        "regarde" => { p.e[j.tete].y += 0.95 * (s / 3.2 * PI * 2.0).sin() * e; p.e[j.tete].x += 0.12 * e; Some([1.0, 1.0]) } // looks round at his four lands
        "applaudit" => { // claps under his chin
            let k = (s * 6.5).sin().abs();
            p.e[j.assis].x += 0.5 * e; p.e[j.tete].x += 0.45 * e; p.e[j.machoire].x -= 0.3 * e;
            p.vise(0, -0.12 - 0.8 * k, 1.0, -4.3, e); p.vise(1, 0.12 + 0.8 * k, 1.0, -4.3, e);
            Some([1.15, 1.15])
        }
        "rit" => { // bursts out laughing
            p.e[j.assis].x += 0.25 * e; p.e[j.roule].z += 0.07 * (s * 11.0).sin() * e; p.n[j.roule].translation.y += 0.08 * (s * 11.0).sin().abs() * e;
            p.e[j.tete].x += (0.5 + 0.08 * (s * 14.0).sin()) * e; p.e[j.machoire].x -= (0.55 + 0.25 * (s * 14.0).sin()) * e;
            for (i, &x) in j.ep.iter().enumerate() { p.e[x].x += (0.35 + 0.25 * (s * 9.0 + i as f32).sin()) * e; }
            p.e[j.queue].y += 0.5 * (s * 20.0).sin() * e;
            Some([0.12, 0.15])
        }
        "pouce" => { // the emperor's thumb up, a wink
            p.e[j.assis].x += 0.35 * e; p.vise(0, -3.2, 5.0, -4.2, e); p.haut(0, e); p.n[j.po[0]].scale = Vec3::splat(1.0 + 0.9 * e);
            p.e[j.tete].x += 0.12 * (s * 5.0).sin() * e; p.e[j.tete].z += 0.12 * e;
            Some([1.0, 0.12])
        }
        "roule" => { // rolls over onto his side, belly up, kicking
            let k = (s / 0.9).min((3.8 - s) / 0.9).clamp(0.0, 1.0);
            let r = k * k * (3.0 - 2.0 * k);
            let an = (PI / 2.0 + 0.4 + 0.2 * (s * 5.0).sin()) * r;
            p.e[j.roule].z += an; p.n[j.roule].translation.y += 0.75 * an.min(PI / 2.0).sin() + 0.1 * r;
            for (i, &c) in j.cuisse.iter().enumerate() { p.e[c].x += 0.6 * (s * 9.0 + i as f32 * 2.0).sin() * r; }
            for (i, &x) in j.ep.iter().enumerate() { p.e[x].x += 0.5 * (s * 8.0 + i as f32).sin() * r; }
            Some([0.6, 0.6])
        }
        "rote" => { // burps
            let k = (((s - 0.5) / 0.8).clamp(0.0, 1.0) * PI).sin().max(0.0);
            p.e[j.tete].x += 0.3 * k * e - 0.1 * e; p.e[j.machoire].x -= 0.5 * k; p.e[j.assis].x += 0.08 * e;
            Some([0.3, 0.3])
        }
        "eternue" => { // sneezes
            let up = (s / 1.3).min(1.0);
            let go = if s > 1.3 { (1.0 - (s - 1.3) / 0.6).max(0.0) } else { 0.0 };
            p.e[j.tete].x += (0.4 * up - 0.75 * go) * e; p.e[j.machoire].x -= (0.25 * up + 0.2 * go) * e; p.e[j.assis].x += (0.12 * up - 0.1 * go) * e;
            Some([0.05, 0.05])
        }
        "tape" => { // slaps the ground
            let up = (s / 0.9).min(1.0);
            let go = if s > 0.9 { (1.0 - (s - 0.9) / 0.15).max(0.0) } else { 1.0 };
            p.e[j.assis].x += 0.3 * e * go; p.vise(1, 2.8, 4.6, -4.2, up * up * go * e);
            if s > 1.05 && s < 1.3 { p.n[j.roule].translation.y += 0.08 * ((s - 1.05) * 40.0).sin(); }
            Some([1.1, 1.1])
        }
        _ => None,
    }
}
