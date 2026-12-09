// kit.js house, span, canopy, carve: a town house drawn from its plan (maisons.rs): walls in painted bays from its façade atlas, the stones and blocks round
// its windows and doors, quoins, the stairs to the roof cut in stone, the flat roof with its floor, parapets or ropes and what lies on it; the stone bridges between roofs.
use super::batir::{fence, Atelier};
use super::carte::{hash, shade, STOREY};
use super::formes::{compose, mat4, Forme, Trace};
use super::kit::{edging, place, round, Edging, Parts, Prop, Solid, STONE};
use super::maisons::{climb, frame, Frame, Opts, R};
use super::scene::{paint, Materiau, Objet, Scene};
use super::textures::{FRAMES, KINDS, TEAL, VIOLET};
use std::f64::consts::PI;
use std::rc::Rc;

pub const CREAM: u32 = 0xF2E8D8;
pub const OLIVE: u32 = 0x6E7A30;
pub const WOOD: u32 = 0x7A4A2A;
// a house's window family: the atlas kind for a door, a low window, a blank low bay, a high window, a blank high bay
const ARCH: [&str; 5] = ["door", "low", "lowBlank", "high", "highBlank"];
const SQUARE: [&str; 5] = ["doorSquare", "lowSquare", "lowBlank", "square", "highBlank"];
const TWIN: [&str; 5] = ["door", "low", "lowBlank", "twin", "highBlank"];
// as painted: width on a 2 m bay, bottom and top above the storey floor
fn window(kind: &str) -> Option<[f64; 3]> {
    Some(match kind { "low" => [0.875, 0.66, 2.66], "high" => [0.81, 0.94, 2.47], "square" => [0.875, 1.06, 2.375], "lowSquare" => [0.875, 0.81, 2.53], "twin" => [1.06, 1.06, 2.375], "round" => [0.69, 1.41, 2.09], _ => return None })
}
fn lerp(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
fn prop(props: &mut Vec<Prop>, name: &'static str, x: f64, y: f64, z: f64, s: f64, ry: f64) { props.push(Prop { name, x, y, z, s, ry }); }
fn solid(x0: f64, z0: f64, x1: f64, z1: f64, y: f64) -> Solid { Solid { x0, z0, x1, z1, y, y0: None } }

/// stone bodies from outlines, merged into one mesh: (pts, origin, x, depth), pts [u, v] in metres, u along x = [dx, dz] from the origin, v up, pushed depth metres to x's right
pub fn carve(scene: &mut Scene, at: &Atelier, bodies: &[(Vec<[f64; 2]>, [f64; 2], [f64; 2], f64)]) {
    if bodies.is_empty() { return }
    let gs: Vec<Forme> = bodies.iter().map(|(pts, [ox, oz], [dx, dz], depth)| {
        let mut g = Forme::extrude(&Trace::from_points(pts), *depth, 1, 12, None);
        for t in g.uv.iter_mut() { *t = [t[0] / 2.0, t[1] / 2.0]; } // the stone texture spans 2 m
        g.apply_matrix4(&mat4([*dx, 0.0, -dz, *ox, 0.0, 1.0, 0.0, 0.0, *dz, 0.0, *dx, *oz, 0.0, 0.0, 0.0, 1.0]))
    }).collect();
    let o = scene.add(Objet::mesh(Rc::new(Forme::merge_geometries(&gs, false)), at.stone_body.clone()));
    (o.cast, o.recv) = (true, true);
}

// a lean-to over part of a terrace: four posts, a tiled slope
fn canopy(scene: &mut Scene, at: &mut Atelier, x: f64, y: f64, z: f64, ry: f64, roof: u32, blocks: &mut Vec<([f64; 16], u32)>) {
    let (c, s) = (ry.cos(), ry.sin());
    let p = |a: f64, b: f64| [x + a * c + b * s, z - a * s + b * c];
    for [a, b] in [[-1.1, -0.8], [1.1, -0.8], [-1.1, 0.8], [1.1, 0.8]] { let ([px, pz], h) = (p(a, b), if b < 0.0 { 2.5 } else { 2.1 }); blocks.push((place(px, y + h / 2.0, pz, 0.14, h, 0.14, ry), WOOD)); }
    let mut g = Forme::rounded_box(2.7, 0.1, 2.1, 2, 0.04);
    for t in g.uv.iter_mut() { *t = [(t[0] as f64 * 2.7 / 1.1) as f32, (t[1] as f64 * 2.1 / 0.9) as f32]; }
    // rotation.set(0.19, ry, 0, "YXZ") as three's Quaternion.setFromEuler
    let (c1, c2, s1, s2) = ((0.19f64 / 2.0).cos(), (ry / 2.0).cos(), (0.19f64 / 2.0).sin(), (ry / 2.0).sin());
    let q = [s1 * c2, c1 * s2, -s1 * s2, c1 * c2];
    let o = scene.add(Objet::mesh(Rc::new(g), at.roof(roof)));
    o.matrix = compose([x, y + 2.35, z], q, [1.0; 3]);
    (o.cast, o.recv) = (true, true);
}

struct Hole { c: f64, w: f64, lo: f64, hi: f64 }

pub fn house(scene: &mut Scene, at: &mut Atelier, r: &R, o: &Opts, room: Option<&dyn Fn(f64, f64) -> bool>, parts: &mut Parts) {
    let Parts { props, stones, blocks, solids, keep } = parts;
    let Frame { h: hh, r: rr, lean, bot, top } = frame(r, o);
    let point = |k: usize, t: f64, y: f64| -> [f64; 3] { let (a, b, c, d, f) = (bot[k], bot[(k + 1) % 4], top[k], top[(k + 1) % 4], y / hh); [lerp(lerp(a[0], b[0], t), lerp(c[0], d[0], t), f), y, lerp(lerp(a[1], b[1], t), lerp(c[1], d[1], t), f)] };
    // the façade's look, drawn once a house so no two match
    let family = [ARCH, ARCH, SQUARE, TWIN][(hash(o.seed, 29) * 4.0).floor() as usize];
    let frame_c = FRAMES[(hash(o.seed, 36) * 5.0).floor() as usize];
    let mut surround = ["arch", "frame", "frame", "none"][(hash(o.seed, 21) * 4.0).floor() as usize];
    let trim = [CREAM, shade(STONE, 0.15), shade(o.stucco, -0.22)][(hash(o.seed, 22) * 3.0).floor() as usize];
    let shutters = if hash(o.seed, 23) < 0.45 { Some([TEAL, VIOLET, OLIVE, WOOD][(hash(o.seed, 24) * 4.0).floor() as usize]) } else { None };
    let bands = hash(o.seed, 25) < 0.55;
    let balconies = hash(o.seed, 27) < 0.45;
    let boxes = hash(o.seed, 37) < 0.4;
    let plinth = if hash(o.seed, 28) < 0.4 { 0.8 } else { 0.32 };
    let pilasters = shutters.is_none() && hash(o.seed, 26) < 0.5; // both would crowd the bays
    let ivy = !pilasters && hash(o.seed, 32) < 0.4;
    if family[3] == "square" { surround = "frame"; }
    if family[3] == "twin" { surround = "twin"; }
    let cl = climb(r, o, room);
    let (sw_, steps, lift) = (cl.sw, cl.steps, cl.lift);
    let plan = if o.stairs { cl.plan.clone() } else { None };
    let mut gaps: [Vec<[f64; 2]>; 4] = Default::default();
    let arches = hash(o.seed, 31) < 0.5; // some stairs stand on arches
    let mut arrival: Option<[f64; 3]> = None;
    let (mut pos, mut uv): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
    for k in 0..4 {
        if o.shared[k] { continue }
        let sd = &cl.sides[k];
        let (a, len, dir, out, n, door) = (sd.a, sd.len, sd.dir, sd.out, sd.n, sd.door);
        let ry = (-dir[1]).atan2(dir[0]);
        let climbed = plan.as_ref().is_some_and(|p| p.path.contains(&k));
        let mut holes: Vec<Hole> = vec![];
        let on = |t: f64, y: f64, d: f64| { let [x, _, z] = point(k, t, y); [x + out[0] * d, z + out[1] * d] }; // t along the side, y up, d off the leaning wall
        // a band the whole side long, laid by hand in lengths of 1.2 to 2.5 m, each a little higher or lower, thicker or thinner
        let strip = |blocks: &mut Vec<([f64; 16], u32)>, y: f64, h: f64, d: f64, colour: u32, seed: i32| {
            let (mut t0, mut e) = (0.0, 0);
            while t0 < 1.0 - 1e-6 {
                let mut t1 = (t0 + (1.2 + 1.3 * hash(o.seed + k as i32 + seed, e)) / len).min(1.0);
                if (1.0 - t1) * len < 0.7 { t1 = 1.0; }
                let j = |m: i32| hash(o.seed * 3 + seed + e, k as i32 * 7 + m) - 0.5;
                let (yy, h2, dd) = (y + j(1) * 0.1, h * (1.0 + j(2) * 0.35), d * (1.0 + j(3) * 0.3));
                let ([x0, _, z0], [x1, _, z1], [x, z]) = (point(k, t0, yy), point(k, t1, yy), on((t0 + t1) / 2.0, yy, dd / 2.0));
                blocks.push((place(x, yy, z, (x1 - x0).hypot(z1 - z0) + (if t0 != 0.0 { 0.03 } else { 0.08 }) + (if t1 < 1.0 { 0.0 } else { 0.05 }), h2, dd, ry + j(4) * 0.025), shade(colour, j(5) * 0.1)));
                t0 = t1; e += 1;
            }
        };
        for s in 0..o.storeys as i32 { for q in 0..n {
            let h = hash(o.seed + k as i32 * 7 + q, s * 13 + 1);
            let kind = if s != 0 { if h < 0.1 { "round" } else if h < 0.3 { family[4] } else { family[3] } } else if q == door { family[0] } else if h < 0.25 { family[2] } else { family[1] };
            let v = KINDS.iter().position(|x| *x == kind).unwrap();
            // no two windows in line: each shifted along, raised or lowered, widened or narrowed, a little skewed; the bay's quad cut 3 × 3 round it so the painted window moves with it
            let (base, bay) = (window(kind), len / n as f64);
            let jit = |m: i32| hash(o.seed + k as i32 * 7 + q * 13, s * 17 + m) - 0.5;
            let sw = if base.is_some() { 1.0 + jit(1) * 0.36 } else { 1.0 };
            let ww0 = base.map_or(0.0, |b| b[0] * bay / 2.0);
            let roomw = (bay / 2.0 - ww0 * sw / 2.0 - (if shutters.is_some() { 0.5 } else { 0.14 }) - (if pilasters { 0.14 } else { 0.0 })).max(0.0);
            let dx = if base.is_some() { jit(4) * 2.0 * roomw.min(0.3) } else { 0.0 };
            let dlo = if base.is_none() { 0.0 } else if kind == "round" { jit(2) * 0.4 } else if s != 0 { jit(2) * 0.4 } else { 0.0 };
            let dhi = if base.is_none() { 0.0 } else if kind == "round" { dlo } else { jit(3) * 0.32 - 0.1 };
            let skew = if base.is_some() { jit(5) * 0.12 } else { 0.0 };
            let win = base.map(|b| [b[0] * sw, b[1] + dlo, b[2] + dhi]);
            let (u0, u1) = (v as f64 / KINDS.len() as f64, (v + 1) as f64 / KINDS.len() as f64);
            let (mu, mv) = (0.03, 0.04);
            let (uu, vv): (Vec<f64>, Vec<f64>) = match base { Some(b) => (vec![0.0, 0.5 - b[0] / 4.0 - mu, 0.5 + b[0] / 4.0 + mu, 1.0], vec![0.0, b[1] - mv, b[2] + mv, STOREY]), None => (vec![0.0, 1.0], vec![0.0, STOREY]) };
            let ut = |i: usize, jv: usize| if i == 0 || i == uu.len() - 1 { uu[i] } else { 0.5 + (uu[i] - 0.5) * sw + (dx + if jv == 2 { skew } else if jv == 1 { -skew / 2.0 } else { 0.0 }) / bay };
            let vt = |jv: usize| if jv == 1 { vv[1] + dlo } else if jv == 2 { vv[2] + dhi } else { vv[jv] };
            for i in 0..uu.len() - 1 { for jv in 0..vv.len() - 1 {
                let c = [[i, jv], [i + 1, jv], [i + 1, jv + 1], [i, jv + 1]];
                let pp = c.map(|[a, b]| point(k, (q as f64 + ut(a, b)) / n as f64, s as f64 * STOREY + vt(b)));
                let tt = c.map(|[a, b]| [u0 + uu[a] * (u1 - u0), vv[b] / STOREY]);
                for m in [0, 2, 1, 0, 3, 2] { pos.extend(pp[m]); uv.extend(tt[m]); } // wound to face outward
            } }
            let t = (q as f64 + 0.5) / n as f64 + dx / len;
            let at_ = |along: f64, y: f64, d: f64| on(t + along / len, y, d);
            if let (Some(win), "round") = (win, kind) {
                let (y, rw) = (s as f64 * STOREY + 1.75 + dlo, win[0] * len / n as f64 / 4.0);
                let [x, z] = at_(0.0, y, 0.05);
                prop(props, "ring", x, y, z, (rw + 0.06) / 0.5, ry);
                holes.push(Hole { c: t * len, w: rw + 0.2, lo: y - rw, hi: y + rw });
            } else if let Some(win) = win { // the window's relief: a surround, shutters, sometimes a balcony or a window box
                let (ww, lo, hi) = (win[0] * len / n as f64 / 2.0, s as f64 * STOREY + win[1], s as f64 * STOREY + win[2]);
                let balcony = balconies && kind == family[3] && !climbed && hash(o.seed + q, s + k as i32 * 5) < 0.5;
                let sill = |blocks: &mut Vec<([f64; 16], u32)>| { let [x, z] = at_(0.0, lo - 0.06, 0.09); blocks.push((place(x, lo - 0.06, z, ww + 0.24, 0.12, 0.18, ry), trim)); };
                holes.push(Hole { c: t * len, w: ww / 2.0 + if balcony { 0.6 } else { 0.25 }, lo, hi });
                if balcony {
                    let (w, rail) = (ww + 0.7, 0x4A2E1E);
                    let mut put = |along: f64, y: f64, d: f64, sx: f64, sy: f64, sz: f64, colour: u32| { let [x, z] = at_(along, y, d); blocks.push((place(x, y, z, sx, sy, sz, ry), colour)); };
                    put(0.0, lo - 0.1, 0.38, w, 0.12, 0.76, trim);
                    for e in [-1.0, 1.0] { put(e * (w / 2.0 - 0.2), lo - 0.32, 0.22, 0.1, 0.32, 0.44, trim); }
                    let bj = |m: f64| hash(o.seed + q * 3 + k as i32, (s * 31) + m as i32) - 0.5; // shortcut-free: m is whole but for 3 + e, a float in the JS (hash truncates it)
                    let top_ = |e: f64| lo + 0.46 + bj(1.0) * 0.06 * e; // the rail not quite level, the posts uneven
                    for e in [-1.0, bj(2.0) * 0.6, 1.0] { put(e * (w / 2.0 - 0.04), (lo + top_(e)) / 2.0 - 0.02, 0.72, 0.05 + bj(3.0 + e).abs() * 0.04, top_(e) - lo, 0.06, rail); }
                    for e in [-1.0, 1.0] { put(e * (w / 2.0 - 0.04), top_(e), 0.38, 0.06, 0.06, 0.7, rail); }
                    put(0.0, lo + 0.46, 0.72, w, 0.07, 0.07, rail);
                }
                if surround == "frame" { if !balcony { sill(blocks); } let [x, z] = at_(0.0, hi + 0.12, 0.08); blocks.push((place(x, hi + 0.12, z, ww + 0.36, 0.24, 0.16, ry), trim)); }
                else if surround == "arch" || (surround == "twin" && kind != "twin") { if !balcony { sill(blocks); } let [x, z] = at_(0.0, hi - ww / 2.0, 0.05); prop(props, "brow", x, hi - ww / 2.0, z, (ww / 2.0 + 0.04) / 0.5, ry); }
                else if surround == "twin" { // a brow over each of the two lights, as painted: 30 px wide, 19 px off the middle of 68
                    if !balcony { sill(blocks); }
                    for e in [-1.0, 1.0] { let bw = ww * 30.0 / 68.0; let [x, z] = at_(e * ww * 19.0 / 68.0, hi - bw / 2.0, 0.05); prop(props, "brow", x, hi - bw / 2.0, z, (bw / 2.0 + 0.03) / 0.5, ry); }
                } else if kind == family[3] && !balcony { let [x, z] = at_(0.0, lo, 0.08); prop(props, "sill", x, lo, z, 1.0, ry); }
                if boxes && s != 0 && !balcony && hash(o.seed + q * 3, s + k as i32 * 11) < 0.6 { let [x, z] = at_(0.0, lo, 0.2); prop(props, "planter", x, lo, z, ww + 0.1, ry); }
                if let Some(sh) = shutters { for e in [-1, 1] { // each its own width and hang; some swung open on their hinges
                    let sj = |m: i32| hash(o.seed + q * 5 + e, s * 23 + k as i32 * 3 + m);
                    let (a, sw2) = (if sj(1) < 0.4 { 0.3 + sj(2) * 1.1 } else { 0.0 }, 0.4 * (0.85 + 0.3 * sj(3)));
                    let sy = (lo + hi) / 2.0 + (sj(4) - 0.5) * 0.06;
                    let ef = e as f64;
                    let [x, z] = at_(ef * (ww / 2.0 + 0.06 + sw2 / 2.0 * a.cos()), sy, 0.04 + sw2 / 2.0 * a.sin());
                    blocks.push((place(x, sy, z, sw2, (hi - lo - 0.1) * (0.95 + 0.07 * sj(5)), 0.06, ry + ef * a), shade(sh, (sj(6) - 0.5) * 0.12)));
                } }
            }
            if kind.starts_with("door") {
                let ([x, z], [bx, _, bz]) = (at_(0.0, 2.05, 0.12), point(k, t, 0.0));
                let mat = [bx + out[0] * 0.62, bz + out[1] * 0.62];
                holes.push(Hole { c: t * len, w: 0.9, lo: 0.0, hi: 2.8 });
                prop(props, "arch", x, 2.05, z, 1.0, ry); prop(props, "step", bx, 0.0, bz, 1.0, ry); prop(props, "mat", mat[0], 0.155, mat[1], 0.8, ry);
                if h < 0.7 { for side in [-1.0, 1.0] { prop(props, "barrel", bx + dir[0] * side * 1.05 + out[0] * 0.5, 0.14, bz + dir[1] * side * 1.05 + out[1] * 0.5, 0.9, h * 9.0); } }
                if hash(o.seed, 5) < 0.5 { prop(props, "broom", bx + dir[0] * 0.75 + out[0] * 0.25, 0.14, bz + dir[1] * 0.75 + out[1] * 0.25, 1.0, ry); }
            }
            if pilasters && q > 0 { // half sunk in the wall, so the lean never lifts them off it
                let pj = |m: i32| hash(o.seed + q * 3 + k as i32, s * 29 + m) - 0.5;
                let y0 = if s != 0 { s as f64 * STOREY } else { plinth };
                let y1 = (if s == o.storeys as i32 - 1 { hh - 0.3 } else { (s + 1) as f64 * STOREY }) + pj(1) * 0.08;
                let [x, z] = on(q as f64 / n as f64 + pj(2) * 0.08 / len, (y0 + y1) / 2.0, 0.0);
                blocks.push((place(x, (y0 + y1) / 2.0, z, 0.26 * (1.0 + pj(3) * 0.35), y1 - y0, 0.32 * (1.0 + pj(4) * 0.25), ry + pj(5) * 0.04), shade(trim, pj(6) * 0.1)));
            }
        } }
        if bands { for s in 1..o.storeys as i32 { strip(blocks, s as f64 * STOREY, 0.16, 0.14, trim, s * 50); } }
        strip(blocks, hh - 0.3, 0.22, 0.2, trim, 200); // the cornice under the roof
        let mut doors: Vec<f64> = holes.iter().filter(|w| w.lo == 0.0).map(|w| w.c).collect();
        doors.sort_by(|p, q| p.partial_cmp(q).unwrap());
        let along = |t: f64| [a[0] + dir[0] * t, a[1] + dir[1] * t];
        let ts: Vec<f64> = std::iter::once(-0.12).chain(doors.iter().flat_map(|c| [c - 0.75, c + 0.75])).chain(std::iter::once(len + 0.12)).collect();
        for e in (0..ts.len()).step_by(2) { // the plinth stops either side of each door
            if e + 1 < ts.len() && ts[e + 1] - ts[e] > 0.1 { edging(stones, along(ts[e]), along(ts[e + 1]), Edging { h: plinth, w: 0.28, out: [out[0] * 0.05, out[1] * 0.05], colour: shade(STONE, -0.12), seed: o.seed + k as i32 + e as i32, ..Default::default() }); }
        }
        if ivy && !climbed && hash(o.seed + k as i32, 33) < 0.6 { // ivy from the foot of a bay's edge, widening as it climbs, round at the top, around the openings
            let root = ((hash(o.seed + k as i32, 34) * (n + 1) as f64).floor() / n as f64) * len;
            let tall = (hh - 0.4).min(hh * (0.45 + 0.6 * hash(o.seed + k as i32, 35)));
            let (mut y, mut row) = (0.15, 0);
            while y < tall {
                let f = y / tall;
                let spread = 0.25 + 1.6 * (f * (1.0 - f * f)).sqrt();
                let mut e = 0;
                while (e as f64) < spread * 7.0 {
                    let c = root + (hash(row + o.seed, e + k as i32 * 31) - 0.5) * 2.0 * spread;
                    let yy = y + (hash(e + o.seed, row) - 0.5) * 0.15;
                    if !(c < 0.15 || c > len - 0.15 || holes.iter().any(|w| (c - w.c).abs() < w.w && yy > w.lo - 0.1 && yy < w.hi + 0.1)) {
                        let [x, z] = on(c / len, yy, if yy < plinth + 0.05 { 0.26 } else { 0.07 });
                        prop(props, if hash(e, row + k as i32) < 0.5 { "ivy" } else { "ivy2" }, x, yy, z, 0.8 + 0.5 * hash(row, e + 7), ry + (hash(e + 3, row) - 0.5) * 0.6);
                    }
                    e += 1;
                }
                y += 0.2; row += 1;
            }
        }
    }
    let mut g = Forme { pos: pos.chunks(3).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect(), uv: uv.chunks(2).map(|p| [p[0] as f32, p[1] as f32]).collect(), ..Default::default() };
    g.compute_vertex_normals();
    let wall = Rc::new(Materiau { map: Some(at.atlas(o.stucco, frame_c)), flat: false, ..paint(0xffffff) });
    let w = scene.add(Objet::mesh(Rc::new(g), wall));
    (w.cast, w.recv) = (true, true);
    // quoins: long and short stones in turn up each outer corner
    for k in 0..4 {
        if o.shared[k] || o.shared[(k + 3) % 4] { continue }
        let c = bot[k];
        let unit = |p: [f64; 2]| { let l = (p[0] - c[0]).hypot(p[1] - c[1]); [(p[0] - c[0]) / l, (p[1] - c[1]) / l] };
        let along = [unit(bot[(k + 1) % 4]), unit(bot[(k + 3) % 4])];
        let outward = [-along[0][0] - along[1][0], -along[0][1] - along[1][1]];
        let (mut y, mut q) = (0.33, 0);
        while y < hh - 0.2 { // stacked by hand: no two alike, not quite plumb
            let ki = k as i32;
            let hq = 0.42 + hash(o.seed + ki * 3, q + 40) * 0.24;
            let yc = y + hq / 2.0;
            let [px, _, pz] = point(k, 0.0, yc);
            let d = along[((q + if hash(o.seed + ki, q + 50) < 0.2 { 1 } else { 0 }) % 2) as usize];
            let (l, sk) = (0.3 + hash(o.seed + ki, q) * 0.45, 0.03 + hash(q + 60, o.seed + ki) * 0.05);
            if yc + hq / 2.0 < hh - 0.1 { stones.push((place(px + d[0] * (l / 2.0 - 0.1) + outward[0] * sk, yc, pz + d[1] * (l / 2.0 - 0.1) + outward[1] * sk, l, hq - 0.04, 0.2 + hash(q + 70, o.seed) * 0.1, (-d[1]).atan2(d[0]) + (hash(q + 80, o.seed + ki) - 0.5) * 0.08), shade(STONE, (hash(q, o.seed) - 0.5) * 0.24))); }
            y += hq; q += 1;
        }
    }
    if let Some(plan) = &plan { // each flight one stone body, cut by arches on some houses; pale caps on the steps; a stone block at each landing
        let cap = 0xE2DACA;
        let rect = |solids: &mut Vec<Solid>, keep: &mut Vec<[f64; 4]>, cx: f64, cz: f64, hx: f64, hz: f64, y: f64| { solids.push(solid(cx - hx, cz - hz, cx + hx, cz + hz, y)); keep.push([cx - hx, cz - hz, cx + hx, cz + hz]); };
        let mut bodies: Vec<(Vec<[f64; 2]>, [f64; 2], [f64; 2], f64)> = vec![];
        let lay = |bodies: &mut Vec<_>, run: Option<(usize, Vec<[f64; 2]>)>| {
            let Some((k, st)) = run else { return };
            let sd = &cl.sides[k];
            let (a, dir, out, tr) = (sd.a, sd.dir, sd.out, plan.tread);
            let (u0, u1) = (st[0][0], st.last().unwrap()[0] + tr);
            let mut pts = vec![[u0, 0.0]];
            let mut x = u0 + 0.6;
            while arches && x + 2.4 <= u1 { // an arch wherever the flight is high enough over it
                let over = st.iter().find(|[s, _]| s + tr > x).unwrap()[1] - 0.12;
                let crown = (over - 0.7).min(3.4);
                let sp = crown - 0.9;
                if crown < 1.9 { x += tr; continue }
                pts.push([x, 0.0]); pts.push([x, sp]);
                for j in 1..8 { let jf = j as f64; pts.push([x + 0.9 - 0.9 * (jf * PI / 8.0).cos(), sp + 0.9 * (jf * PI / 8.0).sin()]); }
                pts.push([x + 1.8, sp]); pts.push([x + 1.8, 0.0]);
                x += 2.4;
            }
            pts.push([u1, 0.0]);
            for j in (0..st.len()).rev() { pts.push([st[j][0] + tr, st[j][1] - 0.12]); pts.push([st[j][0], st[j][1] - 0.12]); }
            bodies.push((pts, [a[0] + out[0] * sw_, a[1] + out[1] * sw_], dir, sw_ + lean));
        };
        let mut run: Option<(usize, Vec<[f64; 2]>)> = None;
        for st in cl.flight(&plan.path, plan.s0, plan.tread) {
            let (i, m, k, s, turn) = (st.i, st.m, st.k, st.s, st.turn);
            if turn { // round the corner: a landing, then the next side
                let p = plan.path[m - 1];
                let c = bot[(p + 1) % 4];
                let (o1, d1) = (cl.sides[p].out, cl.sides[p].dir);
                let y = i as f64 * lift;
                let [x, z] = [c[0] + (o1[0] + d1[0]) * sw_ / 2.0, c[1] + (o1[1] + d1[1]) * sw_ / 2.0];
                bodies.push((vec![[0.0, 0.0], [sw_, 0.0], [sw_, y - 0.12], [0.0, y - 0.12]], [c[0] + o1[0] * sw_, c[1] + o1[1] * sw_], d1, sw_));
                blocks.push((place(x, y - 0.06, z, sw_ + 0.04, 0.12, sw_ + 0.04, 0.0), cap));
                rect(solids, keep, x, z, sw_ / 2.0, sw_ / 2.0, y);
                lay(&mut bodies, run.take());
            }
            let sd = &cl.sides[k];
            let (a, dir, out, len) = (sd.a, sd.dir, sd.out, sd.len);
            let y = (i + 1) as f64 * lift;
            let inn = lean * y / hh;
            let (w, c) = (sw_ + inn, s + plan.tread / 2.0); // the step reaches back to the leaning wall
            if i == 0 { // the foot: room to walk up to the first step
                let (fx, fz) = (a[0] + dir[0] * (s - 1.2) + out[0] * sw_ / 2.0, a[1] + dir[1] * (s - 1.2) + out[1] * sw_ / 2.0);
                let (hx, hz) = (dir[0].abs() * 1.2 + out[0].abs() * (sw_ / 2.0 + 0.4), dir[1].abs() * 1.2 + out[1].abs() * (sw_ / 2.0 + 0.4));
                keep.push([fx - hx, fz - hz, fx + hx, fz + hz]);
            }
            let (x, z, ry) = (a[0] + dir[0] * c + out[0] * (sw_ - inn) / 2.0, a[1] + dir[1] * c + out[1] * (sw_ - inn) / 2.0, (-dir[1]).atan2(dir[0]));
            let cut = (0.3 + 0.4 * hash(o.seed + i as i32, 51)) * (w + 0.04); // two stones a step, laid by hand
            for (p0, p1, mm) in [(-(w + 0.04) / 2.0, -(w + 0.04) / 2.0 + cut, 0), (-(w + 0.04) / 2.0 + cut, (w + 0.04) / 2.0, 1)] {
                let sj = |e: i32| hash(o.seed + i as i32 * 2 + mm, 52 + e) - 0.5;
                let mid = (p0 + p1) / 2.0;
                blocks.push((place(x + out[0] * mid + dir[0] * sj(1) * 0.04, y - 0.06 + (sj(2) + 0.3) * 0.04, z + out[1] * mid + dir[1] * sj(1) * 0.04, (plan.tread + 0.04) * (1.0 + sj(3) * 0.08), 0.12, p1 - p0 - 0.03, ry + sj(4) * 0.08), shade(cap, sj(5) * 0.14)));
            }
            rect(solids, keep, x, z, dir[0].abs() * plan.tread / 2.0 + out[0].abs() * w / 2.0, dir[1].abs() * plan.tread / 2.0 + out[1].abs() * w / 2.0, y); // shortcut: the arches are solid to the walk, nobody goes under them; give the steps a y0 if they must be walked through
            run.get_or_insert((k, vec![])).1.push([s, y]);
            if i == steps - 1 { gaps[k].push([((s - 1.2) / len).max(0.0), (s + plan.tread) / len]); arrival = Some(point(k, (s + plan.tread / 2.0) / len, 0.0)); } // no parapet where the stairs arrive
        }
        lay(&mut bodies, run);
        carve(scene, at, &bodies);
    }
    // the flat roof: a slab past the walls, a tiled, flagged or planked floor, a parapet or a rope on the free sides, things left on it
    let mut spots: Vec<[f64; 3]> = vec![];
    let pick = |k: i32, n: usize| (hash(o.seed, k) * n as f64).floor() as usize;
    let ov = |k: usize| if o.shared[k] { 0.0 } else { 0.12 };
    let (sx0, sz0, sx1, sz1) = (top[0][0] - ov(3), top[0][1] - ov(0), top[2][0] + ov(1), top[2][1] + ov(2));
    solids.push(solid(bot[0][0], bot[0][1], bot[2][0], bot[2][1], rr));
    let mut slab = Forme::rounded_box(sx1 - sx0, 0.3, sz1 - sz0, 2, 0.1);
    for t in slab.uv.iter_mut() { *t = [(t[0] as f64 * (sx1 - sx0) / 3.0) as f32, (t[1] as f64 * (sz1 - sz0) / 3.0) as f32]; }
    { // two groups, not six: the top floor, then the five edge faces in one run (each group is a draw call, in the shadow pass too)
        let ix: Vec<u32> = slab.idx.clone().unwrap_or_else(|| (0..slab.pos.len() as u32).collect());
        let (st, n) = (slab.groups[2].0, slab.groups[2].1);
        let topi = ix[st..st + n].to_vec();
        let mut all = topi.clone(); all.extend(&ix[..st]); all.extend(&ix[st + n..]);
        slab.idx = Some(all);
        slab.groups = vec![(0, topi.len(), 1), (topi.len(), ix.len() - topi.len(), 0)];
    }
    let floor_t = at.terrace(["tiles", "tiles", "flags", "planks"][pick(40, 4)]);
    let mut fl = Objet::mesh(Rc::new(slab), Rc::new(paint(shade(o.stucco, -0.15))));
    fl.mats.push(Rc::new(Materiau { map: Some(floor_t), flat: false, ..paint(0xffffff) }));
    fl.matrix = compose([(sx0 + sx1) / 2.0, rr - 0.15, (sz0 + sz1) / 2.0], [0.0, 0.0, 0.0, 1.0], [1.0; 3]);
    (fl.cast, fl.recv) = (true, true);
    scene.add(fl);
    for &(k, m) in &o.links { // a bridge leaves here: a gap in the parapet, its foot kept clear
        let ax = k % 2;
        let (t0, t1) = (top[k][ax], top[(k + 1) % 4][ax]);
        let (t, half) = ((m - t0) / (t1 - t0), 1.05 / (t1 - t0).abs());
        gaps[k].push([t - half, t + half]);
        spots.push(if ax == 1 { [top[k][0], m, 1.4] } else { [m, top[k][1], 1.4] });
    }
    let rope = hash(o.seed, 41) < 0.3;
    let colour = [CREAM, CREAM, 0xD8D0C0, shade(o.stucco, 0.12)][pick(42, 4)];
    let mut ropes: Vec<[[f64; 2]; 2]> = vec![];
    for k in 0..4 {
        if o.shared[k] { continue }
        let (a, b, dir, out) = (top[k], top[(k + 1) % 4], cl.sides[k].dir, cl.sides[k].out);
        let inset = if rope { 0.2 } else { 0.21 };
        let at_ = |t: f64| [lerp(a[0], b[0], t) - out[0] * inset, lerp(a[1], b[1], t) - out[1] * inset];
        let mut open: Vec<[f64; 2]> = vec![[0.0, 1.0]];
        for &[g0, g1] in &gaps[k] { open = open.iter().flat_map(|&[t0, t1]| [[t0, t1.min(g0)], [t0.max(g1), t1]]).filter(|[t0, t1]| t1 - t0 > 0.05).collect(); }
        for [t0, t1] in open {
            let (p, q) = (at_(t0), at_(t1));
            if rope { edging(stones, p, q, Edging { y: rr, h: 0.18, w: 0.3, colour: shade(STONE, -0.1), seed: o.seed + k as i32 + 60, ..Default::default() }); ropes.push([p, q]); continue }
            edging(stones, p, q, Edging { y: rr, h: 0.75, w: 0.42, colour, seed: o.seed + k as i32 + 60, ..Default::default() });
            solids.push(solid(p[0].min(q[0]) - out[0].abs() * 0.21, p[1].min(q[1]) - out[1].abs() * 0.21, p[0].max(q[0]) + out[0].abs() * 0.21, p[1].max(q[1]) + out[1].abs() * 0.21, rr + 0.75));
        }
        if !rope && !o.shared[(k + 3) % 4] && hash(o.seed, 43 + k as i32) < 0.5 && gaps[k].is_empty() { // a pier at the corner under a little dome
            let [x, z] = [a[0] + (dir[0] - out[0]) * 0.21, a[1] + (dir[1] - out[1]) * 0.21];
            blocks.push((place(x, rr + 0.6, z, 0.62, 1.2, 0.62, 0.0), colour));
            prop(props, "dome", x, rr + 1.2, z, 1.0, 0.0);
        }
    }
    if !ropes.is_empty() { fence(scene, props, &ropes, rr + 0.12); }
    if let Some(ar) = arrival { spots.push([ar[0], ar[2], 1.4]); } // keep the stairs' arrival clear
    let spot = |spots: &mut Vec<[f64; 3]>, n: i32, r: f64| -> Option<[f64; 2]> { // a free place on the terrace, away from its edges; none on a roof too narrow to walk round it
        let m = r + 0.4;
        if top[2][0] - top[0][0] < 2.0 * m + 1.0 || top[2][1] - top[0][1] < 2.0 * m + 1.0 { return None }
        for t in 0..8 {
            let (x, z) = (lerp(top[0][0] + m, top[2][0] - m, hash(o.seed + n, t + 70)), lerp(top[0][1] + m, top[2][1] - m, hash(t + 71, o.seed + n)));
            if spots.iter().all(|[a, b, c]| (x - a).hypot(z - b) > r + c) { spots.push([x, z, r]); return Some([x, z]) }
        }
        None
    };
    if hash(o.seed, 9) < 0.5 { if let Some(p) = spot(&mut spots, 1, 0.6) {
        blocks.push((place(p[0], rr + 0.8, p[1], 0.7, 1.6, 0.7, 0.0), STONE)); blocks.push((place(p[0], rr + 1.65, p[1], 0.9, 0.14, 0.9, 0.0), shade(STONE, -0.3)));
        solids.push(solid(p[0] - 0.35, p[1] - 0.35, p[0] + 0.35, p[1] + 0.35, rr + 1.6));
    } }
    if hash(o.seed, 10) < 0.4 { if let Some(p) = spot(&mut spots, 2, 1.3) {
        let ry = hash(o.seed, 11) * 6.283;
        prop(props, "table", p[0], rr, p[1], 1.0, ry);
        for k in 0..3 { prop(props, "stool", p[0] + (ry + k as f64 * 2.1).cos() * 0.85, rr, p[1] + (ry + k as f64 * 2.1).sin() * 0.85, 1.0, k as f64); }
    } }
    if hash(o.seed, 12) < 0.25 { if let Some(p) = spot(&mut spots, 3, 1.4) { canopy(scene, at, p[0], rr, p[1], if hash(o.seed, 13) < 0.5 { 0.0 } else { PI / 2.0 }, o.roof, blocks); } }
    if hash(o.seed, 14) < 0.65 { if let Some(p) = spot(&mut spots, 4, 1.1) { // a tree in a raised stone bed
        blocks.push((place(p[0], rr + 0.22, p[1], 1.7, 0.45, 1.7, 0.0), shade(STONE, 0.05))); blocks.push((place(p[0], rr + 0.46, p[1], 1.45, 0.06, 1.45, 0.0), 0x6E4A2E));
        solids.push(solid(p[0] - 0.85, p[1] - 0.85, p[0] + 0.85, p[1] + 0.85, rr + 0.45));
        prop(props, if hash(o.seed, 15) < 0.7 { "tree" } else { "pine" }, p[0], rr + 0.45, p[1], 0.65 + hash(o.seed, 16) * 0.2, hash(o.seed, 17) * 6.283);
        prop(props, "tuft", p[0] + 0.4, rr + 0.48, p[1] - 0.3, 1.0, 0.0);
    } }
    let things = ["pot", "pot", "pot", "fronds", "fungus", "barrel", "mast"];
    let area = (top[2][0] - top[0][0]) * (top[2][1] - top[0][1]);
    for n in 0..round(area / 9.0) as i32 { if let Some(p) = spot(&mut spots, n + 10, 0.5) { prop(props, things[pick(80 + n, things.len())], p[0], rr, p[1], 0.9 + hash(o.seed, 90 + n) * 0.4, hash(n, o.seed) * 6.283); } }
}

/// a stone bridge between two roofs, from p to q at heights ra and rb: steps between them, an arch under, a cream parapet each side
pub fn span(scene: &mut Scene, at: &Atelier, [px, pz]: [f64; 2], [qx, qz]: [f64; 2], ra: f64, rb: f64, parts: &mut Parts, seed: i32) {
    let l = (qx - px).hypot(qz - pz);
    let (d, w, n) = ([(qx - px) / l, (qz - pz) / l], 2.0, round((rb - ra).abs() / 0.27));
    let tr = if n != 0.0 { 0.35f64.min((l - 1.0) / n) } else { 0.0 };
    let (f, lift, spring, rise) = ((l - n * tr) / 2.0, if n != 0.0 { (rb - ra) / n } else { 0.0 }, ra.min(rb) - 1.6, 1.2f64.min(l / 4.0));
    let mut deck = vec![[-0.4, ra + 0.02], [f, ra + 0.02]]; // a hair over the roofs, so the floors never flicker
    for j in 1..=n as i32 { let jf = j as f64; deck.push([f + (jf - 1.0) * tr, ra + jf * lift + 0.02]); deck.push([f + jf * tr, ra + jf * lift + 0.02]); }
    deck.push([l + 0.4, rb + 0.02]);
    let mut pts = vec![[-0.4, spring]];
    pts.extend((0..13).map(|j| { let t = j as f64 / 12.0; [t * l, spring + rise * 4.0 * t * (1.0 - t)] }));
    pts.push([l + 0.4, spring]);
    pts.extend(deck.iter().rev());
    carve(scene, at, &[(pts, [px + d[1] * w / 2.0, pz - d[0] * w / 2.0], d, w)]);
    for j in 0..deck.len() - 1 {
        let ([u0, y], [u1, y1]) = (deck[j], deck[j + 1]);
        if y != y1 { continue } // a riser
        let c = (u0 + u1) / 2.0;
        let (hx, hz) = (d[0].abs() * (u1 - u0) / 2.0 + d[1].abs() * w / 2.0, d[1].abs() * (u1 - u0) / 2.0 + d[0].abs() * w / 2.0);
        parts.solids.push(Solid { x0: px + d[0] * c - hx, z0: pz + d[1] * c - hz, x1: px + d[0] * c + hx, z1: pz + d[1] * c + hz, y, y0: Some(spring) });
        for e in [-1.0, 1.0] {
            let at_ = |u: f64| [px + d[0] * u - d[1] * e * (w / 2.0 - 0.16), pz + d[1] * u + d[0] * e * (w / 2.0 - 0.16)];
            edging(&mut parts.stones, at_(u0.max(0.1)), at_(u1.min(l - 0.1)), Edging { y, h: 0.55, w: 0.3, colour: CREAM, seed: seed + j as i32 * 2 + e as i32, ..Default::default() });
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::fabrique::batir::tests::{census, proche};
    use crate::fabrique::carte::Carte;
    use crate::fabrique::maisons::{layout, room};
    use serde_json::{json, Value};

    #[test]
    fn maisons_comme_le_js() {
        // the town's bridges then houses (town.js), against temoins/kit.json's "house": every mesh's census and materials, then each list
        let j: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/kit.json")).unwrap()).unwrap();
        let w = &j["house"];
        let c = Carte::new();
        let (rects, bridges) = layout(&c, |c| c.x > -55.0 && c.x < 55.0 && c.z > -55.0 && c.z < 55.0, 50);
        let rm = room(&c);
        let (mut s, mut at, mut parts) = (Scene::default(), Atelier::new(), Parts::default());
        for b in &bridges { span(&mut s, &at, b.p, b.q, b.ra, b.rb, &mut parts, rects[b.a].o.seed); }
        for x in &rects { house(&mut s, &mut at, &x.r, &x.o, Some(&rm), &mut parts); }
        compare(w, &s, &parts);
    }
    // the parts' lists then every mesh's census and materials, against the oracle's
    pub(crate) fn compare(w: &Value, s: &Scene, parts: &Parts) {
        let props: Vec<Value> = parts.props.iter().map(|p| json!([p.name, p.x, p.y, p.z, p.s, p.ry])).collect();
        let st = |l: &Vec<([f64; 16], u32)>| l.iter().map(|(m, c)| json!([m.to_vec(), c])).collect::<Vec<Value>>();
        for (k, got) in [("props", props), ("stones", st(&parts.stones)), ("blocks", st(&parts.blocks)),
            ("solids", parts.solids.iter().map(|s| json!([s.x0, s.z0, s.x1, s.z1, s.y, s.y0])).collect()), ("keep", parts.keep.iter().map(|k| json!(k)).collect())] {
            let want = w[k].as_array().unwrap();
            for (n, (g, e)) in got.iter().zip(want).enumerate() { assert!(proche(g, e), "{k} {n}: {g}\n≠ {e}"); }
            assert_eq!(got.len(), want.len(), "{k}");
        }
        let want = w["meshes"].as_array().unwrap();
        for (n, (o, e)) in s.objets.iter().zip(want).enumerate() {
            let c = census(o);
            assert!(proche(&c, &e["c"]), "mesh {n}: {c}\n≠ {}", e["c"]);
            let mats: Vec<Value> = o.mats.iter().map(|m| json!({ "type": m.kind, "color": m.color.map(|v| (v as f64 * 1000.0).round() / 1000.0), "flat": m.flat, "map": m.map.as_ref().map(|t| [t.dessin.w, t.dessin.h]) })).collect();
            assert!(proche(&json!(mats), &e["mats"]), "mesh {n} matériaux: {}\n≠ {}", json!(mats), e["mats"]);
        }
        assert_eq!(s.objets.len(), want.len());
    }
}
