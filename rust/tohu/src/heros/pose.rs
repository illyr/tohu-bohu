// The heroes' poses: jeu/especes.js's build (each piece's joint) and pose(who, u, gait), and what heros.js's draw makes of them for the shader:
// F (the body's frame into each piece's), HM (the world into the body's, in metres), HB (a ball round it, in the world).
use bevy::prelude::*;
use serde::Deserialize;

// a species' joints, especes.js's `at` (in the body's units, before its scale)
#[derive(Deserialize, Clone)]
pub struct At {
    pub hip: f32,
    pub leg: [f32; 2],
    pub head: [f32; 3],
    pub arm: [f32; 3],
    pub lift: Option<f32>,
    #[serde(rename = "weaponOn")]
    pub weapon_on: Option<String>,
    #[serde(default)]
    pub weapon: [f32; 6], // where the weapon sits in its piece (x mirrored), its turn
}
// a species as the shader knows it (poc/corps.js): its size and the ball round it standing; its eye's height and its own (especes.js build: eye, height)
#[derive(Deserialize, Clone)]
pub struct Espece { #[serde(default)] pub name: String, #[serde(default)] pub oeil: f32, #[serde(default)] pub taille: f32, pub s: f32, pub bs: [f32; 4], #[serde(default)] pub torso_w: f32, #[serde(default)] pub room: f32, pub at: At, #[serde(default)] pub eye: [f32; 4], pub morts: Option<super::morts::Gabarit>, #[serde(default)] pub ombre: Vec<super::ombres::Morceau>, #[serde(default)] pub pb: [Vec<([f32; 3], f32)>; 2] } // pb: the paws in the eye's balls, arms 2 (holding) and 3

impl At {
    // the arm raised to hold the weapon, standing (none when it hangs on the torso)
    fn lift(&self) -> f32 { if self.weapon_on.as_deref() == Some("torso") { 0.0 } else { self.lift.unwrap_or(0.15) } }
}

// three.js's Euler XYZ
fn rot(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_quat(Quat::from_rotation_x(x) * Quat::from_rotation_y(y) * Quat::from_rotation_z(z)) }
fn at(t: [f32; 3], r: Mat4) -> Mat4 { Mat4::from_translation(Vec3::from(t)) * r }

// one leg's hop at time u: how high in the air (70 % of it), how deep the squat to push off (the rest)
pub fn bond(u: f32, gait: f32) -> (f32, f32) {
    let p = (u * 5.0).rem_euclid(1.0);
    if gait <= 0.05 { (0.0, 0.0) } else if p < 0.7 { ((std::f32::consts::PI * p / 0.7).sin(), 0.0) } else { (0.0, (std::f32::consts::PI * (p - 0.7) / 0.3).sin()) }
}

// the six pieces (torso, head, arms left/right, legs left/right) in the body's frame at time u, gait 0 standing … 1 walking; legs: which still hang on
pub fn pose(a: &At, u: f32, gait: f32, legs: [bool; 2]) -> [Mat4; 6] {
    let w = (u * 9.0).sin() * gait;
    let breath = (u * 2.0).sin() * (1.0 - gait);
    let mut leg = [w * 0.6, -w * 0.6];
    let arm_x = [-w * 0.5 - a.lift() * (1.0 - gait), w * 0.5];
    let mut arm_z = [0.0; 2];
    let mut ty = a.hip + (u * 9.0).cos().abs() * 0.035 * gait + breath * 0.006;
    let tx = 0.12 * gait;
    let mut tz = 0.0;
    if legs[0] != legs[1] { // one leg: hops, 70 % of a hop in the air and a squat to push off; leaning over the leg, the arms out
        let (air, squat) = bond(u, gait);
        let k = if legs[0] { 0 } else { 1 };
        leg[k] = 0.5 * squat - 0.35 * air;
        ty -= 0.06 * squat;
        tz = if k == 0 { 0.12 } else { -0.12 };
        for (j, z) in arm_z.iter_mut().enumerate() { *z = if j == 0 { 1.0 } else { -1.0 } * (0.25 + 0.35 * air) * (gait * 3.0).min(1.0); }
    }
    let torso = at([0.0, ty, 0.0], rot(tx, 0.0, tz));
    let head = torso * at(a.head, rot(-0.1 * gait + breath * 0.03, (u * 0.7).sin() * 0.35 * (1.0 - gait), 0.0));
    let arm = |k: usize| torso * at([if k == 0 { -a.arm[0] } else { a.arm[0] }, a.arm[1], a.arm[2]], rot(arm_x[k], 0.0, arm_z[k]));
    let leg = |k: usize| at([if k == 0 { -a.leg[0] } else { a.leg[0] }, a.hip, a.leg[1]], rot(leg[k], 0.0, 0.0));
    [torso, head, arm(0), arm(1), leg(0), leg(1)]
}

// a matrix's top three rows, as the shader's mat3x4 reads them
pub fn rows(m: Mat4) -> [f32; 12] {
    let mut o = [0.0; 12];
    for r in 0..3 { o[r * 4..r * 4 + 4].copy_from_slice(&m.row(r).to_array()); }
    o
}

// the uniforms of one hero standing whole: F (6 × 12), HM (12), HB (16: its one ball, the rest unused); g: the body's place in the world (its scale the species' own)
pub struct Uni { pub f: [f32; 72], pub hm: [f32; 12], pub hb: [f32; 16] }
pub fn uniformes(e: &Espece, g: Mat4, pieces: &[Mat4; 6]) -> Uni {
    let mut f = [0.0; 72];
    for (pc, p) in pieces.iter().enumerate() {
        let mut m = p.inverse();
        if pc == 4 { m = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) * m; } // the right leg is the left one mirrored
        f[pc * 12..][..12].copy_from_slice(&rows(m));
    }
    let hm = rows(Mat4::from_scale(Vec3::splat(e.s)) * g.inverse());
    let (sc, _, _) = g.to_scale_rotation_translation();
    let c = g.transform_point3(Vec3::new(e.bs[0], e.bs[1], e.bs[2]));
    let mut hb = [0.0; 16];
    hb[..4].copy_from_slice(&[c.x, c.y, c.z, (e.bs[3] + 0.3) * e.s * (sc.y / sc.x).max(1.0)]);
    Uni { f, hm, hb }
}
