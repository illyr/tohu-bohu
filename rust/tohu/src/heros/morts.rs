// The heroes' deaths as jeu/heros.js hands them to the dying shader (the death itself is the shader's, poc/corps.js): its clock, the limbs falling limp,
// the head looking down while stunned, the balls round what is left, the blood pools; and poc/corps.js's pace (dsp, deathT).
use bevy::prelude::*;
use serde::Deserialize;

pub const EDUR: f32 = 0.8; // dead and still: the body burns away in this long
const STUN: f32 = 0.8;
const FREEZE: f32 = 0.3; // the stop at a fall's first contact
// the deaths: 1 criblé … 13 volatilisé (jeu/morts.js)
fn dsp(dk: u8) -> f32 { if dk == 9 || dk == 11 { 1.0 } else { 0.8 } }
fn imp(dk: u8) -> Option<f32> { match dk { 1 => Some(0.8), 2 => Some(0.4), 3 => Some(0.9), 5 => Some(0.65), 6 => Some(0.75), 9 => Some(0.12), 10 => Some(1.05), _ => None } }
// where the remains top out, in share of the height: the burning eats down from there
fn top(dk: u8) -> f32 { [0.0, 0.35, 0.35, 0.35, 0.7, 0.35, 0.35, 0.7, 0.15, 0.1, 0.35, 0.3, 0.3, 0.2][dk as usize] }
// the falls that leave the limbs limp: [delay, duration, 1 on its back / -1 on its face]
fn fall(dk: u8) -> Option<[f32; 3]> { match dk { 1 => Some([0.1, 0.7, -1.0]), 2 => Some([0.05, 0.35, 1.0]), 3 => Some([0.2, 0.7, 1.0]), 10 => Some([0.35, 0.7, 1.0]), _ => None } }
// s since the fall started → the death's clock (it stops FREEZE s at the first contact)
pub fn death_t(dk: u8, r: f32) -> f32 { let s = r * dsp(dk); match imp(dk) { Some(i) if s > i => i.max(s - FREEZE * dsp(dk)), _ => s } }

fn cl01(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn smooth01(x: f32) -> f32 { let k = cl01(x); k * k * (3.0 - 2.0 * k) }
fn sm(a: f32, b: f32, x: f32) -> f32 { smooth01((x - a) / (b - a)) }
fn sqr(x: f32) -> f32 { x * x }

// what a species' deaths need (corps.js consts and rig), in its own units
#[derive(Deserialize, Clone)]
pub struct Gabarit {
    pub g: [f32; 4], // height, back, front, the height to cut in two
    pub g2: [f32; 2], // half width, a third of the torso
    pub bl: [f32; 4], // the ball round the laid pieces
    pub ar: [f32; 6], // a ball round each piece's pivot
    pub st: [[f32; 3]; 6], // the pivots
    pub hip: f32,
    pub hp: [f32; 3],
    pub a0: [f32; 3],
    pub a1: [f32; 3],
    pub l0: [f32; 3],
    pub l1: [f32; 3],
    pub zb: f32,
    pub zf: f32,
    pub hz: [f32; 3],
    pub al: f32,
    pub aw: f32,
    pub lr: f32,
    #[serde(default)]
    pub o: Vec<[f32; 3]>, // each piece's pivot (the blast throws them from there)
}
// a hero's death: which, its clock (s), its stun, when it lies still; the blast's throws (11), its blood
#[derive(Deserialize, Clone)]
pub struct Mort { pub dk: u8, pub t: f32, pub lag: f32, pub still: f32, pub bt: Option<Vec<[f32; 4]>>, pub pool: Option<Flaque> }
// a pool: where it spreads from (x y z, radius, seed, slope x z), when, and the drops under the feet while stunned
#[derive(Deserialize, Clone)]
pub struct Flaque { pub t1: f32, pub body: [f32; 7], pub feet: Option<[f32; 7]> }

// how far each limb turns at its joint to lie on the ground once the torso is down (half its thickness only: a fat leg's sole reaches past its middle)
pub fn flop(g: &Gabarit, dir: f32) -> [f32; 6] {
    let up = |z: f32| if dir > 0.0 { g.zb + z } else { g.zf - z };
    let turn = |h: f32, len: f32, cap: f32| (h / len).max(0.0).min(cap).asin();
    [0.0, -dir * turn(up(g.hp[2] + if dir > 0.0 { g.hz[0] } else { g.hz[1] }), g.hz[2], 0.6), dir * turn(up(g.a0[2]) - g.aw * 0.5, g.al, 0.95), dir * turn(up(g.a1[2]) - g.aw * 0.5, g.al, 0.95), dir * turn(up(g.l0[2]) - g.lr * 0.5, g.hip, 0.95), dir * turn(up(g.l1[2]) - g.lr * 0.5, g.hip, 0.95)]
}

// each piece's frame (body → piece, before the right leg's mirror): limp once the torso is down; the head looking at its belly while stunned, then up as the penny drops
pub fn pieces(g: &Gabarit, m: &Mort, pose: &[Mat4; 6]) -> [Mat4; 6] {
    let dt = death_t(m.dk, m.t - m.lag);
    std::array::from_fn(|pc| {
        let mut f = pose[pc].inverse();
        if let (Some(f0), true) = (fall(m.dk), pc > 0) {
            let a = flop(g, f0[2])[pc] * smooth01((dt - f0[0] - f0[1] * 0.6) / (f0[1] * 0.8));
            if a != 0.0 { let v = pose[pc].w_axis.truncate(); f = f * Mat4::from_translation(v) * Mat4::from_rotation_x(-a) * Mat4::from_translation(-v); }
        }
        if pc == 4 { f = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) * f; }
        if pc == 1 && m.lag > 0.0 { f = Mat4::from_rotation_x((if m.dk == 9 { 0.7 } else { -0.55 * (1.0 - smooth01((m.t - m.lag + 0.5) / 0.3)) }) * smooth01(m.t / 0.3)) * f; }
        f
    })
}

