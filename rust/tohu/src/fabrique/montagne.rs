// montagne.js: the mountain at the final level of detail. carte's cells, each at its level (3 m): yellow grass plateaus strewn with pale shards and olive moss,
// cliffs of ochre columns between the levels, glowing crystals set in them; the teal torrent sunk between its banks, a wooden bridge over it, its fall into the gorge,
// a beach far down in the gorge where it lands, the sea round it; the road's stairs; bulb trees in blossom, grey cube boulders, a cracked rune circle;
// the sniper tower of stacked blocks with its winding stair, and the peaks: columns of rock capped with grass, the tallest seen from the town.
// Meshes of their own go into the scene; the rest into parts, for build or the plan.
use super::batir::Atelier;
use super::carte::{hash, noise, shade, Carte, Case, STOREY, WADE, WADING};
use super::formes::Forme;
use super::kit::{edging, place, scatter, Edging, Parts, Prop, Rules, Solid};
use super::maison::WOOD;
use super::relief::{climbs, crag_tone, tones, tread, upward, Rims, DIRS};
use super::roche::{cliff_rows, cragged, cspans, MONTAGNE};
use super::scene::{flowing, lin, lin64, paint, Materiau, Objet, Scene, Texture, DOUBLE};
use super::sol::sol;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

// the torrents', the fall's and the sea's pictures (montagne.js's waterTexture, fallTexture, seaTexture), drawn in textures.rs; campagne.js takes them from here
pub use super::textures::{fall as fall_texture, sea as sea_texture, water as water_texture};

const LIP_DOWN: [u32; 3] = [0xB4A044, 0x94843A, 0x76682E];
const GRASS: u32 = 0xCDB84E; // kit.GROUND.grass
const CLIFF: [u32; 6] = [0x9A6430, 0xA86E34, 0xB47A3A, 0xC48A42, 0xCE9A4E, 0xD8AA5C];
const DEEP: u32 = 0x5A4A5E;
const STAIR: u32 = 0xB8A888;
const PLANK: u32 = 0x8A5A34;
const QUAD: [[f64; 2]; 6] = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [1.0, -1.0]];
const WATER: [&str; 3] = ["torrent", "falls", "shallow"];
const SINK: f64 = 0.9; // the torrent under its banks
const TOWER: (f64, f64, f64) = (-146.0, 56.0, 15.0); // the sniper tower (x, z, h): a 4 m core of stacked blocks, a stair 2 m wide winding twice round it in a groove of its walls, its top paved
const TOWERSTONE: [u32; 4] = [0x8A8680, 0x9A968E, 0x7E7A74, 0xA29E96];
const PEAKS: [[f64; 4]; 7] = [[-143.0, -14.0, 45.0, 7.5], [-154.0, -24.0, 20.0, 3.2], [-156.0, -46.0, 26.0, 3.6], [-131.0, -40.0, 12.0, 2.6], [-132.0, -64.0, 22.0, 4.5], [-90.0, -60.0, 16.0, 3.8], [-110.0, 77.0, 18.0, 4.0]]; // x, z, height, radius: the landmark seen from the town, the rock pillars around it and on the other outcrops, so it reads as nature
const DROP: f64 = 24.0; // the gorge: its walls DROP down under its rim, the sea SEA under the lowest rim; the fall lands OUT from its cliff, room behind it
const SEA: f64 = 14.0;
const OUT: f64 = 3.0;
const SAND: u32 = 0xF8E0A0;
const WETSAND: u32 = 0xBFA06E;
const LEDGE: u32 = 0x7A5E46;

fn hf(a: f64, b: f64) -> f64 { hash(a as i32, b as i32) } // hash on JS numbers: Math.imul truncates them
fn lerp(c: [f64; 3], d: [f64; 3], t: f64) -> [f64; 3] { [c[0] + (d[0] - c[0]) * t, c[1] + (d[1] - c[1]) * t, c[2] + (d[2] - c[2]) * t] } // Color.lerp
fn wet(c: Option<&Case>) -> bool { c.is_some_and(|c| WATER.contains(&c.ty)) }
fn low(c: Option<&Case>) -> bool { c.is_some_and(|c| c.ty == "void") }
fn road(c: Option<&Case>) -> bool { c.is_some_and(|c| matches!(c.ty, "path" | "stairs" | "passage")) }
fn stony(c: Option<&Case>) -> bool { c.is_some_and(|c| matches!(c.ty, "rockm" | "rock")) }
fn key(c: &Case) -> (usize, usize) { (c.i, c.j) }

/// the heights montagne.js's closures read: its box, the bridges' decks, the stairs' feet, the fall's feet on the beach and the sea's level
pub struct Montagne { pub parts: Parts, pub rock: Vec<usize>, x0: f64, z0: f64, x1: f64, z1: f64, deck_y: HashMap<(usize, usize), f64>, flight_foot: HashMap<(usize, usize), i32>, feet: Vec<[f64; 4]>, sea_y: f64 }
impl Montagne {
    fn inside(&self, c: Option<&Case>) -> bool { c.is_some_and(|c| c.zone == "montagne" && c.x > self.x0 && c.x < self.x1 && c.z > self.z0 && c.z < self.z1) }
    fn top(&self, c: Option<&Case>) -> f64 {
        if !self.inside(c) { return 0.0 }
        let c = c.unwrap();
        if wet(Some(c)) { c.level as f64 * STOREY - SINK - if WADE.contains(&c.ty) { WADING } else { 0.0 } } else if c.ty == "void" { c.level as f64 * STOREY - DROP } else { (if c.ty == "stairs" { self.flight_foot[&key(c)] } else { c.level }) as f64 * STOREY }
    }
    /// the beach that the fall lands on: a low hump of sand out from the cliff's foot, wavy at its edge; a pool where the water hits
    fn hump(&self, x: f64, z: f64) -> f64 {
        self.feet.iter().map(|&[fx, fz, a, b]| 1.3 * (1.0 - (x - fx - a * 3.0).hypot(z - fz - b * 3.0) / (6.5 + noise(x, z, 2.5) * 3.0))).fold(-1.0, f64::max)
            - 1.8 * self.feet.iter().map(|&[fx, fz, a, b]| 1.0 - (x - fx - a * 0.8).hypot(z - fz - b * 0.8) / 2.4).fold(0.0, f64::max)
    }
    /// the ground's height under the feet: a bridge's deck; down the gorge, the beach's sand, or the sea under it
    pub fn floor(&self, c: &Carte, x: f64, z: f64) -> f64 {
        let k = c.cell_at(x, z);
        if let Some(y) = k.and_then(|k| self.deck_y.get(&key(k))) { return *y }
        if low(k) && self.inside(k) && !self.feet.is_empty() { self.sea_y + self.hump(x, z) } else { self.top(k) }
    }
    /// the beach's height over the sea, under 0 in the water
    pub fn shore(&self, x: f64, z: f64) -> f64 { if self.feet.is_empty() { -1.0 } else { self.hump(x, z) } }
}

