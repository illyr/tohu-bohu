// kit.js's pieces the four territories share: a step of stones or boards (tread), the side stairs up a plateau's edge (climbs), the rounded rims and the lip
// rolled over them (rims), the cliffs' tones (cragTone, tones) and a flat triangle facing up (upward).
use super::carte::{hash, shade, Carte, Case, HALF, STOREY};
use super::formes::{Forme, Mat4};
use super::kit::{place, round, Parts, Prop, Solid};
use super::roche::{crag, cspans, Rock};
use super::scene::{lin64, paint, Materiau, Objet, Scene, DOUBLE};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::{FRAC_1_SQRT_2, PI, SQRT_2};
use std::rc::Rc;

pub const DIRS: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]]; // north, east, south, west

/// a step laid as n stones (or boards) across, cut anywhere, some sunk a little, some proud, each turned its own way; n: 2 to 4 when None
pub fn tread(blocks: &mut Vec<(Mat4, u32)>, x: f64, y0: f64, y: f64, z: f64, d: f64, w: f64, along_x: bool, colour: u32, seed: i32, n: Option<i32>) {
    let n = n.unwrap_or(2 + (hash(seed, 1) * 3.0).floor() as i32);
    let mut cuts = vec![0.0];
    cuts.extend((0..n - 1).map(|k| (k + 1) as f64 / n as f64 + (hash(seed, k + 2) - 0.5) * 0.5 / n as f64));
    cuts.push(1.0);
    for k in 0..n {
        let (a, b) = (-w / 2.0 + cuts[k as usize] * w, -w / 2.0 + cuts[k as usize + 1] * w);
        let (c, top, off, dd, ry, gap) = ((a + b) / 2.0, y + (hash(seed, k + 5) - 0.3) * 0.07, (hash(seed, k + 6) - 0.5) * 0.1, d * (0.93 + hash(seed, k + 7) * 0.12), (hash(seed, k + 8) - 0.5) * 0.14, 0.02 + hash(seed, k + 10) * 0.05);
        let m = if along_x { place(x + off, (y0 + top) / 2.0, z + c, dd, top - y0, b - a - gap, ry) } else { place(x + c, (y0 + top) / 2.0, z + off, b - a - gap, top - y0, dd, ry) };
        blocks.push((m, shade(colour, (hash(seed, k + 9) - 0.5) * 0.2)));
    }
}

/// what climbs left: the rocks along its stairs (props) and where the stairs stand, kept clear of what grows
pub struct Climbs { pub props: Vec<Prop>, boxes: Vec<[f64; 4]> }
impl Climbs { pub fn clear(&self, x: f64, z: f64) -> bool { !self.boxes.iter().any(|b| x > b[0] && x < b[2] && z > b[1] && z < b[3]) } }