// the dying shader's row: the death, its clock, how long it has burnt (-1 not yet), where the burning starts
pub fn die(g: &Gabarit, m: &Mort) -> [f32; 4] { let ce = m.t - m.still; [m.dk as f32, death_t(m.dk, m.t - m.lag), if ce >= 0.0 { ce } else { -1.0 }, g.g[0] * top(m.dk)] }

// the shader's toss: thrown hh over p0, landing on p1, bouncing twice
fn toss(p0: Vec3, p1: Vec3, hh: f32, t: f32) -> Vec3 {
    let t = t.max(0.0);
    let vy = (19.6 * hh).sqrt();
    let t1 = (vy + (vy * vy + 19.6 * (p0.y - p1.y).max(0.0)).sqrt()) / 9.8;
    let (y, s) = if t < t1 { (p0.y + vy * t - 4.9 * t * t, 0.8 * t / t1) }
        else if t < t1 + 0.35 { let k = (t - t1) / 0.35; (p1.y + 0.6 * k * (1.0 - k), 0.8 + 0.15 * k) }
        else if t < t1 + 0.52 { let k = (t - t1 - 0.35) / 0.17; (p1.y + 0.14 * k * (1.0 - k), 0.95 + 0.05 * k) }
        else { (p1.y, 1.0) };
    Vec3::new(p0.x + (p1.x - p0.x) * s, y, p0.z + (p1.z - p0.z) * s)
}
fn rx(q: Vec3, a: f32) -> Vec3 { Quat::from_rotation_x(a) * q }
fn roll(q: Vec3, a: f32) -> Vec3 { Quat::from_rotation_z(a) * q }
fn unfall(c: Vec3, t: f32, dir: f32, z: f32, delay: f32, dur: f32) -> Vec3 { let p = Vec3::new(0.0, 0.0, z); rx(c - p, -dir * 1.5 * sqr(cl01((t - delay) / dur))) + p }

