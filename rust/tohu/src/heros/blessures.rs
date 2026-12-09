// The heroes' wounds: jeu/heros.js's hit (a shot on a piece, kept in that piece's frame) and upHits (each hero's row of the hits' texture,
// sorted by piece, and per piece a ball round what sticks out of it).
use bevy::prelude::*;
use serde::Deserialize;

pub const MAXHIT: usize = 32;
// poc/corps.js's HIT: the kinds the shader carves
pub const QUILL: u8 = 1;
pub const SLIT: u8 = 2;
pub const BURN: u8 = 3;
pub const DENT: u8 = 4;
pub const PIT: u8 = 5;
pub const FROST: u8 = 6;
pub const SPEAR: u8 = 7;
pub const GAPE: u8 = 8;
pub const HOLE: u8 = 9;
pub const PIN: u8 = 10; // the second weapons' (armes2/): the doll's pin, the squirrel's bite, the dentures', the owl's tattoo
pub const BITE: u8 = 11;
pub const DENTIER: u8 = 12;
pub const TATOU: u8 = 13;
// how far each kind sticks out of the skin (quills, spears, …): the piece's ball grows round them
const REACH: [f32; 14] = [0.12, 0.33, 0.0, 0.0, 0.0, 0.12, 0.14, 0.88, 1.17, 0.0, 0.14, 0.0, 0.0, 0.0];

// a wound in its piece's frame (the right leg's mirrored): where, along what, a turn round it, its size, when
#[derive(Deserialize, Clone, Debug)]
pub struct Touche { pub pc: usize, pub kind: u8, pub p: [f32; 3], pub d: [f32; 3], pub u: [f32; 3], pub sz: f32, pub t0: f32 }

// a shot on piece pc (its matrix in the world: piece), at a point of the world along dir, leaving the marks ks; spin in [0, 1) turns the mark round the shot
pub fn toucher(hits: &mut Vec<Touche>, piece: Mat4, pc: usize, ks: &[u8], point: Vec3, dir: Vec3, t: f32, torso_w: f32, spin: f32) {
    let m = piece.inverse();
    let (mut p, mut d) = (m.transform_point3(point), m.transform_vector3(dir).normalize());
    if pc == 4 { p.x = -p.x; d.x = -d.x; }
    let u = Quat::from_axis_angle(d, spin * std::f32::consts::PI) * d.cross(if d.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }).normalize();
    let w = d.cross(u);
    let two = ks.len() == 2 && ks[0] == ks[1]; // the owl's two blades, side by side
    for (j, &k) in ks.iter().enumerate() {
        let at = if two { p + w * if j > 0 { 0.03 } else { -0.03 } } else { p };
        let sz = if k == SLIT && !two { 1.3 } else if k == GAPE { torso_w * 0.4 } else { 1.0 };
        hits.push(Touche { pc, kind: k, p: at.to_array(), d: d.to_array(), u: u.to_array(), sz, t0: t });
    }
    if hits.len() > MAXHIT { hits.drain(..hits.len() - MAXHIT); }
}

// one hero's share of the uniforms: its texture row (MAXHIT × 3 texels), per piece the hits' range (start | end << 8) and the ball round what sticks out, its count
#[derive(Clone)]
pub struct Rangs { pub ht: Vec<f32>, pub hr: [i32; 6], pub hs: [f32; 24], pub hn: i32 }
pub fn rangs(hits: &[Touche]) -> Rangs {
    let mut r = Rangs { ht: vec![0.0; MAXHIT * 12], hr: [0; 6], hs: [0.0; 24], hn: hits.len() as i32 };
    let mut k = 0;
    for pc in 0..6 {
        let (k0, mut sticks) = (k, vec![]);
        for (j, t) in hits.iter().enumerate().filter(|(_, t)| t.pc == pc) {
            let [px, py, pz] = t.p;
            let [dx, dy, dz] = t.d;
            let [ux, uy, uz] = t.u;
            r.ht[k * 12..][..12].copy_from_slice(&[px, py, pz, (pc + 8 * t.kind as usize + 128 * j) as f32, dx, dy, dz, t.t0, ux, uy, uz, t.sz]);
            k += 1;
            let reach = if t.kind == PIT { 0.06 * t.sz + 0.06 } else { REACH[t.kind as usize] };
            if reach != 0.0 { sticks.push((Vec3::from(t.p), reach)); }
        }
        r.hr[pc] = (k0 | (k << 8)) as i32;
        let (c, rad) = if sticks.is_empty() { (Vec3::ZERO, -1e3) } else { hull(&sticks) };
        r.hs[pc * 4..][..4].copy_from_slice(&[c.x, c.y, c.z, rad]);
    }
    r
}

// poc/corps.js's hull: a ball round balls (centred on their box)
pub fn hull(bs: &[(Vec3, f32)]) -> (Vec3, f32) {
    let lo = bs.iter().fold(Vec3::INFINITY, |a, (c, r)| a.min(c - *r));
    let hi = bs.iter().fold(Vec3::NEG_INFINITY, |a, (c, r)| a.max(c + *r));
    let c = (lo + hi) / 2.0;
    (c, bs.iter().map(|(q, r)| q.distance(c) + r).fold(f32::MIN, f32::max))
}