// a mesh as montagne.js's mesh(): its positions, an extra attribute, normals computed, shadows cast and received
fn mesh<'s>(scene: &'s mut Scene, pos: &[f64], material: Materiau, extra: impl FnOnce(&mut Forme)) -> &'s mut Objet {
    let mut g = Forme { pos: pos.chunks(3).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect(), ..Default::default() };
    extra(&mut g);
    g.compute_vertex_normals();
    let o = scene.add(Objet::mesh(Rc::new(g), Rc::new(material)));
    (o.cast, o.recv) = (true, true);
    o
}
fn rgb(v: &[f64]) -> Vec<[f32; 3]> { v.chunks(3).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect() }
fn uvs(v: &[f64]) -> Vec<[f32; 2]> { v.chunks(2).map(|p| [p[0] as f32, p[1] as f32]).collect() }

pub fn montagne(scene: &mut Scene, _at: &mut Atelier, c: &Carte, x0: f64, z0: f64, x1: f64, z1: f64) -> Montagne {
    let mut m = Montagne { parts: Parts::default(), rock: vec![], x0, z0, x1, z1, deck_y: HashMap::new(), flight_foot: HashMap::new(), feet: vec![], sea_y: 0.0 };
    let at = |i: usize, a: i32, j: usize, b: i32| c.at(i as i32 + a, j as i32 + b);
    let bx: Vec<&Case> = c.cells.iter().filter(|k| m.inside(Some(k))).collect();
    let mut parts = Parts::default();
    // the road's stairs, as the desert's: a row of stair cells per flight, down to the centre's street where the road leaves it; a stair cell lies at its flight's foot
    let mut stairs: Vec<&Case> = bx.iter().copied().filter(|k| k.ty == "stairs").collect();
    stairs.sort_by(|a, b| a.j.cmp(&b.j).then(a.i.cmp(&b.i)));
    let mut rows: Vec<Vec<&Case>> = vec![];
    for k in stairs { match rows.last_mut() { Some(row) if row.last().is_some_and(|p| p.j == k.j && p.i + 1 == k.i) => row.push(k), _ => rows.push(vec![k]) } } // shortcut: flights along x only, the west axis road; the north and south ones run along z
    struct Flight<'c> { row: Vec<&'c Case>, lo: i32, hi: i32, up: f64 }
    let flights: Vec<Flight> = rows.into_iter().map(|row| {
        let (f, l) = (row[0], row[row.len() - 1]);
        let mut run: Vec<&Case> = vec![];
        for n in std::iter::once(at(f.i, -1, f.j, 0)).chain(row.iter().map(|&k| Some(k))).chain(std::iter::once(at(l.i, 1, l.j, 0))).flatten() { if row.iter().any(|k| std::ptr::eq(*k, n)) || n.zone == "centre" { run.push(n) } }
        let (lo, hi) = (run.iter().map(|k| k.level).min().unwrap(), run.iter().map(|k| k.level).max().unwrap());
        let up = if run.iter().find(|k| k.level == hi).unwrap().x > run.iter().find(|k| k.level == lo).unwrap().x { 1.0 } else { -1.0 };
        Flight { row, lo, hi, up }
    }).collect();
    for f in &flights { for k in &f.row { m.flight_foot.insert(key(k), f.lo); } }
    // the bridges, a deck per span at its lowest bank
    let mut spans: Vec<Vec<&Case>> = vec![];
    for &k in &bx {
        if k.ty != "bridge" || m.deck_y.contains_key(&key(k)) { continue }
        let mut run = vec![k];
        let mut q = 0;
        while q < run.len() {
            let b = run[q];
            for [a, e] in DIRS { if let Some(n) = at(b.i, a, b.j, e).filter(|n| m.inside(Some(n)) && n.ty == "bridge") { if !run.iter().any(|r| std::ptr::eq(*r, n)) { run.push(n) } } }
            q += 1;
        }
        let y = run.iter().map(|n| n.level).min().unwrap() as f64 * STOREY;
        for n in &run { m.deck_y.insert(key(n), y); }
        spans.push(run);
    }
    let top = |k: Option<&Case>| m.top(k);
    let inside = |k: Option<&Case>| m.inside(k);
    let rect = |out: &mut Vec<f64>, xa: f64, za: f64, xb: f64, zb: f64, y: f64, uvs: Option<&mut Vec<f64>>| {
        let pts = [[xa, za], [xa, zb], [xb, zb], [xa, za], [xb, zb], [xb, za]];
        for [x, z] in pts { out.extend([x, y, z]); }
        if let Some(u) = uvs { for [x, z] in pts { u.extend([x / 6.0, z / 6.0]); } }
    };

    // the ground: a quad per cell at its level, drawn by the kit's shader; the kinds' edges made wavy
    let kind = |x: f64, z: f64| { let k = c.cell_at(x + (noise(x, z, 3.0) - 0.5) * 2.4, z + (noise(z + 40.0, x, 3.0) - 0.5) * 2.4); if road(k) || stony(k) { "path" } else { c.spill(x, z).unwrap_or("grass") } };
    let (mut ground, mut cliff, mut colours, mut hang): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<Prop>) = (vec![], vec![], vec![], vec![]);
    let mut water: Vec<(&str, Vec<f64>, Vec<f64>)> = vec![]; // per flow, in the order the JS's object meets them: positions, uvs
    fn flow<'w>(water: &'w mut Vec<(&'static str, Vec<f64>, Vec<f64>)>, k: &'static str) -> &'w mut (&'static str, Vec<f64>, Vec<f64>) {
        let i = water.iter().position(|w| w.0 == k).unwrap_or_else(|| { water.push((k, vec![], vec![])); water.len() - 1 });
        &mut water[i]
    }
    let flow_of = |k: &Case| if k.ty == "falls" || k.ty == "bridge" { "torrent" } else { k.ty };
    let lip = tones(GRASS, LIP_DOWN);
    let mut rock_at = vec![]; // the meshes userData.rock marks
    {
        let mut rims = Rims::new(c, inside, |k: &Case| top(Some(k)), |_, _| unreachable!("cut is asked of the rims laid once the beach is"), 1.0); // the rims rounded, a lip of grass rolled over them (user's reference, 2026-11-30)
        for &k in &bx { if !wet(Some(k)) && !low(Some(k)) && k.ty != "bridge" { let t = top(Some(k)); for [dx, dz] in QUAD { ground.extend(rims.shift(k.x + dx, t, k.z + dz, t)); } } }
        // the cliffs: a wall wherever a cell stands over its neighbour, in kit.crag ochre rock (ledges, buttresses, cracks), lighter up top; down the gorge in rows of 3 m, darker deeper; yellow crystals set in the high walls
        for &k in &bx {
            for (d, [a, b]) in DIRS.into_iter().enumerate() {
                let n = at(k.i, a, k.j, b);
                let (y1, y0) = (top(Some(k)), top(n));
                if y1 - y0 < 0.05 || (low(Some(k)) && low(n)) || (wet(Some(k)) && wet(n)) || k.ty == "bridge" { continue }
                let (af, bf) = (a as f64, b as f64);
                let (ex, ez, px, pz, s, gap) = (k.x + af, k.z + bf, -b, a, k.i as i32 * 4 + d as i32 + k.j as i32 * 7919, low(n));
                let (pxf, pzf) = (px as f64, pz as f64);
                let turf = k.ty == "ground" && n.is_none_or(|n| n.ty != "stairs");
                let l = if turf { 0.55f64.min((y1 - y0) * 0.45) } else { 0.0 };
                let mut ys = cliff_rows(y0, y1, l);
                let last = ys.len() - 1;
                ys[last] -= l * 0.8; // the rock tucked under the lip
                let tame = if n.is_some_and(|n| n.ty == "stairs") { 0.0 } else { 1.0 };
                let st = |e: i32| { let mm = at(k.i, px * e, k.j, pz * e); let mn = mm.and_then(|mm| at(mm.i, a, mm.j, b)); mn.is_some() && (top(mm) - y1).abs() < 0.05 && (top(mn) - top(n)).abs() < 0.05 };
                let ends = [st(-1), st(1)];
                let v = |u: f64, r: usize| -> [f64; 3] { // kit.crag's rock, none at a corner where the wall turns, nor into the steps; the corners rounded
                    let w = u * 2.0 - 1.0;
                    let (x, z) = (ex + pxf * w, ez + pzf * w);
                    let o = if (u == 0.0 && !ends[0]) || (u == 1.0 && !ends[1]) { 0.0 } else { cragged(x, ys[r], z, af, bf, y1, &MONTAGNE) * tame };
                    let p = rims.shift(x, ys[r], z, y1);
                    [p[0] + af * o, p[1], p[2] + bf * o]
                };
                for r in 0..ys.len() - 1 { for [u0, u1] in cspans() {
                    let q = [v(u0, r), v(u1, r), v(u1, r + 1), v(u0, r + 1)];
                    let mut col = lin64(CLIFF[(hf(s as f64 + r as f64, u0 * 2.0 + 5.0) * 3.0).floor() as usize + if r == ys.len() - 2 { 3 } else { 0 }]);
                    if gap { col = lerp(col, lin64(DEEP), (1f64).min((y1 - ys[r + 1]) / 14.0)); }
                    let col = crag_tone(col, &q, af, bf, &MONTAGNE);
                    for mm in [0, 2, 1, 0, 3, 2] { cliff.extend(q[mm]); colours.extend(col); }
                } }
                let rim = |u: f64| { let mut q = v(u, last); q[1] = y1; q };
                if !wet(Some(k)) { for [u0, u1] in cspans() { upward(&mut ground, [ex, y1, ez], rim(u0), rim(u1)); } } // the rock's top, ground over it
                if l != 0.0 { let tab: Vec<(f64, [f64; 3])> = super::roche::COLS.iter().map(|&u| (u, rim(u))).collect(); rims.roll(|u| tab.iter().find(|t| t.0 == u).unwrap().1, ex, ez, af, bf, pxf, pzf, y1, l, &lip); }
                let (lo, hi, lz, hz) = ((ex - pxf - af).min(ex + pxf), (ex - pxf - af).max(ex + pxf), (ez - pzf - bf).min(ez + pzf), (ez - pzf - bf).max(ez + pzf)); // a metre in under this cell, at the lower side's height: no slot at a rounded corner's foot
                if inside(n) && wet(n) { let nn = n.unwrap(); let w = flow(&mut water, flow_of(nn)); rect(&mut w.1, lo, lz, hi, hz, nn.level as f64 * STOREY - SINK, Some(&mut w.2)); }
                else if inside(n) && !low(n) && n.is_some_and(|n| n.ty != "bridge" && n.ty != "stairs") { rect(&mut ground, lo, lz, hi, hz, y0, None); }
                if y1 - y0 > 2.0 && !road(n) && hash(s, 9) < 0.14 { hang.push(Prop { name: "crystal", x: ex + af * 0.25 + pxf * (hash(s, 10) - 0.5) * 1.2, y: y1 - 1.0 - hash(s, 11) * 4f64.min(y1 - y0 - 1.5), z: ez + bf * 0.25 + pzf * (hash(s, 10) - 0.5) * 1.2, s: 0.8 + hash(s, 12) * 0.6, ry: (-af).atan2(-bf) }); } // its outside, -z, out of the wall
            }
        }
        mesh(scene, &ground, Materiau { flat: false, sol: Some(Rc::new(sol(kind, x0 - 1.0, z0 - 1.0, x1 + 1.0, z1 + 1.0, 4.0))), ..paint(0xffffff) }, |_| {}); // kit.groundMaterial
        mesh(scene, &cliff, Materiau { vcol: true, ..paint(0xffffff) }, |g| g.col = rgb(&colours));
        rock_at.push(scene.objets.len() - 1); // smoothWorld rounds it and blends its colours
        rims.lips(scene, |_| {});
    }

    // the torrent: teal water, flecked with foam, a step of water down between two of its levels; where it meets the gorge, a fall down to the beach, foam on its lip and at its foot
    let (mut fall, mut fall_uv, mut feet) = (vec![], vec![], vec![]);
    let sea_y = bx.iter().filter(|k| low(Some(k))).map(|k| k.level).min().map_or(f64::INFINITY, |l| l as f64) * STOREY - SEA;
    let flows = |k: &str| if k == "torrent" { [-0.5, 0.0] } else { [-0.15, 0.0] }; // uv a second, 6 m to one: the torrent east to its fall at 3 m/s, the brook east down its levels
    for &k in &bx { if wet(Some(k)) || k.ty == "bridge" { let w = flow(&mut water, flow_of(k)); for [dx, dz] in QUAD { w.1.extend([k.x + dx, k.level as f64 * STOREY - SINK, k.z + dz]); w.2.extend([(k.x + dx) / 6.0, (k.z + dz) / 6.0]); } } }
    for &k in &bx {
        if !wet(Some(k)) { continue }
        for (d, [a, b]) in DIRS.into_iter().enumerate() {
            let n = at(k.i, a, k.j, b);
            let (af, bf) = (a as f64, b as f64);
            let (y1, ex, ez, px, pz) = (k.level as f64 * STOREY - SINK, k.x + af, k.z + bf, -bf, af);
            if low(n) {
                let q = [[ex - px + af * OUT, sea_y - 2.0, ez - pz + bf * OUT], [ex + px + af * OUT, sea_y - 2.0, ez + pz + bf * OUT], [ex + px, y1, ez + pz], [ex - px, y1, ez - pz]]; // leaning out as it falls
                for mm in [0, 2, 1, 0, 3, 2] { fall.extend([q[mm][0] + af * 0.15, q[mm][1], q[mm][2] + bf * 0.15]); fall_uv.extend([(q[mm][0] + q[mm][2]) / 4.0, q[mm][1] / 12.0]); }
                for f in 0..3 {
                    let ff = (f - 1) as f64;
                    hang.push(Prop { name: "foam", x: ex + px * ff * 0.7, y: y1 - 0.1, z: ez + pz * ff * 0.7, s: 0.8 + hash(k.i as i32 + f, d as i32) * 0.5, ry: f as f64 });
                    hang.push(Prop { name: "foam", x: ex + af * (OUT + 0.6) + px * ff * 0.8, y: sea_y, z: ez + bf * (OUT + 0.6) + pz * ff * 0.8, s: 1.2 + hash(k.j as i32 + f, d as i32) * 0.6, ry: f as f64 });
                }
                feet.push([ex + af * (OUT - 0.8), ez + bf * (OUT - 0.8), af, bf]);
            } else if let Some(n) = n.filter(|n| wet(Some(n)) && n.level < k.level) {
                let y0 = n.level as f64 * STOREY - SINK;
                let q = [[ex - px, y0, ez - pz], [ex + px, y0, ez + pz], [ex + px, y1, ez + pz], [ex - px, y1, ez - pz]];
                for mm in [0, 2, 1, 0, 3, 2] { fall.extend(q[mm]); fall_uv.extend([(q[mm][0] + q[mm][2]) / 4.0, q[mm][1] / 12.0]); }
            }
        }
    }
    (m.feet, m.sea_y) = (feet, sea_y);
    let (top, inside) = (|k: Option<&Case>| m.top(k), |k: Option<&Case>| m.inside(k)); // again, over the beach now laid
    let water_tex = Texture::new(Rc::new(water_texture())); // shortcut: drawn once per call, not shared with campagne's as the JS's module-level texture is (monde.bin then holds its picture twice); share it through Atelier when the world is exported from Rust
    for (k, pos, uv) in &water { let [du, dv] = flows(k); mesh(scene, pos, Materiau { map: Some(flowing(&water_tex, du, dv)), rough: 0.35, flat: false, ..paint(0xffffff) }, |g| g.uv = uvs(uv)).cast = false; }
    if !fall.is_empty() { mesh(scene, &fall, Materiau { map: Some(flowing(&Texture::new(Rc::new(fall_texture())), 0.0, 0.7)), emissive: lin(0x335a58), rough: 0.3, side: DOUBLE, ..paint(0xffffff) }, |g| g.uv = uvs(&fall_uv)).cast = false; }
    // shortcut: kit.spray (white motes thrown up at the fall's foot, a THREE.Points with its own shader, animated by kit.ticks) not built: scene.rs has no points; add it with the water's effects in monde/
    let (mut sea, mut sea_uv) = (vec![], vec![]); // the sea, deep in the gorge: falling in is the end
    for &k in &bx { if low(Some(k)) { for [dx, dz] in QUAD { sea.extend([k.x + dx * 1.02, sea_y, k.z + dz * 1.02]); sea_uv.extend([(k.x + dx) / 24.0, (k.z + dz) / 24.0]); } } }
    if !sea.is_empty() { mesh(scene, &sea, Materiau { map: Some(flowing(&Texture::new(Rc::new(sea_texture())), 0.004, 0.006)), rough: 0.25, flat: false, ..paint(0xffffff) }, |g| g.uv = uvs(&sea_uv)).cast = false; }
    // the beach the fall lands on: a low hump of sand out from the cliff's foot, wavy at its edge, wet where the sea laps it; a pool of foam where the water hits
    let hump = |x: f64, z: f64| m.hump(x, z);
    let (mut sand, mut sand_colours, ss) = (vec![], vec![], 4);
    let has_feet = !m.feet.is_empty();
    for &k in &bx {
        if !(low(Some(k)) && has_feet) { continue }
        for i in 0..ss { for j in 0..ss {
            let q = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]].map(|[u, w]| { let (x, z) = (k.x - 1.0 + (u as f64 * 2.0) / ss as f64, k.z - 1.0 + (w as f64 * 2.0) / ss as f64); [x, sea_y + hump(x, z), z] });
            if q.iter().all(|p| p[1] < sea_y - 0.2) { continue }
            for mm in [0, 2, 1, 0, 3, 2] { sand.extend(q[mm]); sand_colours.extend(lerp(lin64(WETSAND), lin64(SAND), ((q[mm][1] - sea_y) / 0.5).min(1.0).max(0.0))); }
        } }
    }
    if !sand.is_empty() { mesh(scene, &sand, Materiau { vcol: true, emissive: lin(0x5a4626), ..paint(0xffffff) }, |g| g.col = rgb(&sand_colours)); }

    // the secrets of the gorge: a ledge of rock steps hewn down its walls, from the south rim round to the beach; behind the fall, a grotto, crystals glowing in it
    let edge = |k: &Case| [-1, 0, 1].iter().any(|&a| [-1, 0, 1].iter().any(|&b| !low(at(k.i, a, k.j, b))));
    let mut step = c.cell_at(-76.0, 48.0).unwrap(); // shortcut: its start picked by hand on the gorge's south rim, the wall kept on the right; move it if the gorge moves
    let mut d = [1, 0];
    let mut ledge: Vec<&Case> = vec![];
    while has_feet && inside(Some(step)) && low(Some(step)) && edge(step) && hump(step.x, step.z) < 0.3 {
        ledge.push(step);
        let t = [[-d[1], d[0]], d, [d[1], -d[0]]].into_iter().find(|&[a, b]| at(step.i, a, step.j, b).is_some_and(|n| inside(Some(n)) && low(Some(n)) && edge(n) && !ledge.iter().any(|l| std::ptr::eq(*l, n))));
        let Some(t) = t else { break };
        d = t;
        step = at(step.i, t[0], step.j, t[1]).unwrap();
    }
    let rim_y = top(c.cell_at(-76.0, 50.0));
    let rise = (rim_y - sea_y - 0.3f64.max(hump(step.x, step.z))) / (ledge.len() + 1) as f64;
    for (n, k) in ledge.iter().enumerate() { // overlapping: no seam between two steps
        let y = rim_y - rise * (n + 1) as f64;
        parts.blocks.push((place(k.x, (y + sea_y - 2.0) / 2.0, k.z, 2.0, y - sea_y + 2.0, 2.0, 0.0), shade(LEDGE, (hash(k.i as i32, k.j as i32 + 9) - 0.5) * 0.12)));
        parts.solids.push(Solid { x0: k.x - 1.01, z0: k.z - 1.01, x1: k.x + 1.01, z1: k.z + 1.01, y, y0: None });
    }
    let falls: Vec<&Case> = bx.iter().copied().filter(|k| k.ty == "falls" && low(at(k.i, 1, k.j, 0))).collect(); // the fall pours east into the gorge
    if !falls.is_empty() {
        let (wx, gy) = (falls[0].x + 1.0, sea_y + 0.9);
        let (za, zb) = (falls.iter().map(|k| k.z).fold(f64::INFINITY, f64::min) - 3.0, falls.iter().map(|k| k.z).fold(f64::NEG_INFINITY, f64::max) + 3.0);
        parts.blocks.push((place(wx + 1.2, (gy + sea_y - 2.0) / 2.0, (za + zb) / 2.0, 2.4, gy - sea_y + 2.0, zb - za, 0.0), shade(LEDGE, 0.0))); // its floor, its roof under the fall
        parts.blocks.push((place(wx + 1.1, gy + 3.6, (za + zb) / 2.0, 2.2, 1.0, zb - za + 1.0, 0.0), shade(LEDGE, -0.08)));
        for z in [za + 0.5, zb - 0.5] { // a pillar at each mouth's outer corner, the way in along the wall
            parts.blocks.push((place(wx + 2.0, gy + 1.55, z, 0.8, 3.1, 0.8, 0.0), shade(LEDGE, -0.04)));
            parts.solids.push(Solid { x0: wx + 1.6, z0: z - 0.4, x1: wx + 2.4, z1: z + 0.4, y: gy + 3.1, y0: None });
        }
        parts.solids.push(Solid { x0: wx, z0: za, x1: wx + 2.4, z1: zb, y: gy, y0: None });
        parts.solids.push(Solid { x0: wx, z0: za, x1: wx + 2.2, z1: zb, y: gy + 4.1, y0: Some(gy + 3.1) });
        for k in 0..4 { hang.push(Prop { name: "crystal", x: wx + 0.2, y: gy + 0.6 + hash(k, 77) * 1.6, z: za + 2.0 + k as f64 * ((zb - za - 4.0) / 3.0), s: 1.1 + hash(k, 78) * 0.5, ry: -PI / 2.0 }); } // set in the back wall, out of it east
    }

    // the bridge over the torrent: a deck of planks at its banks' level, rope rails on posts along the water
    for sp in &spans { for &k in sp {
        let deck = m.deck_y[&key(k)];
        let (ki, kj) = (k.i as i32, k.j as i32);
        tread(&mut parts.blocks, k.x, deck - 0.4, deck, k.z, 2.0, 2.0, sp.iter().all(|e| e.i == k.i), PLANK, ki * 53 + kj, Some(5 + (hash(ki, kj + 7) * 3.0).floor() as i32)); // boards across the way, laid by hand
        parts.solids.push(Solid { x0: k.x - 1.0, z0: k.z - 1.0, x1: k.x + 1.0, z1: k.z + 1.0, y: deck, y0: None });
        for (d, [a, b]) in DIRS.into_iter().enumerate() {
            if !wet(at(k.i, a, k.j, b)) { continue }
            let (af, bf) = (a as f64, b as f64);
            let (ex, ez, px, pz) = (k.x + af, k.z + bf, -bf, af);
            edging(&mut parts.stones, [ex - px, ez - pz], [ex + px, ez + pz], Edging { y: deck, h: 0.9, w: 0.14, out: [-af * 0.1, -bf * 0.1], colour: WOOD, seed: ki * 31 + d as i32 });
        }
    } }

    // the road's stairs: a flight of pale stone steps per row of stair cells
    for Flight { row, lo, hi, up } in &flights {
        let (xa, len, n) = (row.iter().map(|k| k.x).fold(f64::INFINITY, f64::min) - 1.0, row.len() as f64 * 2.0, (hi - lo) * 8);
        let (d, z, (lo, hi)) = (len / n as f64, row[0].z, (*lo as f64, *hi as f64));
        parts.keep.push(if *up > 0.0 { [xa - 3.0, z - 1.0, xa, z + 1.0] } else { [xa + len, z - 1.0, xa + len + 3.0, z + 1.0] }); // its foot clear
        for k in 0..n {
            let x = if *up > 0.0 { xa + (k as f64 + 0.5) * d } else { xa + len - (k as f64 + 0.5) * d };
            let y = lo * STOREY + ((k + 1) as f64 * (hi - lo) * STOREY) / n as f64;
            tread(&mut parts.blocks, x, lo * STOREY, y, z, d + 0.02, 2.0, true, STAIR, k * 131 + row[0].j as i32, None);
            parts.solids.push(Solid { x0: if *up > 0.0 { x - d / 2.0 } else { xa }, z0: z - 1.01, x1: if *up > 0.0 { xa + len } else { x + d / 2.0 }, z1: z + 1.01, y, y0: None });
        }
    }

    // the sniper tower: the stair's steps a 2 m block each round the core, the first turn on piles of blocks, the second on the mass over it; blocks of all sizes, not quite in line
    let block = |stones: &mut Vec<_>, x: f64, y0: f64, y1: f64, z: f64, sx: f64, sz: f64, seed: i32| {
        let (mut y, mut k) = (y0, 0);
        while y < y1 - 0.05 {
            let t = (y1 - y).min(0.7 + hash(seed, k) * 0.6);
            let last = if y + t > y1 - 0.4 { y1 } else { y + t };
            stones.push((place(x + (hash(seed, k + 50) - 0.5) * 0.25, (y + last) / 2.0, z + (hash(seed, k + 60) - 0.5) * 0.25, sx * (0.9 + hash(seed, k + 70) * 0.15), last - y + 0.06, sz * (0.9 + hash(seed, k + 80) * 0.15), (hash(seed, k + 90) - 0.5) * 0.2), TOWERSTONE[(hash(seed, k + 99) * 4.0).floor() as usize]));
            y = last; k += 1;
        }
    };
    if inside(c.cell_at(TOWER.0, TOWER.1)) {
        let (x, z, h) = TOWER;
        let y0 = m.floor(c, x, z);
        let tp = y0 + h;
        const RING: [[i32; 2]; 12] = [[3, 0], [3, 1], [3, 2], [3, 3], [2, 3], [1, 3], [0, 3], [0, 2], [0, 1], [0, 0], [1, 0], [2, 0]]; // the stair's foot to the north-east, its arrival north of the core
        parts.blocks.push((place(x, (y0 + tp) / 2.0, z, 3.8, h, 3.8, 0.0), TOWERSTONE[2])); // the core's heart, behind its facing
        for (k, [a, b]) in DIRS.into_iter().enumerate() { // the core's facing: courses of blocks of all lengths, each jutting its own way
            let (k, af, bf) = (k as i32, a as f64, b as f64);
            let (px, pz) = (-bf, af);
            let (mut y, mut r) = (y0, 0);
            while y < tp - 0.05 {
                let t = (tp - y).min(0.6 + hash(r, k + 7) * 0.7);
                let (mut u, mut q) = (-2.0 + hash(r, k) * 0.6 - 0.6, 0);
                while u < 2.0 {
                    let (l, o) = ((2.0 - u).min(0.8 + hash(r * 9 + q, k) * 1.1), 1.95 + hash(r + q, k + 20) * 0.2);
                    if l > 0.2 { parts.stones.push((place(x + af * o + px * (u + l / 2.0), y + t / 2.0, z + bf * o + pz * (u + l / 2.0), if a != 0 { 0.5 } else { l }, t + 0.05, if a != 0 { l } else { 0.5 }, (hash(r, q + k) - 0.5) * 0.12), TOWERSTONE[(hash(q, r + k) * 4.0).floor() as usize])); }
                    u += l; q += 1;
                }
                y += t; r += 1;
            }
        }
        for (cc, [u, v]) in RING.into_iter().enumerate() { for turn in [0, 1] { // each cell of the ring twice, 7.5 m apart
            let i = turn * 12 + cc as i32;
            let (y, bx, bz) = (y0 + ((i + 1) as f64 * h) / 24.0, x - 3.0 + 2.0 * u as f64, z - 3.0 + 2.0 * v as f64);
            let under = if turn != 0 { y - h / 2.0 + 2.4 } else { y0 }; // the second turn on a mass that leaves 2.4 m over the first: the stair a groove winding up the walls
            block(&mut parts.stones, bx, under, y, bz, 2.0, 2.0, i + 400);
            parts.solids.push(Solid { x0: bx - 1.01, z0: bz - 1.01, x1: bx + 1.01, z1: bz + 1.01, y, y0: (turn != 0).then_some(under) }); // overlapping: no gap to fall in between two steps
        } }
        for [px, pz, w, d] in [[-2.0, -2.0, 4.0, 4.0]] { parts.blocks.push((place(x + px + w / 2.0, tp - 0.1, z + pz + d / 2.0, w + 0.1, 0.2, d + 0.1, 0.0), 0xA8A49C)); } // the top's paving
        parts.solids.push(Solid { x0: x - 2.0, z0: z - 2.0, x1: x + 2.0, z1: z + 2.0, y: tp, y0: None });
        let sign = |v: f64| if v > 0.0 { 1.0 } else if v < 0.0 { -1.0 } else { 0.0 }; // Math.sign
        for [ax, az, bx, bz] in [[-2.0, -2.0, 0.0, -2.0], [2.0, -2.0, 2.0, 2.0], [2.0, 2.0, -2.0, 2.0], [-2.0, 2.0, -2.0, -2.0]] { // the parapet, open where the stair comes up
            edging(&mut parts.stones, [x + ax, z + az], [x + bx, z + bz], Edging { y: tp, h: 0.8, w: 0.5, out: [sign(ax + bx) * -0.25, sign(az + bz) * -0.25], colour: 0x9A968E, seed: (ax * 7.0 + az) as i32 });
            parts.solids.push(Solid { x0: x + ax.min(bx) - 0.25, z0: z + az.min(bz) - 0.25, x1: x + ax.max(bx) + 0.25, z1: z + az.max(bz) + 0.25, y: tp + 0.8, y0: None }); // low enough to shoot over
        }
    }

    // the peaks: columns of ochre rock in strata, leaning a little, their tops capped with grass, moss spilling over the edge, a bulb tree or two; the tallest the mountain's landmark
    #[derive(Default)]
    struct Rock { peak: Vec<f64>, peak_colours: Vec<f64>, caps: Vec<f64>, cap_colours: Vec<f64> }
    let mut rock = [Rock::default(), Rock::default()]; // the landmark apart: the fog takes it as if it stood nearer
    let mut tops: Vec<[f64; 5]> = vec![];
    for (n, &[px, pz, h, r]) in PEAKS.iter().enumerate() {
        if !inside(c.cell_at(px, pz)) { continue }
        let Rock { peak, peak_colours, caps, cap_colours } = &mut rock[if n != 0 { 0 } else { 1 }];
        let n = n as i32;
        let (base, rings, lean, mm) = (m.floor(c, px, pz) - 1.0, (h / 3.0).ceil() as usize, hash(n, 1) * 6.28, 9usize);
        let mut ring: Vec<Vec<[f64; 3]>> = vec![];
        for k in 0..=rings {
            let (t, ki) = (k as f64 / rings as f64, k as i32);
            let cx = px + lean.cos() * t * t * h * 0.08 + (noise((n * 7) as f64, k as f64, 2.0) - 0.5) * r * 0.3;
            let cz = pz + lean.sin() * t * t * h * 0.08 + (noise(k as f64, (n * 7) as f64, 2.0) - 0.5) * r * 0.3;
            let rad = r * (1.0 - 0.3 * t + 0.25 * t.powf(8.0)) * (0.85 + hash(n, ki + 9) * 0.3) * [1.55, 1.15].get(k).copied().unwrap_or(1.0); // the foot flares into the ledge, or the smoothing rounds it to an egg standing on its tip
            ring.push((0..mm).map(|m| {
                let mi = m as i32;
                let (a, rr) = (((m as f64 + (hash(n, mi) - 0.5) * 0.5) / mm as f64) * 6.283, rad * (0.8 + hash(n * 31 + mi, ki) * 0.35));
                [cx + a.cos() * rr, base + t * h + if k != 0 && k < rings { (hash(mi, ki + n) - 0.5) * 0.8 } else { 0.0 }, cz + a.sin() * rr]
            }).collect());
        }
        for k in 0..rings { for m in 0..mm {
            let (ki, mi) = (k as i32, m as i32);
            let q = [ring[k][m], ring[k][(m + 1) % mm], ring[k + 1][(m + 1) % mm], ring[k + 1][m]];
            let col = lerp(lin64(CLIFF[(hash(n * 13 + ki, mi % 3) * 3.0).floor() as usize + if k as f64 > rings as f64 - 3.0 { 2 } else if k % 3 == 2 { 1 } else { 0 }]), lin64(DEEP), (0f64).max(0.35 - k as f64 / rings as f64));
            for v in [0, 2, 1, 0, 3, 2] { peak.extend(q[v]); peak_colours.extend(col); }
            if k > 1 && k + 1 < rings && hash(n * 5 + ki, mi + 3) < 0.07 { let [ax, ay, az] = q[0]; hang.push(Prop { name: "crystal", x: ax, y: ay, z: az, s: 0.9 + hash(ki, mi) * 0.6, ry: (-(ax - px)).atan2(-(az - pz)) }); } // a yellow crystal set in the wall
        } }
        let last = &ring[rings];
        let ctr = last.iter().fold([0.0; 3], |s, p| [s[0] + p[0] / mm as f64, s[1] + p[1] / mm as f64, s[2] + p[2] / mm as f64]);
        let lip: Vec<[f64; 3]> = last.iter().map(|&[x, y, z]| [ctr[0] + (x - ctr[0]) * 1.15, y - 1.2, ctr[2] + (z - ctr[2]) * 1.15]).collect();
        let (grass, moss) = (lin64(0xC8B44A), lin64(0x6E7E2C));
        for m in 0..mm { // the cap: a fan of grass, a skirt of moss over the rim
            let (a, b, la, lb, hub) = (last[m], last[(m + 1) % mm], lip[m], lip[(m + 1) % mm], [ctr[0], ctr[1] + 0.4, ctr[2]]);
            for p in [hub, b, a] { caps.extend(p); cap_colours.extend(grass); }
            for p in [a, b, lb, a, lb, la] { caps.extend(p); cap_colours.extend(moss); }
        }
        tops.push([ctr[0], ctr[1], ctr[2], h, r]);
        parts.solids.push(Solid { x0: px - r * 0.7, z0: pz - r * 0.7, x1: px + r * 0.7, z1: pz + r * 0.7, y: base + h, y0: None });
    }
    for Rock { peak, peak_colours, caps, cap_colours } in &rock { // no thinFog on the landmark (user 02/12): from the room's flying camera its foot sank in the fog and the clear column floated
        if peak.is_empty() { continue }
        mesh(scene, peak, Materiau { vcol: true, ..paint(0xffffff) }, |g| g.col = rgb(peak_colours));
        rock_at.push(scene.objets.len() - 1); // smoothWorld rounds it and blends its colours
        mesh(scene, caps, Materiau { vcol: true, side: DOUBLE, ..paint(0xffffff) }, |g| g.col = rgb(cap_colours));
        rock_at.push(scene.objets.len() - 1);
    }
    for (n, &[cx, cy, cz, h, r]) in tops.iter().enumerate() {
        let n = n as i32;
        for k in 0..(if h > 30.0 { 3 } else { 1 + n % 2 }) {
            hang.push(Prop { name: "bulbtree", x: cx + (hash(n, k + 30) - 0.5) * r * 0.9, y: cy + 0.2, z: cz + (hash(k + 30, n) - 0.5) * r * 0.9, s: 1.0 + hash(n, k) * 0.5, ry: hash(k, n) * 6.0 });
            hang.push(Prop { name: "moss", x: cx + (hash(n, k + 40) - 0.5) * r, y: cy + 0.2, z: cz + (hash(k + 40, n) - 0.5) * r, s: 1.4, ry: k as f64 });
        }
    }

    // the props: on the grass, dry tufts, moss, white pebbles, grey cube boulders, bulb trees, leaf crystals; pebbles on the path; a rune circle and a few trees laid by hand
    let soil = |x: f64, z: f64| { let k = c.cell_at(x, z); if !inside(k) || wet(k) || low(k) || ["bridge", "ridge", "rampart", "passage"].contains(&k.unwrap().ty) { "" } else if road(k) { "path" } else if stony(k) { "stone" } else { "grass" } }; // "": the JS's null, no rule
    let rules: Rules = &[
        ("grass", &[("dry", 0.05, 0.0), ("moss", 0.03, 0.0), ("whites", 0.006, 0.0), ("pebble", 0.006, 0.0), ("boulder", 0.003, 1.4), ("bulbtree", 0.0025, 2.2), ("leafcrystal", 0.002, 1.0)]),
        ("path", &[("pebble", 0.01, 0.0), ("dry", 0.004, 0.0)]),
        ("stone", &[("boulder", 0.012, 1.2), ("pebble", 0.03, 0.0), ("moss", 0.02, 0.0), ("dry", 0.02, 0.0), ("leafcrystal", 0.0015, 0.8)]),
    ];
    scatter(&mut parts.props, soil, rules, x0, z0, x1, z1, 0.5);
    let placed: [(&str, f64, f64, f64, f64); 7] = [("rune", -104.0, 12.0, 1.0, 0.3), ("bulbtree", -96.0, 44.0, 1.1, 0.5), ("bulbtree", -80.0, 8.0, 1.0, 2.0), ("bulbtree", -66.0, 16.0, 0.9, 4.0), ("boulder", -98.0, 22.0, 1.4, 0.4), ("boulder", -96.5, 23.5, 0.9, 1.2), ("leafcrystal", -101.0, 9.0, 1.2, 0.0)];
    parts.props.retain(|p| !placed.iter().any(|q| (p.x - q.1).hypot(p.z - q.2) < if q.0 == "rune" { 3.0 } else { 2.0 })); // nothing grows in the circle
    parts.props.extend(placed.iter().map(|&(name, x, z, s, ry)| Prop { name, x, y: 0.0, z, s, ry }));
    {
        let rims = Rims::new(c, inside, |k: &Case| top(Some(k)), |x, z| m.floor(c, x, z), 1.0); // the same rims again, now that the beach is laid: their corners as the cliffs' were
        parts.props.retain(|p| inside(c.cell_at(p.x, p.z)) && !rims.cut(p.x, p.z) && (p.x - TOWER.0).abs().max((p.z - TOWER.1).abs()) > 5.0 && !PEAKS.iter().any(|&[px, pz, _, r]| (p.x - px).hypot(p.z - pz) < r * 1.1)); // nothing grows in the tower nor in a peak
    }
    let climb = climbs(c, &mut parts, &bx, |k| ["ground", "rockm"].contains(&k.ty), |k| top(Some(k)), 0x7A6038, 0x5A3E2A); // the side stairs, clear of what grows
    parts.props.retain(|p| climb.clear(p.x, p.z));
    for p in parts.props.iter_mut() { p.y = m.floor(c, p.x, p.z); }
    parts.props.extend(hang.into_iter().filter(|p| climb.clear(p.x, p.z)));
    parts.props.extend(climb.props);
    (m.parts, m.rock) = (parts, rock_at);
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fabrique::batir::{build, tests::{census, proche}};
    use crate::fabrique::maison::tests::compare;
    use serde_json::{json, Value};

    #[test]
    fn montagne_comme_le_js() {
        // montagne.js over the real game's box, against temoins/montagne.json (outils/exporter-montagne.mjs): the lists, every mesh, the rock, the ground's kinds, floor and shore sampled, kit.build of the parts
        let j: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/montagne.json")).unwrap()).unwrap();
        let (c, mut s, mut at) = (Carte::new(), Scene::default(), Atelier::new());
        let (x0, z0, x1, z1) = (-165.0, -165.0, -55.0, 165.0);
        let m = montagne(&mut s, &mut at, &c, x0, z0, x1, z1);
        compare(&j, &s, &m.parts);
        assert_eq!(json!(m.rock), j["rocks"]);
        let r3 = |v: f32| (v as f64 * 1000.0).round() / 1000.0;
        for (n, (o, w)) in s.objets.iter().zip(j["mats2"].as_array().unwrap()).enumerate() {
            let t = &o.mats[0];
            let got = json!({ "rough": r3(t.rough), "side": t.side, "vcol": t.vcol, "emissive": t.emissive.map(r3), "cast": o.cast, "flow": t.map.as_ref().map(|t| [t.flow.is_some()]) });
            assert!(proche(&got, w), "mesh {n} : {got} ≠ {w}");
        }
        let sol = s.objets[0].mats[0].sol.as_ref().unwrap();
        let sum = sol.data.iter().enumerate().fold(0.0, |a, (i, v)| a + *v as f64 * ((i % 7) + 1) as f64);
        let got = json!({ "w": sol.w, "h": sol.h, "x0": sol.x0, "z0": sol.z0, "sum": sum });
        assert!(proche(&got, &j["sol"]), "sol {got} ≠ {}", j["sol"]);
        let (mut floor, mut shore, mut worst) = (vec![], vec![], 0f64);
        let mut z = z0;
        while z < z1 { let mut x = x0; while x < x1 { floor.push(m.floor(&c, x, z)); shore.push(m.shore(x, z)); x += 0.7; } z += 0.7; }
        for (k, got) in [("floor", floor), ("shore", shore)] {
            let want = j["samples"][k].as_array().unwrap();
            assert_eq!(got.len(), want.len(), "{k}");
            for (n, (g, w)) in got.iter().zip(want).enumerate() { let w = w.as_f64().unwrap(); worst = worst.max((g - w).abs()); assert!((g - w).abs() < 1e-9, "{k} {n}: {g} ≠ {w}"); }
        }
        let mut b = Scene::default();
        build(&mut b, &mut at, &m.parts);
        let want = j["build"].as_array().unwrap();
        for (n, (o, w)) in b.objets.iter().zip(want).enumerate() {
            let c = census(o);
            assert!(proche(&c, &w["c"]), "build {n}: {c}\n≠ {}", w["c"]);
            let col = o.inst_col.as_ref().map(|v| v.concat().iter().enumerate().fold(0.0, |s, (i, v)| s + *v as f64 * ((i % 7) + 1) as f64));
            assert!(proche(&json!(col), &w["col"]), "build {n} couleurs {col:?} ≠ {}", w["col"]);
            let t = &o.mats[0];
            assert!(proche(&json!({ "type": t.kind, "color": t.color.map(r3), "flat": t.flat, "vcol": t.vcol, "rough": r3(t.rough), "side": t.side }), &w["mat"]), "build {n} matériau ≠ {}", w["mat"]);
            assert_eq!(o.cat, w["cat"].as_str().unwrap(), "build {n}");
        }
        assert_eq!(b.objets.len(), want.len());
        println!("montagne : {} maillages, {} accessoires, {} pierres, {} blocs, écart des sols {worst:e}", s.objets.len(), m.parts.props.len(), m.parts.stones.len(), m.parts.blocks.len());
    }
}