// the dying hero's balls in its body's units (+ the shader's margin): the standing body's ball moved as the death moves it, the laid pieces, the remains, the eyes, the stone.
// sp: its species (the eyes' scatter), bs: the standing ball, eye: corps.js's eye, lost: the pieces gone (3 bits each), t: the death's clock
pub fn balls(sp: usize, g: &Gabarit, bs: [f32; 4], eye: [f32; 4], dk: u8, t: f32, lost: u32, bt: Option<&[[f32; 4]]>) -> Vec<(Vec3, f32)> {
    let [tall, zb, zf, yc] = g.g;
    let (c, r, e) = (Vec3::new(bs[0], bs[1], bs[2]), bs[3] + 0.3, eye);
    let mut out = vec![];
    let mut n = match dk { 5 => 2, 6 => 3, 11 => 0, _ => 1 };
    if (dk == 4 && t > 1.8) || (dk == 8 && t > 2.2) || (dk == 12 && t > 2.7) || (dk == 13 && t > 0.4) { n = 0; }
    for j in 0..n {
        out.push(match (dk, j) {
            (1, _) => (unfall(c, t, -1.0, zf, 0.1, 0.7), r),
            (2, _) => (unfall(c, t, 1.0, -zb, 0.05, 0.35), r),
            (3 | 10, _) => (unfall(c, t, 1.0, -zb, if dk == 3 { 0.2 } else { 0.35 }, 0.7), r),
            (5, 0) => (unfall(c, t, -1.0, zf, 0.9, 0.6), r),
            (5, _) => { let p = Vec3::new(0.0, yc, -zb); (rx(c - p, -1.5 * sm(0.05, 0.5, t)) + p - Vec3::new(0.0, yc * sqr(cl01((t - 0.3) / 0.35)), 0.0), r) }
            (6, 1) => (unfall(c, t, 1.0, -zb, 0.15, 0.6), r),
            (6, _) => { let sg = if j == 0 { 1.0 } else { -1.0 }; let p = Vec3::new(sg * g.g2[0], 0.0, 0.0); (roll(c - p, -sg * 1.55 * sqr(cl01((t - 0.05) / 0.55))) + p, r) }
            (8 | 9, _) => { let kk = if dk == 8 { 1.0 - 0.88 * sm(0.0, 2.0, t) } else { 1.0 - 0.9 * cl01(t / 0.12) }; let w = 1.0 + (1.0 - kk) * if dk == 8 { 0.9 } else { 0.6 }; (Vec3::new(c.x * w, c.y * kk, c.z * w), r * w + 0.03) }
            _ => (c, r),
        });
    }
    if (1..6).any(|pc| (lost >> (3 * (pc - 1))) & 7 == 1) { out.push((Vec3::new(g.bl[0], g.bl[1], g.bl[2]), g.bl[3] + 0.3)); } // the laid pieces
    if dk == 8 { out.push((Vec3::ZERO, 0.72)); }
    if let (11, Some(bt)) = (dk, bt) {
        for (pc, b) in bt.iter().enumerate() { if pc == 0 || (lost >> (3 * (pc - 1))) & 7 == 0 { out.push((toss(Vec3::from(g.st[pc]) + Vec3::Y * g.hip, Vec3::new(b[0], b[1], b[2]), b[3], t), g.ar[pc] + 0.3)); } }
    }
    if dk == 12 && t > 2.0 { out.push((Vec3::new(0.0, 0.15, 0.1), 0.45)); } // the eyes on the ash
    if dk == 13 { out.push((toss(Vec3::new(0.0, e[1], e[2]), Vec3::new(0.0, e[3], e[2] + 0.12), 0.0, t - 0.9), e[0] * 1.7 + e[3] + 0.3)); } // the vanished one's eyes, rolled apart
    if (dk == 9 && t > 0.12) || (dk == 11 && t > 0.0) { // the eyes popped out
        let re = (e[3] * 1.6).max(0.05);
        for (k, sg) in [1.0, -1.0].into_iter().enumerate() {
            let hz = (((sp * 2 + k) as f32 * 0.618034 + 0.3) % 1.0) - 0.5;
            out.push((if dk == 9 { toss(Vec3::new(sg * e[0] * 1.54, e[1] * 0.1 + re, e[2] * 1.54), Vec3::new(sg * (g.g2[0] * 1.15 + tall * (0.3 + 0.15 * hz)), re, e[2] + tall * 0.5 * hz), tall * 0.35, t - 0.12) }
                else { toss(Vec3::new(sg * e[0], e[1], e[2]), Vec3::new(sg * tall * (0.6 + 0.5 * hz), re, e[2] + tall * (0.2 + 0.9 * hz)), tall * 0.9, t) }, re + 0.3));
        }
    }
    if dk == 9 { // the stone
        let (y0, h0) = (tall + 0.2, tall + 1.7);
        let y = (if t < 0.0 { h0 - (h0 - y0) * sqr(cl01(t / STUN + 1.0)) } else { y0 + (tall * 0.1 - tall) * cl01(t / 0.12) }) + sqr((t - 1.2).max(0.0)) * 9.0;
        out.push((Vec3::new(0.0, y, (zf - zb) * 0.5), Vec3::new(g.g2[0] * 1.15, 0.2, (zb + zf) * 0.65).length() + 0.4));
    }
    out
}

// its blood drawn this frame: the drops under its feet while stunned, then the pool from its fall's first contact; gone as it burns. Each: (x y z r, seed slope x z 0)
pub fn flaques(m: &Mort) -> Vec<([f32; 4], [f32; 4])> {
    let Some(p) = &m.pool else { return vec![] };
    let burn = 1.0 - smooth01((m.t - m.still) / EDUR);
    let grow = |t: f32, k: f32| if t > 0.0 { 1.0 - (-k * t).exp() } else { 0.0 };
    let mut out = vec![];
    let mut put = |b: &[f32; 7], r: f32| if r >= 0.01 { out.push(([b[0], b[1], b[2], r], [b[4], b[5], b[6], 0.0])); };
    if let Some(f) = &p.feet { put(f, f[3] * smooth01(m.t / m.lag) * burn); }
    put(&p.body, p.body[3] * grow(m.t - p.t1, match m.dk { 9 => 5.0, 11 => 3.0, _ => 1.3 }) * burn); // the crushed and the blown up splash at once
    out
}

