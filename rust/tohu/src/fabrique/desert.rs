// desert.js: the desert at the final level of detail, joined in monde.html (vignette.js with the body's data-zone).
// carte.js's cells, each at its level (3 m): golden sand painted with salmon dune stripes, brown earth, cliffs of orange columns between the levels,
// the lava sunk in a gorge, a stone bridge over it, stairs on the road; adobe houses in ruins; palms living and dead, dead trees, violet stone trees, sandbags and obelisks;
// the landmark, a tower in ruins 34 m high, seen from the town.
use super::batir::Atelier;
use super::carte::{hash, noise, shade, Carte, Case, HALF, PADS, STOREY};
use super::formes::{translation, Forme};
use super::kit::{edging, place, round, scatter, Edging, Parts, Prop, Rules, Solid};
use super::relief::{climbs, crag_tone, tones, tread, upward, Rims, DIRS};
use super::roche::{cliff_rows, cragged, cspans, massif as kit_massif, DESERT as ROCK};
use super::scene::{flowing, lin, lin64, paint, Materiau, Objet, Scene, Texture};
use super::sol::{sol, GROUND};
use super::textures;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

fn ground(k: &str) -> u32 { GROUND.iter().find(|g| g.0 == k).unwrap().1 }
// the lips rolled over the cliffs, in the ground they top
fn lips_of(k: &str) -> Option<[[f64; 3]; 5]> {
    match k { "sand" => Some(tones(ground("sand"), [0xDCB878, 0xC8A066, 0xB08858])), "dune" => Some(tones(ground("dune"), [0xE0C292, 0xCCAA7C, 0xB49066])), "dirt" => Some(tones(ground("dirt"), [0x92604C, 0x7E5242, 0x6A4438])), _ => None }
}
const CLIFF: [u32; 6] = [0xA85A3A, 0xB8603A, 0xBC6A40, 0xC8703C, 0xD4824A, 0xDC9456];
const SANDSTONE: u32 = 0xE0B888;
fn low(ty: &str) -> bool { ty == "lava" || ty == "bridge" } // the gorge's floor: the bridge's deck spans over it
const WHITE: u32 = 0xF2ECE0;
const QUAD: [[f64; 2]; 6] = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [1.0, -1.0]];

// a box with its uv from world metres: uv(x, y, z, nx, ny, nz) → [u, v]
fn cube(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, uv: impl Fn(f64, f64, f64, f64, f64, f64) -> [f64; 2]) -> Forme {
    let mut g = Forme::cuboid(x1 - x0, y1 - y0, z1 - z0, 1, 1, 1).translate((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
    for k in 0..g.pos.len() { let ([x, y, z], [nx, ny, nz]) = (g.pos[k].map(|v| v as f64), g.nor[k].map(|v| v as f64)); g.uv[k] = uv(x, y, z, nx, ny, nz).map(|v| v as f32); }
    g
}
fn roof_uv(x: f64, _: f64, z: f64, _: f64, ny: f64, _: f64) -> [f64; 2] { if ny > 0.5 { [x / 2.0, z / 2.0] } else { [0.06, 0.06] } } // the edges plain teal

/// a ruin, on flat ground: the corner fallen in (0–3), the door's wall, a roof left over the half away from the fall
pub struct Ruine { pub x: f64, pub z: f64, pub w: f64, pub d: f64, pub fallen: usize, pub door: usize, pub roof: bool }
// gathered in two small hamlets, the desert's only ones: the vignette's corner laid by hand and grown by two, another on the south plateau; each ruin on sand or earth all at one level, clear of roads, cliffs and the game's spots
pub fn ruins(c: &Carte) -> Vec<Ruine> {
    let r = |x, z, w, d, fallen, door, roof| Ruine { x, z, w, d, fallen, door, roof };
    let mut out = vec![r(77.0, 15.0, 7.0, 5.0, 1, 0, true), r(92.0, -8.0, 7.0, 4.0, 3, 1, true), r(89.0, 8.0, 5.0, 4.0, 1, 2, false)];
    let spots: Vec<(f64, f64)> = c.spawns.iter().find(|s| s.0 == "desert").unwrap().1.iter().chain(&c.items).chain(&c.boosters).copied().chain(PADS.iter().map(|p| (p[0], p[1]))).collect();
    let flat = |x: f64, z: f64, w: f64, d: f64| {
        let l = c.cell_at(x + 1.0, z + 1.0).unwrap().level;
        let mut i = x - 2.0;
        while i <= x + w + 2.0 { let mut j = z - 2.0; while j <= z + d + 2.0 { if !c.cell_at(i, j).is_some_and(|c| c.zone == "desert" && (c.ty == "ground" || c.ty == "earth") && c.level == l) { return false } j += 1.0; } i += 1.0; }
        true
    };
    const HOUSES: usize = 5; // a hamlet's ruins at most, 10 m apart
    for (vx, vz, reach) in [(95.0, 5.0, 22.0), (132.0, 56.0, 16.0)] { // a hamlet's centre and reach in metres
        let mut cs: Vec<&Case> = c.cells.iter().filter(|c| c.zone == "desert" && (c.x - vx).hypot(c.z - vz) < reach).collect();
        cs.sort_by(|a, b| hash(a.i as i32 + 300, a.j as i32).partial_cmp(&hash(b.i as i32 + 300, b.j as i32)).unwrap());
        for cc in cs {
            if out.iter().filter(|r| (r.x + r.w / 2.0 - vx).hypot(r.z + r.d / 2.0 - vz) < reach + 4.0).count() >= HOUSES { break }
            let (i, j) = (cc.i as i32, cc.j as i32);
            let (w, d, x, z) = (5.0 + (hash(i, j + 301) * 3.0).floor(), 4.0 + (hash(i, j + 302) * 2.0).floor(), cc.x - 1.0, cc.z - 1.0);
            if (x + w > 61.0 && x < 105.0 && z + d > -11.0 && z < 43.0) || !flat(x, z, w, d) || spots.iter().any(|&(px, pz)| px > x - 3.0 && px < x + w + 3.0 && pz > z - 3.0 && pz < z + d + 3.0)
                || out.iter().any(|r| (r.x + r.w / 2.0 - x - w / 2.0).hypot(r.z + r.d / 2.0 - z - d / 2.0) < 10.0) { continue } // the vignette's corner is laid by hand
            out.push(r(x, z, w, d, (hash(i, j + 303) * 4.0).floor() as usize, (hash(i, j + 304) * 4.0).floor() as usize, hash(i, j + 305) < 0.6));
        }
    }
    out
}
const H: f64 = 3.4; // a ruin's storey
const TOWER: (f64, f64, f64, f64, f64) = (130.5, -18.5, 7.0, 34.0, 11.0); // x, z, w, h, drop: the landmark seen from the town, a tower of the ruins' walls, 34 m on the north plateau, off the east street; its top broken off down to drop at its corner towards the town
const EDGE: f64 = 159.0; // the world's edge, past the last walkable cells

/// the desert's heights: a cell's top, the floor under the feet; its lava and decks' levels, the stairs' feet
pub struct Fond<'c> { c: &'c Carte, x0: f64, z0: f64, x1: f64, z1: f64, lava_y: HashMap<(usize, usize), f64>, deck_y: HashMap<(usize, usize), f64>, flight_foot: HashMap<(usize, usize), i32> }
impl<'c> Fond<'c> {
    pub fn inside(&self, c: Option<&Case>) -> bool { c.is_some_and(|c| c.zone == "desert" && c.x > self.x0 && c.x < self.x1 && c.z > self.z0 && c.z < self.z1) }
    // a massif of cliffs over any eye, even the high views, so it closes the horizon: kit.massif's tiers, ledges, gullies and cirques; 3 m strata, a jagged crest
    fn massif(&self, x: f64, z: f64) -> f64 {
        let (u, base) = (x - EDGE, self.top(self.c.cell_at(EDGE - 1.0, (-162f64).max(162f64.min(z)))));
        let crest = 30.0 + noise(x, z, 18.0) * 9.0 + noise(x + 9.0, z, 5.0) * 3.0 - (0f64).max((z - HALF + 40.0) / 40.0).powi(2) * 28.0; // sinking over its last 40 m behind the countryside's granite headland
        kit_massif(u, z, base, crest) // the strata in colour only: cut into steps on a metre grid, they turn to sawteeth
    }
    pub fn top(&self, c: Option<&Case>) -> f64 {
        if !self.inside(c) { return 0.0 }
        let c = c.unwrap();
        if c.x > EDGE { self.massif(c.x, c.z) } else if low(c.ty) { self.lava_y[&(c.i, c.j)] } else { (if c.ty == "stairs" { self.flight_foot[&(c.i, c.j)] } else { c.level }) as f64 * STOREY }
    }
    pub fn floor(&self, x: f64, z: f64) -> f64 { let c = self.c.cell_at(x, z); if c.is_some_and(|c| c.ty == "bridge") { self.deck_y.get(&(c.unwrap().i, c.unwrap().j)).copied().unwrap_or(0.0) } else { self.top(c) } }
}
// the ground's kinds, their edges made wavy; dune: soft sand, a few wide fields, slower going
pub fn kind(c: &Carte, x: f64, z: f64) -> &'static str {
    let t = c.cell_at(x + (noise(x, z, 3.0) - 0.5) * 3.6, z + (noise(z + 40.0, x, 3.0) - 0.5) * 3.6).map(|c| c.ty);
    match t { Some("earth") => "dirt", Some("path") | Some("stairs") => "track", _ => if noise(x, z, 22.0) > 0.64 && t == Some("ground") { "dune" } else { c.spill(x, z).unwrap_or("sand") } }
}