/// the side stairs: where a plateau's edge drops a storey onto flat ground four cells long, earthen steps held by timber, a few along each height
pub fn climbs(c: &Carte, parts: &mut Parts, cells: &[&Case], flat: impl Fn(&Case) -> bool, top: impl Fn(&Case) -> f64, earth: u32, wood: u32) -> Climbs {
    let mine: std::collections::HashSet<(usize, usize)> = cells.iter().map(|c| (c.i, c.j)).collect();
    let level = |c: Option<&Case>, h: f64| c.is_some_and(|c| mine.contains(&(c.i, c.j)) && flat(c) && (top(c) - h).abs() < 0.01);
    let along = |c: &Case| if c.zone == "desert" || c.zone == "montagne" { c.z } else { c.x }; // the road runs on x = 0 north and south, on z = 0 east and west
    let busy: Vec<[f64; 4]> = parts.solids.iter().map(|s| [s.x0, s.z0, s.x1, s.z1]).chain(parts.keep.iter().copied()).collect();
    let free = |c: &Case| !busy.iter().any(|b| c.x > b[0] - 2.0 && c.x < b[2] + 2.0 && c.z > b[1] - 2.0 && c.z < b[3] + 2.0);
    let c_at_ = |u: &Case, a: i32, b: i32| c.at(u.i as i32 + a, u.j as i32 + b);
    struct End<'c> { u: &'c Case, a: i32, b: i32, y: f64, run: [&'c Case; 4] }
    let mut ends: Vec<End> = vec![];
    for &u in cells {
        if !flat(u) { continue }
        for [a, b] in DIRS {
            let y = top(u) - STOREY;
            let run = [1, 2, 3, 4].map(|k| c_at_(u, a * k, b * k));
            let side = [[-b, a], [b, -a]];
            if run.iter().all(|c| level(*c, y) && side.iter().all(|&[p, q]| level(c.and_then(|c| c_at_(c, p, q)), y))) && side.iter().all(|&[p, q]| level(c_at_(u, p, q), top(u))) && free(u) && run.iter().all(|c| free(c.unwrap())) {
                ends.push(End { u, a, b, y, run: run.map(|c| c.unwrap()) });
            }
        }
    }
    let (mut props, mut boxes) = (vec![], vec![]);
    let mut hs: Vec<f64> = vec![];
    for e in &ends { let h = top(e.u); if !hs.contains(&h) { hs.push(h); } }
    for h in hs {
        let e: Vec<&End> = ends.iter().filter(|n| top(n.u) == h).collect();
        let xs: Vec<f64> = e.iter().map(|n| along(n.u)).collect();
        let (lo, hi) = (xs.iter().copied().fold(f64::INFINITY, f64::min), xs.iter().copied().fold(f64::NEG_INFINITY, f64::max));
        let mut picks: Vec<&End> = vec![];
        for x in [lo, lo / 2.0, hi / 2.0, hi] {
            let n = e.iter().copied().reduce(|m, o| if (along(o.u) - x).abs() < (along(m.u) - x).abs() { o } else { m }).unwrap();
            if !picks.iter().any(|p| (p.u.x - n.u.x).hypot(p.u.z - n.u.z) < 16.0) { picks.push(n); } // two stairs side by side are one too many
        }
        for &End { u, a, b, y, run } in picks {
            let (n, w, af, bf) = (8, 1.9, a as f64, b as f64);
            let d = 6.0 / n as f64;
            let (ex, ez) = (u.x + af, u.z + bf);
            let on = |s: f64, t: f64| [ex + af * s - bf * t, ez + bf * s + af * t]; // s down the stair from its head, t across
            let (ui, uj) = (u.i as i32, u.j as i32);
            for k in 0..n {
                let (yk, far) = (y + ((k + 1) as f64 * STOREY) / n as f64, 6.0 - k as f64 * d);
                let ([mx, mz], [lx, lz]) = (on(far - d / 2.0, 0.0), on(far - 0.1, 0.0));
                parts.blocks.push((place(mx, (y + yk) / 2.0 + 0.02, mz, if a != 0 { d + 0.02 } else { w }, yk - y + 0.04, if a != 0 { w } else { d + 0.02 }, 0.0), shade(earth, (hash(k, ui + uj) - 0.5) * 0.14)));
                parts.blocks.push((place(lx, yk - 0.06, lz, if a != 0 { 0.2 } else { w + 0.1 }, 0.22, if a != 0 { w + 0.1 } else { 0.2 }, (hash(k, uj) - 0.5) * 0.08), shade(wood, (hash(ui, k) - 0.5) * 0.16))); // the timber holding the step's earth
                parts.solids.push(Solid { x0: ex.min(ex + af * far) - if a != 0 { 0.0 } else { 1.0 }, z0: ez.min(ez + bf * far) - if b != 0 { 0.0 } else { 1.0 }, x1: ex.max(ex + af * far) + if a != 0 { 0.0 } else { 1.0 }, z1: ez.max(ez + bf * far) + if b != 0 { 0.0 } else { 1.0 }, y: yk, y0: None }); // each step runs on under the higher ones
                let t = (if k % 2 != 0 { 1.0 } else { -1.0 }) * (w / 2.0 - 0.25);
                let [sx, sz] = on(far - d / 2.0 + (hash(k, ui) - 0.5) * 0.3, t);
                props.push(Prop { name: "rock", x: sx, y: yk - 0.2, z: sz, s: 0.55 + hash(k, uj) * 0.35, ry: hash(ui, k) * 6.28 });
            }
            for t in [-1.6f64, 1.6] { let [bx, bz] = on(6.4, t); let t3 = (t + 3.0) as i32; props.push(Prop { name: "boulder", x: bx, y, z: bz, s: 0.55 + hash(ui, t3) * 0.2, ry: hash(uj, t3) * 6.28 }); } // hash truncates t + 3
            let f = run[3];
            boxes.push([u.x.min(f.x + af) - 2.0, u.z.min(f.z + bf) - 2.0, u.x.max(f.x + af) + 2.0, u.z.max(f.z + bf) + 2.0]);
        }
    }
    Climbs { props, boxes }
}

fn sign(v: f64) -> f64 { if v > 0.0 { 1.0 } else if v < 0.0 { -1.0 } else { 0.0 } } // Math.sign
const PROFILE: [[f64; 2]; 5] = [[0.0, 0.0], [0.17, -0.1], [0.27, -0.3], [0.24, -0.52], [0.1, -0.68]];

/// the rims rounded: a plateau's corner bent onto a quarter circle of radius r, the lip rolled over its edges gathered into one mesh
pub struct Rims<'a> {
    c: &'a Carte,
    inside: Box<dyn Fn(Option<&Case>) -> bool + 'a>,
    top: Box<dyn Fn(&Case) -> f64 + 'a>,
    floor: Box<dyn Fn(f64, f64) -> f64 + 'a>,
    r: f64,
    bends: RefCell<HashMap<(u64, u64, u64), Option<[f64; 4]>>>,
    lip: RefCell<Vec<f32>>,
    colours: RefCell<Vec<f32>>,
}
impl<'a> Rims<'a> {
    pub fn new(c: &'a Carte, inside: impl Fn(Option<&Case>) -> bool + 'a, top: impl Fn(&Case) -> f64 + 'a, floor: impl Fn(f64, f64) -> f64 + 'a, r: f64) -> Rims<'a> {
        Rims { c, inside: Box::new(inside), top: Box::new(top), floor: Box::new(floor), r, bends: RefCell::new(HashMap::new()), lip: RefCell::new(vec![]), colours: RefCell::new(vec![]) }
    }
    /// [dx, dz, nx, nz]: the corner's shift and its rim's outward bisector; None inside, on a straight edge, by stairs or a bridge
    pub fn bend(&self, x: f64, z: f64, h: f64) -> Option<[f64; 4]> {
        let key = ((x + 0.0).to_bits(), (z + 0.0).to_bits(), (h + 0.0).to_bits()); // + 0: -0 and 0 one key, as the JS's string
        if let Some(b) = self.bends.borrow().get(&key) { return *b }
        let around = [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]].map(|[u, w]| (u, w, self.c.cell_at(x + u * 0.5, z + w * 0.5)));
        let is_up = |c: Option<&Case>| !(self.inside)(c) || (self.top)(c.unwrap()) >= h - 0.05;
        let up: Vec<usize> = (0..4).filter(|&k| is_up(around[k].2)).collect();
        let mut b = None;
        if (up.len() == 1 || up.len() == 3) && !around.iter().any(|(_, _, c)| c.is_some_and(|c| ["stairs", "bridge", "passage"].contains(&c.ty))) {
            let e = if up.len() == 1 { up[0] } else { (0..4).find(|k| !up.contains(k)).unwrap() };
            let (u, w) = (around[e].0, around[e].1);
            let (k, out, d) = (FRAC_1_SQRT_2, if up.len() == 1 { -1.0 } else { 1.0 }, self.r * (SQRT_2 - 1.0));
            b = Some([u * k * d, w * k * d, u * k * out, w * k * out]);
        }
        self.bends.borrow_mut().insert(key, b);
        b
    }
    /// [dx, dz, nx, nz]: a point of a rim within r of a bent corner moved onto the circle, and the rim's outward normal there; None elsewhere
    pub fn arc(&self, x: f64, z: f64, h: f64) -> Option<[f64; 4]> {
        let r = self.r;
        let (cx, cz) = (round((x + HALF) / 2.0) * 2.0 - HALF, round((z + HALF) / 2.0) * 2.0 - HALF);
        let (ex, ez) = (x - cx, z - cz);
        let (on_x, on_z) = (ex.abs() > 1e-6, ez.abs() > 1e-6);
        if (on_x && on_z) || ex.abs() + ez.abs() > r + 1e-6 { return None } // off the corner's two edges
        let b = self.bend(cx, cz, h)?;
        let (q0, q1) = (sign(b[0]), sign(b[1])); // toward the circle's centre
        if (on_x && sign(ex) != q0) || (on_z && sign(ez) != q1) { return None } // past the corner: not this rim
        let f = (PI / 4.0) * (1.0 - (ex.abs() + ez.abs()) / r);
        let (ax, az) = if on_z { (f.cos(), f.sin()) } else { (f.sin(), f.cos()) };
        let o = if b[0] * b[2] < 0.0 { 1.0 } else { -1.0 };
        Some([q0 * r * (1.0 - ax) - ex, q1 * r * (1.0 - az) - ez, -q0 * ax * o, -q1 * az * o])
    }
    pub fn shift(&self, x: f64, y: f64, z: f64, h: f64) -> [f64; 3] { match self.arc(x, z, h) { Some(k) => [x + k[0], y, z + k[1]], None => [x, y, z] } }
    /// within a rounded-off corner: nothing stands there
    pub fn cut(&self, x: f64, z: f64) -> bool {
        let (cx, cz) = (round((x + HALF) / 2.0) * 2.0 - HALF, round((z + HALF) / 2.0) * 2.0 - HALF);
        self.bend(cx, cz, (self.floor)(x, z)).is_some_and(|b| b[0] * b[2] < 0.0 && b[2] * (cx - x) + b[3] * (cz - z) > -0.4 && (cx - x).abs() + (cz - z).abs() < 1.7)
    }
    /// rim(u): the side's top at u (0, 0.5, 1); [a, b] its outward direction; [px, pz] along it; l the lip's depth (0.55 at most); tones: 5 colours from the top down
    pub fn roll(&self, rim: impl Fn(f64) -> [f64; 3], ex: f64, ez: f64, a: f64, b: f64, px: f64, pz: f64, y1: f64, l: f64, tones: &[[f64; 3]; 5]) {
        let f = l / 0.55;
        let normal = |u: f64| -> [f64; 2] { if u == 0.5 { return [a, b] } self.arc(ex + px * (u * 2.0 - 1.0), ez + pz * (u * 2.0 - 1.0), y1).map_or([a, b], |k| [k[2], k[3]]) };
        let row = |u: f64, r: usize| { let ([x, y, z], [nx, nz], [o, dy]) = (rim(u), normal(u), PROFILE[r]); [x + nx * o * f, y + dy * f, z + nz * o * f] };
        let (mut lip, mut colours) = (vec![], vec![]);
        for r in 0..PROFILE.len() - 1 { for [u0, u1] in cspans() {
            let q = [row(u0, r + 1), row(u1, r + 1), row(u1, r), row(u0, r)];
            let cs = [tones[r + 1], tones[r + 1], tones[r], tones[r]];
            for m in [0, 2, 1, 0, 3, 2] { lip.extend(q[m].map(|v| v as f32)); colours.extend(cs[m].map(|v| v as f32)); }
        } }
        self.lip.borrow_mut().extend(lip); self.colours.borrow_mut().extend(colours); // &self: the rim closure may shift through the same rims
    }
    /// all the lips laid, as one mesh merged so its normals run smooth round the roll; extra changes its material as the JS's extra did
    pub fn lips(&self, scene: &mut Scene, extra: impl FnOnce(&mut Materiau)) {
        let (lip, colours) = (self.lip.borrow(), self.colours.borrow());
        if lip.is_empty() { return }
        let g = Forme { pos: lip.chunks(3).map(|p| [p[0], p[1], p[2]]).collect(), col: colours.chunks(3).map(|p| [p[0], p[1], p[2]]).collect(), ..Default::default() };
        let mut g = g.merge_vertices(1e-3);
        g.compute_vertex_normals();
        let mut m = Materiau { vcol: true, flat: false, side: DOUBLE, ..paint(0xffffff) };
        extra(&mut m);
        let o = scene.add(Objet::mesh(Rc::new(g), Rc::new(m)));
        (o.cast, o.recv) = (true, true);
    }
}

/// bays and cracks darker, ledges lighter: a cliff quad's colour by the crag at its middle
pub fn crag_tone(col: [f64; 3], q: &[[f64; 3]], a: f64, b: f64, k: &Rock) -> [f64; 3] {
    let (x, y, z) = ((q[0][0] + q[2][0]) / 2.0, (q[0][1] + q[2][1]) / 2.0, (q[0][2] + q[2][2]) / 2.0);
    let s = 0.86 + 0.28 * crag(x, y, z, a, b, k).clamp(-0.5, 1.0);
    col.map(|c| c * s)
}
/// a flat triangle facing up
pub fn upward(out: &mut Vec<f64>, p: [f64; 3], q: [f64; 3], r: [f64; 3]) {
    if (q[2] - p[2]) * (r[0] - p[0]) - (q[0] - p[0]) * (r[2] - p[2]) >= 0.0 { out.extend(p.iter().chain(&q).chain(&r)) } else { out.extend(p.iter().chain(&r).chain(&q)) }
}
/// a lip's five tones, linear: the ground's own twice, then darker down the roll
pub fn tones(top: u32, down: [u32; 3]) -> [[f64; 3]; 5] { [lin64(top), lin64(top), lin64(down[0]), lin64(down[1]), lin64(down[2])] }