// the dying hero's uniforms over the living ones (pose.rs uniformes): its pieces' frames and its balls in the world (four at most, the rest hulled into the last)
pub fn uniformes(sp: usize, e: &super::pose::Espece, g: Mat4, pose: &[Mat4; 6], m: &Mort, lost: u32, q: &mut super::pose::Uni) {
    let Some(gb) = &e.morts else { return };
    for (pc, f) in pieces(gb, m, pose).into_iter().enumerate() { q.f[pc * 12..][..12].copy_from_slice(&super::pose::rows(f)); }
    q.hb = [0.0; 16];
    if m.t - m.still > EDUR { return; } // burnt away: no body left to trace
    let mut wb: Vec<(Vec3, f32)> = balls(sp, gb, e.bs, e.eye, m.dk, death_t(m.dk, m.t - m.lag), lost, m.bt.as_deref()).into_iter().map(|(c, r)| (g.transform_point3(c), r * e.s)).collect();
    if wb.len() > 4 { let h = super::blessures::hull(&wb[3..]); wb.truncate(3); wb.push(h); }
    for (k, (c, r)) in wb.iter().enumerate() { q.hb[k * 4..][..4].copy_from_slice(&[c.x, c.y, c.z, *r]); }
}

// heros.js deathClock and pool, a death begun: its stun (LAG), when it lies still (all burn at MORT − EDUR), the blast's throws (11), its blood (BLOOD: where the pool spreads
// from along the body, as deep as its ball's middle); g: the body's place, ground: the floor's height, rnd: 0…1
use crate::tirs::coups::MORT;
pub fn naitre(dk: u8, e: &super::pose::Espece, g: Mat4, ground: impl Fn(f32, f32) -> f32, rnd: &mut impl FnMut() -> f32) -> Mort {
    let lag = match dk { 1 => Some([0.5, 0.9]), 2 => Some([0.4, 0.7]), 3 => Some([0.8, 1.2]), 5 => Some([0.2, 0.4]), 6 => Some([0.3, 0.5]), 9 => Some([0.8, 0.8]), 10 => Some([0.6, 1.0]), _ => None }
        .map_or(0.0, |[a, b]: [f32; 2]| STUN.max((a + (b - a) * rnd()) / dsp(dk)));
    let gb = e.morts.as_ref();
    let bt = (dk == 11).then(|| gb.map(|gb| (0..6).map(|pc| if pc > 0 {
        [(rnd() - 0.5) * (e.room / e.s) * 0.9, gb.o.get(pc).map_or(0.0, |o| o[1]), if rnd() < 0.5 { -1.0 } else { 1.0 } * (0.5 + 0.8 * rnd()), 1.4 + rnd()]
    } else { [(rnd() - 0.5) * 0.3, gb.zb * 0.8, -(0.3 + 0.3 * rnd()), 0.5] }).collect())).flatten();
    let blood = match dk { 1 => Some(1.0), 2 | 3 | 5 | 6 | 10 => Some(-1.0), 9 | 11 => Some(0.0), _ => None };
    let pool = blood.zip(gb).map(|(bl, gb)| {
        let r = 0.8 * gb.g[0] * e.s;
        let c = g.transform_point3(Vec3::new(0.0, 0.0, bl * e.bs[1]));
        let ex = (r * 0.6).max(0.3);
        let body = [c.x, ground(c.x, c.z) + 0.004, c.z, r, rnd() * 10.0, (ground(c.x + ex, c.z) - ground(c.x - ex, c.z)) / (2.0 * ex), (ground(c.x, c.z + ex) - ground(c.x, c.z - ex)) / (2.0 * ex)];
        let t1 = if dk == 11 { 0.3 / dsp(11) } else { lag + imp(dk).unwrap_or(0.1) / dsp(dk) };
        let (fx, fz) = (g.w_axis.x, g.w_axis.z); // the drops under its feet lie on the big pool's plane, so the two merge flat
        let feet = (lag > 0.0 && bl != 0.0).then(|| [fx, body[1] + body[5] * (fx - body[0]) + body[6] * (fz - body[2]), fz, r * 0.3, body[4] + 3.7, body[5], body[6]]);
        Flaque { t1, body, feet }
    });
    Mort { dk, t: 0.0, lag, still: MORT - EDUR, bt, pool }
}