/// what desert() leaves: the parts, the ruins' geometries, the lava's glow (for its flood, vignette.js), the meshes smoothWorld rounds (userData.rock), the vents' spots
pub struct Desert<'c> { pub parts: Parts, pub walls: Vec<Forme>, pub roofs: Vec<Forme>, pub glow: Rc<Materiau>, pub rocks: Vec<usize>, pub vents: Vec<[f64; 3]>, pub fond: Fond<'c> }
impl Desert<'_> {
    pub fn floor(&self, x: f64, z: f64) -> f64 { self.fond.floor(x, z) }
    pub fn kind(&self, x: f64, z: f64) -> &'static str { kind(self.fond.c, x, z) }
}

// the cells side by side that pass is(), and join() pairwise
fn flood<'c>(f: &Fond<'c>, bx: &[&'c Case], is: impl Fn(&Case) -> bool, join: impl Fn(&Case, &Case) -> bool) -> Vec<Vec<&'c Case>> {
    let (mut seen, mut out) = (HashSet::new(), vec![]);
    for &c in bx {
        if !is(c) || seen.contains(&(c.i, c.j)) { continue }
        let (mut run, mut has) = (vec![c], HashSet::from([(c.i, c.j)]));
        let mut k = 0;
        while k < run.len() {
            let b = run[k];
            for [a, e] in DIRS { if let Some(n) = f.c.at(b.i as i32 + a, b.j as i32 + e) { if f.inside(Some(n)) && is(n) && join(b, n) && has.insert((n.i, n.j)) { run.push(n) } } }
            k += 1;
        }
        seen.extend(has);
        out.push(run);
    }
    out
}

// a mesh of triangles, its normals per face, casting and taking shadows
fn mesh<'s>(scene: &'s mut Scene, pos: &[f64], mat: Rc<Materiau>, col: Option<&[f64]>, uv: Option<&[f64]>) -> &'s mut Objet {
    let mut g = Forme { pos: pos.chunks(3).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect(), ..Default::default() };
    if let Some(c) = col { g.col = c.chunks(3).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect(); }
    if let Some(u) = uv { g.uv = u.chunks(2).map(|p| [p[0] as f32, p[1] as f32]).collect(); }
    g.compute_vertex_normals();
    let o = scene.add(Objet::mesh(Rc::new(g), mat));
    (o.cast, o.recv) = (true, true);
    o
}
// kit.groundMaterial: the kinds' picture, drawn by the ground's shader
fn ground_material(kind: impl Fn(f64, f64) -> &'static str, x0: f64, z0: f64, x1: f64, z1: f64, ppm: f64) -> Rc<Materiau> { Rc::new(Materiau { flat: false, sol: Some(Rc::new(sol(kind, x0, z0, x1, z1, ppm))), ..paint(0xffffff) }) }

pub fn desert<'c>(scene: &mut Scene, _at: &mut Atelier, c: &'c Carte, x0: f64, z0: f64, x1: f64, z1: f64) -> Desert<'c> {
    let mut f = Fond { c, x0, z0, x1, z1, lava_y: HashMap::new(), deck_y: HashMap::new(), flight_foot: HashMap::new() };
    let bx: Vec<&Case> = c.cells.iter().filter(|q| f.inside(Some(q))).collect();
    let mut parts = Parts::default();
    let key = |q: &Case| (q.i, q.j);
    // a surface per stretch of lava at one level, its banks rising around it; a bridge holds its stretches at one level; a lava fall between two
    let stretches = flood(&f, &bx, |q| low(q.ty), |b, n| b.level == n.level || b.ty == "bridge" || n.ty == "bridge");
    for run in &stretches { let y = run.iter().map(|n| n.level).min().unwrap() as f64 * STOREY - 1.4; for n in run { f.lava_y.insert(key(n), y); } }
    for run in &stretches { // a few cells up a step, at a lake's edge: down with the rest
        if run.len() >= 12 { continue }
        let mut y = f.lava_y[&key(run[0])];
        for b in run { for [a, e] in DIRS { y = y.min(c.at(b.i as i32 + a, b.j as i32 + e).and_then(|n| f.lava_y.get(&key(n)).copied()).unwrap_or(f64::INFINITY)); } }
        for n in run { f.lava_y.insert(key(n), y); }
    }
    let decks = flood(&f, &bx, |q| q.ty == "bridge", |_, _| true); // the bridges, a deck per span at its lowest bank
    for span in &decks { let y = span.iter().map(|n| n.level).min().unwrap() as f64 * STOREY; for n in span { f.deck_y.insert(key(n), y); } }
    // the road's stairs: a row of stair cells per flight, from its low level to its high one, down to the centre's street where the road leaves it; a stair cell lies at its flight's foot
    let mut st: Vec<&Case> = bx.iter().copied().filter(|q| q.ty == "stairs").collect();
    st.sort_by_key(|q| (q.j, q.i));
    let mut rows: Vec<Vec<&Case>> = vec![];
    for q in st { match rows.last_mut() { Some(row) if row.last().is_some_and(|p| p.j == q.j && p.i + 1 == q.i) => row.push(q), _ => rows.push(vec![q]) } } // shortcut: flights along x only, the east axis road; the north and south ones run along z
    let flights: Vec<(Vec<&Case>, i32, i32, f64)> = rows.into_iter().map(|row| {
        let (a, b) = (row[0], *row.last().unwrap());
        let run: Vec<&Case> = c.at(a.i as i32 - 1, a.j as i32).into_iter().chain(row.iter().copied()).chain(c.at(b.i as i32 + 1, b.j as i32)).filter(|n| row.iter().any(|r| std::ptr::eq(*r, *n)) || n.zone == "centre").collect();
        let (lo, hi) = (run.iter().map(|c| c.level).min().unwrap(), run.iter().map(|c| c.level).max().unwrap());
        let up = if run.iter().find(|c| c.level == hi).unwrap().x > run.iter().find(|c| c.level == lo).unwrap().x { 1.0 } else { -1.0 };
        (row, lo, hi, up)
    }).collect();
    for (row, lo, _, _) in &flights { for q in row { f.flight_foot.insert(key(q), *lo); } }
    let f = f;
    let top = |q: Option<&Case>| f.top(q);
    let rims = Rims::new(c, |q| f.inside(q), |q| f.top(Some(q)), |x, z| f.floor(x, z), 1.0); // the rims rounded, a lip of sand rolled over them (user's reference, 2026-11-30)

    // the ground: a quad per cell at its level, drawn by the kit's shader; the kinds' edges made wavy
    let (mut gr, mut cliff, mut colours): (Vec<f64>, Vec<f64>, Vec<f64>) = (vec![], vec![], vec![]);
    for &q in &bx { if !low(q.ty) && q.x < EDGE { let t = top(Some(q)); for [dx, dz] in QUAD { gr.extend(rims.shift(q.x + dx, t, q.z + dz, t)); } } }
    // the cliffs: a wall wherever a cell stands over its neighbour, in kit.crag rock (ledges, buttresses, cracks shared from wall to wall), ex: each stratum;
    // strata 1.5 m thick at the same heights everywhere, so the layers run on from wall to wall; each column a shade apart, darker at its foot, bleached on the crest
    let strata = [0, 3, 1, 4, 2, 5].map(|k| CLIFF[k]);
    for &q in &bx {
        for (k, [a, b]) in DIRS.into_iter().enumerate() {
            let n = c.at(q.i as i32 + a, q.j as i32 + b);
            let (y1, y0) = (top(Some(q)), top(n) - if n.is_some_and(|n| low(n.ty)) && f.inside(n) { 0.4 } else { 0.0 });
            if y1 - y0 < 0.05 || (low(q.ty) && n.is_some_and(|n| low(n.ty))) || q.x > EDGE || n.is_some_and(|n| n.x > EDGE) { continue } // the massif makes its own
            let (af, bf) = (a as f64, b as f64);
            let (ex, ez, px, pz, s) = (q.x + af, q.z + bf, -bf, af, q.i as i32 * 4 + k as i32 + q.j as i32 * 7919);
            let tame = match n.map(|n| n.ty) { Some("stairs") => 0.0, Some("passage") => 0.3, _ => 1.0 }; // none into the steps (its top, ground at the head's height, would lie over them)
            let under = kind(c, ex - af * 0.5, ez - bf * 0.5);
            let l = if lips_of(under).is_some() && tame == 1.0 && !low(q.ty) { (0.5f64).min((y1 - y0) * 0.4) } else { 0.0 };
            let mut ys = cliff_rows(y0, y1, l);
            let last = ys.len() - 1;
            let st = |e: i32| { let m = c.at(q.i as i32 - b * e, q.j as i32 + a * e); let mn = m.and_then(|m| c.at(m.i as i32 + a, m.j as i32 + b)); mn.is_some() && (top(m) - y1).abs() < 0.05 && (top(mn) - top(n)).abs() < 0.05 };
            let ends = [st(-1), st(1)];
            ys[last] -= l * 0.8; // the rock tucked under the lip
            let v = |u: f64, r: usize| -> [f64; 3] { // kit.crag's rock, none at a corner where the wall turns nor into the steps; near a rounded corner the columns follow its circle
                let w = u * 2.0 - 1.0;
                let (x, z) = (ex + px * w, ez + pz * w);
                let o = if (u == 0.0 && !ends[0]) || (u == 1.0 && !ends[1]) { 0.0 } else { cragged(x, ys[r], z, af, bf, y1, &ROCK) * tame };
                let p = rims.shift(x, ys[r], z, y1);
                [p[0] + af * o, p[1], p[2] + bf * o]
            };
            let top4 = |u: f64| { let mut q = v(u, last); q[1] = y1; q };
            for r in 0..last { for [u0, u1] in cspans() {
                let q = [v(u0, r), v(u1, r), v(u1, r + 1), v(u0, r + 1)];
                let hue = strata[((((ys[r] + ys[r + 1]) / 3.0).floor() as i64 % 6 + 6) % 6) as usize];
                let tint = (hash(s, 40 + round(u0 * 6.0) as i32) - 0.5) * 0.08 + if r == last - 1 { 0.06 } else { 0.0 };
                let lo = crag_tone(lin64(shade(hue, tint - 0.06 - (if r == 0 { 0.08 } else { 0.0 }))), &q, af, bf, &ROCK);
                let hi = crag_tone(lin64(shade(hue, tint + 0.04)), &q, af, bf, &ROCK);
                for m in [0, 2, 1, 0, 3, 2] { cliff.extend(q[m]); colours.extend(if m < 2 { lo } else { hi }); }
            } }
            for [u0, u1] in cspans() { upward(&mut gr, [ex, y1, ez], top4(u0), top4(u1)); } // the columns' tops, ground over them, fanned from the side's middle
            if l != 0.0 { rims.roll(top4, ex, ez, af, bf, px, pz, y1, l, &lips_of(under).unwrap()); }
            if f.inside(n) && !low(n.unwrap().ty) && n.unwrap().ty != "stairs" && n.unwrap().x < EDGE { // a metre in under this cell: no slot at a rounded corner's foot
                let (lo, hi, lz, hz) = ((ex - px - af).min(ex + px), (ex - px - af).max(ex + px), (ez - pz - bf).min(ez + pz), (ez - pz - bf).max(ez + pz));
                for [x, z] in [[lo, lz], [lo, hz], [hi, hz], [lo, lz], [hi, hz], [hi, lz]] { gr.extend([x, y0, z]); }
            }
        }
    }
    let mut rocks = vec![];
    mesh(scene, &gr, ground_material(|x, z| kind(c, x, z), x0 - 1.0, z0 - 1.0, x1 + 1.0, z1 + 1.0, 4.0), None, None);
    mesh(scene, &cliff, Rc::new(Materiau { vcol: true, ..paint(0xffffff) }), Some(&colours), None);
    rocks.push(scene.objets.len() - 1); // smoothWorld rounds it and blends its colours
    rims.lips(scene, |_| {});
    if x1 > EDGE { // the massif: banded rock where steep, pale sandstone on the crest, darker scree in the gullies
        let (mut pos, mut col): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
        let (bands, g) = ([1, 3, 0, 4, 2, 5], 2.0); // facets of 2 m, as big as the cells': finer, flat shading checkers them
        let mut x = EDGE;
        while x < EDGE + 44.0 {
            let mut z = z0 - 40.0;
            while z < (z1 + 40.0).min(HALF) {
                for tri in [[[0.0, 0.0], [0.0, 1.0], [1.0, 1.0]], [[0.0, 0.0], [1.0, 1.0], [1.0, 0.0]]] {
                    let p = tri.map(|[a, b]| [x + a * g, f.massif(x + a * g, z + b * g), z + b * g]);
                    let ys = p.map(|v| v[1]);
                    let y = (ys[0] + ys[1] + ys[2]) / 3.0;
                    let colour = lin64(if ys[0].max(ys[1]).max(ys[2]) - ys[0].min(ys[1]).min(ys[2]) > 1.2 { shade(CLIFF[bands[((y / 3.0).floor() as i64).rem_euclid(6) as usize]], (hash(x as i32, z as i32) - 0.5) * 0.06) } else if y > 26.0 { SANDSTONE } else { 0xB07850 });
                    for v in p { pos.extend(v); col.extend(colour); }
                }
                z += g;
            }
            x += g;
        }
        if z1 + 40.0 > HALF { // its end over the countryside's sea: a face straight down
            let mut x = EDGE;
            while x < EDGE + 44.0 {
                let q = [[x, -30.0], [x + g, -30.0], [x + g, f.massif(x + g, HALF)], [x, f.massif(x, HALF)]];
                let colour = lin64(shade(CLIFF[bands[((x / 3.0).floor() as i64).rem_euclid(6) as usize]], -0.1));
                for m in [0, 1, 2, 0, 2, 3] { pos.extend([q[m][0], q[m][1], HALF]); col.extend(colour); }
                x += g;
            }
        }
        mesh(scene, &pos, Rc::new(Materiau { vcol: true, ..paint(0xffffff) }), Some(&col), None);
        rocks.push(scene.objets.len() - 1); // smoothWorld rounds it and blends its colours
    }

    // the lava: bright, glowing, crusted, nothing like water
    let (mut lava, mut uv): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
    for &q in &bx { if low(q.ty) { let y = f.lava_y[&key(q)]; for [dx, dz] in QUAD { lava.extend([q.x + dx, y, q.z + dz]); uv.extend([(q.x + dx) / 6.0, (q.z + dz) / 6.0]); } } }
    for &q in &bx { if low(q.ty) { for [a, b] in DIRS { // the falls: a glowing face down to the stretch below
        let (n, y1) = (c.at(q.i as i32 + a, q.j as i32 + b), f.lava_y[&key(q)]);
        let Some(y0) = n.and_then(|n| f.lava_y.get(&key(n)).copied()) else { continue };
        if !(y1 - y0 > 0.05) { continue }
        let (af, bf) = (a as f64, b as f64);
        let (ex, ez, px, pz) = (q.x + af, q.z + bf, -bf, af);
        let qd = [[ex - px, y0, ez - pz], [ex + px, y0, ez + pz], [ex + px, y1, ez + pz], [ex - px, y1, ez - pz]];
        for m in [0, 2, 1, 0, 3, 2] { lava.extend(qd[m]); uv.extend([(qd[m][0] + qd[m][2]) / 6.0, qd[m][1] / 6.0]); }
    } } }
    let flow = flowing(&Texture::new(Rc::new(textures::lava())), 0.006, 0.004);
    let glow = Rc::new(Materiau { map: Some(flow), emissive: lin(0xffffff).map(|c| c * 0.85), flat: false, ..paint(0xffffff) }); // shortcut: emissiveMap is the map (monde/construire.rs glows the map); the glow's breathing (kit.ticks) is the vignette's to animate
    mesh(scene, &lava, glow.clone(), None, Some(&uv)).cast = false;
    // shortcut: kit.vents' bubbles and steam (THREE.Points, a shader of their own) are not built here; their spots are kept in `vents` for when monde/ draws points
    let vents: Vec<[f64; 3]> = bx.iter().filter(|q| q.ty == "lava" && hash(q.i as i32, q.j as i32 + 5) < 0.3).map(|q| [q.x + (hash(q.j as i32, q.i as i32) - 0.5) * 1.2, f.lava_y[&key(q)], q.z + (hash(q.i as i32 + 3, q.j as i32) - 0.5) * 1.2]).collect();

    // the bridge: a stone deck over the gorge, a parapet along the lava
    for bridge in &decks {
        let y = f.deck_y[&key(bridge[0])];
        let ext = |g: fn(&Case) -> f64| bridge.iter().map(|q| g(q)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
        let ((bx0, bx1), (bz0, bz1)) = (ext(|q| q.x), ext(|q| q.z));
        let (bx0, bx1, bz0, bz1) = (bx0 - 1.0, bx1 + 1.0, bz0 - 1.0, bz1 + 1.0);
        let mut dg = Forme::cuboid(bx1 - bx0, 0.9, bz1 - bz0, 1, 1, 1);
        for t in dg.uv.iter_mut() { *t = [(t[0] as f64 * (bx1 - bx0) / 3.0) as f32, (t[1] as f64 * (bz1 - bz0) / 3.0) as f32]; }
        let o = scene.add(Objet::mesh(Rc::new(dg), ground_material(|_, _| "track", bx0, bz0, bx1, bz1, 1.0))); // flat stones strewn, as on the road
        (o.matrix, o.cast, o.recv) = (translation((bx0 + bx1) / 2.0, y - 0.4, (bz0 + bz1) / 2.0), true, true);
        for q in bridge { for (k, [a, b]) in DIRS.into_iter().enumerate() {
            if c.at(q.i as i32 + a, q.j as i32 + b).is_none_or(|n| n.ty != "lava") { continue }
            let (af, bf) = (a as f64, b as f64);
            let (ex, ez, px, pz) = (q.x + af, q.z + bf, -bf, af);
            edging(&mut parts.stones, [ex - px, ez - pz], [ex + px, ez + pz], Edging { y: y + 0.05, h: 0.6, w: 0.4, out: [-af * 0.2, -bf * 0.2], colour: SANDSTONE, seed: q.i as i32 * 31 + k as i32 });
        } }
        for [x, z] in [[bx0 + 0.4, bz0 - 0.6], [bx1 - 0.4, bz0 - 0.6], [bx0 + 0.4, bz1 + 0.6], [bx1 - 0.4, bz1 + 0.6]] { parts.props.push(Prop { name: "lamp", x, y: 0.0, z, s: 1.0, ry: 0.0 }); }
    }

    // the road's stairs: a flight of sandstone steps per row of stair cells
    for (row, lo, hi, up) in &flights {
        let (lo, hi, up) = (*lo as f64, *hi as f64, *up);
        let (xa, len, n, z) = (row.iter().map(|q| q.x).fold(f64::INFINITY, f64::min) - 1.0, row.len() as f64 * 2.0, (hi - lo) * 8.0, row[0].z);
        let d = len / n;
        parts.keep.push(if up > 0.0 { [xa - 3.0, z - 1.0, xa, z + 1.0] } else { [xa + len, z - 1.0, xa + len + 3.0, z + 1.0] }); // its foot clear, of the town's props too
        for k in 0..n as i32 {
            let kf = k as f64;
            let (x, y) = (if up > 0.0 { xa + (kf + 0.5) * d } else { xa + len - (kf + 0.5) * d }, lo * STOREY + ((kf + 1.0) * (hi - lo) * STOREY) / n);
            tread(&mut parts.blocks, x, lo * STOREY, y, z, d + 0.02, 2.0, true, SANDSTONE, k * 131 + row[0].j as i32, None);
            parts.solids.push(Solid { x0: if up > 0.0 { x - d / 2.0 } else { xa }, z0: z - 1.01, x1: if up > 0.0 { xa + len } else { x + d / 2.0 }, z1: z + 1.01, y, y0: None }); // each step runs on under the higher ones, rows overlap: no seam drops the feet to the flight's foot
        }
    }

    // the props: palms living and dead, dry grass, dark hexagonal stones in the earth; on the sand, sparse: dead trees and shrubs, pink slabs, violet stone trees, an old mine, a cactus
    let soil = |x: f64, z: f64| -> &'static str { let q = c.cell_at(x, z); if !f.inside(q) { "" } else { match q.unwrap().ty { "earth" => "dirt", "ground" => "sand", _ => "" } } };
    let rules: Rules = &[
        ("dirt", &[("hexes", 0.06, 0.0), ("dry", 0.08, 0.0), ("pebble", 0.04, 0.0), ("whites", 0.01, 0.0), ("palm", 0.02, 1.4), ("deadpalm", 0.012, 1.4), ("bush", 0.012, 0.8), ("twig", 0.01, 0.6), ("boulder", 0.004, 1.2)]),
        ("sand", &[("dry", 0.015, 0.0), ("pebble", 0.01, 0.0), ("whites", 0.006, 0.0), ("twig", 0.006, 0.0), ("rock", 0.003, 0.0), ("slab", 0.003, 1.5), ("palm", 0.0012, 2.0), ("deadpalm", 0.001, 2.0), ("stump", 0.001, 0.0), ("deadtree", 0.0006, 3.0), ("branch", 0.0015, 0.0), ("mushroom", 0.0005, 2.5), ("boulder", 0.0015, 1.5), ("mine", 0.0004, 0.0), ("cactus", 0.0006, 1.0)]),
    ];
    scatter(&mut parts.props, soil, rules, x0, z0, x1, z1, 0.5);
    let p = |name, x, z, s, ry| Prop { name, x, y: 0.0, z, s, ry };
    let placed = [p("deadtree", 85.5, 12.5, 1.0, 0.4), p("deadtree", 101.0, -6.5, 0.85, 2.0), p("mushroom", 73.0, 21.0, 1.0, 0.0), p("mushroom", 98.5, 19.0, 0.8, 1.5), p("well", 72.5, 16.5, 1.0, 0.3)];
    parts.solids.push(Solid { x0: 71.7, z0: 15.7, x1: 73.3, z1: 17.3, y: f.floor(72.5, 16.5) + 2.2, y0: None }); // the well's rim and posts, not climbed
    let all = ruins(c);
    parts.props.retain(|q| !all.iter().any(|r| q.x > r.x - 1.0 && q.x < r.x + r.w + 1.0 && q.z > r.z - 1.0 && q.z < r.z + r.d + 1.0) && !placed.iter().any(|o| (q.x - o.x).hypot(q.z - o.z) < 2.5)); // nothing grows in a ruin nor under the big trees
    parts.props.extend(placed);
    parts.props.extend([p("branch", 84.0, 10.5, 1.0, 1.2), p("mine", 68.0, 34.0, 1.0, 0.0), p("mine", 70.5, 36.5, 0.9, 1.0), p("cactus", 66.0, 38.5, 1.0, 0.5), p("cactus", 101.0, 38.0, 0.9, 2.0)]);

    // the ruins: cream walls in 1 m columns, lower and lower towards the corner fallen in; white pillars at the corners left standing; the teal roof, holed, a clay dome on it
    let (mut walls, mut roofs, mut up): (Vec<Forme>, Vec<Forme>, Vec<Prop>) = (vec![], vec![], vec![]);
    for (r, ru) in all.iter().enumerate() {
        if ru.x < x0 || ru.x + ru.w > x1 || ru.z < z0 || ru.z + ru.d > z1 { continue } // only the box's
        let (rx, rz, w, d) = (ru.x, ru.z, ru.w, ru.d);
        let base = f.floor(rx + 0.5, rz + 0.5);
        let corners = [[rx, rz], [rx + w, rz], [rx + w, rz + d], [rx, rz + d]];
        let [fx, fz] = corners[ru.fallen];
        let height = |cx: f64, cz: f64| { // full far from the fall, down to nothing at it, jagged where broken
            let ff = (1f64).min((0f64).max(((cx - fx).hypot(cz - fz) / w.max(d) - 0.05) / 0.45));
            let j = hash(round(cx * 2.0) as i32 + r as i32 * 50, round(cz * 2.0) as i32);
            if ru.roof { H * (0.1 + 0.9 * ff.powf(1.3)) + if ff < 1.0 { (j - 0.5) * 0.5 } else { 0.0 } } else { H * 0.8 * (0.1 + 0.9 * ff.powf(1.3)) + (j - 0.5) * 0.8 }
        };
        for (side, at, axis_x) in [(0, rz, true), (1, rx + w - 0.5, false), (2, rz + d - 0.5, true), (3, rx, false)] {
            let n = if axis_x { w } else { d - 1.0 };
            for k in 0..n as i32 {
                let a = if axis_x { k as f64 } else { k as f64 + 0.5 };
                let (cx, cz) = if axis_x { (rx + a + 0.5, at + 0.25) } else { (at + 0.25, rz + a + 0.5) };
                let h = height(cx, cz);
                let door = side == ru.door && k == 2 && h > 2.5;
                if h < 0.25 { continue }
                let (tile, local, y0) = (if side == ru.door && a < 4.0 { 1.0 } else { 0.0 }, a % 4.0, base + if door { 2.2 } else { 0.0 });
                let uv = |x: f64, y: f64, z: f64, nx: f64, _: f64, nz: f64| if (if axis_x { nz } else { nx }).abs() > 0.5 { [(tile * 4.0 + local + (if axis_x { x - rx } else { z - rz }) - a) / 8.0, (y - base) / 4.0] } else { [(tile * 4.0 + local + 0.5) / 8.0, 0.985] };
                let [bx0, bz0, bx1, bz1] = if axis_x { [rx + a, at, rx + a + 1.0, at + 0.5] } else { [at, rz + a, at + 0.5, rz + a + 1.0] };
                walls.push(cube(bx0, y0, bz0, bx1, base + h, bz1, uv));
                parts.solids.push(Solid { x0: bx0, z0: bz0, x1: bx1, z1: bz1, y: base + h, y0: door.then_some(y0) });
            }
        }
        for (k, &[cx, cz]) in corners.iter().enumerate() { // the white pillars, standing out of the corners
            let h = height(cx, cz) + if ru.roof { 0.6 } else { 0.3 };
            let (px, pz) = (cx + if k == 1 || k == 2 { -0.25 } else { 0.25 }, cz + if k > 1 { -0.25 } else { 0.25 });
            if k == ru.fallen || h < 2.2 { continue }
            parts.blocks.push((place(px, base + h / 2.0, pz, 0.8, h, 0.8, 0.0), WHITE));
            parts.solids.push(Solid { x0: px - 0.4, z0: pz - 0.4, x1: px + 0.4, z1: pz + 0.4, y: base + h, y0: None });
        }
        for (k, [ox2, oz2]) in [[0.0, 0.0], [0.9, 0.6], [-0.7, 0.9], [1.6, -0.4]].into_iter().enumerate() { // the fallen corner's heap, in and out
            parts.props.push(Prop { name: if k == 3 { "whites" } else { "rubble" }, x: fx + (if fx > rx { 1.0 } else { -1.0 }) * ox2 * (if k % 2 != 0 { -1.0 } else { 1.0 }), y: 0.0, z: fz + (if fz > rz { 1.0 } else { -1.0 }) * oz2, s: 0.8 + k as f64 * 0.15, ry: k as f64 });
        }
        if !ru.roof { continue }
        let east = ru.fallen == 1 || ru.fallen == 2;
        let half = (w / 2.0).ceil();
        let ox = if east { rx } else { rx + w - half };
        let edge = if east { ox + half - 1.0 } else { ox }; // the roof's row of tiles towards the fall
        let mut i = ox;
        while i < ox + half {
            let mut j = rz;
            while j < rz + d {
                if !((i == edge && hash(j as i32, r as i32 + 91) < 0.5) || (i == ox + 1.0 && j == rz + 1.0)) { // broken off at its edge, a shell's hole
                    roofs.push(cube(i, base + H, j, i + 1.0, base + H + 0.25, j + 1.0, roof_uv));
                    parts.solids.push(Solid { x0: i, z0: j, x1: i + 1.0, z1: j + 1.0, y: base + H + 0.25, y0: Some(base + H) });
                }
                j += 1.0;
            }
            i += 1.0;
        }
        for t in [0.0, 1.0] { roofs.push(cube(-0.7, -0.12, -0.5, 0.7, 0.12, 0.5, roof_uv).rotate_z(if east { -0.5 } else { 0.5 }).rotate_y(t * 0.6 - 0.3).translate(edge + if east { 1.6 } else { -0.6 }, base + 0.55, rz + 1.2 + t * (d - 2.4))); } // fallen in, leaning on the floor
        up.push(Prop { name: "dome", x: ox + half / 2.0, y: base + H + 0.25, z: rz + d / 2.0, s: 0.7, ry: 0.0 });
    }
    // the tower in ruins: cream walls in 1 m columns, storeys of 4 m with their painted band and their windows, broken down towards the town's corner; teal cornices every two storeys,
    // white pillars up the corners left standing, a piece of its top floor still held on the far side, a clay dome on it; the fog takes it as if it stood nearer
    let (mut tower, mut ledges, mut pillars): (Vec<Forme>, Vec<Forme>, Vec<Forme>) = (vec![], vec![], vec![]);
    let (tx, tz, tw, th, drop) = TOWER;
    if f.inside(c.cell_at(tx + tw / 2.0, tz + tw / 2.0)) {
        let (rx, rz, w, h, d) = (tx, tz, tw, th, tw);
        let base = f.floor(rx + w / 2.0, rz + d / 2.0);
        let (fx, fz) = (rx, rz); // fallen at its north-west corner, the town's side
        let height = |cx: f64, cz: f64| { let ff = (1f64).min((cx - fx).hypot(cz - fz) / (w * 1.15)); let j = hash(round(cx * 2.0) as i32 + 700, round(cz * 2.0) as i32); h - drop * (1.0 - ff).powf(1.2) + if ff < 1.0 { (j - 0.5) * 1.6 } else { 0.0 } };
        for (at, axis_x, [ox, oz]) in [(rz, true, [0.0, -1.0]), (rx + w - 0.5, false, [1.0, 0.0]), (rz + d - 0.5, true, [0.0, 1.0]), (rx, false, [-1.0, 0.0])] {
            let n = if axis_x { w } else { d - 1.0 };
            for k in 0..n as i32 {
                let a = if axis_x { k as f64 } else { k as f64 + 0.5 };
                let (cx, cz) = if axis_x { (rx + a + 0.5, at + 0.25) } else { (at + 0.25, rz + a + 0.5) };
                let (top, local) = (base + height(cx, cz), a % 4.0);
                let uv = |x: f64, y: f64, z: f64, nx: f64, _: f64, nz: f64| if (if axis_x { nz } else { nx }).abs() > 0.5 { [(local + (if axis_x { x - rx } else { z - rz }) - a) / 8.0, (y - base) / 4.0] } else { [(local + 0.5) / 8.0, 0.985] };
                let [bx0, bz0, bx1, bz1] = if axis_x { [rx + a, at, rx + a + 1.0, at + 0.5] } else { [at, rz + a, at + 0.5, rz + a + 1.0] };
                tower.push(cube(bx0, base, bz0, bx1, top, bz1, uv));
                parts.solids.push(Solid { x0: bx0, z0: bz0, x1: bx1, z1: bz1, y: top, y0: None });
                let mut y = base + 8.0;
                while y < top - 0.6 { // a cornice, out of the wall, set by hand: each length its own height, thickness and reach
                    let j = |m: i32| hash(k * 7 + m, round(y + cx * 3.0 + cz * 5.0) as i32);
                    let (yy, t, o) = (y + (j(1) - 0.5) * 0.14, 0.3 * (0.75 + 0.55 * j(2)), 0.3 * (0.7 + 0.7 * j(3)));
                    ledges.push(cube(bx0 + (0f64).min(ox) * o - if ox != 0.0 { 0.0 } else { 0.01 }, yy, bz0 + (0f64).min(oz) * o, bx1 + (0f64).max(ox) * o, yy + t, bz1 + (0f64).max(oz) * o, roof_uv));
                    y += 8.0;
                }
            }
        }
        for (k, [cx, cz]) in [[rx, rz], [rx + w, rz], [rx + w, rz + d], [rx, rz + d]].into_iter().enumerate() { // the white pillars, up the corners left standing
            let (px, pz, ph) = (cx + if k == 1 || k == 2 { -0.25 } else { 0.25 }, cz + if k > 1 { -0.25 } else { 0.25 }, height(cx, cz) + 0.6);
            if k == 0 { continue }
            pillars.push(Forme::cuboid(0.8, ph, 0.8, 1, 1, 1).translate(px, base + ph / 2.0, pz));
            parts.solids.push(Solid { x0: px - 0.4, z0: pz - 0.4, x1: px + 0.4, z1: pz + 0.4, y: base + ph, y0: None });
        }
        let (fy, mut held) = (base + 32.0, vec![]); // the top floor, where the walls still hold it
        let mut i = rx + 0.5;
        while i < rx + w - 0.5 { let mut j = rz + 0.5; while j < rz + d - 0.5 { if height(i + 0.5, j + 0.5) - 32.0 > 0.8 { ledges.push(cube(i, fy, j, i + 1.0, fy + 0.25, j + 1.0, roof_uv)); held.push([i + 0.5, j + 0.5]); } j += 1.0; } i += 1.0; }
        if !held.is_empty() { let nh = held.len() as f64; up.push(Prop { name: "dome", x: held.iter().fold(0.0, |s, p| s + p[0]) / nh, y: fy + 0.25, z: held.iter().fold(0.0, |s, p| s + p[1]) / nh, s: 2.0, ry: 0.4 }); }
    }
    let (wall_tex, roof_tex) = (Texture::new(Rc::new(textures::wall())), Texture::new(Rc::new(textures::roof())));
    // shortcut: kit.thinFog (the fog thinned on the tower) is only marked (own_fog), as props.rs's thin_fog; carry it when monde/ draws the far landmarks' fog
    let thin = |m: Materiau| Materiau { own_fog: true, ..m };
    for (geometries, mat) in [(&tower, thin(Materiau { map: Some(wall_tex.clone()), ..paint(0xffffff) })), (&ledges, thin(Materiau { map: Some(roof_tex.clone()), ..paint(0xffffff) })), (&pillars, thin(paint(WHITE))), (&walls, Materiau { map: Some(wall_tex.clone()), ..paint(0xffffff) }), (&roofs, Materiau { map: Some(roof_tex.clone()), ..paint(0xffffff) })] {
        if geometries.is_empty() { continue }
        let o = scene.add(Objet::mesh(Rc::new(Forme::merge_geometries(geometries, false)), Rc::new(mat)));
        (o.cast, o.recv) = (true, true);
    }
    let p = |name, x, z, s, ry| Prop { name, x, y: 0.0, z, s, ry };
    parts.props.extend([p("sandbag", 91.0, -5.4, 1.0, 0.0), p("sandbag", 91.2, 3.4, 1.0, std::f64::consts::PI), p("sandbag", 81.0, 25.6, 1.0, 0.3), p("sandbag", 92.4, 36.8, 1.0, -0.2)]);
    parts.props.retain(|q| [-5.4, 3.4].iter().all(|oz| (q.x - 82.6).hypot(q.z - oz) > 1.6)); // the obelisks' plinths left bare
    parts.props.extend([p("obelisk", 82.6, -5.4, 1.0, 0.0), p("obelisk", 82.6, 3.4, 1.0, 0.0)]);
    parts.props.retain(|q| f.inside(c.cell_at(q.x, q.z)) && !rims.cut(q.x, q.z) && !(q.x > tx - 1.5 && q.x < tx + tw + 1.5 && q.z > tz - 1.5 && q.z < tz + tw + 1.5)); // the vignette's hand-laid props, only in a box that holds them; nothing at the tower's foot
    let climb = climbs(c, &mut parts, &bx, |q| ["ground", "earth"].contains(&q.ty), |q| f.top(Some(q)), 0xB07A4E, 0x6A4A30); // the side stairs, clear of what grows
    parts.props.retain(|q| climb.clear(q.x, q.z));
    for q in parts.props.iter_mut() { q.y = f.floor(q.x, q.z); }
    parts.props.extend(up); // the domes, on the roofs
    parts.props.extend(climb.props);
    std::mem::drop(rims); // it borrows f, handed back in the Desert
    Desert { parts, walls, roofs, glow, rocks, vents, fond: f }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fabrique::batir::{build, tests::{census, proche}};
    use crate::fabrique::maison::tests::compare;
    use serde_json::{json, Value};
    fn temoin() -> Value { serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/desert.json")).unwrap()).unwrap() }

    #[test]
    fn desert_comme_le_js() {
        // desert.js over the game's box, against temoins/desert.json (outils/exporter-desert.mjs): the lists, every mesh, floor and kind sampled, the vents, the ruins
        let (j, c, mut s, mut at) = (temoin(), Carte::new(), Scene::default(), Atelier::new());
        let d = desert(&mut s, &mut at, &c, -165.0, -165.0, 165.0, 165.0);
        compare(&j, &s, &d.parts);
        for e in j["samples"].as_array().unwrap() {
            let (x, z) = (e[0].as_f64().unwrap(), e[1].as_f64().unwrap());
            assert!(proche(&json!(d.floor(x, z)), &e[2]), "sol en {x} {z} : {} ≠ {}", d.floor(x, z), e[2]);
            assert_eq!(d.kind(x, z), e[3].as_str().unwrap(), "nature en {x} {z}");
        }
        let v: Vec<Value> = d.vents.iter().map(|p| json!([p[0] as f32, (p[1] + 0.04) as f32, p[2] as f32])).collect();
        assert!(proche(&json!(v), &j["vents"]), "bouches : {}", json!(v));
        assert_eq!((d.walls.len(), d.roofs.len()), (j["ruins"]["walls"].as_u64().unwrap() as usize, j["ruins"]["roofs"].as_u64().unwrap() as usize));
    }

    #[test]
    fn desert_construit_comme_le_js() {
        // kit.build of the desert's parts: every instanced mesh, against temoins/desert.json's "build"
        let (j, c, mut s, mut at) = (temoin(), Carte::new(), Scene::default(), Atelier::new());
        let d = desert(&mut s, &mut at, &c, -165.0, -165.0, 165.0, 165.0);
        let mut b = Scene::default();
        build(&mut b, &mut at, &d.parts);
        let want = j["build"].as_array().unwrap();
        for (n, (o, w)) in b.objets.iter().zip(want).enumerate() {
            let c = census(o);
            assert!(proche(&c, &w["c"]), "{n}: {c}\n≠ {}", w["c"]);
            let col = o.inst_col.as_ref().map(|v| v.concat().iter().enumerate().fold(0.0, |s, (i, v)| s + *v as f64 * ((i % 7) + 1) as f64));
            assert!(proche(&json!(col), &w["col"]), "{n} couleurs {col:?} ≠ {}", w["col"]);
            let m = &o.mats[0];
            let r3 = |v: f32| (v as f64 * 1000.0).round() / 1000.0;
            assert!(proche(&json!({ "type": m.kind, "color": m.color.map(r3), "flat": m.flat, "vcol": m.vcol, "rough": r3(m.rough), "side": m.side }), &w["mat"]), "{n} matériau ≠ {}", w["mat"]);
            assert_eq!(o.cat, w["cat"].as_str().unwrap(), "{n}");
        }
        assert_eq!(b.objets.len(), want.len());
    }
}
